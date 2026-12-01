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


def summarize(report, *, equal_work=False, replies=False):
    metadata, *audits = (json.loads(line) for line in report.splitlines())
    stages, seeds = ("depth_8", "depth_96", "full"), (1, 29)
    fixtures = OPENINGS
    expected = {"audit_seed": 6512082103729376555, "trials": 4096, "max_turns": 256}
    if equal_work:
        stages, seeds = ("depth_8_single", "depth_8_four", "depth_16_single"), (23, 73)
        fixtures = (*OPENINGS, "trick-room-rain")
        expected["audit_seed"] = 15677661961700238113
    if replies:
        fixtures, seeds = ("gengar-snow",), (1,)
        expected.update(audit_seed=17204746616972002019, selection_seed=12476982897784155211,
                        selection_trials=64)
    assert metadata == expected
    comparisons = len(fixtures) * len(seeds) * len(REFERENCES) * 3
    trials = metadata["trials"]
    assert [(a["fixture"], a["fit_seed"]) for a in audits] == list(itertools.product(fixtures, seeds))
    for audit in audits:
        assert tuple(s["stage"] for s in audit["strategies"]) == stages
        assert tuple(r["policy"] for r in audit["references"]) == REFERENCES
        for ref in audit["references"]:
            if replies:
                fit_counts = ref["response_counts"]
                assert len(fit_counts) == 306 and all(len(row) == 3 for row in fit_counts)
                assert all(sum(cell.values()) == metadata["selection_trials"] for row in fit_counts for cell in row)
                for arm, selected in enumerate(ref["selected"]):
                    upper = [2 * (row[arm]["wins"] + row[arm]["censored"]) + row[arm]["draws"]
                             for row in fit_counts]
                    assert selected == upper.index(min(upper))
            outcomes = ref.pop("outcomes")
            assert len(outcomes) == sum(ref["lineup_counts"]) == trials
            assert all(len(pair) == 3 and set(pair) <= {0.0, 0.5, 1.0, None} for pair in outcomes)
            counts = [Counter(pair[i] for pair in outcomes) for i in range(3)]
            ref["counts"] = {stage: {"wins": c[1.0], "draws": c[0.5], "losses": c[0.0], "censored": c[None],
                                     "utility": (c[1.0] + c[0.5] / 2) / trials if c[None] == 0 else None}
                             for stage, c in zip(stages, counts, strict=True)}
            ref["contrasts"] = {}
            for i, j in itertools.combinations(range(3), 2):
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
    modes.add_argument("--equal-work", action="store_true")
    modes.add_argument("--replies", action="store_true")
    args = parser.parse_args()
    report = gzip.decompress(args.report.read_bytes()) if args.report.suffix == ".gz" else args.report.read_bytes()
    print(json.dumps(summarize(report, equal_work=args.equal_work, replies=args.replies), indent=2))
