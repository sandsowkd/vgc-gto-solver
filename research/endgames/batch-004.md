# Batch 004 · Test every legal opening before pursuing uniqueness

Three directed sweeps ran **20,480** seeded four-on-four games. They reached **1,373** legal no-switch 2v2 boundaries and yielded **191** sampled boards with **677** passing attack-plus-Protect rows. Ten positions enter the ranked registry, with source sets repacked from **19** published pastes. Pinned Showdown matched all ten replay histories at **108** choice states. [Registry](registry.json) · [Paste audit](raw/batch-004/paste-audit.json) · [Raw counts](raw/batch-004/summary.json)

| Move on a sourced P1 survivor | Games | Legal boundaries | Sampled boards | Passing rows |
| --- | ---: | ---: | ---: | ---: |
| Quick Guard | 4,096 | 188 | 13 | 39 |
| Icy Wind | 8,192 | 588 | 100 | 383 |
| Snarl | 8,192 | 597 | 78 | 255 |

The set filter requires the move to be available on the board. It allows histories and openings where that move was never selected. This gives priority, speed-control and damage-reduction sets a larger share of the experiment without forcing contrived moves.

## What an all-opening screen changes

The screen tried **23,836** legal P1 openings across **350** boards, including ally targets and setup. It used seeds 0–2 for each transition. At each sampled successor, it required one visible-state P1 continuation that passed across all legal P2 replies and those seeds. A lone Protect or Detect stall still gets the optimistic exception from Batch 003. There were **906,090** first-turn action-pair and seed tests. The screen certifies neither wins nor losses. [Archived positions](raw/batch-004/archived-all.jsonl.gz) · [Fresh positions](raw/batch-004/fresh-all.jsonl.gz)

The original Protect proposal still passed on **151 of 159** archived boards and **49 of 191** fresh boards. **Seven** boards had just one passing opening and it was an original attack-plus-Protect proposal. In every one of those seven, at least one foe was already gone after the opening in every examined branch. **Thirty-six** boards had a sampled immediate win against every opposing opening. A narrower follow-up on seven archived boards used seeds 0–15. It left the Scarf Draco Meteor proposal, its double-attack rival and all six earlier Grassy Earthquake chip proposals outside the two-decision screen. [Deeper sampled screen](raw/batch-004/shortlist-16.jsonl.gz)

## Protect openings refuted

- **Icy Wind + Mega Salamence Protect in sand.** Milotic at 150 HP can slow both foes while Salamence at 12 HP shelters from Throat Chop. It passed the three-seed screen with both foes still alive in 121 branches. Close Combat into Milotic can trigger Poison Touch. Icy Wind then misses Sneasler while slowing Incineroar. Sand and poison KO Milotic, leaving Salamence at 2 HP against Sneasler at 87 and Incineroar at 6. Both opponents have Throat Chop to finish Salamence. The tree covers all eight Salamence choices, including a consecutive Protect failure. Scald plus Protect and the greedy double attack still passed the short sample. [Fixture](fixtures/batch-004/icy-wind-sand-survival.json) · [Loss countertree](raw/batch-004/counter-950-icy-wind.json.gz)
- **Dire Claw into Pelipper + Indeedee Protect.** Unburden Sneasler takes out Pelipper, but a critical Electro Shot can OHKO Sneasler even at +1 Special Defense. Indeedee is alone at 95 HP against full-health Archaludon. Draco Meteor supplies a losing continuation for all six Indeedee choices, with a longer branch when its next Protect succeeds. The greedy Close Combat into Archaludon + Psychic into Pelipper also loses on a roll that leaves Archaludon at 9 HP. Hurricane removes Sneasler and Draco Meteor removes Indeedee. [Fixture](fixtures/batch-004/dire-claw-before-electro-shot.json) · [Protect countertree](raw/batch-004/counter-1060-proposed.json.gz) · [Greedy countertree](raw/batch-004/counter-1060-greedy.json.gz)

## Tempting alternatives with verified losing continuations

- **Protect the 1 HP Excadrill while Milotic uses Scald.** The tempting Rock Slide can hit through Follow Me and pressure Pelipper. In the loss tree it misses Pelipper, Scald KOs Indeedee-F, and Hurricane removes Excadrill. Pelipper has a winning branch for every later Milotic choice, including its Protect sequence. The proposed opening was the sole three-seed pass and timed out in the exact audit. [Fixture](fixtures/batch-004/one-hp-excadrill-in-rain.json) · [Loss countertree](raw/batch-004/counter-1618-rockslide.json.gz)
- **Send Flash Cannon into Rillaboom and shelter Basculegion.** Last Respects into Rillaboom plus Flash Cannon into Sylveon looks like it covers both threats. Grassy Glide can KO Basculegion before Last Respects, and Sylveon can Detect. Rillaboom then uses U-turn for damage while Sylveon spreads Hyper Voice. The exact audit verified eight opposing replies to Protect plus Flash Cannon and hit work limits on the full board. [Fixture](fixtures/batch-004/flash-cannon-into-rillaboom.json) · [Loss countertree](raw/batch-004/counter-13459-greedy.json.gz)
- **Cover committed Electro Shot in sun.** A fast Choice Scarf Last Respects can KO Mega Charizard Y before Weather Ball. The charging Archaludon retargets Electro Shot into Rillaboom. Wood Hammer trades Basculegion for recoil and leaves Rillaboom at 95 HP against the burned Archaludon at 46. Flash Cannon supplies a terminal loss for every Rillaboom action. Charizard Protect plus High Horsepower fails the expanded sample. Protect plus Wood Hammer on Basculegion still needs full verification. [Fixture](fixtures/batch-004/protect-against-committed-shot.json) · [Loss countertree](raw/batch-004/counter-14897-greedy.json.gz)
- **Use Dragon Pulse into Scarf Basculegion while Sneasler Protects.** The tempting Electro Shot into Basculegion plus Close Combat into Archaludon leaves Sneasler exposed to faster Last Respects. The opposing Archaludon's Dragon Pulse leaves P1 Archaludon at 74 HP and committed to Electro Shot. Next-turn Last Respects KOs it before it can finish charging. The Dragon Pulse proposal passed the full three-seed screen and remains unresolved under exact work limits. [Fixture](fixtures/batch-004/last-respects-before-sneasler.json) · [Loss countertree](raw/batch-004/counter-2449-greedy.json.gz)

