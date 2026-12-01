#!/usr/bin/env python3
"""Time and verify the archived native replacement sampler prototype."""

import argparse
import gzip
import hashlib
import json
import random
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from gengar_snow_staged import materialize
from audit_paired_intervals import binomial_rate_upper  # noqa: E402
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from exact_stage_256 import ARCHIVE  # noqa: E402
from staged import ALPHA

SUITES = {
    "trick-room-rain": ("exact-stage-256.json.gz", 516),
    "gengar-snow": ("gengar-snow-stage-256.json.gz", 336),
}


def timing_summary(suite):
    groups = {}
    orders = {"fixed_first": [0, 0], "staged_first": [0, 0]}
    for row in suite["fixtures"]:
        collection_seed = row["fixture"].rsplit("-", 3)[1]
        group = groups.setdefault(collection_seed, [0, 0])
        for case in row["seeds"]:
            for timing in case["timings"]:
                order = orders["staged_first" if timing["staged_first"] else "fixed_first"]
                for index, arm in enumerate(("fixed", "staged")):
                    native = timing[arm]["native_ns"]
                    group[index] += native
                    order[index] += native
    totals = list(groups.values())
    rng = random.Random(263116703)
    fractions = []
    for _ in range(10_000):
        fixed, staged = map(sum, zip(*rng.choices(totals, k=len(totals)), strict=True))
        fractions.append(1 - staged / fixed)
    fractions.sort()
    fixed, staged = map(sum, zip(*totals, strict=True))
    return {
        "collection_seed_groups": len(groups),
        "fixed_native_ns": fixed, "staged_native_ns": staged, "saved_fraction": 1 - staged / fixed,
        "descriptive_interval_95": [fractions[250], fractions[9749]],
        "native_ns_by_order": {name: {"fixed": times[0], "staged": times[1]} for name, times in orders.items()},
    }


def verify_arm(arm, expected, requested_samples=512):
    estimate = arm["estimate"]
    root = expected["unilateral"]
    cells = [c for row in estimate["cells"] for c in row]
    assert cells == root["player_one_cells"]
    assert estimate["samples"] == expected["samples"]
    assert estimate["truncations"] == expected["truncations"]
    assert estimate["coverage_complete"] and estimate["cancelled_for_budget"] == 0
    assert estimate["requested_samples_complete"] == (expected["samples"] == requested_samples)
    solution = arm["solution"]
    strategy = solution[f"player{root['player']}"] if solution else None
    assert strategy == root["strategy"]
    return {"native_ns": arm["native_ns"], "samples": estimate["samples"],
            "truncations": estimate["truncations"], "strategy": strategy}


def measure(binary, fixture, table, case, reverse):
    seed = case["seed"]
    command = [str(binary), str(fixture), str(table), "--seed", str(seed)]
    if reverse:
        command.append("--reverse")
    result = json.loads(subprocess.check_output(command, timeout=60))
    assert [r["staged_first"] for r in result] == [reverse, not reverse]
    expected_staged = case["prefix"] if case["would_stop_at_128"] else case["full"]
    return [{"staged_first": r["staged_first"], "fixed": verify_arm(r["fixed"], case["full"]),
             "staged": verify_arm(r["staged"], expected_staged)} for r in result]


def run(binary, trick_positions, output):
    report = {"status": "in_progress", "binary_sha256": binary_digest(binary), "suites": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        _, snow = materialize(directory)
        table = directory / "gate.json"
        index = 0
        for suite, (archive, tail_count) in SUITES.items():
            raw = (ARCHIVE / archive).read_bytes()
            reference = json.loads(gzip.decompress(raw))
            assert reference["status"] == "complete" and reference["tail_count"] == tail_count
            upper = [binomial_rate_upper(128 - count, 128, ALPHA / tail_count) for count in range(129)]
            lower = [1 - value for value in upper]
            table.write_text(json.dumps({"lower": lower, "upper": upper}))
            record = {"suite": suite, "archive_sha256": hashlib.sha256(raw).hexdigest(),
                      "tail_count": tail_count, "fixtures": []}
            report["suites"].append(record)
            for row in reference["fixtures"]:
                name = row["fixture"]
                fixture = trick_positions / name if suite == "trick-room-rain" else snow[name][0]
                assert hashlib.sha256(fixture.read_bytes()).hexdigest() == row["fixture_sha256"]
                seeds = []
                for case in row["seeds"]:
                    timings = measure(binary, fixture, table, case, bool(index % 2))
                    seeds.append({"seed": case["seed"], "stopped_at_128": case["would_stop_at_128"],
                                  "timings": timings})
                    index += 1
                record["fixtures"].append({"fixture": name, "fixture_sha256": row["fixture_sha256"], "seeds": seeds})
                save_report(output, report)
                print(f"{suite} {len(record['fixtures'])}/{len(reference['fixtures'])} {name}", flush=True)
            record["timing_summary"] = timing_summary(record)
        assert index == 213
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
