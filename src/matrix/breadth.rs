//! Interactive sampling visits nested rectangles and cycles through all groups
//! before moving to the next comparison. Cell seeds use canonical indices.
use super::{Cell, Estimate, SamplingConfig, finish};
use crate::{
    Result,
    control::Control,
    rollout::{Rollout, sample_seed},
};
use rayon::prelude::*;
use serde::Serialize;
use std::{sync::atomic::Ordering, time::Instant};

pub(crate) struct Plan {
    pub rows: Vec<usize>,
    pub groups: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Coverage {
    pub sampled_pairs: usize,
    pub total_pairs: usize,
    pub samples: u64,
    pub censored_rollouts: u64,
    pub groups: Vec<GroupCoverage>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GroupCoverage {
    pub sampled_pairs: usize,
    pub total_pairs: usize,
}

pub(crate) struct Subgame {
    pub rows: Vec<usize>,
    pub groups: Vec<Vec<usize>>,
}

pub(crate) struct Sampled<'a> {
    pub cells: &'a [Cell],
    pub plan: &'a Plan,
    pub columns: usize,
}

impl Plan {
    pub(crate) fn size(&self) -> (usize, usize) {
        (self.rows.len(), self.groups.iter().map(Vec::len).sum())
    }

    fn depth(&self) -> usize {
        self.rows
            .len()
            .max(self.groups.iter().map(Vec::len).max().unwrap_or(0))
    }

    fn ring(&self, depth: usize, mut visit: impl FnMut(usize, usize)) {
        for prior in 0..=depth {
            for cols in &self.groups {
                if let (Some(&r), Some(&c)) = (self.rows.get(depth), cols.get(prior)) {
                    visit(r, c);
                }
                if prior != depth
                    && let (Some(&r), Some(&c)) = (self.rows.get(prior), cols.get(depth))
                {
                    visit(r, c);
                }
            }
        }
    }
}

impl Sampled<'_> {
    pub(crate) fn cell(&self, row: usize, col: usize) -> &Cell {
        &self.cells[row * self.columns + col]
    }

    pub(crate) fn coverage(&self) -> Coverage {
        let mut totals = vec![0; self.plan.groups.len()];
        let mut samples = 0;
        let mut censored_rollouts = 0;
        for (i, columns) in self.plan.groups.iter().enumerate() {
            for &row in &self.plan.rows {
                for &col in columns {
                    let c = self.cell(row, col);
                    totals[i] += usize::from(c.samples > 0);
                    samples += c.samples;
                    censored_rollouts += c.truncated + c.cancelled_for_budget;
                }
            }
        }
        Coverage {
            sampled_pairs: totals.iter().sum(),
            total_pairs: self.cells.len(),
            samples,
            censored_rollouts,
            groups: self
                .plan
                .groups
                .iter()
                .zip(totals)
                .map(|(cols, sampled_pairs)| GroupCoverage {
                    sampled_pairs,
                    total_pairs: cols.len() * self.plan.rows.len(),
                })
                .collect(),
        }
    }

    pub(crate) fn subgame(&self) -> Option<Subgame> {
        let usable = |r, c| {
            let cell = self.cell(r, c);
            cell.samples > 0 && cell.truncated == 0
        };
        let mut depth = 0;
        while depth < self.plan.depth() {
            let mut complete = true;
            self.plan.ring(depth, |r, c| complete &= usable(r, c));
            if !complete {
                break;
            }
            depth += 1;
        }
        if depth > 0 {
            return Some(Subgame {
                rows: self.plan.rows.iter().take(depth).copied().collect(),
                groups: self
                    .plan
                    .groups
                    .iter()
                    .map(|g| g.iter().take(depth).copied().collect())
                    .collect(),
            });
        }
        // A censor or interruption in the first square can still leave a row
        // tested against every reserve group. Keep only observed comparisons.
        self.plan.rows.iter().find_map(|&row| {
            let groups: Vec<Vec<usize>> = self
                .plan
                .groups
                .iter()
                .map(|g| g.iter().copied().filter(|&c| usable(row, c)).collect())
                .collect();
            groups.iter().all(|g| !g.is_empty()).then_some(Subgame {
                rows: vec![row],
                groups,
            })
        })
    }
}

