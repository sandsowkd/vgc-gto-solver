//! Check a small, authored doubles endgame using engine damage bounds and reply coverage.
//!
//! The guarantee is the certificate below, not the seeded stress check. This is
//! deliberately specific to this fixture; it is not a general full-game solver.
use ninjask::{Battle, calc::Plan, rng::Rng};
use serde::Serialize;
use vgc_gto_solver::{Result, actions, battle::Position, data};

const PROTECT_BOTH: &str = "move 4, move 4";
const COUNTER_REPLY: &str = "move 1 1, move 3 2";

#[derive(Serialize)]
struct Bounds {
    label: &'static str,
    accuracy: f64,
    spread: bool,
    normal: [u32; 16],
    critical: [u32; 16],
}
impl Bounds {
    fn min(&self) -> u32 {
        *self.normal.iter().chain(&self.critical).min().unwrap()
    }
    fn max(&self) -> u32 {
        *self.normal.iter().chain(&self.critical).max().unwrap()
    }
}
fn bounds(
    b: &mut Battle,
    label: &'static str,
    side: (usize, usize),
    name: &str,
    target: (usize, usize),
) -> Bounds {
    let c = b.calc(side, data::dex().move_id(name).unwrap(), target);
    assert_eq!(c.hits.len(), 1);
    Bounds {
        label,
        accuracy: c.accuracy,
        spread: c.spread,
        normal: c.hits[0].normal,
        critical: c.hits[0].crit,
    }
}
fn choose(b: &mut Battle, own: &str, reply: &str) -> Result<()> {
    // Calculate both choices from the same boundary; neither depends on a
    // pending opponent choice. The engine validates both strings.
    b.choose(0, own)?;
    b.choose(1, reply)?;
    Ok(())
}
fn finish_choice(b: &Battle) -> String {
    // If an opponent has knocked out its own Tyranitar, Feint Gallade instead.
    let slot = if b.sides[1].mons[0].hp > 0 { 1 } else { 2 };
    format!("move 1, move 1 {slot}")
}
fn main() -> Result<()> {
    let position: Position = serde_json::from_str(include_str!("doubles-sand-trick-room.json"))
        .map_err(|e| e.to_string())?;
    let mut start = position.build()?;
    let dex = data::dex();
    // Bind this hand-checkable certificate to its exact four sets. Its argument
    // does not extend to different moves, reserves, status, boosts, or items.
    let expected = [
        (
            "Excadrill",
            "Sand Rush",
            "Life Orb",
            150,
            vec!["Earthquake", "Iron Head", "Rock Slide", "Protect"],
        ),
        (
            "Hawlucha",
            "Unburden",
            "Sitrus Berry",
            90,
            vec!["Feint", "Close Combat", "Acrobatics", "Protect"],
        ),
        (
            "Tyranitar",
            "Sand Stream",
            "Life Orb",
            140,
            vec!["Low Kick", "Crunch", "Rock Slide", "Protect"],
        ),
        (
            "Gallade",
            "Sharpness",
            "Galladite",
            105,
            vec!["Wide Guard", "Close Combat", "Psycho Cut", "Shadow Sneak"],
        ),
    ];
    let teams = position.teams.as_ref().unwrap();
    assert!(teams.iter().all(|t| t.len() == 2));
    for (p, (species, ability, item, hp, moves)) in teams.iter().flatten().zip(expected) {
        assert_eq!(p.species, species);
        assert_eq!(p.ability, ability);
        assert_eq!(p.item.as_deref(), Some(item));
        assert_eq!(p.hp, Some(hp));
        assert_eq!(p.moves, moves);
        assert!(p.status.is_none() && p.boosts.is_none() && p.pp.is_none());
        assert_eq!(p.protect_streak, 0);
    }
    assert!(teams[1][1].mega_evolved);
    let field = position.field.as_ref().unwrap();
    assert_eq!(field.weather.as_deref(), Some("sandstorm"));
    assert_eq!((field.weather_turns, field.trick_room), (2, 1));
    assert!(
        position.side_conditions.is_none()
            && position.projection.is_none()
            && position.replay.is_empty()
    );

    let eq_ttar = bounds(
        &mut start,
        "Earthquake → Tyranitar",
        (0, 0),
        "Earthquake",
        (1, 0),
    );
    let eq_gallade = bounds(
        &mut start,
        "Earthquake → Mega Gallade",
        (0, 0),
        "Earthquake",
        (1, 1),
    );
    let sneak = bounds(
        &mut start,
        "Shadow Sneak → Excadrill",
        (1, 1),
        "Shadow Sneak",
        (0, 0),
    );
    let kick = bounds(
        &mut start,
        "Low Kick → Excadrill",
        (1, 0),
        "Low Kick",
        (0, 0),
    );
    let cut = bounds(
        &mut start,
        "Psycho Cut → Hawlucha",
        (1, 1),
        "Psycho Cut",
        (0, 1),
    );
    let feint_ttar = bounds(&mut start, "Feint → Tyranitar", (0, 1), "Feint", (1, 0));
    let feint_gallade = bounds(&mut start, "Feint → Mega Gallade", (0, 1), "Feint", (1, 1));
    assert!(eq_ttar.spread && eq_gallade.spread);
    assert_eq!(eq_ttar.accuracy, 1.0);
    assert_eq!(eq_gallade.accuracy, 1.0);
    assert_eq!(feint_ttar.accuracy, 1.0);
    assert_eq!(feint_gallade.accuracy, 1.0);
    assert!(
        start
            .calc((0, 0), dex.move_id("Earthquake").unwrap(), (0, 1))
            .immune
    );
    assert!(dex.mv(dex.move_id("Feint").unwrap()).breaks_protect);
    for (name, priority) in [
        ("Protect", 4),
        ("Wide Guard", 3),
        ("Feint", 2),
        ("Shadow Sneak", 1),
    ] {
        assert_eq!(dex.mv(dex.move_id(name).unwrap()).priority, priority);
    }

    // First Protects cannot fail here and none of the eight opposing moves
    // bypasses them. These moves cannot heal a foe, raise its stats, reset the
    // clocks, or disable the finish. Friendly attacks can only lower opposing
    // HP/defenses (Crunch/Close Combat) or consume Tyranitar's Life Orb HP.
    // Therefore the intact-board continuation is the worst damage bound.
    let mut after = start.clone();
    choose(&mut after, PROTECT_BOTH, "move 4, move 1")?;
    let projection = after.projection();
    assert_eq!(projection["field"]["weatherState"]["duration"], 1);
    assert_eq!(projection["field"]["pseudoWeather"], serde_json::json!({}));
    assert_eq!(after.sides[0].mons[0].hp, 150);
    assert_eq!(after.sides[0].mons[1].hp, 81);
    assert_eq!(after.sides[1].mons[1].hp, 96);
    assert!(eq_ttar.min() >= 140 && eq_gallade.min() >= 96);
    // Only Shadow Sneak can damage Excadrill before Earthquake on turn two.
    // Even its highest critical roll plus Life Orb recoil leaves Excadrill alive.
    assert!(sneak.max() + 187 / 10 < 150);
    let eq = dex.move_id("Earthquake").unwrap();
    let feint = dex.move_id("Feint").unwrap();
    for foe in [(1, 0), (1, 1)] {
        assert_eq!(
            after
                .order_odds((0, 0), Plan::Move(eq), foe, Plan::Priority(0))
                .first,
            1.0
        );
    }
    assert_eq!(
        after
            .order_odds(
                (0, 1),
                Plan::Move(feint),
                (1, 1),
                Plan::Move(dex.move_id("Shadow Sneak").unwrap())
            )
            .first,
        1.0
    );
    // With no sand, Gallade is faster: using the remaining weather turn matters.
    let mut no_sand = after.clone();
    no_sand.field.weather = None;
    assert_eq!(
        no_sand
            .order_odds((0, 0), Plan::Move(eq), (1, 1), Plan::Priority(0))
            .first,
        0.0
    );

    // A concrete losing reply to three tempting immediate attacks. All damage
    // rolls KO, both ordinary attacks act first under Trick Room, and Feint
    // cannot KO either foe before those attacks.
    assert!(kick.min() >= 150 && cut.min() >= 90);
    assert_eq!(kick.accuracy, 1.0);
    assert_eq!(cut.accuracy, 1.0);
    assert!(feint_ttar.max() < 140 && feint_gallade.max() < 105);
    assert_eq!(
        start
            .order_odds(
                (1, 0),
                Plan::Move(dex.move_id("Low Kick").unwrap()),
                (0, 0),
                Plan::Move(eq)
            )
            .first,
        1.0
    );
    assert_eq!(
        start
            .order_odds(
                (1, 1),
                Plan::Move(dex.move_id("Psycho Cut").unwrap()),
                (0, 1),
                Plan::Priority(0)
            )
            .first,
        1.0
    );

    // Complementary integration stress check: every legal first-turn reply,
    // every legal second-turn reply from each resulting sampled state, 64
    // reproducible streams. Include friendly targets; never filter them out.
    // This coverage check is sampled. It is NOT the mathematical guarantee.
    let replies = actions::legal(&start, 1);
    let mut root_pairs = 0_u64;
    let mut finish_pairs = 0_u64;
    let mut terminal_wins = 0_u64;
    for seed in 0..64_u64 {
        for (i, reply) in replies.iter().enumerate() {
            let mut b = start.clone();
            b.rng = Rng::new(seed.wrapping_mul(1_000_003).wrapping_add(i as u64));
            choose(&mut b, PROTECT_BOTH, &start.choice_string(reply))?;
            root_pairs += 1;
            if b.ended {
                assert_eq!(b.winner, Some(0));
                terminal_wins += 1;
                continue;
            }
            let choice = finish_choice(&b);
            for column in actions::legal(&b, 1) {
                let mut c = b.clone();
                choose(&mut c, &choice, &b.choice_string(&column))?;
                assert!(
                    c.ended && c.winner == Some(0),
                    "Failed {seed}/{i}: {}",
                    b.choice_string(&column)
                );
                finish_pairs += 1;
                terminal_wins += 1;
            }
        }
    }
    let attacks = ["move 1, move 2 1", "move 2 2, move 3 2", "move 1, move 1 1"];
    for seed in 0..256 {
        for attack in attacks {
            let mut b = start.clone();
            b.rng = Rng::new(seed);
            choose(&mut b, attack, COUNTER_REPLY)?;
            assert!(b.ended && b.winner == Some(1));
        }
    }
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({
        "simulator_commit":data::SIMULATOR_COMMIT,
        "format":data::FORMAT,
        "fixture":"examples/doubles-sand-trick-room.json",
        "method":"Fixture-specific certificate using the engine's complete normal/critical damage rolls, priority, speed order and Feint guard removal. Separately, seeded coverage of every legal reply pair. No full-game equilibrium or exhaustive random-path claim.",
        "guaranteed_line":["Both Protect","Excadrill Earthquake + Hawlucha Feint Tyranitar (Feint Gallade if Tyranitar has fainted)"],
        "certificate":{
            "first_turn":"Both first Protects succeed; opposing moves cannot bypass them or improve the opposing board. Trick Room expires, sand remains for one turn, Mega Gallade falls to at most 96 HP.",
            "finish":"Protect (priority 4) and Wide Guard (3) precede Feint (2), which removes both when aimed at Tyranitar. Shadow Sneak (1) cannot KO Excadrill even with a critical hit. Sand Rush puts Earthquake before all opposing ordinary attacks; every damage roll KOs both foes. Hawlucha is immune to allied Earthquake.",
            "worst_case_win_probability":1.0,
            "earthquake_minimums":[eq_ttar.min(),eq_gallade.min()],
            "maximum_shadow_sneak":sneak.max(),
            "excadrill_hp_after_max_sneak_and_life_orb":150-sneak.max()-187/10
        },
        "damage_bounds":[eq_ttar,eq_gallade,sneak,kick,cut,feint_ttar,feint_gallade],
        "sampled_integration_check":{"streams":64,"legal_root_replies":replies.len(),"root_pairs":root_pairs,"finish_pairs":finish_pairs,"terminal_wins":terminal_wins,"failures":0},
        "losing_alternatives":{"own_choices":attacks,"reply":COUNTER_REPLY,"description":"Tyranitar Low Kick into Excadrill + Mega Gallade Psycho Cut into Hawlucha","certified_win_probability":0.0,"seeded_checks":256*attacks.len()}
    })).map_err(|e|e.to_string())?);
    Ok(())
}
