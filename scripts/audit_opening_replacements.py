#!/usr/bin/env python3
"""Score recorded opening replacements against frozen unilateral rollout matrices."""

import argparse
from collections import Counter
import gzip
import hashlib
import json
import math
from pathlib import Path

from evaluate_strategy import ROOT, require, save_report


def read_report(path):
    data = path.read_bytes()
    report = json.loads(gzip.decompress(data) if path.suffix == ".gz" else data)
    require(report["status"] == "complete", f"Incomplete report: {path}")
    return report, hashlib.sha256(data).hexdigest()


def score(weights, means, intervals):
    lower = upper = estimate = 0.0
    for weight, mean, (lo, hi) in zip(weights, means, intervals, strict=True):
        estimate += weight * mean
        lower += min(weight * lo, weight * hi)
        upper += max(weight * lo, weight * hi)
    return {"utility": estimate, "interval_95": [lower, upper]}


def reference_cells(record, case, player, choices, log_confidence):
    require(record["sha256"] == case["fixture_sha256"], f"Fixture hash differs for {case['fixture']}")
    reference = record["reference"]
    unilateral = reference["unilateral"]
    require(unilateral["player"] == player and set(unilateral["choices"]) == set(choices),
            f"Reference legal choices differ for {case['fixture']}")
    sampling = reference["config"]["sampling"]
    require(reference["requested_samples_complete"] and reference["truncations"] == 0
            and reference["config"]["budget_ms"] is None, "Reference needs uncensored fixed work")
    cells = dict(zip(unilateral["choices"], unilateral["player_one_cells"], strict=True))
    means, intervals = [], []
    for choice in choices:
        cell = cells[choice]
        count = cell["samples"]
        require(count == sampling["samples_per_cell"] > 0 and cell["truncated"] == 0
                and cell["wins"] + cell["draws"] + cell["losses"] == count,
                "Invalid terminal counts in reference")
        wins = cell["wins"] if player == 1 else cell["losses"]
        mean = (wins + 0.5 * cell["draws"]) / count
        radius = math.sqrt(log_confidence / (2 * count))
        means.append(mean)
        intervals.append([max(0, mean - radius), min(1, mean + radius)])
    return sampling, means, intervals


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matches", required=True, type=Path)
    parser.add_argument("--reference", required=True, action="append", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.output.exists():
        parser.error("--output must not already exist")

    matches, matches_hash = read_report(args.matches)
    references = []
    for path in args.reference:
        data, digest = read_report(path)
        records = {entry["fixture"]: entry for entry in data["fixtures"]}
        require(len(records) == len(data["fixtures"]), "Duplicate reference fixture")
        references.append((digest, records))
    require(matches["matches"], "No matches to audit")
    cells = 0
    for case in matches["matches"]:
        available = sum(case["fixture"] in records for _, records in references)
        require(available, f"No terminal reference for {case['fixture']}")
        cells += available * len(case["baseline"]["opening_replacements"]["choices"])
    log_confidence = math.log(2 * cells / 0.05)
    report = {
        "match_sha256": matches_hash,
        "reference_sha256": [digest for digest, _ in references],
        "arms": {arm: matches[arm] for arm in ("baseline", "candidate")},
        "seed": matches["seed"], "pairs": matches["pairs"],
        "interval_method": "Simultaneous 95% Hoeffding over fixed-count terminal reference cells, conditional on the recorded opening mixes",
        "matches": [],
    }
    for case in matches["matches"]:
        fixture = case["fixture"]
        if (ROOT / fixture).is_file():
            require(hashlib.sha256((ROOT / fixture).read_bytes()).hexdigest() == case["fixture_sha256"],
                    f"Fixture changed: {fixture}")
        baseline = case["baseline"]["opening_replacements"]
        candidate = case["candidate"]["opening_replacements"]
        player, choices = baseline["player"], baseline["choices"]
        require(player in (1, 2) and len(choices) > 1 and len(set(choices)) == len(choices)
                and candidate["player"] == player and candidate["choices"] == choices,
                "The two arms need the same unilateral opening choice list")
        assignment = player - 1
        recorded = (baseline["pair_choices"], candidate["pair_choices"])
        require(all(len(records) == matches["pairs"] for records in recorded), "Missing match pairs")
        require(all(len(pair) == 2 and all(type(index) is int and 0 <= index < len(choices) for index in pair)
                    for records in recorded for pair in records), "Invalid match pairing or choice index")
        require(all(b[1 - assignment] == c[1 - assignment] for b, c in zip(*recorded, strict=True)),
                "Fixed opponent's opening choice changed across arms")
        selected = [[pair[assignment] for pair in records] for records in recorded]
        counts = [Counter(choices[i] for i in indices) for indices in selected]
        weights = [[count[choice] / matches["pairs"] for choice in choices] for count in counts]
        change = [candidate - baseline for baseline, candidate in zip(*weights, strict=True)]
        result = {
            "fixture": fixture, "fixture_sha256": case["fixture_sha256"], "opponent": case["opponent"],
            "player": player, "choices": choices,
            "choice_counts": {arm: [count[choice] for choice in choices]
                              for arm, count in zip(("baseline", "candidate"), counts, strict=True)},
            "different_opening_choices": sum(b != c for b, c in zip(*selected, strict=True)),
            "references": [],
        }
        for digest, records in references:
            if fixture not in records:
                continue
            sampling, means, intervals = reference_cells(records[fixture], case, player, choices, log_confidence)
            require(sampling["seed"] != matches["seed"], "Use an independent terminal reference seed")
            result["references"].append({
                "report_sha256": digest, "policies": sampling["policies"], "seed": sampling["seed"],
                "samples_per_choice": sampling["samples_per_cell"], "action_utilities": means,
                "action_intervals_95": intervals,
                "baseline": score(weights[0], means, intervals),
                "candidate": score(weights[1], means, intervals),
                "change": score(change, means, intervals),
            })
        report["matches"].append(result)
    save_report(args.output, {"status": "complete", **report})


if __name__ == "__main__":
    main()