The seven complete countertrees cover every subsequent legal P1 choice at each nonterminal node. Each recorded P2 reply has positive probability under an independent mix over legal choices. Pinned Showdown matched **299** transitions, **262** terminal losses and **2,365** integer draws. [Reference report](raw/batch-004/showdown.json)

## Other ranked boards

- **Scarf Draco Meteor into the bulky Rillaboom.** Protect keeps 55-HP Metagross available against Incineroar's Flare Blitz. Draco Meteor plus Protect left both foes alive in **174** of 243 tested first turns. Body Press into Incineroar plus Flash Cannon into Rillaboom also passed the three-seed screen. Both lines failed the expanded screen against Wood Hammer into Archaludon plus Flare Blitz into Metagross. A finite loss tree for either remains unresolved. [Fixture](fixtures/batch-004/scarf-draco-before-body-press.json)
- **Rain Weather Ball preserves Kommo-o for Kingambit.** Armarouge is Choice-locked into Expanding Force outside Psychic Terrain. Weather Ball targets Armarouge while Kommo-o Protects. Expanding Force and Sucker Punch can both target Kommo-o if it chooses Aura Sphere immediately. The Soundproof and Perish Song pair came from the source team. The observed root had no Perish countdown. [Fixture](fixtures/batch-004/soundproof-rain-cover.json)
- **Shield Politoed from Scarf Wave Crash.** The Scarf lock commits Basculegion, and two remaining rain turns give Archaludon time for consecutive Electro Shots. The greedy Weather Ball exposes Politoed to Wave Crash while Incineroar can Parting Shot Archaludon. It failed the short-horizon screen. The proposed Protect line passed seeds 0–15 and has four verified opposing replies in the bounded audit. Full winning and losing trees remain unresolved. [Fixture](fixtures/batch-004/rain-wave-crash-shield.json)
- **Protect Pelipper while the committed shot resolves into Kingambit.** Grassy Glide and Sucker Punch can focus Pelipper if it tries to Hurricane Rillaboom. The Protect proposal still passed the 16-seed screen. Exact enumeration hit its pair cap before accounting for all priority and critical-hit possibilities. [Fixture](fixtures/batch-004/electro-shot-stamina-window.json)

The discarded-draw native audit ran eight attempts on seven distinct openings. It verified 24 reply results across the attempts and established zero winning lines. One run timed out, and the other reports preserve unresolved replies and their work limits. [Exact attempts](raw/batch-004/exact-attempts.jsonl.gz) · [Unresolved loss searches](raw/batch-004/unresolved-countertree-attempts.jsonl.gz)

## Reproduce

Use the pinned references from Batch 001. All commands run from the repository root. The preparer reads archived mining logs so the two-decision screens can be reproduced without running the miners again.

```sh
cargo build --locked --release --example mine_meta_endgames --example screen_meta_horizon --example check_meta_endgame
pool=.cache/reference/ninjask/pools
RAYON_NUM_THREADS=2 target/release/examples/mine_meta_endgames "$pool" --clean-history --focus-move quickguard --games 4096 --seed 1042302
RAYON_NUM_THREADS=2 target/release/examples/mine_meta_endgames "$pool" --clean-history --focus-move icywind --games 8192 --seed 3104456
RAYON_NUM_THREADS=1 target/release/examples/mine_meta_endgames "$pool" --clean-history --focus-move snarl --games 8192 --seed 7194602
python3 research/endgames/prepare_batch_003.py
python3 research/endgames/prepare_batch_004.py
work=.cache/endgames/batch-004
RAYON_NUM_THREADS=2 target/release/examples/screen_meta_horizon "$work/archived.candidates.jsonl" --all-openings --seeds 3
RAYON_NUM_THREADS=2 target/release/examples/screen_meta_horizon "$work/fresh.candidates.jsonl" --all-openings --seeds 3
RAYON_NUM_THREADS=1 target/release/examples/screen_meta_horizon "$work/shortlist-16.candidates.jsonl" --seeds 16
fixture=research/endgames/fixtures/batch-004/dire-claw-before-electro-shot.json
target/release/examples/check_meta_endgame "$fixture" --opening 'move 2 1, move 4' --depth 5 \
  --exact-pairs 0 --refute-opening --counter-reply 'move 1 1, move 2 1' \
  --counter-root-seed 6 --counter-transitions 150000 --counter-seeds 24
node research/endgames/check_reference.mjs "$fixture=research/endgames/raw/batch-004/counter-1060-proposed.json.gz"
```

The explicit root seed replays one known first-turn chance branch. Continuations retain their independent seed search. Both players' legal choices come from the same pre-submit root. [Current stage counts](state.json)
