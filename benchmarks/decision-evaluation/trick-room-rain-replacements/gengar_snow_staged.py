#!/usr/bin/env python3
"""Evaluate the frozen Gengar–snow replacement stopping-gate holdout."""

import argparse
import gzip
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from exact_stage_256 import ARCHIVE, REFERENCE_POLICIES, SEEDS, compare
from evaluate_strategy import binary_digest, save_report, solve, summarize  # noqa: E402
from staged import ALPHA

COLLECTION = ARCHIVE / "gengar-snow-staged-collection.json.gz"
MANIFEST = ARCHIVE / "gengar-snow-staged-fixtures.sha256"
REFERENCE_SEED = 17199735145617740437


def materialize(directory, *, collection=COLLECTION, manifest_path=MANIFEST, opening="gengar-snow"):
    manifest = {name: digest for digest, name in (
        line.split() for line in manifest_path.read_text().splitlines()
    )}
    fixtures = {}
    with gzip.open(collection, "rt", encoding="utf-8") as source:
        for game in json.load(source):
            name = f"{opening}-{game['seed']}-{'-'.join(game['policies'])}.json"
            if name not in manifest:
                continue
            replay = game["replacement"]
            raw = (json.dumps(replay["position"], indent=2) + "\n").encode()
            assert hashlib.sha256(raw).hexdigest() == manifest[name]
            fixture = directory / name
            fixture.write_bytes(raw)
            fixtures[name] = (fixture, replay)
    assert set(fixtures) == manifest.keys()
    return manifest, fixtures


def run(binary, output):
    digest = binary_digest(binary)
    assert digest == (ARCHIVE / "binaries.sha256").read_text().split()[0]
    with TemporaryDirectory() as temp:
        manifest, fixtures = materialize(Path(temp))
        assert len(fixtures) == 28
        tail_count = 4 * len(fixtures) * len(SEEDS)
        report = {"status": "in_progress", "binary_sha256": digest,
                  "collection_sha256": hashlib.sha256(COLLECTION.read_bytes()).hexdigest(),
                  "manifest_sha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
                  "reference_seed": REFERENCE_SEED, "tail_count": tail_count, "alpha": ALPHA,
                  "fixtures": []}
        save_report(output, report)
        index = 0
        for name, fixture_digest in manifest.items():
            fixture, replay = fixtures[name]
            refs = {policy: summarize(solve(binary, digest, fixture, 4096, REFERENCE_SEED, policy,
                                            2, 120)) for policy in REFERENCE_POLICIES}
            for ref in refs.values():
                assert ref["unilateral"]["player"] == replay["player"]
                assert ref["unilateral"]["choices"] == replay["choices"]
            row = {"fixture": name, "fixture_sha256": fixture_digest, "reference": refs, "seeds": []}
            for seed in SEEDS:
                row["seeds"].append(compare(binary, digest, fixture, seed, None, refs, tail_count, index % 2))
                index += 1
            report["fixtures"].append(row)
            save_report(output, report)
            print(f"{len(report['fixtures'])}/{len(fixtures)} {name}", flush=True)
        report["status"] = "complete"
        save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.output)
