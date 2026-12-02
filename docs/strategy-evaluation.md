# Strategy evaluation and iteration

The near-term target is a full-information 4v4 doubles solver with two active Pokémon per side, legal switching, and measurable decision quality. The current CLI solves a root action matrix under fixed follow-up policies. A full-battle equilibrium would require strategies at all reachable decisions and a bound against deviations through the battle. Treat hidden team information as a separate model with its own evaluation.

## Run the evaluator

From the repository root, activate the pinned Rust toolchain and build the release binary.

```sh
cargo build --locked --release --bin vgc-gto-solver
mkdir -p .cache
run_dir=$(mktemp -d "$PWD/.cache/strategy-eval.XXXXXX")
python3 scripts/evaluate_strategy.py --profile quick --output "$run_dir/quick.json"
python3 scripts/evaluate_strategy.py --profile deep --output "$run_dir/deep.json"
```

Quick mode uses two candidate seeds at 8 rollouts per action pair and an independent reference seed at 64 per pair. Deep mode uses three candidate seeds at 32 per pair and 256 per reference pair. The default fixtures form the illustrative no-reserve baseline. Pass `--fixture examples/four-v-four.json` to reproduce the [first 4v4 baseline](../benchmarks/four-v-four-baseline.json). Build a separate locked test split before training or claiming improvements on 4v4 positions.

For an experiment, keep a copy of the previous release binary. Pass `--binary` for the candidate and `--reference-binary` for the frozen evaluator. Run the previous binary through the same protocol and compare at identical fixture hashes, sample counts, policies, thread counts, and seeds. Use `--fixture`, `--samples`, `--reference-samples`, `--threads` and `--timeout` to target more compute at cases where an important conclusion is still uncertain. Use `--budget-ms` on both runs for a matched-time comparison. That budget applies to candidates while the reference uses fixed work. Use a second reference policy on promising changes to see whether the ordering depends on the follow-up policy. The JSON report records binary and fixture hashes, simulator and reference revisions, run settings, actual sample counts, timing and a digest of each fixed-work result.

## Evaluation criteria

| Criterion | Evidence to accept |
| --- | --- |
| Legal play and replay | Existing correctness tests pass. New mechanics match the pinned Showdown trace for legal actions, state after the decision, and deterministic replay. Legacy no-reserve saves and seeded play still work. |
| Honest payoffs | Terminal win, loss and draw count as 1, 0 and 0.5 from the appropriate perspective. Every reported point payoff uses resolved rollouts. Uncovered or censored matrices remain unresolved in the current dense evaluator. |
| Numerical correctness | Check the matrix value and both unilateral best responses independently. On exact small references compare against the known solution. Repeat fixed-work runs across thread counts and check the result digest. |
| Out-of-sample root quality | Score each returned strategy against all actions in a separately sampled, higher-budget reference matrix. Report the payoff interval, each player's best-response action and deviation gain, and the combined gap with its interval. The initial target is an upper gap bound of 0.05 per fixture in the modeled root. If the bound is wider, report a point estimate with uncertainty and leave the target unmet. |
| Effect of a change | Compare incumbent and candidate at equal compute first. For playing-strength changes, run paired, side-swapped seeds against several frozen opponents and report win/draw/loss and paired uncertainty by matchup. Retain promising changes only when gains repeat on held-out matchups or equivalent quality takes less compute. |
| Responsiveness | Under a matched wall-clock budget report coverage, completed work, unresolved positions, and latency. Test cancellation and budget exits on both mobile-sized UI workflows and larger positions when the change touches them. A fast unresolved response cannot substitute for a completed solve. |

For a two-player constant-sum root with player-one payoff matrix \(A\) and strategies \(x,y\), the reference gap is \(\max_i (Ay)_i - \min_j (x^T A)_j\). It sums the two unilateral deviation gains. The reported actions maximize estimated gain on the reference samples. The bounds are simultaneous over all tested actions, candidate seeds and fixtures in the report, so they also cover the selected best responses. With a frozen candidate mix, a sample in cell \(i,j\) has weight \(y_j/n_{ij}\) for a row, \(x_i/n_{ij}\) for a column, or \(x_i y_j/n_{ij}\) for mix utility. The evaluator applies weighted Hoeffding bounds to the independent fixed-count reference samples directly, then bounds the extrema and their difference. It also prints the earlier cellwise bound on the same data to make the two methods comparable.

Use `--reference-seed` to rotate the audit seed for confirmation after choosing a candidate. Both interval methods measure Monte Carlo error under the frozen continuation policy. Follow-up policy bias and whole-battle deviations require separate checks. When introducing sparse search, extend the evaluator with full-reference scoring of omitted actions and explicit coverage before comparing results to the dense baseline.

## Replacement and published-roster pilot

