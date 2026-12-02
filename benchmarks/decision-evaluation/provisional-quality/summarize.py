#!/usr/bin/env python3
"""Summarize matched terminal samples with simultaneous censoring intervals."""

import argparse
from collections import Counter
import gzip
import hashlib
import itertools
import json
from pathlib import Path
from statistics import fmean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from audit_paired_intervals import bernstein_interval  # noqa: E402


REFERENCES = ("greedy", "tactical")
OPENINGS = ("weighted-rain-sand", "gengar-snow")
DEPTH_STAGES = ("depth_8", "depth_96", "full")
BUDGET_STAGES = ("depth_8_single", "depth_8_four", "depth_16_single")
BUDGET_FIXTURES = (*OPENINGS, "trick-room-rain")
PRIOR_STAGES = ("uniform", "prior_weighted")
PRIOR_FIXTURES = ("unequal-rain-sand",)
PROTOCOLS = {
    "terminal": (DEPTH_STAGES, OPENINGS, (1, 29), {"audit_seed": 6512082103729376555}),
    "equal-work": (BUDGET_STAGES, BUDGET_FIXTURES, (23, 73), {"audit_seed": 15677661961700238113}),
    "replies": (DEPTH_STAGES, ("gengar-snow",), (1,),
                {"audit_seed": 17204746616972002019, "selection_seed": 12476982897784155211,
                 "selection_trials": 64}),
    "lineup-replies": (BUDGET_STAGES, BUDGET_FIXTURES, (23, 73),
                       {"audit_seed": 10587028792631191571, "selection_seed": 3318129907823630969,
                        "selection_trials": 64}),
    "shared-replies": (BUDGET_STAGES, BUDGET_FIXTURES, (23, 73),
                       {"audit_seed": 4927223825110397307, "selection_seed": 15458403699634345001,
                        "selection_trials": 256}),
    "asymmetric-prefix": (("depth_8_four", "depth_16_single", "depth_8x16_two"),
                          BUDGET_FIXTURES, (103, 149), {"audit_seed": 8833587423577708841}),
    "asymmetric-replies": (("depth_8_four", "depth_16_single", "depth_8x16_two"),
                           BUDGET_FIXTURES, (103, 149),
                           {"audit_seed": 4545166403582908583, "selection_seed": 9619193552030454139,
                            "selection_trials": 64}),
    "prior-allocation": (PRIOR_STAGES, PRIOR_FIXTURES, (211, 431),
                         {"audit_seed": 11772682419935737683, "selection_seed": 6432393186145031109,
                          "selection_trials": 64}),
    "prior-shortlist": (PRIOR_STAGES, PRIOR_FIXTURES, (211, 431),
                        {"audit_seed": 8076286676440147527, "selection_seed": 15095086209649613461,
                         "selection_trials": 256}),
    "reversed-prior": (PRIOR_STAGES, ("reversed-rain-sand",), (619, 773),
                       {"audit_seed": 13726743892967177237, "selection_seed": 2940842062684514287,
                        "selection_trials": 64}),
}


def validate_selection(selection, draws, arms):
    counts = selection["response_counts"]
    indices = selection.get("candidate_indices", list(range(len(counts))))
    assert counts and len(counts) == len(indices) and indices == sorted(set(indices))
    assert all(len(row) == arms for row in counts)
    assert all(sum(cell.values()) == draws for row in counts for cell in row)
    assert len(selection["selected"]) == len(selection["selected_choices"]) == arms
    for arm, selected in enumerate(selection["selected"]):
        upper = [2 * (row[arm]["wins"] + row[arm]["censored"]) + row[arm]["draws"] for row in counts]
        assert selected == indices[upper.index(min(upper))]


def summarize(report, protocol="terminal"):
    metadata, *audits = (json.loads(line) for line in report.splitlines())
    stages, fixtures, seeds, settings = PROTOCOLS[protocol]
    assert metadata == {"trials": 4096, "max_turns": 256, **settings}
    arms = len(stages)
    contrasts = list(itertools.combinations(range(arms), 2))
    comparisons = len(fixtures) * len(seeds) * len(REFERENCES) * len(contrasts)
    trials = metadata["trials"]
    assert [(a["fixture"], a["fit_seed"]) for a in audits] == list(itertools.product(fixtures, seeds))
    for audit in audits:
        assert tuple(s["stage"] for s in audit["strategies"]) == stages
        assert tuple(r["policy"] for r in audit["references"]) == REFERENCES
        for ref in audit["references"]:
            if protocol == "replies":
                assert len(ref["response_counts"]) == 306
                validate_selection(ref, metadata["selection_trials"], arms)
            if "selections" in ref:
                selections = ref["selections"]
                assert len(selections) == len(audit["prior"]) == len(ref["lineup_counts"])
                assert [s["pair"] for s in selections] == list(range(len(selections)))
                for selected in selections:
                    validate_selection(selected, metadata["selection_trials"], arms)
            outcomes = ref.pop("outcomes")
            assert len(outcomes) == sum(ref["lineup_counts"]) == trials
            assert all(len(pair) == arms and set(pair) <= {0.0, 0.5, 1.0, None} for pair in outcomes)
            counts = [Counter(pair[i] for pair in outcomes) for i in range(arms)]
            ref["counts"] = {stage: {"wins": c[1.0], "draws": c[0.5], "losses": c[0.0], "censored": c[None],
                                     "utility": (c[1.0] + c[0.5] / 2) / trials if c[None] == 0 else None}
                             for stage, c in zip(stages, counts, strict=True)}
            ref["contrasts"] = {}
            for i, j in contrasts:
                lower, upper = [], []
                changed = 0
                for pair in outcomes:
                    a, b = pair[i], pair[j]
                    lower.append((0 if b is None else b) - (1 if a is None else a))
                    upper.append((1 if b is None else b) - (0 if a is None else a))
                    changed += a is not None and b is not None and a != b
                ref["contrasts"][f"{stages[j]}_minus_{stages[i]}"] = {
                    "utility_delta": fmean(lower) if lower == upper else None,
                    "changed_resolved_outcomes": changed,
                    "simultaneous_interval_95": bernstein_interval(lower, upper, comparisons),
                }
    return {"terminal_report_sha256": hashlib.sha256(report).hexdigest(), **metadata,
            "comparisons": comparisons, "audits": audits}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    modes = parser.add_mutually_exclusive_group()
    for protocol in PROTOCOLS:
        if protocol != "terminal":
            modes.add_argument(f"--{protocol}", dest="protocol", action="store_const", const=protocol)
    parser.set_defaults(protocol="terminal")
    args = parser.parse_args()
    report = gzip.decompress(args.report.read_bytes()) if args.report.suffix == ".gz" else args.report.read_bytes()
    print(json.dumps(summarize(report, args.protocol), indent=2))