pub(crate) fn sample(
    plan: &Plan,
    config: &SamplingConfig,
    deadline: Option<Instant>,
    control: Option<&Control>,
    play: impl Fn(usize, usize, u64) -> Result<Rollout> + Sync,
    mut checkpoint: impl FnMut(Sampled<'_>) -> Result<()>,
) -> Result<(Estimate, Coverage, Option<Subgame>)> {
    let (m, n) = plan.size();
    if m == 0 || n == 0 || plan.groups.iter().any(Vec::is_empty) {
        return Err("both players need legal actions in each lineup".into());
    }
    super::validate_sampling(config)?;
    let mut cells = vec![Cell::default(); m * n];
    if let Some(c) = control {
        c.total.store((m * n) as u64, Ordering::Relaxed);
        c.phase.store(1, Ordering::Relaxed);
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(config.threads)
        .build()
        .map_err(|e| e.to_string())?;
    let mut order = Vec::with_capacity(m * n);
    for depth in 0..plan.depth() {
        plan.ring(depth, |r, c| order.push(r * n + c));
    }
    let mut milestone_ends: Vec<_> = [8, 24, 48, 96]
        .into_iter()
        .map(|depth| {
            plan.rows.len().min(depth)
                * plan
                    .groups
                    .iter()
                    .map(|g| g.len().min(depth))
                    .sum::<usize>()
        })
        .collect();
    if config.samples_per_cell == 1 {
        milestone_ends.retain(|&end| end < order.len());
    }
    milestone_ends.dedup();
    let mut first_round = Vec::new();
    let mut start = 0;
    for end in milestone_ends {
        first_round.extend(order[start..end].chunks(96).map(|batch| (batch, false)));
        first_round.push((&order[..0], true));
        start = end;
    }
    first_round.extend(order[start..].chunks(96).map(|batch| (batch, false)));
    let later_round: Vec<_> = order.chunks(96).map(|batch| (batch, false)).collect();
    let mut progress = plan
        .groups
        .iter()
        .map(|columns| GroupCoverage {
            sampled_pairs: 0,
            total_pairs: m * columns.len(),
        })
        .collect::<Vec<_>>();
    let mut group_for = vec![0; n];
    for (group, columns) in plan.groups.iter().enumerate() {
        for &column in columns {
            group_for[column] = group;
        }
    }
    let mut censored = 0;
    let mut outcomes = Vec::new();
    'rounds: for round in 0..config.samples_per_cell {
        let batches = if round == 0 {
            &first_round
        } else {
            &later_round
        };
        for &(batch, at_checkpoint) in batches {
            if let Some(c) = control {
                c.check()?;
            }
            if deadline.is_some_and(|d| Instant::now() >= d) {
                break 'rounds;
            }
            if at_checkpoint {
                // A checkpoint may spend up to 100 ms solving the completed scope.
                if deadline
                    .is_none_or(|d| d.saturating_duration_since(Instant::now()).as_millis() >= 125)
                {
                    checkpoint(Sampled {
                        cells: &cells,
                        plan,
                        columns: n,
                    })?;
                }
                continue;
            }
            pool.install(|| {
                batch
                    .par_iter()
                    .map(|&index| {
                        if deadline.is_some_and(|d| Instant::now() >= d) {
                            return Ok(None);
                        }
                        play(index / n, index % n, sample_seed(config.seed, index, round)).map(Some)
                    })
                    .collect_into_vec(&mut outcomes)
            });
            for (&index, result) in batch.iter().zip(outcomes.drain(..)) {
                let Some(r) = result? else { continue };
                let cell = &mut cells[index];
                cell.simulated_turns += u64::from(r.turns);
                cell.simulated_decisions += u64::from(r.decisions);
                if r.cancelled_for_budget {
                    censored += 1;
                    cell.cancelled_for_budget += 1;
                    continue;
                }
                if let Some(c) = control {
                    c.samples.fetch_add(1, Ordering::Relaxed);
                    if cell.samples == 0 {
                        c.covered.fetch_add(1, Ordering::Relaxed);
                    }
                }
                if cell.samples == 0 {
                    progress[group_for[index % n]].sampled_pairs += 1;
                }
                cell.samples += 1;
                match r.utility {
                    Some(1.0) => cell.wins += 1,
                    Some(0.0) => cell.losses += 1,
                    Some(_) => cell.draws += 1,
                    None => {
                        censored += 1;
                        cell.truncated += 1;
                    }
                }
            }
            if let Some(c) = control {
                *c.coverage.lock().expect("sampling coverage") = Some((progress.clone(), censored));
            }
        }
    }
    let sampled = Sampled {
        cells: &cells,
        plan,
        columns: n,
    };
    let coverage = sampled.coverage();
    let subgame = sampled.subgame();
    Ok((finish(cells, m, n, config), coverage, subgame))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_rings_cover_every_cell_once_and_start_across_all_groups() {
        let plan = Plan {
            rows: vec![2, 0, 1],
            groups: vec![vec![0, 1], vec![4, 3, 2], vec![5]],
        };
        let mut cells = Vec::new();
        for depth in 0..plan.depth() {
            plan.ring(depth, |r, c| cells.push((r, c)));
        }
        assert_eq!(&cells[..3], &[(2, 0), (2, 4), (2, 5)]);
        cells.sort_unstable();
        assert_eq!(
            cells,
            (0..3)
                .flat_map(|r| (0..6).map(move |c| (r, c)))
                .collect::<Vec<_>>()
        );
    }
}
