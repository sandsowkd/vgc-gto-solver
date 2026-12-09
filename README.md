# VGC GTO Solver (work in progress)

**Play out the late-game turns that decide a Pokémon Champions VGC match.**

Set up a position, compare what your two Pokémon can do together, and replay the
opponent’s reply. It’s a way to study the turns where a Protect, a switch, or one
extra turn of weather changes how you win.

Choose Pokémon Champions Regulation **M-A, M-B, M-C, or M-D** in the app header.
Each regulation uses its own legal roster, moves, items, and presets. New workspaces
start in M-D, and older shared positions replay under their original M-C rules.

**[Open the solver](https://huangjeremy.com/vgc)** · **[Try this doubles endgame][forced-win]** · **[Compare leads and reserves](https://huangjeremy.com/vgc-draft)**

[![Tyranitar and Excadrill facing Gardevoir and Machamp, with Crunch into Gardevoir plus Protect at 100.0% frequency](docs/media/attack-and-protect.jpg)][forced-win]

## Try a forced win

[Open this 2v2 position][forced-win]: **Tyranitar + Excadrill vs. Gardevoir +
Machamp**. There are no reserves and no switches. Both Trick Room and sand have
**one turn left**. This is an authored endgame with fully specified sets.

| Your side | Opponent |
| --- | --- |
| Tyranitar · 100/207 HP · Sand Stream · Chople Berry | Gardevoir · 100/145 HP · Synchronize · Choice Scarf |
| Excadrill · 130/187 HP · Sand Rush · Life Orb | Machamp · 135/191 HP · No Guard · Black Belt |

**The only opening that guarantees a win is Tyranitar's Crunch into Gardevoir +
Excadrill's Protect.** For this exact position, that means 100% frequency on this
joint action. Other openings can win on favorable replies or rolls, but each
leaves a possible losing branch, even with optimal play afterward.

### Why that opening works

1. **Use the final Trick Room turn to remove Gardevoir.** Ordinary moves currently
   go in the order Tyranitar → Machamp → Gardevoir → Excadrill. Their effective
   Speeds are 81, 83, 198 and 280, respectively; Trick Room makes the lower Speed act first.
   Crunch does at least 109 damage to Gardevoir's 100 HP, so it gets the KO before
   Gardevoir can act. Excadrill Protects because its Sand Rush speed puts it last
   under Trick Room, where Dynamic Punch could KO it before an attack.
2. **Let the clocks expire.** Machamp can KO Tyranitar after Crunch. That's fine:
   Gardevoir is gone, Excadrill is still at 130 HP, and both sand and Trick Room
   end. Excadrill's normal Speed of 140 now beats Machamp's 83.
3. **Finish with High Horsepower into Machamp.** Its lowest damage roll is 142,
   enough for Machamp's 135 HP. It normally has 95% accuracy, but **No Guard works
   both ways**: attacks aimed at Machamp also cannot miss. Machamp's ordinary
   attacks are too slow. Bullet Punch has priority, but its highest critical roll
   only does 34 to Excadrill. If Tyranitar survived turn one, it can Protect while
   Excadrill finishes.

Bullet Punch into Tyranitar on turn one doesn't stop the opening either. Even
its highest critical roll does 86, leaving Tyranitar alive to use Crunch.

### What happens if you choose something else?

| Choice | How it can lose |
| --- | --- |
| **Double Protect** | Both clocks expire with Gardevoir still alive. Its Choice Scarf makes it faster than Excadrill, while Machamp is faster than Tyranitar. Aura Sphere and Dynamic Punch cover those two targets. Consecutive Protects can fail. |
| **Protect Tyranitar; attack with Excadrill** | Machamp can KO Excadrill before its ordinary attack under Trick Room. Tyranitar is then too slow to attack safely once Trick Room ends. |
| **Crunch Gardevoir; attack with Excadrill too** | Machamp can target Excadrill, leaving Tyranitar alone against a faster Fighting attacker. A first Protect only delays that problem; subsequent Protects are a gamble. |
| **Crunch Machamp instead** | It leaves the Scarf Gardevoir alive. After sand and Trick Room end, Gardevoir can KO Excadrill before it moves. |
| **Rock Slide + Protect** | Rock Slide can miss Gardevoir, and its normal rolls only do 76–91 to 100 HP. A critical hit or flinch can help, but neither is guaranteed. |
| **Iron Head for the solo finish** | After Tyranitar is knocked out, Iron Head only does 121–144 normally to Machamp's 135 HP. A low roll without a flinch lets Machamp KO Excadrill. High Horsepower removes that roll and accuracy risk here. |

### The moves

| Move | Used by | What it does here |
| --- | --- | --- |
| **Crunch** | Tyranitar | Single-target Dark damage. Its lowest roll KOs Gardevoir in this position. |
| **Protect** | Tyranitar, Excadrill | Blocks attacks for the turn, including No Guard Dynamic Punch and Aura Sphere. The first use is reliable; consecutive attempts can fail. |
| **Rock Slide** | Tyranitar, Excadrill, Machamp | Hits both foes and can flinch them if it acts first. Tyranitar's version can miss Gardevoir and needs a crit to KO it from 100 HP. |
| **Low Kick** | Tyranitar | Fighting damage based on the target's weight. It doesn't reliably remove Machamp here. |
| **High Horsepower** | Excadrill | Single-target Ground damage. Enough to KO Machamp on every roll; No Guard removes its usual accuracy risk. |
| **Iron Head** | Excadrill | Steel damage with a flinch chance. Looks appealing into Gardevoir, but Excadrill is too slow under Trick Room. Against Machamp, the solo finish depends on the damage roll. |
| **Moonblast** | Gardevoir | Fairy damage, threatening Tyranitar if Gardevoir gets to act. |
| **Aura Sphere** | Gardevoir | Fighting damage that doesn't check accuracy. It KOs Excadrill from 130 HP and becomes dangerous once Gardevoir outspeeds it. |
| **Psychic** | Gardevoir | Psychic coverage; Tyranitar is immune and Excadrill resists it. |
| **Thunderbolt** | Gardevoir | Electric coverage; Excadrill's Ground type makes it immune. |
| **Dynamic Punch** | Machamp | Strong Fighting damage that confuses a surviving target. No Guard removes its accuracy risk; it KOs either of your Pokémon at their current HP, even through Tyranitar's Chople Berry. |
| **Bullet Punch** | Machamp | A priority Steel attack. It goes before Crunch or High Horsepower, but cannot get the required KO, even with a critical hit. |
| **Knock Off** | Machamp | Dark damage plus item removal. It cannot remove Excadrill's Life Orb through Protect. |

### How the guarantee was checked

The [fixture](examples/attack-and-protect.json) has four moves per Pokémon, full
PP, no starting Protect streaks and no reserves. The winning-line certificate
checks all 16 normal and 16 critical damage rolls, move priority, speed order,
and No Guard accuracy.

For **all 63 other legal openings**, a finite countertree records a possible
losing outcome and covers **every legal player-one continuation** to a terminal
loss within three decisions. The opposing root strategy can mix two replies
50/50 without seeing player one's choice; each alternative has a losing branch
under at least one component. These witnesses establish a positive chance of
loss, not that every alternative loses every game.

The [readable summary](benchmarks/project-notes/attack-and-protect-summary.json)
and [complete compressed certificate](benchmarks/project-notes/attack-and-protect-certificate.json.gz)
include the damage bounds, all alternative openings and the countertrees.
[Independent reference verification](benchmarks/project-notes/attack-and-protect-reference.json)
replayed every recorded chance draw in pinned Pokémon Showdown: **3,257 turns,
14,771 draws, no differences**. A separate seeded integration check covered
76,800 winning-line finishing reply pairs without a failure.

[Replay the two-turn finish][forced-replay], including Tyranitar's knockout and
Machamp's priority attack. To reproduce the screenshot's numerical solve, use
**96 samples per action pair**, **200,000 matrix iterations**, and **0.000001
Nash gap tolerance**, with the existing weighted alternating RM+ option. The app
rounds that estimated frequency to 100.0%; the exact sure-win/uniqueness claim
comes from the certificate, not from rounding a sampled result.

```sh
cargo run --locked --release --example verify_attack_protect > /tmp/attack-protect-certificate.json
bash scripts/setup-reference.sh
node scripts/verify_attack_protect_reference.mjs /tmp/attack-protect-certificate.json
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

[forced-win]: https://huangjeremy.com/vgc#position=%7B%22position%22%3A%7B%22teams%22%3A%5B%5B%7B%22species%22%3A%22Tyranitar%22%2C%22ability%22%3A%22Sand%20Stream%22%2C%22item%22%3A%22Chople%20Berry%22%2C%22moves%22%3A%5B%22Crunch%22%2C%22Rock%20Slide%22%2C%22Low%20Kick%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B32%2C32%2C0%2C0%2C2%2C0%5D%2C%22hp%22%3A100%7D%2C%7B%22species%22%3A%22Excadrill%22%2C%22ability%22%3A%22Sand%20Rush%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22High%20Horsepower%22%2C%22Iron%20Head%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A130%7D%5D%2C%5B%7B%22species%22%3A%22Gardevoir%22%2C%22ability%22%3A%22Synchronize%22%2C%22item%22%3A%22Choice%20Scarf%22%2C%22moves%22%3A%5B%22Moonblast%22%2C%22Aura%20Sphere%22%2C%22Psychic%22%2C%22Thunderbolt%22%5D%2C%22nature%22%3A%22Modest%22%2C%22points%22%3A%5B2%2C0%2C0%2C32%2C0%2C32%5D%2C%22hp%22%3A100%7D%2C%7B%22species%22%3A%22Machamp%22%2C%22ability%22%3A%22No%20Guard%22%2C%22item%22%3A%22Black%20Belt%22%2C%22moves%22%3A%5B%22Dynamic%20Punch%22%2C%22Bullet%20Punch%22%2C%22Knock%20Off%22%2C%22Rock%20Slide%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B26%2C32%2C0%2C0%2C0%2C8%5D%2C%22hp%22%3A135%7D%5D%5D%2C%22field%22%3A%7B%22weather%22%3A%22sandstorm%22%2C%22weather_turns%22%3A1%2C%22trick_room%22%3A1%7D%2C%22seed%22%3A41%7D%2C%22history%22%3A%5B%5D%7D

[forced-replay]: https://huangjeremy.com/vgc#position=%7B%22position%22%3A%7B%22teams%22%3A%5B%5B%7B%22species%22%3A%22Tyranitar%22%2C%22ability%22%3A%22Sand%20Stream%22%2C%22item%22%3A%22Chople%20Berry%22%2C%22moves%22%3A%5B%22Crunch%22%2C%22Rock%20Slide%22%2C%22Low%20Kick%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B32%2C32%2C0%2C0%2C2%2C0%5D%2C%22hp%22%3A100%7D%2C%7B%22species%22%3A%22Excadrill%22%2C%22ability%22%3A%22Sand%20Rush%22%2C%22item%22%3A%22Life%20Orb%22%2C%22moves%22%3A%5B%22High%20Horsepower%22%2C%22Iron%20Head%22%2C%22Rock%20Slide%22%2C%22Protect%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B2%2C32%2C0%2C0%2C0%2C32%5D%2C%22hp%22%3A130%7D%5D%2C%5B%7B%22species%22%3A%22Gardevoir%22%2C%22ability%22%3A%22Synchronize%22%2C%22item%22%3A%22Choice%20Scarf%22%2C%22moves%22%3A%5B%22Moonblast%22%2C%22Aura%20Sphere%22%2C%22Psychic%22%2C%22Thunderbolt%22%5D%2C%22nature%22%3A%22Modest%22%2C%22points%22%3A%5B2%2C0%2C0%2C32%2C0%2C32%5D%2C%22hp%22%3A100%7D%2C%7B%22species%22%3A%22Machamp%22%2C%22ability%22%3A%22No%20Guard%22%2C%22item%22%3A%22Black%20Belt%22%2C%22moves%22%3A%5B%22Dynamic%20Punch%22%2C%22Bullet%20Punch%22%2C%22Knock%20Off%22%2C%22Rock%20Slide%22%5D%2C%22nature%22%3A%22Adamant%22%2C%22points%22%3A%5B26%2C32%2C0%2C0%2C0%2C8%5D%2C%22hp%22%3A135%7D%5D%5D%2C%22field%22%3A%7B%22weather%22%3A%22sandstorm%22%2C%22weather_turns%22%3A1%2C%22trick_room%22%3A1%7D%2C%22seed%22%3A41%7D%2C%22history%22%3A%5B%7B%22choices%22%3A%5B%22move%201%201%2C%20move%204%22%2C%22move%202%202%2C%20move%201%201%22%5D%2C%22seed%22%3A1%7D%2C%7B%22choices%22%3A%5B%22pass%2C%20move%201%202%22%2C%22pass%2C%20move%202%202%22%5D%2C%22seed%22%3A1%7D%5D%7D
