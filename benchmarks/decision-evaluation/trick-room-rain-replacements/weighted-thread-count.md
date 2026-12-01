# Worker count for six unknown reserve lineups

Use one release server built from baseline `8b6aa0a` with the benchmark
wrapper and original coverage behavior. Use the frozen weighted
Rain–sand request at `13d4d8d5dbe61c6a91f56dd8d6c366e95612e1a72e909d0e82358f21e5f88003`.
Freeze the seed at 1, the existing prior weights, the alternating
solver and its iteration limit, the 30-second budget and one Greedy
rollout per pair. Vary only the request's Rayon worker count, one
versus two. Both arms use the same loopback server process with a
verified two-worker limit. [Frozen request](../sampling-window/weighted-rain-sand-request.json)

Use four alternating pairs on the inherited cloud host. Its CPU quota
is two cores, with three eligible CPUs. Keep timing runs sequential.
Verify actual thread settings in the final response. Record the first
checkpoint and final result time, matched checkpoint strategies, final
coverage across all six lineups, capped and deadline-cancelled rollouts,
and full versus provisional result type. Use the paired median and
observed range for time and final coverage. Results characterize this
host and position.

After the paired run, make one fresh request with the app's automatic
worker setting (`threads: 0`) on a server capped at two workers. Check
the effective worker count and record its result. This confirmation
sits outside the paired timing comparisons.

## Results

The two-worker configuration sampled more action pairs in all four timing pairs. The
paired median gain was 39,899 of 126,024 legal pairs, with observed
gains from 17,934 to 50,939. The four matched strategy and coverage
checkpoints landed at 384, 3,456, 13,824 and 55,296 sampled pairs in
every run. All full results had the same strategy hash.

| Workers | Full solves | Final pairs, median [range] | First checkpoint, median [range] | Final response, median [range] |
| --- | ---: | ---: | ---: | ---: |
| 1 | 0/4 | 77,734 [75,085–81,041] | 152 ms [128–181] | 27.673 s [27.661–27.678] |
| 2 | 2/4 | 118,965 [96,310–126,024] | 92 ms [78–112] | 25.790 s [23.586–27.729] |

The first checkpoint arrived a paired median of 69 ms earlier with
two workers, with observed gains of 22–79 ms. Final responses ranged
from 4.089 s earlier to 0.059 s later. The four one-worker runs and two
two-worker runs that stopped at the deadline returned provisional
strategies. The one-worker runs recorded three deadline-cancelled
rollouts in total and the two-worker runs recorded four. Neither arm
recorded any capped matrix rollouts.

Automatic mode selected two workers and finished all 126,024 pairs in
27.250 s, with the same checkpoints and full strategy and zero censored
rollouts. The existing automatic setting already uses both workers on
this host. These timings measure one position under the inherited
cloud CPU quota. Completion within the 30-second budget varied even
with two workers. Hosted concurrency and play strength were outside
the comparison. Keep the existing default.
[Paired stream timings and automatic confirmation](weighted-thread-count.json.gz)

## Reproduction and next experiment

Use the baseline server from the [coverage experiment](coverage-publication.md#reproduction).
Run `python3 weighted_thread_count.py BASELINE_SERVER REPORT --confirm-automatic`
from this directory. The report records the request and binary hashes,
CPU configuration, stream events and result type for each arm.

Next, compare breadth batches of 96 versus 192 in `src/matrix/breadth.rs`
at this baseline. Keep the 8, 24, 48 and 96 action-depth checkpoint
boundaries, traversal and sample seeds fixed. Use four alternating
timing pairs per worker count at one and two workers, with this same
weighted request, continuation and budget. Run sequentially on the
same CPU quota and record CPU throttling during each arm, so shifts in
throughput can be compared against changes in scheduling. Compare the
first checkpoint and final latency, coverage, full results and censoring.
Check strategy hashes at every matched checkpoint, and compare completed
fixed-work outputs on the archived Gengar–snow and small doubles
requests. Their SHA-256 digests are
`a4d796aef41f5bd5f484e931ae773abdfebf1fc82fd07ad1c216e117b6d5a74c` and
`db88dd1d2a3721c5fb0684a68e656accc6fcf35583433b75a7ffcb7187082729`.
[Gengar–snow fixture](../solve-stream-parser/gengar-snow-request.json) · [Small doubles control](../solve-stream-parser/complete-request.json)

[Completed batch-size comparison](breadth-batch.md)
