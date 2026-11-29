//! End-to-end root game estimation and equilibrium diagnostics.
use crate::{
    actions::{self, ActionDescription},
    battle::Position,
    matrix::{self, Estimate, SamplingConfig, breadth},
    policy, rollout,
    solver::{self, ColumnGroup, Solution, SolverConfig},
};
use ninjask::Battle;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub(crate) mod provisional;
use provisional::{Checkpoint, Provisional};

#[derive(Clone, Copy)]
pub(crate) enum SamplingMode<'a> {
    Full,
    Breadth(Option<&'a dyn Fn(Checkpoint)>),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchConfig {
    pub sampling: SamplingConfig,
    pub solver: SolverConfig,
    pub budget_ms: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Runtime {
    pub initialization_ms: f64,
    pub enumeration_ms: f64,
    pub payoff_estimation_ms: f64,
    pub regret_minimization_ms: f64,
    pub total_ms: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchResult {
    pub schema_version: u32,
    pub simulator_commit: String,
    pub showdown_commit: String,
    pub format: String,
    pub config: SearchConfig,
    pub interpretation: String,
    pub actions: [Vec<ActionDescription>; 2],
    pub matrix: Estimate,
    pub solution: Option<Solution>,
    /// Bound on x^T A_true y using simultaneous per-cell confidence bounds.
    pub strategy_utility_interval: Option<[f64; 2]>,
    /// Statistical upper bound on the returned pair's gap in the fixed-policy true root matrix.
    pub nash_gap_upper_confidence_bound: Option<f64>,
    pub warnings: Vec<String>,
    pub runtime: Runtime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserves: Option<ReserveResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<breadth::Coverage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional: Option<Provisional>,
}

pub(crate) struct ReserveRoot {
    pub pair: usize,
    pub names: [String; 2],
    pub probability: f64,
    pub battle: Battle,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReserveLineup {
    pub pair: usize,
    pub names: [String; 2],
    pub probability: f64,
    pub first_action: usize,
    pub action_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReserveResult {
    pub lineups: Vec<ReserveLineup>,
    pub covered_pairs: usize,
    pub worst_case: Option<[Vec<f64>; 2]>,
    pub outcomes: Option<[f64; 3]>,
}
fn ms(t: Duration) -> f64 {
    t.as_secs_f64() * 1000.0
}

pub fn solve(position: &Position, config: &SearchConfig) -> crate::Result<SearchResult> {
    let start = Instant::now();
    let root = position.build()?;
    solve_battle(&root, config, start, None)
}

pub fn solve_battle(
    root: &ninjask::Battle,
    config: &SearchConfig,
    start: Instant,
    control: Option<&crate::control::Control>,
) -> crate::Result<SearchResult> {
    solve_roots(root, &[], config, start, control, SamplingMode::Full)
}

pub(crate) fn solve_roots(
    root: &Battle,
    reserves: &[ReserveRoot],
    config: &SearchConfig,
    start: Instant,
    control: Option<&crate::control::Control>,
    mode: SamplingMode<'_>,
) -> crate::Result<SearchResult> {
    if let Some(c) = control {
        c.check()?;
    }
    crate::battle::validate_boundary(root)?;
    config.solver.validate()?;
    if config.budget_ms == Some(0) {
        return Err("budget_ms must be positive".into());
    }
    let init = start.elapsed();
    let t = Instant::now();
    let rows = actions::legal(root, 0);
    let mut descriptions = [actions::describe(root, 0, &rows), Vec::new()];
    let mut columns = Vec::new();
    let mut groups = Vec::new();
    let mut lineups = Vec::new();
    let mut add_columns =
        |battle: &Battle, probability| {
            let legal = actions::legal(battle, 1);
            let first = columns.len();
            let count = legal.len();
            descriptions[1].extend(actions::describe(battle, 1, &legal).into_iter().map(
                |mut a| {
                    a.index += first;
                    a
                },
            ));
            columns.extend(legal);
            groups.push(ColumnGroup {
                columns: first..first + count,
                probability,
            });
            (first, count)
        };
    if reserves.is_empty() {
        add_columns(root, 1.0);
    } else {
        for scenario in reserves {
            crate::battle::validate_boundary(&scenario.battle)?;
            if actions::legal(&scenario.battle, 0) != rows {
                return Err(
                    "Player 1 must have the same legal actions for all reserve pairs".into(),
                );
            }
            let (first_action, action_count) = add_columns(&scenario.battle, scenario.probability);
            if action_count == 0 {
                return Err("A reserve pair has no legal Player 2 actions".into());
            }
            lineups.push(ReserveLineup {
                pair: scenario.pair,
                names: scenario.names.clone(),
                probability: scenario.probability,
                first_action,
                action_count,
            });
        }
    }
    let plan = match mode {
        SamplingMode::Full => None,
        SamplingMode::Breadth(_) => Some(breadth::Plan {
            rows: policy::sample_order(root, 0, &rows, config.sampling.seed),
            groups: groups
                .iter()
                .enumerate()
                .map(|(i, group)| {
                    let battle = reserves.get(i).map_or(root, |r| &r.battle);
                    policy::sample_order(
                        battle,
                        1,
                        &columns[group.columns.clone()],
                        config.sampling.seed,
                    )
                    .into_iter()
                    .map(|index| group.columns.start + index)
                    .collect()
                })
                .collect(),
        }),
    };
    let enumeration = t.elapsed();
    let deadline = config.budget_ms.and_then(|b| {
        // Leave time to encode and deliver the selected result after the numerical solve.
        let delivery = if plan.is_some() {
            (b / 32).clamp(80, 1_250).min(b / 4)
        } else {
            0
        };
        start.checked_add(Duration::from_millis(b - delivery))
    });
    let sampling_deadline = config.budget_ms.and_then(|b| {
        let reserve = (b / 12).clamp(150, 2_400).min(b / 2);
        start.checked_add(if plan.is_some() {
            Duration::from_millis(b - reserve)
        } else {
            Duration::from_secs_f64(b as f64 * 0.0009)
        })
    });
    let t = Instant::now();
    let mut coverage = None;
    let mut subgame = None;
    let mut checkpoint_result = None;
    let battles: Vec<&Battle> = reserves
        .iter()
        .zip(&groups)
        .flat_map(|(scenario, group)| std::iter::repeat_n(&scenario.battle, group.columns.len()))
        .collect();
    let pair = |i: usize, j: usize| {
        (
            battles.get(j).copied().unwrap_or(root),
            [rows[i].clone(), columns[j].clone()],
        )
    };
    let context = provisional::Context {
        descriptions: &descriptions,
        lineups: &lineups,
        config,
    };
    let mut estimate = if let Some(plan) = &plan {
        let (estimate, samples, completed) = breadth::sample(
            plan,
            &config.sampling,
            sampling_deadline,
            control,
            |i, j, seed| {
                let (b, first) = pair(i, j);
                rollout::play_controlled(
                    b,
                    Some(first),
                    config.sampling.policies,
                    seed,
                    config.sampling.max_turns,
                    sampling_deadline,
                    control,
                )
            },
            |sampled| {
                if let SamplingMode::Breadth(Some(emit)) = mode
                    && let Some(subgame) = sampled.subgame()
                {
                    let checkpoint_deadline = Some(deadline.map_or_else(
                        || Instant::now() + Duration::from_millis(100),
                        |d| d.min(Instant::now() + Duration::from_millis(100)),
                    ));
                    let pairs =
                        subgame.rows.len() * subgame.groups.iter().map(Vec::len).sum::<usize>();
                    if checkpoint_result
                        .as_ref()
                        .is_none_or(|old: &Provisional| old.pairs() < pairs)
                    {
                        let provisional =
                            context
                                .build(&subgame, checkpoint_deadline, |r, c| sampled.cell(r, c))?;
                        emit(Checkpoint {
                            provisional: provisional.clone(),
                            coverage: sampled.coverage(),
                        });
                        checkpoint_result = Some(provisional);
                    }
                }
                Ok(())
            },
        )?;
        coverage = Some(samples);
        subgame = completed;
        estimate
    } else if reserves.is_empty() {
        matrix::estimate_controlled(
            root,
            &[rows, columns],
            &config.sampling,
            sampling_deadline,
            control,
        )?
    } else {
        matrix::estimate_pairs(
            rows.len(),
            columns.len(),
            &config.sampling,
            sampling_deadline,
            control,
            pair,
        )?
    };
    let sampling = t.elapsed();
    let t = Instant::now();
    if let Some(c) = control {
        c.check()?;
        c.phase.store(2, std::sync::atomic::Ordering::Relaxed);
    }
    let solution = estimate
        .payoff
        .as_ref()
        .map(|a| solver::solve_grouped(a, &groups, &config.solver, deadline, control))
        .transpose()?;
    let mut provisional = None;
    if solution.is_none()
        && let Some(subgame) = &subgame
    {
        let built = context.build(subgame, deadline, |r, c| &estimate.cells[r][c])?;
        provisional = checkpoint_result
            .filter(|p| p.pairs() > built.pairs())
            .or(Some(built));
    } else if solution.is_none() {
        provisional = checkpoint_result;
    }
    let solving = t.elapsed();
    let mut interval = None;
    let mut upper_gap = None;
    let mut reserve_outcomes = None;
    let mut worst_case = None;
    if let Some(s) = &solution {
        let mut lo = 0.0;
        let mut hi = 0.0;
        let mut row_upper = vec![0.0; s.player1.len()];
        let mut col_lower = vec![0.0; s.player2.len()];
        let mut outcomes = [0.0; 3];
        for (i, row) in estimate.cells.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                let [l, h] = c.utility_interval;
                let weight = s.player1[i] * s.player2[j];
                lo += weight * l;
                hi += weight * h;
                row_upper[i] += s.player2[j] * h;
                col_lower[j] += s.player1[i] * l;
                if !reserves.is_empty() {
                    for (outcome, count) in outcomes.iter_mut().zip([c.wins, c.draws, c.losses]) {
                        *outcome += weight * count as f64 / c.samples as f64;
                    }
                }
            }
        }
        interval = Some([lo, hi]);
        if !reserves.is_empty() {
            reserve_outcomes = Some(outcomes);
        }
        upper_gap = Some(
            (row_upper.into_iter().fold(f64::NEG_INFINITY, f64::max)
                - solver::weighted_min(&col_lower, &groups))
            .clamp(0.0, 1.0),
        );
    }
    if !reserves.is_empty()
        && let Some(payoff) = &estimate.payoff
    {
        let left = payoff
            .iter()
            .map(|row| solver::weighted_min(row, &groups))
            .collect();
        let mut right = vec![1.0f64; estimate.columns];
        for row in payoff {
            for (worst, v) in right.iter_mut().zip(row) {
                *worst = worst.min(1.0 - v);
            }
        }
        worst_case = Some([left, right]);
    }
    let reserve_result = (!reserves.is_empty()).then(|| {
        let covered_pairs = coverage.as_ref().map_or_else(
            || {
                estimate
                    .cells
                    .iter()
                    .flatten()
                    .filter(|c| c.samples > 0)
                    .count()
            },
            |c| c.sampled_pairs,
        );
        estimate.cells.clear();
        estimate.payoff = None;
        ReserveResult {
            lineups,
            covered_pairs,
            worst_case,
            outcomes: reserve_outcomes,
        }
    });
    if coverage.is_some() && solution.is_none() {
        estimate.cells.clear();
        estimate.payoff = None;
    }
    let mut warnings=vec!["Equilibrium applies only to the estimated root payoff matrix under the specified continuation policies; it is not a full-game Nash equilibrium.".into()];
    if !estimate.coverage_complete {
        warnings.push(if provisional.is_some() {
            "The provisional strategy uses completed comparisons. Unchecked actions can change the recommendation.".into()
        } else {
            "Budget expired before every legal action pair had a completed sample. No full mixed strategy is returned.".into()
        });
    }
    if estimate.truncations > 0 {
        warnings.push("Some rollouts hit the turn/decision cap. They are censored, not draws. No point payoff matrix or mixed strategy is returned; the coverage report retains attempted comparisons.".into());
    }
    if !estimate.requested_samples_complete {
        warnings.push("Sampling stopped before the requested sample count. Fixed-work results are reproducible across thread counts; wall-clock results depend on scheduling.".into());
    }
    if solution.as_ref().is_some_and(|s| !s.converged) {
        warnings.push("Matrix solver stopped above the requested Nash-gap tolerance.".into());
    }
    Ok(SearchResult {schema_version:1,simulator_commit:crate::data::SIMULATOR_COMMIT.into(),showdown_commit:crate::data::SHOWDOWN_COMMIT.into(),
        format:crate::data::FORMAT.into(),config:config.clone(),interpretation:"Expected terminal win/loss/draw utility (1/0/0.5) after a root action pair, then fixed continuation policies. Utility includes draw credit; it is not strictly win probability.".into(),
        actions:descriptions,matrix:estimate,solution,strategy_utility_interval:interval,nash_gap_upper_confidence_bound:upper_gap,warnings,
        reserves:reserve_result,coverage,provisional,
        runtime:Runtime {initialization_ms:ms(init),enumeration_ms:ms(enumeration),payoff_estimation_ms:ms(sampling),regret_minimization_ms:ms(solving),total_ms:ms(start.elapsed())}})
}
