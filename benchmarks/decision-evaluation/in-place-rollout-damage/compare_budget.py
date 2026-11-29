"""Paired sampling on a frozen position at the production time limit."""
import argparse
import hashlib
import json
from pathlib import Path

from evaluate_strategy import binary_digest, save_report, solve


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--fixture", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists():
        parser.error("output must be a new path")
    binaries = {"baseline": args.baseline.resolve(), "candidate": args.candidate.resolve()}
    digests = {arm: binary_digest(path) for arm, path in binaries.items()}
    config_bytes = args.config.read_bytes()
    fixture_bytes = args.fixture.read_bytes()
    report = {
        "status": "in_progress",
        "fixture": str(args.fixture),
        "fixture_sha256": hashlib.sha256(fixture_bytes).hexdigest(),
        "config": str(args.config),
        "config_sha256": hashlib.sha256(config_bytes).hexdigest(),
        "binary_sha256": digests,
        "seed": 1,
        "budget_ms": 30000,
        "samples_per_cell": 1,
        "policy": "greedy",
        "runs": [],
    }
    for threads in [1, 2]:
        for pair, order in enumerate((("baseline", "candidate"), ("candidate", "baseline")), 1):
            for arm in order:
                result = solve(binaries[arm], digests[arm], args.fixture.resolve(), 1, 1, "greedy", threads,
                               45, 30000, args.config.resolve())
                assert args.config.read_bytes() == config_bytes and args.fixture.read_bytes() == fixture_bytes
                runtime = result.pop("runtime")
                elapsed_ms = result.pop("elapsed_ms")
                matrix = result["matrix"]
                item = {
                    "pair": pair, "arm": arm, "threads": threads, "elapsed_ms": elapsed_ms,
                    "runtime": runtime, "covered_pairs": sum(c["samples"] > 0 for row in matrix["cells"] for c in row),
                    "matrix": {k: matrix[k] for k in ("rows", "columns", "samples", "truncations",
                                                      "cancelled_for_budget", "coverage_complete",
                                                      "requested_samples_complete")},
                    "solution_returned": result["solution"] is not None,
                    "nash_gap": result["solution"]["nash_gap"] if result["solution"] is not None else None,
                    "result_sha256": hashlib.sha256(json.dumps(result, sort_keys=True, allow_nan=False).encode()).hexdigest(),
                }
                report["runs"].append(item)
                save_report(args.output, report)
                print(threads, pair, arm, item["covered_pairs"], item["solution_returned"], round(elapsed_ms), flush=True)
    report["status"] = "complete"
    save_report(args.output, report)


if __name__ == "__main__":
    main()
