#!/usr/bin/env python3
"""Time the shared 96-sample threshold through the interactive sampler."""

import argparse
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from gengar_snow_staged import materialize
from audit_paired_intervals import binomial_rate_upper  # noqa: E402
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from native_default_budget import CONTROL_CASES, FROZEN, exercise_controls, measure
from native_staged import timing_summary
from shared_default_gate import ARCHIVE, COLLECTION, MANIFEST, TAIL_COUNT, load
from staged import ALPHA


def match_shared_cases(archived, shared):
    assert archived["suite"] == shared["suite"]
    for row, result in zip(archived["fixtures"], shared["fixtures"], strict=True):
        assert row["fixture"] == result["fixture"] and row["fixture_sha256"] == result["fixture_sha256"]
        cases = []
        for case, expected in zip(row["seeds"], result["seeds"], strict=True):
            assert case["seed"] == expected["seed"]
            cases.append({**case, "would_stop_at_96": expected["would_stop_at_96"],
                          "expected_interactive": {"fixed": list(expected["fixed_mix"].values()),
                                                   "staged": list(expected["selected_mix"].values())}})
        yield {**row, "seeds": cases}


def run(binary, trick_positions, output):
    shared, shared_hash = load(ARCHIVE / "shared-default-gate.json.gz")
    default, baseline_hash = load(FROZEN)
    assert shared["status"] == default["status"] == "complete" and shared["default_sha256"] == baseline_hash
    assert shared["tail_count"] == TAIL_COUNT
    suites = {old["suite"]: list(match_shared_cases(old, new))
              for old, new in zip(default["suites"], shared["previous_suites"], strict=True)}
    suites["rain-sand"] = shared["holdout"]
    report = {"status": "in_progress", "binary_sha256": binary_digest(binary),
              "shared_sha256": shared_hash, "tail_count": TAIL_COUNT, "suites": [], "controls": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        _, snow = materialize(directory)
        _, rain = materialize(directory, collection=COLLECTION, manifest_path=MANIFEST, opening="rain-sand")
        bounds = directory / "bounds.json"
        upper = [binomial_rate_upper(96 - count, 96, ALPHA / TAIL_COUNT) for count in range(97)]
        bounds.write_text(json.dumps({"upper": upper, "lower": [1 - p for p in upper]}))
        index = 0
        for title, fixtures in suites.items():
            record = {"suite": title, "fixtures": []}
            report["suites"].append(record)
            for row in fixtures:
                name, digest = row["fixture"], row["fixture_sha256"]
                if title == "trick-room-rain":
                    fixture = (trick_positions / name).resolve()
                else:
                    fixture = (snow if title == "gengar-snow" else rain)[name][0]
                assert hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
                seeds = []
                for case in row["seeds"]:
                    timings = measure(binary, fixture, bounds, case, bool(index % 2))
                    for t in timings:
                        for arm, strategy in case.get("expected_interactive", {}).items():
                            assert t[arm]["interactive_strategy"] == strategy
                    seeds.append({"seed": case["seed"], "stopped_at_96": case["would_stop_at_96"], "timings": timings})
                    index += 1
                record["fixtures"].append({"fixture": name, "fixture_sha256": digest, "seeds": seeds})
                if name in CONTROL_CASES:
                    seed = CONTROL_CASES[name]
                    report["controls"].append({"fixture": name, "seed": seed,
                                               "results": exercise_controls(binary, fixture, bounds, seed)})
                save_report(output, report)
                print(f"{title} {len(record['fixtures'])}/{len(fixtures)} {name}", flush=True)
            record["timing_summary"] = timing_summary(record)
        assert index == 213 + 3 * len(rain) and len(report["controls"]) == 2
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
