#!/usr/bin/env python3
"""Separate the chooser's continuation from its opponent's on three model-sensitive replays."""

import argparse
import hashlib
import itertools
import json
import math
import subprocess
import sys
import time
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[3]
PRIOR = Path(__file__).resolve().parents[1] / "replacement-continuation-audit"
sys.path.insert(0, str(PRIOR))
sys.path.insert(0, str(ROOT / "scripts"))
from evaluate_strategy import binary_digest, summarize, validate  # noqa: E402
from pooled import cells_by_choice  # noqa: E402
from summarize import load_report, utility_difference  # noqa: E402

CASES = {
    "trick-room-rain-602360043-greedy-tactical.json": 11,
    "trick-room-rain-602360060-tactical-greedy.json": 47,
    "trick-room-rain-602360069-greedy-tactical.json": 11,
}
REFERENCE_SEED = 13451829041107864221
SAMPLES = 4096


def reference(binary, fixture, config_path, policies):
    config_path.write_text(json.dumps({
        "sampling": {"samples_per_cell": SAMPLES, "max_turns": 256, "threads": 2,
                     "seed": REFERENCE_SEED, "policies": policies},
    }))
    start = time.perf_counter()
    result = json.loads(subprocess.check_output([
        str(binary), "solve", str(fixture), "--config", str(config_path), "--json",
    ], cwd=ROOT, timeout=120))
    result["elapsed_ms"] = (time.perf_counter() - start) * 1000
    validate(result, SAMPLES)
    return summarize(result), result["actions"]


def evaluate(directory, binary):
    fitted = {}
    for policy in ("greedy", "tactical"):
        fixtures = load_report(directory, policy, "greedy")["fixtures"]
        fitted[policy] = {Path(row["fixture"]).name: row for row in fixtures}
    paths = dict(line.split(maxsplit=1) for line in (directory / "fixtures.sha256").read_text().splitlines())
    comparisons = len(CASES) * 4
    concentration = math.log(2 * comparisons / 0.05) / 2
    report = {
        "binary_sha256": binary_digest(binary), "reference_seed": REFERENCE_SEED,
        "reference_samples_per_action": SAMPLES, "simultaneous_comparison_count": comparisons,
        "results": [],
    }
    with TemporaryDirectory() as tmp:
        config_path = Path(tmp) / "config.json"
        for name, seed in CASES.items():
            row = fitted["greedy"][name]
            digest = row["sha256"]
            fixture = ROOT / paths[digest]
            assert hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
            mixes = {}
            sides = set()
            for policy, fixtures in fitted.items():
                entry = fixtures[name]
                assert entry["sha256"] == digest
                candidate = next(r["run"] for r in entry["candidates"] if r["run"]["config"]["sampling"]["seed"] == seed)
                unilateral = candidate["unilateral"]
                sides.add(unilateral["player"])
                mixes[policy] = dict(zip(unilateral["choices"], unilateral["strategy"], strict=True))
            assert len(sides) == 1
            side = sides.pop()

            case = {"fixture": name, "fixture_sha256": digest, "chooser": side,
                    "candidate_seed": seed, "candidate_mixes": mixes, "profiles": []}
            report["results"].append(case)
            for own, opposing in itertools.product(("greedy", "tactical"), repeat=2):
                policies = [own, opposing] if side == 1 else [opposing, own]
                audit, actions = reference(binary, fixture, config_path, policies)
                assert audit["unilateral"]["player"] == side
                record = {"chooser_policy": own, "opposing_policy": opposing, "reference": audit,
                          "choice_descriptions": {a["choice"]: a["description"] for a in actions[side - 1]}}
                if audit["truncations"]:
                    record["status"] = "censored"
                else:
                    cells = cells_by_choice(audit["unilateral"])
                    point, interval = utility_difference(cells, mixes["greedy"], mixes["tactical"], side, concentration)
                    record.update(status="scored", chooser_utility_change=point, simultaneous_95_interval=interval)
                case["profiles"].append(record)
    assert binary_digest(binary) == report["binary_sha256"]
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = evaluate(args.directory, args.binary.resolve())
    with args.output.open("x") as output:
        json.dump(result, output, indent=2, allow_nan=False)
        output.write("\n")
