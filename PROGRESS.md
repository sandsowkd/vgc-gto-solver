# vgc-gto-solver web application progress

2026-11-24: User explicitly prioritized a real interactive application and renamed the project
and GitHub repository to `vgc-gto-solver`. Repository/local directory/origin/package/branding
renamed. The enclosing repository is unrelated and untouched. **No intermediate commits.**

## 2026-12-10 — Visual battle playback

The replay player renders front and back sprites on a doubles field with HP
bars, move cues, switching, a running log, step controls, and speed selection.
Saved histories use the original native decision seeds. Solver results can
open one preview from up to 16 separate continuations for the highest-frequency
opening actions and the highest-weight reserve lineup when applicable. Outcome
counts and incomplete previews are visible in the player.

Validation passed for 42 Rust release tests and 17 browser checks across
the suite and targeted reruns. Playwright used system Chromium because its
managed download returned HTTP 403. Reference checks matched 146 M-C
projections and 96 decision boundaries across all four regulations.
The featured doubles endgame played through at 320, 390, and 1440 pixels
with the real front and back sprites and the recorded final HP.

## 2026-12-10 — Regulation control and shared startup screen

The Solver and Draft place the regulation menu beside its label. Narrow
headers use a second row for navigation and workspace actions. A single
loader shows a spinner beside “Loading solver...” from the initial HTML
until the selected catalog is ready. It respects reduced motion and shares
a recovery view for catalog errors.

Layout was checked at six viewport widths from 320 to 1440 pixels. The
frontend build, 16 Playwright checks, and 42 Rust release tests passed.
Playwright used system Chromium after the managed download returned 403.

## 2026-12-09 — Champions regulation selector and set catalogs

The Solver and Draft offer M-A, M-B, M-C, and M-D with separate workspaces,
rules, legal forms, moves and items. New workspaces start in M-D. Existing
M-C position JSON, links, and API requests without a regulation retain the
pinned M-C snapshot. The regulation also travels with new shared positions
and draft requests.

| Regulation | Selectable species/forms | Supported Mega forms | Presets | Published presets |
| --- | ---: | ---: | ---: | ---: |
| M-A | 242 | 60 | 1,060 | 736 |
| M-B | 264 | 76 | 1,173 | 848 |
| M-C | 293 | 82 | 1,292 | 917 |
| M-D | 318 | 86 | 1,522 | 967 |

Every selectable species/form has one to five presets, including Steelix.
The app labels published sets with their source regulation and links to
their original paste. Estimated sets carry their own label. The vendor
patch adds support for Choice Band, Choice Specs, Assault Vest, Dragon’s
Maw, Transistor, Magma Storm, Thunder Cage, and December balance changes.
M-D currently excludes Regigigas, the three Mega Tatsugiri forms, five
moves, five items, and ten abilities from the native solver.
[Data, support and rebuild documentation](docs/ui-research-and-data.md).

The new Showdown differential checked six fixtures and 48 seeded turns across
the four regulations. All 96 boundary comparisons matched HP, status, PP
and move availability. The legacy M-C check matched 146 full projections
across eight games, and the independent LP check passed 128 comparisons.
The 15 Playwright checks passed across the suite and its targeted rerun
using the system Chromium. The managed network returned HTTP 403 for the
Playwright-managed Chromium download. The Vite build and npm audit passed.
Rust formatting, strict all-target Clippy, and all 42 release tests passed.

## 2026-12-05 — unique attack-and-Protect opening

- Replaced the featured double-Protect example with Tyranitar/Excadrill versus Choice Scarf Gardevoir/No Guard Machamp. Exactly two Pokémon per side, no reserves/switches, four legal moves each, full PP, no starting Protect streaks. Both sand and Trick Room have one turn left.
- Certified Crunch into Gardevoir + Excadrill Protect as the **only** sure-winning opening among all 64 legal joint actions, including targets. Crunch's minimum is 109 into 100 HP; maximum critical Bullet Punch into Tyranitar is 86 into 100 HP. Excadrill then wins with High Horsepower (minimum 142 into 135 HP, accuracy 100% against No Guard), surviving even a maximum critical Bullet Punch.
- Added finite positive-probability countertrees for the other 63 openings. They cover 792 future legal P1 actions with 777 terminal-loss leaves within three decisions, even with optimal later P1 play. P2 can mix two root choices independently of P1; future P2 actions depend only on common pre-submit state. Chance witnesses refute certainty and do not assert zero alternative win probability.
- Independent pinned Showdown verification reproduced every recorded integer chance draw and matched HP, items, abilities, statuses, boosts, stats, PP, volatiles, field and terminal outcomes across 3,257 turns / 14,771 draws. This includes every countertree branch and 1,200 winning playthroughs. A separate 64-stream integration check covered all 120 opposing root actions and 76,800 finishing replies, with no failures.
- Recorded the full compressed certificate, readable summary, reference results, full sampled solve, browser replay and actual hosted screenshot in `benchmarks/project-notes/` / `docs/media/`. The hosted solve uses 96 samples, weighted alternating RM+, 200,000 iterations and 1e-6 tolerance. It displays 100.0% frequency, while the exact guarantee comes from the independent certificate.
- Validation passed: formatting, strict all-target Clippy, all 41 Rust tests, full countertree/roll certificate, pinned Showdown replay verification, hosted solve/replay, and the website build/SEO checks.
- No production engine, algorithm, frontend or imported deployment source changed. Previous examples and their proof records remain available.

## 2026-12-05 — authored doubles forced-win example

- Replaced the featured 1v1 notes example with Excadrill/Hawlucha versus Tyranitar/Mega Gallade. All four sets use pinned M-C data, four moves and full PP; no reserves or artificial one-PP Protect restriction.
- Two independent clocks matter: stall the last Trick Room turn, keep the final Sand Rush turn, and obtain enough sand chip for the lowest Earthquake roll. Feint into Tyranitar removes its Protect and Gallade's team-wide Wide Guard; Flying immunity keeps Hawlucha safe from allied Earthquake. Maximum critical Shadow Sneak cannot stop the finish.
- Added `examples/verify_doubles_line.rs` and a fixture-specific damage/priority/order certificate. This is an analytical certificate with all normal/critical rolls, **not** a claim that the full chance tree was enumerated. The complementary seeded check covers all 80 legal first replies and 336,640 finishing reply pairs across 64 streams, with no failures. Three immediate attacking pairs lose to a reply with guaranteed damage bounds; 768 seeded counterline checks agree.
- Added an independently pinned Showdown differential check: 1,268 playthroughs, 3,804 relevant decision-boundary comparisons, no mismatches. The general reference suite also passed 8 games / 146 full projections. Raw certificate, reference summary, browser replay and sampled solve are in `benchmarks/project-notes/`.
- Replayed the line in the hosted UI: both Protects block the attacks, Trick Room ends, then Feint breaks Tyranitar Protect plus Wide Guard and Earthquake wins. Replaced the note screenshot with an actual 96-sample hosted solve. The screenshot shows 99.1% double-Protect frequency and 99.9% mixed utility; these remain sampled matrix estimates, separate from the prescribed-policy guarantee.
- Validation passed: formatting, strict all-target Clippy, all 41 Rust tests, the fixture certificate/stress check, pinned Showdown differential checks, hosted replay, and website build/SEO checks.
- No production engine, algorithm, frontend or deployment-source import changed. Older illustrative fixtures remain available. Removed the old 12-player anecdote from the new website example rather than attributing responses to an untested authored position.

## Implemented

- React 19 / TypeScript / Vite workspace, compact four-mon board, sprites/type/item artwork,
  searchable keyboard selectors, sourced competitive sets, Champions SP and native stat validation.
- 293 selectable base species/forms; **565 natively valid presets (415 published, 150 suggested)**.
  Published entries without recorded SP are excluded. Independent October 2026 Smogon matching-
  regulation usage snapshot, grouped across base/battle forms, with source/cutoff/checksum.
- Editable item/ability/nature/learnset/moves, HP/status/stages/PP/active turns, field and screens;
  empty/fainted slots; actual Mega/items/boosts/PP reflected after native turn simulation.
- MIT @pkmn/sets Showdown/SP import/export, six-mon selection, independent side imports and
  allowlisted, no-redirect, bounded PokePaste fetch. EVs are never silently converted.
- Native Axum API calling the Rust library with bounded spawn_blocking/Rayon work, progress,
  cancellation, request/resource limits, real results, stale-result invalidation and errors.
- Joint mixed strategies, EV/loss/targets, marginals, weighted observed W/L/D, uncertainty,
  virtualized selectable payoff heatmap and Player 1 best response to a custom Player 2 lock.
- Real seeded engine replay, events, undo/restart/re-solve; local named saves, JSON and share links.
- One-command development and single-origin production serving, deployment/WASM investigation,
  data/license/design documentation and retained dependency notices.

## Completed verification

- Production TypeScript/Vite build passed with strict unused-variable checks.
- `cargo fmt --all -- --check` and strict all-target Clippy passed.
- **28 Rust tests passed**, including all 565 presets, native seeded replay/Mega, cancellation,
  safe paste URLs and the original battle/matrix suite.
- **6 Playwright tests passed** (4 parser tests and 2 substantial Chromium workflows). Actual
  interactions cover four species, presets/items/abilities/moves/SP/stages/PP, six-mon import,
  field configuration, native solve, both strategies/marginals, matrix, node lock, edits/re-solve,
  real turn progression, current field-duration updates, undo, cancellation, short budgets,
  malformed inputs, persistence and a 390px phone layout.
