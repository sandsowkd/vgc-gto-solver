# Reply coverage under unequal reserve priors

Freeze production source at `190dbe891144c3e3670544216a6622d4f3eadb3b`.
Use the [pinned Rain–sand request](../sampling-window/weighted-rain-sand-request.json)
and replace only `board.unknown_reserves.weights` with `[6,3,2,1,1,1]`.
The compact JSON uses its original key order, separators `(',', ':')`,
and no trailing newline. Its SHA-256 is
`7439a31e2f626e8dd006443d0a006c9a8352b85229165f54d59bbf7d6e1533de`.

| Fit | Opponent reply depths in canonical lineup order | Samples per pair | Rollouts across lineups |
| --- | --- | ---: | ---: |
| Uniform coverage | 16, 16, 16, 16, 16, 16 | 2 | 1,536 |
| Prior-weighted coverage | 28, 20, 14, 12, 11, 11 | 2 | 1,536 |

Take eight ranked Player 1 actions in both arms. Use the same ranked
order, full-matrix row and column indices for seeds, Greedy fit
continuation and alternating solver. Use fit seeds 211 and 431 and
reverse the fit order at seed 431. The six lineup priors are normalized
by the production reserve builder. Two workers execute fixed work
with a 256-turn cap. Preserve each fitted action probability and its
exact bits for replay.

Player 2 searches all 178 legal replies in each lineup separately
against both fitted mixtures. Use 64 samples per reply, selection seed
`6432393186145031109`, Greedy and Tactical continuations, and the same
upper censoring endpoint and canonical tie rule as the
[previous audit](lineup-replies.md). Validate the chosen replies on
4,096 fresh paired samples per fit and continuation with seed
`11772682419935737683`. Each pair uses the same sampled lineup from
the skewed prior, strategy draw and battle seed. Report the four
simultaneous paired Bernstein intervals.

## Exhaustive search results

All 6,144 fit, 546,816 reply-selection and 32,768 validation rollouts
resolved. Fit times ranged from 356 to 359 ms. Individual reply
searches took 25.54–36.67 s and paired validations took 1.30–2.03 s.
The complete run took 135.81 s with two workers.

| Fit seed | Continuation | Uniform utility | Prior-weighted utility | Prior-weighted minus uniform |
| ---: | --- | ---: | ---: | ---: |
| 211 | Greedy | 7.23% | 8.20% | +0.98 [−1.18, 3.14] |
| 211 | Tactical | 9.67% | 9.06% | −0.61 [−2.21, 0.99] |
| 431 | Greedy | 6.71% | 6.25% | −0.46 [−2.87, 1.94] |
| 431 | Tactical | 8.47% | 8.86% | +0.39 [−2.18, 2.96] |

Differences are utility percentage points with simultaneous 95%
intervals. All intervals include zero. The uncompressed report has
SHA-256 `0d7d55cccf4c4e5a4d2f4563575e323ee60df93e0e5c36b361f6eb30ad0fdcfd`.
[Per-lineup search and validation outcomes](prior-allocation.jsonl.gz)

## Shared-counter confirmation

Freeze the fitted mixtures from the first pass. For each fit seed,
continuation and lineup, take the union of the top three replies against
each arm according to the first pass. Score the common pool for both
mixtures using 256 fresh samples per reply and seed
`15095086209649613461`. Re-select the replies with the same endpoint
and tie rule. Validate with 4,096 fresh paired samples and seed
`8076286676440147527`. Reuse the original prior and caps. Report four
simultaneous intervals, all selection and validation outcomes, and
the number of selected replies that changed.

The shared pools contained three to six replies. Re-estimation
changed 23 of 48 selections. All 50,176 selection and 32,768
validation rollouts resolved. Selection took 2.61–3.24 s per
condition and validation took 1.28–2.01 s. The run took 18.93 s.
Every replayed Player 1 probability retained its original bits.

| Fit seed | Continuation | Prior-weighted minus uniform |
| ---: | --- | ---: |
| 211 | Greedy | −0.24 [−1.45, 0.96] |
| 211 | Tactical | 0.00 [−1.46, 1.46] |
| 431 | Greedy | +0.54 [−1.61, 2.68] |
| 431 | Tactical | +0.15 [−2.18, 2.47] |

All four simultaneous intervals include zero.
[Shared pools and validation outcomes](prior-shortlist.jsonl.gz)

