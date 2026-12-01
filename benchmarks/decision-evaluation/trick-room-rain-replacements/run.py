#!/usr/bin/env python3
"""Replay the frozen collection and run the pure and pooled replacement audit."""

import argparse
import gzip
import hashlib
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PRIOR = Path(__file__).resolve().parents[1] / "replacement-continuation-audit"
REFERENCE_SEED = 291509317854391387


def materialize(collection, directory, binary):
    games = json.loads(gzip.decompress(collection.read_bytes()))
    assert Counter(game["seed"] for game in games) == dict.fromkeys(range(602360041, 602360073), 2)
    assert len({(game["seed"], tuple(game["policies"])) for game in games}) == len(games)

    counts = Counter(game["status"] for game in games)
    fixtures = directory / "positions"
    fixtures.mkdir()
    hashes = []
    for game in games:
        replacement = game["replacement"]
        assert (replacement is not None) == (game["status"] == "collected")
        if not replacement:
            continue

        policies = "-".join(game["policies"])
        fixture = fixtures / f"trick-room-rain-{game['seed']}-{policies}.json"
        payload = (json.dumps(replacement["position"], indent=2) + "\n").encode()
        fixture.write_bytes(payload)
        inspect = json.loads(subprocess.check_output([str(binary), "inspect", str(fixture)], cwd=ROOT))
        actions = [[action["choice"] for action in side] for side in inspect["actions"]]
        chooser = replacement["player"] - 1
        assert actions[chooser] == replacement["choices"] and len(actions[chooser]) == 2
        assert len(actions[1 - chooser]) == 1
        hashes.append((hashlib.sha256(payload).hexdigest(), fixture))

    assert hashes
    (directory / "fixtures.sha256").write_text("".join(f"{digest}  {p}\n" for digest, p in hashes))
    print(f"Collection {dict(counts)} with {len({h for h, _ in hashes})} unique replays", flush=True)
    return [p for _, p in hashes]


def run(binary, directory, collection):
    directory.mkdir(parents=True, exist_ok=False)
    fixtures = materialize(collection, directory, binary)
    args = [argument for fixture in fixtures for argument in ("--fixture", str(fixture))]
    for reference in ("greedy", "tactical"):
        for candidate in ("greedy", "tactical"):
            output = directory / f"{candidate}-on-{reference}.json"
            with output.with_suffix(".log").open("x") as log:
                subprocess.run([
                    sys.executable, str(ROOT / "scripts/evaluate_strategy.py"), "--profile", "deep",
                    "--binary", str(binary), "--samples", "128", "--reference-samples", "4096",
                    "--reference-seed", str(REFERENCE_SEED), "--threads", "2", "--policy", candidate,
                    "--reference-policy", reference, *args, "--output", str(output),
                ], cwd=ROOT, stdout=log, check=True)
            print(f"Completed {output.name}", flush=True)
    subprocess.run([
        sys.executable, str(PRIOR / "summarize.py"), str(directory), str(directory / "comparison.json"),
    ], cwd=ROOT, check=True)
    subprocess.run([
        sys.executable, str(PRIOR / "pooled.py"), str(directory), str(binary),
        str(directory / "pooled.json"),
    ], cwd=ROOT, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    run(args.binary.resolve(), args.output.resolve(), Path(__file__).with_name("collection.json.gz"))