- **128 SciPy/HiGHS comparisons passed** (64 independent games × 2 algorithms), maximum value
  error 0.00099338. **6 seeded Showdown games / 92 state comparisons passed**. Raw records are
  retained in `benchmarks/ui-release/`. CLI matching-pennies smoke check passed (value .5, gap 0).
- `npm audit --audit-level=moderate`: **0 vulnerabilities**. Live allowlisted PokePaste fetch
  returned a real team successfully; arbitrary-host requests and cross-origin writes were rejected.
- Actual desktop strategy/matrix and mobile/editor screenshots are in `docs/screenshots/` and
  were visually inspected. A production-served workspace capture also exercises the built app.
- A default-position native smoke solve covered all 13824 pairs, 132032 samples, zero censored
  rollouts, about 4.54 s on this machine. This is a smoke check, not a new playing-strength claim.

## Deliberate limits

Root estimated game under fixed continuation policies, not full-game GTO; intervals may be
wide. Pinned M-C, no reserves/voluntary switches/hidden sets. Editing replayed states requires
returning to setup. Arbitrary volatiles, initial Mega and consumed-item flags are not editor
inputs; engine replay preserves those states. Node locking currently fixes Player 2 only.
Artwork/fonts use external sources with fallbacks. Local personal-use API needs authentication,
rate limits and job ownership before public multi-user exposure. No working WASM build yet.

Implementation and validation are complete. No intermediate commits were made. Next work is
statistical efficiency / held-out strategy quality, safe edits to current replay boundaries,
and authenticated deployment if public multi-user access is desired. See docs/web-app.md and
docs/ui-research-and-data.md for architecture, sources and exact caveats.

## Deployment path

The production frontend uses `--base=/vgc/`. The Vercel Rust function
returns solve progress and results on the initiating request, and the browser
aborts the stream to cancel. The local API also supports its existing polling
routes. The personal website keeps its static build and routes around the app.
The preview built the Rust function and passed the site's packaging checks.
Locally, Rust formatting and Clippy checks, 31 release tests, the production
frontend build, and all 7 Playwright tests passed. The Vercel adapter also
returned a strategy for a 60 × 96 doubles matrix in a local streaming smoke test.

## 4v4 evaluation baseline

The [switching plan](docs/4v4-switching-plan.md) and [strategy evaluator and iteration prompt](docs/strategy-evaluation.md)
define the next milestone and the evidence required to promote a search change. The first deep run
completed 4,736,512 rollouts across three existing no-reserve positions. In `held-out.json` the
independent reference gap ranged from 0.054 to 0.073 across three candidate seeds. The conservative
upper bounds ranged from 0.381 to 0.407, so this did not meet the 0.05 target. The evaluator also
verified matching fixed-work digests at one and four threads and marked a 1 ms incomplete solve
unresolved. Raw JSON and the paired policy comparison are retained in `.cache/strategy-eval.*`
and `.cache/strategy-match.*` in the development environment.

## Playable 4v4 and its first benchmark

The app now accepts up to four brought Pokémon per side. You can edit the reserves, change
leads, choose simultaneous moves and switches, and replay or undo replacement decisions. A
waiting player has one no-op action in the solve. The editor still supports no-reserve endgames.

- All 30 Rust tests and both builds passed. The phone-width test covers adding a reserve,
  editing leads, rejecting incompatible partner actions, switching, replacing a knockout,
  undoing, reloading and solving. A native test covers a pivot with actions still in the queue.
- Showdown agreed on 146 states over eight seeded games, including 54 states in the two 4v4 games.
- The [4v4 baseline](benchmarks/four-v-four-baseline.json) completed 736,960 rollouts across
  9,212 possible root action pairs. On fresh reference samples the two candidate gaps were 0.118
  and 0.172. Neither met the 0.05 upper-bound target. This is one illustrative position. The
  paired match gave the tactical baseline 0.508 utility against greedy with a 95% interval of
  0.411–0.604, so it does not establish a stronger follow-up policy.

Next, add a frozen corpus of switching and replacement positions and compare a switch-aware
continuation policy to the current baselines at equal compute.

## Deeper strategy audit

The [4v4 audit](benchmarks/four-v-four-audit.json) completed 3,242,624 rollouts in about
7 minutes 37 seconds on three threads. Three independently seeded 32-sample candidates were
scored against a fresh 256-sample reference for the same 9,212 legal pairs. The estimated
combined gain from unilateral deviations was 0.070–0.129. The new simultaneous weighted
intervals reduced the upper gap bounds from 0.396–0.453 to 0.189–0.262 on those same samples.
The 0.05 target remains unmet, and the audit uses fixed continuation policies.

The `exact-reference` CLI checks small full-information game values across multiple decisions.
On `examples/two-hit-race.json`, one decision left `[0, 1]` and two reached all terminal leaves
with player-one utility effectively 1. A chance-path cutoff was reported separately and left
its result unresolved. The `solve` path is unchanged. All 31 Rust tests passed and eight seeded
Showdown games agreed on 146 states. The next research check is a whole-battle best response
against a fixed policy on small games, followed by switch-aware policy comparisons on 4v4.

## Cleaner workspace and first-pass solving

The board groups side-condition turns under each player and keeps field turns visible.
The setup editor records starting Mega state and the previous turn's Protect streak
in the native battle. Reserves show their sets and explicit lead-swap actions.

The web app defaults to a single sampling sweep and a 30-second request limit.
The numerical phase uses weighted alternating RM+ with early Nash-gap checks.
On fixed seed-1, single-sweep payoff matrices for `examples/doubles.json` and
`examples/four-v-four.json`, alternating RM+ reached gap ≤0.001 in 512 and 200
iterations. The previous simultaneous RM+ took 20,600 and 8,700 iterations.
Linear programming confirmed both estimated values fell inside the solver’s bounds.
These measurements cover the matrix solver. Rollout time and sampling uncertainty
remain separate. All seven Chromium tests passed, including setup state, the
30-second timeout, and phone-sized 4v4 replay.

## Replacement decisions and published-roster evaluation

At a forced switch, Turn explorer lists the engine's legal send-in choices and requires an
explicit selection if alternatives exist. Strategy rows now load the joint action and focus
Turn explorer. Replacement solves use 128 samples per action pair at the default setting,
and the unilateral replacement rows show individual rollout counts.

The paired pilot used four published sets each from MC65 rain, MC24 sand and MC1 Trick Room.
Tactical and Greedy played 640 games across two matchups. Their paired intervals did not
establish a winner. The CLI one-rollout solver split its 12-game smoke test with Tactical.
On a separate pivot fixture, 128-sample solving picked the stronger of two replacements
in all three audit seeds. One-sample solving picked the weaker replacement in two of those
seeds. The raw reports, frozen fixtures and next quality gates are in the decision evaluation
bundle and strategy evaluation guide.

On the rain–sand published opening, both one- and two-rollout candidates covered all
21,004 legal pairs under the 30-second limit. Doubling rollouts raised observed wall
time from 7.5–9.5 to 14.1–14.2 seconds, without an established quality gain in the
eight-rollout reference audit. The 32-rollout reference hit its five-minute timeout.

## Matched-agent evaluation and replacement lookahead

`scripts/evaluate_matches.py` now checkpoints paired comparisons with per-game outcomes,
fixture and binary hashes, censoring and simultaneous intervals on utility changes.
A four-rollout replacement lookahead benchmark agent played 18,432 games across the pilot
and a roster-held-out Gengar–snow matchup. The largest point gain was 4.8 percentage points
and the intervals included zero in every comparison. Runtime rose about 4.7–5.6× in this
run. The candidate is research-only. Next, benchmark a cheaper replacement scorer before
using additional lookahead in the web solver. The recurring Codex task is enabled on the
40-minute cadence.

## Static replacement matchup trial

Tested a CLI-only forced-replacement scorer based on move power, STAB and type matchups
against Greedy and Tactical on the same frozen rosters and seeds. In 18,432 games, estimated
utility changes were −2.0 to +2.8 points, with all simultaneous intervals spanning zero and
no censored games. Runtime stayed within 4% of Greedy. A same-run Gengar–snow comparison
was 5.4–5.6× faster than four-rollout lookahead, with an inconclusive utility difference.
Next, test whether scoring the engine-resolved entry state improves uncontested replacements.
Reports are in `benchmarks/decision-evaluation/matchup/`.

## Engine-resolved replacement and forced-action benchmarks

Added the experimental `replacement-entry-turn` agent, frozen baseline executables
and descriptive team-assignment splits to the evaluator. The first comparison used
18,432 games. Follow-up tests used 16,384 fresh pairs per matchup against Tactical.
Rain–sand improved by 2.90 points [0.78, 5.02], with most of the observed gain on sand.
Gengar–snow gained 1.52 points [−0.60, 3.64]. Entry simulation added wall time, and the
candidate stays experimental. Next, audit sand-side replacement decisions with a cheaper
entry-only evaluation and compare the cost on an independent published matchup.

The CLI solver skips payoff sampling for forced actions. A 2,048-game forced-only
benchmark dropped from 2.39 s to 11 ms with identical per-pair outcomes. The mixed pivot
and two-hit controls also preserved outcomes. Reports for both experiments are in
`benchmarks/decision-evaluation/entry-turn/`. All 33 Rust tests passed.

## Replacement entry ablation

Scoring the engine-resolved entry without simulating the next turn was 32% faster on
rain–sand and 19% faster on Gengar–snow. It found no HP or terminal-outcome difference
between legal choices across 61,063 scored decisions and reproduced the static scorer's
outcomes for every pair. Utility fell by 2.90 points on rain–sand (95% interval −5.02 to
−0.78) and by 1.52 points on Gengar–snow (−3.64 to +0.60), with no censored games.
The hazard regression covers an entry effect that this scorer does detect. It remains
experimental. Next, profile fixed-work rollouts on both openings and the knockout fixture
to look for a speedup that preserves the complete solve results.

