# Browser sampling-window comparison

This experiment is a continuation of the 30-second coverage work. Interactive
sampling on the current baseline reserves up to 2.4 seconds out of the budget.
The candidate caps the reserve at 1.9 seconds, moving the nominal sampling
deadline from **27.6 s to 28.1 s** on default solves. Both arms keep the same
30-second browser limit, the numerical solver deadline and the sampling order.
The old 27.0-second measurement came from dense sampling (a separate code path).

## Protocol

- Freeze the revision in [baseline-revision.txt](baseline-revision.txt) and apply
  [candidate.patch](candidate.patch) only to the candidate checkout.
- Run four pairs per fixture in alternating baseline–candidate and
  candidate–baseline order. The opening with known reserves uses published
  Gengar–snow sets. The weighted opening uses published Rain–sand sets with
  all six candidate pairs. The small doubles fixture is a complete-solve control.
- Use one server thread, one rollout per action pair, seed 1, Greedy on
  both sides and the same alternating regret-matching settings. The runner
  asserts the browser request and records fixture and binary SHA-256 hashes.
- Use one Chromium process with a fresh 390×844 context per solve. Serve the
  same built frontend from both local Rust servers. Warm up each server with
  the control and block external font and sprite requests. The runner forwards
  both arms through matching loopback proxies to retain stream events without
  changing the app's response handling.
- Measure from the browser click to its first displayed strategy and to the
  moment its solve controls become available again. Record final coverage,
  result type, simulation time, censored rollouts and the outcome of the browser
  timer. Results can include an earlier usable checkpoint. A missing final
  transport response and a useful displayed strategy are recorded separately.

This test measures coverage and latency. The positions, seeds and rollout
policies stay fixed within each pair. Follow-up strategy strength requires a
separate equal-compute comparison.

## Reproduce

Install the repository's Rust and Node versions and run `npm ci` and
`npm run build`. Build two release `server` binaries from the pinned
revision. Apply the archived patch in the candidate checkout before building
its binary. Bring up both servers from the directory with `web/dist`. Set
`VGC_BIND` to distinct loopback ports and use `VGC_THREADS=1` for both.

From the repository root, run this command with the local server URLs and
paths to those binaries. The optional final argument controls pair count.
Set `VGC_CHROMIUM` to use a Chromium binary other than `/usr/bin/chromium`.

```sh
node benchmarks/decision-evaluation/sampling-window/benchmark.mjs \
  http://127.0.0.1:8793 http://127.0.0.1:8794 \
  /path/to/baseline-server /path/to/candidate-server /tmp/window-results.json 4
```

## Results

December 1, 2026, on the [recorded host and browser](environment.json). Entries
are medians with the observed minimum and maximum in parentheses.

| Position | Final browser latency, 27.6 s window | Final browser latency, 28.1 s window | Sampled pairs, 27.6 s window | Sampled pairs, 28.1 s window |
| --- | ---: | ---: | ---: | ---: |
| Gengar–snow | 25.65 s (24.01–26.83) | 25.03 s (24.68–25.96) | 65,484 | 65,484 |
| Weighted Rain–sand | 27.71 s (27.68–27.74) | 28.19 s (28.16–28.20) | 80,713 (76,570–82,487) | 79,884 (79,208–80,343) |
| Doubles control | 0.54 s (0.52–0.58) | 0.61 s (0.55–0.92) | 5,760 | 5,760 |

The Gengar–snow and doubles matrices completed in all runs, with the same
reported values and Nash gaps in both arms within each fixture. Weighted
Rain–sand returned provisional strategies for all eight runs. Its first visible
strategies appeared within 0.29 s. It gained coverage in two pairs and lost
coverage in two. The median paired change was −829 pairs, with a range from
−3,279 to +3,773. The candidate's final browser response arrived 0.49 s later
at the paired median. The observed latency differences ranged from +0.42 s
to +0.53 s.

All 24 runs returned before the browser's deadline and none censored a
rollout. The results are from one local host. The longer window has no
demonstrated coverage advantage here. Keep the existing window in production.
[Per-run outcomes, deadlines, fixtures, and hashes](paired-browser.json).

## Full-result payload probe

The weighted provisional response is already compact. The complete
Gengar–snow result is the larger case. The playback probe replaces its
65,484 matrix cells and dense payoff array with the outcome distribution
and worst-case values used by the workspace's in-memory Undo summary.
The strategy, legal actions, coverage, and checkpoint events stay in the
response.

| Complete Gengar–snow stream | JSON bytes | Gzip bytes |
| --- | ---: | ---: |
| Recorded | 14,220,859 | 174,491 |
| Summary prototype | 174,457 | 23,216 |

Both streams produced identical outcome summaries and every strategy row
(214 and 306) in a 390px browser. They loaded the same four actions in Turn
Explorer, advanced the turn, and restored the result with Back. The prototype
replays an unchanged recorded solve with a different response shape. It
measures bytes and presentation equivalence. Hosted latency, negotiation and
compatibility still need an implementation and separate measurements.

```sh
node benchmarks/decision-evaluation/sampling-window/probe-full-payload.mjs \
  http://127.0.0.1:8793 \
  benchmarks/decision-evaluation/sampling-window/full-payload.sse.gz \
  benchmarks/decision-evaluation/sampling-window/full-payload-request.json \
  /tmp/full-payload-report.json
```

Use the baseline Rust server and build `web/dist` from the same pinned
revision for this replay. The probe uses the prototype's original browser
field names. The [recorded native response](full-payload.sse.gz) and
[frozen request](full-payload-request.json) are retained here.
[Byte counts, hashes and browser checks](full-payload.json).
