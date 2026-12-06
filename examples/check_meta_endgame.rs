//! Bounded sure-win search and positive-probability loss witnesses.
//! Failure to prove within the work limits is unresolved.
use clap::Parser;
use ninjask::{Battle, BattleStateKey, EnumerationMode, rng::Rng};
use serde::Serialize;
use serde_json::json;
use std::{collections::HashMap, fs, path::PathBuf};
use vgc_gto_solver::{
    Result,
    actions::{self, JointAction},
    battle::{Position, validate_boundary},
    policy::{Policy, PolicyKind},
    rollout,
};

#[derive(Parser)]
struct Args {
    fixture: PathBuf,
    #[arg(long)]
    opening: String,
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=8))]
    depth: u8,
    #[arg(long, default_value_t = 4000)]
    exact_pairs: usize,
    #[arg(long, default_value_t = 16000)]
    chance_paths: u64,
    /// Rule out two-turn rows with bounded seeded reachability checks.
    #[arg(long)]
    seeded_prefilter: bool,
    #[arg(long, default_value_t = 0)]
    counter_transitions: usize,
    #[arg(long, default_value_t = 8)]
    counter_seeds: u64,
    /// Spend the countertree budget on the stated opening itself.
    #[arg(long)]
    refute_opening: bool,
    /// Restrict the attempted countertree to this proposed opposing reply at the root.
    #[arg(long, requires = "refute_opening")]
    counter_reply: Option<String>,
    /// Produce the trace of a sampled line instead of searching for proofs.
    #[arg(long, requires = "sample_seed")]
    sample_reply: Option<String>,
    #[arg(long, requires = "sample_reply")]
    sample_seed: Option<u64>,
    #[arg(long, value_enum, default_value_t = PolicyKind::Tactical)]
    sample_policy: PolicyKind,
}

fn ordered(b: &Battle, side: usize) -> Result<Vec<JointAction>> {
    assert!(b.sides.iter().all(|s| s.choice.is_none()));
    let mut choices = actions::legal(b, side);
    if choices.len() >= 2 {
        let mut rng = Rng::new(side as u64);
        for (i, policy) in [PolicyKind::Tactical, PolicyKind::Greedy]
            .into_iter()
            .enumerate()
        {
            let choice = policy.choose(b, side, &mut rng)?;
            if let Some(j) = choices.iter().skip(i).position(|a| *a == choice) {
                choices.swap(i, i + j);
            }
        }
    }
    Ok(choices)
}

fn advance(b: &Battle, p1: &JointAction, p2: &JointAction, seed: u64, trace: bool) -> Battle {
    assert!(b.sides.iter().all(|s| s.choice.is_none()));
    let mut next = b.clone();
    next.rng = Rng::new(seed);
    if trace {
        next.rng.trace = Some(Vec::new());
    }
    actions::apply(&mut next, [p1.clone(), p2.clone()]);
    next
}

#[derive(Default, Serialize)]
struct ExactWork {
    pairs: usize,
    merged_outcomes: usize,
    pair_cutoffs: usize,
    chance_cutoffs: usize,
    sample_prunes: usize,
    two_turn_sample_prunes: usize,
    cache_hits: usize,
}

#[derive(Serialize)]
struct Reply {
    choice: String,
    proof: String,
    merged_outcomes: usize,
}

struct Exact<'a> {
    limits: &'a Args,
    work: ExactWork,
    winners: HashMap<(BattleStateKey, u8), bool>,
}

/// If even these particular replies and dice deny a terminal win in one
/// turn for every P1 action, adding the remaining replies and dice cannot
/// restore a sure win within that turn.
fn sample_allows_one_turn(b: &Battle) -> Result<bool> {
    if b.ended {
        return Ok(b.winner == Some(0));
    }
    validate_boundary(b)?;
    let rows = actions::legal(b, 0);
    let replies = ordered(b, 1)?;
    if rows.is_empty() || replies.is_empty() {
        return Err("nonterminal sample node has no legal choice".into());
    }
    Ok(rows.iter().any(|a| {
        replies.iter().take(2).all(|c| {
            let after = advance(b, a, c, 0, false);
            after.ended && after.winner == Some(0)
        })
    }))
}