## Rollout policy latency

Greedy and Tactical score joint actions in one pass and bypass feature scoring for
forced actions. On fixed work, median payoff sampling fell 8.7% on rain–sand, 7.5% on
Gengar–snow, and 5.7% on the knockout replacement. The Gengar–snow timing ranges overlapped.
The complete solve payloads matched apart from timing, and no rollouts were censored.
Another 16,384 side-swapped games reproduced all terminal outcomes across revisions.
At a 30-second budget on one thread, Gengar–snow advanced from 60.2% to 67.2% coverage.
Both runs returned diagnostics because some legal pairs were unsampled.
The reusable `scripts/compare_solve_runtime.py` records individual runs and checks payload
equality at identical seeds. Evidence is in `benchmarks/decision-evaluation/policy-runtime/`.
All 34 Rust tests and seven Chromium tests passed. The pinned Showdown reference agreed on
146 states across eight seeded replays, and 128 independent matrix comparisons passed.
Solver revision `710f089` is live at `https://jeremyhua.ng/vgc` through site revision `9465b8a`.
The live page, assets, API health and 60×96 streamed solve passed. At a 390-pixel viewport,
the browser verified knockout replacement, strategy-row navigation and a follow-up solve.
All seven checked routes outside the solver matched their previous status and body.

## Spread damage batching trial

An isolated candidate used the simulator's `calc_all` for multiple targets. It reproduced
every fixed-work payload across two published openings, a knockout and a Tactical doubles
control. Median latency moved by less than 1% on both openings and on the doubles control.
The small knockout control's timing ranges overlapped. Keep this candidate experimental.
The raw timings and exact patch are in `benchmarks/decision-evaluation/spread-batching.json`.
Next, collect legal knockout replacement choices reached by Greedy and Tactical on the
published rosters, then audit their terminal utility under both continuation policies.

## Published-roster replacement audit

Collected five distinct replay positions from eight side-swapped Greedy–Tactical game
scans on rain–sand and Gengar–snow. Both collectors reran byte for byte, and every replay
matched the engine state and next RNG draw. Independent Greedy and Tactical references
completed 81,920 terminal rollouts without censoring. In the largest separation, Snow
estimated 53.6–54.5% utility from Mimikyu and 1.4–1.7% from Mudsdale. The default
128-sample solve favored Mimikyu on all three seeds for all three Snow positions. In
both rain positions, assigning the same two incoming Pokémon to opposite slots changed
estimated utility by less than half a percentage point, with overlapping intervals.

The follow-up compared `replacement-entry-turn` with `replacement-matchup` from these five
replays. The largest point gain was 4.86 points on rain–sand (simultaneous 95% interval
−0.23 to +9.94), concentrated on the sand assignment, which was waiting at the opening.
The other rain estimate was +2.69 points. Gengar–snow estimates were −0.94, 0 and 0.
All five intervals included zero and entry plus turn took 1.49–1.75× the time.

## Opening replacement trace

The CLI records the actual first replacement from both side assignments before either
choice is submitted. With seed 981650318, the instrumented build reproduced all 81,920
frozen game outcomes. Static scoring chose Mimikyu for all 4,096 starts in the clearest
Snow position. Entry plus turn chose Mudsdale 150 times, giving up 1.90 and 1.94 utility
points on the Greedy and Tactical terminal references. Both simultaneous intervals were
below zero for those recorded mixes. The two other Snow positions had identical choices.
Both Rain opening differences were within 0.01 points under both references, with
intervals that included zero. No games were censored. The traces and scores are in
`benchmarks/decision-evaluation/published-replacements/`.

## Static-tie entry trial

`replacement-tie-turn` keeps a unique static winner and runs entry plus one turn among
actions tied for the highest static score. On the five saved replays, it repaired the Snow
opening and reproduced the unrestricted Rain opening choices seed for seed. On three
published openings, whole-game utility was within 0.04 percentage points of static scoring.
It lost 2.88 points on rain–sand versus unrestricted entry plus turn (simultaneous 95%
interval −5.30 to −0.46). The Gengar–snow and Trick Room–rain intervals included zero.
It ran 11–18% faster than unrestricted entry plus turn and 12–34% slower than static
scoring in these comparisons. All games resolved. Keep the candidate experimental.
Evidence is in `benchmarks/decision-evaluation/replacement-tie-turn/`.

## Shared rollout damage probe

Both rollout policies use one lazily cloned battle for damage queries. All non-timing
fixed-work results matched on four fixtures, and no rollouts were censored. Median sampling
on Gengar–snow was 3.5% faster across three pairs and 2.5% faster on a fresh two-pair
confirmation. Rain–sand, the knockout and the Tactical control had overlapping timing
ranges. In the 30-second single-thread check, Gengar–snow coverage rose from 39,953 of
65,484 cells (61.0%) to 42,077 (64.3%). Both runs returned coverage diagnostics. All 35
Rust tests and seven Chromium tests passed, and eight pinned Showdown replays agreed
on 146 states.
Solver revision `1ebd4cb` is live at `https://jeremyhua.ng/vgc` through site revision
`e72b189`. The live page, assets, API health, 60×96 streamed solve and 390-pixel replacement
workflow passed. All seven checked routes outside VGC matched their previous responses.

## Single-slot Sand replacement audit

The collector can filter by the original player and require the same single active
slot in every legal replacement. It reproduced its default Rain–sand output byte
for byte. In 32 policy-assignment scans, 23 reached an eligible Sand replacement,
yielding 12 unique replays. Nine finished before one occurred. No scan was capped.

Static scoring selected Armarouge in every replay. Entry plus turn sometimes chose
Salamence, and three whole-game comparisons against Tactical had positive simultaneous
95% intervals. The largest gain was 42.91 points (37.42 to 48.40). Both independent
terminal references showed a positive opening change on four positions. On the strongest
fixture the reference model estimated Salamence at 99.98–100% versus Armarouge at
1.90–63.94%, depending on follow-up policy. The 196,608 reference rollouts and 196,608
played games all resolved. All 35 Rust tests passed. Evidence is in
`benchmarks/decision-evaluation/sand-knockouts/`.

## Gengar–sand matchup check

The frozen Gengar and Sand teams were combined without set or lead changes. Only two
of 32 side-swapped scans reached an eligible Sand replacement, and both were distinct.
On one replay the Greedy reference gave entry plus turn +5.32 opening utility points
(95% interval +1.25 to +9.39). The Tactical reference interval included zero. Neither
replay showed a resolved whole-game change. Across full openings, entry plus turn
gave +0.53 points versus static scoring against Tactical (−1.59 to +2.66), taking 21.67
seconds versus 17.27. All 98,304 played games and 32,768 terminal reference rollouts
resolved. Evidence is in `benchmarks/decision-evaluation/gengar-sand-holdout/`.

## Entry plus turn against Greedy

The direct comparison used the `1ebd4cb` CLI, four openings, both opponents and 16,384
side-swapped pairs per case at seed 1389371891. Gengar–snow gained 4.42 utility points
against Greedy (simultaneous 95% interval +1.77 to +7.07) and 4.68 against Tactical
(+2.02 to +7.33). All six other intervals included zero. Elapsed time rose 24–59%.
All 524,288 games resolved, and paired outcomes are in
`benchmarks/decision-evaluation/replacement-vs-greedy/`. Keep entry plus turn experimental.

## Variance-sensitive paired intervals

`scripts/audit_paired_intervals.py` checks archived pair outcomes and adds fixed-work
empirical Bernstein intervals. It keeps both assignments from a seed together and uses
lower and upper outcome bounds for censored pairs. The audit reproduced the original
point estimates and Hoeffding intervals byte for byte on rerun. The new intervals were
71–86% narrower on the eight direct comparisons. As a retrospective check, they showed
small positive changes against Tactical on rain–sand and Trick Room–rain.

## Independent seed batches and Tactical confirmation

The planned confirmation at seed 1389371892 was an exact permutation of the previous
batch at 1389371891. The native mixer receives `seed XOR pair_index`, and the two
16,384-pair ranges matched. The evaluator now accepts `--independent-of` and rejects
overlap before launching a match, while preserving the legacy scheme for archival
reproduction. The rejected result and pair permutation are documented.

A disjoint batch at seed 16032759598261331037 confirmed the two Tactical changes under
the predeclared variance-sensitive method. Rain–sand gained 0.66 points (simultaneous
95% interval +0.28 to +1.04) and Trick Room–rain gained 0.74 points (+0.39 to +1.10).
The Hoeffding intervals still included zero. Elapsed time rose 47–61%, and all 131,072
games resolved. Evidence is in `benchmarks/decision-evaluation/tactical-replacement-confirmation/`.

## Independent Gengar–snow confirmation

At disjoint seed 6324738598970211076, entry plus turn gained 4.61 utility points
against Greedy (simultaneous 95% Hoeffding interval +2.30 to +6.92) and 4.90 against
Tactical (+2.59 to +7.21). This repeats the result across two independent batches
with both opponents. The confirmation took 37–40% longer than Greedy. All 131,072
games resolved. Keep entry plus turn experimental while testing the cost of wider
use. Evidence is in `benchmarks/decision-evaluation/gengar-snow-confirmation/`.

## Terminal verification on disagreements

