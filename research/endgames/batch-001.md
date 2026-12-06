# Batch 001 · Replayed Regulation M-C endgames

The two seeded sweeps started 19,456 four-on-four games with four-set selections from 617 published VGCPastes teams. The eligible positions cover 1,216 distinct pairings of form lineups. The initial sampled pool contains 181 distinct pairings. They reached 1,456 eligible move boundaries with two living and two fainted Pokémon on each side and no legal switch. The miner screened 7,493 attack-plus-Protect rows in 77,762 terminal rollouts, including greedy probes. On 189 boards, 635 rows passed the initial screen against every legal opening reply under tactical continuation. Eight of those boards also had a losing greedy probe.

The fixed full matrices used a second pair of seeds on 26 boards, with 8 samples per cell on the first 19 and 16 on the seven selected extension boards. They ran 2,283,680 rollouts across 52 matrices. Some perfect rows survived both continuation baselines. Across these matrices, 642 rows had only wins under their respective fixed continuation. A large number of these successes came from the same easy boards, including adjacent turns of the same game. The rank order favors tactical questions and replay quality over estimated payoff.

The [registry](registry.json) records 12 ranked hypotheses. The pasted teams for all 24 fixture sources were re-packed with pinned Showdown and matched the pool bytes after resolving two shifted sheet IDs. The pinned IDs MC761 and MC778 correspond to the published pastes currently cataloged as MC762 and MC779. The [paste audit](raw/batch-001/paste-audit.json) records the exact matches. Each replay starts from four unchanged published sets per side and preserves the original knockouts, targets, PP, effects and RNG state. The pinned Showdown run matched all 12 histories at 143 decision and choice boundaries. It also matched eight sampled tempting-line traces across 23 turns and a separate set of nine alternative-root countertrees across 90 turns. The countertrees cover 81 terminal loss leaves. No new winning line, uniquely necessary opening or editorial acceptance has been established. Reference parity for a history, a sampled line or a partial countertree is recorded separately from case-level reference certification.

The two-decision exact audit tested 55 openings on the initial 19 boards with a cap of 4,096 chance paths per pair and 800 action pairs per opening. It verified 107 individual root replies and zero full opening rows. The root-level outcomes include 1,981 chance cutoffs, 210 total-pair cutoffs, and 945 replies left unresolved after examining their successors. [Exact audit](raw/batch-001/exact-summary.json)

## Highest-priority boards

### 1. Charged Electro Shot, Helping Hand and redirection

Rillaboom (199 HP) and Kingambit (89 HP) face Archaludon (30 HP) and Indeedee-F (89 HP) with fresh Grassy Terrain. Archaludon has already charged Electro Shot at Kingambit and has +3 Defense and +3 Special Attack. Indeedee has Follow Me and can also use Helping Hand. Metagross-Mega and Gengar have fainted on player one's side. Basculegion and Sneasler have fainted on player two's side.

Test **Drum Beating into Indeedee + Kingambit Protect**. Protect blocks the recorded target of Electro Shot. Drum Beating pressures the redirector and lowers Speed. It won 91/96 tactical and 92/96 greedy-continuation samples in the fixed matrices. High Horsepower into Archaludon + Protect recorded 94/96 and 91/96 respectively. The sample evidence leaves both lines open for better continuation policies. All six opposing replies exceeded the 8,192-path limit for precise enumeration of Drum Beating + Protect. A separate first-turn calibration hit the same limits at 131,072 paths per reply.

