# Targeted replies against equal-work early solves

Use production solver source at `12e2165a9d5c33f85fa5a3353eebd7ea6cb27aa3`.
Freeze the three Player 1 mixtures for each of the three openings at
fit seeds 23 and 73. Reuse the [early-budget archive](early-budget.jsonl.gz)
with no refitting. The [original protocol](early-budget.md) records the
fixture hashes. The uncompressed strategy archive has SHA-256
`f9deb710effbfe70015245294191918fda94ee99af572aadea11dde34049672a`.

Search every legal Player 2 joint reply with 64 terminal rollouts per
reply, mixture and continuation. Player 2 can select one reply per
lineup. The weighted Rain–sand fixture uses six equally weighted
lineups, with the same Player 1 mixture for every lineup. Player 2
minimizes Player 1's upper censoring endpoint and breaks ties by
canonical action index. Both sides use Greedy follow-up in one
condition and Tactical in the other. Use selection seed
`3318129907823630969` with separate streams per condition and lineup.

For validation, freeze each selected reply and use fresh seed
`10587028792631191571`. Use 4,096 paired samples per position, fit seed
and continuation. The three mixtures share the drawn lineup, the
uniform strategy draw and the rollout seed within each sample.
Use two workers and cap each rollout at 256 turns. Report 36
simultaneous 95% paired Bernstein intervals. The primary contrast is
depth 8 with four samples per pair minus depth 16 with one. The
lower-work depth 8 single-sample fit is a control.

## Exhaustive search results

All 1,145,856 selection and 147,456 validation rollouts resolved. The
search evaluated 178 replies in each Rain–sand lineup, 306 on
Gengar–snow and 118 on Trick Room–rain. Selection took 38.10–61.92 s
per weighted condition, 10.95–14.27 s on Gengar–snow and 3.40–5.02 s
on Trick Room–rain. Each validation took 1.67–3.81 s. The complete
two-worker audit took 299.75 s.

| Fixture | Seed | Continuation | Repeated samples minus wider prefix | Repeated samples minus lower-work fit |
| --- | ---: | --- | ---: | ---: |
| Rain–sand | 23 | Greedy | +4.37 [1.05, 7.69] | +3.20 [0.72, 5.68] |
| Rain–sand | 23 | Tactical | −0.51 [−4.06, 3.04] | +0.93 [−1.63, 3.48] |
| Rain–sand | 73 | Greedy | +0.32 [−3.04, 3.68] | +1.83 [−1.20, 4.86] |
| Rain–sand | 73 | Tactical | +0.95 [−2.79, 4.70] | −0.81 [−4.40, 2.79] |
| Gengar–snow | 23 | Greedy | +6.32 [3.10, 9.54] | +4.10 [0.67, 7.53] |
| Gengar–snow | 23 | Tactical | +4.22 [1.83, 6.61] | −2.42 [−4.74, −0.09] |
| Gengar–snow | 73 | Greedy | −3.37 [−5.74, −1.00] | −5.22 [−7.81, −2.64] |
| Gengar–snow | 73 | Tactical | −9.28 [−12.96, −5.59] | −1.05 [−4.24, 2.14] |
| Trick Room–rain | 23 | Greedy | −1.71 [−3.72, 0.30] | −0.85 [−2.70, 0.99] |
| Trick Room–rain | 23 | Tactical | +1.44 [−0.48, 3.36] | +1.68 [−0.18, 3.55] |
| Trick Room–rain | 73 | Greedy | +3.81 [1.67, 5.95] | +2.44 [0.10, 4.78] |
| Trick Room–rain | 73 | Tactical | −0.02 [−1.56, 1.51] | +0.37 [−1.22, 1.96] |

Values are utility percentage points with simultaneous 95% intervals.
Four equal-work intervals favored repeated samples, two favored wider
coverage and six included zero. The Gengar–snow result reversed across
fit seeds under both continuations. The cheaper first fit beat the
repeated-sample fit in two comparisons and lost in three with intervals
excluding zero. Keep repeated sampling experimental.
[Exhaustive response counts, selections and holdout outcomes](lineup-replies.jsonl.gz)

## Shared shortlist follow-up

