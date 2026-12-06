# Difficult 2v2 endgame research

The user rejected the published Tyranitar/Excadrill versus Gardevoir/Machamp example as too obvious. Find at least 20 genuinely different, less obvious positions using Pokémon and plausible sets relevant to the solver's pinned Pokémon Champions Regulation M-C format. No living reserves or legal switches. Prefer a unique sure-winning opening where one Pokémon attacks and the other Protects, requiring two or three turns of reasoning. Keep the deployed website and existing example unchanged while researching.

Do not count cosmetic species/HP substitutions as separate tactical cases. Reject ordinary immediate-KO-plus-Protect puzzles and simple last-turn Trick Room stalls. Favor actual competing plans, nonobvious targets, delayed consequences, sacrifices, defensive/priority/terrain interactions, and concrete reasons the tempting line can lose.

Use the bundled October 2026 M-C usage snapshot and published-team provenance. Prefer the leading forms and sets, not merely a base species whose usage comes from a different Mega form. Exclude Gardevoir, Machamp and Hawlucha. The November M-C statistics URL was unavailable on the initial check; do not imply that the October data describes later regulation formats.

Verification levels are distinct: hypothesis, legal fixture, sampled candidate, winning-line verified, unique-opening verified, independent-reference verified, and editorially accepted. A sampled 100% result is never a certainty certificate. Preserve counterexamples and rejected cases. Show every alternative opening has a losing branch under optimal subsequent play before calling an opening uniquely necessary. Include accuracy, critical damage, Protect failure, priority, form/ability effects and all targets. Both sides choose from the same pre-submit state, never by reading the opponent's pending choice.

When two already-fainted teammates are necessary to model Last Respects or Supreme Overlord, record them as fainted history, verify exactly two living Pokémon per side, and assert that no legal switch exists. Do not pretend a two-mon roster has two prior knockouts. Prefer naturally reached/replayed endgames over arbitrary status/volatile/projection edits.

Maintain `state.json`, a candidate registry, reproducible fixtures, raw experiments and a ranked shortlist here. Continue finding new tactical families and improving validation/quality after the initial 20-case target. Use the connected `sandsowkd/vgc-gto-solver` checkout and research branch `codex/meta-endgame-research`. These instructions must work in Codex Cloud without access to a Mac folder.

At the start of a cloud run, fetch the research branch and resume its latest committed state, including the registry, raw experiments and exact blockers. Do not reset a dirty workspace, overwrite unrelated work or force-push. Save each completed, validated research batch to this research branch so a later sandbox can resume it; never merge to `main`, open a production deployment or change the featured example automatically. If repository write access is unavailable, retain the complete patch/results in the cloud chat and report that persistence blocker. Do not start duplicate research if another run is still writing this branch.

The research target is ongoing substantive work, not an automation that merely polls another task. Start with collecting realistic candidate positions and recording hypotheses; advance promising cases through the explicit verification levels without inventing completion counts. Use the existing verifier, pinned engine and reference setup where applicable. A research batch can end with documented rejections or concrete engine limitations; quality and proof take priority over reaching 20 quickly.

## Research batches

- [Batch 001](batch-001.md) mines 19,456 seeded games from published sets and records 12 ranked positions. The [registry](registry.json) and [raw experiments](raw/batch-001) distinguish sampled candidates, exact loss witnesses and case-level verification. Use [state.json](state.json) for the current counts and continuation.
- [Batch 002](batch-002.md) adds targeted Feint and Encore mining, 11 ranked hypotheses, and three reference-matched refutations of proposed attack-plus-Protect openings.
- [Batch 003](batch-003.md) adds adaptive two-decision screening, directed Steel Roller and Perish Song set mining, and a proven two-turn win with a one-turn alternative that rules out uniqueness.
- [Batch 004](batch-004.md) screens every legal opening on 350 replayed boards and records seven reference-matched losing countertrees, including two refuted Protect proposals.
- [Batch 005](batch-005.md) verifies and accepts the first unique two-turn case. Fake Out can intercept a boosted Milotic before Follow Me while Scald removes the redirector.
