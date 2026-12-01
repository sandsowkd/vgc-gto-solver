# Terminal audit of the first breadth checkpoint

Freeze the production sampler and policy source at
`f804d5fcccd344331de8f57814d52bf3db2d65d3`. Capture Player 1's
mixed strategies at action depths 8 and 96 and at full coverage. Use
the six-lineup Rain–sand opening and the known-lineup Gengar–snow
opening. Keep their original board and reserve prior. Fit each
position at seeds 1 and 29 with one Greedy rollout per pair, the
alternating solver, two workers and no sampling deadline. The
production checkpoint solver still has its 100 ms cap.
[Weighted Rain–sand](../sampling-window/weighted-rain-sand-request.json) · [Known Gengar–snow](../solve-stream-parser/gengar-snow-request.json)

For each position and fit seed, play 4,096 paired terminal samples
under each of two references. In the Greedy reference, Player 2
chooses its root action with Greedy and both sides follow Greedy.
Repeat the same design with Tactical. In each paired sample, reuse
the sampled reserve lineup, Player 1's strategy draw, Player 2's
root choice and the rollout seed across the three strategies.
Select both root choices before either is played. Player 1's
mixture stays the same across all reserve lineups. Player 2 chooses
from the concrete lineup with its usual perfect-information policy.
This tests the displayed Player 1 recommendations against fixed
reference opponents with fresh battle seeds.

Use audit seed `6512082103729376555`, disjoint counter streams
per fixture, fit seed and reference, and 256 turns per terminal
rollout. Report expected terminal utility with half credit for
draws. Keep censored samples with interval endpoints instead of
assigning them a point outcome. Use simultaneous 95% paired
empirical Bernstein intervals over the 24 comparisons. Report
runtime, outcome counts, and any changed strategy support.

The Rain–sand request has SHA-256
`13d4d8d5dbe61c6a91f56dd8d6c366e95612e1a72e909d0e82358f21e5f88003`.
The Gengar–snow request has SHA-256
`a4d796aef41f5bd5f484e931ae773abdfebf1fc82fd07ad1c216e117b6d5a74c`.

## Results

The weighted Rain–sand strategies were fit at 384, 55,296 and 126,024
sampled pairs. The Gengar–snow strategies were fit at 64, 9,216 and
65,484. All 383,016 fit rollouts and 98,304 independent audit rollouts
resolved. Full coverage took 25.69–26.03 s on Rain–sand and 17.20–20.08 s
on Gengar–snow. Each 12,288-rollout reference took 2.08–3.85 s. The
three strategies had different joint-action support in each fit.

Differences below are expected terminal utility in percentage points.
Intervals are simultaneous across all 24 contrasts.

| Fixture | Seed | Reference | Depth 96 minus depth 8 | Full minus depth 8 | Full minus depth 96 |
| --- | ---: | --- | ---: | ---: | ---: |
| Rain–sand | 1 | Greedy | +9.79 [6.14, 13.44] | +7.32 [3.83, 10.82] | −2.47 [−6.45, 1.52] |
| Rain–sand | 1 | Tactical | +7.91 [4.00, 11.82] | +6.62 [2.75, 10.48] | −1.29 [−5.62, 3.03] |
| Rain–sand | 29 | Greedy | +13.53 [9.54, 17.51] | +12.72 [8.87, 16.57] | −0.81 [−4.85, 3.24] |
| Rain–sand | 29 | Tactical | +12.65 [8.36, 16.93] | +12.57 [8.46, 16.68] | −0.07 [−4.43, 4.28] |
| Gengar–snow | 1 | Greedy | −32.47 [−37.17, −27.77] | −37.45 [−42.19, −32.71] | −4.98 [−10.17, 0.21] |
| Gengar–snow | 1 | Tactical | −39.65 [−44.22, −35.07] | −40.33 [−44.93, −35.74] | −0.68 [−5.74, 4.38] |
| Gengar–snow | 29 | Greedy | −6.93 [−11.61, −2.26] | −23.66 [−28.54, −18.77] | −16.72 [−21.49, −11.95] |
| Gengar–snow | 29 | Tactical | −11.33 [−15.88, −6.78] | −29.32 [−34.09, −24.55] | −17.99 [−22.76, −13.23] |

The deeper strategies scored better against both tested opponents on
weighted Rain–sand. The first checkpoint scored better against those
policies on Gengar–snow. The reference opponents choose from the full
legal action set with a fixed policy. These outcomes measure play into
those responses and the strategies' sensitivity to the matchup.
[Raw terminal outcomes and fitted strategies](terminal-audit.jsonl.gz) · [Equal-work follow-up](early-budget.md)

## Reproduce

Apply [the research harness](audit-harness.patch.gz) to the pinned
revision and run the ignored benchmark explicitly from the root. Point
the output variable to a new path.

```sh
VGC_BREADTH_AUDIT_OUTPUT=/tmp/terminal-audit.jsonl \
  cargo test --locked --release --lib web::breadth_strategy_audit::audit -- --ignored --nocapture
python3 benchmarks/decision-evaluation/provisional-quality/summarize.py /tmp/terminal-audit.jsonl
```