The experimental `replacement-confirmed-turn` uses four matched terminal trials per
action when static scoring and entry plus turn disagree. It kept static scoring on
ties or caps. On Snow, it removed all 320 selections of the weaker replacement and
improved opening utility by 2.03 and 2.07 points on the independent Greedy and Tactical
references. It preserved all but one of the 7,342 stronger Sand selections on the
Rain–sand replay. On the held-out Gengar–sand replay, the Greedy reference opening
utility fell 3.68 points and the Tactical interval included zero. All 98,304 match
games and 114,296 internal rollouts resolved. The two Sand replays took over three
times as long as unrestricted entry plus turn. Keep the candidate experimental.
Evidence is in `benchmarks/decision-evaluation/replacement-confirmed-turn/`.

## Veto rule for tied terminal samples

`replacement-veto-turn` keeps entry plus turn on a tied terminal sample while using
the same four trials, cap fallback and paired seeds. The held-out Gengar–sand opener
recovered 2.81 utility points on the Greedy reference (95% interval +0.59 to +5.04).
Its Tactical interval included zero. Snow gave back 0.08 points and kept 307 of the
320 corrected choices relative to unrestricted entry plus turn. Rain–sand changed
one choice. Whole-game intervals included zero on all three replays, and elapsed
time remained close to strict confirmation. All 98,304 games and both arms' 226,728
verification rollouts resolved. Retain both variants as experimental benchmark agents.
Evidence is in `benchmarks/decision-evaluation/replacement-veto-turn/`.

## Reusing rollout scoring allocations

Reuse the Greedy and Tactical feature cache and tie list allocations within a rollout,
with contents cleared before each scoring call and probes scoped to each decision.
Fixed-work output hashes matched on all four fixtures. Median time was 3.5% lower on
Rain–sand, 3.8% lower on Gengar–snow and 4.4% lower on Tactical doubles. The fresh
Gengar–snow two-pair median was 5.9% lower with overlapping ranges. The small knockout
median rose 5.51 ms with overlapping ranges. The 30-second Gengar–snow coverage result
was mixed across orderings (42,142 → 41,489 and 42,342 → 44,929 of 65,484). No rollouts
were censored. All 35 Rust and seven Chromium tests passed. Eight pinned Showdown games
matched across 146 states. Evidence is in `benchmarks/decision-evaluation/reused-rollout-scratch/`.
Solver revision `0a3334c` is live at `https://jeremyhua.ng/vgc` through site revision
`4142296`. The page, assets, API health, streamed 60×96 solve and phone-sized replacement
workflow passed. All seven checked routes outside VGC matched their previous responses.

## Two-trial terminal veto

`replacement-veto-turn-short` keeps the first matched trial under each of Greedy and
Tactical. On the three saved replays, it reduced verification rollouts from 112,432 to
56,140 and wall time by 30–35% on the Sand positions and 3% on Snow. Rain–sand's opening
choices and whole-game outcomes matched the four-trial rule. The held-out Greedy opening
reference gained 0.33 points (+0.07 to +0.59), and the Tactical interval included zero.
Snow lost about 0.30 opening points under both references. Whole-game intervals included
zero on all three. All 98,304 played games and all verification rollouts resolved.
Evidence is in `benchmarks/decision-evaluation/replacement-veto-turn-short/`.

## Two-trial veto on full openings

With 16,384 disjoint side-swapped pairs per opening against Tactical, two-trial veto
changed utility by +0.01 points on Rain–sand, +0.22 on Gengar–snow and −0.02 on the
held-out Gengar–sand matchup versus unrestricted entry plus turn. All predeclared
empirical Bernstein intervals and all Hoeffding intervals included zero. Wall time
rose 14–89%. All 196,608 games and 78,828 verification rollouts resolved. Keep the
terminal veto experimental. Evidence is in `benchmarks/decision-evaluation/replacement-short-openings/`.

## Live coverage on Gengar–snow

One production request with the default 30-second budget resolved auto threads to two.
The solve stream returned HTTP 200 in 28.70 seconds after covering 31,680 of 65,484
action pairs (48.4%). The engine spent 27.01 seconds sampling. No sampled rollouts
were censored. The final result contained coverage diagnostics and no strategy.
The 13.9 MB response size and 28.70 seconds measure the API transfer. Browser parsing
and rendering were outside this measurement.
[Request settings and result](benchmarks/decision-evaluation/live-large-solve/gengar-snow.json)

## Move scoring allocations

Policy scoring reads immutable move data by ID and uses the simulator's fixed-capacity
active target list. In three one-thread fixed-work pairs, median sampling time fell
28.9% on Rain–sand, 29.5% on Gengar–snow, 27.6% on the knockout and 32.2% on the
Tactical doubles control. The knockout timing ranges overlapped. A fresh two-pair
Gengar–snow comparison cut median sampling time by 31.7%. All runs completed with
identical non-timing output hashes and no censored rollouts.
[Fixed-work evidence](benchmarks/decision-evaluation/lean-move-features/)

Solver revision `f57524c` is live at `https://jeremyhua.ng/vgc` through site revision
`510de42`. All 35 Rust tests, seven Playwright tests and the pinned Showdown check passed.
The live page, assets, API health, streamed 60×96 solve and phone-sized replacement flow
passed. The seven checked routes outside VGC matched the previous responses.

The identical default production request covered 41,929 of 65,484 pairs (64.0%),
up from 31,680 (48.4%) in the earlier request. It returned coverage diagnostics in
28.29 seconds. A separate 390px browser run rendered diagnostics in 28.63 seconds
with 42,238 pairs covered and zero censored rollouts. These single requests describe
observed coverage. Full production coverage on this opening remains unmet.
[Production request and phone records](benchmarks/decision-evaluation/live-large-solve/)

## Faster feature-cache hashing

The candidate uses FxHashMap for the rollout policy's internal slot-choice cache.
All 1,058,880 fixed-work rollouts in both arms resolved and every non-timing solve
result matched baseline `f57524c`. Median sampling time fell 11.6% on Rain–sand,
12.7% on Gengar–snow and 10.9% on the Tactical doubles control. The small knockout
median changed by less than 1%. Rain–sand and the knockout had overlapping ranges.
Two fresh Gengar–snow pairs reduced the median from 26.31 to 23.65 seconds
(10.1%) with disjoint ranges.
The change passed formatting, Clippy, all 35 release tests, seven Playwright tests
and the pinned Showdown check across eight games and 146 states. The rebuilt release
binary matched the benchmarked candidate byte for byte.
[Candidate patch, seeds and timing reports](benchmarks/decision-evaluation/rollout-feature-hash/)

Solver revision `70b37d5` is live through site revision `9caae79`. The page, assets,
API health, streamed 60×96 solve and phone-sized replacement flow passed. All seven
checked routes outside VGC matched their previous responses.

Two alternating local Gengar–snow pairs at seed 1 and one thread covered all
65,484 action pairs in both arms. Every run returned a strategy with the same
Nash gap and zero censored rollouts. Baseline requests took 27.48 and 27.70 seconds
versus 25.08 and 24.54 seconds for the change. Production covered 43,907 pairs
(67.1%) in 28.60 seconds, versus 41,929 (64.0%) in the previous deployment.
The 390px browser rendered diagnostics with 43,937 pairs in 28.69 seconds.
The two new production requests are single observations with zero censored rollouts.
Full production coverage remains unmet.
[Live API and phone records](benchmarks/decision-evaluation/live-large-solve/) ·
[Local comparison](benchmarks/decision-evaluation/rollout-feature-hash/one-thread-budget.json)

## Skipping status-move damage probes

The candidate avoids probing damage and KOs for status moves and keeps Tactical's
move bonuses. All 1,058,880 fixed-work rollouts resolved and non-timing outputs
matched `70b37d5`. Gengar–snow's median sampling time fell 3.5% in the first batch
and 2.4% at a fresh seed, with overlapping ranges in both. Rain–sand was flat.
The Tactical control fell 2.6% with disjoint ranges. Keep this candidate experimental
while the opening speedup remains uncertain.
[Candidate patch, timing ranges and hashes](benchmarks/decision-evaluation/status-move-probes/)

## Terminal rollouts for voluntary switches

The experimental agent considers legal single-slot switches for a weakened lead
using one matched terminal rollout per action under each of Greedy and Tactical.
On the disjoint 8,192-pair confirmation, Gengar–snow gained 8.06 utility points
against Greedy (simultaneous 95% interval +6.79 to +9.34) and 7.07 against Tactical
(+5.79 to +8.36). Rain–sand gained 1.42 points against Tactical (+0.73 to +2.10).
Both held-out Gengar–sand intervals included zero. All 294,912 games and 739,480
internal rollouts across both seed batches resolved. Gengar–snow took 4.8–5.5× as
long in confirmation.

An independent terminal audit reconstructed six distinct positions one decision
before an archived knockout, excluding one duplicate. The policy never switched
in the archived Snow positions. Its changes on the two held-out Sand positions
reduced utility by 1.54 and 3.17 points under Tactical. Both intervals excluded zero.
The 49,152 reference pairs had no censors. The candidate remains experimental.
[Whole-game and terminal audit evidence](benchmarks/decision-evaluation/voluntary-terminal-switch/)

## Terminal audits of actual switch overrides

The frozen seed list produced a replayable first override in four of six roster
and side slots. There were 58 collection attempts and no caps. Each fixed action
pair received 4,096 independent matched terminal samples under each reference.
All 32,768 pairs resolved. On Gengar–snow, Incineroar → Mimikyu gained 77.88 and
79.10 utility points under Greedy and Tactical. Scrafty → Dragonite lost 4.66
and 15.89 points, respectively. The audited Rain–sand and held-out Gengar–sand
switches gained under both references. All eight simultaneous intervals excluded
zero. The four cases describe selected interventions and leave the general switch
policy experimental.
All 35 release tests passed on the audit checkout. The pinned Showdown check
matched 146 states across eight games. The updated reference runner reproduced
the previous audit results with the same fixtures and binary.
[Captured replays, fixed actions and reference outcomes](benchmarks/decision-evaluation/voluntary-switch-overrides/)

