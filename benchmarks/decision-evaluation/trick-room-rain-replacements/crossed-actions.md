# Crossed follow-up actions after Scizor enters

Freeze the engine and policies at the [first-decision audit commit](https://github.com/sandsowkd/vgc-gto-solver/commit/91d09a1).
Use the same saved replay 602360060 and trace seed 713183902. This
diagnostic takes the recorded Greedy and Tactical joint actions and
changes one slot at a time, provided the crossed joint action is legal.
Hold the opposing action fixed at the Greedy choice for all arms. Test
both chooser continuations with 4,096 matched draws per arm on a new
reference stream. The family covers up to 12 comparisons across both
replacements, chooser policies and candidate joint actions. The first
draw's event log documents what the simulator did in those branches.
[Original joint choices and fixture instructions](followup.md)

```sh
cargo build --locked --release --example audit_replacement_followup
target/release/examples/audit_replacement_followup \
  /tmp/trick-room-rain-audit/positions/trick-room-rain-602360060-tactical-greedy.json \
  --trace-seed 713183902 --reference-seed 10298165480234710469 \
  --samples 4096 --threads 2 --cross-slots
```

The release example binary used for the recorded run had SHA-256
`9194a5a711f73fd9059e17005d640f118ae53a3e41b4be5dc738e9a7185a7d5a`.

## Results

Utility changes are in percentage points versus the original Greedy
move pair. Each cell gives the estimate and simultaneous 95% interval.

| Turn-two change after Scizor entered | Greedy follow-up | Tactical follow-up |
| --- | ---: | ---: |
| Tactical Bullet Punch only | −19.26 [−24.75, −13.77] | −18.99 [−24.48, −13.50] |
| Tactical Electro Shot only | 0.00 [−5.49, +5.49] | 0.00 [−5.49, +5.49] |
| Both Tactical moves | −42.82 [−48.31, −37.33] | −43.77 [−49.26, −38.28] |

The logged turn shows Psychic Terrain blocking Bullet Punch on Hatterene.
Active rain let Electro Shot hit Indeedee on the same turn. Pairing
Electro Shot with Bug Bite let Bug Bite retarget the surviving Hatterene
and knock it out. Pairing Electro Shot with Bullet Punch left Hatterene
free to use Dazzling Gleam. The Greedy pair and the Electro Shot-only
substitution won all 4,096 rollouts under both tested continuations.
The Bullet Punch-only substitution won 3,307 and 3,318. Substituting
both moves won 2,342 and 2,303. After Rillaboom entered, all tested arms
won all rollouts. All 98,304 rollouts resolved, including repeated
Greedy reference arms. The run took 8.93 seconds on two threads.
[Outcome counts and event logs](crossed-actions.json.gz)

The engine's damage probe documents that its immunity estimate excludes
Psychic Terrain. The next experiment should freeze a Tactical candidate
that zeros the direct-damage and KO features for a grounded foe targeted
by a damaging positive-priority move in stable Psychic Terrain. First
verify the candidate chooses a different turn-two action on 602360060
with trace seed 713183902, then compare it with pinned Tactical in paired
side-swapped games on the published Trick Room–rain roster for seeds
602360101–602360132. Use rain–sand at the same seeds to check behavior
outside Psychic Terrain. Record paired win utility, selected affected
actions, censored games and native runtime. Keep the candidate out of
the production default pending held-out results. Effects that may
change the terrain, immunity or target before the move still require
terminal sampling.

The held-out openings are fixed to these SHA-256 hashes.

| Published opening | SHA-256 |
| --- | --- |
| [Trick Room–rain](../fixtures/trick-room-rain.json) | `6b7f7719631eaf2379e220f0bb0c9fb6a1624ea96652b090343dae7a41ca20d2` |
| [Rain–sand](../fixtures/rain-sand.json) | `d09810b29d43f41828afdf17c2e365d3e0ebfb9901f895f8104e1a5054b684dc` |
