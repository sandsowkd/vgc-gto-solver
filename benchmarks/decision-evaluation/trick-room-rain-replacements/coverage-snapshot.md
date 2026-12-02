# Reuse coverage counts at search checkpoints

Freeze production source at `190dbe891144c3e3670544216a6622d4f3eadb3b`.
The breadth sampler already tracks which cells and lineup groups were
sampled. The candidate keeps the total sampled pairs and attempts as
part of that tally and uses it at checkpoints and completion. The
baseline scans the full cell matrix to produce each coverage snapshot.
This test leaves sampling order, branching, seeds, cancellation and
the root matrix solve unchanged.

Reuse the [paired stream protocol](breadth-batch.md). Run four
alternating 30-second pairs on the six-lineup Rain–sand fixture at
one worker and four at two workers. Use the same seed 1, one Greedy
rollout per pair and separate loopback servers. Run Gengar–snow and
small doubles as fixed-work controls, with two workers and a
60-second budget. The report records the exact request and binary
hashes. Compare arrival time, sampled pairs, result kind, deadline
interruptions, capped rollouts, and shared strategy and coverage
checkpoint hashes. Use paired medians and observed ranges. Record
cgroup CPU counter deltas for every arm.

The candidate's regression test mixes turn caps with a deadline
interruption in a two-round matrix. It checks checkpoint, final
and job progress totals. Fixed-work streams must preserve canonical
results. Repeated latency or coverage gains would support testing
this on a second large weighted opening.

Also time the snapshot operation in isolation on a synthetic 118×1,068
matrix with the same six groups and 55,296 sampled pairs. Compare the
old scan with the candidate's tally in the same native release binary.
Check complete output equality and run eight alternating pairs of 50
snapshots per arm. This measures snapshot CPU time on the one matrix.

## Results

The isolated scan took a median of 717 microseconds per snapshot
(observed range 666–772). Copying the tally took 0.016 microseconds
(0.015–0.022). The synthetic snapshots matched exactly.

| Workers | Final sampled pairs, paired change [range] | First checkpoint time, paired change [range] | Full solves, baseline / candidate |
| --- | ---: | ---: | ---: |
| 1 | −815 [−3,124, +3,929] | −10.8 ms [−22.7, +19.2] | 0/4 / 0/4 |
| 2 | −805 [−13,230, +2,469] | +4.0 ms [−31.0, +125.1] | 3/4 / 1/4 |

The paired median final response changed by −1.8 ms at one worker
(−28.6 to +33.8) and +1,240 ms at two (−2,960 to +3,746). All 32
shared checkpoint hashes matched. Every full weighted strategy hash
agreed. There were five baseline and seven candidate deadline
interruptions, with zero capped matrix rollouts.

The 65,484-pair Gengar–snow and 5,760-pair doubles controls had
identical canonical results and checkpoint hashes. Their 142,488
rollouts all resolved. Formatting, strict Clippy and all 42 regular
release tests passed, including the censoring regression. The avoided
scan was measurable in isolation. The API runs showed mixed latency
and coverage, so keep the candidate experimental.
[Paired streams, CPU counters and snapshot timings](coverage-snapshot.json.gz) · [Prototype patch](coverage-snapshot.patch.gz)

## Reproduce

Build the release server at the pinned revision and save the binary.
Apply the prototype patch and build a second release server. Run the
native snapshot control with `cargo test --locked --release --lib
matrix::breadth::tests::coverage_snapshot_timing -- --ignored --exact
--nocapture`, then use `breadth_batch.py BASELINE CANDIDATE REPORT
--baseline-revision 190dbe891144c3e3670544216a6622d4f3eadb3b` for
the paired stream timings.
