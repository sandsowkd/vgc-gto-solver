#!/usr/bin/env python3
"""Freeze first switch overrides from independent replayable games."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

from evaluate_strategy import binary_digest, require, save_report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collector", type=Path, required=True)
    parser.add_argument("--data", type=Path, required=True)
    args = parser.parse_args()
    directory = args.data.resolve()
    protocol = directory / "protocol.json"
    settings = json.loads(protocol.read_text())
    collector_digest = binary_digest(args.collector)
    collection = {"protocol_sha256": hashlib.sha256(protocol.read_bytes()).hexdigest(),
                  "collector_sha256": collector_digest, "rosters": []}
    fixtures = []
    fixture_directory = directory / "audit-fixtures"
    fixture_directory.mkdir()
    for root in settings["opening_fixtures"]:
        opening = Path(root["path"])
        digest = hashlib.sha256(opening.read_bytes()).hexdigest()
        require(digest == root["fixture_sha256"], f"Opening changed: {opening}")
        seeds = [int.from_bytes(hashlib.sha256(
            f"{settings['collection_seed']}/{digest}/{index}".encode()).digest()[:8], "little")
                 for index in range(settings["collection_seeds_per_roster"])]
        require(len(set(seeds)) == len(seeds), "Collection seed collision")
        command = [str(args.collector.resolve()), str(opening)]
        for seed in seeds:
            command.extend(["--seed", str(seed)])
        games = json.loads(subprocess.check_output(command, timeout=90))
        require(binary_digest(args.collector) == collector_digest, "Collector changed")
        require(hashlib.sha256(opening.read_bytes()).hexdigest() == digest, "Opening changed")
        for player in (1, 2):
            attempts = [game for game in games if game["player"] == player]
            require(attempts and [g["seed"] for g in attempts] == seeds[:len(attempts)],
                    "Unexpected collection seed order")
            collected = attempts[-1]
            require(all(g["switch"] is None for g in attempts[:-1]), "Collector skipped an override")
            if collected["switch"] is None:
                require(len(attempts) == len(seeds), "Incomplete collection attempts")
                continue
            override = collected["switch"]
            require(collected["status"] == "collected" and len(override["choices"]) == 2
                    and override["choices"][0] != override["choices"][1],
                    "Invalid captured switch")
            filename = f"{opening.stem}-player-{player}.json"
            path = fixture_directory / filename
            save_report(path, override["position"])
            fixtures.append({
                "fixture": filename, "fixture_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                "source": root["path"], "source_sha256": digest,
                "side": player, "choices": override["choices"], "collection_seed": collected["seed"],
                "turn": override["turn"], "held_out": "holdout" in root["path"],
            })
        collection["rosters"].append({**root, "seeds": seeds, "games": games})
    require(fixtures, "No eligible switch detected")
    save_report(directory / "collection.json", collection)
    save_report(directory / "terminal-audit-settings.json", {**settings, "fixtures": fixtures})


if __name__ == "__main__":
    main()
