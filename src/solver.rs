//! Generic two-player constant-sum matrix games; no simulator dependencies.
use serde::{Deserialize, Serialize};
use std::{ops::Range, time::Instant};

pub(crate) struct ColumnGroup {
    pub columns: Range<usize>,
    pub probability: f64,
}

pub(crate) fn weighted_min(values: &[f64], groups: &[ColumnGroup]) -> f64 {
    groups
        .iter()
        .map(|g| {
            g.probability
                * values[g.columns.clone()]
                    .iter()
                    .copied()
                    .fold(f64::INFINITY, f64::min)
        })
        .sum()
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Algorithm {
    RegretMatching,
    #[default]
    RegretMatchingPlus,
    AlternatingRmPlus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SolverConfig {
    pub iterations: u64,
    pub tolerance: f64,
    pub algorithm: Algorithm,
}
impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            iterations: 50_000,
            tolerance: 0.001,
            algorithm: Algorithm::default(),
        }
    }
}
impl SolverConfig {
    pub fn validate(&self) -> crate::Result<()> {
        if self.iterations == 0 || !self.tolerance.is_finite() || self.tolerance < 0.0 {
            return Err("iterations must be positive and tolerance finite and nonnegative".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solution {
    pub player1: Vec<f64>,
    pub player2: Vec<f64>,
    /// A y, in player one's utility.
    pub player1_action_values: Vec<f64>,
    /// A^T x: player two minimizes these values, expressed in player one's utility.
    pub player2_action_values_in_player1_utility: Vec<f64>,
    pub value: f64,
    pub lower_value: f64,
    pub upper_value: f64,
    pub nash_gap: f64,
    pub iterations: u64,
    pub converged: bool,
}

fn strategy(regrets: &[f64], out: &mut [f64]) {
    let total: f64 = regrets.iter().map(|r| r.max(0.0)).sum();
    let n = out.len() as f64;
    for (p, r) in out.iter_mut().zip(regrets) {
        *p = if total > 0.0 {
            r.max(0.0) / total
        } else {
            1.0 / n
        };
    }
}

pub fn validate(a: &[Vec<f64>]) -> crate::Result<(usize, usize)> {
    let n = a.first().map_or(0, Vec::len);
    if a.is_empty()
        || n == 0
        || a.iter()
            .any(|r| r.len() != n || r.iter().any(|v| !v.is_finite()))
    {
        return Err("payoff matrix must be nonempty, rectangular and finite".into());
    }
    // Prevent overflow of regrets/dot products even for arbitrary numeric input.
    if a.iter().flatten().any(|v| v.abs() > 1e100) {
        return Err("payoff magnitudes must be at most 1e100".into());
    }
    Ok((a.len(), n))
}

fn evaluate(
    a: &[Vec<f64>],
    x: Vec<f64>,
    y: Vec<f64>,
    groups: &[ColumnGroup],
    iterations: u64,
    tolerance: f64,
) -> Solution {
    let rows: Vec<f64> = a
        .iter()
        .map(|r| r.iter().zip(&y).map(|(v, p)| v * p).sum())
        .collect();
    let mut cols = vec![0.0; y.len()];
    for (r, p) in a.iter().zip(&x) {
        for (v, c) in r.iter().zip(&mut cols) {
            *c += p * v;
        }
    }
    let value = x.iter().zip(&rows).map(|(p, v)| p * v).sum();
    let lower = weighted_min(&cols, groups);
    let upper = rows.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let gap = (upper - lower).max(0.0);
    Solution {
        player1: x,
        player2: y,
        player1_action_values: rows,
        player2_action_values_in_player1_utility: cols,
        value,
        lower_value: lower,
        upper_value: upper,
        nash_gap: gap,
        iterations,
        converged: gap <= tolerance,
    }
}

pub fn solve(a: &[Vec<f64>], config: &SolverConfig) -> crate::Result<Solution> {
    solve_until(a, config, None)
}

pub fn solve_until(
    a: &[Vec<f64>],
    config: &SolverConfig,
    deadline: Option<Instant>,
) -> crate::Result<Solution> {
    solve_controlled(a, config, deadline, None)
}

pub fn solve_controlled(
    a: &[Vec<f64>],
    config: &SolverConfig,
    deadline: Option<Instant>,
    control: Option<&crate::control::Control>,
) -> crate::Result<Solution> {
    let group = ColumnGroup {
        columns: 0..a.first().map_or(0, Vec::len),
        probability: 1.0,
    };
    solve_grouped(a, &[group], config, deadline, control)
}

/// Player one chooses once. Player two can condition on the group.
/// The returned column masses include the prior.
pub(crate) fn solve_grouped(
    a: &[Vec<f64>],
    groups: &[ColumnGroup],
    config: &SolverConfig,
    deadline: Option<Instant>,
    control: Option<&crate::control::Control>,
) -> crate::Result<Solution> {
    use std::sync::atomic::Ordering;
    let (m, n) = validate(a)?;
    config.validate()?;
    let (mut rx, mut ry) = (vec![0.0; m], vec![0.0; n]);
    let (mut x, mut y) = (vec![0.0; m], vec![0.0; n]);
    let (mut sx, mut sy) = (vec![0.0; m], vec![0.0; n]);
    let (mut rows, mut cols) = (vec![0.0; m], vec![0.0; n]);
    // Alternating RM+ gives the column player the updated row strategy.
    // Weight later iterations more heavily, and check the actual current gap early.
    let alternating = matches!(config.algorithm, Algorithm::AlternatingRmPlus);
    let plus = !matches!(config.algorithm, Algorithm::RegretMatching);
    let mut total_weight = 0.0;
    for t in 1..=config.iterations {
        strategy(&rx, &mut x);
        for g in groups {
            let range = g.columns.clone();
            strategy(&ry[range.clone()], &mut y[range.clone()]);
            if g.probability != 1.0 {
                for p in &mut y[range] {
                    *p *= g.probability;
                }
            }
        }
        cols.fill(0.0);
        if alternating {
            for (row, value) in a.iter().zip(&mut rows) {
                *value = row.iter().zip(&y).map(|(v, p)| v * p).sum();
            }
            let value: f64 = x.iter().zip(&rows).map(|(p, v)| p * v).sum();
            for (regret, row) in rx.iter_mut().zip(&rows) {
                *regret = (*regret + (row - value)).max(0.0);
            }
            strategy(&rx, &mut x);
            for (row, &p) in a.iter().zip(&x).filter(|(_, p)| **p != 0.0) {
                for (entry, col) in row.iter().zip(&mut cols) {
                    *col += entry * p;
                }
            }
        } else {
            for ((row, value), &p) in a.iter().zip(&mut rows).zip(&x) {
                *value = 0.0;
                for ((entry, col), q) in row.iter().zip(&mut cols).zip(&y) {
                    *value += entry * q;
                    *col += entry * p;
                }
            }
            let value: f64 = x.iter().zip(&rows).map(|(p, v)| p * v).sum();
            for (regret, row) in rx.iter_mut().zip(&rows) {
                *regret += row - value;
            }
            if plus {
                rx.iter_mut().for_each(|r| *r = r.max(0.0));
            }
        }
        for g in groups {
            let range = g.columns.clone();
            let value = y[range.clone()]
                .iter()
                .zip(&cols[range.clone()])
                .map(|(p, v)| p * v)
                .sum::<f64>()
                / g.probability;
            for (regret, col) in ry[range.clone()].iter_mut().zip(&cols[range]) {
                *regret += value - col;
                if plus {
                    *regret = regret.max(0.0);
                }
            }
        }
        let weight = if alternating { t as f64 } else { 1.0 };
        total_weight += weight;
        for (sum, p) in sx.iter_mut().zip(&x) {
            *sum += p * weight;
        }
        for (sum, p) in sy.iter_mut().zip(&y) {
            *sum += p * weight;
        }
        if t % 100 == 0 || t == config.iterations || (alternating && t.is_power_of_two()) {
            if let Some(c) = control {
                c.check()?;
            }
            let result = evaluate(
                a,
                sx.iter().map(|p| p / total_weight).collect(),
                sy.iter().map(|p| p / total_weight).collect(),
                groups,
                t,
                config.tolerance,
            );
            if let Some(c) = control {
                c.iterations.store(t, Ordering::Relaxed);
                c.gap_bits
                    .store(result.nash_gap.to_bits(), Ordering::Relaxed);
            }
            if result.converged
                || t == config.iterations
                || deadline.is_some_and(|d| Instant::now() >= d)
            {
                return Ok(result);
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_game_matches_the_normal_form_of_contingent_replies() {
        let grouped = vec![vec![1.0, 0.0, 0.5, 0.2], vec![0.0, 1.0, 0.1, 0.7]];
        let groups = [
            ColumnGroup {
                columns: 0..2,
                probability: 0.25,
            },
            ColumnGroup {
                columns: 2..4,
                probability: 0.75,
            },
        ];
        let expanded: Vec<Vec<_>> = grouped
            .iter()
            .map(|row| {
                (0..2)
                    .flat_map(|a| (2..4).map(move |b| 0.25 * row[a] + 0.75 * row[b]))
                    .collect()
            })
            .collect();
        for algorithm in [
            Algorithm::RegretMatching,
            Algorithm::RegretMatchingPlus,
            Algorithm::AlternatingRmPlus,
        ] {
            let config = SolverConfig {
                algorithm,
                iterations: 50_000,
                tolerance: 0.002,
            };
            let expected = solve(&expanded, &config).unwrap();
            let actual = solve_grouped(&grouped, &groups, &config, None, None).unwrap();
            assert!((expected.value - actual.value).abs() < 0.002);
            assert!((actual.player2[..2].iter().sum::<f64>() - 0.25).abs() < 1e-12);
            assert!((actual.player2[2..].iter().sum::<f64>() - 0.75).abs() < 1e-12);
            assert!(actual.nash_gap < 0.005, "{actual:?}");
        }
    }
}
