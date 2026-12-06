# Batch 002 · Targeted replay mining and three opening refutations

The general, Feint and Encore sweeps ran **28,672** seeded four-on-four games. They reached **1,829** eligible no-switch 2v2 boundaries and produced **199** sampled candidates. There were **640** passing attack-plus-Protect rows in the initial screen. Fifteen boards also had a losing greedy probe. The paired full matrices ran **627,968** rollouts on ten boards. The 11 new ranked hypotheses use 20 distinct published teams whose pastes re-pack to the pinned source bytes. The history policy excludes direct damaging ally targets while allowing ally support and ordinary spread damage. [Registry](registry.json) · [Counts](raw/batch-002/summary.json) · [Paste audit](raw/batch-002/paste-audit.json)

Pinned Showdown agreed with all 11 selected histories at **127** choice boundaries. It independently reproduced **6** complete losing countertrees across **253** transitions, **227** terminal losses and **1,822** integer draws. Three trees refute a proposed attack-plus-Protect opening and three refute the tempting immediate-damage opening. The trees enumerate all legal P1 continuations after the recorded first turn, with a positive-probability losing branch for each. A P2 strategy that mixes independently over the legal replies at each state gives every witness positive probability. There are zero winning-line, unique-opening, independent case-level or editorial promotions. [Reference results](raw/batch-002/showdown.json)

## Proposed openings refuted

### Fake Out flinches Incineroar, but Rillaboom can punish the setup

Sneasler and Armarouge face full-health Incineroar and Rillaboom in Grassy Terrain. Sneasler's Unburden is active and Fake Out is available. **Fake Out into Incineroar + Armarouge Protect** passed the initial 144-reply sweep with both opponents still alive after every sampled root. This looked like a plausible delayed-KO opening. In the countertree, Rillaboom ignores the protected slot and uses Wood Hammer on Sneasler. After the turn, Sneasler has 41 HP and Armarouge 93. Then Grassy Glide on Sneasler plus Darkest Lariat on Armarouge has a terminal losing outcome for **all 90** legal P1 continuations. The fixed matrices gave 1,146/1,152 wins with tactical continuation and 1,149/1,152 with greedy continuation. [Fixture](fixtures/batch-002/fresh-fake-out.json) · [Opening countertree](raw/batch-002/counter-fakeout-opening.json.gz)

**Close Combat into Incineroar + Armor Cannon into Rillaboom** also has a complete loss tree. Chople Berry keeps Incineroar in play. Fake Out followed by Wood Hammer removes exposed Armarouge and leaves Sneasler alone. Nine legal continuations have losing outcomes. [Greedy countertree](raw/batch-002/counter-fakeout-greedy.json.gz)

### Feint bypasses the airborne target's Protect, then leaves Garchomp exposed

With one turn of Psychic Terrain left, Sneasler at 1 HP can Feint through Mega Salamence's Protect because Salamence is airborne. Garchomp Protects alongside it. The opposing Sneasler can use Dire Claw to remove the 1-HP attacker, leaving Garchomp alone at 184 HP against Sneasler at 97. A subsequent Dire Claw can paralyze or put Garchomp to sleep, while critical Close Combat and consecutive Protect failure provide further loss branches. The tree covers every subsequent Garchomp choice and reaches **116** terminal losses. The greedy fixed matrix sampled 336/336 wins for this opening. The tactical matrix sampled 335/336. [Fixture](fixtures/batch-002/feint-past-psychic.json) · [Opening countertree](raw/batch-002/counter-feint-opening.json.gz)

In the tempting double attack, **Dire Claw into Salamence + Dragon Claw into Sneasler**, the opponent can send Dire Claw into the 1-HP Sneasler. Draco Meteor follows into the surviving Garchomp and can KO it before either P1 attack resolves. [Greedy countertree](raw/batch-002/counter-feint-greedy.json.gz)

### Resisted Moonblast leaves Gholdengo free to set up

Whimsicott at 52 HP can target Gholdengo with resisted Moonblast while Kingambit Protects. Both foes remained alive after 44 of the initial 54 examined replies. Gholdengo can instead use Nasty Plot while Rillaboom's Wood Hammer removes Whimsicott. Kingambit is left at 82 HP against both foes. Gholdengo can Protect against Kowtow Cleave while Wood Hammer hits Kingambit. The tree covers all ten Kingambit continuations. The obvious double attack of Moonblast into Rillaboom plus Kowtow Cleave into Gholdengo also has a terminal loss against Make It Rain plus Wood Hammer. [Fixture](fixtures/batch-002/resisted-moonblast.json) · [Opening countertree](raw/batch-002/counter-resisted-opening.json.gz) · [Greedy countertree](raw/batch-002/counter-encore-greedy.json.gz)

## Remaining hypotheses and rejections

