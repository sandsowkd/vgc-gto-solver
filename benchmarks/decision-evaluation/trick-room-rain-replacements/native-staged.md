# Native checkpointed replacement sampler

Freeze `369d909b7408fb281da5447cf98a2f14bc9edb3d` and both archived
128/256 suites. Use their 71 replay hashes, candidate seeds 11, 29
and 47, two threads, Greedy continuation, 256-turn cap and 256 samples
per action in the fixed arm. The experimental arm checks the same exact
128-sample gate after a completed round, then continues the original
stream at sample 129 when the intervals overlap or a cell is censored.
Use the existing 516-tail Trick Room–rain and 336-tail Gengar–snow
thresholds computed by the archived Python method. This benchmark
adds a sampler checkpoint and leaves the experimental entry point
outside the app.

For each fixture and candidate seed, run one fixed-first and one
staged-first timing trial. Alternate which order runs first across the
manifest. Verify the cells and mixed strategy against the corresponding
fixed-work archives for every arm. Measure the sampler and matrix fit
on the already-built replay, including the gate and any continued
sampling. Report native time by execution order, rollout savings and
censoring separately for the two published matchups. These measurements
describe a native replacement solve with frozen input, with no browser
or hosted latency inference.

For a descriptive timing interval, resample whole collection-seed
groups 10,000 times with seed `263116703`. Keep both policy assignments
when present, the three solver seeds and both timing orders paired in
each resampled group. Report the 2.5th and 97.5th percentiles of percent
native time saved. This interval describes variation across the
collected inputs on this host.

## Results

All 426 paired timing trials reproduced the archived cells and mixed
strategies for both arms. None of the 417,792 native rollouts was
censored. On the overlapping-prefix cases, the sampler continued at
sample 129 and matched the fixed 256-sample outcome counts exactly.

| Matchup | Fixed-first fixed / staged | Staged-first fixed / staged | Time saved [descriptive 95% interval] | Samples saved |
| --- | ---: | ---: | ---: | ---: |
| Trick Room–rain | 14.56 / 14.38 s | 15.09 / 14.92 s | 1.17% [−3.46%, +5.56%] | 3,072 of 132,096 (2.33%) |
| Gengar–snow | 10.31 / 8.51 s | 10.35 / 8.61 s | 17.14% [+7.58%, +26.73%] | 15,360 of 86,016 (17.86%) |

The native timer includes the lookup, continued sampling and strategy
fit. It starts after replay setup. The speedup varied by matchup and
the larger result applies to a 256-sample request. Keep the sampler as
an experimental patch. The [default budget test](default-budget-staged.md)
checks a shorter prefix on today's 128-sample budget.
[Native timings, strategy checks and counts](native-staged.json.gz)

Reproduce by applying the [prototype patch](native-staged.patch.gz) to a
clean checkout at the frozen revision and building
`cargo build --locked --release --example bench_staged_replacement`.
Run `native_staged.py BINARY TRICK_POSITIONS OUTPUT` with the example
binary. The runner materializes the Gengar–snow fixtures, constructs
both tables and verifies all arms. `TRICK_POSITIONS` contains the prior
materialized Trick Room–rain replays. [Binary fingerprint](native-staged-binary.sha256)
