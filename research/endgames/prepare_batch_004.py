#!/usr/bin/env python3
"""Select published-set replay positions for the all-opening horizon screen."""
import gzip
import json
from pathlib import Path

from prepare_batch_003 import candidates

RAW = Path("research/endgames/raw")
WORK = Path(".cache/endgames/batch-004")
NEW_RUNS = ("quickguard-1042302", "icywind-3104456", "snarl-7194602")
STRONGER_SCREEN = {
    "encore-9821485-3089-6",
    "extension-9176451-13459-6",
    "extension-9176451-14719-7",
    "extension-9176451-14897-5",
    "general-29028173-1060-4",
    "general-29028173-10432-8",
    "steel-5019-6",
}


def lines(file):
    if file.suffix == ".gz":
        return gzip.open(file, "rt")
    return file.open()


def eligible_ids():
    for name in ("archived-horizon", "directed-horizon"):
        with lines(RAW / "batch-003" / f"{name}.jsonl.gz") as source:
            for row in map(json.loads, source):
                if any(r["passed"] and r["choice"] != row["greedy"] for r in row["rows"]):
                    yield row["id"]


def old_candidates():
    keep = set(eligible_ids())
    for name in ("all.candidates.jsonl", "directed.candidates.jsonl"):
        with (WORK.parent / "batch-003" / name).open() as source:
            for row in map(json.loads, source):
                if row["id"] in keep:
                    yield row


def new_candidates():
    for name in NEW_RUNS:
        archive = RAW / "batch-004" / f"{name}.jsonl.gz"
        if not archive.is_file():
            archive = WORK / f"{name}.jsonl"
        yield from candidates(name, archive)


def deeper_candidates():
    for row in old_candidates():
        if row["id"] in STRONGER_SCREEN:
            if row["id"] == "steel-5019-6":
                row["choices"].append("move 3 2, move 2 1")
            yield row


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    for name, rows in (("archived", old_candidates()), ("fresh", new_candidates()),
                       ("shortlist-16", deeper_candidates())):
        with (WORK / f"{name}.candidates.jsonl").open("w") as out:
            for row in rows:
                print(json.dumps(row), file=out)
