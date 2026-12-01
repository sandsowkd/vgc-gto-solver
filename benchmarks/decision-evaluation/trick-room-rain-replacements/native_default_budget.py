#!/usr/bin/env python3
"""Validate and time the 96-sample gate on the existing interactive sampler."""

import argparse
import gzip
import hashlib
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from gengar_snow_staged import materialize
from audit_paired_intervals import binomial_rate_upper  # noqa: E402
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from exact_stage_256 import ARCHIVE  # noqa: E402
from native_staged import timing_summary, verify_arm
from staged import ALPHA

FROZEN = ARCHIVE / "default-budget-staged.json.gz"
CONTROL_CASES = {
    "trick-room-rain-602360043-greedy-tactical.json": 47,
    "gengar-snow-602364001-greedy-tactical.json": 11,
}
STOP_WARNING = "Replacement sampling stopped at the planned 96-sample checkpoint."


def verify_interactive_arm(arm, expected, stopped):
    answer = arm["answer"]
    reference_solution = (arm["interactive_solution"] if expected["config"]["solver"]["algorithm"] == "alternating_rm_plus"
                          else answer["solution"])
    compact = verify_arm({"estimate": answer["matrix"], "solution": reference_solution,
                          "native_ns": arm["native_ns"]}, expected, requested_samples=256)
    coverage, progress = answer["coverage"], arm["progress"]
    assert coverage["sampled_pairs"] == progress["covered"] == progress["pairs"] == 2
    assert coverage["samples"] == progress["samples"] == compact["samples"]
    assert coverage["censored_rollouts"] == progress["censored_rollouts"] == 0
    assert arm["initial_checkpoints"] == 1 and answer.get("provisional") is None
    assert (STOP_WARNING in answer["warnings"]) == stopped
    interactive = arm["interactive_solution"][f"player{expected['unilateral']['player']}"]
    return {**compact, "interactive_strategy": interactive}


def measure(binary, fixture, bounds, case, reverse):
    command = [str(binary), str(fixture), str(bounds), "--seed", str(case["seed"])]
    if reverse:
        command.append("--reverse")
    result = json.loads(subprocess.check_output(command, timeout=60))
    assert [r["staged_first"] for r in result] == [reverse, not reverse]
    stopped = case["would_stop_at_96"]
    expected = case["prefix"] if stopped else case["full"]
    return [{"staged_first": r["staged_first"],
             "fixed": verify_interactive_arm(r["fixed"], case["full"], False),
             "staged": verify_interactive_arm(r["staged"], expected, stopped)} for r in result]


def exercise_controls(binary, fixture, bounds, seed):
    command = [str(binary), str(fixture), str(bounds), "--seed", str(seed), "--controls"]
    results = json.loads(subprocess.check_output(command, timeout=10))
    reference = {r["scenario"]: {k: v for k, v in r.items() if k != "staged"}
                 for r in results if not r["staged"]}
    assert set(reference) == {"forced_censor", "expired_at_start", "deadline_after_first_checkpoint",
                              "cancel_after_first_checkpoint"}
    assert len(results) == 8
    for r in results:
        if r["staged"]:
            assert {k: v for k, v in r.items() if k != "staged"} == reference[r["scenario"]]
    return results


def run(binary, trick_positions, output):
    raw = FROZEN.read_bytes()
    archived = json.loads(gzip.decompress(raw))
    assert archived["status"] == "complete"
    report = {"status": "in_progress", "binary_sha256": binary_digest(binary),
              "baseline_sha256": hashlib.sha256(raw).hexdigest(), "suites": [], "controls": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        _, snow = materialize(directory)
        bounds = directory / "bounds.json"
        index = 0
        for suite in archived["suites"]:
            title, tail_count = suite["suite"], suite["tail_count"]
            assert tail_count == {"trick-room-rain": 516, "gengar-snow": 336}[title]
            upper = [binomial_rate_upper(96 - count, 96, ALPHA / tail_count) for count in range(97)]
            bounds.write_text(json.dumps({"upper": upper, "lower": [1 - p for p in upper]}))
            record = {"suite": title, "tail_count": tail_count, "fixtures": []}
            report["suites"].append(record)
            for row in suite["fixtures"]:
                name, digest = row["fixture"], row["fixture_sha256"]
                fixture = (trick_positions / name).resolve() if title == "trick-room-rain" else snow[name][0]
                assert hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
                seeds = []
                for case in row["seeds"]:
                    timings = measure(binary, fixture, bounds, case, bool(index % 2))
                    seeds.append({"seed": case["seed"], "stopped_at_96": case["would_stop_at_96"], "timings": timings})
                    index += 1
                record["fixtures"].append({"fixture": name, "fixture_sha256": digest, "seeds": seeds})
                if name in CONTROL_CASES:
                    seed = CONTROL_CASES[name]
                    report["controls"].append({"fixture": name, "seed": seed,
                                               "results": exercise_controls(binary, fixture, bounds, seed)})
                save_report(output, report)
                print(f"{title} {len(record['fixtures'])}/{len(suite['fixtures'])} {name}", flush=True)
            record["timing_summary"] = timing_summary(record)
        assert index == 213 and len(report["controls"]) == 2
    assert binary_digest(binary) == report["binary_sha256"]
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("trick_positions", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.trick_positions, args.output)
