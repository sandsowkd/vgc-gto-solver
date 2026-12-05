//! Fixture-specific sure-win certificate and countertrees for every other root.
//!
//! A countertree contains ALL player-one continuations, one legal opponent
//! action chosen from their common pre-submit state, and a possible chance
//! outcome per continuation leading to loss. Each finite chance witness has
//! positive probability. This refutes a 100% guarantee even with optimal later
//! play; it does not claim the alternative always loses.
use ninjask::{Battle, calc::Plan, rng::Rng};
use serde::Serialize;
use vgc_gto_solver::{Result, actions, battle::Position, data};

const OPENING: &str = "move 1 1, move 4";
const ROOT_COUNTERS: [&str; 2] = ["move 2 2, move 1 1", "move 2 2, move 1 2"];

#[derive(Serialize)]
struct Damage {
    move_name: &'static str,
    source: (usize, usize),
    target: (usize, usize),
    accuracy: f64,
    normal: [u32; 16],
    critical: [u32; 16],
}
impl Damage {
    fn min(&self) -> u32 {
        *self.normal.iter().chain(&self.critical).min().unwrap()
    }
    fn max(&self) -> u32 {
        *self.normal.iter().chain(&self.critical).max().unwrap()
    }
}
fn damage(
    b: &mut Battle,
    source: (usize, usize),
    move_name: &'static str,
    target: (usize, usize),
) -> Damage {
    let c = b.calc(source, data::dex().move_id(move_name).unwrap(), target);
    assert_eq!(c.hits.len(), 1);
    Damage {
        move_name,
        source,
        target,
        accuracy: c.accuracy,
        normal: c.hits[0].normal,
        critical: c.hits[0].crit,
    }
}
fn play(b: &mut Battle, own: &str, opponent: &str) -> Result<()> {
    assert!(
        actions::legal(b, 0)
            .iter()
            .any(|a| b.choice_string(a) == own),
        "Illegal own action: {own}"
    );
    assert!(
        actions::legal(b, 1)
            .iter()
            .any(|a| b.choice_string(a) == opponent),
        "Illegal opposing action: {opponent}"
    );
    b.choose(0, own)?;
    b.choose(1, opponent)?;
    Ok(())
}
fn alive(b: &Battle, side: usize, slot: usize) -> bool {
    b.sides[side].mons[slot].hp > 0
}
fn finish(b: &Battle) -> String {
    format!(
        "{}, move 1 2",
        if alive(b, 0, 0) { "move 4" } else { "pass" }
    )
}
fn counter_policy(b: &Battle) -> String {
    let gard = if alive(b, 1, 0) {
        format!("move 2 {}", if alive(b, 0, 1) { 2 } else { 1 })
    } else {
        "pass".into()
    };
    let champ = if alive(b, 1, 1) {
        format!("move 1 {}", if alive(b, 0, 0) { 1 } else { 2 })
    } else {
        "pass".into()
    };
    format!("{gard}, {champ}")
}
fn thin(b: &Battle) -> serde_json::Value {
    let p = b.projection();
    serde_json::json!({
        "ended":p["ended"],"winner":p["winner"],"field":p["field"],
        "sides":p["sides"].as_array().unwrap().iter().map(|s|s["pokemon"].as_array().unwrap().iter().map(|m|serde_json::json!({
            "species":m["species"],"hp":m["hp"],"maxhp":m["maxhp"],"item":m["item"],"ability":m["ability"],"status":m["status"],"boosts":m["boosts"],"stats":m["storedStats"],"volatiles":m["volatiles"],
            "moves":m["moves"].as_array().unwrap().iter().map(|m|serde_json::json!({"id":m["id"],"pp":m["pp"]})).collect::<Vec<_>>()
        })).collect::<Vec<_>>()).collect::<Vec<_>>()
    })
}
fn draws(b: &Battle) -> Vec<String> {
    b.rng
        .trace
        .as_ref()
        .unwrap()
        .iter()
        .filter(|line| line.starts_with("random("))
        .map(|line| line.split(" @ ").next().unwrap().to_owned())
        .collect()
}
fn reseed(b: &mut Battle, seed: u64) {
    b.rng = Rng::new(seed);
    b.rng.trace = Some(Vec::new());
}
#[derive(Serialize)]
struct Branch {
    own_choice: String,
    chance_seed: u64,
    random_draws: Vec<String>,
    after: serde_json::Value,
    next: CounterTree,
}
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum CounterTree {
    Loss,
    Node {
        opponent_choice: String,
        player_one_choices: Vec<Branch>,
    },
}
#[derive(Default, Serialize)]
struct Work {
    root_alternatives: usize,
    continuation_nodes: usize,
    continuation_actions: usize,
    terminal_loss_leaves: usize,
}
fn countertree(b: &Battle, depth: u8) -> Result<Option<CounterTree>> {
    if b.ended {
        return Ok((b.winner == Some(1)).then_some(CounterTree::Loss));
    }
    if depth == 0 {
        return Ok(None);
    }
    // One fixed response for this state, computed BEFORE enumerating P1's
    // choices. The opponent never observes a pending player-one action.
    let opponent = counter_policy(b);
    if !actions::legal(b, 1)
        .iter()
        .any(|a| b.choice_string(a) == opponent)
    {
        return Ok(None);
    }
    let mut branches = Vec::new();
    let rows = actions::legal(b, 0);
    if rows.is_empty() {
        return Ok(None);
    }
    for own in rows {
        let choice = b.choice_string(&own);
        let mut found = None;
        for seed in 0..32 {
            let mut next = b.clone();
            reseed(&mut next, seed);
            play(&mut next, &choice, &opponent)?;
            if let Some(proof) = countertree(&next, depth - 1)? {
                found = Some(Branch {
                    own_choice: choice.clone(),
                    chance_seed: seed,
                    random_draws: draws(&next),
                    after: thin(&next),
                    next: proof,
                });
                break;
            }
        }
        let Some(branch) = found else {
            return Ok(None);
        };
        branches.push(branch);
    }
    Ok(Some(CounterTree::Node {
        opponent_choice: opponent,
        player_one_choices: branches,
    }))
}
fn count(tree: &CounterTree, work: &mut Work) {
    match tree {
        CounterTree::Loss => work.terminal_loss_leaves += 1,
        CounterTree::Node {
            player_one_choices, ..
        } => {
            work.continuation_nodes += 1;
            work.continuation_actions += player_one_choices.len();
            for branch in player_one_choices {
                count(&branch.next, work);
            }
        }
    }
}
fn main() -> Result<()> {
    let p: Position =
        serde_json::from_str(include_str!("attack-and-protect.json")).map_err(|e| e.to_string())?;
    let mut b = p.build()?;
    let dex = data::dex();
    let teams = p.teams.as_ref().unwrap();
    assert!(teams.iter().all(|t| t.len() == 2));
    assert!(teams.iter().flatten().all(|m| m.status.is_none()
        && m.boosts.is_none()
        && m.protect_streak == 0
        && m.pp.is_none()));
    assert!(p.projection.is_none() && p.side_conditions.is_none() && p.replay.is_empty());
    let expected = [
        (
            "Tyranitar",
            "Sand Stream",
            "Chople Berry",
            100,
            vec!["Crunch", "Rock Slide", "Low Kick", "Protect"],
        ),
        (
            "Excadrill",
            "Sand Rush",
            "Life Orb",
            130,
            vec!["High Horsepower", "Iron Head", "Rock Slide", "Protect"],
        ),
        (
            "Gardevoir",
            "Synchronize",
            "Choice Scarf",
            100,
            vec!["Moonblast", "Aura Sphere", "Psychic", "Thunderbolt"],
        ),
        (
            "Machamp",
            "No Guard",
            "Black Belt",
            135,
            vec!["Dynamic Punch", "Bullet Punch", "Knock Off", "Rock Slide"],
        ),
    ];
    for (mon, (species, ability, item, hp, moves)) in teams.iter().flatten().zip(expected) {
        assert_eq!(mon.species, species);
        assert_eq!(mon.ability, ability);
        assert_eq!(mon.item.as_deref(), Some(item));
        assert_eq!(mon.hp, Some(hp));
        assert_eq!(mon.moves, moves);
    }
    let field = p.field.as_ref().unwrap();
    assert_eq!(field.weather.as_deref(), Some("sandstorm"));
    assert_eq!((field.weather_turns, field.trick_room), (1, 1));

    let crunch = damage(&mut b, (0, 0), "Crunch", (1, 0));
    let horse = damage(&mut b, (0, 1), "High Horsepower", (1, 1));
    let iron = damage(&mut b, (0, 1), "Iron Head", (1, 1));
    let bullet_ttar = damage(&mut b, (1, 1), "Bullet Punch", (0, 0));
    let bullet_exca = damage(&mut b, (1, 1), "Bullet Punch", (0, 1));
    let punch_ttar = damage(&mut b, (1, 1), "Dynamic Punch", (0, 0));
    let punch_exca = damage(&mut b, (1, 1), "Dynamic Punch", (0, 1));
    let aura = damage(&mut b, (1, 0), "Aura Sphere", (0, 1));
    let slide = damage(&mut b, (0, 0), "Rock Slide", (1, 0));
    let kick = damage(&mut b, (0, 0), "Low Kick", (1, 1));
    assert_eq!(crunch.accuracy, 1.0);
    assert!(crunch.min() >= 100);
    assert!(bullet_ttar.max() < 100);
    assert_eq!(horse.accuracy, 1.0);
    assert!(horse.min() >= 135);
    assert!(bullet_exca.max() + 187 / 10 < 130);
    assert!(iron.min() < 135); // Iron Head is a damage roll, unlike High Horsepower.
    assert!(punch_ttar.min() >= 100 && punch_exca.min() >= 130 && aura.min() >= 130);
    assert_eq!(punch_ttar.accuracy, 1.0);
    assert_eq!(punch_exca.accuracy, 1.0);
    assert_eq!(aura.accuracy, 1.0);
    assert!(slide.normal.iter().all(|&v| v < 100));
    assert!(kick.normal.iter().all(|&v| v < 135));
    let crunch_id = dex.move_id("Crunch").unwrap();
    assert_eq!(
        b.order_odds((0, 0), Plan::Move(crunch_id), (1, 0), Plan::Priority(0))
            .first,
        1.0
    );
    assert_eq!(
        b.order_odds((0, 0), Plan::Move(crunch_id), (1, 1), Plan::Priority(0))
            .first,
        1.0
    );
    // Protect is priority +4 and blocks all listed moves directed at Excadrill.
    // Bullet Punch (+1) is the only enemy attack before Crunch; its worst crit
    // leaves Tyranitar alive. Gardevoir therefore cannot act in the winning line.
    assert_eq!(dex.mv(dex.move_id("Protect").unwrap()).priority, 4);
    assert_eq!(dex.mv(dex.move_id("Bullet Punch").unwrap()).priority, 1);
    let mut after = b.clone();
    play(&mut after, OPENING, ROOT_COUNTERS[0])?;
    assert_eq!(
        after.projection()["field"]["weather"],
        serde_json::Value::Null
    );
    assert_eq!(
        after.projection()["field"]["pseudoWeather"],
        serde_json::json!({})
    );
    assert!(alive(&after, 0, 1) && !alive(&after, 1, 0));
    assert_eq!(after.sides[0].mons[1].hp, 130);
    assert_eq!(
        after
            .order_odds(
                (0, 1),
                Plan::Move(dex.move_id("High Horsepower").unwrap()),
                (1, 1),
                Plan::Priority(0)
            )
            .first,
        1.0
    );
    // No Guard is two-way: removing it restores High Horsepower's 95% accuracy.
    let mut no_guard_removed = after.clone();
    no_guard_removed.sides[1].mons[1].ability = dex.ability_id("Guts").unwrap();
    assert!(
        no_guard_removed
            .calc((0, 1), dex.move_id("High Horsepower").unwrap(), (1, 1))
            .accuracy
            < 1.0
    );

    let rows = actions::legal(&b, 0);
    assert_eq!(rows.len(), 64);
    let mut alternatives = Vec::new();
    let mut work = Work::default();
    for row in &rows {
        let choice = b.choice_string(row);
        if choice == OPENING {
            continue;
        }
        let mut found = None;
        for opponent in ROOT_COUNTERS {
            for seed in 0..64 {
                let mut next = b.clone();
                reseed(&mut next, seed);
                play(&mut next, &choice, opponent)?;
                if let Some(tree) = countertree(&next, 2)? {
                    found = Some(
                        serde_json::json!({"own_choice":choice,"opponent_choice":opponent,"chance_seed":seed,"random_draws":draws(&next),"after":thin(&next),"continuation_countertree":tree}),
                    );
                    count(&tree, &mut work);
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let Some(proof) = found else {
            return Err(format!("Could not refute an alternative opening: {choice}"));
        };
        work.root_alternatives += 1;
        alternatives.push(proof);
    }
    assert_eq!(work.root_alternatives, 63);

    // The natural-looking Iron Head finish can fail after Tyranitar's sacrifice.
    let mut first = b.clone();
    reseed(&mut first, 0);
    play(&mut first, OPENING, ROOT_COUNTERS[0])?;
    assert!(!alive(&first, 0, 0));
    let mut iron_counterexample = None;
    for seed in 0..64 {
        let mut end = first.clone();
        reseed(&mut end, seed);
        let own = "pass, move 2 2";
        let opponent = "pass, move 1 2";
        play(&mut end, own, opponent)?;
        if end.ended && end.winner == Some(1) {
            iron_counterexample = Some(serde_json::json!({
                "opening":{"own_choice":OPENING,"opponent_choice":ROOT_COUNTERS[0],"random_draws":draws(&first),"after":thin(&first)},
                "finish":{"own_choice":own,"opponent_choice":opponent,"random_draws":draws(&end),"after":thin(&end)}
            }));
            break;
        }
    }
    let iron_counterexample = iron_counterexample.ok_or("No Iron Head losing witness found")?;

    let mut winning_playthroughs = Vec::new();
    for (i, reply) in actions::legal(&b, 1).iter().enumerate() {
        let mut first = b.clone();
        reseed(&mut first, i as u64);
        let opponent = b.choice_string(reply);
        play(&mut first, OPENING, &opponent)?;
        let own = finish(&first);
        for last in actions::legal(&first, 1) {
            let mut end = first.clone();
            reseed(&mut end, 7);
            let reply = first.choice_string(&last);
            play(&mut end, &own, &reply)?;
            assert!(end.ended && end.winner == Some(0));
            winning_playthroughs.push(serde_json::json!({"opening":{"own_choice":OPENING,"opponent_choice":opponent,"random_draws":draws(&first),"after":thin(&first)},"finish":{"own_choice":own,"opponent_choice":reply,"random_draws":draws(&end),"after":thin(&end)}}));
        }
    }

    // Integration check of the winning line: all legal opposing choices in
    // BOTH decisions for 64 streams. Chance sampling complements, but does
    // not replace, the complete roll/priority certificate above.
    let mut opening_pairs = 0_u64;
    let mut finish_pairs = 0_u64;
    for seed in 0..64_u64 {
        for (i, col) in actions::legal(&b, 1).iter().enumerate() {
            let mut next = b.clone();
            next.rng = Rng::new(seed * 1_000_003 + i as u64);
            play(&mut next, OPENING, &b.choice_string(col))?;
            opening_pairs += 1;
            assert!(alive(&next, 0, 1) && !alive(&next, 1, 0));
            if next.ended {
                assert_eq!(next.winner, Some(0));
                continue;
            }
            let own = finish(&next);
            for reply in actions::legal(&next, 1) {
                let mut end = next.clone();
                play(&mut end, &own, &next.choice_string(&reply))?;
                assert!(end.ended && end.winner == Some(0), "Winning line failed");
                finish_pairs += 1;
            }
        }
    }
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({
        "simulator_commit":data::SIMULATOR_COMMIT,"format":data::FORMAT,
        "fixture":"examples/attack-and-protect.json",
        "unique_sure_winning_opening":OPENING,
        "required_opening_frequency":1.0,
        "guaranteed_continuation":"Excadrill High Horsepower into Machamp; surviving Tyranitar may Protect",
        "method":"Analytical complete-damage-roll certificate for the winning line; finite positive-probability loss countertrees covering every other legal opening and ALL player-one continuations to terminal loss within three decisions. Seeded winning-line reply coverage is separate.",
        "counter_strategy":"At the root, mix the two recorded opponent choices 50/50, independently of P1. Every alternative has a losing branch under one mixture component. Later opponent actions are fixed functions of public state and never read a pending choice.",
        "counter_witness_semantics":"A seeded turn supplies a possible finite chance outcome, not an exhaustive probability estimate. All recorded future P1 choices are covered. A positive-probability terminal-loss branch refutes a guarantee even under optimal continuation; alternatives may still win on other replies or rolls.",
        "damage_bounds":[crunch,horse,iron,bullet_ttar,bullet_exca,punch_ttar,punch_exca,aura,slide,kick],
        "work":work,"countertrees":alternatives,"winning_playthroughs":winning_playthroughs,"iron_head_counterexample":iron_counterexample,
        "sampled_winning_line_check":{"streams":64,"opposing_root_actions":actions::legal(&b,1).len(),"opening_pairs":opening_pairs,"finish_pairs":finish_pairs,"failures":0}
    })).map_err(|e|e.to_string())?);
    Ok(())
}
