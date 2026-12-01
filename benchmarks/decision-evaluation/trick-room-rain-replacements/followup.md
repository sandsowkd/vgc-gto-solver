# First follow-up decision after a rain replacement

Freeze the solver at `3c91ea85613eee07e8c9d2e6b12f1998e4e174d7` for this
diagnostic. The new example calls the same engine and policies. Use the
two replays named below from the saved collection. Their SHA-256 hashes
are in the parent audit's fingerprint manifest.
[Parent audit](README.md) · [Fixture hashes](fixtures.sha256)

Force each legal replacement in both replays. Trace four seeds for each
fixture and replacement, using Greedy for the opponent and the same
chooser tie-break state for both tested policies. Follow the common path
until the two joint choices differ. Keep the first disagreement, including
any switch, and report traces that end or are capped before one appears.

Evaluate the two forced joint actions from that state with the same
Greedy opponent action. After that decision, continue each arm with
either Greedy or Tactical for the chooser, keeping the opponent Greedy.
Use 4,096 independent reference draws per action with matched seeds
within each comparison. Cover the 32 planned comparisons with
simultaneous 95% Hoeffding intervals for paired chooser utility changes.
Credit draws as one half and bound any unresolved utility between zero
and one. Stop individual rollouts at 256 turns or 1,024 decisions.

The two replays were selected for sensitivity in the parent audit. The
unit of inference here is the forced action at a traced position. This
design can identify a useful local action change. It cannot estimate
how often that change arises across matchup play or wins more games.

## Reproduce

Materialize the fixtures with the [parent runner](run.py), or extract their
`replacement.position` from the saved collection with `json.dumps` at
indentation 2 and a trailing newline. Verify the two manifest entries
from the generated directory before running.

```sh
cargo build --locked --release --example audit_replacement_followup
target/release/examples/audit_replacement_followup \
  /tmp/trick-room-rain-audit/positions/trick-room-rain-602360043-greedy-tactical.json \
  /tmp/trick-room-rain-audit/positions/trick-room-rain-602360060-tactical-greedy.json \
  --trace-seed 713183901 --trace-seed 713183902 \
  --trace-seed 713183903 --trace-seed 713183904 \
  --reference-seed 17548603051998861309 --samples 4096 --threads 2
```

The release example binary used for the recorded run had SHA-256
`d40be78f856f42fe1853d179fa5b82b1b6d38a3c984c77bb3168dc9dfa7b4938`.

## Results

The policies disagreed in 13 of 16 traces. The other three ended before
a disagreement, all on replay 602360043. None reached a cap. The 26
paired comparisons used 212,992 terminal rollouts in 10.53 seconds on
two threads. All rollouts resolved. The simultaneous interval radius
was 5.91 percentage points.
[Outcomes and exact joint choices](followup.json.gz)

All four traces after sending in Scizor on 602360060 disagreed immediately
on turn two. On trace seeds 713183902 and 713183903, Greedy's Mega Scizor
used Bug Bite on Indeedee and Archaludon used Flash Cannon on Hatterene.
Tactical chose Bullet Punch on Hatterene and Electro Shot on Indeedee.
Against the same opposing action, the Greedy move pair won all 4,096
rollouts under either follow-up policy. The Tactical pair won 2,446 with
Greedy follow-up and 2,395 with Tactical follow-up. Its chooser utility
dropped 40.28 points (−46.19 to −34.37) and 41.53 points
(−47.44 to −35.62), respectively. The two trace seeds selected the same
joint choices and produced identical counts on shared reference draws.

The other two Scizor traces on 602360060 changed targets with no measured
utility change. In 602360043 the largest shift was +5.30 points and the
simultaneous interval included zero (−0.61 to +11.21). Every other
comparison had zero measured change. The adverse immediate action can
coexist with a favorable effect of later Tactical follow-up seen in the
parent audit. The outcome is conditional on the fixed opponent response.

Next, use the recorded turn-two decision on 602360060 and trace seed
713183902 to compare the two crossed move pairs. Keep the opposing
Terrain Pulse and Dazzling Gleam fixed, then evaluate Mega Bug Bite plus
Electro Shot and Mega Bullet Punch plus Flash Cannon on 4,096 matched
draws each. Inspect whether Psychic Terrain or Electro Shot's charge
explains the loss before testing a scoring change on held-out games.
