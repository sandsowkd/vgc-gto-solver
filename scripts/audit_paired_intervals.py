#!/usr/bin/env python3
"""Recheck fixed-size paired match reports with empirical Bernstein intervals."""

import argparse
import math
from pathlib import Path
from statistics import fmean, variance

from audit_opening_replacements import read_report
from evaluate_matches import paired_interval
from evaluate_strategy import require, save_report


def paired_endpoints(candidate, baseline):
    lower, upper = [], []
    for candidate_pair, baseline_pair in zip(candidate, baseline, strict=True):
        require(len(candidate_pair) == len(baseline_pair) == 2, "Expected two assignments per pair")
        require(all(value in (0, 0.5, 1, None) for value in (*candidate_pair, *baseline_pair)),
                "Invalid terminal utility")
        bounds = [(0 if c is None else c, 1 if c is None else c,
                   0 if b is None else b, 1 if b is None else b)
                  for c, b in zip(candidate_pair, baseline_pair, strict=True)]
        lower.append(sum(c_low - b_high for c_low, _, _, b_high in bounds) / 2)
        upper.append(sum(c_high - b_low for _, c_high, b_low, _ in bounds) / 2)
    require(lower, "Expected at least one pair")
    return lower, upper


def bernstein_interval(lower, upper, comparisons):
    count = len(lower)
    if count == 1:
        return [-1.0, 1.0]

    # Two tails per comparison. The theorem is for [0, 1], and our
    # paired utility difference is in [-1, 1], so the range term doubles.
    log_confidence = math.log(4 * comparisons / 0.05)

    def radius(values):
        return (math.sqrt(2 * variance(values) * log_confidence / count)
                + 14 * log_confidence / (3 * (count - 1)))

    return [max(-1, fmean(lower) - radius(lower)), min(1, fmean(upper) + radius(upper))]


def analyze(report, digest):
    cases = report["matches"]
    require(cases, "No paired comparisons to audit")
    result = {
        "status": "complete", "source_sha256": digest,
        "baseline": report["baseline"], "candidate": report["candidate"],
        "seed": report["seed"], "confidence": 0.95,
        "method": "Two one-sided empirical Bernstein bounds on paired censoring endpoints, simultaneous across this report",
        "method_reference": "https://arxiv.org/abs/0907.3740",
        "matches": [],
    }
    for case in cases:
        candidate = case["candidate"]["pair_utilities"]
        baseline = case["baseline"]["pair_utilities"]
        require(len(candidate) == len(baseline) == case["candidate"]["side_swapped_pairs"]
                == case["baseline"]["side_swapped_pairs"], "Pair counts differ")
        lower, upper = paired_endpoints(candidate, baseline)
        observed = [fmean(lower), fmean(upper)]
        estimate = observed[0] if lower == upper else None
        original = case["utility_change"]
        require(estimate == original or (estimate is not None and original is not None
                                         and math.isclose(estimate, original, abs_tol=1e-12)),
                "Archive utility does not match pair outcomes")
        hoeffding = paired_interval(candidate, baseline, len(cases))
        require(all(math.isclose(value, archived, abs_tol=1e-12) for value, archived in zip(
            hoeffding, case["paired_change_interval_95"], strict=True)), "Archive interval differs")
        result["matches"].append({
            "fixture": case["fixture"], "fixture_sha256": case["fixture_sha256"],
            "opponent": case["opponent"], "pairs": len(lower), "utility_change": estimate,
            "censoring_endpoints": observed, "hoeffding_interval_95": hoeffding,
            "empirical_bernstein_interval_95": bernstein_interval(lower, upper, len(cases)),
        })
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matches", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.output.exists():
        parser.error("--output must not already exist")
    report, digest = read_report(args.matches)
    save_report(args.output, analyze(report, digest))


if __name__ == "__main__":
    main()
