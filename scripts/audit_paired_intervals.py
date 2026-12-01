#!/usr/bin/env python3
"""Audit fixed-size paired match reports and rare outcome changes."""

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


def binomial_rate_upper(events, pairs, alpha):
    """One-sided Clopper–Pearson upper bound with fixed pair count."""
    if events == 0:
        return -math.expm1(math.log(alpha) / pairs)
    if events == pairs:
        return 1.0

    log_choose = math.lgamma(pairs + 1) - math.lgamma(events + 1) - math.lgamma(pairs - events + 1)
    log_alpha = math.log(alpha)
    low, high = events / pairs, 1.0
    for _ in range(52):
        rate = (low + high) / 2
        if rate == high or rate == low:
            break
        # Sum P(X <= events) relative to its largest term at X = events.
        # Here rate is above the observed fraction, so the terms shrink downward.
        term = total = 1.0
        odds = (1 - rate) / rate
        for index in range(events, 0, -1):
            term *= index * odds / (pairs - index + 1)
            total += term
        log_cdf = (log_choose + events * math.log(rate) + (pairs - events) * math.log1p(-rate)
                   + math.log(total))
        if log_cdf > log_alpha:
            low = rate
        else:
            high = rate
    return high


def outcome_change_bound(candidate, baseline, comparisons):
    affected = sum(
        any(c is None or b is None or c != b for c, b in zip(cp, bp, strict=True))
        for cp, bp in zip(candidate, baseline, strict=True)
    )
    # The paired utility difference is in [-1, 1] and is exactly zero when
    # neither assignment changed or was censored. Its mean is bounded in
    # absolute value by the probability of an affected pair.
    upper = binomial_rate_upper(affected, len(candidate), 0.05 / comparisons)
    return {
        "changed_or_censored_pairs": affected,
        "simultaneous_95_upper_rate": upper,
        "implied_utility_change_interval_95": [-upper, upper],
    }


def analyze(report, digest, include_outcome_change=False):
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
    if include_outcome_change:
        result["outcome_change_method"] = (
            "One-sided Clopper–Pearson on changed or censored side-swapped seed pairs, "
            "Bonferroni simultaneous across this report"
        )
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
        entry = {
            "fixture": case["fixture"], "fixture_sha256": case["fixture_sha256"],
            "opponent": case["opponent"], "pairs": len(lower), "utility_change": estimate,
            "censoring_endpoints": observed, "hoeffding_interval_95": hoeffding,
            "empirical_bernstein_interval_95": bernstein_interval(lower, upper, len(cases)),
        }
        if include_outcome_change:
            entry["outcome_change_bound"] = outcome_change_bound(candidate, baseline, len(cases))
        result["matches"].append(entry)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matches", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--outcome-change-bound", action="store_true",
                        help="Also bound the rate of seed pairs with an outcome change or censoring")
    args = parser.parse_args()
    if args.output.exists():
        parser.error("--output must not already exist")
    report, digest = read_report(args.matches)
    save_report(args.output, analyze(report, digest, args.outcome_change_bound))


if __name__ == "__main__":
    main()
