# Gengar–snow replacement continuation audit

Use the pinned solver `b3905f3`, the 28 Gengar–snow replay hashes,
and candidate seeds 11, 29 and 47. Reuse the independent 4,096-sample
Greedy and Tactical references at seed `17199735145617740437` from the
[early-stop holdout](exact-staged.md#held-out-gengar-snow-collection).
Every scored reference uses the replacing player's terminal utility.

Compare the archived 128-Greedy strategy with 128 Tactical and a pooled
64 Greedy plus 64 Tactical strategy. Sample the pure Tactical arm at
the same candidate seeds. Use the matching first 64 Greedy samples and
the prior audit's XOR-derived seed for the Tactical half. Pool win,
loss and draw counts per action before fitting a strategy. Retain raw
cell counts, censored cases, native runtimes and one simultaneous
95% weighted Hoeffding family over both references, all cases and both
alternatives. The pooled timing includes two separate native solves.

Also score the already-run change from 128 to 256 Greedy under both
references as a separate family. Record any change in the modal action
and the reference utility range. This distinguishes extra samples with
the same continuation from changing the continuation at equal samples.

## Results

Across 84 fixture–seed pairs, the alternatives changed some small mix
weights and kept every modal action. The ranges below are observed
changes in the replacing player's utility in percentage points versus
128 Greedy. The median change was zero in every column.

| Alternative | Changed mixtures | Greedy reference | Tactical reference |
| --- | ---: | ---: | ---: |
| 128 Tactical | 37 | −0.147 to +0.056 | −0.066 to +0.132 |
| Pooled 64+64 | 23 | −0.081 to +0.037 | −0.022 to +0.100 |
| 256 Greedy | 4 | −0.027 to +0.037 | −0.001 to +0.053 |

For 128 Tactical, the simultaneous interval excluded zero on the
negative side in nine Greedy and three Tactical comparisons. For
pooling, the corresponding counts were six and one. For 256 Greedy,
one Greedy interval excluded zero on the negative side, and its
Tactical interval included zero. The largest observed loss under
Greedy was −0.147 points for pure Tactical, with interval
[−0.164, −0.131]. These small changes describe the frozen mixes
and reference continuation assumptions. Keep 128 Greedy as the
default for Gengar–snow evaluation.

All 43,008 additional rollouts resolved. The observed median native
solve was 87.2 ms for the archived 128-Greedy arm, 91.4 ms for 128
Tactical, and 119.4 ms for the two pooled strata combined. The
separate pooled fit took a median 2.6 ms of wall time. The archived
256-Greedy median was 146.9 ms. These timings describe this audit's
runs and environments.
[Merges, timings, counts and simultaneous intervals](gengar-snow-continuation.json.gz)

Reproduce with `gengar_snow_continuation.py PINNED_SOLVER HOLDOUT OUTPUT`.
Use the [held-out Gengar–snow report](gengar-snow-stage-256.json.gz) as
`HOLDOUT`.
