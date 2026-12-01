#!/usr/bin/env python3
"""Compare frozen Greedy and Tactical replacement mixes on shared terminal references."""

import argparse
import gzip
import json
import math
from pathlib import Path


def load_report(directory, candidate, reference):
    path = directory / f"{candidate}-on-{reference}.json"
    if path.exists():
        return json.loads(path.read_text())
    with gzip.open(path.with_suffix(".json.gz"), "rt", encoding="utf-8") as source:
        return json.load(source)


def utility_difference(cells, baseline, candidate, side, concentration):
    sign = 1 if side == 1 else -1
    difference = {key: (candidate[key] - baseline[key]) * sign for key in cells}
    point = sum(difference[key] * cell["mean"] for key, cell in cells.items())
    radius = math.sqrt(concentration * sum(
        difference[key] ** 2 / cell["samples"] for key, cell in cells.items()
    ))
    return point, [max(-1, point - radius), min(1, point + radius)]


def summarize(directory):
    references = ("greedy", "tactical")
    reports = {(candidate, reference): load_report(directory, candidate, reference)
               for candidate in references for reference in references}
    assert all(report["status"] == "complete" for report in reports.values())
    comparison_count = sum(
        len(fixture["candidates"])
        for reference in references
        for fixture in reports["greedy", reference]["fixtures"]
    )
    concentration = math.log(2 * comparison_count / 0.05) / 2
    comparisons = []
    for reference in references:
        greedy = reports["greedy", reference]["fixtures"]
        tactical = reports["tactical", reference]["fixtures"]
        for g, t in zip(greedy, tactical, strict=True):
            assert g["sha256"] == t["sha256"] and g["reference"]["result_sha256"] == t["reference"]["result_sha256"]
            base = g["reference"]["unilateral"]
            side = base["player"]
            cells = dict(zip(base["choices"], base["player_one_cells"], strict=True))
            for g_item, t_item in zip(g["candidates"], t["candidates"], strict=True):
                g_run, t_run = g_item["run"], t_item["run"]
                seed = g_run["config"]["sampling"]["seed"]
                assert seed == t_run["config"]["sampling"]["seed"]
                record = {
                    "fixture": Path(g["fixture"]).name,
                    "fixture_sha256": g["sha256"],
                    "reference": reference,
                    "seed": seed,
                    "side": side,
                    "greedy_ms": g_run["runtime"]["total_ms"],
                    "tactical_ms": t_run["runtime"]["total_ms"],
                    "greedy_gap": g_item["reference_score"].get("gap"),
                    "tactical_gap": t_item["reference_score"].get("gap"),
                }
                if g_run["truncations"] or t_run["truncations"] or g["reference"]["truncations"]:
                    comparisons.append({**record, "status": "censored"})
                    continue

                def probabilities(run):
                    variant = run["unilateral"]
                    assert variant["player"] == side
                    p = dict(zip(variant["choices"], variant["strategy"], strict=True))
                    assert p.keys() == cells.keys()
                    return p

                gp, tp = probabilities(g_run), probabilities(t_run)
                point, interval = utility_difference(cells, gp, tp, side, concentration)
                comparisons.append({
                    **record,
                    "status": "scored",
                    "chooser_utility_change": point,
                    "simultaneous_95_interval": interval,
                    "greedy_mix": gp,
                    "tactical_mix": tp,
                })
    assert len(comparisons) == comparison_count
    return {
        "comparison_count": comparison_count,
        "method": "Weighted Hoeffding for the utility difference on each shared reference, Bonferroni across fixtures, candidate seeds and references",
        "comparisons": comparisons,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    report = summarize(args.directory)
    with args.output.open("x") as output:
        json.dump(report, output, indent=2, allow_nan=False)
        output.write("\n")
