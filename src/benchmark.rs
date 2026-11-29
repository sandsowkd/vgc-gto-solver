//! Measured microbenchmarks and side-swapped paired policy matches.
use crate::{
    actions,
    battle::Position,
    policy::{Policy, PolicyKind},
    rollout,
};
use ninjask::{
    Battle,
    dex::types::NO_TYPE,
    rng::Rng,
    state::{Mon, RequestState, SlotChoice},
};
use serde::{Deserialize, Serialize};
use std::{hint::black_box, time::Instant};

#[derive(Serialize)]
pub struct Microbench {
    pub iterations: u64,
    pub clone_ns: f64,
    pub joint_enumeration_ns: f64,
    pub battles: u64,
    pub completed_battles: u64,
    pub truncated_battles: u64,
    pub turns: u64,
    pub battles_per_second: f64,
    pub turns_per_second: f64,
    pub matrix_iterations_per_second: f64,
    pub policy: PolicyKind,
}

pub fn micro(
    position: &Position,
    iterations: u64,
    games: u64,
    policy: PolicyKind,
) -> crate::Result<Microbench> {
    if iterations == 0 || games == 0 {
        return Err("benchmark iterations and games must be positive".into());
    }
    let root = position.build()?;
    let t = Instant::now();
    for _ in 0..iterations {
        black_box(root.clone());
    }
    let clone_ns = t.elapsed().as_nanos() as f64 / iterations as f64;
    let t = Instant::now();
    for _ in 0..iterations {
        black_box(actions::legal(&root, 0));
        black_box(actions::legal(&root, 1));
    }
    let enumeration_ns = t.elapsed().as_nanos() as f64 / iterations as f64;
    let t = Instant::now();
    let mut turns = 0;
    let mut completed = 0;
    for g in 0..games {
        let r = rollout::play(&root, None, [policy; 2], rollout::mix(g), 256, None)?;
        turns += u64::from(r.turns);
        completed += u64::from(r.utility.is_some());
    }
    let seconds = t.elapsed().as_secs_f64();
    let config = crate::solver::SolverConfig {
        iterations: 100_000,
        tolerance: 0.0,
        ..Default::default()
    };
    let t = Instant::now();
    let s = crate::solver::solve(&[vec![0.7, 0.2, 0.8], vec![0.1, 0.9, 0.3]], &config)?;
    let solver_seconds = t.elapsed().as_secs_f64();
    Ok(Microbench {
        iterations,
        clone_ns,
        joint_enumeration_ns: enumeration_ns,
        battles: games,
        completed_battles: completed,
        truncated_battles: games - completed,
        turns,
        battles_per_second: games as f64 / seconds,
        turns_per_second: turns as f64 / seconds,
        matrix_iterations_per_second: s.iterations as f64 / solver_seconds,
        policy,
    })
}

#[derive(Serialize)]
pub struct MatchResult {
    pub policy_a: Agent,
    pub policy_b: Agent,
    pub solver_samples_per_cell: u64,
    pub seed: u64,
    pub side_swapped_pairs: u64,
    pub games: u64,
    pub wins: u64,
    pub losses: u64,
    pub draws: u64,
    pub truncated: u64,
    pub utility: Option<f64>,
    /// Hoeffding interval over independent pair averages (within-pair seeds are shared).
    pub paired_utility_interval_95: [f64; 2],
    /// Agent A's utility in the two side assignments for each seed, in seed order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_utilities: Option<Vec<[Option<f64>; 2]>>,
    #[serde(flatten)]
    pub entry_probes: EntryProbeCounts,
    pub runtime_ms: f64,
}

