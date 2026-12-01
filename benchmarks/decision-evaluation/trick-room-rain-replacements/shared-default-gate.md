# A shared 96-sample replacement gate

The two initial experiments use different exact interval thresholds.
Freeze a single threshold of `0.05 / 768` per tail for all matchups.
This covers a suite of up to 64 collected positions, three solver seeds,
and four one-sided tails per prefix. Apply it to the 96-sample prefix
and retain the 128-sample fallback. An implementation could use one
lookup table without classifying the opening.

Re-audit the 71 existing Trick Room–rain and Gengar–snow inputs first.
Use their frozen 96-sample cells and the native experiment's strategies
under the app's alternating matrix solver. A qualifying stricter gate
can only reuse a previously timed early-stop arm. Compare both mixes
against the existing independent Greedy and Tactical references. Report
the saved rollout count, modal action changes and simultaneous intervals
for up to 384 utility comparisons per suite.

Collect a fresh Rain–sand holdout from the [published roster](../fixtures/rain-sand.json)
at SHA-256 `d09810b29d43f41828afdf17c2e365d3e0ebfb9901f895f8104e1a5054b684dc`.
Use the pinned collector from `b3905f3`, both Greedy–Tactical assignments
over seeds 602365001–602365032 and its `--single-slot` condition. Keep
the first eligible decision per game, then retain the first filename in
lexical order for each duplicate replay hash. Preserve all collection
outcomes and freeze the unique replay hashes before candidate sampling.

Use solver seeds 11, 29 and 47, Greedy continuation, two threads,
256-turn cap and the app's alternating matrix solver for the paired
96/128 arms. Alternate execution order across the manifest. Audit with
4,096 independent samples per action under each of Greedy and Tactical
at seed `15262817190401693319`. Keep the shared 768-tail rule and the
384-comparison utility family. Record strategies, native fixed-work
times, censors and the observed utility change. This is a held-out
replacement audit and a fixed-work replay of the gate.

For the native timing follow-up, use the same interactive example binary
and its 30-second budget on all three suites. Measure both timing orders
over every frozen replay and solver seed, with one 768-tail table.
Verify the cells against the fixed-work archives and compare the
alternating solver's strategies with the shared-gate audit. The timer
includes the same archived matrix algorithm as the earlier native test.
Apply the same collection-seed grouped bootstrap for descriptive timing
intervals. The earlier control checks cover this same execution path.

## Strategy audit

The shared threshold selected one of 129 Trick Room–rain prefixes and
27 of 84 Gengar–snow prefixes. The stricter threshold removed the one
early stop that had changed weights under the app's matrix solver.
Every selected strategy exactly matched its 128-sample strategy in
both suites. The conditional utility changes were zero under both
Greedy and Tactical references.

The Rain–sand collector finished in 0.056 s. It reached an eligible
decision in 51 of 64 games, with 13 ending first and none capped.
Deduplication left 26 distinct replays. The pinned native CLI checked
the ordered two-choice set for all 51 saved replays. None of the 78
Rain–sand prefixes qualified under the shared 768-tail table. All
34,944 candidate and 425,984 reference rollouts resolved. The full
128-sample solves took 4.74 native seconds and the reference solves
took 56.71 native seconds. The gate selected the full solve every time.
[Collection](rain-sand-default-collection.json.gz) · [Manifest](rain-sand-default-fixtures.sha256) · [Candidate and reference outcomes](shared-default-gate.json.gz)

## Shared native timing

All 582 paired timings matched the archived payoff cells and the
expected strategies. Every strategy under the app's alternating solver
matched between arms. All 294,400 timed rollouts resolved. The staged
and fixed results also agreed when the two control fixtures were rerun.

| Matchup | Fixed / staged native time | Native time saved [descriptive 95% interval] | Rollout work saved |
| --- | ---: | ---: | ---: |
| Trick Room–rain | 13.54 / 13.68 s | −0.99% [−4.04%, +1.34%] | 128 of 66,048 (0.19%) |
| Gengar–snow | 11.90 / 11.08 s | +6.87% [−0.84%, +14.78%] | 3,456 of 43,008 (8.04%) |
| Rain–sand | 4.97 / 4.87 s | +2.14% [−0.53%, +4.62%] | 0 of 39,936 (0.00%) |

All descriptive timing intervals span zero, including the Rain–sand
control with identical rollout work. Gengar–snow's native gain varied
from 12.61% when fixed ran first to 1.40% when staged ran first. The
shared gate demonstrated lower rollout work on Gengar–snow, with
inconclusive native time savings on this host. Keep it experimental.
[Shared native timings and repeated control cases](shared-default-native.json.gz)

Reproduce the fixed-work audit with `shared_default_gate.py PINNED_SOLVER
OUTPUT`. Use the [interactive benchmark binary](native-default-budget.md#reproduction)
for `native_shared_default.py BINARY TRICK_POSITIONS OUTPUT`. Both
runners use the archived 768-tail protocol and validate fixture hashes.

## Next experiment

The solver republishes the coverage vector after each breadth batch.
On the 1,164 complete native arms above, coverage changed once per arm
and no censor count changed. The 294,400 rollouts therefore account for
147,200 two-cell batches and 146,036 publications of already-current
coverage. Test publishing group coverage only when a group gains a
sampled cell or the censor count increases. Preserve the first update
and the independent per-sample counter.

Freeze the same 97 replay hashes and solver seeds 11, 29 and 47. Use
the fixed 128-sample interactive path, Greedy continuation, two threads,
and paired execution orders. Compare complete cells, all strategies,
and counter snapshots after initial coverage, at a deadline, and after
a cancellation. For ordinary-move behavior, use the archived six-lineup
Rain–sand request at SHA-256
`13d4d8d5dbe61c6a91f56dd8d6c366e95612e1a72e909d0e82358f21e5f88003`.
Keep the 30-second deadline, one rollout per pair and seed 1 on that
request. Compare provisional events and sampled-pair coverage in four
alternating timing pairs. [Frozen weighted request](../sampling-window/weighted-rain-sand-request.json)
