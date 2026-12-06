//! Research-only miner for replayed, sourced Regulation M-C positions.
use clap::Parser;
use ninjask::{
    Battle,
    dex::types::Category,
    rng::Rng,
    state::{RequestState, SlotChoice},
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use vgc_gto_solver::{
    Result,
    actions::{self, JointAction},
    battle::Position,
    data,
    policy::{Policy, PolicyKind},
    rollout,
};

#[derive(Parser)]
struct Args {
    /// Directory containing the pinned VGCPastes pool and parallel ID file.
    pool: PathBuf,
    #[arg(long, default_value_t = 1024)]
    games: usize,
    #[arg(long, default_value_t = 20261206)]
    seed: u64,
    /// In history generation, exclude direct damaging moves aimed at partners.
    #[arg(long)]
    clean_history: bool,
    /// Force a sourced P1 set carrying this move into the four-mon selection.
    /// Screen the reached board only while a P1 survivor still carries it.
    #[arg(long)]
    focus_move: Option<String>,
}

struct Team {
    id: String,
    sets: Vec<String>,
}

/// Rank-only groupings can hide the leading form. The separate allowlist
/// requires the corresponding stone where October item usage identifies it.
fn eligible_set(set: &str) -> bool {
    let fields: Vec<_> = set.split('|').collect();
    let species = data::id(if fields[1].is_empty() {
        fields[0]
    } else {
        fields[1]
    });
    let item = data::id(fields[2]);
    let needed_stone = match species.as_str() {
        "raichu" => "raichunitey",
        "charizard" => "charizarditey",
        "salamence" => "salamencite",
        "golisopod" => "golisopite",
        "tyranitar" => "tyranitarite",
        "staraptor" => "staraptite",
        "gengar" => "gengarite",
        "froslass" => "froslassite",
        "dragonite" => "dragoninite",
        "metagross" => "metagrossite",
        "garchomp" if item == "garchompitez" => "garchompitez",
        // Follow Me (female-only here) accounts for 69.16% of Indeedee's
        // grouped usage. The published physical Basculegion sets are male.
        "rillaboom" | "sneasler" | "incineroar" | "garchomp" | "indeedeef" | "kingambit"
        | "archaludon" | "basculegion" | "farigiraf" | "pelipper" | "gholdengo" | "volcarona"
        | "whimsicott" | "milotic" | "sylveon" | "sinistcha" | "politoed" | "excadrill"
        | "grimmsnarl" | "venusaur" | "kommoo" | "primarina" | "torkoal" | "armarouge" => "",
        _ => return false,
    };
    let dex = data::dex();
    let stone = dex
        .item_id(&item)
        .is_some_and(|id| !dex.item(id).mega_stone.is_empty());
    if stone {
        item == needed_stone
    } else {
        needed_stone.is_empty()
    }
}

fn teams(path: &std::path::Path) -> Result<Vec<Team>> {
    let sets = fs::read_to_string(path.join("vgcpastes-regmc.txt")).map_err(|e| e.to_string())?;
    let ids =
        fs::read_to_string(path.join("vgcpastes-regmc.txt.ids")).map_err(|e| e.to_string())?;
    if sets.lines().count() != ids.lines().count() {
        return Err("published pool and team ID list differ in length".into());
    }
    Ok(sets
        .lines()
        .zip(ids.lines())
        .filter_map(|(packed, id)| {
            let sets: Vec<_> = packed
                .split(']')
                .filter(|set| {
                    let fields: Vec<_> = set.split('|').collect();
                    fields.len() > 6
                        && fields[4].split(',').count() == 4
                        && fields[6].bytes().any(|c| matches!(c, b'1'..=b'9'))
                        && ["gardevoir", "machamp", "hawlucha"]
                            .iter()
                            .all(|ban| !fields[..2].iter().any(|name| data::id(name) == *ban))
                })
                .map(str::to_owned)
                .collect();
            (sets.len() >= 4).then(|| Team {
                id: id.into(),
                sets,
            })
        })
        .collect())
}

fn has_move(set: &str, wanted: &str) -> bool {
    set.split('|')
        .nth(4)
        .is_some_and(|moves| moves.split(',').any(|name| data::id(name) == wanted))
}

fn bring(team: &Team, focus_move: Option<&str>, rng: &mut Rng) -> String {
    let mut indexes: Vec<_> = (0..team.sets.len()).collect();
    for i in 0..4 {
        let j = i + rng.random((indexes.len() - i) as u32) as usize;
        indexes.swap(i, j);
    }
    if let Some(wanted) = focus_move
        && !indexes[..4]
            .iter()
            .any(|&i| eligible_set(&team.sets[i]) && has_move(&team.sets[i], wanted))
    {
        let missing = indexes[4..]
            .iter()
            .position(|&i| eligible_set(&team.sets[i]) && has_move(&team.sets[i], wanted))
            .unwrap();
        let selected = rng.random(4) as usize;
        indexes.swap(selected, 4 + missing);
    }
    indexes[..4]
        .iter()
        .map(|&i| team.sets[i].as_str())
        .collect::<Vec<_>>()
        .join("]")
}

fn endgame(b: &Battle) -> bool {
    b.request == RequestState::Move
        && b.sides.iter().all(|side| {
            side.pokemon_left == 2
                && side.mons.iter().filter(|m| m.hp > 0 && !m.fainted).count() == 2
                && side.mons[..2].iter().all(|m| m.hp > 0 && !m.fainted)
        })
}

fn damages_ally(b: &Battle, side: usize, action: &JointAction) -> bool {
    action.iter().enumerate().any(|(i, choice)| {
        if let SlotChoice::Move { slot, target, .. } = choice
            && *target < 0
            && let Some(owned) = b.sides[side].mons[i].moves.get(*slot)
        {
            let mv = b.dex.mv(owned.id);
            // Pollen Puff has a damage category but heals a partner.
            return mv.category != Category::Status && data::id(&mv.name) != "pollenpuff";
        }
        false
    })
}

fn history_choice(b: &Battle, side: usize, clean: bool, rng: &mut Rng) -> Result<JointAction> {
    let random = rng.random(100) < 14;
    if !random {
        let a = PolicyKind::Tactical.choose(b, side, rng)?;
        if !clean || !damages_ally(b, side, &a) {
            return Ok(a);
        }
    } else if !clean {
        return PolicyKind::Random.choose(b, side, rng);
    }
    let safe: Vec<_> = actions::legal(b, side)
        .into_iter()
        .filter(|a| !damages_ally(b, side, a))
        .collect();
    if safe.is_empty() {
        // A locked damaging move can force its old target, so invalidate the
        // entire run rather than silently violate the requested history rule.
        return Err("no history action avoids a direct damaging ally target".into());
    }
    Ok(safe[rng.random(safe.len() as u32) as usize].clone())
}

#[derive(Serialize)]
struct Trial {
    reply: String,
    seed: u64,
    utility: Option<f64>,
    decisions: u32,
}

#[derive(Serialize)]
struct Screen {
    choice: String,
    trials: Vec<Trial>,
    all_replies_sampled: bool,
    max_win_decisions: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    non_ko_root_replies: Option<usize>,
}

fn trial(b: &Battle, row: &JointAction, reply: &JointAction, seed: u64) -> Result<Trial> {
    let result = rollout::play(
        b,
        Some([row.clone(), reply.clone()]),
        [PolicyKind::Tactical, PolicyKind::Tactical],
        seed,
        10,
        None,
    )?;
    Ok(Trial {
        reply: b.choice_string(reply),
        seed,
        utility: result.utility,
        decisions: result.decisions,
    })
}

fn attack_protect(b: &Battle, action: &JointAction) -> bool {
    let mut attack = false;
    let mut protect = false;
    for (i, option) in action.iter().enumerate() {
        if let SlotChoice::Move { slot, target, .. } = option
            && let Some(owned) = b.sides[0].mons[i].moves.get(*slot)
        {
            let mv = b.dex.mv(owned.id);
            attack |= mv.category != Category::Status && *target >= 0;
            protect |= data::id(&mv.name) == "protect";
        }
    }
    attack && protect
}

fn screen(b: &Battle, seed: u64, measure_progress: bool) -> Result<Value> {
    let rows = actions::legal(b, 0);
    let columns = actions::legal(b, 1);
    assert!(
        [&rows, &columns]
            .into_iter()
            .flatten()
            .flatten()
            .all(|c| !matches!(c, SlotChoice::Switch { .. }))
    );
    let mut rng = Rng::new(seed);
    let greedy = PolicyKind::Greedy.choose(b, 0, &mut rng)?;
    let mut probes = vec![
        PolicyKind::Greedy.choose(b, 1, &mut rng)?,
        PolicyKind::Tactical.choose(b, 1, &mut rng)?,
    ];
    for _ in 0..4 {
        probes.push(PolicyKind::Random.choose(b, 1, &mut rng)?);
    }
    probes.dedup();
    let greedy_trials = probes
        .iter()
        .enumerate()
        .map(|(i, reply)| trial(b, &greedy, reply, rollout::sample_seed(seed, i, 0)))
        .collect::<Result<Vec<_>>>()?;
    let mut screens = Vec::new();
    for row in rows.iter().filter(|a| attack_protect(b, a)) {
        let mut record = Screen {
            choice: b.choice_string(row),
            trials: Vec::new(),
            all_replies_sampled: false,
            max_win_decisions: 0,
            non_ko_root_replies: None,
        };
        // Keep every attempted trial, including the first failure. Only rows
        // that survive the cheap probes get the fixed full-column screen.
        let opponents = probes.iter().chain(&columns);
        for (i, reply) in opponents.enumerate() {
            let sample = trial(b, row, reply, rollout::sample_seed(seed, i, 0))?;
            let success = sample.utility == Some(1.0) && sample.decisions <= 3;
            if sample.utility == Some(1.0) {
                record.max_win_decisions = record.max_win_decisions.max(sample.decisions);
            }
            record.trials.push(sample);
            if !success {
                break;
            }
        }
        record.all_replies_sampled = record.trials.len() == probes.len() + columns.len();
        if measure_progress
            && record.all_replies_sampled
            && record
                .trials
                .iter()
                .all(|t| t.utility == Some(1.0) && t.decisions <= 3)
        {
            let non_ko = columns
                .iter()
                .zip(&record.trials[probes.len()..])
                .filter(|(reply, sample)| {
                    let mut next = b.clone();
                    next.rng = Rng::new(rollout::mix(sample.seed));
                    actions::apply(&mut next, [row.clone(), (*reply).clone()]);
                    next.sides[1].pokemon_left == 2
                })
                .count();
            record.non_ko_root_replies = Some(non_ko);
        }
        screens.push(record);
    }
    let hp: Vec<_> = b
        .sides
        .iter()
        .map(|s| s.mons[..2].iter().map(|m| m.hp).collect::<Vec<_>>())
        .collect();
    Ok(json!({
        "row_count": rows.len(), "column_count": columns.len(), "hp": hp,
        "greedy": b.choice_string(&greedy), "greedy_trials": greedy_trials,
        "attack_protect": screens,
    }))
}

fn run(teams: &[Team], p1_sources: &[usize], args: &Args, index: usize) -> Result<Value> {
    let seed = rollout::sample_seed(args.seed, index, 0);
    let mut rng = Rng::new(seed);
    let first = p1_sources[rng.random(p1_sources.len() as u32) as usize];
    let second = (first + 1 + rng.random((teams.len() - 1) as u32) as usize) % teams.len();
    let sources = [&teams[first], &teams[second]];
    let packed = [
        bring(sources[0], args.focus_move.as_deref(), &mut rng),
        bring(sources[1], None, &mut rng),
    ];
    let reference_seed = format!(
        "sodium,{:016x}{:016x}{:016x}{:016x}",
        seed,
        rollout::mix(seed),
        rollout::mix(seed ^ 1),
        rollout::mix(seed ^ 2)
    );
    let mut position: Position = serde_json::from_value(json!({
        "packed_teams": packed,
        "seed": seed,
        "reference_seed": reference_seed,
    }))
    .map_err(|e| e.to_string())?;
    let mut b = match position.build() {
        Ok(b) => b,
        Err(error) => {
            return Ok(json!({"game":index, "error":error, "team_ids":sources.map(|t| &t.id)}));
        }
    };
    let mut roots = Vec::new();
    for decision in 0..35 {
        if b.ended {
            break;
        }
        if endgame(&b) {
            let legal_form = b.sides.iter().zip(&packed).all(|(s, p)| {
                let eligible: Vec<_> = p.split(']').filter(|set| eligible_set(set)).collect();
                s.mons[..2].iter().all(|m| {
                    eligible.iter().any(|set| {
                        let fields: Vec<_> = set.split('|').collect();
                        let source_species = data::id(if fields[1].is_empty() {
                            fields[0]
                        } else {
                            fields[1]
                        });
                        let actual = b.dex.species(m.species);
                        let actual_name = data::id(&actual.name);
                        let item = data::id(fields[2]);
                        let stone = b
                            .dex
                            .item_id(&item)
                            .is_some_and(|id| !b.dex.item(id).mega_stone.is_empty());
                        if stone {
                            // An unevolved holder needs to evolve as part of the opening,
                            // which this first screen excludes to enforce the active form.
                            b.dex
                                .item(b.dex.item_id(&item).unwrap())
                                .mega_stone
                                .iter()
                                .any(|(_, form)| data::id(form) == actual_name)
                        } else {
                            source_species == actual_name
                        }
                    })
                })
            });
            let focused = args.focus_move.as_ref().is_none_or(|wanted| {
                b.sides[0].mons[..2].iter().any(|m| {
                    m.moves
                        .iter()
                        .any(|slot| data::id(&b.dex.mv(slot.id).name) == *wanted)
                })
            });
            if legal_form && focused {
                let details = screen(
                    &b,
                    rollout::sample_seed(seed, decision, 0),
                    args.clean_history,
                )?;
                let forms: Vec<_> = b
                    .sides
                    .iter()
                    .map(|s| {
                        s.mons[..2]
                            .iter()
                            .map(|m| &b.dex.species(m.species).name)
                            .collect::<Vec<_>>()
                    })
                    .collect();
                roots.push(json!({
                    "decision":decision, "turn":b.turn, "forms":forms,
                    "screen":details, "position":position,
                }));
            }
        }
        // Independent policies use the same move boundary. Some random choices
        // diversify reachability and include protect/setup/switch histories.
        let choices = [0, 1].map(|side| history_choice(&b, side, args.clean_history, &mut rng));
        let [a, c] = choices;
        let pair = [a?, c?];
        position
            .replay
            .push(pair.each_ref().map(|choice| b.choice_string(choice)));
        actions::apply(&mut b, pair);
    }
    Ok(json!({"game":index, "team_ids":sources.map(|t| &t.id), "roots":roots}))
}

fn main() -> Result<()> {
    let mut args = Args::parse();
    args.focus_move = args.focus_move.as_deref().map(data::id);
    let teams = teams(&args.pool)?;
    if teams.len() < 2 {
        return Err("need at least two published, eligible teams".into());
    }
    let p1_sources: Vec<_> = teams
        .iter()
        .enumerate()
        .filter(|(_, team)| {
            args.focus_move.as_ref().is_none_or(|wanted| {
                team.sets
                    .iter()
                    .any(|set| eligible_set(set) && has_move(set, wanted))
            })
        })
        .map(|(i, _)| i)
        .collect();
    if p1_sources.is_empty() {
        return Err("no eligible source team carries the focus move".into());
    }
    eprintln!(
        "{} eligible source teams, {} P1 sources",
        teams.len(),
        p1_sources.len()
    );
    for start in (0..args.games).step_by(128) {
        let batch: Vec<_> = (start..(start + 128).min(args.games))
            .into_par_iter()
            .map(|i| run(&teams, &p1_sources, &args, i))
            .collect();
        for result in batch {
            println!("{}", result?);
        }
    }
    Ok(())
}