- **Steel Roller removes Grassy Terrain.** Mega Metagross can hit Archaludon while Volcarona Protects. Both foes survived the first decision in all nine sampled replies. Archaludon is already committed to Electro Shot into Metagross and Rillaboom loses Grassy Glide priority after the terrain clears. Eight attack-plus-Protect roots passed the first sweep, so the key question is whether Steel Roller itself changes the adversarial continuation. The bounded exact search had a pair cutoff. [Fixture](fixtures/batch-002/steel-roller-grassy.json)
- **Last Respects into a Dark resist.** Life Orb Basculegion has two real preceding teammate knockouts. It can attack Incineroar instead of taking Wave Crash recoil and Rocky Helmet damage from Indeedee. Follow Me can redirect the Ghost attack into Indeedee's Normal immunity. Helping Hand plus Flare Blitz into Whimsicott beat the double attack under tactical continuation, while the complete loss search remained unresolved. [Fixture](fixtures/batch-002/last-respects-redirection.json)
- **Chip Rillaboom and shelter Whimsicott.** The two chip choices passed all 432 tactical-continuation samples but won 329 and 322 under greedy continuation. The tempting Moonblast into Rillaboom plus Kowtow Cleave into Gholdengo has a sampled loss to High Horsepower into Kingambit and Make It Rain. This needs a continuation policy that can show whether preserving Whimsicott makes the difference. [Fixture](fixtures/batch-002/chip-the-grass-attacker.json)
- **Grassy Glide ahead of Scarf Garchomp.** The suggested attack into Basculegion plus Sneasler Protect won 240/240 tactical and 228/240 greedy samples. Wood Hammer invites Last Respects or trades health before the Choice-locked Dragon Claw turn. [Fixture](fixtures/batch-002/grassy-glide-into-scarf.json)
- **Armor Tail and the Electro Shot target.** At 1 HP, Sneasler can use Close Combat while Basculegion Protects against the charged attack. Farigiraf blocks priority against its side. Two targets passed the first sweep and the exact search was unresolved. [Fixture](fixtures/batch-002/armor-tail-commitment.json)
- **Hyper Beam recharge.** Sylveon's actual recharge creates a useful forced reply for checking the solver. The Sneasler–Armarouge version is rejected editorially because two ordinary immediate KO attacks passed the screen against the recharging target. The Charizard–Whimsicott version still has a spread versus single-target question, but both openings were unresolved in the exact audit. [Rejected fixture](fixtures/batch-002/recharge-immediate-ko.json) · [Spread fixture](fixtures/batch-002/sylveon-recharge-window.json)
- **Light Screen before Overheat.** Grimmsnarl's Prankster Light Screen can spoil the double attack while Archaludon resolves Electro Shot into Charizard. Four Protect roots passed both 64-sample matrices. The last-turn Trick Room clock and interchangeable sample-perfect alternatives make this implementation of the idea a low priority. [Fixture](fixtures/batch-002/light-screen-before-overheat.json)

## Exact checks and work limits

The isolated patch extends Batch 001's predicate experiment to collapse explicitly discarded rolls and to skip sorts whose ordering is never read. Real move-order ties retain their original branches. Eight archived seeded traces still matched the pinned engine across 23 turns and 228 draws. On the charged-shot board at 8,192 paths per pair, the new patch completed one of six first-turn replies, matching the predicate-only coverage at that cap. The earlier 550-pair predicate-only three-turn attempt was stopped after more than nine minutes without a full report. [Patch](raw/batch-002/discarded-draws.patch) · [Calibration](raw/batch-002/discarded-draw-calibration.json) · [Seed parity](raw/batch-002/discarded-draw-seeded-parity.json)

The bounded exact runs used the discarded-draw build and a seeded rejection screen. For a proposed two-turn continuation, the screen can rule it out if one legal opposing reply and one reachable seed lead to a board where every P1 action has a sampled nonwinning reply at the one-turn horizon. Passing that screen supplies no proof. The exact verifier still requires exhaustive chance and opponent coverage before accepting a winning line. Across 16 openings, the audit verified one root reply. The rest were unresolved after chance, pair or continuation limits. [Raw exact runs](raw/batch-002/bounded-exact.jsonl.gz)

## Reproduce

From the repository root, use the pinned simulator and reference already described in Batch 001.

```sh
cargo build --locked --release --example mine_meta_endgames --example check_meta_endgame
target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --clean-history --games 12288 --seed 29028173
target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --clean-history --focus-move feint --games 8192 --seed 7296132
target/release/examples/mine_meta_endgames .cache/reference/ninjask/pools --clean-history --focus-move encore --games 8192 --seed 9821485
target/release/examples/check_meta_endgame research/endgames/fixtures/batch-002/feint-past-psychic.json \
  --opening 'move 4 2, move 1' --depth 6 --exact-pairs 0 --refute-opening \
  --counter-reply 'move 1 1, move 4' --counter-transitions 480000 --counter-seeds 20
bash research/endgames/build_chance_experiment.sh discarded-draws
```

The raw mining logs retain every attempted game. The paired matrices retain action axes and per-cell wins, losses, draws, truncations, turns and decisions. Their seeds are 543901 for tactical and 867529 for greedy, with eight samples per cell. The exact runs record the opening, depth, pair/path limits and result for each attempted row. The reference command accepts the fixture and its matching certificate as `fixture.json=countertree.json.gz`.
