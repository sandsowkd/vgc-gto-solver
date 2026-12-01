# Exact-interval early stopping on archived replacement tapes

Replay the same 43 Trick Room–rain fixtures and three candidate seeds as
the [original staged test](README.md#staged-budget-outcome). Freeze the
64-sample Greedy prefixes, 128-sample Greedy baseline, and independent
4,096-sample Greedy and Tactical terminal references from the archived
experiment. Verify each prefix against its 128-sample tape.

For each action, terminal utility lies between its win rate and one
minus its loss rate. At 64 samples, use simultaneous one-sided exact
binomial lower bounds for wins and losses, with a family of four tails
per fixture–seed pair. Stop only if the two action utility intervals are
strictly separated and the prefix is uncensored. Otherwise use the
128-sample result. Evaluate the aligned strategies under both reference
policies and report the number of qualifying pairs, observed reference
utility changes, and sample savings. This archived fixed-work replay
does not measure a native staged sampler.

## Results

Zero of 129 fixture–seed pairs qualified for an early stop, matching the
original Hoeffding gate's decision count. The closest two intervals
still overlapped by 2.85 percentage points. Both methods therefore kept
all 33,024 baseline rollouts and every 128-sample strategy. All candidate
prefixes and both independent reference families resolved. The archived
native runtime summed to 10.54 seconds for the unchanged set of 128-sample
solves. There was zero modeled sample or runtime savings. No sampler
change is supported by this replay.
[Per-prefix intervals and paired references](exact-staged.json.gz)

Reproduce directly from the committed compressed reports.

```sh
archive=benchmarks/decision-evaluation/trick-room-rain-replacements
python3 "$archive/staged.py" "$archive" /tmp/exact-staged.json --exact-prefix
```

The default command without `--exact-prefix` reproduced the original
staged JSON byte for byte.

## 128/256 follow-up

The follow-up used pinned solver `b3905f3`, the same 43 positions and
seeds 11, 29 and 47. It reproduced every archived 128-sample result,
then ran 256 samples on the same Greedy streams. The test alternated
run order on two threads and checked the outcome counts against the
matching prefixes. Both terminal references were frozen at 4,096
samples per action.

Six of 129 prefixes qualified across five positions. All six 128-sample
strategies exactly matched their 256-sample strategies, so the estimated
utility change was zero under both references. All 99,072 newly
executed rollouts resolved. The gate would use 64,512 of the 66,048
full-budget rollouts, saving 1,536 (2.33%). In the fixed-work replay,
selecting the measured 128-sample runs for those six cases reduced the
sum of native solve times from 18.88 s to 18.63 s (1.32%). This timing
does not measure the cost of an in-process continuation check. Keep this
gate experimental pending a new matchup.
[128/256 timings, counts and audit](exact-stage-256.json.gz)

Reproduce with `exact_stage_256.py PINNED_SOLVER POSITIONS OUTPUT`, where
`POSITIONS` is the materialized fixture directory described in the
[parent audit](README.md#reproduce).

## Held-out Gengar–snow collection

Freeze the [published Gengar–snow opening](../fixtures/gengar-snow.json)
at SHA-256 `1197d73e69c951af3663198a2c92697ddf44d997ab5d937f76dace29628cee3a`.
Collect both Greedy–Tactical assignments over seeds 602364001–602364032
using the archived collector and `--single-slot`. Keep the first
eligible decision per game and preserve all collection outcomes. Use
this independently collected set to test whether the 128-sample gate
saves work outside Trick Room–rain.

The collection took 0.109 s. Forty-one games reached an eligible
decision and 23 ended first. No game reached the cap. Across 13 seeds,
the two policy assignments produced identical replay JSON. Keep every
game in the raw report and use the first filename in lexical order
for each shared hash, yielding 28 evaluation fixtures. The native
inspection confirmed two choices for the replacing side and one wait
action for the other side in all 41 replays.
[Collection](gengar-snow-staged-collection.json.gz) · [28 frozen replay hashes](gengar-snow-staged-fixtures.sha256)

To materialize the evaluation fixtures, serialize each selected
`replacement.position` using `json.dumps(position, indent=2)` plus a
trailing newline. The filename is `gengar-snow-SEED-POLICY1-POLICY2.json`.
Verify it against the frozen manifest before sampling. The held-out
experiment used those 28 positions and candidate seeds 11, 29 and 47.
It used 128/256 Greedy samples on two threads and independent
4,096-sample Greedy and Tactical references at seed
`17199735145617740437`. The exact gate covers 336 planned tails.

## Gengar–snow holdout result

Thirty of 84 prefixes across 11 positions qualified. Four qualified
strategies changed mixture weights, and every modal action matched.
Under the independent reference policies, using the gate changed
estimated utility by −0.037 to +0.027 points under Greedy and −0.053
to +0.001 under Tactical. The largest observed loss had a simultaneous
95% interval of [−0.057, −0.049] points. These conditional intervals
measure terminal reference sampling on the frozen decisions.

The gate would use 35,328 of 43,008 full-budget rollouts, saving 7,680
(17.86%). Choosing the recorded fixed-work time for the selected solve
reduced the aggregate from 13.35 s to 11.51 s (13.81%). The reference
solves took 117.75 native seconds. All 523,264 measured candidate and
reference rollouts resolved. The larger savings than on Trick Room–rain
come from more clear separations in this collected matchup.
[Raw counts, timings and reference intervals](gengar-snow-stage-256.json.gz)

Reproduce from the tracked collection and manifest with
`gengar_snow_staged.py PINNED_SOLVER OUTPUT`. The runner reconstructs
the 28 positions and checks the hashes before sampling.

The [native checkpoint benchmark](native-staged.md) measures the real
cost of verifying and continuing the sampler in process. The
[continuation audit](gengar-snow-continuation.md) evaluates model changes
at equal sample count on the same holdout.
