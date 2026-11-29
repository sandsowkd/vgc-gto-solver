#!/usr/bin/env python3
"""Compare two agents against fixed opponents on side-swapped games."""

import argparse
from collections import Counter
import gzip
import hashlib
import json
import math
from pathlib import Path
import subprocess

from evaluate_strategy import ROOT, binary_digest, positive_int, require, save_report


def seed_batches_overlap(seed, pairs, other_seed, other_pairs):
    if pairs > other_pairs:
        seed, other_seed = other_seed, seed
        pairs, other_pairs = other_pairs, pairs
    # The native match loop mixes seed ^ pair_index with a bijective mixer.
    # Test the inputs to that mixer, including batches that are not powers of two.
    return any((seed ^ index ^ other_seed) < other_pairs for index in range(pairs))


def verify_independent_batches(paths, seed, pairs):
    checked = []
    for path in paths:
        raw = path.read_bytes()
        reference = json.loads(gzip.decompress(raw) if path.suffix == ".gz" else raw)
        require(reference["status"] == "complete" and reference["matches"],
                f"Expected a completed paired report: {path}")
        settings = sorted({(case[arm]["seed"], case[arm]["side_swapped_pairs"])
                           for case in reference["matches"] for arm in ("baseline", "candidate")})
        for other_seed, other_pairs in settings:
            require(not seed_batches_overlap(seed, pairs, other_seed, other_pairs),
                    f"Pair seeds overlap {path} (seed {other_seed}, {other_pairs} pairs)")
        checked.append({"sha256": hashlib.sha256(raw).hexdigest(),
                        "batches": [{"seed": s, "pairs": n} for s, n in settings]})
    return checked


def run_match(binary, frozen_digest, fixture, fixture_digest, agent, opponent, args):
    require(binary_digest(binary) == frozen_digest, "Solver executable changed during evaluation")
    require(hashlib.sha256(fixture.read_bytes()).hexdigest() == fixture_digest,
            f"Fixture changed during evaluation: {fixture}")
    command = [
        str(binary), "match", str(fixture), "--a", agent, "--b", opponent,
        "--pairs", str(args.pairs), "--seed", str(args.seed),
        "--solver-samples", str(args.solver_samples), "--record-pairs",
    ]
    if args.record_opening_replacements:
        command.append("--record-opening-replacements")
    result = json.loads(subprocess.check_output(command, cwd=ROOT, timeout=args.timeout))
    require(binary_digest(binary) == frozen_digest, "Solver executable changed during evaluation")
    require(hashlib.sha256(fixture.read_bytes()).hexdigest() == fixture_digest,
            f"Fixture changed during evaluation: {fixture}")
    require(result["policy_a"] == agent.replace("-", "_")
            and result["policy_b"] == opponent.replace("-", "_")
            and result["seed"] == args.seed
            and result["side_swapped_pairs"] == args.pairs
            and result["solver_samples_per_cell"] == args.solver_samples,
            "CLI returned different match settings")
    counts = [result[outcome] for outcome in ("wins", "losses", "draws", "truncated")]
    require(all(isinstance(count, int) and count >= 0 for count in counts)
            and sum(counts) == result["games"] == 2 * args.pairs, "Invalid game counts")
    recorded = result["pair_utilities"]
    require(len(recorded) == args.pairs
            and all(len(pair) == 2 for pair in recorded), "Invalid pair record")
    outcomes = Counter(value for pair in recorded for value in pair)
    expected_counts = Counter(dict(zip((1, 0, 0.5, None), counts, strict=True)))
    require(outcomes == expected_counts, "Pair outcomes disagree with game counts")
    if args.record_opening_replacements:
        opening = result["opening_replacements"]
        choices = opening["choices"]
        records = opening["pair_choices"]
        require(opening["player"] in (1, 2) and len(choices) >= 2
                and all(isinstance(choice, str) and choice for choice in choices)
                and len(set(choices)) == len(choices), "Invalid opening replacement options")
        require(len(records) == args.pairs and all(
            len(pair) == 2 and all(type(index) is int and 0 <= index < len(choices) for index in pair)
            for pair in records), "Invalid opening replacement pair record")
    lo, hi = result["paired_utility_interval_95"]
    require(0 <= lo <= hi <= 1 and math.isfinite(result["runtime_ms"])
            and result["runtime_ms"] >= 0, "Invalid interval or runtime")
    if result["truncated"]:
        require(result["utility"] is None, "Censored match reported point utility")
    else:
        expected = (result["wins"] + 0.5 * result["draws"]) / result["games"]
        require(result["utility"] is not None and math.isclose(result["utility"], expected)
                and lo <= expected <= hi, "Invalid match utility")
    return result


