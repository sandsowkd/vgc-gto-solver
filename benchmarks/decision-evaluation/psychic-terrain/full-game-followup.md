# First changed decisions in complete Psychic Terrain matches

Use the [frozen scoring patch](candidate.patch) and the same published
Trick Room–rain opening. Fix the candidate on Player 2 (Rain). Select
the sole adverse pilot game and the first changed confirmation pair for
each frozen opponent. This retrospective sample diagnoses specific
branches and has no independent game-strength interpretation.

| Match seed | Opponent | Stock → candidate result on Rain |
| ---: | --- | --- |
| 602360101 | Tactical | Win → loss |
| 602362489 | Tactical | Loss → win |
| 602362386 | Greedy | Loss → win |

Reproduce the benchmark's initial battle and two policy RNG streams for
each case. Retain the first chosen joint action that changes. At that
decision, force each version against the matched opponent action and
run 4,096 new, paired terminal samples per action on reference seed
`4315217344595674497`. Cross stock Greedy and Tactical continuations
for the chooser. Keep the named opponent policy in subsequent turns.
Use the simultaneous 95% paired Hoeffding interval across six planned
comparisons. Record the logged initial outcome, original terminal game,
the changed decision's turn and the terrain state.

## Reproduction

Start at the stock revision listed in the [main experiment](README.md).
The [standalone patch](full-game.patch.gz) includes the scoring patch and
the trace option. Use it once from a clean checkout.

```sh
gzip -cd /path/to/full-game.patch.gz | git apply -
cargo build --locked --release --example audit_replacement_followup
target/release/examples/audit_replacement_followup \
  benchmarks/decision-evaluation/fixtures/trick-room-rain.json \
  --full-game --trace-seed 602360101 --opponent tactical \
  --reference-seed 4315217344595674497 --samples 4096
```

Repeat with the other seed and opponent combinations above. In the audit
JSON, `greedy_first` records the stock action and `tactical_first` records
the guarded action. The labels for the subsequent policies are separate.

The release trace binary's SHA-256 was
`e74af3ef0b78e913db75e0a76bddab961eede38a967f8a89b6684dca756d1625`.

## Results

All three original terminal outcomes reproduced. The table gives changes
in Rain's utility when only the first changed action is forced. The
brackets give simultaneous 95% intervals in percentage points.

| Seed | Divergence | Greedy follow-up | Tactical follow-up |
| ---: | --- | ---: | ---: |
| 602360101 | Turn 3. Mega Scizor uses Bug Bite on Gardevoir in place of Bullet Punch. | +1.76 [−3.42, +6.93] | +0.12 [−5.05, +5.30] |
| 602362489 | Turn 2. Mega Scizor uses Bug Bite on Hatterene and Archaludon uses Dragon Pulse on Indeedee. | +48.85 [+43.68, +54.03] | +50.17 [+45.00, +55.34] |
| 602362386 | Turn 4. Mega Scizor uses Bug Bite on Gardevoir in place of Bullet Punch. | +46.88 [+41.70, +52.05] | +0.12 [−5.05, +5.30] |

Psychic Terrain was active at all three decisions. In the adverse pilot
game it blocked stock Bullet Punch. In the candidate game Gallade's
Sacred Sword critically hit and knocked out Scizor before Bug Bite.
The two branches consume the battle RNG differently. The original tape
shows how the loss occurred, and the two independent intervals are
compatible with either direction of the local expected change.

The two favorable games also show where the local effect depends on
subsequent play. In 602362386, the gain appeared with Greedy follow-up
and the Tactical interval included zero. In 602362489 both follow-ups
favored the guarded action. All 49,152 terminal rollouts resolved. The
three native trace runs summed to 7.93 seconds on this host.
[Raw traces, outcome counts and event logs](full-game.json.gz)

## Next experiment

Use the archived guarded scorer as the experimental baseline. First
collect the three guarded priority selections from the frozen Greedy
confirmation on Trick Room–rain (512 pairs, seed 602362368), and replay
their actual target and terrain events. Test a tie-break that prefers
fewer currently blocked priority selections only among equal-scoring
Tactical joint actions. Compare it with the archived scorer on the same
two frozen openings and both opponents, using fresh aligned seeds
602363392–602363903. Preserve all legal actions and keep the existing
terminal-rollout utility. Record the changed game outcomes, selection
counts, censoring, runtime and paired intervals before considering use in
the app.
