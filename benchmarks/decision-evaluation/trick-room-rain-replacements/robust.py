#!/usr/bin/env python3
"""Fit a replacement mix against the worst of two sampled continuation models."""

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

PRIOR = Path(__file__).resolve().parents[1] / "replacement-continuation-audit"
sys.path.insert(0, str(PRIOR))
from pooled import cells_by_choice  # noqa: E402
from summarize import load_report, utility_difference  # noqa: E402


def evaluate(directory, binary):
    pooled = json.loads((directory / "pooled.json").read_text())
    refs = {
        policy: {f["sha256"]: f["reference"]["unilateral"]
                 for f in load_report(directory, "greedy", policy)["fixtures"]}
        for policy in ("greedy", "tactical")
    }
    # Compare the new mix against two baselines on each of the two model references.
    comparisons = len(pooled["comparisons"]) * len(refs) * 2
    concentration = math.log(2 * comparisons / 0.05) / 2
    observations = []
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "matrix.json"
        for item in pooled["comparisons"]:
            record = {key: item[key] for key in ("fixture", "fixture_sha256", "seed", "side")}
            if item["status"] != "scored":
                observations.append({**record, "status": "unresolved"})
                continue
            side = item["side"]
            choices = list(item["greedy_mix"])
            strata = [cells_by_choice(item["strata"][policy]["unilateral"]) for policy in refs]
            assert all(set(s) == set(choices) and all(c["samples"] == 64 for c in s.values()) for s in strata)
            values = [[s[choice]["mean"] for s in strata] for choice in choices]
            matrix = values if side == 1 else [[1 - p for p in row] for row in values]
            path.write_text(json.dumps(matrix))
            result = json.loads(subprocess.check_output([str(binary), "matrix", str(path)]))
            mix = dict(zip(choices, result["player1"], strict=True))
            audits = {}
            for policy, fixtures in refs.items():
                root = fixtures[item["fixture_sha256"]]
                assert root["player"] == side
                cells = cells_by_choice(root)
                if any(cell["mean"] is None for cell in cells.values()):
                    audits[policy] = {"status": "censored"}
                    continue
                audits[policy] = {}
                for label in ("greedy_mix", "pooled_mix"):
                    point, interval = utility_difference(cells, item[label], mix, side, concentration)
                    audits[policy][label] = {
                        "chooser_utility_change": point, "simultaneous_95_interval": interval,
                    }
            observations.append({
                **record, "status": "scored", "model_payoffs_by_choice": dict(zip(choices, matrix)),
                "greedy_mix": item["greedy_mix"], "pooled_mix": item["pooled_mix"],
                "robust_mix": mix, "audits": audits,
            })
    return {
        "method": "Maximize the minimum expected chooser utility across the two equally sampled continuation models",
        "simultaneous_comparison_count": comparisons,
        "results": observations,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = evaluate(args.directory, args.binary.resolve())
    with args.output.open("x") as output:
        json.dump(result, output, indent=2, allow_nan=False)
        output.write("\n")
