//! Match the certificate's legal choices, damage rolls and chance prefixes
//! with pinned Ninjask using the isolated recorded-integer RNG patch.
use ninjask::{Battle, rng::Rng, state::SlotChoice};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs};
use vgc_gto_solver::{Result, actions, battle::Position};

fn choices(b: &Battle, side: usize) -> BTreeSet<String> {
    assert!(b.sides.iter().all(|s| s.choice.is_none()));
    let rows = actions::legal(b, side);
    assert!(
        rows.iter()
            .flatten()
            .all(|c| !matches!(c, SlotChoice::Switch { .. }))
    );
    rows.iter().map(|a| b.choice_string(a)).collect()
}

fn names(list: &[Value], key: &str) -> BTreeSet<String> {
    list.iter()
        .map(|entry| entry[key].as_str().unwrap().to_owned())
        .collect()
}

fn state(b: &Battle) -> Value {
    let p = b.projection();
    let sides: Vec<_> = p["sides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|side| {
            let pokemon: Vec<_> = side["pokemon"].as_array().unwrap().iter().map(|m| {
                let moves: Vec<_> = m["moves"].as_array().unwrap().iter()
                    .map(|mv| json!({"id": mv["id"], "pp": mv["pp"]})).collect();
                json!({"species": m["species"], "hp": m["hp"], "maxhp": m["maxhp"],
                    "item": m["item"], "ability": m["ability"], "status": m["status"],
                    "boosts": m["boosts"], "volatiles": m["volatiles"], "moves": moves})
            }).collect();
            json!({"pokemon_left": side["pokemonLeft"], "conditions": side["sideConditions"], "pokemon": pokemon})
        })
        .collect();
    json!({"turn": b.turn, "ended": b.ended, "winner": b.winner, "field": p["field"], "sides": sides})
}

fn replay(b: &Battle, witness: &Value, key: &str) -> Result<Battle> {
    let commands = [key, "opponent"].map(|key| witness[key].as_str().unwrap());
    let draws = witness["draws"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let integer = |key: &str| u32::try_from(d[key].as_u64().unwrap()).unwrap();
            (integer("width"), integer("value") - integer("low"))
        })
        .collect();
    let mut next = b.clone();
    next.rng = Rng::recorded(draws);
    assert!(choices(b, 0).contains(commands[0]));
    assert!(choices(b, 1).contains(commands[1]));
    next.choose(0, commands[0])?;
    next.choose(1, commands[1])?;
    assert!(
        next.rng.recorded_finished(),
        "unused draws for {commands:?}"
    );
    assert_eq!(
        state(&next),
        witness["after"],
        "state differs for {commands:?}"
    );
    Ok(next)
}

fn damage(root: &Battle, record: &Value) {
    let slot = |key: &str| {
        let i = usize::try_from(record[key].as_u64().unwrap()).unwrap();
        (i / 2, i % 2)
    };
    let mut battle = root.clone();
    if record["reducedSpecialAttack"] == true {
        battle.sides[0].mons[0].boosts[2] = -1;
    }
    let id = record["move"].as_str().unwrap();
    if id == "muddywater" && record["spread"] == false {
        battle.sides[0].mons[1].fainted = true;
        battle.sides[0].mons[1].hp = 0;
        battle.sides[0].pokemon_left = 1;
    }
    let calc = battle.calc(
        slot("source"),
        battle.dex.move_id(id).unwrap(),
        slot("target"),
    );
    assert_eq!(calc.spread, record["spread"].as_bool().unwrap());
    assert_eq!(calc.hits.len(), 1);
    assert_eq!(
        json!(calc.hits[0].normal),
        record["ranges"][0]["rolls"],
        "{id}"
    );
    assert_eq!(
        json!(calc.hits[0].crit),
        record["ranges"][1]["rolls"],
        "{id}"
    );
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let proof = args.next().ok_or("pass a Showdown certificate JSON file")?;
    let proof: Value = serde_json::from_slice(&fs::read(proof).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let fixture = proof["fixture"].as_str().unwrap();
    let position: Position = serde_json::from_slice(&fs::read(fixture).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let root = position.build()?;
    assert!(root.sides.iter().all(|s| {
        s.pokemon_left == 2 && s.mons.iter().filter(|m| m.hp > 0 && !m.fainted).count() == 2
    }));
    let replies = proof["opposingRootChoices"].as_array().unwrap();
    assert_eq!(
        choices(&root, 1),
        replies
            .iter()
            .map(|r| r.as_str().unwrap().to_owned())
            .collect()
    );
    let mut alternative_roots = choices(&root, 0);
    assert!(alternative_roots.remove(proof["opening"].as_str().unwrap()));
    let rows = proof["alternatives"].as_array().unwrap();
    assert_eq!(alternative_roots, names(rows, "row"));
    let mut continuation_prefixes = 0;
    for row in rows {
        let first = replay(&root, row, "row")?;
        if let Some(branches) = row["continuationProofs"].as_array() {
            assert_eq!(choices(&first, 0), names(branches, "choice"));
            for branch in branches {
                replay(&first, branch, "choice")?;
                continuation_prefixes += 1;
            }
        }
    }
    let damage_records = proof["damage"].as_array().unwrap();
    for record in damage_records {
        damage(&root, record);
    }
    println!(
        "{}",
        json!({"fixture": fixture, "opposing_root_choices": replies.len(),
        "alternative_roots_matched": rows.len(), "continuation_prefixes_matched": continuation_prefixes,
        "damage_rolls_matched": damage_records.len() * 32})
    );
    Ok(())
}
