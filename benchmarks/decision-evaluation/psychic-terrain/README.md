# Psychic Terrain scoring experiment

Freeze the stock solver at `70412af7a2ca6472bd7af21afb57e3af509e5910`.
The candidate differs from Tactical only in how it scores directly
targeted, damaging moves with positive base priority against currently
grounded opposing Pokémon in Psychic Terrain. It removes their damage,
knockout and damage-derived timing credit. The engine still enumerates
and executes every legal choice. The heuristic assumes the relevant
terrain and groundedness persist until the move resolves. Ability-only
priority boosts and status moves are outside this experiment.
[Original action diagnosis](../trick-room-rain-replacements/crossed-actions.md)

## Frozen protocol

1. On replacement replay 602360060, use trace seed 713183902 to compare
   stock and candidate on the same first Greedy–Tactical disagreement
   after each legal replacement. Keep the logged Greedy opponent action.
   Use the new reference seed `10971382043692372061` and 4,096 terminal
   samples per action, with matched random draws. Cross fixed Greedy
   and Tactical follow-ups for the chooser. The replay is diagnostic.
2. For each literal input seed 602360101–602360132, play both policy
   assignments on the published Trick Room–rain opening. Compare
   stock Tactical against itself with the candidate against stock
   Tactical. Repeat on the published rain–sand control. Record wins,
   losses, draws, capped games, the native runtime, paired intervals
   and selections into the current terrain block. Count utility at
   1/0/0.5 for wins/losses/draws and bound capped games in [0, 1].
3. If the Trick Room–rain pilot shifts any paired result and the
   rain–sand results match exactly, confirm on 512 disjoint seeds
   602362368–602362879 against Tactical and Greedy. Keep candidate status
   experimental unless held-out results show a reliable improvement.

| Frozen position | SHA-256 |
| --- | --- |
| Rain replacement replay 602360060 | `6d0d3cfaa88a5d9c39d5f492d8785b7f445a8028d9f5021fe70237db007da4e7` |
| [Trick Room–rain](../fixtures/trick-room-rain.json) | `6b7f7719631eaf2379e220f0bb0c9fb6a1624ea96652b090343dae7a41ca20d2` |
| [Rain–sand](../fixtures/rain-sand.json) | `d09810b29d43f41828afdf17c2e365d3e0ebfb9901f895f8104e1a5054b684dc` |

## Results

After Scizor entered, the candidate switched from Bullet Punch to Bug Bite
against Hatterene and kept Archaludon's Electro Shot on Indeedee. With the
same opponent action, the candidate won all 4,096 samples under each
follow-up policy. Stock Tactical won 2,359 with Greedy follow-up and 2,317
with Tactical follow-up. The gains were **42.41 points** [37.10, 47.71]
and **43.43 points** [38.13, 48.74], respectively. The Rillaboom action
matched stock. The diagnostic used 49,152 terminal rollouts in 6.08 s
on two threads. All resolved. [Turn-two evidence](diagnostic.json.gz)

The pilot lost one extra Trick Room–rain game (seed 602360101, candidate
on Rain), finishing 31–33 versus the stock self-play split of 32–32.
The 95% simultaneous paired interval for the −1.56-point change was
[−53.90, +50.77]. The rain–sand control matched all 64 candidate game
outcomes to stock. All 256 pilot games resolved. The candidate and
stock native match loops took 28 and 29 ms on Trick Room–rain and 40 and
71 ms on rain–sand, summed across short processes. [Pilot](pilot.json.gz)

The fresh 512-seed confirmation produced the following outcomes. Each row
has 1,024 candidate and 1,024 baseline games. The intervals are simultaneous
95% empirical Bernstein intervals for matched changes, in percentage points.

| Matchup | Opponent | Stock W–L | Candidate W–L | Utility change [interval] | Stock / candidate native time |
| --- | --- | ---: | ---: | ---: | ---: |
| Trick Room–rain | Tactical | 512–512 | 527–497 | +1.46 [−5.07, +8.00] | 551 / 567 ms |
| Trick Room–rain | Greedy | 517–507 | 520–504 | +0.29 [−5.55, +6.13] | 551 / 560 ms |
| Rain–sand | Tactical | 512–512 | 512–512 | 0.00 [−5.27, +5.27] | 571 / 534 ms |
| Rain–sand | Greedy | 543–481 | 543–481 | 0.00 [−5.27, +5.27] | 563 / 529 ms |

All 8,192 confirmation games resolved, with zero draws. Both rain–sand
controls matched outcome by outcome and recorded zero priority selections
into current Psychic Terrain. On Trick Room–rain the candidate recorded
zero such selections against Tactical and three against Greedy. Zeroing
features can still leave a move in a tied joint choice. The counters
record the target at selection time. Switches and retargeting can change
the interaction before the move executes. Match runtimes include the
candidate binary's telemetry and one run per configuration, so they
do not establish a latency change. The full-game results are inconclusive.
Keep the candidate experimental. [Confirmation](confirmation.json.gz) · [Interval audit](confirmation-intervals.json)

The [full-game follow-up](full-game-followup.md) reproduces the sole
pilot loss and two favorable games, then independently samples the first
changed decisions. It records the exact next tie-break experiment.

The [tie-break experiment](tiebreak.md) avoided all three blocked moves
on replay, with identical outcomes in every fresh matched game.

## Reproduction

Build the pinned stock CLI with `cargo build --locked --release --bin
vgc-gto-solver` and copy it somewhere outside `target/`. Apply
[candidate.patch](candidate.patch) at the pinned revision and build both
`--bin vgc-gto-solver` and `--example audit_replacement_followup` in release
mode. [Binary fingerprints](binaries.sha256)

Use `python3 run.py BASELINE CANDIDATE OUTPUT` from this directory for the
pilot. To repeat the targeted diagnosis, materialize replay 602360060 as
in the [parent audit](../trick-room-rain-replacements/followup.md) and pass
it to `audit_replacement_followup` with `--trace-seed 713183902
--reference-seed 10971382043692372061 --samples 4096 --threads 2
--terrain-policy`. In the nested `audits_vs_tactical` object, `greedy_first`
is the stock Tactical action and `tactical_first` is the candidate action.

Use `scripts/evaluate_matches.py` for the confirmation with both fixture
paths, `--candidate tactical-psychic-terrain --baseline tactical
--opponent tactical --opponent greedy --pairs 512 --seed 602362368
--solver-samples 1`, both binary paths and an output path. The native
paired loop uses XOR with the pair index. This aligned base gives exactly
the frozen 512 input seeds. Then run `scripts/audit_paired_intervals.py` on
the match report.
