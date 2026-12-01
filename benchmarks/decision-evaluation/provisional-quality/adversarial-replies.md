# Gengar–snow response selection pilot

Use the Gengar–snow opening and the three archived Player 1 strategies
fit at seed 1 in the [terminal audit](README.md). Freeze production engine
and policy code at `f804d5fcccd344331de8f57814d52bf3db2d65d3`. The
uncompressed terminal strategy archive has SHA-256
`4356fe9a2f722abf82db60401332a7c2df403fa6392ad33058e9533c043b5f34`.
The [Gengar–snow request](../solve-stream-parser/gengar-snow-request.json)
has SHA-256 `a4d796aef41f5bd5f484e931ae773abdfebf1fc82fd07ad1c216e117b6d5a74c`.

For each fitted strategy, select a separate Player 2 response from
all 306 legal joint actions. For each action, draw 64 matched rollout
samples with the Player 1 mixture and the same continuation on both
sides. Repeat for Greedy and Tactical. Use selection seed
`12476982897784155211`, sharing root-action and battle draws between
strategies and between candidate replies in each condition. Minimize
Player 1's observed terminal utility using its upper censoring endpoint.
Break ties by canonical action index.

Freeze those selected replies before evaluating with 4,096 fresh
matched seeds per continuation from seed `17204746616972002019`.
Keep the 256-turn cap and two workers for both stages. Report selected
actions, all fit counts, held-out terminal utility, runtime, censoring,
and simultaneous 95% paired Bernstein intervals across the six
holdout contrasts. The response search is specific to these frozen
strategies and continuation policies.

## Results

All 117,504 response-selection rollouts and 24,576 fresh validation
rollouts resolved. Selection took 17.30 s with Greedy and 18.77 s with
Tactical. Validation took 2.95 s and 2.99 s, respectively. Greedy
selected separate replies for the three strategies at canonical
indices 296, 302 and 292 (zero-based). Tactical selected the double
switch into Mimikyu and Mudsdale for all three, at index 292.

| Continuation | Depth 8 utility | Depth 96 utility | Full utility | Depth 96 minus depth 8 | Full minus depth 8 | Full minus depth 96 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Greedy | 5.32% | 10.21% | 13.55% | +4.88 [2.14, 7.62] | +8.23 [5.26, 11.19] | +3.34 [0.16, 6.53] |
| Tactical | 9.18% | 11.23% | 13.79% | +2.05 [−0.96, 5.06] | +4.61 [1.72, 7.51] | +2.56 [−0.73, 5.86] |

Differences are utility percentage points with simultaneous 95%
intervals. For these seed 1 mixtures, the first checkpoint beat the full
strategy against fixed Greedy and Tactical root policies in the earlier
audit. With selected replies, the full strategy scored higher under
both continuations. The reply search tests selected counters on one
position with 64 fit samples per reply. The held-out utility estimates
apply to those replies.
[Response counts, selected actions and validation samples](adversarial-replies.jsonl.gz)

## Reproduce

Use the pinned production source and retain this benchmark directory
with the results and [shared rollout code](reply_rollouts.rs). Copy
[the research example](adversarial_replies.rs) under `examples/`.
Decompress the input archive and select a new report path.

```sh
results=benchmarks/decision-evaluation/provisional-quality
cp "$results/adversarial_replies.rs" examples/adversarial_replies.rs
gzip -cd "$results/terminal-audit.jsonl.gz" > /tmp/terminal-audit.jsonl
cargo run --locked --release --example adversarial_replies -- \
  benchmarks/decision-evaluation/solve-stream-parser/gengar-snow-request.json \
  /tmp/terminal-audit.jsonl /tmp/adversarial-replies.jsonl
python3 "$results/summarize.py" /tmp/adversarial-replies.jsonl --replies
```

## Next experiment

Extend the pilot to the three [early-budget](early-budget.md) fits at
seeds 23 and 73 on the same three published-roster fixtures. Use the
existing archived mixtures without refitting. The uncompressed input
archive has SHA-256
`f9deb710effbfe70015245294191918fda94ee99af572aadea11dde34049672a`.
Select a separate reply per positive-weight lineup for weighted
Rain–sand. Use all legal Player 2 replies in each lineup, 64 samples
per reply and continuation, and a fresh selection seed
`3318129907823630969`. Validate the frozen replies on 4,096 paired
samples per fit and reference using seed `10587028792631191571`.
Sample the lineup according to the archived prior in the validation
runs. Keep both continuations and the 256-turn cap. The primary
contrast remains depth 8 with four samples versus depth 16 with one.
Report the lower-work fit too, with simultaneous intervals over all
36 contrasts. This gives each early-budget arm the same response
search work and tests whether its gains survive a targeted reply.

[Completed multi-lineup audit](lineup-replies.md)