## Reversed-prior holdout

Change only the original request's weights to `[1,1,1,2,3,6]`. The
derived compact JSON has SHA-256
`17005e8225366cc9d6a8e7000f1526c358e114c5ab48e09f4f6b9943b921222d`.
This makes the last lineup the most likely and leaves the board
and reserve candidate order intact. Compare the same uniform depths
with `[11,11,12,14,20,28]` at 1,536 rollouts per fit. Use fresh fit
seeds 619 and 773, full reply search with 64 samples per reply at
selection seed `2940842062684514287`, and 4,096 fresh paired draws
at validation seed `13726743892967177237`. The continuations, two
workers, 256-turn cap and four simultaneous intervals match the
original audit. The holdout tests the allocation on the same physical
lineups under a different prior.

All 6,144 fit, 546,816 reply-selection and 32,768 validation
rollouts resolved. Fits took 227–276 ms. Reply search took
24.05–34.31 s per condition, validation took 1.31–2.18 s, and
the total run took 123.50 s.

| Fit seed | Continuation | Uniform utility | Prior-weighted utility | Prior-weighted minus uniform |
| ---: | --- | ---: | ---: | ---: |
| 619 | Greedy | 10.79% | 10.84% | +0.05 [−0.73, 0.82] |
| 619 | Tactical | 12.84% | 12.87% | +0.02 [−0.72, 0.76] |
| 773 | Greedy | 19.14% | 19.19% | +0.05 [−0.98, 1.08] |
| 773 | Tactical | 17.24% | 17.07% | −0.17 [−1.13, 0.79] |

Every interval includes zero. Across the original prior, the shared
shortlist and the reversed-prior holdout, all 12 intervals include
zero. Keep the existing uniform scheduling.
These tests cover one Rain–sand position. The next independent
experiment measures the cost of building coverage snapshots.
[Reversed-prior holdout data](reversed-prior.jsonl.gz) · [Coverage snapshot experiment](../trick-room-rain-replacements/coverage-snapshot.md)

## Reproduce

Use the pinned source with this benchmark directory. Create the two
input fixtures at the specified hashes from the published request.
Apply [the temporary test attachment](lineup-replies-harness.patch),
then run the exhaustive, shortlist and reversed-prior tests in order.
Use new paths for all three outputs.

```sh
results=benchmarks/decision-evaluation/provisional-quality
scratch=$(mktemp -d)
python3 - "$scratch" <<'PY'
import json
from pathlib import Path
import sys

source = Path('benchmarks/decision-evaluation/sampling-window/weighted-rain-sand-request.json')
request = json.loads(source.read_bytes())
for filename, weights in [('unequal', [6, 3, 2, 1, 1, 1]), ('reversed', [1, 1, 1, 2, 3, 6])]:
    request['board']['unknown_reserves']['weights'] = weights
    (Path(sys.argv[1]) / f'{filename}.json').write_bytes(json.dumps(request, separators=(',', ':')).encode())
PY
git apply "$results/lineup-replies-harness.patch"
VGC_PRIOR_FIXTURE="$scratch/unequal.json" VGC_PRIOR_OUTPUT="$scratch/exhaustive.jsonl" \
  cargo test --locked --release --lib web::lineup_replies::prior_allocation::audit -- --ignored --exact --nocapture
VGC_PRIOR_FIXTURE="$scratch/unequal.json" VGC_PRIOR_OUTPUT="$scratch/shortlist.jsonl" \
  VGC_PRIOR_EXHAUSTIVE="$scratch/exhaustive.jsonl" \
  cargo test --locked --release --lib web::lineup_replies::prior_allocation::audit -- --ignored --exact --nocapture
VGC_PRIOR_FIXTURE="$scratch/reversed.json" VGC_PRIOR_OUTPUT="$scratch/reversed.jsonl" \
  cargo test --locked --release --lib web::lineup_replies::prior_allocation::audit -- --ignored --exact --nocapture
git apply --reverse "$results/lineup-replies-harness.patch"
python3 "$results/summarize.py" "$scratch/exhaustive.jsonl" --prior-allocation
python3 "$results/summarize.py" "$scratch/shortlist.jsonl" --prior-shortlist
python3 "$results/summarize.py" "$scratch/reversed.jsonl" --reversed-prior
```
