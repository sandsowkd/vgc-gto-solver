#!/usr/bin/env python3
"""Prepare Batch 003's test inputs from archived mining runs and packed teams."""
import gzip
import json
from pathlib import Path

RAW = Path("research/endgames/raw")
WORK = Path(".cache/endgames/batch-003")
POOL = Path(".cache/reference/ninjask/pools/vgcpastes-regmc.txt")
SOURCES = (
    "batch-001/initial-20261206.jsonl.gz",
    "batch-001/extension-9176451.jsonl.gz",
    "batch-002/general-29028173.jsonl.gz",
    "batch-002/feint-7296132.jsonl.gz",
    "batch-002/encore-9821485.jsonl.gz",
)
DIRECTED_SOURCES = (("steel", "steel-67230729"), ("perish", "perish-2584406"))


def candidates(origin, archive):
    opener = gzip.open if archive.suffix == ".gz" else open
    with opener(archive, "rt") as source:
        for game in map(json.loads, source):
            for root in game.get("roots", []):
                screen = root["screen"]
                choices = [
                    row["choice"]
                    for row in screen["attack_protect"]
                    if row["all_replies_sampled"] and all(
                        t["utility"] == 1 and t["decisions"] <= 3 for t in row["trials"]
                    )
                ]
                if choices:
                    yield {
                        "id": f"{origin}-{game['game']}-{root['decision']}",
                        "provenance": game["team_ids"],
                        "position": root["position"],
                        "choices": choices,
                        "row_count": screen["row_count"],
                        "column_count": screen["column_count"],
                        "forms": root["forms"],
                        "hp": screen["hp"],
                    }


def write_candidate_input(filename, sources):
    with (WORK / filename).open("w") as output:
        for origin, archive in sources:
            for row in candidates(origin, archive):
                output.write(json.dumps(row) + "\n")


def write_steel_pool():
    selected = WORK / "steel-pool"
    selected.mkdir(exist_ok=True)
    ids = Path(f"{POOL}.ids")
    with (selected / POOL.name).open("w") as packed_out, (selected / ids.name).open("w") as id_out:
        for team_id, packed in zip(ids.read_text().splitlines(), POOL.read_text().splitlines(), strict=True):
            sets = [entry.split("|") for entry in packed.split("]")]
            steel = any("SteelRoller" in m[4].split(",") for m in sets)
            rillaboom = any(
                m[0] == "Rillaboom" and set(m[4].split(",")) == {"GrassyGlide", "WoodHammer", "Uturn", "FakeOut"}
                for m in sets
            )
            incineroar = any(
                m[0] == "Incineroar" and "FlareBlitz" in m[4].split(",") and "Protect" not in m[4].split(",")
                for m in sets
            )
            if team_id == "MC307" or (not steel and rillaboom and incineroar):
                packed_out.write(f"{packed}\n")
                id_out.write(f"{team_id}\n")


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    archived = sorted(SOURCES, key=lambda name: Path(name).name)
    write_candidate_input("all.candidates.jsonl", [(Path(f).name.split(".")[0], RAW / f) for f in archived])
    write_candidate_input(
        "directed.candidates.jsonl",
        [(prefix, RAW / "batch-003" / f"{stamp}.jsonl.gz") for prefix, stamp in DIRECTED_SOURCES],
    )
    write_steel_pool()
