use super::{ApiError, ApiResult, App, CancelOnDrop, unique_species};
use crate::{
    battle::{Pokemon, checked_set_in},
    control::Control,
    data::Regulation,
    matrix::{
        SamplingConfig,
        breadth::{self, Coverage, Plan, Subgame},
    },
    rollout,
    search::provisional,
    solver::{Algorithm, SolverConfig},
};
use axum::{Json, extract::State, http::StatusCode};
use ninjask::{Battle, rng::Rng};
use serde::{Deserialize, Serialize};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    #[serde(default)]
    regulation: Regulation,
    rosters: [[Pokemon; 6]; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Selection {
    leads: [usize; 2],
    reserves: [usize; 2],
}

impl Selection {
    fn order(self) -> Vec<usize> {
        self.leads.into_iter().chain(self.reserves).collect()
    }
}

fn selections() -> Vec<Selection> {
    let pairs: Vec<_> = (0..6)
        .flat_map(|i| (i + 1..6).map(move |j| [i, j]))
        .collect();
    let options: Vec<_> = pairs
        .iter()
        .map(|&leads| {
            pairs
                .iter()
                .filter(|reserve| !reserve.iter().any(|idx| leads.contains(idx)))
                .map(|&reserves| Selection { leads, reserves })
                .collect::<Vec<_>>()
        })
        .collect();
    // Cycle through every lead pair before repeating one with a different bench.
    let mut result = Vec::with_capacity(90);
    for round in 0..6 {
        for (i, choices) in options.iter().enumerate() {
            result.push(choices[(round + i) % choices.len()]);
        }
    }
    result
}

#[derive(Serialize)]
pub(super) struct Report {
    coverage: Coverage,
    provisional: bool,
    evaluated_choices: [usize; 2],
    strategies: [Vec<Recommendation>; 2],
}

#[derive(Serialize)]
struct Recommendation {
    selection: Selection,
    frequency: f64,
    utility: f64,
    worst_case: f64,
}

pub(super) async fn solve(
    State(app): State<App>,
    Json(request): Json<Request>,
) -> ApiResult<Report> {
    let permit = app.permits.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "A solve is already running. Cancel it or wait.".into(),
        )
    })?;
    let control = Arc::new(Control::default());
    let guard = CancelOnDrop(control.clone());
    let report = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        evaluate(request, app.threads.min(4), &control)
    })
    .await
    .map_err(|e| e.to_string())??;
    drop(guard);
    Ok(Json(report))
}

fn evaluate(request: Request, threads: usize, control: &Control) -> crate::Result<Report> {
    let start = Instant::now();
    let deadline = start + Duration::from_secs(29);
    let sampling_deadline = start + Duration::from_millis(27_600);
    let dex = request.regulation.dex();
    let mut sets = [Vec::with_capacity(6), Vec::with_capacity(6)];
    for (side, roster) in request.rosters.iter().enumerate() {
        unique_species(&dex, roster).map_err(|e| format!("Player {}: {e}", side + 1))?;
        let mut items = rustc_hash::FxHashSet::default();
        for mon in roster {
            let set = checked_set_in(mon, request.regulation)
                .map_err(|e| format!("Player {} {}: {e}", side + 1, mon.species))?;
            if let Some(item) = set.item
                && !items.insert(item)
            {
                return Err(format!("Player {} has duplicate held items", side + 1));
            }
            sets[side].push(set);
        }
    }
    let mut lobby = Battle::from_sets_rng(dex, [&sets[0], &sets[1]], ["p1", "p2"], Rng::new(1));
    lobby.log_enabled = false;
    lobby.log.clear();
    let picks = selections();
    let order: Vec<_> = picks.iter().map(|&pick| pick.order()).collect();
    let plan = Plan {
        rows: (0..picks.len()).collect(),
        groups: vec![(0..picks.len()).collect()],
    };
    let sampling = SamplingConfig {
        threads,
        samples_per_cell: 3,
        ..Default::default()
    };
    let (estimate, coverage, partial) = breadth::sample(
        &plan,
        &sampling,
        Some(sampling_deadline),
        Some(control),
        |row, col, seed| {
            let mut root = lobby.clone();
            root.rng = Rng::new(rollout::mix(seed ^ 0x6472616674));
            root.choose_team(0, order[row].clone());
            root.choose_team(1, order[col].clone());
            rollout::play_controlled(
                &root,
                None,
                sampling.policies,
                seed,
                sampling.max_turns,
                Some(sampling_deadline),
                Some(control),
            )
        },
        |_| Ok(()),
    )?;
    let is_provisional = estimate.payoff.is_none();
    let subgame = if is_provisional {
        partial
    } else {
        Some(Subgame {
            rows: plan.rows,
            groups: plan.groups,
        })
    };
    let Some(subgame) = subgame else {
        return Ok(Report {
            coverage,
            provisional: true,
            evaluated_choices: [0, 0],
            strategies: [Vec::new(), Vec::new()],
        });
    };
    let config = SolverConfig {
        algorithm: Algorithm::AlternatingRmPlus,
        ..Default::default()
    };
    let evaluated = provisional::evaluate(&subgame, &[1.0], &config, Some(deadline), |r, c| {
        &estimate.cells[r][c]
    })?;
    let options = [&subgame.rows, &subgame.groups[0]];
    let probs = [&evaluated.solution.player1, &evaluated.solution.player2];
    let values = [
        &evaluated.solution.player1_action_values,
        &evaluated.solution.player2_action_values_in_player1_utility,
    ];
    let strategies = std::array::from_fn(|side| {
        let mut recommendations: Vec<_> = options[side]
            .iter()
            .enumerate()
            .map(|(i, &index)| Recommendation {
                selection: picks[index],
                frequency: probs[side][i],
                utility: if side == 0 {
                    values[side][i]
                } else {
                    1.0 - values[side][i]
                },
                worst_case: evaluated.worst_case[side][i],
            })
            .collect();
        recommendations.sort_by(|a, b| {
            b.frequency
                .total_cmp(&a.frequency)
                .then(b.utility.total_cmp(&a.utility))
        });
        recommendations
    });
    Ok(Report {
        coverage,
        provisional: is_provisional,
        evaluated_choices: options.map(Vec::len),
        strategies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_covers_all_pick_four_lineups_and_leads() {
        let picks = selections();
        assert_eq!(picks.len(), 90);
        let unique: std::collections::HashSet<_> = picks.iter().map(|p| p.order()).collect();
        assert_eq!(unique.len(), 90);
        assert!(unique.iter().all(|p| {
            p.iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len()
                == 4
        }));
        assert_eq!(
            picks[..15]
                .iter()
                .map(|p| p.leads)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            15
        );
    }
}
