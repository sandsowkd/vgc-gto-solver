#!/usr/bin/env python3
"""Measure a 96-sample stopping gate for the existing 128-sample budget."""

import argparse
import gzip
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from exact_stage_256 import ARCHIVE, REFERENCE_POLICIES, SEEDS, compare
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from gengar_snow_staged import materialize
from native_staged import SUITES
from staged import ALPHA
from summarize import load_report  # noqa: E402


def run(binary, trick_positions, output):
    digest = binary_digest(binary)
    assert digest == (ARCHIVE / "binaries.sha256").read_text().split()[0]
    trick_references = {
        policy: {r["sha256"]: r["reference"] for r in load_report(ARCHIVE, "greedy", policy)["fixtures"]}
        for policy in REFERENCE_POLICIES
    }
    report = {"status": "in_progress", "binary_sha256": digest, "alpha": ALPHA, "suites": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        _, snow = materialize(directory)
        config = directory / "config.json"
        index = 0
        for suite, (filename, tail_count) in SUITES.items():
            raw = (ARCHIVE / filename).read_bytes()
            archived = json.loads(gzip.decompress(raw))
            assert archived["status"] == "complete" and archived["tail_count"] == tail_count
            result = {"suite": suite, "archive_sha256": hashlib.sha256(raw).hexdigest(),
                      "tail_count": tail_count, "fixtures": []}
            report["suites"].append(result)
            for row in archived["fixtures"]:
                name, fixture_digest = row["fixture"], row["fixture_sha256"]
                if suite == "trick-room-rain":
                    fixture = (trick_positions / name).resolve()
                    refs = {policy: trick_references[policy][fixture_digest] for policy in REFERENCE_POLICIES}
                else:
                    fixture = snow[name][0]
                    refs = row["reference"]
                assert hashlib.sha256(fixture.read_bytes()).hexdigest() == fixture_digest
                assert tuple(case["seed"] for case in row["seeds"]) == SEEDS
                cases = []
                for case in row["seeds"]:
                    baseline = case["prefix"]
                    config.write_text(json.dumps(baseline["config"]))
                    paired = compare(binary, digest, fixture, case["seed"], config, refs, tail_count,
                                     index % 2, budgets=(96, 128))
                    assert paired["full"]["result_sha256"] == baseline["result_sha256"]
                    cases.append(paired)
                    index += 1
                result["fixtures"].append({"fixture": name, "fixture_sha256": fixture_digest, "seeds": cases})
                save_report(output, report)
                print(f"{suite} {len(result['fixtures'])}/{len(archived['fixtures'])} {name}", flush=True)
        assert index == 213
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