The tempting root is **High Horsepower into Archaludon + Sucker Punch into Indeedee**. Indeedee's Helping Hand on Archaludon makes Sucker Punch fail. In a recorded positive-probability outcome, High Horsepower misses and the boosted Electro Shot KOs Kingambit. Grassy Terrain and Leftovers leave Archaludon at 54 HP and Indeedee at 100. On the next turn, Flash Cannon plus Psychic has a losing outcome for each of Rillaboom's nine legal choices, including attacks into either slot. Even the recorded High Horsepower hit into Archaludon leaves it at 2 HP before the two attacks KO Rillaboom. This branch refutes the tempting root even under optimal later play. The countertree search found eight further alternative-root witnesses and left 110 alternative roots unresolved. [Fixture](fixtures/batch-001/charged-shot-redirection.json) · [Countertrees](raw/batch-001/charged-shot-redirection-countertrees.json.gz) · [Lily's MC118](https://pokepast.es/027fda21958e66de) · [m6hn67's MC144](https://pokepast.es/bb66ff17a1c4a911)

### 2. Preserve Golisopod through the last Grassy Terrain turn

Archaludon (127 HP) and Mega Golisopod (119 HP) face a damaged Basculegion (73 HP) and Rillaboom (46 HP). The opposing Focus Sash is inactive at Basculegion's current HP. Grassy Glide has priority until terrain ends, and Fake Out is available after Rillaboom's arrival. Player two's Sylveon and Mega Salamence have fainted, powering Last Respects.

The tactical question is whether Archaludon should use Dragon Pulse on either target, or Snarl into both, while Golisopod Protects. All three rows were 1,920/1,920 with tactical continuation and each lost under greedy continuation. Protect matters even when the immediate target seems obvious. The tempting **Electro Shot into Rillaboom + Sucker Punch into Basculegion** loses to Fake Out followed by Last Respects into Golisopod. Rillaboom's Fake Out stops Sucker Punch, Last Respects removes Golisopod and Archaludon spends the turn charging. A second Last Respects damages Archaludon before it takes out Rillaboom. The next Last Respects finishes it. The useful decision is whether to preserve priority pressure for turn two, then choose a safe target through Basculegion Protect and Rillaboom's terrain-boosted moves. The source history for this board contains no attacks into allies. [Fixture](fixtures/batch-001/sash-and-terrain.json) · [Sample trace](raw/batch-001/sash-and-terrain-tempting.json) · [Alejandro Iglesias’s published team](https://pokepast.es/8459bad287052762) · [gio_kuma's MC37](https://pokepast.es/55029c098a5a309b)

### 3. Preserve Venusaur's Focus Sash before attacking Torkoal

Kingambit (207 HP) and full-health Venusaur (157 HP) face full-health Torkoal (177 HP) and Farigiraf (121 HP) in sun and Psychic Terrain. Kowtow Cleave into Farigiraf paired with a Sludge Bomb into Torkoal looks attractive because damage immediately lowers Eruption's power. Farigiraf's Hyper Voice can break Focus Sash before Eruption resolves. In the sampled loss, Sludge Bomb takes Torkoal to 71 and Kingambit KOs Farigiraf. Eruption then KOs Venusaur. Kingambit's next Kowtow Cleave leaves Torkoal at 2 HP and Earth Power finishes Kingambit.

The proposed **Kowtow Cleave into Farigiraf + Venusaur Protect** went 568/576 with tactical continuation. The preceding replay included Indeedee's Psychic into its own incoming Charizard. Retain this as a sash-preservation hypothesis and reject this history for editorial use. [Fixture](fixtures/batch-001/preserve-sash-in-sun.json) · [Sample trace](raw/batch-001/preserve-sash-in-sun-tempting.json) · [Emir Abdulovski's MC662](https://pokepast.es/52a780591b7f3844) · [Sahil's MC14](https://pokepast.es/b70d72f44626b60d)

### 4. Choice-locked Wave Crash has a better target at 1 HP

Choice Scarf Basculegion is locked into Wave Crash and has 72 HP. Kingambit has 187 HP. The opposing Kingambit has 1 HP and Mega Staraptor has 37. Psychic Terrain still blocks priority against grounded targets. The guard against an apparent easy double KO is Staraptor's Protect. If Basculegion attacks Staraptor while friendly Kingambit targets its mirror, Staraptor can Protect while its partner KOs Basculegion with Kowtow Cleave. Staraptor then uses Close Combat to KO the surviving Kingambit.

**Wave Crash into opposing Kingambit + friendly Kingambit Protect** first removes the priority threat with minimal recoil and shields against Close Combat. It went 1,536/1,536 with tactical continuation and 1,422/1,536 with greedy continuation. A certificate would need to cover Staraptor's Protect and Tailwind options, any Speed overlap, the actual Wave Crash recoil and the possible forced retargeting. [Fixture](fixtures/batch-001/scarf-recoil.json) · [Sample trace](raw/batch-001/scarf-recoil-tempting.json) · [96rh1no_to_v's MC503](https://pokepast.es/3262866aa92dbb70) · [UrsakingVGC's MC498](https://pokepast.es/85a4a7885caa15e0)

### 5–7. Secondary leads

- **Kingambit and Sneasler vs. Incineroar and Sinistcha.** Sending Kowtow Cleave into Sinistcha while Sneasler uses Close Combat looks like good damage allocation. At −1 Attack, Close Combat leaves Incineroar at 35 HP. Flare Blitz KOs Kingambit and takes Incineroar down with it. Rocky Helmet and Matcha Gotcha then beat Sneasler. Protect Kingambit + Close Combat opens an alternative, but it also lost sampled games and Rage Powder can redirect Close Combat into a Ghost immunity. The history included Flare Blitz into allied Salamence, so the current fixture is rejected editorially. [Fixture](fixtures/batch-001/rage-powder-punishes-close-combat.json) · [Sample trace](raw/batch-001/rage-powder-punishes-close-combat-tempting.json)
- **Rain exit.** At −2 Special Attack, Gholdengo can aim Shadow Ball at the 14-HP Politoed and let Sneasler Protect through the last rain turn. Leaving Politoed alive keeps Encore and Perish Song available, while Archaludon can use Electro Shot immediately this turn. This row reached 640/640 under both continuations, but the matrices have 15 and 17 perfect rows. Compare genuine alternatives before investing in a proof of the routine immediate KO. [Fixture](fixtures/batch-001/rain-exit.json)
- **Consecutive Protect.** Kingambit had already used Protect. It can try again while Mega Gengar uses Sludge Bomb into Rillaboom. Its chance of failing, Taunt ending on Primarina and Grassy Glide's priority all matter. Both matrices sampled 384/384 wins for the opening and found several other perfect rows. Reject the source history for editorial use because Primarina used Moonblast on its allied Staraptor earlier. [Fixture](fixtures/batch-001/protect-streak.json)

## Rejections and deprioritized boards

| Board | Result |
| --- | --- |
| [Colbur Last Respects](fixtures/batch-001/colbur-last-respects.json) | Basculegion's partners Lucario-Mega-Z and Rillaboom actually fainted in the replay. Last Respects into Colbur Sinistcha + Protect looked perfect on the first 24-reply sweep, then lost 1/192 and 2/192 under the two fixed continuation runs. The root also requires Close Combat defense drops, Rage Powder, and the final terrain turn to be understood. Its preceding ally-targeted Fake Out keeps it out of the editorial shortlist. |
| [Protect the Electro Shot target](fixtures/batch-001/protect-the-electro-shot-target.json) | Flare Blitz into 49-HP Mega Golisopod + Basculegion Protect shields the recorded Electro Shot target, but the fast 4× effective KO is too direct. Multiple roots including a failed Fake Out looked perfect in sampling. In the greedy losing trace, Last Respects gives Archaludon a Stamina boost, Electro Shot removes Basculegion, and Leftovers plus continuing Stamina boosts keep Archaludon alive to finish Incineroar. |
| [Mirror Rillaboom](fixtures/batch-001/mirror-rillaboom.json) | Enemy Rillaboom's Grassy Glide immediately KOs 11-HP Sneasler while Rindo Berry Milotic survives Wood Hammer and uses Ice Beam. Protect + U-turn or Protect + Wood Hammer can immediately KO enemy Rillaboom. Both sample-perfect alternatives lost with tactical continuation in the fixed matrices. The replay also includes Acrobatics into allied Floette. |
| [Drought damage](fixtures/batch-001/drought-damage.json) | Solar Beam into Politoed, Weather Ball into Farigiraf, and Heat Wave each passed the first screen alongside Whimsicott Protect. Fixed matrices show many equally successful rows. This copy of the Drought question lacks a well-isolated necessity or a terminal-loss tree against the main alternative. |
| [Choice spread decoy](fixtures/batch-001/choice-spread-decoy.json) | Stomping Tantrum immediately KOs Sneasler, but Mega Salamence can Roost and then remains immune to Choice-locked Ground attacks. The trapped line eventually loses to Hyper Voice. Dragon Claw is viable into either target in the follow-up sampling, including the obvious immediate KO of the 2-HP Salamence. A useful lock mechanism with weak opening uniqueness. |
| Tyranitar/Excadrill vs. Gardevoir/Machamp | Prior explicit rejection. Retained in the repository as a verifier control only. |

## Exact enumeration cost experiment

The pinned native engine branches over all 100 integer results for accuracy and for a move's secondary effect, then uses each result only for a true-or-false comparison. The [research patch](raw/batch-001/predicate-rng.patch) uses the existing `Rng::chance` API for those comparisons in an isolated build. For a fractional accuracy threshold, an integer roll is below the threshold exactly when it is below its ceiling. For ordinary seeded play the API still consumes the same integer draw. Precise enumeration can collapse each true or false class with its exact mass. Crits, the 16 damage rolls, Protect failure and order draws still use their existing mechanics.

The unmodified engine exceeded 131,072 paths for each of the six replies to Drum Beating + Protect. The isolated build completed one reply at 8,192 paths and merged it into two successors. At 131,072 paths it completed all six replies, with two merged successors per reply. Its eight sampled traces exactly matched the pinned engine through 23 turns and 228 integer draws. This experiment measures first-turn coverage. It does not establish a winning continuation or change the pinned dependency. [Baseline](raw/batch-001/charged-shot-redirection-first-turn-calibration.json) · [Isolated 8,192-path run](raw/batch-001/charged-shot-redirection-predicate-rng.json) · [Isolated 131,072-path run](raw/batch-001/charged-shot-redirection-predicate-rng-high.json) · [Seeded trace comparison](raw/batch-001/predicate-rng-sampled-parity.json)

Run the optional experiment after the pinned reference setup and native build.

```sh
bash research/endgames/build_chance_experiment.sh
.cache/endgames/chance-equivalence/target/release/examples/check_meta_endgame \
  research/endgames/fixtures/batch-001/charged-shot-redirection.json \
  --opening 'move 1 2, move 4' --depth 1 --exact-pairs 6 --chance-paths 131072
```

## Reproduce the batch

Use the same pinned checkout and a working directory at the repository root. In Cloud, point npm's cache at a writable directory if the default cache is read only.

```sh
npm_config_cache="$PWD/.cache/npm" bash scripts/setup-reference.sh
mkdir -p .cache/endgames
cargo build --locked --release --example mine_meta_endgames --example check_meta_endgame
target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --games 3072 --seed 20261206 > .cache/endgames/batch-001-mine.jsonl
target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --games 16384 --seed 9176451 > .cache/endgames/batch-001-mine-extension.jsonl
target/release/examples/check_meta_endgame research/endgames/fixtures/batch-001/charged-shot-redirection.json \
  --opening 'move 1 2, move 4' --depth 3 --exact-pairs 600 --chance-paths 8192 \
  --counter-transitions 20000 > .cache/endgames/charged-countertrees.json
node research/endgames/check_reference.mjs \
  research/endgames/fixtures/batch-001/charged-shot-redirection.json=.cache/endgames/charged-countertrees.json
```

The [raw directory](raw/batch-001) contains both complete sweeps, fixed matrix cell counts and ordered axes, sampled logs, exact search records, and the Showdown check. The mining records embed each replayable Position, with its game index and decision index. In fixed matrices, run `solve --samples 8 --threads 1 --seed 12061 --policy tactical --max-turns 24 --iterations 5000 --json` on the chosen position. Use `--seed 12062 --policy greedy` for the paired experiment and `--samples 16` for extension boards. A cell stores wins, losses, draws, truncations, simulated turns and simulated decisions. Use the recorded seed and choices with `check_meta_endgame --sample-reply ... --sample-seed ...` to regenerate a sampled line.

The initial scan samples one battle stream per legal opposing reply after up to six probes. It retains the first failure and tries no later columns on that row. Both continuation policies choose from the same pre-submission state. Randomized play occasionally attacked allied Pokémon in the four-on-four history, so the exact reached states remain legal while several are unsuitable for a competitive editorial set. Future mining should restrict random damaging actions to foes while retaining ally support moves.

The sure-win checker enumerates P2 replies and all Precise chance outcomes for each tested P1 action. It accepts an action only when every successor has a winning continuation chosen at the next shared decision boundary or is already a P1 terminal win. A transposition cache uses the engine state key including PP, Protect history and clocks. A branch exceeding the horizon or work cap stays unresolved. For alternatives, a P2 policy that mixes uniformly across legal replies independently of P1 gives positive probability to every recorded reply at each node. Each stored countertree covers every later P1 action and a possible chance path to P2 victory. Seeded successes can only witness reachable outcomes. Precise proof still needs every winning branch.
