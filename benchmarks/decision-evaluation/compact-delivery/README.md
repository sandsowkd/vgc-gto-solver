# Compact result delivery

The web workspace asks for `VGC-Result-Format: display-v1`. For a complete
ordinary move decision, the native stream replaces the dense cell and payoff
arrays with the data the result panel uses. That includes the sampled-pair
count, win/draw/loss distribution and both players’ worst-case utilities.
Legal actions, strategies, and uncertainty fields match the dense result.
Replacement, weighted, and provisional paths still carry the data they
already used.

## Protocol

- Baseline `a5b743d` and the application [candidate patch](candidate.patch).
  Fixed one thread and one rollout per pair, seed 1, Greedy continuations,
  alternating regret matching, and the unchanged 30-second time budget.
- Four alternating pairs in a fresh 390×844 Chromium context for each of
  the [two frozen fixtures](plan.json). CDP imposed 20 ms latency, 25 MiB/s
  download and 5 MiB/s upload. The same candidate frontend served from both
  binaries. The baseline server ignored the request header.
- Native solves ran one at a time. The loopback proxy recorded streamed
  frames while the browser recorded click-to-final-render time. Time
  outside the reported native solve includes request and board preparation,
  encoding, delivery, parsing, and rendering.
- Report full-result timing when both paired solves finish with a full
  strategy. Keep incomplete runs in the measured report.

## Results

| Fixture | Matched full pairs | Final event median, dense → compact | Browser median, dense → compact | Time outside native solve, medians |
| --- | ---: | ---: | ---: | ---: |
| Gengar–snow | 3 | 14,141,014 → 95,731 bytes | 27.35 → 25.66 s | 925 → 46 ms |
| Doubles control | 4 | 1,260,909 → 28,767 bytes | 627 → 573 ms | 115 → 36 ms |

For matched Gengar–snow pairs, compact responses removed a median 868 ms
outside the native solve. The three paired reductions ranged from 858 to
895 ms. End-to-end browser changes ranged from −2.01 to +0.32 seconds as
the native rollout time varied. The doubles control reduced time outside
the native solve by a median 82 ms, with reductions of 61–85 ms.

One Gengar–snow baseline run returned a provisional result with 65,476 of
65,484 action pairs. Its compact partner completed the matrix. The change
acts after solving, and this coverage difference was an observed timing
variation. All matched full results had identical strategy hashes. All 16
runs ended inside 30 seconds and all 569,944 sampled rollouts resolved.

This comparison supports less delivery work in the measured browser
configuration. It does not measure production latency or hosting
compression. [Raw per-run results, fixture hashes and timings](paired-browser.json).

## Reproduce

Use two local Rust server binaries and the candidate frontend, following
the [sampling-window runner instructions](../sampling-window/).
Reserve the CPU for one solve at a time.

```sh
node benchmarks/decision-evaluation/sampling-window/benchmark.mjs \
  http://127.0.0.1:8793 http://127.0.0.1:8794 \
  /path/to/baseline-server /path/to/candidate-server /tmp/compact-delivery.json \
  4 benchmarks/decision-evaluation/compact-delivery/plan.json
```
