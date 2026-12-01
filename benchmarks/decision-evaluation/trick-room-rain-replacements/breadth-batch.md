# Sampling 96 or 192 action pairs per batch

Freeze `f804d5fcccd344331de8f57814d52bf3db2d65d3` and compare the
existing 96-pair batch with 192. Change all three chunk sizes in
`src/matrix/breadth.rs`. Leave action traversal, initial checkpoint
depths (8, 24, 48 and 96), seed derivation and per-rollout deadline
checks in place.

Run four alternating 30-second pairs at one worker and four at two
workers on the [weighted Rain–sand request](../sampling-window/weighted-rain-sand-request.json).
The experiment uses seed 1, one Greedy sample per pair, the archived
six-lineup prior and the alternating solver. Each build is served on
a separate ephemeral loopback port with a two-worker limit. Requests
run sequentially and the worker counts alternate between pairs. The
runner verifies the effective worker count in each response.

Record first checkpoint and final arrival times, final coverage by
lineup, cutoff and capped rollouts, and full versus provisional
results. Compare shared checkpoint hashes and any matched full results.
For each arm, take deltas of the cgroup `cpu.stat` counters. These
counters describe the entire cloud cgroup during the request.
Use paired medians and observed ranges. Repeated coverage gains and
unchanged early strategies would support testing a second weighted
opening. A fixed-work timing from one control is a single observation.

For the fixed-work controls, enable the same breadth path on archived
Gengar–snow and doubles requests. Use two workers and a 60-second budget
so both arms can finish the same work. Compare the canonical result and
checkpoint hashes after removing the native runtime fields. Source and
effective request hashes are in the report.
[Gengar–snow fixture](../solve-stream-parser/gengar-snow-request.json) · [Doubles fixture](../solve-stream-parser/complete-request.json)

## Results

The 192-pair batches covered more pairs in three one-worker trials and
two two-worker trials. The 30-second weighted position has 126,024
legal pairs. Changes below are candidate minus baseline. Ranges are
observed across four pairs per worker count.

| Workers | Coverage change, paired median [range] | First checkpoint change, paired median [range] | Full solves, 96 / 192 |
| --- | ---: | ---: | ---: |
| 1 | +2,739 [−716, +11,124] | −2.2 ms [−22.4, +30.9] | 0/4 / 0/4 |
| 2 | +1,793 [−9,036, +18,794] | +10.0 ms [−44.8, +25.6] | 1/4 / 1/4 |

All 32 shared checkpoint comparisons matched exactly at 384, 3,456,
13,824 and 55,296 sampled pairs. The two full strategies also matched.
Final response time changed by a paired median +0.4 ms at one worker
and +27.3 ms at two. Deadline cancellations totaled 9 for the baseline
and 10 for the candidate. None of the matrix rollouts hit the turn or
decision cap. The cgroup registered zero or one throttled periods at
one worker and 7–35 at two, with no consistent direction in the paired
throttling changes.

Both builds completed the 65,484 Gengar–snow pairs and the 5,760 doubles
pairs with identical canonical results and checkpoint hashes. All
142,488 fixed-work control rollouts resolved. Their single final-response
pairs were 14.884 → 15.783 s and 0.351 → 0.417 s respectively. Formatting,
strict Clippy and all 41 Rust release tests passed on the candidate.

Coverage and latency varied at both worker counts. Keep 96-pair
batches. The next evaluation measures the playing utility of the early
strategies independently of batch timing.
[Raw paired results and CPU counters](breadth-batch.json.gz) · [Experimental patch](breadth-batch.patch.gz) · [Terminal audit](../provisional-quality/)

## Reproduce

Build the release `server` at the baseline revision with `cargo build
--locked --release --bin server`. Save it outside `target`, apply the
compressed patch, rebuild and save the candidate as a separate binary.
Run `python3 breadth_batch.py BASELINE_SERVER CANDIDATE_SERVER REPORT`
from this directory on a host with a two-worker server limit and Linux
cgroup v2 CPU counters. The two-worker host used for the timings had
a two-core cgroup quota and three eligible CPUs.
