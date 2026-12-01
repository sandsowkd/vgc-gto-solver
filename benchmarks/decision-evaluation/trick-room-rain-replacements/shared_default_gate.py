#!/usr/bin/env python3
"""Audit a shared 96-sample threshold and a new Rain–sand holdout."""

import argparse
import gzip
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from exact_stage_256 import ARCHIVE, REFERENCE_POLICIES, SEEDS, compare
from evaluate_strategy import binary_digest, save_report, solve, summarize  # noqa: E402
from gengar_snow_continuation import audit
from gengar_snow_staged import materialize
from pooled import cells_by_choice  # noqa: E402
from staged import ALPHA, exact_utility_interval
from summarize import load_report  # noqa: E402

TAIL_COUNT = 768
UTILITY_COMPARISONS = 384
REFERENCE_SEED = 15262817190401693319
COLLECTION = ARCHIVE / "rain-sand-default-collection.json.gz"
MANIFEST = ARCHIVE / "rain-sand-default-fixtures.sha256"


def load(path):
    raw = path.read_bytes()
    return json.loads(gzip.decompress(raw)), hashlib.sha256(raw).hexdigest()


def reevaluate_archives(native, default):
    snow, _ = load(ARCHIVE / "gengar-snow-stage-256.json.gz")
    references = {
        "trick-room-rain": {p: {r["sha256"]: r["reference"] for r in load_report(ARCHIVE, "greedy", p)["fixtures"]}
                           for p in REFERENCE_POLICIES},
        "gengar-snow": {p: {r["fixture_sha256"]: r["reference"][p] for r in snow["fixtures"]}
                        for p in REFERENCE_POLICIES},
    }
    reports = []
    for suite, native_suite in zip(default["suites"], native["suites"], strict=True):
        name = suite["suite"]
        assert name == native_suite["suite"] and TAIL_COUNT >= suite["tail_count"]
        rows = []
        for row, measured in zip(suite["fixtures"], native_suite["fixtures"], strict=True):
            digest = row["fixture_sha256"]
            assert row["fixture"] == measured["fixture"] and digest == measured["fixture_sha256"]
            refs = {p: references[name][p][digest] for p in REFERENCE_POLICIES}
            cases = []
            for case, sample in zip(row["seeds"], measured["seeds"], strict=True):
                assert case["seed"] == sample["seed"]
                root = case["prefix"]["unilateral"]
                cells = cells_by_choice(root)
                intervals = {k: exact_utility_interval(c, ALPHA / TAIL_COUNT) for k, c in cells.items()}
                first, second = intervals.values()
                stop = case["prefix"]["truncations"] == 0 and (first[0] > second[1] or second[0] > first[1])
                assert not stop or case["would_stop_at_96"] and sample["stopped_at_96"]
                timing = sample["timings"]
                mixes = {a: timing[0][a]["interactive_strategy"] for a in ("fixed", "staged")}
                assert all(timing[1][a]["interactive_strategy"] == m for a, m in mixes.items())
                base = dict(zip(cells, mixes["fixed"], strict=True))
                selected = dict(zip(cells, mixes["staged" if stop else "fixed"], strict=True))
                cases.append({"seed": case["seed"], "would_stop_at_96": stop,
                              "fixed_mix": base, "selected_mix": selected, "prefix_intervals": intervals,
                              "audits": audit(refs, root["player"], base, selected, UTILITY_COMPARISONS)})
            rows.append({"fixture": row["fixture"], "fixture_sha256": digest, "seeds": cases})
        reports.append({"suite": name, "fixtures": rows})
    return reports


def run(binary, output):
    digest = binary_digest(binary)
    assert digest == (ARCHIVE / "binaries.sha256").read_text().split()[0]
    native, native_hash = load(ARCHIVE / "native-default-budget.json.gz")
    default, default_hash = load(ARCHIVE / "default-budget-staged.json.gz")
    assert native["status"] == default["status"] == "complete" and native["baseline_sha256"] == default_hash
    report = {"status": "in_progress", "binary_sha256": digest, "tail_count": TAIL_COUNT,
              "reference_seed": REFERENCE_SEED, "utility_comparisons_per_suite": UTILITY_COMPARISONS,
              "native_sha256": native_hash, "default_sha256": default_hash,
              "collection_sha256": hashlib.sha256(COLLECTION.read_bytes()).hexdigest(),
              "manifest_sha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
              "previous_suites": reevaluate_archives(native, default), "holdout": []}
    save_report(output, report)
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        manifest, fixtures = materialize(directory, collection=COLLECTION, manifest_path=MANIFEST, opening="rain-sand")
        assert 0 < len(fixtures) <= 64
        configuration = directory / "alternating.json"
        configuration.write_text(json.dumps({"solver": {"algorithm": "alternating_rm_plus"}}))
        index = 0
        for name, fixture_digest in manifest.items():
            fixture, replay = fixtures[name]
            refs = {p: summarize(solve(binary, digest, fixture, 4096, REFERENCE_SEED, p, 2, 120))
                    for p in REFERENCE_POLICIES}
            for ref in refs.values():
                assert ref["unilateral"]["choices"] == replay["choices"]
                assert ref["unilateral"]["player"] == replay["player"]
            cases = []
            for seed in SEEDS:
                cases.append(compare(binary, digest, fixture, seed, configuration, refs, TAIL_COUNT,
                                     index % 2, budgets=(96, 128)))
                index += 1
            report["holdout"].append({"fixture": name, "fixture_sha256": fixture_digest,
                                      "reference": refs, "seeds": cases})
            save_report(output, report)
            print(f"{len(report['holdout'])}/{len(fixtures)} {name}", flush=True)
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.output)
