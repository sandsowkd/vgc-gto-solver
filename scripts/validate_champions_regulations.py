#!/usr/bin/env python3
"""Compare seeded regulation fixtures to the corresponding pinned Pokémon Showdown."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("showdown_ma", type=Path)
parser.add_argument("showdown_mc", type=Path)
parser.add_argument("showdown_modern", type=Path)
parser.add_argument("--engine", type=Path, default=Path(".cache/reference/ninjask"))
parser.add_argument("--binary", type=Path, default=Path("target/release/vgc-gto-solver"))
args = parser.parse_args()


def pokemon(species, ability, moves, item=None):
    return dict(species=species, ability=ability, moves=moves, item=item, nature="Hardy",
                points=[32, 0, 0, 0, 32, 2])


def pack(team):
    return "]".join("|".join([
        mon["species"], "", mon["item"] or "", mon["ability"], ",".join(mon["moves"]),
        mon["nature"], ",".join(map(str, mon["points"])), "", "", "", "50", "",
    ]) for mon in team)


def relevant_state(state):
    return [[(mon["hp"], mon["status"], [(m["id"], m["pp"], m.get("disabled", False))
                                        for m in mon["moves"]])
             for mon in side["pokemon"]] for side in state["sides"]]


base = [
    [pokemon("Garchomp", "Rough Skin", ["Dragon Claw", "Protect"])],
    [pokemon("Charizard", "Blaze", ["Air Slash", "Protect"])],
]
doubles = [[
    pokemon("Regieleki", "Transistor", ["Thunderbolt", "Protect"], "Choice Specs"),
    pokemon("Regidrago", "Dragon's Maw", ["Dragon Pulse", "Protect"]),
], [
    pokemon("Rotom-Wash", "Levitate", ["Thunderbolt", "Protect"], "Assault Vest"),
    pokemon("Steelix", "Sturdy", ["Heavy Slam", "Protect"]),
]]
def add_partners(teams):
    return [
        [teams[0][0], pokemon("Altaria", "Natural Cure", ["Protect"])],
        [teams[1][0], pokemon("Clefable", "Magic Guard", ["Protect"])],
    ]


attack_and_protect = ["move 1 1, move 1", "move 1 1, move 1"]
fixtures = [
    ("ma", args.showdown_ma, add_partners(base), attack_and_protect),
    ("mb", args.showdown_modern, add_partners(base), attack_and_protect),
    ("mc", args.showdown_mc, add_partners(base), attack_and_protect),
    ("md", args.showdown_modern, add_partners([
        [pokemon("Garchomp", "Rough Skin", ["Dragon Claw", "Protect"], "Choice Band")],
        [pokemon("Charizard", "Blaze", ["Air Slash", "Protect"], "Assault Vest")],
    ]), attack_and_protect),
    ("md", args.showdown_modern, add_partners([
        [pokemon("Steelix", "Sturdy", ["Body Press", "Protect"], "Choice Band")],
        [pokemon("Blastoise", "Torrent", ["Water Pulse", "Protect"], "Choice Specs")],
    ]), attack_and_protect),
    ("md", args.showdown_modern, doubles, ["move 1 1, move 1 2", "move 1 1, move 1 2"]),
]

comparisons = 0
with tempfile.TemporaryDirectory() as temp:
    path = Path(temp) / "position.json"
    for fixture, (reg, showdown, teams, choices) in enumerate(fixtures):
        with Path(f"data/gen9championsvgc2026reg{reg}.json").open() as source:
            fmt = json.load(source)["format"]
        commit = subprocess.check_output(["git", "-C", showdown, "rev-parse", "HEAD"], text=True).strip()
        assert commit == fmt["showdownCommit"], (reg, commit)
        env = dict(os.environ, NINJASK_SHOWDOWN=str(showdown.resolve()))
        with subprocess.Popen(
            ["node", args.engine / "refsim/server.js"], env=env,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
        ) as reference:
            def call(cmd, **kwargs):
                reference.stdin.write(json.dumps(dict(cmd=cmd, id="battle", **kwargs)) + "\n")
                reference.stdin.flush()
                message = json.loads(reference.stdout.readline())
                assert "error" not in message, message
                result = message["result"]
                assert not any(result.get("errors", {}).values()), result.get("errors")
                return result

            for seed in range(8):
                rng = f"sodium,{seed:064x}"
                call("start", format=fmt["id"], seed=rng,
                     p1=dict(name="p1", team=pack(teams[0])), p2=dict(name="p2", team=pack(teams[1])))
                for side, team in enumerate(teams, 1):
                    call("choose", side=f"p{side}", choice="team " + "".join(map(str, range(1, len(team) + 1))))
                position = dict(regulation=f"m-{reg[-1]}", teams=teams, reference_seed=rng)
                path.write_text(json.dumps(position))
                native = json.loads(subprocess.check_output([args.binary, "inspect", path]))
                for side, choice in enumerate(choices):
                    assert choice in [action["choice"] for action in native["actions"][side]], (fixture, side, choice)
                assert relevant_state(call("state")) == relevant_state(native["projection"]), (fixture, seed, "root")
                for side, choice in enumerate(choices, 1):
                    call("choose", side=f"p{side}", choice=choice)
                position["replay"] = [choices]
                path.write_text(json.dumps(position))
                native = json.loads(subprocess.check_output([args.binary, "inspect", path]))["projection"]
                expected = relevant_state(call("state"))
                actual = relevant_state(native)
                assert expected == actual, (fixture, seed, expected, actual)
                call("close")
                comparisons += 2
            reference.stdin.close()
print(f"{len(fixtures)} fixtures, {8 * len(fixtures)} seeded turns, {comparisons} matching HP, status, PP and move availability comparisons")
