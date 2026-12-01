# Breadth versus repeated samples at the first solve budget

Freeze the production search and continuation source at
`f804d5fcccd344331de8f57814d52bf3db2d65d3`. Compare an 8×8 prefix with
four Greedy samples per pair and a 16×16 prefix with one Greedy sample
per pair. Each uses exactly 256 terminal rollout attempts per lineup.
Also measure the production first checkpoint's 8×8 prefix with one
sample per pair at 64 attempts per lineup. Keep the ranked ordering,
reserve probabilities, canonical row and column seed indices, and
alternating matrix solver fixed. Use two workers and no time deadline.

Use fit seeds 23 and 73 for weighted Rain–sand, known Gengar–snow,
and a known Trick Room–rain position from the published rosters. The
first two requests have the frozen hashes in the [terminal audit](README.md).
The Trick Room–rain position has SHA-256
`6b7f7719631eaf2379e220f0bb0c9fb6a1624ea96652b090343dae7a41ca20d2`.
[Trick Room–rain fixture](../fixtures/trick-room-rain.json)

Use the same paired terminal kernel as the [terminal audit](README.md)
with independent audit seed `15677661961700238113`, 4,096 triples per
position, fit seed and Greedy or Tactical reference, and the 256-turn
cap. Report simultaneous empirical Bernstein intervals over all 36
contrasts. Keep the equal-work comparison as the primary contrast and
report the lower-work control separately. Report raw outcomes and
censor counts, native fit times, and strategy support for all arms.

## Results

All 9,216 fit rollouts and 147,456 independent terminal rollouts
resolved. Across two seeds, both equal-work fits took 227–387 ms on
weighted Rain–sand. They took 44–49 ms on Gengar–snow and 37–44 ms
on Trick Room–rain. The lower-work control took 56–67, 13–15 and
10–11 ms, respectively. Times include enumeration, sampling and fit.

The primary contrast is four samples per pair at depth 8 minus one
sample per pair at depth 16. The last column compares the four-sample
arm with the lower-work one-sample depth 8 control. Effects are in
utility percentage points with simultaneous 95% intervals.

| Fixture | Seed | Reference | Equal-work contrast | Four samples minus lower-work control |
| --- | ---: | --- | ---: | ---: |
| Rain–sand | 23 | Greedy | +9.30 [5.73, 12.87] | +4.35 [1.89, 6.80] |
| Rain–sand | 23 | Tactical | +10.08 [6.13, 14.03] | +3.91 [1.18, 6.63] |
| Rain–sand | 73 | Greedy | +4.57 [0.77, 8.37] | +4.71 [1.34, 8.08] |
| Rain–sand | 73 | Tactical | +3.22 [−0.98, 7.42] | +4.59 [0.99, 8.19] |
| Gengar–snow | 23 | Greedy | +11.21 [6.17, 16.24] | +8.33 [3.64, 13.01] |
| Gengar–snow | 23 | Tactical | +18.92 [14.20, 23.64] | +10.01 [5.68, 14.34] |
| Gengar–snow | 73 | Greedy | +10.64 [5.65, 15.64] | +18.14 [13.46, 22.82] |
| Gengar–snow | 73 | Tactical | +11.45 [6.67, 16.23] | +21.19 [16.59, 25.79] |
| Trick Room–rain | 23 | Greedy | −2.44 [−5.86, 0.98] | −9.28 [−12.75, −5.80] |
| Trick Room–rain | 23 | Tactical | +2.29 [−0.15, 4.74] | −0.49 [−3.15, 2.17] |
| Trick Room–rain | 73 | Greedy | −1.32 [−4.38, 1.75] | −3.98 [−7.08, −0.88] |
| Trick Room–rain | 73 | Tactical | −2.83 [−5.29, −0.37] | −2.32 [−4.32, −0.31] |

Seven of eight Rain–sand and Gengar–snow intervals favored additional
samples over additional breadth at equal work. On Trick Room–rain, one
interval favored breadth and three included zero. The lower-work
control also scored better than four samples in three of four Trick
Room–rain comparisons with intervals excluding zero. Keep the existing
first checkpoint. The [response-selection follow-up](adversarial-replies.md)
tests whether the small-prefix strategies hold up against a deliberate reply.
[Raw terminal samples and fit details](early-budget.jsonl.gz)

## Reproduce

Apply [the equal-work harness](early-budget-harness.patch.gz) to the
pinned revision. Run the benchmark explicitly with a new output path.

```sh
VGC_BREADTH_AUDIT_OUTPUT=/tmp/early-budget.jsonl \
  cargo test --locked --release --lib web::breadth_strategy_audit::equal_work -- --ignored --nocapture
python3 benchmarks/decision-evaluation/provisional-quality/summarize.py /tmp/early-budget.jsonl --equal-work
```
