# Batch 005 · Interrupt the Coil

**A uniquely guaranteed opening from a real replay:** Milotic uses **Scald into Indeedee-F** while Rillaboom uses **Fake Out into the opposing Milotic**. On turn two, Rillaboom uses **Wood Hammer into Milotic** and its partner can Protect. The case takes two decisions and hinges on targeting the boosted threat through Follow Me's priority window. [Fixture](fixtures/batch-005/interrupt-the-coil.json) · [Complete certificate](raw/batch-005/interrupt-the-coil-certificate.json.gz)

| Player 1 | Player 2 |
| --- | --- |
| Milotic at 142/193 HP with Leftovers and Competitive | Indeedee-F at 7/177 HP with Colbur Berry and Psychic Surge |
| Rillaboom at 207/207 HP with Miracle Seed and Grassy Surge | Milotic at 141/202 HP with Leftovers and Competitive, at +2 Special Attack |

Rillaboom has just entered and set five turns of Grassy Terrain. Both teams brought four from published pastes. P1 previously lost Mega Salamence and Gholdengo. P2 previously lost Gholdengo and Tsareena. The replay reaches turn seven with two living active Pokémon per side and no legal switches. The two public pastes repack byte-for-byte to the pinned sources. [Paste audit](raw/batch-005/paste-audit.json)

## Why the two turns are certain

Fake Out acts at priority +3. It hits the opposing Milotic before Follow Me at +2 and flinches it. Scald takes out Indeedee even using the minimum roll after a pessimistic Special Attack drop. Its minimum is **30** damage against **7** HP. Indeedee can use Psychic or Mystical Fire before Scald, but its largest possible hit leaves Rillaboom with **97 HP** and its partner with **73 HP**. A pending Trick Room is slower than Scald.

After Fake Out and both healing effects, the opposing Milotic can have at most **143 HP**. Rillaboom's Speed of **108** beats its **101**, and it has no priority move or Protect. Wood Hammer's lowest roll is **290**. Recoil is bounded by **48** HP. The verifier checks legal targets, abilities, accuracy, critical rolls and finite PP. There are **48** legal opposing openings and the same turn-two policy works after every one. [Verifier](verify_interrupt_the_coil.mjs)

## Why the tempting knockout loses

**Scald into Indeedee + Wood Hammer into the enemy Milotic** looks like it should remove both. Indeedee can Follow Me, pulling Wood Hammer into its 7 HP. Scald retargets into Milotic, which survives and uses Hypnosis on Rillaboom. In the recorded loss, critical Muddy Waters remove Rillaboom after sleep and accuracy drops stop it attacking. Coil during a fresh Protect lets the opponent conserve Muddy Water PP. The certificate includes a terminal replay of that continuation. [Certificate](raw/batch-005/interrupt-the-coil-certificate.json.gz)

The uniqueness proof covers **all 71 alternative openings** with two possible opposing replies. Sixty-six roots can reach the losing position immediately after Follow Me plus Hypnosis. In the other five, Fake Out flinches Milotic but leaves Indeedee free to set Trick Room. On the next turn Follow Me plus Hypnosis reaches the losing position for all **270** legal P1 continuations across those branches. The two root replies can be chosen independently of P1 by randomizing between them. The chosen integer outcomes all lie inside the engine's chance support.

The rest of each countertree is represented by the same finite bound:

1. A live Rillaboom begins asleep for at least one more attempt, so Muddy Water can hit it and lower its accuracy before it can attack again. Rillaboom has no Protect. Later damaging moves from Pokémon with reduced accuracy can miss on the recorded chance strategy. At **76** critical damage against at most **12** healing per turn, **four** Muddy Waters suffice to remove Rillaboom. Follow Me can shield the opposing Milotic when Indeedee is still present.
2. If Grassy Terrain remains, Coil lets it expire while the opposing Milotic heals through any minimum Scald roll. Once the other Milotic is alone, a selected Muddy Water critical hit deals **69**. At most one fresh Protect before each such hit can buy time. The opposing reply can use Coil on that branch and keep the Muddy Water PP. A consecutive Protect can fail, and a damaging move can miss after the first accuracy drop.
3. Five hits at **69** damage with at most **24** HP of healing between hits exhaust even a full-health **193 HP** Milotic. The combined bound uses **nine** Muddy Water PP, which the actual opposing Milotic has. Every node can use a mixed reply computed from the visible state. The witness pairing has positive probability even if P1 plays optimally.

The winning opening uses Fake Out to deny the opposing action. Protect belongs to the second decision. The case is accepted for its priority and target interaction and the losing redirection counterplay.

Pinned Ninjask independently enumerated the same root choices and matched all **341** countertree prefixes, **8,501** integer draws and **352** damage rolls from the Showdown proof. The recorded-integer patch supplies the reference draws to an isolated engine build. [Native cross-check](raw/batch-005/native-proof-match.json)

## Search and reproduction

The continuation rechecked nine boards from Batch 004 with seeds 0–15, including three all-opening screens. The native generic chance enumerator exceeded its 24,576-path cap on all 48 replies for this board. The support proof instead checks the relevant damage bounds directly and uses explicit positive-probability integer paths to enter the finite losing tail. The other bounded attempts made no stage promotions. [Recheck](raw/batch-005/recheck-results.jsonl.gz) · [All-opening recheck](raw/batch-005/all-openings-results.jsonl.gz) · [Bounded searches](raw/batch-005/bounded-exact.jsonl.gz)

Run from the repository root with the pinned references from Batch 001.

```sh
node research/endgames/verify_interrupt_the_coil.mjs > .cache/interrupt-the-coil.json
bash research/endgames/build_recorded_rolls.sh
.cache/endgames/discarded-draw-equivalence/target/release/examples/verify_interrupt_the_coil_native .cache/interrupt-the-coil.json
gzip -cd research/endgames/raw/batch-005/all-openings-input.jsonl.gz > .cache/interrupt-the-coil-screen.jsonl
RAYON_NUM_THREADS=1 target/release/examples/screen_meta_horizon .cache/interrupt-the-coil-screen.jsonl --all-openings --seeds 16
```
