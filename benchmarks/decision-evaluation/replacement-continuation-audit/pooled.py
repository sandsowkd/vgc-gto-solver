#!/usr/bin/env python3
"""Evaluate 64+64 pooled continuation rollouts at the 128-rollout budget."""

import argparse
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from summarize import load_report, utility_difference

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from evaluate_strategy import binary_digest, solve, summarize  # noqa: E402

TACTICAL_SEED_XOR = 0x51A7DED24F00B5


def cells_by_choice(unilateral):
    return dict(zip(unilateral["choices"], unilateral["player_one_cells"], strict=True))


def fit_mix(binary, path, cells, side):
    values = [cell["mean"] for cell in cells.values()]
    path.write_text(json.dumps([[v] for v in values] if side == 1 else [values]))
    result = json.loads(subprocess.check_output([str(binary), "matrix", str(path)], cwd=ROOT))
    return dict(zip(cells, result[f"player{side}"], strict=True))


def evaluate(directory, binary):
    references = {policy: load_report(directory, "greedy", policy)["fixtures"]
                  for policy in ("greedy", "tactical")}
    fixtures = references["greedy"]
    paths = dict(line.split(maxsplit=1) for line in (directory / "fixtures.sha256").read_text().splitlines())
    comparison_count = len(references) * sum(len(f["candidates"]) for f in fixtures)
    concentration = math.log(2 * comparison_count / 0.05) / 2
    digest = binary_digest(binary)
    report = {"binary_sha256": digest, "samples_per_policy": 64,
              "tactical_seed_xor": TACTICAL_SEED_XOR, "comparisons": []}
    with TemporaryDirectory() as tmp:
        matrix_path = Path(tmp) / "matrix.json"
        for index, fixture in enumerate(fixtures):
            position = ROOT / paths[fixture["sha256"]]
            assert hashlib.sha256(position.read_bytes()).hexdigest() == fixture["sha256"]
            for raw in fixture["candidates"]:
                baseline = raw["run"]
                seed = baseline["config"]["sampling"]["seed"]
                side = baseline["unilateral"]["player"]
                baseline_cells = cells_by_choice(baseline["unilateral"])
                baseline_mix = dict(zip(baseline_cells, baseline["unilateral"]["strategy"], strict=True))
                assert fit_mix(binary, matrix_path, baseline_cells, side) == baseline_mix

                strata = {
                    policy: summarize(solve(binary, digest, position, 64, sample_seed, policy, 2, 90))
                    for policy, sample_seed in (("greedy", seed), ("tactical", seed ^ TACTICAL_SEED_XOR))
                }
                observation = {"fixture": Path(fixture["fixture"]).name,
                               "fixture_sha256": fixture["sha256"], "seed": seed, "side": side,
                               "strata": strata, "greedy_mix": baseline_mix}
                if any(s["truncations"] for s in strata.values()):
                    report["comparisons"].append({**observation, "status": "censored"})
                    continue

                g, t = [cells_by_choice(arm["unilateral"]) for arm in strata.values()]
                assert g.keys() == t.keys() == baseline_cells.keys()
                pooled = {}
                for choice in baseline_cells:
                    wins = g[choice]["wins"] + t[choice]["wins"]
                    draws = g[choice]["draws"] + t[choice]["draws"]
                    samples = g[choice]["samples"] + t[choice]["samples"]
                    assert samples == baseline_cells[choice]["samples"] == 128
                    pooled[choice] = {"mean": (wins + 0.5 * draws) / samples}
                candidate_mix = fit_mix(binary, matrix_path, pooled, side)
                audited = {}
                for policy, positions in references.items():
                    assert positions[index]["sha256"] == fixture["sha256"]
                    reference = positions[index]["reference"]["unilateral"]
                    assert reference["player"] == side
                    cells = cells_by_choice(reference)
                    point, bounds = utility_difference(cells, baseline_mix, candidate_mix, side, concentration)
                    audited[policy] = {"chooser_utility_change": point, "simultaneous_95_interval": bounds}
                report["comparisons"].append({**observation, "status": "scored",
                                               "pooled_mix": candidate_mix, "audited": audited})
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    report = evaluate(args.directory, args.binary.resolve())
    with args.output.open("x") as output:
        json.dump(report, output, indent=2, allow_nan=False)
        output.write("\n")