For each fixture, fit seed, continuation and lineup, take the three
lowest upper endpoint replies from each mixture's exhaustive search.
Use canonical action indices to break ties. All three mixtures face
the same deduplicated pool of up to nine replies. Re-estimate each
reply against each mixture with 256 fresh samples and seed
`15458403699634345001`. Select one reply per arm and lineup with the
same endpoint and tie rule. Validate with 4,096 paired samples under
seed `4927223825110397307`. Use the original weights, caps and
simultaneous intervals. The shortlist fits followed by an independent
validation test the ranking under a common set of well-sampled
counter candidates. The exhaustive search supplies the candidates.
Its uncompressed output has SHA-256
`e3b896f463ff6f5dbce51aeef9cd9e426e19c3999fa1dc97de562d607831cf49`.

The shared pools contained four to nine legal replies per lineup and
condition. Re-estimation changed 65 of 96 selected replies. All
139,776 selection and 147,456 validation rollouts resolved. Reply
fitting took 0.59–7.10 s per condition, validation took 2.21–3.96 s,
and the complete run took 70.17 s.

| Fixture | Seed | Continuation | Repeated samples minus wider prefix |
| --- | ---: | --- | ---: |
| Rain–sand | 23 | Greedy | +3.66 [0.44, 6.89] |
| Rain–sand | 23 | Tactical | +1.61 [−1.84, 5.07] |
| Rain–sand | 73 | Greedy | −0.68 [−3.98, 2.61] |
| Rain–sand | 73 | Tactical | −2.71 [−6.41, 0.99] |
| Gengar–snow | 23 | Greedy | +3.03 [0.07, 5.99] |
| Gengar–snow | 23 | Tactical | +4.20 [1.88, 6.52] |
| Gengar–snow | 73 | Greedy | −4.10 [−6.49, −1.71] |
| Gengar–snow | 73 | Tactical | +1.78 [−1.26, 4.82] |
| Trick Room–rain | 23 | Greedy | −0.59 [−2.25, 1.08] |
| Trick Room–rain | 23 | Tactical | +0.73 [−0.83, 2.30] |
| Trick Room–rain | 73 | Greedy | +0.78 [−0.80, 2.36] |
| Trick Room–rain | 73 | Tactical | +0.15 [−1.39, 1.69] |

Three intervals favored repeated samples, one favored the wider
prefix and eight included zero. The Gengar–snow Greedy ranking still
reversed between seeds. The lower-work fit beat repeated sampling by
7.35 points on the same seed 73 Greedy reference (4.70–10.00). The
other eleven comparisons with the lower-work fit included zero. Keep
the current first checkpoint. The next equal-work candidate widens
the opponent's early action set while repeating samples.
[Shared pools, reply counts and holdout outcomes](shared-replies.jsonl.gz) · [Asymmetric prefix test](asymmetric-prefix.md)

## Reproduce

Keep the benchmark directory from the results revision beside the
pinned production source. Apply [the temporary test attachment](lineup-replies-harness.patch)
and give both runs new report paths. Run the exhaustive audit before
the shared-shortlist audit.

The shared rollout code reproduced the earlier pilot's selection and
validation records exactly outside timing fields. Replaying the unique
strategy draws against the archived probabilities and the Rust-parsed
probabilities selected the same actions in all 479,232 checks across
the two runs here and the asymmetric targeted audit. Every
probability round-trip difference was below `5.56e-17`.

```sh
results=benchmarks/decision-evaluation/provisional-quality
git apply "$results/lineup-replies-harness.patch"
gzip -cd "$results/early-budget.jsonl.gz" > /tmp/early-budget.jsonl
VGC_LINEUP_REPLY_INPUT=/tmp/early-budget.jsonl VGC_LINEUP_REPLY_OUTPUT=/tmp/lineup-replies.jsonl \
  cargo test --locked --release --lib web::lineup_replies::audit -- --ignored --exact --nocapture
VGC_LINEUP_REPLY_INPUT=/tmp/early-budget.jsonl VGC_LINEUP_REPLY_OUTPUT=/tmp/shared-replies.jsonl \
  VGC_LINEUP_REPLY_SHORTLIST=/tmp/lineup-replies.jsonl \
  cargo test --locked --release --lib web::lineup_replies::audit -- --ignored --exact --nocapture
python3 "$results/summarize.py" /tmp/lineup-replies.jsonl --lineup-replies
python3 "$results/summarize.py" /tmp/shared-replies.jsonl --shared-replies
git apply --reverse "$results/lineup-replies-harness.patch"
```