def paired_interval(candidate, baseline, comparisons):
    lower = upper = 0.0
    for candidate_pair, baseline_pair in zip(candidate, baseline, strict=True):
        for c, b in zip(candidate_pair, baseline_pair, strict=True):
            lower += (0 if c is None else c) - (1 if b is None else b)
            upper += (1 if c is None else c) - (0 if b is None else b)
    pairs = len(candidate)
    # Each pair's utility difference is in [-1, 1]. Bonferroni across all cases.
    radius = math.sqrt(2 * math.log(40 * comparisons) / pairs)
    return [max(-1, lower / (2 * pairs) - radius), min(1, upper / (2 * pairs) + radius)]


def utility_change_by_team(candidate, baseline):
    changes = []
    for side in (0, 1):
        total = 0.0
        for c, b in zip(candidate, baseline, strict=True):
            if c[side] is None or b[side] is None:
                changes.append(None)
                break
            total += c[side] - b[side]
        else:
            changes.append(total / len(candidate))
    return changes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/vgc-gto-solver")
    parser.add_argument("--baseline-binary", type=Path, help="Frozen baseline executable; defaults to --binary")
    parser.add_argument("--fixture", type=Path, action="append", required=True)
    parser.add_argument("--candidate", required=True)
    parser.add_argument("--baseline", default="greedy")
    parser.add_argument("--opponent", action="append", required=True)
    parser.add_argument("--pairs", type=positive_int, default=160)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--solver-samples", type=positive_int, default=1)
    parser.add_argument("--timeout", type=positive_int, default=300, help="Wall-clock seconds per match")
    parser.add_argument("--record-opening-replacements", action="store_true",
                        help="Record both assignments' opening choice on unilateral replacement fixtures")
    parser.add_argument("--independent-of", action="append", type=Path, default=[],
                        help="Reject pair-seed reuse with a completed match report (repeatable)")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not 0 <= args.seed < 2**64:
        parser.error("--seed must be a u64")
    try:
        independent_of = verify_independent_batches(args.independent_of, args.seed, args.pairs)
    except (KeyError, OSError, TypeError, ValueError) as error:
        parser.error(str(error))
    binary = args.binary.resolve()
    baseline_binary = args.baseline_binary.resolve() if args.baseline_binary else binary
    binary_digests = {"candidate": binary_digest(binary), "baseline": binary_digest(baseline_binary)}
    if (args.candidate.replace("-", "_") == args.baseline.replace("-", "_")
            and binary_digests["candidate"] == binary_digests["baseline"]):
        parser.error("choose different agents or distinct executables")
    binaries = {"candidate": binary, "baseline": baseline_binary}
    fixtures = dict.fromkeys(path.resolve() for path in args.fixture)
    fixture_digests = {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in fixtures}
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    output.touch(exist_ok=False)
    report = {
        "schema_version": 1, "status": "in_progress", "binary_sha256": binary_digests["candidate"],
        "baseline_binary_sha256": binary_digests["baseline"],
        "candidate": args.candidate, "baseline": args.baseline,
        "opponents": list(dict.fromkeys(args.opponent)), "pairs": args.pairs, "seed": args.seed,
        "solver_samples": args.solver_samples, "timeout_seconds_per_match": args.timeout,
        "interval_method": "Simultaneous 95% Hoeffding on side-swapped, matched-seed utility changes",
        "matches": [],
    }
    if independent_of:
        report["independent_of"] = independent_of
    save_report(output, report)
    for fixture, digest in fixture_digests.items():
        for opponent in report["opponents"]:
            label = str(fixture.relative_to(ROOT)) if fixture.is_relative_to(ROOT) else str(fixture)
            case = {"fixture": label, "fixture_sha256": digest, "opponent": opponent}
            report["matches"].append(case)
            for arm in ("baseline", "candidate"):
                try:
                    case[arm] = run_match(binaries[arm], binary_digests[arm], fixture, digest,
                                          report[arm], opponent, args)
                except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError) as error:
                    case["failure"] = {"arm": arm, "reason": str(error)}
                    report["status"] = "failed"
                    save_report(output, report)
                    raise
                save_report(output, report)
            if args.record_opening_replacements:
                baseline, candidate = (case[arm]["opening_replacements"] for arm in ("baseline", "candidate"))
                require(baseline["player"] == candidate["player"] and baseline["choices"] == candidate["choices"],
                        "Opening replacement options differ across arms")
            gains = [case[arm]["utility"] for arm in ("candidate", "baseline")]
            case["utility_change"] = gains[0] - gains[1] if None not in gains else None
            # Descriptive split in fixture team order. Inference uses the paired interval below.
            case["utility_change_by_team"] = utility_change_by_team(
                case["candidate"]["pair_utilities"], case["baseline"]["pair_utilities"],
            )
            case["paired_change_interval_95"] = paired_interval(
                case["candidate"]["pair_utilities"], case["baseline"]["pair_utilities"],
                len(fixture_digests) * len(report["opponents"]),
            )
            save_report(output, report)
            print(f"{fixture.name} vs {opponent}: utility change {case['utility_change']}", flush=True)
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    main()
