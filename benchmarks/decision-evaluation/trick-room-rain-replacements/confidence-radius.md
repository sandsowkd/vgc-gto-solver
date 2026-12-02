# Reuse confidence radii during matrix finalization

Freeze production source at `51b5ec0ab28e19ca4274fef5cf4999d13613f06a`.
Within one matrix, the confidence radius depends on the number of
action pairs, the confidence level and a cell's sample count. The
candidate reuses the radius for consecutive populated cells with the
same count. It retains each cell's own win, loss, draw, censor and
uncertainty arithmetic. Empty cells retain the full utility interval.

The baseline release binary is the archived [coverage snapshot baseline](coverage-snapshot.md).
Its fingerprint was checked against that report. Git confirmed the
production source, simulator data and build inputs are identical at
the new revision. Build a new release server with the candidate patch.

Use the [paired stream protocol](breadth-batch.md) on the pinned
six-lineup Rain–sand request at seed 1. Run four alternating pairs
at one worker and four at two with the 30-second budget. Complete the
Gengar–snow and doubles fixed-work controls with a 60-second budget
and two workers. Compare shared checkpoints, completed result hashes,
final coverage, wall time, and capped and deadline-interrupted
rollouts. Use paired medians and observed ranges. Finalization runs
after sampling, so early checkpoint latency and sampled pairs are
useful controls for timing variation at the same deadline.

The native control tests the per-cell calculation and matrix loop in
one release process. Use 126,024 cells with either one observation
per cell or a fixed mix of empty and unequal-count cells. Use the
same saturated wins, draws, losses and truncations within each arm.
Time eight alternating pairs of 25 finalizations per arm and compare
every resulting cell. The regular regression also checks three
confidence levels on mixed counts. Treat operation timings as an
isolated measure and require the API evidence for end-to-end claims.

## Stream results

| Workers | Final sampled pairs, paired change [range] | Final arrival, paired change [range] | Full solves, baseline / candidate |
| --- | ---: | ---: | ---: |
| 1 | −959 [−2,415, −44] | +12.8 ms [−6.3, +19.5] | 0/4 / 0/4 |
| 2 | −3,946 [−10,240, +14,011] | +361 ms [−4,061, +3,881] | 2/4 / 2/4 |

Changes are candidate minus baseline. All 32 shared checkpoint hashes
matched, and every full weighted strategy hash agreed. Early arrivals
changed by a paired median of +16.7 ms at one worker (−5.0 to +24.4)
and +27.8 ms at two (−14.9 to +56.4). The baseline had seven deadline
interruptions and the candidate had six. Neither had a capped matrix
rollout.

The 65,484-pair Gengar–snow and 5,760-pair doubles controls returned
identical complete payloads after removing runtime fields. All seven
control checkpoints matched, and all 142,488 control rollouts resolved.
Single final response times were 14.785 → 18.406 seconds on Gengar–snow
and 0.560 → 0.393 seconds on doubles. The API results were mixed.
Keep the prototype experimental.

## Isolated matrix finalization

Every cell estimate agreed across the two timing arms. The table
reports milliseconds per 126,024-cell finalization, with observed ranges.

| Samples per cell | Direct median | Reuse median | Paired time saved, median [range] |
| --- | ---: | ---: | ---: |
| One | 2.001 | 1.112 | 0.899 [0.708, 1.006] |
| Mixed, including empty cells | 1.891 | 1.344 | 0.568 [−1.062, 0.646] |

Reuse was faster in eight of eight one-sample pairs and seven of eight
mixed pairs. Formatting, strict Clippy and all 42 regular release tests
passed, including the additional mixed-count regression. The isolated
CPU savings are below one millisecond at the median, and the whole API
comparison kept the same completion counts.
[Paired streams and native timings](confidence-radius.json.gz) · [Prototype patch](confidence-radius.patch.gz)

## Reproduce

Build or retrieve the frozen baseline server, apply the prototype
patch, and build a separate candidate server. Run `breadth_batch.py
BASELINE CANDIDATE REPORT --baseline-revision
51b5ec0ab28e19ca4274fef5cf4999d13613f06a`. For isolated timing, run
`cargo test --locked --release --lib
matrix::confidence_tests::confidence_radius_timing -- --ignored --exact
--nocapture`. Use the original patch in an isolated checkout.
