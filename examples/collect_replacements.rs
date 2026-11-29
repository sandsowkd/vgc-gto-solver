//! Collect replayable, uncontested knockout decisions from seeded policy games.
use clap::Parser;
use ninjask::{
    Battle,
    rng::Rng,
    state::{RequestState, SlotChoice},
};
use serde::Serialize;
use std::{fs, path::PathBuf};
use vgc_gto_solver::{
    actions,
    battle::Position,
    policy::{Policy, PolicyKind},
    rollout::mix,
};

#[derive(Parser)]
struct Args {
    opening: PathBuf,
    #[arg(long, required = true)]
    seed: Vec<u64>,
    /// Collect decisions for this original team, across both policy assignments.
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=2))]
    player: Option<u8>,
    /// Require every legal choice to replace the same single active slot.
    #[arg(long)]
    single_slot: bool,
}

#[derive(Serialize)]
struct Replacement {
    player: usize,
    turn: u32,
    choices: Vec<String>,
    position: Position,
}

#[derive(Serialize)]
struct Game {
    seed: u64,
    policies: [PolicyKind; 2],
    decisions: usize,
    status: &'static str,
    replacement: Option<Replacement>,
}

fn single_switch_slot(action: &[SlotChoice]) -> Option<usize> {
    let mut slots = action
        .iter()
        .enumerate()
        .filter_map(|(slot, choice)| matches!(choice, SlotChoice::Switch { .. }).then_some(slot));
    let slot = slots.next()?;
    slots.next().is_none().then_some(slot)
}

fn replacement_choices(battle: &Battle, args: &Args) -> Option<(usize, Vec<String>)> {
    if battle.request != RequestState::Switch || !battle.queue.is_empty() {
        return None;
    }
    let side = match [battle.side_needs_choice(0), battle.side_needs_choice(1)] {
        [true, false] => 0,
        [false, true] => 1,
        _ => return None,
    };
    if args
        .player
        .is_some_and(|player| usize::from(player) != side + 1)
        || battle.sides[side].revival.iter().any(|&revive| revive)
    {
        return None;
    }
    let actions = actions::legal(battle, side);
    if actions.len() < 2 {
        return None;
    }
    if args.single_slot {
        let slot = single_switch_slot(&actions[0])?;
        if actions
            .iter()
            .any(|action| single_switch_slot(action) != Some(slot))
        {
            return None;
        }
    }
    let choices = actions.iter().map(|action| battle.choice_string(action));
    Some((side, choices.collect()))
}

fn collect(
    opening: &Position,
    seed: u64,
    policies: [PolicyKind; 2],
    args: &Args,
) -> vgc_gto_solver::Result<Game> {
    let mut position = opening.clone();
    position.seed = seed;
    let mut battle = position.build()?;
    let mut rngs = [Rng::new(mix(seed ^ 0xa1)), Rng::new(mix(seed ^ 0xb2))];
    let mut game = Game {
        seed,
        policies,
        decisions: 0,
        status: "capped",
        replacement: None,
    };
    while !battle.ended && game.decisions < 128 {
        if let Some((side, choices)) = replacement_choices(&battle, args) {
            let replayed = position.build()?;
            if replayed.state_key() != battle.state_key()
                || replayed.rng.clone().next_u64() != battle.rng.clone().next_u64()
            {
                return Err("replacement replay did not reproduce the battle".into());
            }
            game.status = "collected";
            game.replacement = Some(Replacement {
                player: side + 1,
                turn: battle.turn,
                choices,
                position,
            });
            break;
        }
        let actions = [
            policies[0].choose(&battle, 0, &mut rngs[0])?,
            policies[1].choose(&battle, 1, &mut rngs[1])?,
        ];
        position.replay.push(
            actions
                .each_ref()
                .map(|action| battle.choice_string(action)),
        );
        actions::apply(&mut battle, actions);
        game.decisions += 1;
    }
    if battle.ended {
        game.status = "ended_without_replacement";
    }
    Ok(game)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let opening: Position = serde_json::from_slice(&fs::read(&args.opening)?)?;
    if opening.projection.is_some()
        || opening.reference_seed.is_some()
        || !opening.replay.is_empty()
    {
        return Err("expected a fresh team position".into());
    }
    let mut games = Vec::new();
    use PolicyKind::{Greedy, Tactical};
    for &seed in &args.seed {
        for policies in [[Greedy, Tactical], [Tactical, Greedy]] {
            games.push(collect(&opening, seed, policies, &args)?);
        }
    }
    println!("{}", serde_json::to_string_pretty(&games)?);
    Ok(())
}