The pilot uses published sets from the pinned catalog. It fixes four brought Pokémon and their
lead order for each roster. The opponents are simulated agents. Team preview, hidden information
and human play are outside this experiment.
[Fixtures and reports](../benchmarks/decision-evaluation/) ·
[KingYabber’s MC65 rain](https://pokepast.es/6c092ddbec51ef61) ·
[U_DonPM’s MC24 sand](https://pokepast.es/fdc2970699476b2c) ·
[Simon Van Der Borght’s MC1 Trick Room](https://pokepast.es/f088ca02dfea05be)

Use simulated full games for playing-strength estimates and separately audit individual decisions
on independent terminal rollouts. Freeze a test split by team ID, then keep all seeds, replay
descendants, and lead permutations of those teams out of development. Include weather, speed
control, offensive and defensive cores, and breakout sets for replacements, pivots and ordinary
turns. Track paired win/draw/loss with uncertainty, reference deviation gains, coverage,
timeout rate and decision latency. Compare changes against the previous release at fixed rollout
counts and within the same time budget.

The first whole-game pilot gave Tactical 165 wins and 155 losses against Greedy on rain
versus sand, and 166 wins and 154 losses on Trick Room versus rain. Both 95% paired
intervals include 50%. The CLI one-rollout re-solving agent went 3–3 against Tactical
on each matchup. Those six-game matchup samples are smoke tests. The CLI agent uses
its own matrix-solver settings, so the matches do not measure the web UI's latency.

The rain–sand opening has 118 × 178 action pairs. A 32-rollout reference hit the
300-second evaluation timeout. An eight-rollout reference completed, and both one- and
two-rollout candidates covered the full matrix within the 30-second limit on seeds 11
and 29. Wall time was 7.5–9.5 seconds with one rollout per pair and 14.1–14.2 seconds
with two. The independent gap intervals were too wide to establish a quality gain from
doubling the sample count. These opening results favor measuring targeted refinement
before doubling work across the entire matrix.

The replacement pilot compares one and 128 rollout samples per action pair using the same three
candidate seeds and an independent 4,096-rollout reference per pair. It repeats the audit with
greedy and tactical continuation. Both fixtures have two legal choices and a waiting opponent.
The knockout fixture has a weakened lead to reliably exercise the replacement state. The pivot
fixture begins with Volt Switch and pauses with moves still queued.

- On the pivot, the greedy reference estimated Clefable at **95.8%** utility and Charizard at
  **79.5%**. Tactical continuation estimated **96.9%** and **80.5%**, respectively.
- At seed 1, a single rollout gave both pivot options a win. The solver returned a 50/50 mix
  with 100% estimated utility for each. At audit seeds 29 and 47, one rollout picked Charizard
  and gave up roughly 16 percentage points on the independent reference.
- With 128 rollouts, all three audit seeds picked Clefable. The two fixtures took roughly
  0.13–0.16 seconds per measured solve in the greedy-reference run. The pivot gap's conservative
  upper bound was still about 6.1 percentage points under the greedy reference.
- On the knockout, all tested sample counts and seeds picked the same option as both references.

```sh
d=benchmarks/decision-evaluation
python3 scripts/evaluate_strategy.py --profile deep --samples 1 --compare-samples 128 \
  --reference-samples 4096 --threads 1 --candidate-config "$d/web-config.json" \
  --fixture "$d/fixtures/knockout.json" --fixture "$d/fixtures/pivot.json" \
  --output .cache/replacement-rerun.json
target/release/vgc-gto-solver match "$d/fixtures/rain-sand.json" \
  --a tactical --b greedy --pairs 160 --seed 6127
```

Prioritize extra rollouts at low-branching decisions first. Coverage remains the first objective
on large openings. Evaluate adaptive refinement for plausible best responses after full coverage,
scoring every legal deviation on the independent reference. If a ranking depends on the frozen
follow-up policy, test improvements to that policy under paired whole-game play before expanding
the search. Both current rollout heuristics give switches zero features, so pure replacement
choices in later turns are sampled uniformly. A concrete next comparison is a replacement-aware
continuation policy scored against Greedy and Tactical on these frozen rosters. Whole-game
optimality needs a different validation target.

### Knockout decisions reached on published teams

`cargo run --locked --release --example collect_replacements -- OPENING --seed 849561204
--seed 275451887` collects the first uncontested knockout with at least two legal choices
and an empty engine queue in each Greedy–Tactical assignment. It confirms that the saved
replay reproduces the native battle state and next RNG draw. Eight matched game scans
on rain–sand and Gengar–snow yielded five unique replay positions after deduplication,
with zero caps. These states came from simulated play on published teams.

The deployed revision `710f089` solved each position at 128 rollouts per action with
seeds 11, 29 and 47. Independent references used 4,096 rollouts per action and seeds
785215400 (Greedy) and 785215401 (Tactical). The reports retain terminal counts and
simultaneous bounds in Player 1's perspective. The table shows the choosing side's
utility, which includes half credit for a draw.

| Position | Legal alternatives | Greedy reference | Tactical reference |
| --- | --- | ---: | ---: |
| Snow, opening seed 275451887 | Mimikyu / Mudsdale | 53.64% / 1.71% | 54.47% / 1.42% |
| Snow, opening seed 849561204, two distinct replays | Mimikyu / Mudsdale | 9.72% / 0.85–0.90% | 8.03% / 1.20% |
| Rain, opening seed 275451887 | Rillaboom left / Scizor left | 1.78% / 1.76% | 6.32% / 6.01% |
| Rain, opening seed 849561204 | Rillaboom left / Scizor left | 2.37% / 2.25% | 7.89% / 7.42% |

Both references clearly separated Mimikyu and Mudsdale at seed 275451887. Intervals
overlapped for the other positions. The 128-sample solution gave Mimikyu at least 98.6%
on every Snow seed. The rain cases led to both pure and even strategies across seeds.
All 81,920 reference rollouts resolved, and 128-sample solves took 111–187 ms with one
thread. These audits estimate the effect of the replacement under the tested follow-up
policies. [Replay fixtures and audit reports](../benchmarks/decision-evaluation/published-replacements/)

The follow-up compared static replacement scoring with entry plus one turn from each
replay, using the same frozen executable and 4,096 side-swapped pairs per position
against Tactical at seed 981650318. No draws or caps occurred in the 40,960 games per arm.

| Position | Static wins | Entry-plus-turn wins | Utility change (simultaneous 95% interval) |
| --- | ---: | ---: | ---: |
| Snow, seed 275451887 | 5,195 | 5,118 | −0.94 pp (−6.03 to +4.15) |
| Snow, seed 849561204, Greedy initially on Gengar | 4,268 | 4,268 | 0.00 pp (−5.09 to +5.09) |
| Snow, seed 849561204, Tactical initially on Gengar | 4,267 | 4,267 | 0.00 pp (−5.09 to +5.09) |
| Rain, seed 275451887 | 3,822 | 4,042 | +2.69 pp (−2.40 to +7.77) |
| Rain, seed 849561204 | 3,684 | 4,082 | +4.86 pp (−0.23 to +9.94) |

Entry plus turn took 1.49–1.75× as long. Its largest gains came when it played sand,
which was waiting for rain's opening replacement. A follow-up will record the first
chosen replacement and score it on the independent reference matrices. The candidate
stays experimental. [Paired match outcomes](../benchmarks/decision-evaluation/published-replacements/entry-turn-pairs.json.gz)

`evaluate_matches.py --record-opening-replacements` records the unilateral opening
choice by seed and assignment. The benchmark captures the action from the same RNG
stream and call that actually plays the game. The traced run reproduced all 81,920
terminal outcomes from the archived comparison. Static scoring took 2.75–3.73 seconds
per replay and entry plus turn took 4.88–5.84 seconds, with zero censored games.

On Snow seed 275451887, static scoring always chose Mimikyu. Entry plus turn chose
Mudsdale in 150 of 4,096 games when it played Snow. Independent scoring of the recorded
mixes gave an opening utility change of −1.90 points on Greedy (simultaneous 95%
interval −2.07 to −1.69) and −1.94 on Tactical (−2.10 to −1.73). The two other Snow
positions had identical choices. On Rain, the policies chose different slot assignments
in 1,935 and 1,922 seed pairs, but the mixes' reference utility differences were within
0.01 points and the intervals included zero.

`scripts/audit_opening_replacements.py --matches TRACE --reference GREEDY --reference
TACTICAL --output AUDIT` checks fixture hashes and legal action alignment. It scores
the seeded opening frequencies from the choosing player's perspective. Its intervals
cover fixed-count reference sampling error across all audited cells, conditional on
those frequencies. [Opening traces and independent scores](../benchmarks/decision-evaluation/published-replacements/)

### Static-tie entry trial

`replacement-tie-turn` uses static scoring for a unique best action. When several actions
tie for the highest static score, it uses entry plus one turn among those actions. The
opening traces matched static scoring across all three Snow replays and unrestricted entry
plus turn across both Rain replays, seed for seed. Against static scoring, the Rain opening
utility estimates remained within 0.01 points on both references.

The whole-game comparisons used the frozen `b77636e` incumbents, Tactical, seed 1389371853,
and 16,384 side-swapped pairs per fixture. Both comparisons completed 98,304 games per arm
without draws or caps.

| Published opening | Utility change vs static (simultaneous 95% interval) | Utility change vs unrestricted entry plus turn (simultaneous 95% interval) |
| --- | ---: | ---: |
| Rain–sand | −0.04 pp (−2.46 to +2.38) | −2.88 pp (−5.30 to −0.46) |
| Gengar–snow | +0.003 pp (−2.41 to +2.42) | −1.46 pp (−3.88 to +0.96) |
| Trick Room–rain | −0.003 pp (−2.42 to +2.41) | −1.21 pp (−3.62 to +1.21) |

The candidate ran 11–18% faster than unrestricted entry plus turn and 12–34% slower than
static scoring in these measurements. Restricting simulation to static ties restored the
best observed Snow opening and gave up the whole-game gain on rain–sand. It stays
experimental. [Paired games, opening traces and scores](../benchmarks/decision-evaluation/replacement-tie-turn/)

### Sand single-slot replacements

`collect_replacements --player 2 --single-slot` filters for the Sand team on the
published rain–sand fixture. Every accepted choice must fill the same single active
slot, with at least two engine-legal alternatives and no pending opponent choice.
Across both policy assignments and seeds 1389371854–1389371869, 23 games reached a
qualifying position and nine ended first. There were no caps and 12 distinct replays.

The `1ebd4cb` research CLI compared static scoring with entry plus turn from these
replays against Tactical, with 4,096 side-swapped pairs per fixture and seed 981650319.
Static scoring always chose Armarouge on the Sand assignment. Entry plus turn switched
to Salamence on 1,129–3,682 of 4,096 Sand starts per replay. Three whole-game intervals
excluded zero, all favoring entry plus turn. The two biggest changes were +27.51 points
(simultaneous 95% interval +22.02 to +33.01) and +42.91 (+37.42 to +48.40).

The independent Greedy and Tactical references each used 4,096 terminal rollouts per
action. Their simultaneous bounds both favored entry plus turn's recorded opening
mix on four replays. On the strongest replay, the Greedy model estimated Salamence
at 100.00% and Armarouge at 63.94%. The Tactical model estimated 99.98% and 1.90%.
All 196,608 reference rollouts and 196,608 played games resolved. Static run times
ranged from 0.60 to 1.93 seconds per replay and entry plus turn from 1.12 to 3.03.
The data isolates decisions with this Sand roster after an eligible knockout against
Rain. The results need a different matchup to assess generalization.
[Frozen replays, terminal references and paired games](../benchmarks/decision-evaluation/sand-knockouts/)

### Gengar–sand matchup check

The check paired the frozen Gengar team from Gengar–snow with the frozen Sand team
from rain–sand, keeping both published sets and lead orders. The same single-slot
filter found two distinct replays in 32 policy-assignment scans at seeds
1389371870–1389371885. The other 30 games ended first, and no scan was capped.

Entry plus turn gained 0.37 and 0.00 whole-game points versus static scoring from the
two replays. Both simultaneous intervals included zero. In replay 1389371874 the
opening choice mix scored +5.32 points (95% interval +1.25 to +9.39) on the Greedy
reference and +0.04 (−4.03 to +4.11) on Tactical. Both alternatives resolved favorably
in every terminal reference rollout on replay 1389371882. The independent references
used 4,096 rollouts per action and retained all 32,768 terminal outcomes.

At the full opening, 16,384 side-swapped pairs against Tactical gave +0.53 points
(95% interval −1.59 to +2.66) versus static scoring. Elapsed times were 17.27 and
21.67 seconds for static and entry plus turn. All 98,304 comparison games resolved.
The strong effect observed for some Rain–sand replays had weaker support in this
matchup. [Roster provenance, frozen positions and comparisons](../benchmarks/decision-evaluation/gengar-sand-holdout/)

### Entry plus turn against Greedy

A direct comparison against the Greedy continuation agent used `1ebd4cb`, seed
1389371891 and 16,384 side-swapped pairs per opening and opponent. Utility changes
are listed with simultaneous 95% Hoeffding intervals. All 524,288 games resolved
without draws, and elapsed time rose 24–59% for entry plus turn.

| Opening | Against Greedy | Against Tactical |
| --- | ---: | ---: |
| Rain–sand | +0.20 pp (−2.46 to +2.85) | +0.53 pp (−2.13 to +3.18) |
| Gengar–snow | +4.42 pp (+1.77 to +7.07) | +4.68 pp (+2.02 to +7.33) |
| Trick Room–rain | +0.23 pp (−2.42 to +2.88) | +0.75 pp (−1.90 to +3.41) |
| Gengar–sand | −0.29 pp (−2.94 to +2.37) | −0.51 pp (−3.17 to +2.14) |

The Gengar–snow advantage repeated across both opponents. The other opening effects
remain uncertain, and the runtime cost matters for bounded solves. Entry plus turn
stays experimental. [Matched outcomes and runtime](../benchmarks/decision-evaluation/replacement-vs-greedy/)

### Variance-sensitive paired intervals

`scripts/audit_paired_intervals.py --matches REPORT --output AUDIT` recomputes the
archived Hoeffding bounds and adds an empirical Bernstein interval. Each observation is
the average of the two side-swapped utility differences for one seed. For censored
games the tool applies one-sided bounds to the per-seed lower and upper differences and
leaves the point change unresolved. Both tails use a Bonferroni adjustment across the
fixed comparisons in the report. The `[−1, 1]` range doubles the range term from the
published `[0, 1]` bound. [Maurer and Pontil, theorem 4](https://arxiv.org/abs/0907.3740)

Use `--outcome-change-bound` for a complementary exact bound when game
outcomes rarely differ. Mark a seed pair if either assignment differs
between arms or contains a censored game. A paired utility change has
absolute magnitude at most one, and it is zero on all unmarked pairs.
The one-sided Clopper–Pearson upper rate therefore also bounds absolute
mean utility change, with Bonferroni coverage across the archived cases.
Treat each side-swapped seed as one observation. This bound describes the
fixed opening and opponent per case, assuming independent seed pairs.
[Worked example](../benchmarks/decision-evaluation/psychic-terrain/tiebreak.md#outcome-change-bound)

The eight archived direct comparisons had intervals 71–86% narrower under the
variance-sensitive method. A retrospective reading gave +0.53 points on rain–sand
against Tactical (+0.07 to +0.99) and +0.75 points on Trick Room–rain against Tactical
(+0.34 to +1.17). The archived Hoeffding analysis remains the primary result from that
run. The two small effects are next tested with fresh seeds and the variance-sensitive
method chosen before the results. [Interval audit](../benchmarks/decision-evaluation/replacement-vs-greedy/variance-audit.json)

The first confirmation seed (1389371892) reproduced the complete archived pair
outcomes in permuted order. The independent batch used seed 16032759598261331037 with
16,384 side-swapped pairs per fixture against Tactical. All 131,072 games resolved.

| Opening | Utility change | Predeclared empirical Bernstein interval | Hoeffding interval |
| --- | ---: | ---: | ---: |
| Rain–sand | +0.66 pp | +0.28 to +1.04 | −1.65 to +2.97 |
| Trick Room–rain | +0.74 pp | +0.39 to +1.10 | −1.57 to +3.06 |

Both intervals in each method are simultaneous at 95%. Rain–sand elapsed time was
16.73 versus 26.94 seconds, and Trick Room–rain was 18.39 versus 27.09 seconds,
Greedy versus entry plus turn. The smaller gains repeated under the predeclared method
and carry a substantial runtime cost. [Independent outcomes and seed-overlap evidence](../benchmarks/decision-evaluation/tactical-replacement-confirmation/)

### Independent Gengar–snow confirmation

The disjoint seed 6324738598970211076 used 16,384 pairs per opponent. Against Greedy,
entry plus turn gained 4.61 points (simultaneous 95% Hoeffding interval +2.30 to +6.92).
Against Tactical it gained 4.90 points (+2.59 to +7.21). All 131,072 games resolved.
The candidate ran 32.93 versus 24.10 seconds against Greedy and 34.58 versus 24.72
against Tactical. The advantage repeated on this matchup, with a substantial runtime
cost and a need for further validation on other openings.
[Raw pairs and both interval methods](../benchmarks/decision-evaluation/gengar-snow-confirmation/)

### Terminal verification on disagreements

`replacement-confirmed-turn` compares static and entry-plus-turn recommendations only
when they disagree on an uncontested replacement. It plays both alternatives under
two Greedy and two Tactical terminal trials, sharing battle seeds across alternatives
and keeping simulation RNG separate from the benchmark game. It keeps the static
choice on a score tie or if a verification rollout is capped. Other decisions retain
the existing fallback. The frozen three-replay comparison used Tactical, 8,192 pairs
and disjoint seed 10863910306725281011.

| Replay | Opening utility change, Greedy reference | Opening utility change, Tactical reference | Whole-game change vs entry plus turn | Elapsed seconds |
| --- | ---: | ---: | ---: | ---: |
| Snow 275451887 | +2.03 pp (+1.81 to +2.20) | +2.07 pp (+1.86 to +2.23) | +1.05 pp | 11.78 → 12.47 |
| Rain–sand 1389371860 | −0.004 pp (−0.005 to −0.004) | −0.012 pp (−0.012 to −0.011) | −0.006 pp | 5.04 → 16.86 |
| Gengar–sand 1389371874 | −3.68 pp (−6.59 to −0.77) | −0.03 pp (−2.94 to +2.89) | −0.13 pp | 5.76 → 18.60 |

Opening intervals cover the archived terminal samples and condition on the recorded
choice mixes. All whole-game Hoeffding intervals included zero. The supplementary
empirical Bernstein interval excluded zero only on Snow (+0.47 to +1.63). All 98,304
match games and 114,296 internal verification rollouts resolved. The Snow correction
and the held-out opening regression motivate testing the tie rule before full-opening
comparisons. [Frozen games and terminal audits](../benchmarks/decision-evaluation/replacement-confirmed-turn/)

The tie-only follow-up, `replacement-veto-turn`, used the same opponent, pair seeds
and four terminal trials per action. It retained entry plus turn on tied samples and
used the prior fallback for caps. The held-out Gengar–sand opening improved 2.81
points over strict confirmation on the Greedy reference (95% interval +0.59 to +5.04).
The Tactical opening change was +0.02 (−2.21 to +2.25). Snow gave up about 0.08 points
under both references and still kept 307 of the 320 changes made by strict confirmation.
Rain–sand returned to the original opening choices exactly.

Whole-game differences versus strict confirmation were −0.04, +0.006 and +0.18
points across Snow, Rain–sand and Gengar–sand. All simultaneous Hoeffding and empirical
Bernstein intervals included zero. Each arm resolved all 49,152 games. Strict
confirmation used 114,296 verification rollouts and veto-only used 112,432, without
caps. Elapsed times were 12.66 → 12.73 seconds on Snow, 18.58 → 17.93 on Rain–sand
and 18.53 → 18.85 on Gengar–sand. Both variants stay experimental.
[Matched ties, runtime and raw outcomes](../benchmarks/decision-evaluation/replacement-veto-turn/)

### Two-trial terminal veto

`replacement-veto-turn-short` retains the first Greedy and first Tactical trial from
the four-trial schedule. It uses the same cap fallback and keeps the one-turn choice
on a tie. The replay check used the same seed, opponent and 8,192 pairs per fixture,
with both arms on the same `0a3334c` rollout code.

| Replay | Four-trial seconds | Two-trial seconds | Whole-game utility change |
| --- | ---: | ---: | ---: |
| Snow 275451887 | 12.32 | 11.90 | −0.14 pp |
| Rain–sand 1389371860 | 16.11 | 10.55 | 0.00 pp |
| Gengar–sand 1389371874 | 16.71 | 11.72 | +0.02 pp |

All simultaneous whole-game intervals included zero. On Snow, weaker choices rose
from 13 to 59 out of 8,192 and opening utility fell 0.29–0.30 points under the two
independent references. Rain–sand matched the opening choices seed for seed. The
Gengar–sand opening Greedy reference gained 0.33 points (+0.07 to +0.59), while the
Tactical opening interval included zero. All 98,304 games resolved. The arms used
112,432 and 56,140 verification rollouts respectively, without caps. The replay
results justify testing complete openings. Both variants remain experimental.
[Paired games and independent opening scores](../benchmarks/decision-evaluation/replacement-veto-turn-short/)

The full-opening comparison used 16,384 disjoint pairs per fixture against Tactical
with seed 12375217380293691764. Both agents ran on the same executable. The primary
intervals use the predeclared empirical Bernstein method and are simultaneous at 95%.

| Opening | Utility change vs unrestricted entry plus turn | Elapsed seconds |
| --- | ---: | ---: |
| Rain–sand | +0.01 pp (−0.18 to +0.20) | 24.53 → 46.33 |
| Gengar–snow | +0.22 pp (−0.08 to +0.52) | 30.38 → 36.19 |
| Gengar–sand | −0.02 pp (−0.22 to +0.17) | 21.74 → 24.88 |

The predeclared and secondary Hoeffding intervals included zero in every case. All
196,608 games and 78,828 internal verification rollouts resolved. This experiment
showed higher runtime without a resolved whole-game gain. The veto stays experimental.
[Disjoint paired games and interval audit](../benchmarks/decision-evaluation/replacement-short-openings/)

### Voluntary switches for a weakened lead

`voluntary-terminal-switch` starts with Greedy's joint action. When a lead at half
HP or below is assigned a move, the benchmark agent considers a legal switch to
a healthier reserve while keeping the partner's action. It scores the incumbent
and candidates on one terminal sample each under Greedy and Tactical. A policy's
hypothetical reply and battle seed are matched across actions. The agent requires
a strict gain and keeps the incumbent if any probe hits the 64-turn cap.

Each arm played both team assignments at the same seeds. The 4,096-pair pilot and
8,192-pair confirmation used disjoint batches and frozen opponents. The table uses
the predeclared simultaneous empirical Bernstein intervals from confirmation.

| Opening | Opponent | Utility change and 95% interval | Baseline → candidate elapsed |
| --- | --- | ---: | ---: |
| Rain–sand | Greedy | +0.52 pp (−0.05 to +1.09) | 5.01 → 9.94 s |
| Rain–sand | Tactical | +1.42 pp (+0.73 to +2.10) | 5.54 → 10.85 s |
| Gengar–snow | Greedy | +8.06 pp (+6.79 to +9.34) | 7.28 → 39.81 s |
| Gengar–snow | Tactical | +7.07 pp (+5.79 to +8.36) | 7.86 → 37.39 s |
| Gengar–sand holdout | Greedy | +0.01 pp (−0.59 to +0.61) | 5.01 → 13.76 s |
| Gengar–sand holdout | Tactical | −0.13 pp (−0.75 to +0.49) | 5.20 → 14.15 s |

All 294,912 games and 739,480 probes resolved. Both Hoeffding intervals also
excluded zero for Gengar–snow in both batches. The tested gain is matchup-dependent
and required substantial additional work. Keep the policy experimental.

The independent decision audit removed the last joint action from each archived
knockout replay. Two source replays produced the same Snow position and deciding
side, leaving six distinct positions. The 49,152 paired reference samples used
fresh replies and battle seeds, with a 256-turn cap. The policy never selected a
switch in the archived Rain or Snow positions. On the two held-out Sand positions,
the Tactical reference estimated a loss of 1.54 points (−3.07 to −0.01) and 3.17
points (−5.20 to −1.15). Both Greedy intervals included zero. All reference
rollouts resolved. An audit of actual switch overrides can measure decisions
outside this before-knockout slice.
[Protocol, candidate patches and raw evidence](../benchmarks/decision-evaluation/voluntary-terminal-switch/)

### Independent audits of selected switch overrides

For each published roster and side against Tactical, the collector used a frozen
list of 16 seeds and saved the first eligible decision at which the policy
changed Greedy's action. Four of six roster and side slots yielded a decision
across 58 games. Each replay reproduced the decision state and next battle RNG draw.
The two frozen joint actions then faced fresh matched replies and battle seeds,
with 4,096 paired terminal samples per case and reference policy.

| Opening | Switch | Greedy utility delta and 95% interval | Tactical utility delta and 95% interval |
| --- | --- | ---: | ---: |
| Rain–sand | Mega Tyranitar → Salamence | +10.16 pp (+7.72 to +12.59) | +40.75 pp (+37.21 to +44.28) |
| Gengar–snow | Scrafty → Dragonite | −4.66 pp (−8.58 to −0.74) | −15.89 pp (−19.61 to −12.18) |
| Gengar–snow | Incineroar → Mimikyu | +77.88 pp (+74.63 to +81.14) | +79.10 pp (+75.91 to +82.29) |
| Gengar–sand holdout | Excadrill → Armarouge | +17.63 pp (+14.68 to +20.58) | +25.71 pp (+22.32 to +29.09) |

All 65,536 reference rollouts resolved. The intervals are simultaneous empirical
Bernstein intervals for these selected decisions. The audited gains and losses
show that two favorable probe draws can support an override whose utility is
lower under independent terminal play. The four decisions cannot estimate the
frequency of that error across a matchup.
[Replay positions, audit implementation and outcomes](../benchmarks/decision-evaluation/voluntary-switch-overrides/)

### Skip switch probes when the incumbent wins both trials

The incumbent's score already reaches the maximum sampled utility if it wins
both matched trials. The experimental shortcut keeps that action before
evaluating other options. The comparison reused 2,048 side-swapped pairs per
opponent and ran the two builds in both orders on Gengar–snow. All 32,768 game
executions reproduced seed-by-seed outcomes and override counts, with zero
censored games or rollouts.

| Opponent | Original → updated internal rollouts | Median elapsed |
| --- | ---: | ---: |
| Greedy | 36,998 → 22,570 | 9.84 → 6.59 s |
| Tactical | 34,038 → 19,600 | 9.42 → 6.21 s |

The two orders measure runtime repeatability on the same games. The policy's
quality and uncertainty remain those of the voluntary-switch evaluation.
[Both execution orders and candidate patch](../benchmarks/decision-evaluation/voluntary-switch-short-circuit/)

### Confirming voluntary switches with two additional trials

At disjoint seed 10800458271676293913, both arms played 8,192 side-swapped pairs
per roster and opponent. The candidate sampled the incumbent and the proposed
switch under one extra Greedy and one extra Tactical reply and continuation each.
The original proposal needed a strict cumulative utility lead over all four
matched trials. A cap kept the incumbent.

| Opening | Opponent | Utility delta and simultaneous 95% interval | Baseline → candidate elapsed |
| --- | --- | ---: | ---: |
| Rain–sand | Greedy | −0.02 pp (−0.42 to +0.37) | 8.34 → 8.65 s |
| Rain–sand | Tactical | −0.02 pp (−0.42 to +0.38) | 8.26 → 9.86 s |
| Gengar–snow | Greedy | +0.33 pp (−0.40 to +1.06) | 27.25 → 32.90 s |
| Gengar–snow | Tactical | +0.30 pp (−0.39 to +0.99) | 25.91 → 31.15 s |
| Gengar–sand holdout | Greedy | +0.04 pp (−0.43 to +0.52) | 9.95 → 11.00 s |
| Gengar–sand holdout | Tactical | +0.14 pp (−0.36 to +0.64) | 9.81 → 11.97 s |

All 196,608 games resolved. Confirmation declined 1,772 of 13,276 proposals,
used 53,104 additional verification rollouts and incurred zero caps. Total
internal rollouts were 286,014 and 336,060 across the two arms. The paired
empirical Bernstein intervals support keeping this higher-cost rule experimental.

The four originally captured switch decisions all reproduced and passed the
confirmation rule. In a fresh equal-work audit of the fixed actions, each action
received 8,192 matched samples per reference. All 131,072 terminal rollouts
resolved. Three switches had positive intervals under both references, while
Scrafty → Dragonite had negative intervals under both. Its Tactical effect was
−15.00 points (−17.47 to −12.53). The affected-position audit measures only
the saved interventions.
[Frozen inputs, paired outcomes and terminal audits](../benchmarks/decision-evaluation/voluntary-switch-confirmation/)

### Reusing scoring allocations across matrix rollouts

The candidate reused scoring scratch within each Rayon task. Both arms resolved
all 1,189,848 rollouts and matched every non-timing output. Three alternating
pairs per setting produced the following median payoff-estimation times.

| Fixture | Threads | Baseline → candidate |
| --- | ---: | ---: |
| Rain–sand, one Greedy sample per cell | 1 | 7.62 → 8.03 s |
| Gengar–snow, one Greedy sample per cell | 1 | 31.22 → 31.61 s |
| Knockout, 128 Greedy samples per cell | 1 | 81.72 → 82.46 ms |
| Doubles, eight Tactical samples per cell | 1 | 4.56 → 4.36 s |
| Gengar–snow, one Greedy sample per cell, fresh seed 9526603 | 2 | 19.16 → 20.96 s |

Timing ranges overlapped across the arms on all settings. The large opening
showed no repeatable saving. Keep the candidate experimental.
[Raw timings, output hashes and source](../benchmarks/decision-evaluation/matrix-rollout-scratch/)

### Reusing first-slot features for consecutive actions

The candidate reused the last feature calculation for the first active slot
within a decision. Action order, tie-break draws and all 1,189,848 fixed-work
rollout outcomes matched the deployed baseline.

| Fixture | Threads | Baseline → candidate median payoff estimation |
| --- | ---: | ---: |
| Rain–sand, Greedy | 1 | 7.76 → 8.59 s |
| Gengar–snow, Greedy | 1 | 31.22 → 31.26 s |
| Knockout, Greedy | 1 | 79.01 → 73.10 ms |
| Doubles, Tactical | 1 | 4.33 → 5.10 s |
| Gengar–snow, Greedy, fresh seed 9584147 | 2 | 20.80 → 20.40 s |

Every timing range overlapped. The larger medians on Rain–sand and Tactical
doubles and the small large-opening difference support keeping this experimental.
[Fixed-work hashes, timing samples and source](../benchmarks/decision-evaluation/first-slot-features/)

### Direct serialization of solve events

The HTTP server serializes typed progress, error and result events directly
into the server-sent event record. The release benchmark compared them with
the previous JSON value and formatting path. The escaped error and progress
records matched byte for byte, as did both complete result events.

| Complete result at seed 1 | Resolved action pairs | Event bytes | Median encoding, old → direct |
| --- | ---: | ---: | ---: |
| Rain–sand | 21,004 | 4,549,417 | 74.01 → 6.46 ms |
| Gengar–snow | 65,484 | 14,140,861 | 236.37 → 25.82 ms |

The timing includes allocation and encoding on the same frozen result. All
24 alternating pairs favored direct encoding, and the ranges did not overlap.
Both sampled matrices completed without censoring. This experiment isolates
serialization, whose wall time is additional to matrix estimation and transport.
Apply the archived benchmark patch at `f89621c` and run the ignored release
test `web::encoding_benchmark::measure_encoding` to reproduce it.
[Timing pairs and benchmark patch](../benchmarks/decision-evaluation/solve-stream-encoding/)

### Damage probes on the private rollout battle

The candidate uses Ninjask's restoring damage queries on the rollout's private
battle. The read-only policy entry point still makes a copy when it needs to
score an action. Both policies finish choosing before either action is
submitted. The focused test matched battle state, RNG draws and log length.

| Fixed-work fixture at one thread | Baseline → candidate median |
| --- | ---: |
| Rain–sand, one Greedy sample per cell | 8.27 → 7.82 s |
| Gengar–snow, one Greedy sample per cell | 31.23 → 29.42 s |
| Knockout, 128 Greedy samples per cell | 71.85 → 79.95 ms |
| Doubles, eight Tactical samples per cell | 4.23 → 4.40 s |

Each setting used two alternating pairs. All 531,296 rollouts resolved and
all non-timing results matched.
[Pilot results, source and fixtures](../benchmarks/decision-evaluation/in-place-rollout-damage/)

The confirmation froze the same two executable hashes and fixtures. Gengar–snow
used fresh seed 9627379 and two threads. The knockout and short Tactical checks
used seed 9627381 and one thread. The longer Tactical check used seed 12390759
and one thread.

| Fixed-work fixture | Paired runs | Baseline sampling median (range) | Candidate sampling median (range) |
| --- | ---: | ---: | ---: |
| Gengar–snow, one Greedy sample per cell | 3 | 16.91 s (16.88–17.02) | 15.55 s (14.87–16.29) |
| Knockout, 128 Greedy samples per cell | 3 | 74.70 ms (74.62–75.05) | 71.48 ms (70.17–75.77) |
| Doubles, eight Tactical samples per cell | 3 | 4.12 s (4.04–4.14) | 4.33 s (3.67–4.55) |
| Doubles, 16 Tactical samples per cell | 4 | 7.91 s (7.68–8.32) | 7.55 s (7.35–7.83) |

All 1,408,200 confirmation rollouts resolved with identical non-timing payloads.
At seed 1 and a 30-second budget, the two one-thread pairs covered 64,671 →
65,484 and 58,628 → 61,628 of 65,484 actions. The first candidate run returned
a solution. At two threads each arm completed both runs with the same result
hash, and the wall-time advantage changed direction with order. These timed
checks had zero censored rollouts. The evidence supports the large-opening
fixed-work improvement and leaves the two-thread budget effect uncertain.
[Confirmation timings and 30-second comparisons](../benchmarks/decision-evaluation/in-place-rollout-damage/)

## Evidence for a whole-battle equilibrium

Use `target/release/vgc-gto-solver exact-reference examples/two-hit-race.json --decisions 2` to check a tiny game with a known winner. The reference enumerates precise engine chance outcomes, then works backward through simultaneous decisions using lower and upper payoff matrices. It uses the existing matrix solver’s certified response bounds. A horizon, action-pair or chance-path cutoff leaves the affected value in `[0, 1]`. The report distinguishes those cutoffs and publishes a game-value interval. One decision in the two-hit fixture can only give `[0, 1]`. Two decisions resolve the battle in favor of the faster Pokémon.

This evaluates optimal game value for small full-information positions. A further step is to measure both players’ whole-battle best responses to a saved candidate policy, allowing a deviation at any reachable decision. Wins against a set of opponents, root gaps and game-value intervals are different measures. A whole-battle equilibrium claim requires a whole-battle deviation bound, including the alternatives that search left unexplored.

## Matched-agent evaluation

`scripts/evaluate_matches.py` compares a candidate and baseline against the same opponents,
positions, side assignments and seeds. It checkpoints each arm and records the solver and fixture
hashes, individual game utilities and runtime. The paired difference interval uses the two
assignments from each seed as one observation. Intervals cover all comparisons within a report
at 95% simultaneous confidence. Pass `--baseline-binary` to compare a frozen executable with
the candidate, including two revisions of the same agent. The report records both executable
hashes. `utility_change_by_team` gives a descriptive split in fixture team order. A capped game contributes bounds of zero to one, so censoring
widens the interval and suppresses the point estimate of the change.

For independent replications, pass `--independent-of REPORT` for every prior batch to
exclude. Each native match pair uses a bijective mix of `seed XOR pair_index`. Two
nearby seed values can therefore enumerate the same pair seeds in a different order.
The evaluator checks actual overlap, including non-power-of-two batches, and records
the verified report hashes. The native scheme remains available for exact archived
reproduction.

```sh
d=benchmarks/decision-evaluation
mkdir -p .cache
python3 scripts/evaluate_matches.py --candidate replacement-lookahead \
  --opponent greedy --opponent tactical --pairs 768 --seed 6313504 \
  --fixture "$d/fixtures/rain-sand.json" --fixture "$d/fixtures/trick-room-rain.json" \
  --output .cache/replacement-lookahead-rerun.json
```

The experimental agent uses Greedy in normal play and evaluates alternative forced replacements
with four terminal rollouts per action. It reuses the same battle seeds and sampled opposing
choices across alternatives. All trial continuations are Greedy. If a trial reaches the cap,
the agent uses the Greedy replacement choice for that decision.

The lookahead trial ran 18,432 games across the pilot and a roster-held-out comparison.
On rain–sand and Trick Room–rain, estimated gains were 0.0–0.8 percentage points against Greedy
and Tactical. On Gengar–snow, gains were 4.2 and 4.8 points. Every simultaneous interval within
its report included zero. Match wall time for lookahead was about 4.7–5.6× the baseline on the
shared runner. The candidate remains a benchmark agent. [Raw paired reports](../benchmarks/decision-evaluation/lookahead/) ·
[Alex Soto’s MC102](https://pokepast.es/60458cc1a20c2440) ·
[Hijito Kihara’s MC126](https://pokepast.es/fb6e8f3c9d655db6)

## Static replacement matchup trial

`replacement-matchup` scores legal forced-replacement actions using each incoming Pokémon’s
best move with PP against each active foe, minus the foe’s best move against that reserve.
The score uses base power, STAB and type effectiveness, including type immunities. It skips
simulation and omits entry effects, queued moves, accuracy, stats and ability immunities.
Normal decisions and revival requests use Greedy. Whole-game scoring uses terminal utility.

The experiment reused the two pilot rosters, the Gengar–snow matchup, both opponents and
the 768 paired seeds per case from the lookahead run. Greedy baseline outcomes matched the
earlier per-game records. Across 18,432 games, changes versus Greedy’s utility against the same
opponent ranged from −2.0 to +2.8 percentage points. All simultaneous 95% intervals included
zero, and no games were censored. Wall time was within 4% of Greedy in all six comparisons.

A direct rerun on Gengar–snow compared both replacement agents in the same environment.
Static scoring ran 5.4–5.6× as fast as the four-rollout agent. Estimated utility was about
2.0–2.1 points lower against the same opponents, with intervals spanning roughly −12.8 to
+8.7 points. These are the same paired seeds as the other Gengar–snow tests. The static
scorer stays experimental. Next, limit the comparison to uncontested replacements and rank
one engine-resolved entry per option to test whether modeling entry effects improves decisions
at low cost. [Paired outcome reports](../benchmarks/decision-evaluation/matchup/)

## Engine-resolved replacement trial

`replacement-entry-turn` simulates the entry and one Greedy joint turn per legal choice
using common seeds across branches. It ranks terminal outcomes first and uses both teams'
remaining HP fractions as a heuristic at the one-turn horizon. It uses static scoring when
the other player must also choose, moves remain queued, or the request includes revival.
Normal decisions use Greedy. Benchmark utilities still come from finished games.

The initial run used the same opponents, fixture hashes and seeds as the static matchup
trial. Across 18,432 games, estimated changes relative to static scoring were +0.1 to +2.5
percentage points, and every simultaneous interval included zero. The entry scorer ran
on about 1,200–1,600 decisions per comparison. Wall time was 1.23–1.51× static scoring,
and no games were censored.

Two follow-up comparisons each used 16,384 fresh pairs against Tactical. On rain–sand,
utility increased by **2.90 points** (95% interval **+0.78 to +5.02**), with wall time rising
from 18.6 to 26.8 seconds. The descriptive change was +0.21 points when the agent played rain
and +5.59 when it played sand. On Gengar–snow, the gain was **1.52 points** (95% interval
**−0.60 to +3.64**), with wall time rising from 25.7 to 32.3 seconds. The descriptive split
was +3.53 points for Gengar and −0.49 for snow. Neither run had censored games. The candidate
remains experimental while the strength and runtime trade-off is tested on other rosters.
[Paired reports](../benchmarks/decision-evaluation/entry-turn/)

### Entry-only ablation

`replacement-entry-only` uses the same eligible positions and seeded entry simulation.
It ranks immediate terminal outcomes and remaining HP, and uses static scoring on a tie.
Field effects that leave both measurements unchanged can still matter on the next turn.
A regression fixture with Stealth Rock verifies that different entry damage can separate
legal choices.

The baseline executable was built from `73239b7`. Each comparison reused 16,384 paired
side-swapped seeds against Tactical, with seed 593009661 for rain–sand and 1926635268 for
Gengar–snow. In both comparisons, the baseline reproduced the previous entry-plus-turn
pair outcomes and entry-only reproduced the previous static pair outcomes. Entry-only
found zero separations in 33,967 scored rain–sand decisions and 27,096 Gengar–snow
decisions. Both comparisons finished with zero draws and zero censored games.

| Matchup | Entry plus turn W–L | Entry only W–L | Utility change (paired 95% interval) | Baseline → candidate wall time |
| --- | ---: | ---: | ---: | ---: |
| Rain–sand | 16,096–16,672 | 15,146–17,622 | −2.90 pp (−5.02 to −0.78) | 26.45 → 18.06 s |
| Gengar–snow | 18,153–14,615 | 17,655–15,113 | −1.52 pp (−3.64 to +0.60) | 31.74 → 25.69 s |

These runs isolate the cost and measured benefit of simulating the first turn after
entry. Keep both agents experimental. Next, test a fixed-work rollout speedup and require
identical solve payloads at the same seed before considering adoption.
[Paired ablation reports](../benchmarks/decision-evaluation/entry-only/)

### Forced-action runtime

The CLI solver agent now skips matrix estimation if its side has exactly one legal action.
It consumes the same policy RNG draws so the stream for later decisions stays aligned.
The two-hit control has multiple legal targeting strings and kept identical terminal
outcomes. The mixed pivot comparison also had identical outcomes across its four games
and wall times of 24.2 and 24.1 seconds. On a purpose-built spread-move fixture with only
one action per side, the two revisions played 2,048 games each. Solver wall time fell from
2.39 seconds to 11 milliseconds, with identical pair outcomes. These are measurements of
the benchmark agent. [Forced-action and control reports](../benchmarks/decision-evaluation/entry-turn/)

## Fixed-work rollout latency

The Greedy and Tactical continuation policies now score each legal joint action in a
single pass. They cache a slot choice’s features on first use and skip scoring when
there is only one legal action, preserving the tie-break RNG draw and action order.

The frozen baseline was `3496f2a`. With seed 6313504, one thread, and the frozen web
matrix configuration, three sequential pairs alternated baseline and candidate order
on each fixture. All fixed-work solves completed, with zero censored rollouts and
identical result hashes after timing fields were removed.

| Position | Action pairs | Rollouts per pair | Baseline sampling median (range) | Candidate sampling median (range) |
| --- | ---: | ---: | ---: | ---: |
| Rain–sand opening | 21,004 | 1 | 11.47 s (11.43–11.83) | 10.47 s (10.44–10.58) |
| Gengar–snow opening | 65,484 | 1 | 43.81 s (43.06–44.91) | 40.52 s (39.09–46.00) |
| Knockout replacement | 2 | 128 | 114.19 ms (110.57–134.66) | 107.73 ms (106.66–115.45) |

The Tactical knockout control also kept identical results. The side-swapped Greedy
versus Tactical check used seed 123527957 and 4,096 pairs per matchup. Both builds
reproduced every individual game outcome (rain–sand 3,964–4,228 and Gengar–snow
4,152–4,040). The utility change was zero in each matchup, with simultaneous 95%
intervals of ±4.63 points and zero draws or censored games.

At a 30-second budget on one thread, Gengar–snow covered 39,427 of 65,484 cells
(60.2%) on the baseline and 44,001 (67.2%) on the candidate. Neither run covered
the full matrix, so both returned coverage diagnostics. This was one budgeted
pair, so the exact coverage is sensitive to available CPU and scheduling.

Run `scripts/compare_solve_runtime.py` with the two frozen executables, `--seed 6313504`,
`--config benchmarks/decision-evaluation/web-config.json`, and one `--case PATH SAMPLES`
for each fixture. The tool records per-run timing, coverage, censoring and a digest of
the entire result excluding timing. These ranges are descriptive for three local runs.
[Rollout runtime and terminal-outcome reports](../benchmarks/decision-evaluation/policy-runtime/)

### Shared damage probe

For each simulated decision, both policies use one lazily cloned battle for damage
queries. Ninjask restores probe state and RNG after each query. Both policies still
choose from the same pre-submission battle with their own RNG streams. A regression
test compares the chosen actions and subsequent draws with separate probes.

At fixed work against `d83fdf6`, all non-timing output matched on four fixtures and
no rollouts were censored. Three alternating one-thread pairs used seed 6313504 for
Greedy and 6313505 for Tactical.

| Position | Rollouts per action pair | Separate probes median | Shared probe median |
| --- | ---: | ---: | ---: |
| Rain–sand opening | 1 | 10.58 s | 10.51 s |
| Gengar–snow opening | 1 | 40.02 s | 38.61 s |
| Knockout replacement | 128 | 112.93 ms | 103.91 ms |
| Tactical doubles control | 8 | 6.18 s | 6.07 s |

The Gengar–snow timing ranges were 39.89–40.09 seconds and 38.38–39.01 seconds.
The other fixtures had overlapping timing ranges. A fresh two-pair Gengar–snow
confirmation at seed 6313569 reproduced the complete result and reduced the median
from 43.76 to 42.67 seconds. In a single one-thread budgeted pair at that seed, 30
seconds covered 39,953 versus 42,077 of 65,484 action pairs (61.0% versus 64.3%).
Both runs returned coverage diagnostics. The measured gain applies to these runs and
does not establish that the larger opening fits the same deadline on every host.
[Raw timings and result hashes](../benchmarks/decision-evaluation/shared-rollout-probe/)

### Reusing rollout scoring allocations

The two policies share backing allocations for the feature cache and tied action list
within each rollout. Each scoring call clears both containers before use. The damage
probe remains scoped to a single decision. Tests compare against fresh scoring across
multiple decisions and compare the next draws from both policy RNG streams.

All fixed-work outputs except timing matched the `de46b00` baseline on four fixtures,
with zero censored rollouts. Three alternating one-thread pairs used seed 6313504 for
Greedy and seed 6313505 for Tactical.

| Position | Rollouts per action pair | Fresh allocations median | Reused allocations median |
| --- | ---: | ---: | ---: |
| Rain–sand opening | 1 | 11.19 s | 10.79 s |
| Gengar–snow opening | 1 | 41.32 s | 39.75 s |
| Knockout replacement | 128 | 98.14 ms | 103.65 ms |
| Tactical doubles control | 8 | 6.54 s | 6.25 s |

The opening timing ranges were disjoint in this batch. The small knockout ranges
overlapped and its median rose 5.51 ms. A two-pair Gengar–snow confirmation at seed
6313581 reduced the median from 43.85 to 41.27 seconds with overlapping timing ranges
and identical output. At the 30-second, one-thread limit, the two application orders
gave 42,142 → 41,489 and 42,342 → 44,929 covered pairs out of 65,484. All four solves
returned coverage diagnostics. The time-limited coverage effect remains uncertain.
[Fixed-work timing and result hashes](../benchmarks/decision-evaluation/reused-rollout-scratch/)

### Production coverage on Gengar–snow

One default solve request at deployed revision `0a3334c` used two threads and returned
after 28.70 seconds with 31,680 of 65,484 action pairs covered. Native sampling took
27.01 seconds. All completed rollouts resolved, but the incomplete payoff matrix
produced coverage diagnostics and no mixed strategy. The 13.9 MB stream arrived within
30 seconds at the HTTP client. Browser parsing and rendering were outside the measured
time. Host scheduling and request latency can vary.
[Request settings and result](../benchmarks/decision-evaluation/live-large-solve/gengar-snow.json)

### Move scoring allocations

The continuation scorer reads the move target and name from the immutable Pokédex.
It uses the simulator's fixed-capacity active list for targets. Target order, score
arithmetic and RNG draws are unchanged. Three alternating one-thread pairs used
seed 6313504 for Greedy and 6313505 for Tactical.

| Position | Rollouts per action pair | Baseline sampling median | Candidate sampling median |
| --- | ---: | ---: | ---: |
| Rain–sand opening | 1 | 10.25 s | 7.29 s |
| Gengar–snow opening | 1 | 38.18 s | 26.93 s |
| Knockout replacement | 128 | 96.91 ms | 70.12 ms |
| Tactical doubles control | 8 | 6.12 s | 4.15 s |

All non-timing outputs matched baseline `5737d7b` and all rollouts resolved.
The timings had disjoint ranges except for the small knockout. At fresh seed
6313597, two Gengar–snow pairs reduced median sampling time from 39.22 to 26.79
seconds with disjoint timing ranges and identical outputs. These measurements
run each arm to full coverage at fixed work. Production coverage under its own
deadline was measured separately. After deploying `f57524c`, the identical default
Gengar–snow API request sampled 41,929 of 65,484 pairs (64.0%), versus 31,680 (48.4%)
in the earlier production request. Both returned diagnostics within 30 seconds.
A separate 390px browser run rendered diagnostics in 28.63 seconds with 42,238 pairs
covered and zero censored rollouts. The production requests are single observations,
and the app still lacks full coverage on this opening.
[Fixtures, seeds, timings and result hashes](../benchmarks/decision-evaluation/lean-move-features/)
[Production request and phone records](../benchmarks/decision-evaluation/live-large-solve/)

### Feature-cache hashing

This change replaces the standard hash map with FxHashMap for slot
features. The cache keys represent internal legal slot choices and the scorer
accesses entries by key. Relative to `f57524c`, three alternating one-thread
pairs produced these sampling medians.

| Position | Rollouts per action pair | Standard map | FxHashMap |
| --- | ---: | ---: | ---: |
| Rain–sand opening | 1 | 7.41 s | 6.56 s |
| Gengar–snow opening | 1 | 27.61 s | 24.10 s |
| Knockout replacement | 128 | 67.29 ms | 66.95 ms |
| Tactical doubles control | 8 | 3.99 s | 3.55 s |

Rain–sand and the knockout timing ranges overlapped. A two-pair Gengar–snow
confirmation at seed 6313609 reduced the median from 26.31 to 23.65 seconds,
with disjoint timing ranges. All 1,058,880 rollouts resolved and every non-timing
result matched. The release build also passed the Rust, Playwright and pinned
Showdown suites.
[Raw timings, output hashes and candidate patch](../benchmarks/decision-evaluation/rollout-feature-hash/)

At one thread and a 30-second local budget, both arms completed the full Gengar–snow
matrix twice at seed 1. Baseline elapsed times were 27.48 and 27.70 seconds,
compared with 25.08 and 24.54 seconds after the change. All four Nash gaps matched
and no rollouts were censored. After deploying `70b37d5`, the API sampled 43,907 of
65,484 pairs in 28.60 seconds and a separate 390px session rendered diagnostics
with 43,937 pairs in 28.69 seconds. These production runs report observed coverage
and both returned diagnostics without a strategy.
[Local comparison](../benchmarks/decision-evaluation/rollout-feature-hash/one-thread-budget.json) ·
[Production API and phone records](../benchmarks/decision-evaluation/live-large-solve/)

### Status-move damage probes

The candidate skips the pinned calculator for status moves, which produce zero
damage and KO features, and keeps Tactical's move bonuses. Shell Side Arm still
uses the calculator because its move category can change. Compared with `70b37d5`,
all 1,058,880 fixed-work rollouts resolved and every non-timing output matched.

| Position | Baseline sampling median | Candidate sampling median |
| --- | ---: | ---: |
| Rain–sand opening | 6.32 s | 6.33 s |
| Gengar–snow opening | 24.73 s | 23.87 s |
| Knockout replacement | 68.70 ms | 67.39 ms |
| Tactical doubles control | 3.64 s | 3.55 s |

The first three cases had overlapping timing ranges. At fresh seed 6313621,
Gengar–snow shifted from 25.11 to 24.51 seconds, again with overlapping ranges.
The published openings provide inconclusive evidence of a speedup. The candidate
remains experimental.
[Raw timings and candidate patch](../benchmarks/decision-evaluation/status-move-probes/)

### Spread damage batching trial

The candidate used the engine's batch damage calculation for moves with multiple live
targets. The baseline was the deployed solver at `710f089`. Three one-thread pairs per
fixture completed with identical non-timing results and zero censored rollouts. Rain–sand
and Gengar–snow used Greedy and seed 6313504. The Tactical doubles example used seed 6313505.

| Position | Rollouts per pair | Baseline sampling median | Candidate sampling median |
| --- | ---: | ---: | ---: |
| Rain–sand opening | 1 | 10.78 s | 10.75 s |
| Gengar–snow opening | 1 | 40.42 s | 40.34 s |
| Knockout replacement | 128 | 120.29 ms | 106.44 ms |
| Doubles example with Tactical | 8 | 6.41 s | 6.45 s |

Timing ranges overlapped on every fixture. The two published openings changed by less
than 0.4% at the median. The knockout result is based on a two-cell matrix. Keep batching
experimental. [Raw timings and candidate patch](../benchmarks/decision-evaluation/spread-batching.json)

## Browser deadline on the streamed solver

The December 1 comparison held the 30-second browser limit fixed and gave
the interactive sampler 28.1 s instead of 27.6 s. Four alternating pairs per
fixture ran at seed 1 and one thread on a 390px Chromium viewport. All 24
runs returned within 30 seconds and all 1,209,754 sampled rollouts resolved.
Gengar–snow and the small doubles control completed their matrices in both arms.

On the six-lineup Rain–sand opening, the longer window changed coverage by
+286, +3,773, −1,944, and −3,279 out of 126,024 action pairs. The median paired
change was −829 pairs, and the browser's final result arrived 0.49 s later at
the median. Both arms displayed an early provisional strategy and delivered a
provisional final result in all four pairs. The added time did not reliably
improve coverage on this host. Keep the current window.
[Protocol, paired runs and candidate patch](../benchmarks/decision-evaluation/sampling-window/)

### Complete-result payload prototype

The complete Gengar–snow result sent about 14.2 MB, while the weighted
provisional result was already compact. Replacing the complete result's
dense arrays with the browser's display summary reduced the recorded stream
to 174,457 bytes. With gzip, it fell from 174,491 to 23,216 bytes. In replay,
both variants displayed the same outcome bars and all 520 action rows.
Both loaded the same actions in Turn Explorer, advanced the native battle,
and restored the solution with Back. The probe measures size and browser
equivalence for one frozen complete result.

[Captured response and playback check](../benchmarks/decision-evaluation/sampling-window/#full-result-payload-probe)

### Opt-in compact result delivery

The stream now offers a display summary via a request header. For a complete
ordinary move decision it carries the outcome distribution and worst case by
action in place of dense arrays. The app requests the summary and still reads
the dense response when served by the prior backend. Replacement counts and
the payload for clients that omit the header are preserved.

On the shaped 390px browser, the three matched full Gengar–snow pairs went
from a median 14.14 MB to 95.7 KB per final event. Time outside the native
solve fell by a paired median 868 ms (observed reductions 858–895 ms).
The doubles control improved by 82 ms outside the native solve across four
pairs. Strategy hashes agreed on every matched full solve, and the 16 runs
had zero censored rollouts. One baseline returned a provisional result eight
pairs short and is retained separately from full-result timing.
[Paired results, timings and protocol](../benchmarks/decision-evaluation/compact-delivery/)

## Replacement continuation on frozen decisions

The audit compared 128 Greedy and 128 Tactical rollouts per action on seven
archived published-roster replacements, two independent continuation
references and three candidate seeds. The mix changed on four of 21
position–seed pairs. Only one simultaneous interval excluded zero.
On Gengar–sand replay 1389371874 at seed 11, switching to Tactical lost
7.25 utility points on the Greedy reference (−11.47 to −3.04). The same
change was −0.12 on the Tactical reference (−4.34 to +4.10).
All 250,880 executed rollouts resolved, including repeat runs.

A follow-up pooled 64 Greedy and 64 Tactical rollouts per action. It kept
the Greedy mixture on the Gengar–sand disagreement and changed four
Rain–sand decisions. None improved on the reference point estimates and
every interval included zero. All 5,376 new rollouts resolved. Keep the
128-Greedy default and test fresh single-slot Trick Room–rain positions next.
[Raw runs, frozen settings and next fixture plan](../benchmarks/decision-evaluation/replacement-continuation-audit/)

### Fresh single-slot Trick Room–rain replacements

The side-swapped collector used seeds 602360041–602360072. It observed 43
distinct eligible replays in 64 games. Twenty-one games ended first and
none were capped. The 128-Tactical candidate lost as much as 27.67 utility
points under the Greedy terminal reference and gained up to 25.18 under
Tactical. Pooling 64+64 reduced the largest observed Greedy loss to 3.58
points. Fitting against the worse of the same two sampled continuation
models still lost 7.12 points on the Greedy reference. Keep these candidates
experimental and retain the 128-Greedy default.

A conservative staged budget replay stopped zero of 129 position–seed
pairs at 64 samples. Its largest observed gap was 35.94 points, below
the 36.55-point simultaneous cutoff. The gate had no measured work savings.

An exploratory independent reference crossed both players' follow-up
policies in three selected replays. In 602360043 the Tactical-fit replacement
lost 28.04 points with a Greedy chooser under either opposing policy, versus
+2.21 points with a Tactical chooser. In 602360060 the Tactical chooser
improved the replacement by 19.60–24.62 points and the Greedy chooser
changed it by −0.24. In the third position the opposing policy mattered.
All 98,304 diagnostic rollouts resolved.
[Replays, timings, intervals and protocol](../benchmarks/decision-evaluation/trick-room-rain-replacements/)

An equal-rollout follow-up found the first Greedy–Tactical joint action
disagreement in 13 of 16 traces on 602360043 and 602360060. On 602360060
after Scizor entered, the largest Tactical action loss was 40.28 points
with Greedy follow-up and 41.53 points with Tactical follow-up. Both
comparisons kept the opposing action fixed. All 212,992 rollouts
resolved.
[First follow-up decision audit](../benchmarks/decision-evaluation/trick-room-rain-replacements/followup.md)

Substituting only Tactical's Scizor action lost 18.99–19.26 points on
new paired samples. Psychic Terrain blocked Bullet Punch on Hatterene.
Substituting only Archaludon's Electro Shot gave zero measured change.
Next, test a Tactical scorer that accounts for the priority block on
fresh side-swapped games. A single replay does not measure its effect
on game wins.
[Crossed action audit and held-out protocol](../benchmarks/decision-evaluation/trick-room-rain-replacements/crossed-actions.md)

The experimental Psychic Terrain scorer changed Tactical's Scizor action
to Bug Bite, gaining 42.41–43.43 points on independent terminal rollouts
with a fixed opposing response. On fresh side-swapped Trick Room–rain
games, the 512-pair confirmation gained 1.46 points against Tactical
and 0.29 against Greedy. Both simultaneous intervals included zero.
Rain–sand controls matched every game and all 8,192 confirmation games
resolved. Keep the candidate experimental.
[Scorer patch, results and frozen protocol](../benchmarks/decision-evaluation/psychic-terrain/)

The first-decision follow-up replayed one adverse and two favorable
complete games. Independent sampling on the adverse seed found no clear
expected utility loss, while one of the favorable seeds improved by
48.85–50.17 points under the two tested follow-ups. These retrospectively
selected replays diagnose actions within the published matchup. The next
test isolates blocked priority selections among tied Tactical actions.
[Trace results and held-out tie-break protocol](../benchmarks/decision-evaluation/psychic-terrain/full-game-followup.md)

The tie-break removed the three archived blocked Bullet Punch selections.
Both choices always won across 49,152 fresh terminal rollouts because
Rillaboom had the final knockout. Fresh paired matches agreed outcome by
outcome across 8,192 uncensored game executions. The exact simultaneous
outcome-change bound was 0.85% per tested condition. Keep the tie-break
experimental.
[Trace, paired results and outcome bound](../benchmarks/decision-evaluation/psychic-terrain/tiebreak.md)

The same exact binomial method tested an uncensored 64-sample early-stop
gate for the 43 archived replacement positions. Zero of 129 prefixes
qualified. At 128/256, six prefixes qualified, all preserving the full
strategy. The retrospective gate saved 2.33% of the 256-sample rollout
budget. The fresh Gengar–snow collection froze 28 unique replays for
the next test.
[Prefix bounds, runtime and frozen follow-up](../benchmarks/decision-evaluation/trick-room-rain-replacements/exact-staged.md)

On Gengar–snow the same gate stopped at 128 in 30 of 84 cases. It saved
17.86% of a 256-sample rollout budget. Four mixes changed and the modal
actions stayed the same. The largest observed utility loss under
either independent reference was 0.053 points. At equal samples,
128 Tactical and the 64+64 pool also kept every modal action and showed
small gains and losses under the reference continuations.
[Gengar–snow holdout and continuation audit](../benchmarks/decision-evaluation/trick-room-rain-replacements/gengar-snow-continuation.md)

The in-process prototype continued from sample 129 when needed. Across
426 paired timings it saved 17.14% of native time on Gengar–snow and
1.17% on Trick Room–rain, with a descriptive interval spanning zero
only on Trick Room–rain. Both arms matched the recorded strategies and
all rollouts resolved. Keep the 256-sample prototype experimental.
[Timing orders, uncertainty and patch](../benchmarks/decision-evaluation/trick-room-rain-replacements/native-staged.md)

With the existing 128-sample cap, the 96-sample gate saved 8.33% of
Gengar–snow rollout work and 0.19% of Trick Room–rain work in fixed-work
replay. No modal action changed. Keep the candidate experimental and
measure the in-process 96/128 change with the app's deadline and
cancellation behavior before considering adoption.
[Default-budget comparisons and next test](../benchmarks/decision-evaluation/trick-room-rain-replacements/default-budget-staged.md)

The 96/128 prototype exercised the interactive breadth sampler, with
the same initial checkpoint and progress counters. It saved 10.54%
native time under the Gengar–snow table and 0.37% under the Trick
Room–rain table. Forced censoring, deadline and cancellation controls
agreed between arms. A single conservative table preserved all the
app solver's strategies, but native timing intervals spanned zero
on all three matchups and none of 78 Rain–sand decisions stopped early.
Keep the gate experimental.
[Native control evidence](../benchmarks/decision-evaluation/trick-room-rain-replacements/native-default-budget.md) · [Shared table and held-out results](../benchmarks/decision-evaluation/trick-room-rain-replacements/shared-default-gate.md)

Publishing only changed group coverage avoided 73,914 writes across
582 native timing pairs. Every replacement result and control snapshot
matched. Native timing intervals included zero in all three matchups.
The weighted six-lineup Rain–sand control reproduced all checkpoint
strategies and returned provisional results. Final coverage varied in
both directions across four timing pairs. Keep the patch experimental.
[Timed outcomes and control records](../benchmarks/decision-evaluation/trick-room-rain-replacements/coverage-publication.md)

On the same weighted request and a two-core cloud quota, two workers
covered a paired median of 39,899 more action pairs within 30 seconds.
They returned two full matrices in four runs. One worker returned four
provisional strategies. The four shared checkpoints matched exactly,
and automatic mode selected two workers and completed one fresh solve
in 27.250 seconds. Timing and completion varied at the same budget.
[Paired worker timings and next batch-size experiment](../benchmarks/decision-evaluation/trick-room-rain-replacements/weighted-thread-count.md)

Widening Rayon breadth batches from 96 to 192 produced mixed coverage
and latency across eight paired weighted solves. The paired median
coverage gains were 2,739 pairs at one worker and 1,793 at two, with
both observed ranges spanning zero. The 32 matched checkpoints and
both fixed-work controls agreed. Keep the 96-pair default.
[Paired batch timings, throttling and checks](../benchmarks/decision-evaluation/trick-room-rain-replacements/breadth-batch.md)

An independent audit compared the first displayed strategy, depth 96
and full coverage at two fit seeds on weighted Rain–sand and known
Gengar–snow. Depth 96 gained 7.91–13.53 utility points across the four
weighted Greedy and Tactical comparisons and lost 6.93–39.65 points in
the Gengar–snow comparisons. Every simultaneous interval for depth 96
versus depth 8 excluded zero. All 98,304 audit rollouts resolved. These
strategies respond differently to the two matchups and fixed opponents.
[First checkpoint terminal audit](../benchmarks/decision-evaluation/provisional-quality/)

At 256 fitted rollouts per lineup, an 8×8 prefix with four samples per
pair outscored a 16×16 prefix with one sample in seven of eight Rain–sand
and Gengar–snow comparisons with simultaneous intervals excluding zero.
The Trick Room–rain control had one interval favoring breadth and
three spanning zero. The existing cheaper first checkpoint outscored
the four-sample fit in three Trick Room–rain comparisons. All 147,456
independent terminal rollouts resolved. Keep the current checkpoint.
[Equal-work results and reference policy details](../benchmarks/decision-evaluation/provisional-quality/early-budget.md)

The Gengar–snow seed 1 ranking reversed once Player 2 picked a reply
for each fitted mixture from all 306 legal joint actions. On fresh
held-out rollouts, full coverage gained 8.23 utility points over depth
8 with Greedy continuation (simultaneous interval 5.26–11.19) and 4.61
with Tactical (1.72–7.51). All 117,504 selection and 24,576 validation
rollouts resolved. The estimates describe the selected replies under
the two fixed continuations.
[Targeted replies and frozen multi-lineup follow-up](../benchmarks/decision-evaluation/provisional-quality/adversarial-replies.md)

The equal-work follow-up let Player 2 pick a separate reply for each
possible reserve lineup. With fresh terminal outcomes, four of 12
simultaneous intervals favored repeating samples, two favored breadth
and six overlapped zero. Gengar–snow reversed across fit seeds under
both continuations. All 1,145,856 selection and 147,456 validation
rollouts resolved. The advantage against fixed opponents failed to
generalize consistently to selected counters.
[Lineup-specific reply searches and holdout outcomes](../benchmarks/decision-evaluation/provisional-quality/lineup-replies.md)

A shared shortlist scored with 256 fresh samples per reply changed
65 of 96 selections. Three equal-work intervals favored repetition,
one favored breadth, and eight overlapped zero. Gengar–snow under
Greedy still reversed between fit seeds. All 139,776 selection and
147,456 validation rollouts resolved. Keep the first checkpoint.
[Shared finalist replies and fresh holdout intervals](../benchmarks/decision-evaluation/provisional-quality/lineup-replies.md#shared-shortlist-follow-up)

An asymmetric 8×16 two-sample prefix used the same 256 rollouts per
lineup as both earlier fits. Against targeted replies it gained
9.18–10.69 points over both alternatives on Gengar–snow seed 149 with
Greedy continuation. Repetition beat it by 5.86 points on Trick
Room–rain seed 103 with Greedy. Twenty of 24 targeted intervals for
the asymmetric fit overlapped zero. Keep the candidate experimental.
[Both reference audits and next weighted-coverage test](../benchmarks/decision-evaluation/provisional-quality/asymmetric-prefix.md)

At equal work, putting extra reply coverage into high-prior reserve
lineups on Rain–sand gave effects between −0.61 and +0.98 points in
the original exhaustive audit. A shared shortlist and a reversed
prior both gave intervals spanning zero. The reversed-prior point
estimates were all within 0.17 points of zero. All 98,304 validation
rollouts resolved. Keep the uniform allocation.
[Prior-weighted coverage, targeted replies and holdout](../benchmarks/decision-evaluation/provisional-quality/prior-allocation.md)

Reusing coverage counts removed a 717-microsecond median full scan
on a synthetic 126,024-cell snapshot. Across eight paired loopback
solves, the first checkpoint latency and final coverage changed in
both directions. All 32 shared checkpoints and the Gengar–snow and
doubles fixed-work controls agreed. Keep the patch experimental.
[Snapshot and paired stream results](../benchmarks/decision-evaluation/trick-room-rain-replacements/coverage-snapshot.md)

In a manual follow-up, reusing the confidence radius saved a paired
median of 0.899 ms on a synthetic 126,024-cell one-sample matrix and
0.568 ms with mixed counts. All 32 weighted checkpoints and both
fixed-work controls agreed. The API timings were mixed and both arms
completed two of four two-worker solves. Keep the prototype
experimental.
[Matrix finalization and full API comparison](../benchmarks/decision-evaluation/trick-room-rain-replacements/confidence-radius.md)

## Recurring Codex runs

The **Improve VGC Solver** task was paused on December 1 at the user's request.
Its configured interval is 40 minutes in the inherited VGC cloud environment.
When enabled, each run starts from the current repository,
checks for overlapping work, and works through measurable improvements in sequence. After validating and recording one result, it starts the
next useful step while time remains. It checkpoints longer work so the next run can resume.
Reports include the frozen comparison settings, uncertainty and the continuation point.
Validated app changes use the deployment workflow in `AGENTS.md`.
