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
Verify it against the frozen manifest before sampling. The next run can
start with those 28 positions and candidate seeds 11, 29 and 47. Freeze
128/256 Greedy samples on two threads and independent 4,096-sample
Greedy and Tactical references at seed `17199735145617740437`. Apply
the exact gate over the 336 planned tails and record strategy changes,
observed reference utility, censoring, sample savings and native runtime.
