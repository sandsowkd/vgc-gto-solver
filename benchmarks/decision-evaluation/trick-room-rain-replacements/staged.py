#!/usr/bin/env python3
"""Measure an early-stop rule from the fixed 64 and 128 Greedy tapes."""

import argparse
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "replacement-continuation-audit"))
from pooled import cells_by_choice  # noqa: E402
from summarize import load_report, utility_difference  # noqa: E402

ALPHA = 0.05


def staged(directory):
    references = {policy: load_report(directory, "greedy", policy)["fixtures"]
                  for policy in ("greedy", "tactical")}
    pooled = json.loads((directory / "pooled.json").read_text())
    prefixes = {(item["fixture_sha256"], item["seed"]): item["strata"]["greedy"]
                for item in pooled["comparisons"]}
    trials = len(prefixes)
    # Sample weights for a two-cell difference are +/-1/n, repeated n times each.
    separation = math.sqrt(math.log(2 * trials / ALPHA) / 64)
    audit_concentration = math.log(2 * trials * len(references) / ALPHA) / 2
    results = []
    for index, fixture in enumerate(references["greedy"]):
        for item in fixture["candidates"]:
            baseline = item["run"]
            seed = baseline["config"]["sampling"]["seed"]
            prefix = prefixes[fixture["sha256"], seed]
            side = baseline["unilateral"]["player"]
            assert prefix["unilateral"]["player"] == side
            head = cells_by_choice(prefix["unilateral"])
            full = cells_by_choice(baseline["unilateral"])
            assert head.keys() == full.keys() and len(head) == 2
            assert all(head[choice]["samples"] == 64 and full[choice]["samples"] == 128 for choice in head)
            assert all(all(head[key][field] <= full[key][field]
                           for field in ("wins", "draws", "losses", "truncated"))
                       for key in head)
            margins = [c["mean"] for c in head.values()]
            valid = all(value is not None for value in margins) and not baseline["truncations"]
            observed = abs(margins[0] - margins[1]) if valid else None
            stop = observed is not None and observed > separation
            record = {
                "fixture": Path(fixture["fixture"]).name,
                "fixture_sha256": fixture["sha256"],
                "seed": seed, "chooser": side, "observed_64_margin": observed,
                "would_stop_at_64": stop,
                "baseline_native_ms": baseline["runtime"]["total_ms"],
                "chosen_fixed_work_native_ms": (prefix if stop else baseline)["runtime"]["total_ms"],
            }
            if valid:
                base = dict(zip(full, baseline["unilateral"]["strategy"], strict=True))
                gated = dict(zip(head, prefix["unilateral"]["strategy"], strict=True)) if stop else base
                record.update(baseline_mix=base, staged_mix=gated, audits={})
                for policy, fixtures in references.items():
                    reference = fixtures[index]
                    assert fixture["sha256"] == reference["sha256"]
                    root = reference["reference"]["unilateral"]
                    assert root["player"] == side
                    cells = cells_by_choice(root)
                    if any(cell["mean"] is None for cell in cells.values()):
                        record["audits"][policy] = {"status": "censored"}
                        continue
                    point, interval = utility_difference(cells, base, gated, side, audit_concentration)
                    record["audits"][policy] = {
                        "utility_change": point, "simultaneous_95_interval": interval,
                    }
            results.append(record)
    assert len(results) == trials
    return {"separation_at_64": separation, "alpha": ALPHA, "results": results}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = staged(args.directory)
    with args.output.open("x") as output:
        json.dump(result, output, indent=2, allow_nan=False)
        output.write("\n")
