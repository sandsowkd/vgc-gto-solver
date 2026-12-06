//! Adversarial two-decision sampling for positions that passed a fixed policy.
use clap::Parser;
use ninjask::{Battle, rng::Rng, state::SlotChoice};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use vgc_gto_solver::{
    Result,
    actions::{self, JointAction},
    battle::Position,
    data,
    policy::{Policy, PolicyKind},
};

#[derive(Parser)]
struct Args {
    input: PathBuf,
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(1..=32))]
    seeds: u32,
    /// Compare every legal opening, including deliberate ally targets and setup.
    #[arg(long)]
    all_openings: bool,
}

#[derive(Deserialize)]
struct Candidate {
    id: String,
    position: Position,
    choices: Vec<String>,
}

#[derive(Serialize)]
struct Row {
    choice: String,
    passed: bool,
    replies_checked: usize,
    both_foes_alive: usize,
    solo_protect_seen: usize,
    immediate_wins: usize,
    blocker: Option<(String, u32)>,
}

fn play(b: &Battle, row: &JointAction, reply: &JointAction, seed: u32) -> Battle {
    let mut next = b.clone();
    next.rng = Rng::new(u64::from(seed));
    actions::apply(&mut next, [row.clone(), reply.clone()]);
    next
}

fn legal(b: &Battle, side: usize) -> Result<Vec<JointAction>> {
    assert!(b.sides.iter().all(|s| s.choice.is_none()));
    let mut choices = actions::legal(b, side);
    if !choices.is_empty() {
        let action = PolicyKind::Tactical.choose(b, side, &mut Rng::new(0))?;
        let i = choices.iter().position(|c| *c == action).unwrap();
        choices.swap(0, i);
    }
    Ok(choices)
}

fn is_solo_protection(b: &Battle, c: &JointAction) -> bool {
    b.sides[1].pokemon_left == 1
        && c.iter().enumerate().any(|(i, option)| {
            let SlotChoice::Move { slot, .. } = option else {
                return false;
            };
            b.sides[1].mons[i].moves.get(*slot).is_some_and(|m| {
                matches!(
                    data::id(&b.dex.mv(m.id).name).as_str(),
                    "protect" | "detect"
                )
            })
        })
}

fn allows_finish(b: &Battle, seeds: u32) -> Result<Option<bool>> {
    if b.ended {
        return Ok((b.winner == Some(0)).then_some(false));
    }
    let replies = legal(b, 1)?;
    let protect: Vec<_> = replies.iter().map(|c| is_solo_protection(b, c)).collect();
    for row in legal(b, 0)? {
        let mut used_tail = false;
        let mut viable = true;
        for (reply, &is_protect) in replies.iter().zip(&protect) {
            for seed in 0..seeds {
                let next = play(b, &row, reply, seed);
                if next.ended && next.winner == Some(0) {
                    continue;
                }
                if is_protect && !next.ended && next.sides[1].pokemon_left == 1 {
                    used_tail = true;
                    continue;
                }
                viable = false;
                break;
            }
            if !viable {
                break;
            }
        }
        if viable {
            return Ok(Some(used_tail));
        }
    }
    Ok(None)
}

fn run(input: &Candidate, args: &Args) -> Result<serde_json::Value> {
    let b = input.position.build()?;
    assert!(
        b.sides.iter().all(|s| s.pokemon_left == 2
            && s.mons.iter().filter(|m| m.hp > 0 && !m.fainted).count() == 2)
    );
    let own = legal(&b, 0)?;
    let replies = legal(&b, 1)?;
    assert!(
        [&own, &replies]
            .into_iter()
            .flatten()
            .flatten()
            .all(|a| !matches!(a, SlotChoice::Switch { .. }))
    );
    let greedy = PolicyKind::Greedy.choose(&b, 0, &mut Rng::new(0))?;
    let greedy_choice = b.choice_string(&greedy);
    let mut output = Vec::new();
    for row in own.iter().filter(|a| {
        args.all_openings || **a == greedy || input.choices.contains(&b.choice_string(a))
    }) {
        let mut result = Row {
            choice: b.choice_string(row),
            passed: true,
            replies_checked: 0,
            both_foes_alive: 0,
            solo_protect_seen: 0,
            immediate_wins: 0,
            blocker: None,
        };
        'replies: for reply in &replies {
            for seed in 0..args.seeds {
                let first = play(&b, row, reply, seed);
                result.replies_checked += 1;
                result.both_foes_alive += usize::from(first.sides[1].pokemon_left == 2);
                result.immediate_wins += usize::from(first.ended && first.winner == Some(0));
                if let Some(stall) = allows_finish(&first, args.seeds)? {
                    result.solo_protect_seen += usize::from(stall);
                } else {
                    result.passed = false;
                    result.blocker = Some((b.choice_string(reply), seed));
                    break 'replies;
                }
            }
        }
        output.push(result);
    }
    Ok(serde_json::json!({
        "id":input.id, "greedy":greedy_choice, "rows":output,
        "player_one_actions":own.len(), "player_two_actions":replies.len(), "seeds_per_transition":args.seeds,
        "all_openings":args.all_openings,
    }))
}

fn main() -> Result<()> {
    let args = Args::parse();
    let contents = fs::read_to_string(&args.input).map_err(|e| e.to_string())?;
    let candidates: Vec<Candidate> = contents
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()
        .map_err(|e| e.to_string())?;
    for chunk in candidates.chunks(16) {
        let rows: Vec<_> = chunk.par_iter().map(|c| run(c, &args)).collect();
        for row in rows {
            println!("{}", row?);
        }
    }
    Ok(())
}