## Skipping switch probes at maximum sampled utility

The experimental switch agent can keep the incumbent immediately when it wins
both matched trials. The original and updated binaries reproduced every outcome
and override count across 32,768 game executions on Gengar–snow. Two execution
orders reused 2,048 side-swapped pairs per opponent at seed 14586308856242233061.
The shortcut saved 39.0% of internal rollouts against Greedy and 42.4% against
Tactical. Median wall time fell 33.0% and 34.1%. No games or rollouts were censored.
Formatting and Clippy passed. The switch policy remains experimental.
[Both timing orders, frozen settings and patch](benchmarks/decision-evaluation/voluntary-switch-short-circuit/)

## Four-trial voluntary-switch confirmation

Two extra matched trials were used only after the faster two-trial agent proposed
a switch. Every whole-game interval included zero in the six comparisons on the
three published rosters. The confirmation vetoed 1,772 of 13,276 proposals and
used 336,060 internal rollouts versus 286,014 for the baseline. Runtime rose
3.7–22.0%. All 196,608 games and all internal rollouts resolved.

Replaying the four collected decisions reproduced the original proposals. The
candidate kept all four. With 8,192 fresh paired terminal samples per reference,
Scrafty → Dragonite again lost utility under Greedy (−3.09 points, simultaneous
95% interval −5.70 to −0.48) and Tactical (−15.00, −17.47 to −12.53). Three
other switches retained positive reference intervals. All 131,072 reference
rollouts resolved. Formatting, Clippy, 35 release tests and eight pinned Showdown
games passed. The candidate remains experimental.
[Paired games, frozen trials and replay audit](benchmarks/decision-evaluation/voluntary-switch-confirmation/)

## Reusing allocation buffers across matrix rollouts

A Rayon task reused Greedy/Tactical scoring scratch across rollouts. With the
deployed `70b37d5` solver frozen as the baseline, all fixed-work outputs matched
and all 1,189,848 rollouts resolved. Median sampling time rose 5.4% on Rain–sand
and 1.2% on one-thread Gengar–snow. Tactical doubles was 4.3% faster. At a fresh
seed and two threads Gengar–snow rose 9.4%, with overlapping timing ranges.
Formatting and Clippy passed. Keep the candidate experimental.
[Fixed-work hashes, timings and candidate patch](benchmarks/decision-evaluation/matrix-rollout-scratch/)

## Reusing the first-slot feature lookup

The candidate reused features for consecutive actions with the same first-slot
choice. Fixed-work payloads matched `70b37d5` across 1,189,848 resolved rollouts.
One-thread Gengar–snow was effectively unchanged. At two threads its median
fell 1.9% with overlapping ranges. Rain–sand and Tactical doubles medians rose
10.7% and 18.0%. Formatting and Clippy passed. Keep the candidate experimental.
[Frozen workload, timing ranges and patch](benchmarks/decision-evaluation/first-slot-features/)

## Direct encoding for streamed solve results

The server now serializes typed solve events directly into response bytes.
Progress, escaped errors and both complete result events matched the old encoder
byte for byte. At seed 1, 12 alternating timing pairs per fixture used the same
frozen results. Rain–sand’s 4.55 MB result fell from 74.01 to 6.46 ms median
encoding time. Gengar–snow’s 14.14 MB result fell from 236.37 to 25.82 ms. Both
fixtures had full coverage and zero censored games. This measures serialization
after sampling finishes.
Formatting, Clippy, 35 release tests, the production frontend build, seven
Playwright tests and 146 states across eight pinned Showdown games passed.
[Raw encoding timings, fixture hashes and reproduction patch](benchmarks/decision-evaluation/solve-stream-encoding/)

Solver revision `d3e7c12` is live through site revision `319fa42`. The API health
check, a complete streamed 60×96 solve, and the 390px replacement and replay flow
passed. Seven unrelated routes matched status, redirect location and body hash.
The same 30-second Gengar–snow request returned diagnostics in 28.45 seconds
before deployment and 28.10 seconds after. Coverage was 44,884 and 41,922 of
65,484 respectively. A separate 390px browser run displayed diagnostics with
42,595 pairs in 28.32 seconds. These were single observations under a time
budget. Full live opening coverage remains unmet.
[Live validation and production measurements](benchmarks/decision-evaluation/solve-stream-encoding/)

## Damage probes on the private rollout battle

The candidate ran Ninjask's restoring damage probe on each rollout's private
battle. The focused policy test matched decisions, battle state, the next battle
and policy RNG draws, and log length. All 531,296 fixed-work rollouts resolved
and all non-timing payloads matched the deployed `d3e7c12` baseline. In two
alternating one-thread pairs, Rain–sand and Gengar–snow medians fell 5.5% and
5.8%. The small knockout and Tactical medians rose 11.3% and 3.9%. The
Gengar–snow timing ranges touched. Formatting and Clippy passed.
[Pilot timings, frozen baseline and candidate patch](benchmarks/decision-evaluation/in-place-rollout-damage/)

The fresh two-thread Gengar–snow median fell 8.1%, from 16.91 to 15.55 s.
The timing ranges were disjoint across three pairs. The short Tactical
control was 5.1% slower and the longer fresh-seed Tactical control was 4.6%
faster, with overlapping ranges in both. Knockout was 4.3% faster with
overlapping ranges. All 1,408,200 confirmation rollouts resolved and all
non-timing payloads matched.

At the 30-second budget and one thread, coverage went from 64,671 to
65,484 and from 58,628 to 61,628 across two alternating pairs. The first
candidate run solved the full position. Both arms completed both two-thread
solves with identical payloads and each won one wall-time comparison.
All budgeted runs returned zero censored rollouts.
[Fresh-seed confirmation and budget pairs](benchmarks/decision-evaluation/in-place-rollout-damage/)

The release added a state-restoration regression check covering Stance Change,
Shell Side Arm and Parental Bond. Formatting, Clippy, all 36 Rust tests,
the production frontend build, seven Playwright tests and 146 states across
eight pinned Showdown games passed. The release CLI executable hash matched
the fixed-work candidate.

Solver revision `a94cc33` is live through site revision `0557c3b`. Health and
assets loaded, the streamed 60×96 solve finished with all 5,760 samples, and the
390px replacement and replay flow passed. Seven unrelated routes matched
response status, redirect location and body hash.

Three sequential requests per release used the same published Gengar–snow
opening at seed 1 with a 30-second budget. Median coverage rose 12.2%, from
44,424 (range 43,277–44,663) to 49,862 (49,771–49,879) of 65,484 action pairs.
Median HTTP time was 28.46 s before and 28.10 s after. Every request returned
sampling diagnostics with zero censored rollouts. The 390px browser received
49,883 pairs in 28.49 s. Full live opening coverage remains unmet.
[Live requests, phone verification and route hashes](benchmarks/decision-evaluation/in-place-rollout-damage/)

Next, test whether Mega and regular move choices can share the same current-form
damage probe while preserving their separate continuation scores. Freeze
`a94cc33`, the published fixtures, and the existing Greedy and Tactical
policies. Compare fixed-work outcomes and timings before a budgeted trial.

## Sharing continuation damage probes across Mega choices

The candidate shares the current-form damage and KO probe between a move and
its Mega variant. The continuation still scores the Mega preference in the same
arithmetic order. Against `a94cc33`, all 1,315,872 fixed-work rollouts resolved
and every result hash matched after timing was removed. Formatting and Clippy passed.

Each comparison used three alternating timing pairs. Greedy used two threads
and seeds 791362703 and 791362707 on the published rosters. Tactical doubles
and the Greedy knockout used one thread and seed 791362705.

| Position | First median | Fresh-seed median |
| --- | ---: | ---: |
| Rain–sand | 3.83 → 3.24 s | 4.26 → 3.94 s |
| Gengar–snow | 15.04 → 15.36 s | 14.91 → 14.51 s |
| Tactical doubles | 3.51 → 3.38 s |  |
| Knockout replacement | 62.86 → 57.01 ms |  |

The timing ranges overlapped on both published rosters at both seeds. The
knockout ranges were disjoint and cover a two-cell matrix. Gengar–snow's
median changed direction and the candidate remains experimental.
[Timing runs, frozen fixtures, binary hashes and candidate patch](benchmarks/decision-evaluation/mega-damage-probe-cache/)

Next, replay a captured Gengar–snow diagnostics stream and a complete doubles
solve in Chromium at a 390px viewport. Compare the current parser against
scanning only newly received chunks, and require identical progress, result
and error behavior across split delimiters and UTF-8 fragments.

## Parsing solve streams one chunk at a time

The browser scans new stream chunks for frame delimiters and joins the saved
fragments when a complete frame arrives. Captured production streams replayed
in Chromium at 390px gave identical progress and result digests. Synthetic
streams also passed progress, UTF-8, delimiter, error and early-close checks
with 1-, 2-, 7- and 64-byte chunks.

Each row has five alternating pairs per stream and chunk size. The timings
include stream decoding and JSON parsing. The input bytes were already in
browser memory.

| Production stream | Chunk size | Baseline median (range) | Candidate median (range) |
| --- | ---: | ---: | ---: |
| Gengar–snow diagnostics, 13.89 MB | 64 KiB | 1,932 ms (1,769–2,080) | 52 ms (47–53) |
| Gengar–snow diagnostics, 13.89 MB | 16 KiB | 7,360 ms (7,149–7,718) | 61 ms (53–79) |
| Complete doubles solve, 1.26 MB | 64 KiB | 5.8 ms (5.7–14.5) | 3.7 ms (3.4–4.1) |
| Complete doubles solve, 1.26 MB | 16 KiB | 15.7 ms (12.5–29.7) | 4.0 ms (3.9–4.1) |

