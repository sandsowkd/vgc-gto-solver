# UI research, data provenance and reuse

Research performed 2026-11-24. These references informed interaction design; their branding and proprietary source were not copied.

| Reference | Findings / decisions |
| --- | --- |
| [DexDB calculator](https://dexdb.io/calc/) and [sources](https://dexdb.io/sources/) | Inspected the live dark calculator, battle board, collapsible set/stats, HP controls, usage selectors and Champions SP. Its sources describe Smogon and Champions Battle Data. Used the compact, immediately editable calculator concept; built original layout/styles. |
| [Showdown teambuilder](https://play.pokemonshowdown.com/teambuilder) and [client source](https://github.com/smogon/pokemon-showdown-client) | Inspected team library/import flow and client source license. Client is AGPL-3.0, distinct from MIT simulator. No client code copied. Used independently MIT @pkmn/sets for text serialization. |
| [ChompLab](https://chomplab.app/) | Inspected live tools/workspace and public Champions calculator description. SP 32/stat, 66 total, local teams/imports, dense calculator workflow. Adopted progressive disclosure and local persistence. |
| [GTO Wizard](https://gtowizard.com/) | Studied public solver/study presentation: joint strategy frequencies, EV comparison and matrix inspection. Built original frequency rows and utility/uncertainty summary; no claim to full-game GTO. |
| [Pikalytics](https://www.pikalytics.com/) | Inspected Regulation M-C usage/team discovery and public data presentation. Kept usage ranking useful in selectors and provenance visible. No proprietary Pikalytics data copied. |
| [React Pokémon VGC calculator](https://github.com/huydamm/PokemonVGC-Calculator) at c19da559368cdf156320276c76bc0d4138679ae7 | Read MIT source/services/package dependencies. Uses React/TS/Vite, @pkmn/{sets,img,smogon,dex,data}, @smogon/calc. Champions Battle Data API exposes marginal moves/items/abilities/spreads; that app combines top marginals. We chose complete published sets where available and label any generated default as suggested. No source copied. |
| [Smogon damage calculator](https://github.com/smogon/damage-calc) | MIT calculator source/dependency reviewed. A second battle/damage engine would create disagreement with the existing native mechanics, so it was not added. |

The visual replay uses the two sides of the field, visible HP, a battle log,
and playback controls as reference points. The arena styling, event playback,
and controls are implemented in this app.
[Pokémon Showdown replay client](https://github.com/smogon/pokemon-showdown-client/blob/master/replay.pokemonshowdown.com/src/replays-battle.tsx)

## Champions regulations

The app bundles all four released Pokémon Champions VGC regulations.
[data/manifest.json](../data/manifest.json) records the Showdown commit, format
ID and SHA-256 for each export. M-A uses the historical format before Showdown
removed it. M-B uses the archived Showdown mod. M-C retains the original
solver snapshot so that prior boards replay with the same rules. M-D uses
the December rules, including the Rock Slide accuracy and flinch changes.

The [vendored Ninjask port](../vendor/ninjask) retains upstream
`8a59175f3915771285cd16fce5d7f788610ff242` as its base, with local support for
Choice Band, Choice Specs, Assault Vest, Dragon’s Maw, Transistor, Magma
Storm and Thunder Cage. It also handles updates to Flash Fire, Stalwart and
Last Resort. Unimplemented mechanics are excluded from solving, including
Commander, Mega Tatsugiri and Slow Start. The editor lists the available
format's exact simulator exclusions under **Simulator coverage**. Regional,
alternate, and Mega forms are checked against their own abilities and
legal items. Move descriptions are informational and use MIT-licensed Showdown
text.

## Published and estimated presets

The [pinned VGCPastes mirror](https://github.com/pizzacatz/vgcpastes-site/tree/c8f9730f39fafb6cc4f42e938584ee6242b848e4/data/regs)
includes 1,104 M-A, 863 M-B, 1,037 M-C, and 171 M-D published team records.
Among legal complete sets, the catalog prioritizes sets from the selected
regulation. It checks unchanged sets from other regulations against the
selected rules and labels them with their source regulation. Set links lead to
the original PokePaste. Matching-set counts describe distinct pastes in the
curated archive. Sets without recorded stat points are ineligible for
the published label. Dates, authorship and format tags come from the source.

Every supported selectable species/form has at least one preset and at most
five. Estimated sets choose useful doubles attacks, support moves, natures,
items and Champions stat points from the format's legal options. The Steelix
estimates include Body Press, Wide Guard and slow offense roles. Stat points
are capped at 32 per stat and 66 total. Showdown validates the assembled
four-move sets during generation. The native solver revalidates all presets,
including the few species whose legal support yields fewer moves.

The archive provides factual competitive configurations and author metadata.
Team authors retain their rights. The catalog carries links and attribution
and omits player reports and analysis prose.

## Rebuild

1. Check out Ninjask and the three built Showdown revisions in the data manifest.
2. Export the M-A, M-B and M-D rules using the appropriate checkout. Leave the
   committed M-C rules file in place for old replays.
3. Fetch the four `champions-m-*.json` VGCPastes mirror files at the commit above.
   Save them as `pastes-ma.json`, `pastes-mb.json`, `pastes-mc.json`, and `pastes-md.json`
   in the input directory.
4. Produce native support reports in that directory and generate the catalogs.

```sh
node scripts/export-regulation.mjs "$ninjask" "$showdown_ma" ma
node scripts/export-regulation.mjs "$ninjask" "$showdown_modern" mb
node scripts/export-regulation.mjs "$ninjask" "$showdown_modern" md
for letter in a b c d; do
  cargo run --locked --example audit_simulator -- "m-$letter" > "$inputs/support-m$letter.json"
done
node scripts/build-regulation-catalogs.mjs "$inputs" "$showdown_ma" "$showdown_mc" "$showdown_modern"
python scripts/validate_champions_regulations.py "$showdown_ma" "$showdown_mc" "$showdown_modern"
```

M-C retains the [Smogon October 2026 usage snapshot](https://www.smogon.com/stats/2026-10/chaos/gen9championsvgc2026regmc-1500.json)
at the 1500 cutoff, covering 1,649,648 battles. The builder reads the published
snapshot from solver revision `0afa5f0`. The other regulations display source
presets without ladder weights. All game data and presets are bundled locally.

## Libraries and artwork

- [@pkmn/sets](https://github.com/pkmn/ps/tree/main/sets), MIT: Showdown-compatible text parsing/export. A thin explicit SP adapter rejects ordinary EVs unless the user confirms they already mean SP. It never divides/multiplies EVs.
- [@pkmn/img](https://github.com/pkmn/ps/tree/main/img), MIT code: sprite URL resolution and item sheet offsets. The old standalone `github.com/pkmn/img` reference now resolves through the ps monorepo; used the actual package/source. Artwork loads from `play.pokemonshowdown.com`, with text fallbacks. The MIT code license does not transfer ownership of Pokémon artwork.
- React / React DOM, Vite, Lucide React, TypeScript, Playwright and Prettier retain their upstream licenses. Exact versions are in package-lock.json; complete Rust dependencies are in Cargo.lock. Axum/Tokio/reqwest/tower-http provide native HTTP infrastructure. Original solver algorithms and terminal utility semantics are preserved.
- Barlow / Barlow Condensed / IBM Plex Mono load via Google Fonts under their upstream open-font licenses, with system fallbacks. No artwork/fonts are represented as original project IP.

See THIRD_PARTY_NOTICES.md and docs/licenses/ for retained notices. The owner has not selected a project-wide license for original source.
