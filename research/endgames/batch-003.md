# Batch 003 · Adaptive follow-up search and the Choice Scarf rain window

Two targeted four-on-four sweeps ran **16,384** seeded games and reached **720** eligible no-switch 2v2 boundaries. The initial screen passed **79** boards and **230** attack-plus-Protect openings. Six positions enter the ranked registry. The live sets come from 11 published pastes that repack to the pinned teams. Showdown agreed with all six ranked histories across **64** choice states. The cumulative stages are 29 ranked hypotheses, 4,005 legal fixtures, 467 sampled candidates, one winning-line verified fixture, zero uniquely verified openings, one independent-reference verified fixture and zero editorially accepted cases. [Registry](registry.json) · [Stage counts](state.json) · [Raw experiments](raw/batch-003) · [Paste audit](raw/batch-003/paste-audit.json)

## Choice Scarf Basculegion and the rain clock

Archaludon and Mega Golisopod face Incineroar and Choice Scarf Basculegion with two turns of rain left. Basculegion is locked into Last Respects and has two recorded teammate knockouts. Mega Golisopod is at −1 Attack. **Archaludon Protect + Sucker Punch into Basculegion** takes out the faster Ghost before it can move. On the final turn of rain, Archaludon is faster than Incineroar and uses Electro Shot immediately. Incineroar has already spent its entry turn and has no Protect. The exact native audit with the discarded-draw equivalence patch covered all **27** legal opposing openings, **702** action pairs including continuations and **1,425** merged successors without cutoffs. [Fixture](fixtures/batch-003/scarf-rain-window.json) · [Exact reports](raw/batch-003/exact-attempts.jsonl.gz)

The greedy **Electro Shot into Basculegion + Leech Life into Incineroar** can lose. Last Respects hits Archaludon before it fires and Darkest Lariat finishes it after it takes out Basculegion. The recorded chance branch leaves Mega Golisopod at 71 HP against Incineroar at 12. Incineroar can use Parting Shot to make Sucker Punch fail and burn the final rain turn. Flare Blitz can KO Golisopod. Even in a branch where Incineroar faints to recoil too, the engine awards Incineroar's side the win. The countertree covers all ten first continuations for Mega Golisopod and has **136** terminal losses. [Loss countertree](raw/batch-003/counter-scarf-rain-greedy.json.gz) · [Showdown comparison](raw/batch-003/showdown-countertrees.json)

**Electro Shot into Incineroar + Sucker Punch into Basculegion** wins on turn one in the native audit against all 27 replies. There were 54 merged successors and no cutoffs. The fixture is rejected editorially because the same targeting insight enables an immediate guaranteed double KO. [Exact reports](raw/batch-003/exact-attempts.jsonl.gz)

The independent Showdown verifier checked both policies against all 27 opening replies. It enumerated **19,776** first-turn support paths and **158,976** continuation paths over **552** distinct serialized successors for the Protect opening. The double attack won all **27,648** of its first-turn support paths. These counts include paths that reach the same outcome. The verifier groups Boolean RNG tests by their two possible results and separately groups the pinned Flare Blitz burn draw by its 10% threshold. It enumerates every other integer value and rejects unexpected direct PRNG use. [Showdown exact support report](raw/batch-003/scarf-rain-reference.json) · [Verifier](verify_scarf_rain.mjs)

## Two earlier Protect proposals refuted

- **Steel Roller into Archaludon + Volcarona Protect.** Committed Electro Shot still takes out Mega Metagross. Rillaboom can select Drum Beating into Metagross or High Horsepower into Volcarona, which Protect blocks. On the recorded branch both replies leave Volcarona at 192 HP versus Archaludon at 85 HP and Rillaboom at 46 HP after terrain removal. Each countertree has 22 terminal losses covering every subsequent P1 choice. [Fixture](fixtures/batch-002/steel-roller-grassy.json) · [Drum Beating tree](raw/batch-003/counter-steel-terrain-removal.json.gz) · [High Horsepower tree](raw/batch-003/counter-steel-laid.json.gz)
- **Last Respects into Incineroar + Whimsicott Protect.** Indeedee-F uses Follow Me and redirects Last Respects into its Normal immunity. Darkest Lariat leaves Basculegion at 23 HP. Whimsicott is at 43 HP versus Indeedee-F at 131 HP and Incineroar at 82 HP. The countertree covers 80 first continuations and reaches 385 terminal losses. [Fixture](fixtures/batch-002/last-respects-redirection.json) · [Follow Me tree](raw/batch-003/counter-respects-follow-me.json.gz)

Showdown matched all **four** countertrees across **619** transitions, **565** terminal losses and **3,814** integer draws. Each nonterminal P1 state expands all legal choices. Independent randomization over P2's legal choices makes the recorded replies possible against any subsequent P1 policy without access to pending inputs. [Reference report](raw/batch-003/showdown-countertrees.json)

## What the adaptive screen found

