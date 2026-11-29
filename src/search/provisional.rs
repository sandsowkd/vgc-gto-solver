use super::{ReserveLineup, SearchConfig};
use crate::{
    Result,
    actions::ActionDescription,
    matrix::{
        Cell,
        breadth::{Coverage, Subgame},
    },
    solver::{self, ColumnGroup, Solution, SolverConfig},
};
use serde::Serialize;
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct Provisional {
    pub actions: [Vec<ActionDescription>; 2],
    pub solution: Solution,
    pub lineups: Vec<ReserveLineup>,
    pub worst_case: [Vec<f64>; 2],
    pub outcomes: [f64; 3],
}

#[derive(Clone, Serialize)]
pub struct Checkpoint {
    pub provisional: Provisional,
    pub coverage: Coverage,
}

pub(crate) struct Evaluated {
    pub solution: Solution,
    pub worst_case: [Vec<f64>; 2],
    pub outcomes: [f64; 3],
}

/// Solve a completely observed submatrix. Group offsets are local to the
/// submatrix and preserve the prior on each opponent reserve pair.
pub(crate) fn evaluate<'a>(
    subgame: &Subgame,
    prior: &[f64],
    config: &SolverConfig,
    deadline: Option<Instant>,
    get_cell: impl Fn(usize, usize) -> &'a Cell,
) -> Result<Evaluated> {
    let mut offset = 0;
    let groups: Vec<_> = subgame
        .groups
        .iter()
        .zip(prior)
        .map(|(columns, &probability)| {
            let first = offset;
            offset += columns.len();
            ColumnGroup {
                columns: first..offset,
                probability,
            }
        })
        .collect();
    let columns: Vec<_> = subgame.groups.iter().flatten().copied().collect();
    let payoffs: Vec<Vec<f64>> = subgame
        .rows
        .iter()
        .map(|&row| {
            columns
                .iter()
                .map(|&col| {
                    let c = get_cell(row, col);
                    debug_assert!(c.samples > 0 && c.truncated == 0);
                    (c.wins as f64 + 0.5 * c.draws as f64) / c.samples as f64
                })
                .collect()
        })
        .collect();
    let solution = solver::solve_grouped(&payoffs, &groups, config, deadline, None)?;
    let left = payoffs
        .iter()
        .map(|row| solver::weighted_min(row, &groups))
        .collect();
    let mut right = vec![1.0f64; columns.len()];
    let mut outcomes = [0.0; 3];
    for (i, &row) in subgame.rows.iter().enumerate() {
        for (j, &col) in columns.iter().enumerate() {
            let c = get_cell(row, col);
            let weight = solution.player1[i] * solution.player2[j] / c.samples as f64;
            for (value, count) in outcomes.iter_mut().zip([c.wins, c.draws, c.losses]) {
                *value += weight * count as f64;
            }
            right[j] = right[j].min(1.0 - payoffs[i][j]);
        }
    }
    Ok(Evaluated {
        solution,
        worst_case: [left, right],
        outcomes,
    })
}

pub(super) struct Context<'a> {
    pub descriptions: &'a [Vec<ActionDescription>; 2],
    pub lineups: &'a [ReserveLineup],
    pub config: &'a SearchConfig,
}

impl Context<'_> {
    pub(super) fn build<'a>(
        &self,
        subgame: &Subgame,
        deadline: Option<Instant>,
        get_cell: impl Fn(usize, usize) -> &'a Cell,
    ) -> Result<Provisional> {
        let mut lineups = self.lineups.to_vec();
        let mut col = 0;
        for (lineup, group) in lineups.iter_mut().zip(&subgame.groups) {
            lineup.first_action = col;
            lineup.action_count = group.len();
            col += group.len();
        }
        let prior = if lineups.is_empty() {
            vec![1.0]
        } else {
            lineups.iter().map(|lineup| lineup.probability).collect()
        };
        let reindex = |(index, mut action): (usize, ActionDescription)| {
            action.index = index;
            action
        };
        let actions = [
            subgame
                .rows
                .iter()
                .map(|&i| self.descriptions[0][i].clone())
                .enumerate()
                .map(reindex)
                .collect(),
            subgame
                .groups
                .iter()
                .flatten()
                .map(|&i| self.descriptions[1][i].clone())
                .enumerate()
                .map(reindex)
                .collect(),
        ];
        let evaluated = evaluate(subgame, &prior, &self.config.solver, deadline, get_cell)?;
        Ok(Provisional {
            actions,
            solution: evaluated.solution,
            lineups,
            worst_case: evaluated.worst_case,
            outcomes: evaluated.outcomes,
        })
    }
}

impl Provisional {
    pub(super) fn pairs(&self) -> usize {
        self.actions[0].len() * self.actions[1].len()
    }
}