Both captures used seed 1 and had zero censored rollouts. The larger result
covered 49,862 of 65,484 pairs. The smaller result included a strategy and all
5,760 samples. Formatting, Clippy, 36 release tests, the production frontend
build and seven Playwright tests passed.
[Captured streams, frozen inputs and replay timings](benchmarks/decision-evaluation/solve-stream-parser/)

The recurring improvement task was paused during this release.

Solver `db9db5d` is live through site revision `14df773`. Health and
assets loaded and the complete 60×96 streamed solve returned all 5,760 samples.
The 390px replacement and replay flow passed. The published Gengar–snow
opening displayed its result in 28.45 seconds (51,149 / 65,484 pairs sampled · 0 censored rollouts).
Seven unrelated routes matched status, redirect location and body hash.
[Production checks](benchmarks/decision-evaluation/solve-stream-parser/live-verification.json)

This release proposed comparing 27.0 and 27.5 seconds of dense sampling within
the 30-second UI deadline. The December 1 comparison below uses the later
breadth-first sampler and keeps the seed-1 Gengar–snow and doubles fixtures.

## Weighted opponent reserves and manually selected outcomes

Player 2 can keep two known leads and enter four predicted sets. The six
reserve pairs start equally weighted. The solver uses a shared Player 1
strategy and a conditional Player 2 strategy for each positive-weight pair.
Turn Explorer can load a strategy line after the user selects a concrete pair.

Manual turns match selected move order, flinches and target outcomes in
native replays. The saved replay step preserves the matched state across
reload and undo. The move selectors use Player and slot names for targets.
The board includes the solve controls, and the Solution presents joint
strategies with worst-case utility, signed change from the mix and access
to every legal action.

Formatting, Clippy, all 39 Rust release tests, the frontend build, nine
Playwright tests, and the pinned Showdown comparison across 146 states
passed. A weighted smoke test covered all six pairs with 234 terminal
samples and zero censored rollouts. The matched manual turn reproduced
Fake Out followed by Rock Slide, Tyranitar's flinch, and Gardevoir's miss.
A known-reserve solve matched all 5,760 prior-release samples and the
complete non-timing result digest.

Solver `3d91054` is live through site revision `9612b78`. The new bundle and API health
passed, along with a complete 60×96 API solve and three live phone-sized
workflows for known replacements, weighted reserve pairs and manual outcomes.
Seven unrelated routes matched response status, redirect location and body hash.

A live Rain–sand opening with four reserve candidates drawn from the
published rosters sampled 71,580 of 126,024 action pairs
and returned sampling diagnostics. The six possible pairs were equally weighted
and 0 rollouts were censored.

## Breadth-first solves and VGC Draft

Interactive solves now sample comparable actions across all positive-weight
reserve pairs before widening their scope. Native terminal rollouts still
determine every evaluated payoff. The browser receives wider checkpoints and
retains the latest one if the connection hits its time limit. A restricted
result uses completed cells, with coverage reported for each enabled pair.
The default is 30 seconds and advanced settings allow 1–60 seconds next to
the Field controls. Turn Explorer has separate active-slot choices.

VGC Draft accepts two six-Pokémon rosters and evaluates 90 bring-four and
lead-two choices per player using fixed Greedy continuation. It uses a
30-second limit and the same complete-scope checks for provisional guidance.

Formatting, Clippy, all 41 Rust release tests, both frontend builds, all
11 Playwright tests and the pinned Showdown comparison across 146 states
passed. The three-second browser test exercised all six reserve groups
and retained its streamed result through a simulated transport timeout.
A complete 5,760-rollout solve reproduced its result under the old and
new sampling orders.

Solver revision `7df4534` is live through site revision `a4e4ff9` at
/vgc and /vgc-draft. Both entry points and their assets loaded, the Rust
API was healthy, a complete 60×96 solve passed, and the five live browser
flows passed. Seven unrelated routes matched their prior responses.

On the six-pair Rain–sand position used in the prior release, the first
provisional response arrived after 0.28 s with
384 sampled pairs. The final provisional response arrived
after 27.83 s with 65,690 of 126,024
pairs sampled and 2 rollouts stopped before a terminal outcome. All six reserve
groups had sampled comparisons in the first response and the final report.

## Restart and turn undo

The workspace remembers the last valid four-Pokémon Player 1 roster in the
browser. Restart uses its saved sets and lead order in a fresh battle. Undo
restores the board, the solution and the turn inputs from before the last
decision in the current session. This includes replacement choices, manual
move outcomes and seeded turns. Reloaded history can still undo using the
recorded choices and seed.

Formatting, Clippy, all 41 Rust release tests, the frontend build, all 13
Playwright tests, and a differential check against the pinned Showdown
reference across 146 states passed. The browser suite used installed
Chromium after the Playwright download returned HTTP 403.

Solver revision `62e2adf` is live at /vgc through site revision
`b450f0f`. The production assets and Rust health passed, and a
60×96 solve completed all 5,760 rollouts with zero censored outcomes. Four
phone-sized browser flows verified roster recovery, seeded and manual undo,
and forced replacement undo. The VGC Draft entry and assets loaded, and
seven unrelated routes matched their previous responses.

## Turn Explorer Back button

Back sits beside Advance and Send replacements. It also appears after the
battle ends. It restores the same prior decision, solution and turn inputs
as the header’s Undo button.

The frontend build, all 13 Playwright tests, Rust formatting and Clippy,
all 41 Rust release tests, and the pinned Showdown comparison across 146
states passed.

Solver revision `b86ff37` is live at /vgc through site revision
`5c79ef7`. Three live phone-sized checks verified Back for seeded,
manual and replacement decisions. Production assets, Rust API health,
and all 5,760 rollouts of the 60×96 smoke solve passed. VGC Draft loaded
and seven unrelated routes matched their previous responses.


## Primary website domain — November 30, 2026

The personal site now uses `https://huangjeremy.com/`. The solver and VGC Draft
are available at `/vgc` and `/vgc-draft` there, and the Rust API health endpoint
returned `{"ok":true,"name":"vgc-gto-solver","format":"gen9championsvgc2026regmc"}`.
README demo/endgame links and deployment instructions use the new origin. The
former domain permanently redirects while preserving paths, queries and methods.
Older deployment records retain the actual URLs used at the time. This is a
documentation/link update; the deployed application and solver source are unchanged.

Validation for this documentation/link update: Rust formatting and strict all-target
Clippy passed, as did all 41 release tests. README text and the encoded example
state were verified unchanged except for the hostname. Live solver, VGC Draft
and API health checks passed on the new host.

Next: keep future deployment verification on the new host. The site owner must
finish the domain move in Google Search Console and update external profile links.

## Regulation scope in project notes — November 30, 2026

The owner requested a casual work-in-progress note on GitHub and the personal
website. The README now names Pokémon Champions Regulation Set M-C explicitly
and says later regulation sets have not been added; the owner may revisit them
when time permits. The website project note carries the same scope and explains
late-game uses, fixed-policy limitations and the exploitative-play caveat.
This is a documentation update; solver code, data and application UI are unchanged.

Validation: Rust formatting, strict all-target Clippy and all 41 release tests
passed. No new simulator behavior or frontend integration was introduced.
Next: keep this regulation note accurate if the pinned format is updated.


## Evaluation resumed and browser sampling window tested — December 1, 2026

The existing Improve VGC Solver task is active again every 40 minutes in the
inherited cloud environment. It fetches current main and follows the canonical
domain in AGENTS.md.

At baseline `735899e`, the 30-second browser solve samples for up to 27.6 s.
A 28.1 s trial did not provide a consistent coverage gain. Across four
alternating pairs for weighted Rain–sand, coverage changed by a median −829
pairs and final results arrived a median 0.49 s later. Gengar–snow and the
doubles control fully solved in both arms. All 24 runs returned before the
browser deadline, with zero censored rollouts. The candidate stays experimental.
[Paired browser runs and protocol](benchmarks/decision-evaluation/sampling-window/)


A subsequent playback probe reduced the complete Gengar–snow stream from
14,220,859 to 174,457 bytes while keeping its outcome summary, all 520
action rows and Turn Explorer choices identical. Both replays advanced
and returned to the saved solution with Back. This is a payload prototype
with no production code change.

The frontend build, Rust formatting and strict Clippy, all 41 Rust release
tests, and the new browser benchmark and playback checks passed.

Next scheduled experiment: add opt-in compact responses for complete
ordinary move decisions and compare transport and render time at an
unchanged 30-second budget. Use the recorded Gengar–snow result and
doubles control, and verify that replacement counts are preserved.
The local environment's request to `huangjeremy.com` returned a proxy
403 on December 1, so canonical production verification needs access to
that domain before an app change can be verified from this environment.


## Compact result delivery — December 1, 2026

The app opts into a compact display summary for complete ordinary move
decisions. Legacy clients still receive the dense result and replacement
choices still show their per-choice rollout counts.

The browser comparison at baseline `a5b743d` used seed 1, unchanged
30-second solves, and a 390px viewport with a 25 MiB/s download limit.
Gengar–snow's final event shrank from a median 14.14 MB to 95.7 KB.
Across three matched full trials, the median paired reduction outside the
native solve was 868 ms (858–895 ms). The doubles control reduced this
time by 82 ms across four matched full trials. Strategy hashes matched on
every complete pair. One baseline Gengar–snow solve finished eight action
pairs short and is retained in the raw report. All 569,944 sampled rollouts
resolved across all 16 runs.
[Experiments](benchmarks/decision-evaluation/compact-delivery/)

