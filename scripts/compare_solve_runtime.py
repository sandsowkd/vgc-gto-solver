#!/usr/bin/env python3
"""Compare fixed-work solve times and require identical non-timing results."""

import argparse
import hashlib
import json
import statistics
from pathlib import Path

from evaluate_strategy import binary_digest, positive_int, require, save_report, solve


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--case", nargs=2, metavar=("FIXTURE", "SAMPLES"), action="append", required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--policy", choices=("random", "greedy", "tactical"), default="greedy")
    parser.add_argument("--threads", type=positive_int, default=1)
    parser.add_argument("--repetitions", type=positive_int, default=3)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--timeout", type=positive_int, default=120)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    if output.exists():
        parser.error("--output must not already exist")

    arms = ("baseline", "candidate")
    binaries = {arm: getattr(args, arm).resolve() for arm in arms}
    config = args.config.resolve()
    config_bytes = config.read_bytes()
    settings = json.loads(config_bytes)
    if settings.get("budget_ms") is not None:
        parser.error("--config must omit a wall-clock budget for fixed-work runs")
    report = {
        "status": "in_progress",
        "binary_sha256": {arm: binary_digest(binary) for arm, binary in binaries.items()},
        "config": settings,
        "config_sha256": hashlib.sha256(config_bytes).hexdigest(),
        "policy": args.policy,
        "threads": args.threads,
        "seed": args.seed,
        "repetitions": args.repetitions,
        "fixtures": [],
    }
    for fixture_arg, sample_arg in args.case:
        fixture = Path(fixture_arg).resolve()
        fixture_bytes = fixture.read_bytes()
        try:
            samples = positive_int(sample_arg)
        except (ValueError, argparse.ArgumentTypeError):
            parser.error(f"sample count must be a positive integer for {fixture_arg}")
        case = {
            "fixture": fixture_arg,
            "sha256": hashlib.sha256(fixture_bytes).hexdigest(),
            "samples_per_cell": samples,
            "timings": {arm: [] for arm in arms},
        }
        report["fixtures"].append(case)
        expected_digest = None
        for repetition in range(args.repetitions):
            order = arms[::-1] if repetition % 2 else arms
            for arm in order:
                result = solve(binaries[arm], report["binary_sha256"][arm], fixture, samples,
                               args.seed, args.policy, args.threads, args.timeout, config=config)
                require(fixture.read_bytes() == fixture_bytes, f"Fixture changed during the comparison: {fixture}")
                require(config.read_bytes() == config_bytes, f"Configuration changed during the comparison: {config}")
                runtime = result.pop("runtime")
                runtime["elapsed_ms"] = result.pop("elapsed_ms")
                digest = hashlib.sha256(json.dumps(result, sort_keys=True, allow_nan=False).encode()).hexdigest()
                matrix = result["matrix"]
                if expected_digest is None:
                    expected_digest = digest
                    case["result_sha256"] = digest
                    case["shape"] = [matrix["rows"], matrix["columns"]]
                case["timings"][arm].append({
                    **runtime,
                    "result_sha256": digest,
                    "samples": matrix["samples"],
                    "truncations": matrix["truncations"],
                    "coverage_complete": matrix["coverage_complete"],
                    "requested_samples_complete": matrix["requested_samples_complete"],
                })
                save_report(output, report)
                require(matrix["requested_samples_complete"] and not matrix["truncations"],
                        f"Incomplete or censored solve for {fixture} with {arm}")
                require(digest == expected_digest, f"Fixed-work result changed for {fixture} with {arm}")
        case["median_payoff_estimation_ms"] = {
            arm: statistics.median(timing["payoff_estimation_ms"] for timing in case["timings"][arm])
            for arm in arms
        }
        print(fixture_arg, case["median_payoff_estimation_ms"], flush=True)
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    main()
