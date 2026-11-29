#!/usr/bin/env python3
"""Evaluate the switch policy with independent paired terminal rollouts."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
from statistics import fmean
import subprocess

from audit_paired_intervals import bernstein_interval
from evaluate_strategy import binary_digest, require, save_report


def evaluate(binary, data, raw_path):
    settings_path = data / "terminal-audit-settings.json"
    settings = json.loads(settings_path.read_text())
    comparisons = len(settings["fixtures"]) * len(settings["reference_policies"])
    binary_sha256 = binary_digest(binary)
    settings_sha256 = hashlib.sha256(settings_path.read_bytes()).hexdigest()
    raw = {"status": "in_progress", "settings_sha256": settings_sha256,
           "binary_sha256": binary_sha256, "cases": []}
    summary = {"status": "complete", "settings_sha256": settings_sha256,
               "binary_sha256": binary_sha256, "cases": []}
    used_seeds = set()
    for position in settings["fixtures"]:
        fixture = data / "audit-fixtures" / position["fixture"]
        fix_sha = hashlib.sha256(fixture.read_bytes()).hexdigest()
        require(fix_sha == position["fixture_sha256"], f"Fixture changed: {fixture}")
        for policy in settings["reference_policies"]:
            seed_key = f"{settings['seed']}/{fix_sha}/{policy}".encode()
            seed = int.from_bytes(hashlib.sha256(seed_key).digest()[:8], "little")
            require(seed not in used_seeds, "Reference seed collision")
            used_seeds.add(seed)
            samples = settings["samples_per_case_policy"]
            command = [str(binary), str(fixture), "--player", str(position["side"]),
                       "--reference", policy, "--samples", str(samples), "--seed", str(seed)]
            fixed_choices = position.get("choices")
            if fixed_choices is not None:
                require(len(fixed_choices) == 2, "Expected the two frozen actions")
                command.extend(["--choices", *fixed_choices])
            result = json.loads(subprocess.check_output(command, timeout=90))
            require(binary_digest(binary) == binary_sha256, "Audit executable changed")
            require(hashlib.sha256(fixture.read_bytes()).hexdigest() == fix_sha,
                    f"Fixture changed during audit: {fixture}")
            require(result["seed"] == seed and result["samples"] == samples
                    and result["reference"] == policy and result["player"] == position["side"],
                    "Executable returned different audit settings")
            rows = result["utilities"]
            require(len(rows) == samples and all(len(pair) == 2 and
                    all(value in (0, 0.5, 1, None) for value in pair) for pair in rows),
                    "Invalid terminal utility pairs")
            overrides = sum(count for _, count in result["switches"])
            if fixed_choices is not None:
                require(result["switches"] == [[fixed_choices, samples]] and not result["probe_counts"],
                        "Reference did not use the two fixed actions")
            else:
                require(result["probe_counts"].get("voluntary_switch_overrides", 0) == overrides,
                        "Policy override counts mismatch")
            require(result["reference_rollouts"] == samples + overrides,
                    "Reference rollout counts mismatch")
            lower = [(0 if cand is None else cand) - (1 if base is None else base)
                     for base, cand in rows]
            upper = [(1 if cand is None else cand) - (0 if base is None else base)
                     for base, cand in rows]
            counters = {"baseline": Counter(base for base, _ in rows),
                        "candidate": Counter(cand for _, cand in rows)}
            stats = {
                "fixture": position["fixture"], "fixture_sha256": fix_sha,
                "player": position["side"], "reference": policy, "seed": seed,
                "samples": samples, "switch_overrides": overrides,
                "outcomes": {
                    arm: {"wins": counts[1], "losses": counts[0], "draws": counts[0.5],
                          "censored": counts[None]} for arm, counts in counters.items()
                },
                "utility_change": fmean(lower) if lower == upper else None,
                "censoring_endpoints": [fmean(lower), fmean(upper)],
                "empirical_bernstein_interval_95": bernstein_interval(lower, upper, comparisons),
                "reference_rollouts": result["reference_rollouts"],
                "probe_counts": result["probe_counts"],
                "runtime_ms": result["runtime_ms"],
            }
            raw["cases"].append({"fixture": position["fixture"], **result})
            summary["cases"].append(stats)
            save_report(raw_path, raw)
            print(f"{fixture.name} vs {policy}: {overrides} switches, "
                  f"utility change {stats['utility_change']}", flush=True)
    raw["status"] = "complete"
    save_report(raw_path, raw)
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--data", type=Path, required=True)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--summary", type=Path, required=True)
    args = parser.parse_args()
    if args.raw.exists() or args.summary.exists():
        parser.error("Output paths must be new")
    result = evaluate(args.binary.resolve(), args.data, args.raw)
    save_report(args.summary, result)


if __name__ == "__main__":
    main()
