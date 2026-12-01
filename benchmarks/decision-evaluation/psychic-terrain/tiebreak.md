# Tie-breaking under Psychic Terrain

Freeze the checkout at `e5d515c2bbc7843e068f6425a59d4bde09fc2070`.
Use the [archived guarded scorer](candidate.patch) as baseline. It removes
damage, KO and order-based credit for directly targeted damaging base
priority into a currently grounded foe in Psychic Terrain. The candidate
prefers fewer such selections among the existing highest-scoring ties.
It preserves the score, the relative order of retained choices and the
existing random tie-break on that set. The legal root actions and terminal
utility come from the same simulator.

## Frozen protocol

1. Recheck the 512 earlier Trick Room–rain seeds against Greedy to recover
   the three cases. The archived binary selected one affected move at each
   of 602362607, 602362701 and 602362842. Preserve both side assignments,
   the original battle and policy random streams, and the opponent's
   original action. Compare the two decisions on that same state. For
   changed choices, use 4,096 matched samples per action and chooser
   continuation with reference seed `10255378269603476417`. Use stock
   Greedy and Tactical chooser continuations and Greedy for the opponent.
   The simultaneous 95% Hoeffding family covers six planned comparisons.
2. Compare the archived guard and tie-break on both published openings
   against Tactical and Greedy. Use 512 fresh side-swapped pairs with
   aligned input seeds 602363392–602363903. Record separate wins, losses,
   draws, censored games, selection counts and runtime. Report paired
   uncertainty over the four fixed comparisons.

| Opening | SHA-256 |
| --- | --- |
| [Trick Room–rain](../fixtures/trick-room-rain.json) | `6b7f7719631eaf2379e220f0bb0c9fb6a1624ea96652b090343dae7a41ca20d2` |
| [Rain–sand](../fixtures/rain-sand.json) | `d09810b29d43f41828afdf17c2e365d3e0ebfb9901f895f8104e1a5054b684dc` |

## Reproduction

Build the archived [guarded scorer](candidate.patch) separately. Apply the
[standalone tie-break patch](tiebreak.patch.gz) to a clean frozen checkout
and build the CLI and `audit_replacement_followup` example in release mode.
The [binary fingerprints](tiebreak-binaries.sha256) identify both builds.

```sh
target/release/examples/audit_replacement_followup \
  benchmarks/decision-evaluation/fixtures/trick-room-rain.json \
  --terrain-ties --trace-seed 602362607 --trace-seed 602362701 \
  --trace-seed 602362842 --opponent greedy \
  --reference-seed 10255378269603476417 --samples 4096
```

In the trace JSON, `greedy_first` names the guarded first action and
`tactical_first` names the tie-break first action. The subsequent policies
are recorded separately. For the full games, run `scripts/evaluate_matches.py`
with both fixtures and binaries, `--baseline tactical-psychic-terrain
--candidate tactical-psychic-tiebreak --opponent tactical --opponent greedy
--pairs 512 --seed 602363392 --solver-samples 1`, then run
`scripts/audit_paired_intervals.py` on the output.

## Results

All three previously flagged selections occurred for Rain on turn five.
Psychic Terrain blocked Scizor's Bullet Punch aimed at Gallade in each
original event. Rillaboom then knocked out Gallade, the opponent's last
Pokémon. The tie-break chose Swords Dance for Scizor each time. In one
case it also changed Rillaboom from Grassy Glide to U-turn because the
eligible tied joint choices were reindexed. The guarded and tie-break
actions each won all 4,096 draws under both continuations in every case.
All 49,152 rollouts resolved in 0.75 s. The simultaneous intervals for
the zero observed change were [−5.17, +5.17] percentage points.
[Recovered seeds](tiebreak-selected-seeds.json.gz) · [Event replay and fixed-work rollouts](tiebreak-trace.json.gz)

All 4,096 matched games had identical results between the arms. That is
8,192 games across both arms, with zero draws or capped games. The
simultaneous 95% empirical Bernstein utility intervals were [−5.27,
+5.27] percentage points in all four comparisons.

| Matchup | Opponent | Wins–losses per arm | Guarded / tie-break selections into current block | Guarded / tie-break native runtime |
| --- | --- | ---: | ---: | ---: |
| Trick Room–rain | Tactical | 533–491 | 0 / 0 | 1.18 / 1.22 s |
| Trick Room–rain | Greedy | 519–505 | 3 / 0 | 1.07 / 1.01 s |
| Rain–sand | Tactical | 512–512 | 0 / 0 | 1.04 / 1.19 s |
| Rain–sand | Greedy | 532–492 | 0 / 0 | 0.97 / 1.11 s |

The per-arm times are native match-loop measurements from single runs.
The tie-break changed selections and showed no outcome gain in this
suite. It remains experimental.
[Paired outcomes](tiebreak-matches.json.gz) · [Interval audit](tiebreak-intervals.json)

## Outcome-change bound

An added retrospective audit bounds rare outcome changes directly. The
event is one seed where either side assignment differs between arms or
has a censored game. The pair's utility changes by at most one, and
only if that event occurs. In each of the four fixed comparisons, the
observed event count was zero of 512. The simultaneous 95% exact upper
rate was **0.85%** per comparison, so the implied bounds on mean utility
change are **−0.85 to +0.85 points** for the tested opening and opponent.
On the earlier guard-versus-stock confirmation the same method found
15 and three affected pairs on Trick Room–rain and upper rates of
5.07% and 1.89%, respectively. The bounds cover outcome rates, and an
identical outcome may follow different actions. The implementation
matched 138 independent SciPy beta quantiles and counted censored pairs
as affected in a separate check.
[Tie-break bound](tiebreak-outcome-bound.json) · [Earlier guard bound](confirmation-outcome-bound.json)