Formatting, strict Clippy, all 41 Rust release tests, all 14 Playwright
tests, the frontend build, and 146 comparisons with the pinned Showdown
reference passed. The browser suite used installed Chromium after its
download returned a proxy 403.

The cloud proxy returned HTTP 403 for the canonical domain
`huangjeremy.com` and the request to add that domain was declined. This
blocks direct production UI and health checks from the current environment.


Solver `c7af80a` deployed through site revision `293bf79`. Vercel reports
production READY and assigned the canonical domain. Both local site builds
passed, and 42 packaged files outside the VGC apps matched byte-for-byte.
Post-deployment requests to the canonical page and health endpoint still
received the cloud proxy's HTTP 403. Direct live UI and API verification
remain outstanding.
[Deployment record](benchmarks/decision-evaluation/compact-delivery/production.json)

## Replacement continuation audit — December 1, 2026

At revision `c7af80a`, Greedy and Tactical each used 128 rollouts per
replacement on seven frozen positions. Four of 21 position–seed strategies
changed. Only one simultaneous interval excluded zero, favoring Greedy by
7.25 utility points on the Greedy Gengar–sand reference. Its Tactical
reference interval included zero. The equal-sample 64+64 follow-up kept
the Greedy mixture on that replay and showed no reliable improvement across
the two references. All 250,880 executed audit rollouts and 5,376 follow-up
rollouts resolved. The 128-Greedy default remains in use.

Next: collect fresh single-slot unilateral replacements on the published
Trick Room–rain opening with fixed seeds 602360041–602360072. Freeze the first
eligible position per seed and policy assignment, then replay the same
pure and pooled comparisons.
[Inputs, results and reproduction](benchmarks/decision-evaluation/replacement-continuation-audit/)

## Fresh Trick Room–rain replacements — December 1, 2026

At `b3905f3`, the two policy assignments over seeds 602360041–602360072
collected 43 distinct single-slot replays. The other 21 games ended
before an eligible replacement. None was capped.

The pure Tactical fit ranged from −27.67 to +0.17 chooser utility points
against Greedy and −0.16 to +25.18 against Tactical. The equal-sample pooled
fit reduced the largest Greedy loss to 3.58 points. A worst-model fit
still lost 7.12 points in one Greedy audit. A conservative 64-sample gate
would have stopped none of the 129 position–seed comparisons. Keep the
128-Greedy replacement default.

The cross-policy diagnostic isolated a large own-continuation effect
on rain replays 602360043 and 602360060, plus an opposing-policy effect
on the third selected replay. All 1,541,120 pure audit rollouts,
33,024 pooled rollouts and 98,304 diagnostic rollouts resolved.
Formatting, strict Clippy, all 41 Rust release tests, and archive
reproduction checks passed.

[Raw data, fixture hashes and diagnostics](benchmarks/decision-evaluation/trick-room-rain-replacements/)

The follow-up traced both replacements in 602360043 and 602360060 on
four seeds each. Thirteen traces found a disagreement. Three ended first
and none reached a cap. On 602360060 after Scizor entered, the Tactical
turn-two move pair lost 40.28–41.53 utility points under both follow-up
policies. Two trace seeds repeated the same joint choices. All 212,992
rollouts resolved in 10.53 seconds on two threads.
[Follow-up protocol, intervals and replay choices](benchmarks/decision-evaluation/trick-room-rain-replacements/followup.md)

On a new reference seed, substituting Scizor's Tactical Bullet Punch
alone lost 18.99–19.26 points. Psychic Terrain blocked it on Hatterene.
Substituting only Archaludon's Electro Shot had zero measured loss and
active rain let it hit immediately. All 98,304 rollouts resolved in
8.93 seconds. Next, run a Psychic Terrain-aware Tactical candidate on
frozen side-swapped Trick Room–rain and rain–sand games before adopting it.
[Crossed actions, intervals and next seeds](benchmarks/decision-evaluation/trick-room-rain-replacements/crossed-actions.md)

## Psychic Terrain scoring experiment — December 1, 2026

Against `70412af`, the experimental Tactical scorer replaced blocked
Bullet Punch with Bug Bite on the frozen Scizor replay, gaining
42.41–43.43 utility points on 4,096 matched samples per action and
continuation. The full-game pilot lost one extra Trick Room–rain game.
The fresh 512-pair confirmation gained 1.46 points against Tactical
(95% simultaneous interval −5.07 to +8.00) and 0.29 against Greedy
(−5.55 to +6.13). Rain–sand controls matched game by game. No games were
capped. The full-game evidence is inconclusive and the scorer is archived
as an experimental patch. Formatting, strict Clippy and all 41 release
tests passed on the candidate.
[Protocol, raw results and patch](benchmarks/decision-evaluation/psychic-terrain/)

The first-decision follow-up reproduced the pilot loss and two favorable
games. On the adverse seed, Gallade's critical hit removed Scizor before
Bug Bite. Independent changes were +1.76 and +0.12 points with Greedy
and Tactical follow-ups, respectively, with both intervals including
zero. The other decisions improved one or both continuations. All
49,152 rollouts resolved. Next, trace the guarded scorer's three
remaining priority selections against Greedy and test a tie-break on
fresh seeds 602363392–602363903.
[Traces, audits and exact continuation](benchmarks/decision-evaluation/psychic-terrain/full-game-followup.md)

## Tactical tie-break and replacement coverage — December 1, 2026

At `e5d515c`, the guarded baseline's remaining three priority moves
were all blocked Bullet Punch selections on turn five. The tie-break
replaced them. Both actions won in all 49,152 terminal rollouts
under the two audited continuations. Across 8,192 fresh game executions,
every matched result agreed and none was capped. The exact rare-outcome
audit bounded the mean utility change to ±0.85 points simultaneously
across the four tested opening and opponent combinations. Keep the
tie-break experimental. Formatting, strict Clippy and all 41 Rust
release tests passed on the experimental build.
[Paired games, event logs and exact interval](benchmarks/decision-evaluation/psychic-terrain/tiebreak.md)

The exact win/loss gate also stopped zero of 129 archived 64-sample
prefixes. Its closest two intervals overlapped by 2.85 points and it
saved zero rollouts. At 128/256, six of 129 prefixes qualified. Their
strategies matched the full 256-sample strategy exactly. The replay
saved 2.33% of samples and 1.32% of measured fixed-work native time.
It executed 99,072 uncensored rollouts. A fresh 64-game Gengar–snow
collection froze 28 unique replacement positions. Next, run the
128/256 comparison on that manifest against both frozen references.
[Exact prefix results and Gengar–snow continuation](benchmarks/decision-evaluation/trick-room-rain-replacements/exact-staged.md)

## Gengar–snow replacement coverage and native checkpoint — December 1, 2026