impl Exact<'_> {
    fn wins(&mut self, b: &Battle, depth: u8) -> Result<bool> {
        if b.ended {
            return Ok(b.winner == Some(0));
        }
        if depth == 0 || self.work.pairs >= self.limits.exact_pairs {
            return Ok(false);
        }
        let key = (b.state_key(), depth);
        if let Some(&proved) = self.winners.get(&key) {
            self.work.cache_hits += 1;
            return Ok(proved);
        }
        let columns = ordered(b, 1)?;
        for row in ordered(b, 0)? {
            // A counterexample to a terminal-in-one policy also refutes the
            // corresponding exact one-turn proof. It consumes no chance budget.
            if depth == 1
                && columns.iter().any(|c| {
                    let next = advance(b, &row, c, 0, false);
                    !next.ended || next.winner != Some(0)
                })
            {
                self.work.sample_prunes += 1;
                continue;
            }
            if depth == 2 && self.limits.seeded_prefilter {
                let mut ruled_out = false;
                for c in columns.iter().take(2) {
                    if !sample_allows_one_turn(&advance(b, &row, c, 0, false))? {
                        ruled_out = true;
                        break;
                    }
                }
                if ruled_out {
                    self.work.two_turn_sample_prunes += 1;
                    continue;
                }
            }
            let mut ok = true;
            for column in &columns {
                if self.reply(b, &row, column, depth)?.proof != "verified" {
                    ok = false;
                    break;
                }
            }
            if ok {
                self.winners.insert(key, true);
                return Ok(true);
            }
        }
        self.winners.insert(key, false);
        Ok(false)
    }

    fn reply(
        &mut self,
        b: &Battle,
        row: &JointAction,
        column: &JointAction,
        depth: u8,
    ) -> Result<Reply> {
        let mut result = Reply {
            choice: b.choice_string(column),
            proof: "unresolved_pair_cap".into(),
            merged_outcomes: 0,
        };
        if self.work.pairs >= self.limits.exact_pairs {
            self.work.pair_cutoffs += 1;
            return Ok(result);
        }
        self.work.pairs += 1;
        let outcomes = match b.enumerate_outcomes_within(
            row,
            column,
            EnumerationMode::Precise,
            self.limits.chance_paths,
        ) {
            Ok(outcomes) => outcomes,
            Err(e) if e.0.contains("max_paths") => {
                self.work.chance_cutoffs += 1;
                result.proof = "unresolved_chance_cap".into();
                return Ok(result);
            }
            Err(e) => return Err(e.to_string()),
        };
        let mass: f64 = outcomes.iter().map(|o| o.probability).sum();
        if (mass - 1.0).abs() > 1e-9 || outcomes.iter().any(|o| o.probability <= 0.0) {
            return Err(format!("invalid exact outcome mass {mass}"));
        }
        result.merged_outcomes = outcomes.len();
        self.work.merged_outcomes += outcomes.len();
        result.proof = "verified".into();
        for outcome in outcomes {
            if !self.wins(&outcome.battle, depth - 1)? {
                result.proof = "unresolved_or_stops_win_within_horizon".into();
                break;
            }
        }
        Ok(result)
    }
}

#[derive(Clone, Serialize)]
struct Branch {
    player_one: String,
    player_two: String,
    seed: u64,
    draws: Vec<String>,
    after: serde_json::Value,
    next: Vec<Branch>,
}

