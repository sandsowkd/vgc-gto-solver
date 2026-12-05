# VGC GTO Solver (work in progress)

**Play out the late-game turns that decide a Pokémon Champions VGC match.**

Set up a position, compare what your two Pokémon can do together, and replay the
opponent’s reply. It’s a way to study the turns where a Protect, a switch, or one
extra turn of weather changes how you win.

Built for **Pokémon Champions Regulation Set M-C**. I haven’t updated it for later
regulation sets; I’ll get around to that if I find the time.

**[Open the solver](https://huangjeremy.com/vgc)** · **[Try this doubles endgame][forced-win]** · **[Compare leads and reserves](https://huangjeremy.com/vgc-draft)**

[![Excadrill and Hawlucha facing Tyranitar and Mega Gallade, with double Protect leading the solved joint strategies](docs/media/doubles-endgame.jpg)][forced-win]

## Try a forced win

[Open the doubles position][forced-win]: **Excadrill + Hawlucha vs. Tyranitar +
Mega Gallade**, with no reserves. Trick Room has **one turn left** and sand has
**two**. This is an authored puzzle with known sets, not a recreated tournament game.

| Your side | Opponent |
| --- | --- |
| Excadrill · 150/187 HP · Sand Rush · Life Orb | Tyranitar · 140/207 HP · Sand Stream · Life Orb |
| Hawlucha · 90/155 HP · Unburden · Sitrus Berry | Mega Gallade · 105/145 HP · Inner Focus · Galladite |

Attacking looks good: Earthquake threatens both foes, Hawlucha avoids the friendly
hit, and Close Combat threatens Tyranitar. But **Low Kick into Excadrill + Psycho
Cut into Hawlucha** moves first under Trick Room and KOs both before their ordinary
attacks land. Feint alone does too little damage to save that immediate attack.

The clean winning line is:

1. **Protect both Pokémon.** Trick Room expires, one sand turn remains, and
   Gallade drops from 105 to 96 HP. These are first Protects, so there is no
   consecutive-Protect gamble.
2. **Hawlucha uses Feint into Tyranitar; Excadrill uses Earthquake.** If Tyranitar
   Protects and Gallade uses Wide Guard, Feint into Tyranitar removes **both**
   its Protect and its side's Wide Guard. You don't have to Feint the guard user.
   Feint into Gallade would leave Tyranitar's Protect intact.
3. **Sand Rush supplies the finish.** Excadrill's effective Speed is 280, ahead
   of Gallade's 178; without sand, Excadrill's 140 would be slower. Earthquake
   KOs both, and Hawlucha's Flying type keeps the friendly spread hit harmless.

What about **Shadow Sneak** before Earthquake? Its highest critical roll does
73 damage to Excadrill's 150 HP. Even after Life Orb recoil, Excadrill survives.
Earthquake's lowest spread rolls are 174 into Tyranitar and 99 into Gallade,
so even the worst rolls finish both after that sand chip. If the opponent
knocks out its own Tyranitar on turn one, Feint the surviving Gallade instead.

With [these exact sets and field](examples/doubles-sand-trick-room.json), that
policy guarantees the win within two turns in the pinned mechanics. The
[checkable certificate](benchmarks/project-notes/doubles-sand-trick-room-certificate.json)
uses all 16 normal and all 16 critical damage rolls, move priority, speed order,
and guard removal. A separate stress check covered 336,640 finishing reply pairs
across 64 seeded streams without a failure, including friendly targets.
[Reference checks](benchmarks/project-notes/doubles-sand-trick-room-reference.json)
also matched 1,268 playthroughs against pinned Pokémon Showdown.

The guarantee comes from those damage bounds and the move interactions; seeded
wins by themselves do not prove it. The app still estimates its root matrix with
fixed heuristic follow-ups. With **96 samples per action pair**, it strongly
prefers double Protect; its displayed percentages are sampled estimates.
[Play through the two-turn finish][forced-replay], or change a reply in Turn Explorer.

```sh
cargo run --locked --release --example verify_doubles_line
bash scripts/setup-reference.sh
node scripts/verify_doubles_reference.mjs
```

## Try a sand endgame

Tyranitar and Excadrill are facing Mega Gardevoir and Incineroar. Sand has two
turns left. Do you attack while Excadrill still has Sand Rush, or use both
Protects to get another round of sand damage?

1. **Solve the position.** Compare double Protect with an attacking line in the
   joint strategy table. **Utility** is the estimated result against the
   opponent’s strategy, with half credit for draws. **Worst case** shows how the
   same move pair fares against its strongest modeled reply.
2. **Play the reply you’re worried about.** Click a row to load both sides’
   actions into Turn Explorer. Change the opponent’s moves if you want to test a
   different reply, then click **Advance** to see damage, Protect, and sand
   resolve in order.
3. **Go back and try the other line.** **Back** restores the previous decision,
   solution, and inputs during the playthrough. Replay with the same seed or
   choose manual outcomes such as a miss or flinch.

The recorded solve gave double Protect and double-targeting Incineroar about
82% utility each. Against each line’s strongest modeled reply, double Protect
held about 81% utility, compared with 20% for the attack. In the replay, Protect
blocks Flare Blitz and sand chips both opponents. Try **96 samples per action
pair** in **Advanced solver settings** to reproduce the solve. [Open the example board][endgame].

## Where I use it

| Situation | What to check |
| --- | --- |
| **A knockout leaves two possible switch-ins.** | Solve the replacement decision. Which reserve gives you a route to the next knockout, and which one folds to the opponent’s strongest reply? |
| **You lost a turn and want to know why.** | Recreate the board and replay the turn with the same hits, misses, or flinches. Then change your move or the opponent’s reply and see what it takes for the other line to work. |
| **You know the leads but haven’t seen the back two.** | Enter four possible Player 2 reserves and weight the two-Pokémon pairs. Check whether your play still makes sense across the lineups you think they brought. |
| **You’re preparing for a matchup.** | Enter both six-Pokémon rosters in VGC Draft. Compare which four to bring and which two to lead, then explore a specific opening in the solver. |

## What happened on ladder

I used the solver on a **13–1 run to Master Ball 4**. I found it less useful at
higher ratings. If I have a strong read on how someone plays, I’d probably take
the exploitative line. It would take a lot more ladder games to know how much the
solver helps there.

My favorite use is late in the game, when I can count the turns left on the
field and need to find a direct win condition. Early turns can have so many
plausible replies that the number of simulated games gets expensive on the
battle clock.

## What the solve can tell you

1. The battle engine enumerates legal choices for both sides, including
   each pair of moves, targets, and switches.
2. It samples games from each evaluated pair of choices. Fixed policies make
   the decisions on later turns.
3. It estimates an equilibrium for the current decision from those results.
   A small Nash gap describes convergence on that estimated matrix. A full-battle
   equilibrium would have to account for later decisions as well.

The default web budget is 30 seconds. A provisional solution covers the actions
the solver could evaluate together so far. Unknown-reserve results depend on
the sets and weights you enter, and the choice of follow-up policy can change
which lines look good. See the [solver method](docs/algorithms.md) and the
[playing-strength experiments](docs/strategy-evaluation.md) for the details.

## Run locally

Use Rust 1.100.0 and Node 24 LTS.

```sh
git clone https://github.com/sandsowkd/vgc-gto-solver.git
cd vgc-gto-solver
npm ci
npm run dev
```

Open [the local solver](http://127.0.0.1:5173) or
[local VGC Draft](http://127.0.0.1:5173/vgc-draft). The first run builds the native
Rust backend.

| Guide | What’s inside |
| --- | --- |
| [Web app](docs/web-app.md) | Teams, imports, manual outcomes, API, and deployment |
| [Command line](docs/cli.md) | Position JSON, replay inputs, configuration, and verification |
| [Benchmarks](docs/benchmarks.md) | Measured runtime, sampling uncertainty, and policy comparisons |
| [Project progress](PROGRESS.md) | Experiments, results, and production verification |

## Credits

Battle mechanics use the [pinned Ninjask simulator](docs/simulator-research.md).
Sets, usage data, artwork, and dependencies are credited in the
[data provenance](docs/ui-research-and-data.md) and
[third-party notices](THIRD_PARTY_NOTICES.md).

[endgame]: https://huangjeremy.com/vgc#position=%7B%22position%22%3A%7B%22teams%22%3A%5B%5B%7B%22species%22%3A%22Tyranitar%22%2C%22ability%22%3A%22Sand%20Stream%22%2C%22moves%22%3A%5B%22Crunch%22%2C%22Protect%22%5D%2C%22item%22%3A%22Chople%20Berry%22%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B32%2C32%2C0%2C0%2C2%2C0%5D%2C%22hp%22%3A54%7D%2C%7B%22species%22%3A%22Excadrill%22%2C%22ability%22%3A%22Sand%20Rush%22%2C%22moves%22%3A%5B%22Iron%20Head%22%2C%22High%20Horsepower%22%2C%22Protect%22%5D%2C%22item%22%3A%22Focus%20Sash%22%2C%22nature%22%3A%22Jolly%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A75%7D%5D%2C%5B%7B%22species%22%3A%22Gardevoir%22%2C%22ability%22%3A%22Trace%22%2C%22moves%22%3A%5B%22Hyper%20Voice%22%2C%22Protect%22%5D%2C%22item%22%3A%22Gardevoirite%22%2C%22nature%22%3A%22Modest%22%2C%22points%22%3A%5B32%2C0%2C0%2C32%2C2%2C0%5D%2C%22hp%22%3A57%2C%22mega_evolved%22%3Atrue%7D%2C%7B%22species%22%3A%22Incineroar%22%2C%22ability%22%3A%22Intimidate%22%2C%22moves%22%3A%5B%22Flare%20Blitz%22%2C%22Protect%22%5D%2C%22item%22%3A%22Sitrus%20Berry%22%2C%22nature%22%3A%22Careful%22%2C%22points%22%3A%5B32%2C2%2C0%2C0%2C32%2C0%5D%2C%22hp%22%3A46%7D%5D%5D%2C%22seed%22%3A41%2C%22field%22%3A%7B%22weather%22%3A%22sandstorm%22%2C%22weather_turns%22%3A2%2C%22terrain%22%3Anull%2C%22terrain_turns%22%3A0%2C%22trick_room%22%3A0%7D%7D%2C%22history%22%3A%5B%5D%7D

[forced-win]: https://huangjeremy.com/vgc#position=%7B%22position%22%3A%7B%22teams%22%3A%5B%5B%7B%22species%22%3A%22Excadrill%22%2C%22ability%22%3A%22Sand%20Rush%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22Earthquake%22%2C%22Iron%20Head%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A150%7D%2C%7B%22species%22%3A%22Hawlucha%22%2C%22ability%22%3A%22Unburden%22%2C%22item%22%3A%22Sitrus%20Berry%22%2C%22moves%22%3A%5B%22Feint%22%2C%22Close%20Combat%22%2C%22Acrobatics%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Jolly%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A90%7D%5D%2C%5B%7B%22species%22%3A%22Tyranitar%22%2C%22ability%22%3A%22Sand%20Stream%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22Low%20Kick%22%2C%22Crunch%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B32%2C32%2C0%2C0%2C2%2C0%5D%2C%22hp%22%3A140%7D%2C%7B%22species%22%3A%22Gallade%22%2C%22ability%22%3A%22Sharpness%22%2C%22item%22%3A%22Galladite%22%2C%22mega_evolved%22%3Atrue%2C%22moves%22%3A%5B%22Wide%20Guard%22%2C%22Close%20Combat%22%2C%22Psycho%20Cut%22%2C%22Shadow%20Sneak%22%5D%2C%22nature%22%3A%22Jolly%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A105%7D%5D%5D%2C%22field%22%3A%7B%22weather%22%3A%22sandstorm%22%2C%22weather_turns%22%3A2%2C%22trick_room%22%3A1%7D%2C%22seed%22%3A41%7D%2C%22history%22%3A%5B%5D%7D

[forced-replay]: https://huangjeremy.com/vgc#position=%7B%22position%22%3A%7B%22teams%22%3A%5B%5B%7B%22species%22%3A%22Excadrill%22%2C%22ability%22%3A%22Sand%20Rush%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22Earthquake%22%2C%22Iron%20Head%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A150%7D%2C%7B%22species%22%3A%22Hawlucha%22%2C%22ability%22%3A%22Unburden%22%2C%22item%22%3A%22Sitrus%20Berry%22%2C%22moves%22%3A%5B%22Feint%22%2C%22Close%20Combat%22%2C%22Acrobatics%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Jolly%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A90%7D%5D%2C%5B%7B%22species%22%3A%22Tyranitar%22%2C%22ability%22%3A%22Sand%20Stream%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22Low%20Kick%22%2C%22Crunch%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B32%2C32%2C0%2C0%2C2%2C0%5D%2C%22hp%22%3A140%7D%2C%7B%22species%22%3A%22Gallade%22%2C%22ability%22%3A%22Sharpness%22%2C%22item%22%3A%22Galladite%22%2C%22mega_evolved%22%3Atrue%2C%22moves%22%3A%5B%22Wide%20Guard%22%2C%22Close%20Combat%22%2C%22Psycho%20Cut%22%2C%22Shadow%20Sneak%22%5D%2C%22nature%22%3A%22Jolly%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A105%7D%5D%5D%2C%22field%22%3A%7B%22weather%22%3A%22sandstorm%22%2C%22weather_turns%22%3A2%2C%22trick_room%22%3A1%7D%2C%22seed%22%3A41%7D%2C%22history%22%3A%5B%7B%22choices%22%3A%5B%22move%204%2C%20move%204%22%2C%22move%201%201%2C%20move%203%202%22%5D%2C%22seed%22%3A1%7D%2C%7B%22choices%22%3A%5B%22move%201%2C%20move%201%201%22%2C%22move%204%2C%20move%201%22%5D%2C%22seed%22%3A1%7D%5D%7D
