//! Exhaustively verify a prescribed three-decision line, including every opponent reply.
use ninjask::{Battle, EnumerationMode};
use serde::Serialize;
use vgc_gto_solver::{Result, actions, battle::Position};

#[derive(Default, Serialize)]
struct Work {
    action_pairs: usize,
    terminal_leaves: usize,
}

fn value(
    battle: &Battle,
    script: &[&str],
    first_reply: Option<&str>,
    work: &mut Work,
) -> Result<f64> {
    if battle.ended {
        work.terminal_leaves += 1;
        return Ok(if battle.winner == Some(0) { 1.0 } else { 0.0 });
    }
    let Some((choice, remaining)) = script.split_first() else {
        return Err("Nonterminal leaf: the proposed line was not proved".into());
    };
    let row = actions::legal(battle, 0)
        .into_iter()
        .find(|action| battle.choice_string(action) == *choice)
        .ok_or_else(|| format!("Illegal prescribed choice: {choice}"))?;
    let columns = actions::legal(battle, 1)
        .into_iter()
        .filter(|action| first_reply.is_none_or(|choice| battle.choice_string(action) == choice))
        .collect::<Vec<_>>();
    if columns.is_empty() {
        return Err("No opponent replies evaluated".into());
    }
    let mut worst = 1.0_f64;
    for column in columns {
        work.action_pairs += 1;
        let outcomes = battle
            .enumerate_outcomes_within(&row, &column, EnumerationMode::Precise, 100_000)
            .map_err(|error| error.to_string())?;
        let mass: f64 = outcomes.iter().map(|outcome| outcome.probability).sum();
        if (mass - 1.0).abs() > 1e-9 {
            return Err(format!("Incomplete chance mass: {mass}"));
        }
        let mut expected = 0.0;
        for outcome in outcomes {
            expected += outcome.probability / mass * value(&outcome.battle, remaining, None, work)?;
        }
        worst = worst.min(expected);
    }
    Ok(worst)
}

fn run() -> Result<()> {
    let position: Position = serde_json::from_str(include_str!("trick-room-wait.json"))
        .map_err(|error| error.to_string())?;
    let battle = position.build()?;
    let mut safe_work = Work::default();
    let safe = value(
        &battle,
        &["move 3, pass", "move 1, pass", "move 1, pass"],
        None,
        &mut safe_work,
    )?;
    if (safe - 1.0).abs() > 1e-12 {
        return Err(format!(
            "Protect then Earthquake was not a forced win: {safe}"
        ));
    }
    let mut alternatives = Vec::new();
    for (name, choice) in [
        ("Earthquake now", "move 1, pass"),
        ("Iron Head now", "move 2 1, pass"),
    ] {
        let mut work = Work::default();
        let win_probability = value(&battle, &[choice], Some("move 1 1, pass"), &mut work)?;
        if win_probability.abs() > 1e-12 {
            return Err(format!(
                "Alternative unexpectedly survives Low Kick: {name}"
            ));
        }
        alternatives.push(serde_json::json!({"line":name,"reply":"Low Kick","win_probability":win_probability,"work":work}));
    }
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({
        "simulator_commit":vgc_gto_solver::data::SIMULATOR_COMMIT,
        "format":vgc_gto_solver::data::FORMAT,
        "method":"Precise enumeration of every chance outcome and every legal opposing reply at all three decisions; prescribed player-one line, no rollout policy or matrix approximation",
        "line":"Protect, then Earthquake; repeat Earthquake if Tyranitar uses its final Protect",
        "worst_case_win_probability":safe,
        "work":safe_work,
        "alternatives":alternatives
    })).map_err(|error|error.to_string())?);
    Ok(())
}

fn main() {
    run().unwrap();
}
