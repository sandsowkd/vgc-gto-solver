#!/usr/bin/env python3
"""Replay paired 128/256 Greedy runs and audit an exact stopping gate."""

import argparse
import hashlib
import json
import math
from pathlib import Path
from tempfile import TemporaryDirectory

from staged import ALPHA, exact_utility_interval
from evaluate_strategy import binary_digest, save_report, solve, summarize  # noqa: E402
from pooled import cells_by_choice  # noqa: E402
from summarize import load_report, utility_difference  # noqa: E402

ARCHIVE = Path(__file__).resolve().parent
SEEDS = (11, 29, 47)
REFERENCE_POLICIES = ("greedy", "tactical")


def verify_prefix(prefix, full):
    prefix_count = prefix["config"]["sampling"]["samples_per_cell"]
    full_count = full["config"]["sampling"]["samples_per_cell"]
    assert 0 < prefix_count < full_count
    head = cells_by_choice(prefix["unilateral"])
    tail = cells_by_choice(full["unilateral"])
    assert tuple(head) == tuple(tail) and len(head) == 2
    assert prefix["unilateral"]["player"] == full["unilateral"]["player"]
    for key in head:
        assert head[key]["samples"] == prefix_count and tail[key]["samples"] == full_count
        assert all(head[key][field] <= tail[key][field] for field in (
            "wins", "draws", "losses", "truncated", "simulated_turns", "simulated_decisions",
        ))
    return head


def compare(binary, digest, fixture, seed, configuration, references, tail_count, reverse, budgets=(128, 256)):
    prefix_count, full_count = budgets
    samples = budgets[::-1] if reverse else budgets
    runs = {count: summarize(solve(binary, digest, fixture, count, seed, "greedy", 2, 120,
                                   config=configuration)) for count in samples}
    prefix, full = runs[prefix_count], runs[full_count]
    head = verify_prefix(prefix, full)
    intervals = {key: exact_utility_interval(cell, ALPHA / tail_count) for key, cell in head.items()}
    first, second = intervals.values()
    stops = prefix["truncations"] == 0 and (first[0] > second[1] or second[0] > first[1])
    tests = tail_count // 4 * len(references)
    audits = {}
    for policy, reference in references.items():
        model = reference["unilateral"]
        cells = cells_by_choice(model)
        side = full["unilateral"]["player"]
        assert tuple(head) == tuple(cells) and side == model["player"]
        assert all(cell["samples"] == 4096 for cell in cells.values())
        if full["truncations"] or reference["truncations"]:
            audits[policy] = {"status": "censored"}
            continue
        baseline = dict(zip(cells, full["unilateral"]["strategy"], strict=True))
        selected = prefix if stops else full
        staged = dict(zip(cells, selected["unilateral"]["strategy"], strict=True))
        point, interval = utility_difference(cells, baseline, staged, side, math.log(2 * tests / ALPHA) / 2)
        audits[policy] = {"utility_change": point, "simultaneous_95_interval": interval}
    return {"seed": seed, "prefix": prefix, "full": full, "run_order": samples,
            "prefix_utility_intervals_player_one": intervals, f"would_stop_at_{prefix_count}": stops,
            "audits": audits}


def run(binary, positions, output):
    digest = binary_digest(binary)
    assert digest == (ARCHIVE / "binaries.sha256").read_text().split()[0]
    reports = {policy: load_report(ARCHIVE, "greedy", policy)["fixtures"] for policy in REFERENCE_POLICIES}
    tail_count = 4 * len(reports["greedy"]) * len(SEEDS)
    assert tail_count == 516
    report = {"status": "in_progress", "binary_sha256": digest, "tail_count": tail_count, "alpha": ALPHA,
              "archive_sha256": {policy: hashlib.sha256((ARCHIVE / f"greedy-on-{policy}.json.gz").read_bytes()).hexdigest()
                                 for policy in REFERENCE_POLICIES}, "fixtures": []}
    save_report(output, report)
    index = 0
    with TemporaryDirectory() as temp:
        config = Path(temp) / "config.json"
        for greedy, tactical in zip(*(reports[policy] for policy in REFERENCE_POLICIES), strict=True):
            name = Path(greedy["fixture"]).name
            fixture = (positions / name).resolve()
            digest_from_fixture = hashlib.sha256(fixture.read_bytes()).hexdigest()
            assert digest_from_fixture == greedy["sha256"] == tactical["sha256"]
            refs = {"greedy": greedy["reference"], "tactical": tactical["reference"]}
            assert all(reference["config"]["sampling"]["seed"] == 291509317854391387 for reference in refs.values())
            row = {"fixture": name, "fixture_sha256": digest_from_fixture, "seeds": []}
            report["fixtures"].append(row)
            assert tuple(item["run"]["config"]["sampling"]["seed"] for item in greedy["candidates"]) == SEEDS
            for item in greedy["candidates"]:
                archived = item["run"]
                config.write_text(json.dumps(archived["config"]))
                seed = archived["config"]["sampling"]["seed"]
                result = compare(binary, digest, fixture, seed, config, refs, tail_count, index % 2)
                assert result["prefix"]["result_sha256"] == archived["result_sha256"]
                row["seeds"].append(result)
                index += 1
            save_report(output, report)
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("positions", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.positions, args.output)
