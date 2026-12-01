#!/usr/bin/env python3
"""Run matched policy games on the frozen Psychic Terrain pilot seeds."""

import argparse
import hashlib
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from evaluate_matches import paired_interval, run_match  # noqa: E402
from evaluate_strategy import binary_digest, require, save_report  # noqa: E402

FIXTURES = {
    "trick-room-rain": "6b7f7719631eaf2379e220f0bb0c9fb6a1624ea96652b090343dae7a41ca20d2",
    "rain-sand": "d09810b29d43f41828afdf17c2e365d3e0ebfb9901f895f8104e1a5054b684dc",
}
AGENTS = {"baseline": "tactical", "candidate": "tactical-psychic-terrain"}
OUTCOMES = ("wins", "losses", "draws", "truncated")


def evaluate(binaries, digests, output):
    seeds = range(602360101, 602360133)
    report = {
        "status": "in_progress", "agent_a": AGENTS, "opponent": "tactical",
        "binary_sha256": digests, "literal_pair_seeds": list(seeds),
        "interval_method": "Simultaneous 95% Hoeffding on matched paired utility changes",
        "cases": [],
    }
    save_report(output, report)
    for name, digest in FIXTURES.items():
        fixture = ROOT / "benchmarks" / "decision-evaluation" / "fixtures" / f"{name}.json"
        require(hashlib.sha256(fixture.read_bytes()).hexdigest() == digest, f"Fixture changed: {name}")
        case = {"fixture": name, "fixture_sha256": digest, "pairs": []}
        report["cases"].append(case)
        for index, seed in enumerate(seeds):
            settings = SimpleNamespace(seed=seed, pairs=1, solver_samples=1, timeout=60,
                                       record_opening_replacements=False)
            pair = {"seed": seed}
            order = ("candidate", "baseline") if index % 2 else ("baseline", "candidate")
            for arm in order:
                pair[arm] = run_match(binaries[arm], digests[arm], fixture, digest, AGENTS[arm],
                                      "tactical", settings)
            case["pairs"].append(pair)
            save_report(output, report)
        scores = {arm: [pair[arm]["pair_utilities"][0] for pair in case["pairs"]] for arm in AGENTS}
        case["counts"] = {arm: {outcome: sum(pair[arm][outcome] for pair in case["pairs"])
                                for outcome in OUTCOMES} for arm in AGENTS}
        case["native_runtime_ms"] = {arm: sum(pair[arm]["runtime_ms"] for pair in case["pairs"])
                                     for arm in AGENTS}
        case["paired_change_interval_95"] = paired_interval(scores["candidate"], scores["baseline"], len(FIXTURES))
        case["changed_game_count"] = sum(c != b for cp, bp in zip(scores["candidate"], scores["baseline"], strict=True)
                                         for c, b in zip(cp, bp, strict=True))
        if not any(counts["truncated"] for counts in case["counts"].values()):
            utilities = {arm: sum(map(sum, rows)) / (2 * len(seeds)) for arm, rows in scores.items()}
            case["utility"] = utilities
            case["utility_change"] = utilities["candidate"] - utilities["baseline"]
        print(f"{name}: {case['counts']}, {case['changed_game_count']} changed game results", flush=True)
        save_report(output, report)
    report["status"] = "complete"
    save_report(output, report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    binaries = {arm: getattr(args, arm).resolve() for arm in AGENTS}
    digests = {arm: binary_digest(binary) for arm, binary in binaries.items()}
    require(digests["candidate"] != digests["baseline"], "Expected the pinned and candidate binaries")
    args.output.touch(exist_ok=False)
    evaluate(binaries, digests, args.output)


if __name__ == "__main__":
    main()