At pinned solver `b3905f3`, 30 of 84 Gengar–snow fixture–seed decisions
qualified at 128 instead of 256. Four adjusted small mixture weights
and all kept the modal action. The worst observed reference utility
change was −0.053 points (simultaneous 95% interval −0.057 to −0.049).
The gate saved 17.86% of rollout work on this holdout. All 523,264
candidate and reference rollouts resolved.
[Holdout results and raw counts](benchmarks/decision-evaluation/trick-room-rain-replacements/exact-staged.md#gengar-snow-holdout-result)

The continuation audit ran 43,008 uncensored equal-compute rollouts.
Tactical and pooled 64+64 preserved every modal action, with largest
observed losses of 0.147 and 0.081 points. Doubling Greedy changed four
mixtures and no modal action. The Gengar–snow evidence supports keeping
the 128-Greedy default.
[Equal-compute continuation evidence](benchmarks/decision-evaluation/trick-room-rain-replacements/gengar-snow-continuation.md)

The native prototype at `369d909` reproduced both fixed-work arms for
all 426 paired timings and resolved 417,792 rollouts. It saved 17.14%
of native time on Gengar–snow (descriptive 95% interval +7.58% to
+26.73%) and 1.17% on Trick Room–rain (−3.46% to +5.56%). This measures
256-sample requests. Keep the patch experimental. Formatting, strict
Clippy and all 41 Rust release tests passed on the prototype.
[Native timing trials and experimental patch](benchmarks/decision-evaluation/trick-room-rain-replacements/native-staged.md)

At the current 128-sample budget, a 96-sample gate qualified in 28 of
84 Gengar–snow cases and one of 129 Trick Room–rain cases. The replay
saved 8.33% and 0.19% of rollouts respectively and changed no modal
action. All 95,424 executed rollouts resolved. The next run has frozen
inputs for an in-process 96/128 timing trial and deadline, cancellation
and censoring checks.
[Default-budget results and exact continuation](benchmarks/decision-evaluation/trick-room-rain-replacements/default-budget-staged.md)

## Native 96/128 and shared threshold — December 1, 2026

The interactive prototype at `45d7d65` reproduced the 96/128 archives
and progress counters in 426 paired timings. The suite-specific tables
saved 10.54% native time on Gengar–snow (descriptive interval +5.31% to
+15.57%) and 0.37% on Trick Room–rain (−2.29% to +3.07%). Unfinished
rollouts, deadline expiry and cancellation reproduced the fixed arm
on both control fixtures. The timed 214,400 rollouts all resolved.
Formatting, strict Clippy and all 42 Rust release tests passed on the
prototype, including the new incomplete-checkpoint test.
[Prototype, timing pairs and control checks](benchmarks/decision-evaluation/trick-room-rain-replacements/native-default-budget.md)

The common 768-tail table stopped one Trick Room–rain case, 27
Gengar–snow cases and zero of 78 fresh Rain–sand cases. It preserved
every alternating-solver mixture. The 582 paired timings resolved
294,400 rollouts and produced descriptive intervals spanning zero on
all three matchups. Keep the gate experimental. The next independent
latency test will avoid republishing unchanged group coverage, with
the 97 frozen replays and weighted six-lineup control.
[Shared table, held-out references and exact continuation](benchmarks/decision-evaluation/trick-room-rain-replacements/shared-default-gate.md)

## Group coverage publication — December 1, 2026

At `8b6aa0a`, publishing only changed coverage avoided 73,914 writes
on the 97 replacement fixtures across three seeds and both timing
orders. Cells, strategies and progress matched in all 582 pairs, and
all 297,984 timed rollouts resolved. The native time saved was 1.26%
on Trick Room–rain, 1.00% on Gengar–snow and 0.98% on Rain–sand. All
descriptive timing intervals included zero. Deadline, cancel and cap
controls agreed. Formatting, strict Clippy and all 42 release tests
passed on the prototype.

On the six-lineup Rain–sand request, all eight loopback streams returned
a provisional strategy with all four checkpoint hashes matching. Each
recorded one deadline cancellation in coverage and zero capped matrix
rollouts. Final candidate coverage changed by −5,608 to +6,953 pairs
across four timing pairs, with a paired median of +2,619. The
candidate stays experimental. The independent worker-count test uses
the same request and baseline binary.
[Native, control and weighted evidence](benchmarks/decision-evaluation/trick-room-rain-replacements/coverage-publication.md)

## Worker count for unknown reserves — December 1, 2026

With two CPU cores available, two workers covered a paired median of
39,899 additional action pairs on the frozen six-lineup Rain–sand
opening within 30 seconds. Two of four runs covered all 126,024 pairs.
All four one-worker runs returned provisional results with 75,085–81,041
pairs. Checkpoint strategies matched, and two workers delivered the
first checkpoint a paired median of 69 ms sooner. A fresh automatic
request selected two workers and finished in 27.250 seconds. Keep the
automatic default. The next latency test varies breadth batch size and
records CPU throttling on every run.
[Paired timings, automatic confirmation and next protocol](benchmarks/decision-evaluation/trick-room-rain-replacements/weighted-thread-count.md)

## Breadth batch size — December 1, 2026

At `f804d5f`, 192-pair batches gained a paired median of 2,739 sampled
pairs at one worker (−716 to +11,124) and 1,793 at two (−9,036 to
+18,794). Each build completed one of four two-worker solves. All 32
shared checkpoints and both fixed-work controls matched exactly, with
142,488 resolved control rollouts. Strict Clippy and all 41 release
tests passed. Keep the 96-pair default. The next test uses independent
terminal samples to check the value of the first displayed strategy.
[Paired timings and cgroup counters](benchmarks/decision-evaluation/trick-room-rain-replacements/breadth-batch.md)

## First checkpoint terminal audit — December 1, 2026

On weighted Rain–sand, depth 96 gained 7.91–13.53 utility points over
depth 8 across two fit seeds and the Greedy and Tactical references.
On Gengar–snow, depth 96 lost 6.93–39.65 points to depth 8 against those
same reference policies. All eight simultaneous intervals excluded
zero. Full matrices also moved in those directions versus depth 8.
The audit resolved all 98,304 terminal rollouts. A wider root matrix
changes the mixture and can give up utility against a fixed opponent.
[Paired terminal counts, fitted strategies and intervals](benchmarks/decision-evaluation/provisional-quality/)

## Equal-work early check — December 1, 2026

At 256 rollouts per lineup, four samples on an 8×8 prefix beat one
sample on a 16×16 prefix in seven of eight Rain–sand and Gengar–snow
comparisons with simultaneous intervals excluding zero. On the Trick
Room–rain control, one interval favored the wider prefix and three
included zero. The cheaper 8×8 single-sample fit also beat four samples
in three of four Trick Room–rain comparisons. All 147,456 terminal
checks resolved. Keep the current first checkpoint.
[Equal-work protocol, outcomes and timings](benchmarks/decision-evaluation/provisional-quality/early-budget.md)

## Targeted Gengar–snow reply audit — December 1, 2026

On the archived Gengar–snow seed 1 fits, an opponent searched all 306
legal replies separately for each Player 1 strategy. The full strategy
scored 8.23 points above depth 8 under Greedy continuation and 4.61
above under Tactical, reversing the fixed-opponent ranking. Both
simultaneous intervals excluded zero. All 117,504 selection and 24,576
independent validation rollouts resolved. The next experiment applies
this reply search to the equal-work fits with a reply per hidden lineup.
[Selected replies, holdout results and exact continuation](benchmarks/decision-evaluation/provisional-quality/adversarial-replies.md)

## Lineup-specific replies against early fits — December 1, 2026

At `12e2165`, the separate reply search by reserve lineup reduced the
apparent benefit of repeating samples. Four of 12 equal-work intervals
favored the 8×8 four-sample fit, two favored the 16×16 one-sample fit,
and six overlapped zero. On Gengar–snow the result reversed across
fit seeds under both continuations. All 1,145,856 selection and 147,456
independent validation rollouts resolved. Keep the candidate experimental.
[Frozen fits, per-lineup replies and paired intervals](benchmarks/decision-evaluation/provisional-quality/lineup-replies.md)

With the same four-to-nine finalist replies for all arms, 256 fresh
samples per reply changed 65 of 96 selections. Three equal-work
intervals favored repetition, one favored breadth and eight overlapped
zero. All 139,776 selection and 147,456 validation rollouts resolved.
The Gengar–snow split by fit seed persisted under Greedy. The existing
first checkpoint stays in use. Next, test an 8×16 prefix with two
samples per pair at the same 256-rollout budget.
[Shared shortlist and equal-work candidate](benchmarks/decision-evaluation/provisional-quality/lineup-replies.md#shared-shortlist-follow-up)

## Wider opponent prefix at equal work — December 1, 2026

An 8×16 two-sample fit used 256 attempts per lineup, the same as 8×8
with four samples or 16×16 with one. Against fixed opponents it lost
three comparisons to repetition and two to the wider fit with
intervals excluding zero. Targeted replies produced a 9.18–10.69
point gain over both fits on Gengar–snow seed 149 under Greedy.
Trick Room–rain seed 103 favored repetition by 5.86 points on that
reference. Twenty of the 24 targeted comparisons involving the
asymmetric fit overlapped zero. The 12,288 fit, 1,145,856 reply-search
and 294,912 independent validation rollouts all resolved. Keep the
candidate experimental. The next run has a pinned skewed-prior fixture
and equal-work coverage allocation for the six reserve lineups.
[Fixed and targeted outcomes, exact next protocol](benchmarks/decision-evaluation/provisional-quality/asymmetric-prefix.md)

## Coverage under unequal reserve priors — December 1, 2026

At `190dbe8`, the uniform and prior-weighted allocations of 96 reply
slots across six Rain–sand lineups each used 1,536 rollouts per fit.
The four targeting contrasts were between −0.61
and +0.98 utility points. All intervals included zero. Re-scoring
a common shortlist changed 23 of 48 replies and retained four
inconclusive contrasts. Reversing the prior with fresh seeds gave
four inconclusive contrasts within 0.17 points of zero. All
1,143,808 reply-selection and 98,304 validation rollouts resolved.
Keep the uniform allocation. The next isolated change reuses coverage
counters at checkpoints.
[Both priors, fitted strategies and paired outcomes](benchmarks/decision-evaluation/provisional-quality/prior-allocation.md)

## Coverage snapshot tally — December 1, 2026

Reusing coverage counters reduced an isolated 126,024-cell snapshot
from 717 microseconds to 0.016 microseconds at the median. Under the
same 30-second weighted API budget, paired coverage and latency still
varied in both directions, and the two-worker candidate completed one
of four requests versus three for baseline. All 32 shared checkpoints
and two fixed-work controls matched. Keep the patch experimental.
[Timing, censoring and fixed-work results](benchmarks/decision-evaluation/trick-room-rain-replacements/coverage-snapshot.md)

## Confidence radius reuse — December 2, 2026

A manual run at `51b5ec0` reused the confidence radius across cells
with the same sample count. The isolated median saving was 0.899 ms
on a 126,024-cell one-sample matrix and 0.568 ms with mixed counts.
All 32 weighted checkpoints and both complete fixed-work controls
matched. Final API timing varied and both arms completed two of four
two-worker solves. All 42 regular Rust release tests passed. Keep the
prototype experimental. The recurring evaluation task is paused.
[Paired latency, censor counts and exact prototype](benchmarks/decision-evaluation/trick-room-rain-replacements/confidence-radius.md)

## Forced-win project-note example — December 5, 2026

The owner requested a readable endgame where the safe line is a forced win
but immediate attacks can lose. `examples/trick-room-wait.json` is an authored
one-Pokémon-per-side position with one Trick Room turn left, sand, and one
remaining Tyranitar Protect PP. Excadrill uses Protect, then Earthquake,
repeating Earthquake if the opponent spends its last Protect.

`cargo run --locked --release --example verify_trick_room_line` precisely
enumerated all opposing replies and chance outcomes through three decisions:
120 action pairs and 210 terminal leaves, with worst-case win probability 1.
Immediate Earthquake and Iron Head each lose to Low Kick in every enumerated
outcome. The fixture, reproducible verifier and output are checked in, and the
README has a share link for the deployed workspace. This proves the prescribed
line in this fixed pinned-simulator position; the general sampled solver and
application behavior are unchanged.

Validation: formatting, strict all-target Clippy, the full Rust release test
suite and the exhaustive example passed. Next: keep the example and proof in
sync if the pinned mechanics or fixture changes.
