# Replacement continuation audit

Greedy and Tactical continuations each received the current replacement budget
of 128 rollouts per action. The starting positions are all seven saved
unilateral replacements from the published-roster pilot and the Gengar–sand
holdout. The candidates use seeds 11, 29 and 47. Both continuation references
use seed 291509317854391387 and 4,096 independent terminal samples per action.
All runs use two threads and the same pinned solver binary at `c7af80a`.

For each seed and position, both candidates face the same reference for each
model. The expected utility difference uses the replacement chooser’s
perspective. The 95% simultaneous intervals apply weighted Hoeffding to the
difference and adjust for all 42 comparisons. These are decision-point
audits on preserved positions. They do not estimate whole-game win rates.

## Results

Switching continuation models changed the strategy mix in four of 21
position–seed comparisons. Across both references, one simultaneous interval
excluded zero, and it favored Greedy. On Gengar–sand replay 1389371874 at seed
11, Tactical shifted from `switch 3, pass` to `switch 4, pass`. The change
cost 7.25 percentage points on the Greedy reference (−11.47 to −3.04 pp).
On the Tactical reference, it changed utility by −0.12 pp (−4.34 to +4.10 pp).

Across the four scored reports, all 250,880 executed rollouts resolved,
including repeated runs to check stability across references. Median native
candidate times were 84 ms for Greedy and 79 ms for Tactical, with overlapping
observed ranges of 57–151 ms and 55–120 ms. Equal sample counts are the primary
compute control here. The data does not support changing the replacement
continuation to Tactical.

## Equal-sample pooled follow-up

The follow-up pooled each action’s terminal counts from 64 Greedy and 64
Tactical rollouts and used the same frozen references. Greedy shared the
baseline seed. Each Tactical seed was derived by XOR with the constant saved
in the report, so the two strata used separate rollout streams. The native
matrix solver reproduced every saved 128-Greedy strategy before fitting the
pooled matrices.

The pooled mix changed four of 21 choices, all on Rain–sand. It matched the
Greedy mix on the Gengar–sand disagreement. Estimated chooser differences
ranged from −0.24 to 0 percentage points on the Greedy reference and −0.70 to
0 on the Tactical reference. All simultaneous intervals included zero. All
5,376 new terminal rollouts resolved. The two stratum solves took a median
101 ms combined, excluding the extra matrix CLI call. This is an exploratory
equal-sample comparison. Keep the 128-Greedy replacement default.

Next, collect single-slot unilateral replacements from the published
Trick Room–rain opening with `collect_replacements --single-slot` and
fixed seeds 602360041–602360072. Freeze the first eligible position for
each seed and policy assignment, retain end-first and capped counts, then
repeat the same three continuation configurations on those fresh positions.

## Reproduce

Use the pinned revision in [baseline-revision.txt](baseline-revision.txt).
The full [position hashes](fixtures.sha256) can be checked from the repository
root with `sha256sum -c`. The two source sets are
[published replacements](../published-replacements/positions/) and
[Gengar–sand holdout positions](../gengar-sand-holdout/positions/).

```bash
fixtures=()
for fixture in benchmarks/decision-evaluation/{published-replacements,gengar-sand-holdout}/positions/*.json; do
  fixtures+=(--fixture "$fixture")
done
mkdir -p /tmp/replacement-audit
for reference in greedy tactical; do
  for candidate in greedy tactical; do
    python3 scripts/evaluate_strategy.py --profile deep --samples 128 \
      --reference-samples 4096 --reference-seed 291509317854391387 \
      --threads 2 --policy "$candidate" --reference-policy "$reference" \
      "${fixtures[@]}" --output "/tmp/replacement-audit/$candidate-on-$reference.json"
  done
done
python3 benchmarks/decision-evaluation/replacement-continuation-audit/summarize.py \
  /tmp/replacement-audit /tmp/replacement-audit/comparison.json
```

[Paired utility differences and intervals](comparison.json) ·
[Greedy candidate on Greedy reference](greedy-on-greedy.json.gz) ·
[Tactical candidate on Greedy reference](tactical-on-greedy.json.gz) ·
[Greedy candidate on Tactical reference](greedy-on-tactical.json.gz) ·
[Tactical candidate on Tactical reference](tactical-on-tactical.json.gz)

To recompute the pooled follow-up using the frozen reference reports and
the pinned CLI binary:

```sh
python3 benchmarks/decision-evaluation/replacement-continuation-audit/pooled.py \
  benchmarks/decision-evaluation/replacement-continuation-audit \
  target/release/vgc-gto-solver /tmp/pooled-replacements.json
```

[Raw stratum results, mixtures and intervals](pooled.json).
