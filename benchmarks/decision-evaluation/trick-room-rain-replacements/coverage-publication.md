# Publishing changed group coverage

Freeze `8b6aa0a6d6faf03bbe85ef6f98e53f29898988c6`. Compare the existing
breadth sampler with a patch that publishes group coverage after the
first processed batch and whenever a group gains a sampled cell or
censoring changes. Per-sample and per-cell counters stay in the sampler.
Both builds use the same benchmark wrapper.

For replacement timing, use the 97 published-roster replay hashes
from the shared-gate experiments, solver seeds 11, 29 and 47, two
threads, 128 samples per pair, Greedy continuation and the app's
alternating matrix solver. The gate is disabled for this test. Run
one baseline-first pair and one candidate-first pair per case, with the
first order alternating across cases. Time the interactive solve after
replay setup. Check every cell, strategy, warning, initial checkpoint
snapshot and final progress snapshot between arms. Use the prior
collection-seed grouped bootstrap for descriptive timing intervals.
[Frozen replay suite](shared-default-native.json.gz)

Repeat the one-turn cap, expired deadline, deadline after the initial
checkpoint and cancellation after that checkpoint on the two archived
control fixtures. Compare sampled counts, censored counts and result
availability, including control snapshots. [Frozen control cases](native-default-budget.md)

For the ordinary-move comparison, post the frozen weighted Rain–sand
request to both release servers through the local streaming API. Use
one thread, seed 1, 30 seconds and one rollout per action pair. Run
four pairs with alternating first arm. Record provisional coverage and
strategies, final coverage, censored rollouts and timing. Capture stream
arrival times on loopback. This measures the native and local API path.
[Six-lineup request](../sampling-window/weighted-rain-sand-request.json)

## Replacement results

All 582 timing pairs matched every result field except measured timing,
including cell outcomes, strategies, warnings and progress snapshots.
All 297,984 timed rollouts resolved. Each complete two-cell solve
published coverage once with the patch instead of after all 128 batches.
The patch therefore avoided 73,914 writes across the 582 candidate runs.

| Matchup | Baseline / candidate native seconds | Native time saved [descriptive 95% interval] |
| --- | ---: | ---: |
| Trick Room–rain | 16.13 / 15.92 | +1.26% [−2.15%, +5.26%] |
| Gengar–snow | 10.90 / 10.79 | +1.00% [−3.92%, +5.53%] |
| Rain–sand | 5.47 / 5.42 | +0.98% [−2.41%, +4.12%] |

All intervals include zero. Both control fixtures matched under the
forced one-turn cap, already-expired deadline, deadline after the
first checkpoint, and cancellation after that checkpoint. The cap
recorded 256 censored rollouts per arm and returned no point solution.
Cancellation returned the same error and retained two observed samples.
[Paired native results and full control records](coverage-publication-native.json.gz)

## Weighted six-lineup results

Every 30-second request returned a provisional strategy in about
27.7 seconds. Each arm emitted the same strategy and coverage at
384, 3,456, 13,824 and 55,296 sampled pairs. The final candidate
coverage changes in execution order were −473, +5,711, −5,608 and
+6,953 pairs. Their median was +2,619. The median final response
arrived 8 ms earlier with the patch, with individual differences
from 1 to 27 ms earlier. Every run had one deadline-cancelled
rollout in coverage and zero capped cells in the matrix. With one
sample per pair most processed batches already change group coverage.
The paired results do not establish a consistent latency or coverage
improvement. Keep the change experimental.
[Loopback stream events and final counters](coverage-publication-weighted.json.gz)

## Reproduction

Start from the pinned revision. Apply the [shared benchmark harness](coverage-publication-harness.patch.gz)
and build `cargo build --locked --release --bin server --example
bench_coverage_updates`. Keep copies of the two baseline executables.
Apply the [candidate patch](coverage-publication.patch.gz) and rebuild
both binaries. Run the Python script with `native BASELINE_BENCH
CANDIDATE_BENCH REPORT --trick-positions TRICK_POSITIONS` and with
`weighted BASELINE_SERVER CANDIDATE_SERVER REPORT`. The weighted runner
starts both servers on ephemeral loopback ports. [Binary fingerprints](coverage-publication-binaries.sha256)

The next independent check varies the number of workers on this exact
weighted request. [Worker-count protocol](weighted-thread-count.md)
