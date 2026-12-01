#!/usr/bin/env python3
"""Compare replacement continuations at equal rollout counts on Gengar–snow."""

import argparse
import gzip
import hashlib
import json
import math
import time
from pathlib import Path
from tempfile import TemporaryDirectory

from gengar_snow_staged import REFERENCE_SEED, materialize
from evaluate_strategy import binary_digest, save_report, solve, summarize  # noqa: E402
from pooled import TACTICAL_SEED_XOR, cells_by_choice, fit_mix  # noqa: E402
from staged import ALPHA
from summarize import utility_difference  # noqa: E402


def mix(run):
    root = run["unilateral"]
    if root["strategy"] is None:
        return None
    return dict(zip(root["choices"], root["strategy"], strict=True))


def audit(references, chooser, baseline, candidate, comparisons):
    result = {}
    concentration = math.log(2 * comparisons / ALPHA) / 2
    for policy, ref in references.items():
        assert ref["unilateral"]["player"] == chooser
        cells = cells_by_choice(ref["unilateral"])
        if baseline is None or candidate is None or ref["truncations"]:
            result[policy] = {"status": "censored"}
            continue
        assert cells.keys() == baseline.keys() == candidate.keys()
        point, interval = utility_difference(cells, baseline, candidate, chooser, concentration)
        result[policy] = {"utility_change": point, "simultaneous_95_interval": interval}
    return result


def evaluate_case(binary, digest, fixture, row, references, comparisons, matrix):
    seed = row["seed"]
    baseline = row["prefix"]
    chooser = baseline["unilateral"]["player"]
    baseline_mix = mix(baseline)
    baseline_cells = cells_by_choice(baseline["unilateral"])
    runs = {name: summarize(solve(binary, digest, fixture, count, stream_seed, policy, 2, 120))
            for name, count, stream_seed, policy in (
                ("tactical", 128, seed, "tactical"),
                ("greedy_half", 64, seed, "greedy"),
                ("tactical_half", 64, seed ^ TACTICAL_SEED_XOR, "tactical"),
            )}
    for run in runs.values():
        root = run["unilateral"]
        assert root["player"] == chooser and root["choices"] == list(baseline_cells)
    g = cells_by_choice(runs["greedy_half"]["unilateral"])
    t = cells_by_choice(runs["tactical_half"]["unilateral"])
    for key in g:
        assert g[key]["samples"] == t[key]["samples"] == 64
        assert all(g[key][field] <= baseline_cells[key][field] for field in (
            "wins", "losses", "draws", "truncated",
        ))
    pooled = None
    fit_ms = None
    if not (runs["greedy_half"]["truncations"] or runs["tactical_half"]["truncations"]):
        counts = {k: {"mean": (g[k]["wins"] + t[k]["wins"] + 0.5 * (g[k]["draws"] + t[k]["draws"])) / 128}
                  for k in g}
        started = time.perf_counter()
        pooled = fit_mix(binary, matrix, counts, chooser)
        fit_ms = (time.perf_counter() - started) * 1000
    tactical = mix(runs["tactical"])
    full = mix(row["full"])
    return {
        "seed": seed, "chooser": chooser, "greedy_128": baseline_mix, "greedy_256": full,
        "tactical_128": tactical, "pooled_128": pooled, "runs": runs, "pooled_fit_wall_ms": fit_ms,
        "audits": {
            "tactical_128": audit(references, chooser, baseline_mix, tactical, 2 * comparisons),
            "pooled_128": audit(references, chooser, baseline_mix, pooled, 2 * comparisons),
            "greedy_256": audit(references, chooser, baseline_mix, full, comparisons),
        },
    }


def run(binary, holdout, output):
    raw = holdout.read_bytes()
    source = json.loads(gzip.decompress(raw) if holdout.suffix == ".gz" else raw)
    digest = binary_digest(binary)
    assert source["status"] == "complete" and source["binary_sha256"] == digest
    assert source["reference_seed"] == REFERENCE_SEED and source["tail_count"] == 336
    comparisons = sum(len(row["seeds"]) * len(row["reference"]) for row in source["fixtures"])
    assert comparisons == 168
    report = {"status": "in_progress", "binary_sha256": digest, "holdout_sha256": hashlib.sha256(raw).hexdigest(),
              "tactical_seed_xor": TACTICAL_SEED_XOR, "continuation_comparisons": 2 * comparisons,
              "budget_comparisons": comparisons, "fixtures": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        manifest, fixtures = materialize(directory)
        assert set(manifest) == {row["fixture"] for row in source["fixtures"]}
        for row in source["fixtures"]:
            name = row["fixture"]
            assert row["fixture_sha256"] == manifest[name]
            fixture = fixtures[name][0]
            cases = [evaluate_case(binary, digest, fixture, case, row["reference"], comparisons,
                                   directory / "matrix.json") for case in row["seeds"]]
            report["fixtures"].append({"fixture": name, "fixture_sha256": manifest[name], "seeds": cases})
            save_report(output, report)
            print(f"{len(report['fixtures'])}/{len(fixtures)} {name}", flush=True)
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("holdout", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.holdout, args.output)
