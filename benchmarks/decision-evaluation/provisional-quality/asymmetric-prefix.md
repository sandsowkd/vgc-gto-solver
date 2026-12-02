# A wider opponent prefix at equal sampling work

Compare three early-game fits at 256 terminal rollout attempts per
lineup. All use the production ranked action order and canonical
per-cell sample streams at `12e2165a9d5c33f85fa5a3353eebd7ea6cb27aa3`.

| Fit | Player 1 actions | Player 2 replies per lineup | Greedy samples per pair |
| --- | ---: | ---: | ---: |
| Repeated samples | 8 | 8 | 4 |
| Wider prefix | 16 | 16 | 1 |
| Wider opponent prefix | 8 | 16 | 2 |

The asymmetric fit exposes Player 1 to as many candidate replies as
the wider fit and repeats each sampled matchup. It keeps Player 1's
early action set at eight. Freeze weighted Rain–sand, known
Gengar–snow, and known Trick Room–rain using the same fixture hashes
as the [original equal-work test](early-budget.md). Use fresh fit
seeds 103 and 149, two workers, Greedy continuation, the alternating
matrix solver and the archived reserve priors. Use no fit deadline.

Compare terminal utility against full-legal-set Greedy and Tactical
root policies on 4,096 paired draws per opening, fit seed and
reference. Use the same follow-up policy on both sides and independent
audit seed `8833587423577708841`. Keep the 256-turn cap. Report native
fit times, censors and simultaneous 95% intervals across all 36
contrasts. Choosing a reply against each fitted strategy requires a
separate response-selection audit.

## Fixed-opponent results

All 12,288 fit rollouts and 147,456 independent terminal rollouts
resolved. The three equal-work fits took 272–374 ms on weighted
Rain–sand, 49–73 ms on Gengar–snow and 49–72 ms on Trick Room–rain.
The complete two-worker run took 40.49 s.

| Fixture | Seed | Reference | Asymmetric minus repeated | Asymmetric minus wider |
| --- | ---: | --- | ---: | ---: |
| Rain–sand | 103 | Greedy | −3.49 [−6.66, −0.33] | +2.61 [−0.82, 6.05] |
| Rain–sand | 103 | Tactical | −2.54 [−6.05, 0.98] | +1.17 [−2.64, 4.98] |
| Rain–sand | 149 | Greedy | −7.06 [−9.94, −4.17] | +0.39 [−2.66, 3.44] |
| Rain–sand | 149 | Tactical | −7.13 [−10.30, −3.96] | −1.32 [−4.76, 2.13] |
| Gengar–snow | 103 | Greedy | −1.46 [−3.98, 1.05] | +0.20 [−4.14, 4.53] |
| Gengar–snow | 103 | Tactical | −1.86 [−4.31, 0.60] | +2.83 [−1.31, 6.98] |
| Gengar–snow | 149 | Greedy | −3.08 [−7.36, 1.21] | −8.20 [−12.12, −4.28] |
| Gengar–snow | 149 | Tactical | −3.61 [−7.55, 0.32] | −5.57 [−9.28, −1.86] |
| Trick Room–rain | 103 | Greedy | +5.59 [3.14, 8.04] | −0.44 [−3.26, 2.38] |
| Trick Room–rain | 103 | Tactical | +1.37 [−0.50, 3.24] | +0.05 [−2.16, 2.26] |
| Trick Room–rain | 149 | Greedy | −2.47 [−5.15, 0.21] | −1.32 [−4.28, 1.64] |
| Trick Room–rain | 149 | Tactical | −0.34 [−2.31, 1.62] | +0.24 [−1.71, 2.20] |

Values are utility percentage points with simultaneous 95% intervals.
The asymmetric fit beat repetition in one comparison and lost in
three with intervals excluding zero. It lost to the wider fit in two
and the other ten intervals included zero. The uncompressed archive
has SHA-256 `d852661b65f166fe61cdee7a8ff7556a56d859a4fb00726057ca37f3a8e3b54f`.
[Fitted mixtures and independent terminal outcomes](asymmetric-prefix.jsonl.gz)

## Targeted-reply check

Freeze the three newly fitted mixtures for each condition. Search
every legal Player 2 reply separately per lineup, mixture and
continuation using the [lineup reply procedure](lineup-replies.md).
Use 64 samples per reply with selection seed `9619193552030454139`.
Evaluate the selected replies on 4,096 fresh matched draws with
validation seed `4545166403582908583`. Use Greedy and Tactical,
the original reserve weights, two workers and the 256-turn cap.
Report 36 simultaneous intervals for this second audit. The
comparisons of interest are the asymmetric fit against each of
the two equal-work alternatives.

All 1,145,856 reply-selection and 147,456 validation rollouts
resolved. Selection took 43.73–52.37 s per weighted condition,
11.64–14.22 s on Gengar–snow and 6.03–8.15 s on Trick Room–rain.
Validation took 2.21–3.71 s per condition. The full run took 310.08 s.

