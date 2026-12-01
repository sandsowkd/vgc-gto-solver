# A 96-sample gate for the 128-sample replacement budget

The app fills a default replacement request with 128 samples per action.
Freeze the same two roster suites, 71 replay hashes, seeds 11, 29 and 47,
and terminal references from the [128/256 experiment](exact-staged.md).
Use the same pinned `b3905f3` binary, two threads, Greedy continuation and
256-turn cap. Re-run the 128-sample baseline and check every result hash
against its archived prefix. Pair it with a 96-sample run on the same
sample stream, alternating which budget runs first across the manifest.
Check the existing exact win/loss rule over 516 tails on Trick Room–rain
and 336 on Gengar–snow. If the 96-sample intervals overlap or a cell is
censored, retain the 128-sample result. Measure fixed-work runtime,
selected strategy changes, independent reference utility and censors.
This is a fixed-work test of the current budget. Native checkpoint
overhead at 96 is outside its measurements.

## Results

| Matchup | Stops | Selected arms that changed mixture | Saved rollouts | Fixed / selected native time |
| --- | ---: | ---: | ---: | ---: |
| Trick Room–rain | 1 of 129 | 0 | 64 of 33,024 (0.19%) | 10.22 / 10.23 s |
| Gengar–snow | 28 of 84 | 5 | 1,792 of 21,504 (8.33%) | 7.41 / 6.91 s |

There were zero modal-action changes and zero censors across 95,424
executed rollouts. Gengar–snow's worst observed change was −0.033
points under Greedy, with simultaneous 95% interval [−0.037, −0.030].
Its largest improvement was +0.053 points under Tactical. The one
Trick Room–rain stop exactly preserved the 128-sample mix. The measured
fixed-work time selected by the replay fell 6.67% on Gengar–snow and
rose 0.11% on Trick Room–rain. The benefit varies across these opening
collections. Keep the 96-sample gate experimental.
[Per-seed counts, strategies and reference intervals](default-budget-staged.json.gz)

Reproduce with `default_budget_staged.py PINNED_SOLVER TRICK_POSITIONS
OUTPUT`. The runner reconstructs the Gengar–snow replays from their
collection and checks each fixture and 128-sample result hash.

## Next experiment

Adapt the [native prototype](native-staged.md) to 96/128 and use these
same 71 fixture hashes, three candidate seeds and 516/336-tail tables.
Run both timing orders, reproduce the 96/128 cells and strategies in
the archive, and measure the in-process runtime by matchup. Add a
forced-censor run with `max_turns = 1` and a test with a deadline and
cancellation before the checkpoint. Verify that the 96 check requires
both cells' samples, falls through on censoring, and leaves the
existing partial-result and cancellation semantics intact. This
will test the change at the app's current budget and control path.

That experiment completed through the interactive sampler. Its
deadline and cancellation controls agreed between arms. See the
[native timings and patch](native-default-budget.md).
