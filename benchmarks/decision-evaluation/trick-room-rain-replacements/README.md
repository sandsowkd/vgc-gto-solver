# Trick Room–rain replacement audit

This continuation uses the published Trick Room–rain opening and the 32
collection seeds 602360041–602360072. The collector runs both
Greedy–Tactical and Tactical–Greedy assignments for each seed. It retains
the first uncontested single-slot replacement with two legal options.
[Opening fingerprint](opening.sha256) · [Complete collection](collection.json.gz)

The 64 collection games yielded 43 distinct replayable positions. Player 1
chose the replacement in eight and Player 2 in 35. The remaining 21 games
ended before an eligible decision. No collection game hit the decision cap.
The two sides are represented unevenly, and this audit describes one
matchup's collected states.

## Equal-rollout comparison

Use the same candidate seeds (11, 29 and 47) and replay each position with
128 samples per action under Greedy, 128 under Tactical, and a 64+64
Greedy–Tactical mixture. The mixture pools terminal counts before solving.
Its Greedy stratum uses the matching candidate seed and its Tactical
stratum uses the previous audit’s separately derived seed.

Score both alternatives against the 128-Greedy baseline on the same
independent 4,096-rollout-per-action references. One reference uses
Greedy and the other uses Tactical for both players. Both use seed
291509317854391387, separate from candidate samples. Runtime comparisons
report observed native solve time and call out separate stratum costs.
Each treatment's weighted Hoeffding intervals cover its collection,
seeds and both references simultaneously at 95%.

## Staged-budget protocol

Replay the already collected 64-sample Greedy prefixes and check their
terminal counts against the matching 128-sample tapes. Stop at 64 when
the absolute two-action utility difference exceeds the simultaneous 95%
Hoeffding radius across all 129 position–seed pairs. Keep the full
128-sample result elsewhere, including censored prefixes. Score the chosen
mix against both frozen references. Estimate native savings with recorded
64- and 128-sample runtime. This protocol measures a replay of the gate.
A native two-stage sampler would need to preserve the sample prefix and
continue without repeating its first stage.

## Reproduce

Use the solver revision in [baseline-revision.txt](baseline-revision.txt).
The existing collector can rerun the collection with the complete seed
range and `--single-slot`. The [runner](run.py) uses the saved collection
and materializes the replay positions. It checks the engine's choices
before running the comparison.

```sh
python3 benchmarks/decision-evaluation/trick-room-rain-replacements/run.py \
  target/release/vgc-gto-solver /tmp/trick-room-rain-audit
python3 benchmarks/decision-evaluation/trick-room-rain-replacements/staged.py \
  /tmp/trick-room-rain-audit /tmp/trick-room-rain-staged.json
```

## Results on the 43 replays

Each cell reports the observed range in chooser utility change, in percentage
points, relative to 128 Greedy rollouts per action. These are ranges across
129 position–seed pairs under each reference.

| Equal-rollout candidate | Greedy reference | Tactical reference |
| --- | ---: | ---: |
| 128 Tactical | −27.67 to +0.17 | −0.16 to +25.18 |
| 64 Greedy + 64 Tactical, pooled | −3.58 to +0.05 | 0.00 to +25.11 |
| 64 Greedy + 64 Tactical, worst-model mix | −7.12 to +0.05 | 0.00 to +25.11 |

Pure Tactical changed the mix in 81 of 129 pairs. Under the Greedy
reference, six simultaneous intervals excluded zero in the negative
direction, across two replays. Under Tactical, 54 excluded zero in the
positive direction. The pooled mix changed 47 pairs and reduced the
largest observed Greedy loss. Four Greedy-reference intervals still
excluded zero in the negative direction.

The exploratory worst-model evaluation solves a 2×2 matrix over the same
64+64 samples, maximizing the chooser’s minimum expected utility across
the two continuation models. Two Greedy-reference intervals still
excluded zero in the negative direction. In the older seven-replay
comparison it also lost 2.82 points versus 128 Greedy on a
Greedy reference (95% simultaneous interval −4.53 to −1.10).
Keep all three alternatives experimental.

The pure-model reports executed 1,541,120 rollouts, including repeat
evaluations against each reference. Pooling added 33,024. All resolved.
Observed median native solve times were 75.9 ms for pure Greedy and
75.2 ms for pure Tactical, with overlapping ranges. The pooled strata
took 97.2 ms combined at the median, excluding the separate matrix fit.
These measurements compare rollout budgets. Wall time varies by model
and host load.

## Staged-budget outcome

The 64-sample gate required a margin above 36.55 points. The largest
observed margin was 35.94. None of the 129 comparisons qualified for
early stopping, so the conservative gate provided zero work savings on
these replays.

The [exact win/loss bounds](exact-staged.md) also stopped zero prefixes.
The closest two intervals still overlapped by 2.85 points.

## Which side's continuation matters

A separate diagnostic chose three model-sensitive cases from the results
above and reran their frozen candidate mixes with a fresh reference seed
(13451829041107864221) and 4,096 rollouts per action. The diagnostic
crossed Greedy and Tactical independently for the replacement chooser
and the opposing player. This retrospective selection illustrates where
the policy sensitivity came from.

| Replay | What changed when the follow-up policy changed |
| --- | --- |
| Rain replacement, 602360043 | The Tactical-fit mix lost 28.04 points when the chooser used Greedy, with the same result against either opposing policy (95% interval −31.89 to −24.18). With a Tactical chooser it gained 2.21 points (−1.65 to +6.06). |
| Rain replacement, 602360060 | A Greedy chooser gave a −0.24-point change against either opponent (−4.10 to +3.61). A Tactical chooser gave +19.60 points against Greedy (+15.75 to +23.46) and +24.62 against Tactical (+20.77 to +28.47). |
| Trick Room replacement, 602360069 | With a Greedy chooser, switching the opponent from Greedy to Tactical moved the change from −6.77 points (−10.61 to −2.92) to +0.82 (−3.02 to +4.67). |

All 98,304 diagnostic rollouts resolved. The median native reference
solve took 1.48 s. The held configurations support retaining the
128-Greedy default. They do not establish which continuation best
represents a human opponent.

The [first follow-up decision audit](followup.md) evaluates the first
Greedy–Tactical action disagreement on 602360043 and 602360060 with the
opposing policy fixed. The largest local loss came immediately after
Scizor entered in 602360060.

## Evidence

- [Generated replay fingerprints](fixtures.sha256) and [binary fingerprints](binaries.sha256).
- [Greedy on Greedy](greedy-on-greedy.json.gz), [Tactical on Greedy](tactical-on-greedy.json.gz),
  [Greedy on Tactical](greedy-on-tactical.json.gz), and [Tactical on Tactical](tactical-on-tactical.json.gz).
- [Paired pure results](comparison.json.gz), [pooled results](pooled.json.gz),
  [staged-budget results](staged.json.gz), and
  [worst-model results](robust.json.gz).
- [Worst-model check on the older seven replays](robust-archived.json.gz) and
  [asymmetric diagnostics](asymmetric.json.gz).

After running the audit into the generated directory, re-create the last
two diagnostics with `robust.py DIRECTORY BINARY OUTPUT` and
`asymmetric.py DIRECTORY BINARY OUTPUT` from this folder. `robust.py`
also accepts the archived seven-replay audit directory next to this one.