| Fixture | Seed | Continuation | Asymmetric minus repeated | Asymmetric minus wider |
| --- | ---: | --- | ---: | ---: |
| Rain–sand | 103 | Greedy | +0.05 [−3.19, 3.28] | +2.17 [−1.03, 5.37] |
| Rain–sand | 103 | Tactical | +0.71 [−2.71, 4.13] | +3.61 [0.14, 7.09] |
| Rain–sand | 149 | Greedy | −1.88 [−4.84, 1.09] | −0.51 [−3.67, 2.65] |
| Rain–sand | 149 | Tactical | −1.66 [−4.83, 1.51] | −0.93 [−4.39, 2.53] |
| Gengar–snow | 103 | Greedy | −0.39 [−2.16, 1.38] | +1.68 [−0.44, 3.81] |
| Gengar–snow | 103 | Tactical | −0.44 [−2.25, 1.37] | +2.34 [−0.01, 4.70] |
| Gengar–snow | 149 | Greedy | +9.18 [6.07, 12.29] | +10.69 [7.76, 13.63] |
| Gengar–snow | 149 | Tactical | −1.03 [−4.21, 2.15] | −1.54 [−4.96, 1.88] |
| Trick Room–rain | 103 | Greedy | −5.86 [−8.38, −3.34] | +0.20 [−1.05, 1.44] |
| Trick Room–rain | 103 | Tactical | −0.29 [−1.70, 1.11] | −0.07 [−1.59, 1.44] |
| Trick Room–rain | 149 | Greedy | 0.00 [−1.36, 1.36] | −0.63 [−2.23, 0.96] |
| Trick Room–rain | 149 | Tactical | +0.05 [−1.53, 1.63] | −0.12 [−1.77, 1.52] |

Against targeted replies, the asymmetric fit beat the wider fit in
two comparisons. Ten intervals overlapped zero. Against repetition,
one interval favored the asymmetric fit, one favored repetition and
ten overlapped zero. The gain over both fits on Gengar–snow seed 149
with Greedy continuation did not repeat under Tactical. Keep the
current first checkpoint and leave the asymmetric fit experimental.
[Full reply counts, selected actions and validation outcomes](asymmetric-replies.jsonl.gz)

## Reproduce

Use the pinned production source with this benchmark directory.
Apply [the earlier equal-work harness](early-budget-harness.patch.gz)
then [the asymmetric prefix patch](asymmetric-prefix.patch.gz). Run
the fixed-opponent test and remove both patches before attaching the
targeted-reply test.

```sh
results=benchmarks/decision-evaluation/provisional-quality
gzip -cd "$results/early-budget-harness.patch.gz" | git apply -
gzip -cd "$results/asymmetric-prefix.patch.gz" | git apply -
VGC_BREADTH_AUDIT_OUTPUT=/tmp/asymmetric-prefix.jsonl \
  cargo test --locked --release --lib web::breadth_strategy_audit::asymmetric_prefix -- --ignored --exact --nocapture
gzip -cd "$results/asymmetric-prefix.patch.gz" | git apply --reverse -
gzip -cd "$results/early-budget-harness.patch.gz" | git apply --reverse -
git apply "$results/lineup-replies-harness.patch"
VGC_LINEUP_REPLY_INPUT=/tmp/asymmetric-prefix.jsonl VGC_LINEUP_REPLY_OUTPUT=/tmp/asymmetric-replies.jsonl \
  cargo test --locked --release --lib web::lineup_replies::audit -- --ignored --exact --nocapture
git apply --reverse "$results/lineup-replies-harness.patch"
python3 "$results/summarize.py" /tmp/asymmetric-prefix.jsonl --asymmetric-prefix
python3 "$results/summarize.py" /tmp/asymmetric-replies.jsonl --asymmetric-replies
```

## Next experiment

Test whether higher-prior reserve lineups benefit from more opponent
coverage. Start from the [frozen Rain–sand request](../sampling-window/weighted-rain-sand-request.json).
Replace only `board.unknown_reserves.weights` with `[6,3,2,1,1,1]`.
Serialize the derived fixture in its existing key order with Python
`json.dumps` separators `(',', ':')` and no trailing newline. Its
SHA-256 is `7439a31e2f626e8dd006443d0a006c9a8352b85229165f54d59bbf7d6e1533de`.

Keep eight Player 1 actions and two samples per pair. Compare 16
opponent replies per lineup with depths `[28,20,14,12,11,11]` in
the canonical lineup order. Each fit samples 1,536 rollouts across
the six lineups. The existing fixture has 178 legal replies per
lineup, so every proposed depth fits. Use fresh fit seeds 211 and
431 and keep the action ranking and sample streams canonical. For
each fit, search all legal replies independently per lineup with
64 samples and selection seed `6432393186145031109`. Validate with
4,096 paired draws from seed `11772682419935737683`, using the
modified prior, Greedy and Tactical, the 256-turn cap and two
workers. Report four simultaneous intervals, fit and validation
runtime, and all censor counts.

[Completed reserve prior experiment](prior-allocation.md)