#[derive(Default, Serialize)]
pub struct EntryProbeCounts {
    #[serde(skip_serializing_if = "is_zero")]
    pub entry_turn_decisions: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub entry_only_decisions: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub entry_only_separations: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryHorizon {
    Entry,
    Turn,
}

fn is_zero(count: &u64) -> bool {
    *count == 0
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Agent {
    Random,
    Greedy,
    Tactical,
    ReplacementLookahead,
    ReplacementMatchup,
    ReplacementEntryTurn,
    ReplacementEntryOnly,
    Solver,
}

fn choose(
    agent: Agent,
    b: &Battle,
    side: usize,
    rng: &mut Rng,
    solver_samples: u64,
    entry_probes: &mut EntryProbeCounts,
) -> crate::Result<actions::JointAction> {
    match agent {
        Agent::Random => PolicyKind::Random.choose(b, side, rng),
        Agent::Greedy => PolicyKind::Greedy.choose(b, side, rng),
        Agent::Tactical => PolicyKind::Tactical.choose(b, side, rng),
        Agent::ReplacementLookahead => replacement_lookahead(b, side, rng),
        Agent::ReplacementMatchup => replacement_matchup(b, side, rng),
        Agent::ReplacementEntryTurn => {
            replacement_probe(b, side, rng, EntryHorizon::Turn, entry_probes)
        }
        Agent::ReplacementEntryOnly => {
            replacement_probe(b, side, rng, EntryHorizon::Entry, entry_probes)
        }
        Agent::Solver => {
            let own = actions::legal(b, side);
            let seed = rng.next_u64();
            if let [only] = own.as_slice() {
                // Preserve the strategy draw so the next genuine decision uses the same stream.
                rng.next_u32();
                return Ok(only.clone());
            }
            let mut a = [Vec::new(), Vec::new()];
            a[side] = own;
            a[1 - side] = actions::legal(b, 1 - side);
            let config = crate::matrix::SamplingConfig {
                samples_per_cell: solver_samples,
                threads: 1,
                seed,
                ..Default::default()
            };
            let estimate = crate::matrix::estimate(b, &a, &config, None)?;
            let payoff = estimate
                .payoff
                .ok_or("solver evaluation encountered a censored rollout")?;
            let solution = crate::solver::solve(
                &payoff,
                &crate::solver::SolverConfig {
                    iterations: 10_000,
                    tolerance: 0.005,
                    ..Default::default()
                },
            )?;
            let strategy = if side == 0 {
                solution.player1
            } else {
                solution.player2
            };
            let mut u = f64::from(rng.next_u32()) / 4294967296.0;
            for (i, p) in strategy.iter().enumerate() {
                u -= p;
                if u <= 0.0 {
                    return Ok(a[side][i].clone());
                }
            }
            Ok(a[side].last().unwrap().clone())
        }
    }
}

// Benchmark-only candidate. Hold ordinary play fixed to isolate replacement decisions.
fn replacement_lookahead(
    battle: &Battle,
    side: usize,
    rng: &mut Rng,
) -> crate::Result<actions::JointAction> {
    if battle.request != RequestState::Switch || !battle.side_needs_choice(side) {
        return PolicyKind::Greedy.choose(battle, side, rng);
    }
    let legal = actions::legal(battle, side);
    if legal.len() < 2 {
        return PolicyKind::Greedy.choose(battle, side, rng);
    }
    let opponent = 1 - side;
    let replies = actions::legal(battle, opponent);
    if replies.is_empty() {
        return Err("no legal replacement reply".into());
    }
    // Reuse battle seeds and opponent replies across our alternatives.
    let trials = std::array::from_fn::<_, 4, _>(|_| {
        (rng.next_u64(), rng.random(replies.len() as u32) as usize)
    });
    let mut best = f64::NEG_INFINITY;
    let mut tied = Vec::new();
    for (index, action) in legal.iter().enumerate() {
        let mut total = 0.0;
        for (seed, reply) in trials {
            let mut first = [Vec::new(), Vec::new()];
            first[side].clone_from(action);
            first[opponent].clone_from(&replies[reply]);
            let trial =
                rollout::play(battle, Some(first), [PolicyKind::Greedy; 2], seed, 64, None)?;
            let Some(value) = trial.utility else {
                // Compare complete, equal-size samples. A cutoff is not a draw.
                return PolicyKind::Greedy.choose(battle, side, rng);
            };
            total += if side == 0 { value } else { 1.0 - value };
        }
        if total > best {
            best = total;
            tied.clear();
        }
        if total == best {
            tied.push(index);
        }
    }
    Ok(legal[tied[rng.random(tied.len() as u32) as usize]].clone())
}

// Static move pressure in arbitrary integer units. Benchmark outcomes still use terminal utility.
fn type_pressure(battle: &Battle, attacker: &Mon, target: &Mon) -> i32 {
    attacker
        .moves
        .iter()
        .filter(|slot| slot.pp > 0)
        .map(|slot| {
            let mv = battle.dex.mv(slot.id);
            if mv.type_ == NO_TYPE
                || mv.base_power == 0
                || target
                    .types
                    .iter()
                    .any(|&ty| battle.dex.is_immune(mv.type_, ty))
            {
                return 0;
            }
            let exponent: i32 = target
                .types
                .iter()
                .map(|&ty| battle.dex.effectiveness_exp(mv.type_, ty))
                .sum();
            let stab = if attacker.types.contains(&mv.type_) {
                3
            } else {
                2
            };
            (i32::from(mv.base_power) * stab) << (2 + exponent)
        })
        .max()
        .unwrap_or(0)
}

fn replacement_matchup(
    battle: &Battle,
    side: usize,
    rng: &mut Rng,
) -> crate::Result<actions::JointAction> {
    if battle.request != RequestState::Switch
        || !battle.side_needs_choice(side)
        || battle.sides[side].revival.iter().any(|&revive| revive)
    {
        return PolicyKind::Greedy.choose(battle, side, rng);
    }
    let legal = actions::legal(battle, side);
    if legal.len() < 2 {
        return PolicyKind::Greedy.choose(battle, side, rng);
    }
    let team = &battle.sides[side];
    let opponents = &battle.sides[1 - side];
    let foes = &opponents.mons[..opponents.n_active.min(opponents.mons.len())];
    let mut scores = vec![None::<i32>; team.mons.len()];
    let mut best = i32::MIN;
    let mut tied = Vec::new();
    for (index, action) in legal.iter().enumerate() {
        let score: i32 = action
            .iter()
            .filter_map(|slot| {
                let SlotChoice::Switch { index } = *slot else {
                    return None;
                };
                let incoming = &team.mons[index];
                Some(*scores[index].get_or_insert_with(|| {
                    foes.iter()
                        .filter(|foe| foe.is_active && !foe.fainted)
                        .map(|foe| {
                            type_pressure(battle, incoming, foe)
                                - type_pressure(battle, foe, incoming)
                        })
                        .sum()
                }))
            })
            .sum();
        if score > best {
            best = score;
            tied.clear();
        }
        if score == best {
            tied.push(index);
        }
    }
    Ok(legal[tied[rng.random(tied.len() as u32) as usize]].clone())
}

// Evaluate an uncontested entry, optionally followed by one engine-legal joint turn.
fn replacement_probe(
    battle: &Battle,
    side: usize,
    rng: &mut Rng,
    horizon: EntryHorizon,
    counts: &mut EntryProbeCounts,
) -> crate::Result<actions::JointAction> {
    if battle.request != RequestState::Switch
        || !battle.side_needs_choice(side)
        || battle.side_needs_choice(1 - side)
        || !battle.queue.is_empty()
        || battle.sides[side].revival.iter().any(|&revive| revive)
    {
        return replacement_matchup(battle, side, rng);
    }
    let legal = actions::legal(battle, side);
    if legal.len() < 2 {
        return replacement_matchup(battle, side, rng);
    }

    // Spend one draw from the real policy stream, just like the static policy.
    // Each hypothetical branch uses common seeds independent of combat's RNG.
    let mut tie_break = rng.clone();
    let seed = u64::from(rng.next_u32());
    let mut best = f64::NEG_INFINITY;
    let mut tied = Vec::new();
    for (index, action) in legal.iter().enumerate() {
        let mut probe = battle.clone();
        probe.rng = Rng::new(rollout::mix(seed));
        let mut first = [Vec::new(), Vec::new()];
        first[side].clone_from(action);
        actions::apply(&mut probe, first);
        if !probe.ended && probe.request != RequestState::Move {
            return replacement_matchup(battle, side, &mut tie_break);
        }
        if !probe.ended && horizon == EntryHorizon::Turn {
            let a =
                PolicyKind::Greedy.choose(&probe, 0, &mut Rng::new(rollout::mix(seed ^ 0xa1)))?;
            let b =
                PolicyKind::Greedy.choose(&probe, 1, &mut Rng::new(rollout::mix(seed ^ 0xb2)))?;
            actions::apply(&mut probe, [a, b]);
        }
        let score = if probe.ended {
            match probe.winner {
                Some(winner) if winner == side => f64::INFINITY,
                Some(_) => f64::NEG_INFINITY,
                None => 0.0,
            }
        } else if horizon == EntryHorizon::Entry {
            // Fixed-point fractions make equal material compare equally after roster reordering.
            let remaining = |s: usize| {
                probe.sides[s]
                    .mons
                    .iter()
                    .filter(|mon| !mon.fainted)
                    .map(|mon| i64::from(mon.hp) * 1_000_000 / i64::from(mon.maxhp.max(1)))
                    .sum::<i64>()
            };
            (remaining(side) - remaining(1 - side)) as f64
        } else {
            let remaining = |s: usize| {
                probe.sides[s]
                    .mons
                    .iter()
                    .filter(|mon| !mon.fainted)
                    .map(|mon| f64::from(mon.hp) / f64::from(mon.maxhp.max(1)))
                    .sum::<f64>()
            };
            remaining(side) - remaining(1 - side)
        };
        if score > best {
            best = score;
            tied.clear();
        }
        if score == best {
            tied.push(index);
        }
    }
    match horizon {
        EntryHorizon::Turn => counts.entry_turn_decisions += 1,
        EntryHorizon::Entry => {
            counts.entry_only_decisions += 1;
            if tied.len() == legal.len() {
                return replacement_matchup(battle, side, &mut tie_break);
            }
            counts.entry_only_separations += 1;
        }
    }
    Ok(legal[tied[tie_break.random(tied.len() as u32) as usize]].clone())
}

fn agent_game(
    root: &Battle,
    agents: [Agent; 2],
    seed: u64,
    solver_samples: u64,
    entry_probes: &mut EntryProbeCounts,
) -> crate::Result<Option<f64>> {
    let mut b = root.clone();
    b.rng = Rng::new(rollout::mix(seed));
    let mut rng = [
        Rng::new(rollout::mix(seed ^ 0xa1)),
        Rng::new(rollout::mix(seed ^ 0xb2)),
    ];
    let start = b.turn;
    let mut decisions = 0;
    while !b.ended && b.turn.saturating_sub(start) < 256 && decisions < 1024 {
        let a = choose(agents[0], &b, 0, &mut rng[0], solver_samples, entry_probes)?;
        let c = choose(agents[1], &b, 1, &mut rng[1], solver_samples, entry_probes)?;
        actions::apply(&mut b, [a, c]);
        decisions += 1;
    }
    Ok(b.ended.then_some(match b.winner {
        Some(0) => 1.0,
        Some(_) => 0.0,
        None => 0.5,
    }))
}

pub fn matches(
    position: &Position,
    a: Agent,
    b: Agent,
    pairs: u64,
    seed: u64,
    solver_samples: u64,
) -> crate::Result<MatchResult> {
    matches_with_pairs(position, a, b, pairs, seed, solver_samples, false)
}

pub fn matches_with_pairs(
    position: &Position,
    a: Agent,
    b: Agent,
    pairs: u64,
    seed: u64,
    solver_samples: u64,
    record_pairs: bool,
) -> crate::Result<MatchResult> {
    if pairs == 0 || solver_samples == 0 {
        return Err("pairs and solver_samples must be positive".into());
    }
    let root = position.build()?;
    let start = Instant::now();
    let (mut wins, mut losses, mut draws, mut truncated) = (0, 0, 0, 0);
    // Swap policy assignments instead of mutating battle-side bookkeeping.
    // This gives policy A one game with each team on the same initial board.
    let mut pair_utilities = record_pairs.then(Vec::new);
    let mut entry_probes = EntryProbeCounts::default();
    for pair in 0..pairs {
        let mut scores = [None; 2];
        for (score, swap) in scores.iter_mut().zip([false, true]) {
            let policies = if swap { [b, a] } else { [a, b] };
            let result = agent_game(
                &root,
                policies,
                rollout::mix(seed ^ pair),
                solver_samples,
                &mut entry_probes,
            )?;
            *score = result.map(|u| if swap { 1.0 - u } else { u });
            match *score {
                Some(1.0) => wins += 1,
                Some(0.0) => losses += 1,
                Some(_) => draws += 1,
                None => truncated += 1,
            }
        }
        if let Some(record) = &mut pair_utilities {
            record.push(scores);
        }
    }
    let count = 2 * pairs;
    let low = (wins as f64 + 0.5 * draws as f64) / count as f64;
    let high = low + truncated as f64 / count as f64;
    let radius = (40.0_f64.ln() / (2.0 * pairs as f64)).sqrt();
    Ok(MatchResult {
        policy_a: a,
        policy_b: b,
        solver_samples_per_cell: solver_samples,
        seed,
        side_swapped_pairs: pairs,
        games: count,
        wins,
        losses,
        draws,
        truncated,
        utility: (truncated == 0).then_some(low),
        paired_utility_interval_95: [(low - radius).max(0.0), (high + radius).min(1.0)],
        pair_utilities,
        entry_probes,
        runtime_ms: start.elapsed().as_secs_f64() * 1000.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_only_ties_without_hazards_and_uses_engine_rock_damage() {
        let mut position: Position =
            serde_json::from_str(include_str!("../examples/four-v-four.json")).unwrap();
        let rotom = &mut position.teams.as_mut().unwrap()[0][1];
        rotom.hp = Some(1);
        rotom.item = None;
        position.seed = 1;
        position
            .replay
            .push(["switch 3, move 1 1".into(), "move 4, move 1 2".into()]);
        let mut battle = position.build().unwrap();
        let mut counts = EntryProbeCounts::default();
        let mut rng = Rng::new(1);
        let fallback = replacement_matchup(&battle, 0, &mut rng.clone()).unwrap();
        let choice =
            replacement_probe(&battle, 0, &mut rng, EntryHorizon::Entry, &mut counts).unwrap();
        assert_eq!(choice, fallback);
        assert_eq!(counts.entry_only_decisions, 1);
        assert_eq!(counts.entry_only_separations, 0);

        battle.sides[0].conds.stealth_rock = true;
        let before = battle.projection();
        let choice =
            replacement_probe(&battle, 0, &mut rng, EntryHorizon::Entry, &mut counts).unwrap();
        assert_eq!(battle.choice_string(&choice), "pass, switch 3");
        assert_eq!(counts.entry_only_decisions, 2);
        assert_eq!(counts.entry_only_separations, 1);
        assert_eq!(battle.projection(), before);
    }
}