fn state(b: &Battle) -> serde_json::Value {
    let projected = b.projection();
    let sides = projected["sides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            json!({
                "pokemon_left": s["pokemonLeft"],
                "conditions": s["sideConditions"],
                "pokemon": s["pokemon"].as_array().unwrap().iter().map(|m| json!({
                    "species":m["species"], "hp":m["hp"], "maxhp":m["maxhp"], "item":m["item"],
                    "ability":m["ability"], "status":m["status"], "boosts":m["boosts"],
                    "volatiles":m["volatiles"], "moves":m["moves"].as_array().unwrap().iter()
                        .map(|mv| json!({"id":mv["id"], "pp":mv["pp"]})).collect::<Vec<_>>(),
                })).collect::<Vec<_>>()
            })
        })
        .collect::<Vec<_>>();
    json!({"turn": b.turn, "ended":b.ended, "winner": b.winner, "field":projected["field"], "sides":sides})
}

struct Loss<'a> {
    limits: &'a Args,
    transitions: usize,
}

impl Loss<'_> {
    fn row(
        &mut self,
        b: &Battle,
        own: &JointAction,
        replies: &[JointAction],
        depth: u8,
    ) -> Result<Option<Branch>> {
        // Check for direct losses first. Deeper witnesses then cover all
        // subsequent P1 actions against P2's state-dependent uniform mix.
        for allow_deeper in [false, true] {
            if allow_deeper && depth < 2 {
                break;
            }
            for reply in replies {
                for seed in 0..self.limits.counter_seeds {
                    if self.transitions >= self.limits.counter_transitions {
                        return Ok(None);
                    }
                    self.transitions += 1;
                    let next = advance(b, own, reply, seed, false);
                    let continuation = if next.ended {
                        (next.winner == Some(1)).then(Vec::new)
                    } else if allow_deeper {
                        self.node(&next, depth - 1)?
                    } else {
                        None
                    };
                    if let Some(continuation) = continuation {
                        let traced = advance(b, own, reply, seed, true);
                        assert!(traced.state_key() == next.state_key());
                        return Ok(Some(Branch {
                            player_one: b.choice_string(own),
                            player_two: b.choice_string(reply),
                            seed,
                            draws: traced
                                .rng
                                .trace
                                .unwrap_or_default()
                                .iter()
                                .filter(|line| line.starts_with("random("))
                                .map(|line| line.split(" @ ").next().unwrap().to_owned())
                                .collect(),
                            after: state(&next),
                            next: continuation,
                        }));
                    }
                }
            }
        }
        Ok(None)
    }

    fn node(&mut self, b: &Battle, depth: u8) -> Result<Option<Vec<Branch>>> {
        validate_boundary(b)?;
        let replies = ordered(b, 1)?;
        let rows = ordered(b, 0)?;
        if rows.is_empty() || replies.is_empty() {
            return Err("nonterminal countertree node has no legal choice".into());
        }
        let mut tree = Vec::new();
        for own in rows {
            let Some(proof) = self.row(b, &own, &replies, depth)? else {
                return Ok(None);
            };
            tree.push(proof);
        }
        Ok(Some(tree))
    }
}

fn sampled_trace(
    mut b: Battle,
    root: [JointAction; 2],
    seed: u64,
    policy: PolicyKind,
) -> Result<serde_json::Value> {
    let mut rng = [
        Rng::new(rollout::mix(seed ^ 0xa1)),
        Rng::new(rollout::mix(seed ^ 0xb2)),
    ];
    b.rng = Rng::new(rollout::mix(seed));
    b.log_enabled = true;
    let initial = b.projection();
    let mut history = Vec::new();
    for i in 0..10 {
        if b.ended {
            break;
        }
        let choices = if i == 0 {
            root.clone()
        } else {
            [
                policy.choose(&b, 0, &mut rng[0])?,
                policy.choose(&b, 1, &mut rng[1])?,
            ]
        };
        let commands = choices.each_ref().map(|a| b.choice_string(a));
        b.log.clear();
        b.rng.trace = Some(Vec::new());
        actions::apply(&mut b, choices);
        let trace = b.rng.trace.take().unwrap();
        let draws = trace
            .iter()
            .filter(|line| line.starts_with("random("))
            .map(|line| line.split(" @ ").next().unwrap())
            .collect::<Vec<_>>();
        history.push(json!({
            "choices": commands, "after": b.projection(), "draws": draws, "log": b.log_lines(ninjask::battle::log::Viewer::Omniscient, 0),
        }));
    }
    Ok(json!({
        "initial":initial, "seed":seed, "policy":policy, "history":history,
        "ended": b.ended, "winner":b.winner,
    }))
}