The recheck searches for one second-turn joint choice per visible successor and tests it against every legal opposing reply on seeds 0 and 1. It provisionally allows a solo opponent to survive through Protect or Detect. This leaves **130 of 388** archived boards and **29 of 79** new boards passing. Among those, **13** archived boards and **3** new boards include a passing opening with both foes still alive in a sampled first-turn branch. The greedy opening failed the short-horizon screen on **36** of the archived passing boards and **6** of the new passing boards. These sampled horizon failures can also include a line that needs more time to win. [Archived screen](raw/batch-003/archived-horizon.jsonl.gz) · [New screen](raw/batch-003/directed-horizon.jsonl.gz)

- **Stall a Choice-locked Earthquake in Grassy Terrain.** Protect preserves Archaludon at 15 HP while Mega Golisopod chips Rillaboom. The faster Garchomp's Earthquake is weakened by terrain and hits Rillaboom too. The tempting Leech Life + Dragon Pulse can run into Rillaboom's Fake Out on Golisopod followed by Earthquake. Several roots passed the sampled screen and the exact runs were unresolved. [Fixture](fixtures/batch-003/grassy-earthquake-chip.json)
- **Disrupt No Guard Raichu while a 1-HP Pelipper is still alive.** Sneasler can spend Fake Out on Mega Raichu Y while Basculegion Protects. That delays the No Guard attack even though there is an easy KO visible on Pelipper. A double attack also passed the sampled recheck. [Fixture](fixtures/batch-003/no-guard-rain-target.json)
- **Aim rain Weather Ball into Incineroar while Mega Metagross Protects.** Helping Hand and Follow Me give Indeedee-F different ways to respond. The tempting Weather Ball + Steel Roller into Indeedee can leave Metagross exposed to a supported Flare Blitz or a Parting Shot into the attacker. The proposed opening and the counterplay remain hypotheses. [Fixture](fixtures/batch-003/rain-weather-ball-redirection.json)
- **Reject the terrainless Steel Roller board.** The game history reaches a legal board where Steel Roller fails because terrain is absent. Four ordinary immediate-KO-plus-Protect rows pass the screen. [Fixture](fixtures/batch-003/terrainless-steel-roller.json)
- **Use Earthquake through Follow Me.** Choice Scarf Excadrill can hit both foes in Psychic Terrain while Archaludon Protects against friendly spread damage. The comparison with single-target attacks remains unresolved. All 54 opposing actions hit an exact work limit. [Fixture](fixtures/batch-003/psychic-terrain-earthquake.json)

The Steel Roller directed sweep found 283 eligible boundaries, 40 sampled boards and 117 sampled rows in 18,177 trials. Four reached Mega Metagross and Basculegion from MC307 against the Rillaboom–Incineroar core, with no pass. Other MC307 partner combinations against that core include passing openings. The Perish Song set sweep found 437 eligible boundaries, 39 sampled boards and 113 sampled rows in 17,717 trials. Availability of Perish Song on a sourced set was the filter. A countdown was not required for sample eligibility. [Steel Roller mine](raw/batch-003/steel-67230729.jsonl.gz) · [Perish Song set mine](raw/batch-003/perish-2584406.jsonl.gz)

## Exact limits and reproduction

The new finite-PP option applies when the opponent has one Pokémon left. For each legal reply and each chance successor, the proof must win immediately or establish a recursive win on a Protect or Detect branch that has strictly reduced the opponent's remaining PP. The P1 choice is shared across all replies at each node. This certified seven nonterminal Protect edges in the Volcarona Fiery Dance + Metagross Protect run. The complete opening stayed unresolved. Two exact successes among 15 attempted roots came from the same rain fixture. Five attempts reached the per-job wall limit. [Exact reports](raw/batch-003/exact-attempts.jsonl.gz)

From the repository root, set up the pinned engines from Batch 001. The preparer reads the archived mining output and selects the Steel Roller input pool from the pinned packed teams.

```sh
python3 research/endgames/prepare_batch_003.py
cargo build --locked --release --example mine_meta_endgames --example screen_meta_horizon --example check_meta_endgame
RAYON_NUM_THREADS=2 target/release/examples/screen_meta_horizon .cache/endgames/batch-003/all.candidates.jsonl --seeds 2
RAYON_NUM_THREADS=2 target/release/examples/screen_meta_horizon .cache/endgames/batch-003/directed.candidates.jsonl --seeds 2
RAYON_NUM_THREADS=1 target/release/examples/mine_meta_endgames .cache/endgames/batch-003/steel-pool --clean-history --focus-move steelroller --seed 67230729 --games 8192
RAYON_NUM_THREADS=1 target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --clean-history --focus-move perishsong --seed 2584406 --games 8192
bash research/endgames/build_chance_experiment.sh discarded-draws
checker=.cache/endgames/discarded-draw-equivalence/target/release/examples/check_meta_endgame
rain=research/endgames/fixtures/batch-003/scarf-rain-window.json
"$checker" "$rain" --opening 'move 4, move 2 2' --depth 2 --finite-protect-tail --exact-pairs 1400 --chance-paths 12288
"$checker" "$rain" --opening 'move 1 1, move 2 2' --depth 1 --exact-pairs 1400 --chance-paths 12288
node research/endgames/check_reference.mjs "$rain=research/endgames/raw/batch-003/counter-scarf-rain-greedy.json.gz"
node research/endgames/verify_scarf_rain.mjs "$rain"
```