fn main() -> Result<()> {
    let args = Args::parse();
    let p: Position = serde_json::from_slice(&fs::read(&args.fixture).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let b = p.build()?;
    validate_boundary(&b)?;
    let rows = ordered(&b, 0)?;
    let columns = ordered(&b, 1)?;
    for (side, choices) in b.sides.iter().zip([&rows, &columns]) {
        assert_eq!(side.pokemon_left, 2);
        assert_eq!(
            side.mons.iter().filter(|m| m.hp > 0 && !m.fainted).count(),
            2
        );
        assert!(
            choices
                .iter()
                .flatten()
                .all(|c| !matches!(c, ninjask::state::SlotChoice::Switch { .. }))
        );
    }
    let opening = rows
        .iter()
        .find(|row| b.choice_string(row) == args.opening)
        .ok_or("opening is not legal")?;
    if let Some((reply, seed)) = args.sample_reply.as_ref().zip(args.sample_seed) {
        let reply = columns
            .iter()
            .find(|row| b.choice_string(row) == *reply)
            .ok_or("sample reply is not legal")?;
        let output = sampled_trace(
            b,
            [opening.clone(), reply.clone()],
            seed,
            args.sample_policy,
        )?;
        println!(
            "{}",
            serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    let mut exact = Exact {
        limits: &args,
        work: ExactWork::default(),
        winners: HashMap::new(),
    };
    let replies = columns
        .iter()
        .map(|c| exact.reply(&b, opening, c, args.depth))
        .collect::<Result<Vec<_>>>()?;
    let win = replies.iter().all(|r| r.proof == "verified");
    let mut counter = Loss {
        limits: &args,
        transitions: 0,
    };
    let counter_replies = if let Some(reply) = &args.counter_reply {
        let i = columns
            .iter()
            .position(|a| b.choice_string(a) == *reply)
            .ok_or("counter reply is not legal")?;
        &columns[i..=i]
    } else {
        &columns[..]
    };
    let mut witnesses = Vec::new();
    let mut unresolved = Vec::new();
    for row in &rows {
        if (row == opening) != args.refute_opening {
            if args.refute_opening {
                unresolved.push(b.choice_string(row));
            }
            continue;
        }
        if let Some(witness) = counter.row(&b, row, counter_replies, args.depth)? {
            witnesses.push(witness);
        } else {
            unresolved.push(b.choice_string(row));
        }
    }
    let opening_refuted = args.refute_opening && !witnesses.is_empty();
    assert!(
        !(win && opening_refuted),
        "winning and losing certificates disagree"
    );
    println!("{}", serde_json::to_string_pretty(&json!({
        "opening": args.opening, "depth": args.depth, "root_actions": [rows.len(),columns.len()],
        "opening_refuted": opening_refuted,
        "exact_pair_cap": args.exact_pairs, "chance_paths_per_pair": args.chance_paths,
        "seeded_two_turn_prefilter": args.seeded_prefilter,
        "counter_transition_cap": args.counter_transitions, "counter_seeds":args.counter_seeds,
        "counter_reply_filter": args.counter_reply,
        "winning_line_verified": win, "unique_opening_verified": win && !args.refute_opening && unresolved.is_empty(),
        "winning_replies": replies, "exact_work": exact.work, "root": state(&b),
        "counter_transitions": counter.transitions, "loss_witnesses": witnesses, "unresolved": unresolved,
    })).map_err(|e| e.to_string())?);
    Ok(())
}
