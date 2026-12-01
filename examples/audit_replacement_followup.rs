//! Compare the first Greedy and Tactical disagreement after a forced replacement.
use clap::Parser;
use ninjask::{Battle, battle::log::Viewer, rng::Rng, state::RequestState};
use rayon::prelude::*;
use serde::Serialize;
use std::{fs, path::PathBuf, time::Instant};
use vgc_gto_solver::{
    actions::{self, JointAction},
    battle::Position,
    policy::{Policy, PolicyKind},
    rollout::{self, mix},
};

const TURN_CAP: u32 = 256;
const POLICIES: [PolicyKind; 2] = [PolicyKind::Greedy, PolicyKind::Tactical];

#[derive(Parser)]
struct Args {
    #[arg(required = true)]
    fixtures: Vec<PathBuf>,
    #[arg(long, required = true)]
    trace_seed: Vec<u64>,
    #[arg(long, required = true)]
    reference_seed: u64,
    #[arg(long, default_value = "4096", value_parser = clap::value_parser!(u32).range(1..))]
    samples: u32,
    #[arg(long, default_value = "2", value_parser = clap::value_parser!(u32).range(1..))]
    threads: u32,
    /// Also test legal pairs with just one slot's Tactical action substituted.
    #[arg(long)]
    cross_slots: bool,
}

#[derive(Serialize)]
struct Trace {
    fixture: String,
    chooser: usize,
    replacement: actions::ActionDescription,
    trace_seed: u64,
    shared_actions: Vec<[String; 2]>,
    status: &'static str,
    disagreement: Option<Disagreement>,
}

#[derive(Serialize)]
struct Disagreement {
    turn: u32,
    greedy: actions::ActionDescription,
    tactical: actions::ActionDescription,
    opponent: actions::ActionDescription,
    audits: [Audit; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    sample_events: Option<[Vec<String>; 2]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    crossed: Vec<CrossedActions>,
}

#[derive(Serialize)]
struct CrossedActions {
    tactical_slot: usize,
    candidate: actions::ActionDescription,
    audits: [Audit; 2],
    sample_events: Vec<String>,
}

#[derive(Default, Serialize)]
struct Outcomes {
    wins: u32,
    draws: u32,
    losses: u32,
    censored: u32,
}

impl Outcomes {
    fn record(&mut self, result: Option<f64>) {
        match result {
            Some(1.0) => self.wins += 1,
            Some(0.0) => self.losses += 1,
            Some(_) => self.draws += 1,
            None => self.censored += 1,
        }
    }
}

#[derive(Serialize)]
struct Audit {
    chooser_policy: PolicyKind,
    greedy_first: Outcomes,
    tactical_first: Outcomes,
    censored_pairs: u32,
    utility_change_bounds: [f64; 2],
    simultaneous_95_interval: [f64; 2],
}

struct Budget {
    samples: u32,
    reference_seed: u64,
    radius: f64,
    cross_slots: bool,
}

fn audit(
    battle: &Battle,
    chooser: usize,
    chooser_policy: PolicyKind,
    first: &[&[JointAction; 2]; 2],
    budget: &Budget,
) -> vgc_gto_solver::Result<Audit> {
    let mut policies = [PolicyKind::Greedy; 2];
    policies[chooser] = chooser_policy;
    let mut greedy_first = Outcomes::default();
    let mut tactical_first = Outcomes::default();
    let mut censored_pairs = 0;
    let mut lower = 0.0;
    let mut upper = 0.0;
    for sample in 0..budget.samples {
        // Reuse the chance seed across the two forced actions and both follow-up policies.
        let seed = rollout::sample_seed(budget.reference_seed, 0, u64::from(sample));
        let evaluate = |index: usize, outcomes: &mut Outcomes| {
            let run = rollout::play(
                battle,
                Some(first[index].clone()),
                policies,
                seed,
                TURN_CAP,
                None,
            )?;
            let utility = run
                .utility
                .map(|value| if chooser == 0 { value } else { 1.0 - value });
            outcomes.record(utility);
            Ok::<_, String>(utility)
        };
        let greedy = evaluate(0, &mut greedy_first)?;
        let tactical = evaluate(1, &mut tactical_first)?;
        censored_pairs += u32::from(greedy.is_none() || tactical.is_none());
        lower += tactical.unwrap_or(0.0) - greedy.unwrap_or(1.0);
        upper += tactical.unwrap_or(1.0) - greedy.unwrap_or(0.0);
    }
    let bounds = [lower, upper].map(|sum| sum / f64::from(budget.samples));
    Ok(Audit {
        chooser_policy,
        greedy_first,
        tactical_first,
        censored_pairs,
        utility_change_bounds: bounds,
        simultaneous_95_interval: [
            (bounds[0] - budget.radius).max(-1.0),
            (bounds[1] + budget.radius).min(1.0),
        ],
    })
}

fn audit_pair(
    battle: &Battle,
    chooser: usize,
    arms: [&[JointAction; 2]; 2],
    budget: &Budget,
) -> vgc_gto_solver::Result<[Audit; 2]> {
    let [greedy, tactical] = POLICIES.map(|policy| audit(battle, chooser, policy, &arms, budget));
    Ok([greedy?, tactical?])
}

fn sample_events(battle: &Battle, first: &[JointAction; 2], budget: &Budget) -> Vec<String> {
    let mut b = battle.clone();
    b.rng = Rng::new(mix(rollout::sample_seed(budget.reference_seed, 0, 0)));
    b.log.clear();
    b.log_enabled = true;
    actions::apply(&mut b, first.clone());
    b.log
        .iter()
        .map(|line| line.render(Viewer::Omniscient).to_owned())
        .collect()
}

fn cross_slots(
    battle: &Battle,
    chooser: usize,
    greedy: &[JointAction; 2],
    tactical: &[JointAction; 2],
    budget: &Budget,
) -> vgc_gto_solver::Result<Vec<CrossedActions>> {
    let legal = actions::legal(battle, chooser);
    let mut crossed = Vec::new();
    if !matches!((&greedy[chooser][..], &tactical[chooser][..]), ([a, b], [c, d]) if a != c && b != d)
    {
        return Ok(crossed);
    }
    for slot in 0..2 {
        let mut candidate = greedy.clone();
        candidate[chooser][slot] = tactical[chooser][slot];
        if legal.contains(&candidate[chooser]) {
            crossed.push(CrossedActions {
                tactical_slot: slot + 1,
                candidate: describe(battle, chooser, &candidate[chooser]),
                audits: audit_pair(battle, chooser, [greedy, &candidate], budget)?,
                sample_events: sample_events(battle, &candidate, budget),
            });
        }
    }
    Ok(crossed)
}

fn describe(battle: &Battle, side: usize, action: &JointAction) -> actions::ActionDescription {
    let mut description = actions::describe(battle, side, std::slice::from_ref(action)).remove(0);
    description.index = actions::legal(battle, side)
        .iter()
        .position(|legal| legal == action)
        .expect("described action must be legal");
    description
}

fn trace(
    root: &Battle,
    fixture: &str,
    chooser: usize,
    incoming: &JointAction,
    trace_seed: u64,
    budget: &Budget,
) -> vgc_gto_solver::Result<Trace> {
    let mut battle = root.clone();
    battle.rng = Rng::new(mix(trace_seed));
    let mut rng = [
        Rng::new(mix(trace_seed ^ 0xa1)),
        Rng::new(mix(trace_seed ^ 0xb2)),
    ];
    let mut replacement = [Vec::new(), Vec::new()];
    replacement[chooser].clone_from(incoming);
    actions::apply(&mut battle, replacement);
    let mut result = Trace {
        fixture: fixture.into(),
        chooser: chooser + 1,
        replacement: describe(root, chooser, incoming),
        trace_seed,
        shared_actions: Vec::new(),
        status: "capped_before_disagreement",
        disagreement: None,
    };
    let opponent = 1 - chooser;
    while !battle.ended
        && battle.turn.saturating_sub(root.turn) < TURN_CAP
        && result.shared_actions.len() < TURN_CAP as usize * 4
    {
        let tactical = PolicyKind::Tactical.choose(&battle, chooser, &mut rng[chooser].clone())?;
        let mut first = [Vec::new(), Vec::new()];
        first[chooser] = PolicyKind::Greedy.choose(&battle, chooser, &mut rng[chooser])?;
        first[opponent] = PolicyKind::Greedy.choose(&battle, opponent, &mut rng[opponent])?;
        if tactical != first[chooser] {
            let mut tactical_first = first.clone();
            tactical_first[chooser] = tactical;
            let arms = [&first, &tactical_first];
            let crossed = if budget.cross_slots {
                cross_slots(&battle, chooser, &first, &tactical_first, budget)?
            } else {
                Vec::new()
            };
            result.status = "disagreement";
            result.disagreement = Some(Disagreement {
                turn: battle.turn,
                greedy: describe(&battle, chooser, &arms[0][chooser]),
                tactical: describe(&battle, chooser, &arms[1][chooser]),
                opponent: describe(&battle, opponent, &arms[0][opponent]),
                audits: audit_pair(&battle, chooser, arms, budget)?,
                sample_events: budget
                    .cross_slots
                    .then(|| arms.map(|arm| sample_events(&battle, arm, budget))),
                crossed,
            });
            return Ok(result);
        }
        result
            .shared_actions
            .push(first.each_ref().map(|action| battle.choice_string(action)));
        actions::apply(&mut battle, first);
    }
    if battle.ended {
        result.status = "ended_without_disagreement";
    }
    Ok(result)
}

fn traces(args: &Args) -> Result<Vec<Trace>, Box<dyn std::error::Error>> {
    let mut roots = Vec::new();
    for path in &args.fixtures {
        let position: Position = serde_json::from_slice(&fs::read(path)?)?;
        let root = position.build()?;
        let chooser = match [root.side_needs_choice(0), root.side_needs_choice(1)] {
            [true, false] => 0,
            [false, true] => 1,
            _ => return Err("expected a unilateral replacement".into()),
        };
        let choices = actions::legal(&root, chooser);
        if root.request != RequestState::Switch || !root.queue.is_empty() || choices.len() != 2 {
            return Err("expected two legal replacements with an empty queue".into());
        }
        let fixture = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("invalid fixture filename")?;
        roots.push((root, fixture, chooser, choices));
    }
    let mut paths = Vec::new();
    for (root, fixture, chooser, choices) in &roots {
        for choice in choices {
            for &trace_seed in &args.trace_seed {
                paths.push((root, *fixture, *chooser, choice, trace_seed));
            }
        }
    }
    // Paired differences are in [-1, 1]. Cover both policies and all planned paths.
    let comparisons = comparisons_per_trace(args.cross_slots) * paths.len();
    let budget = Budget {
        samples: args.samples,
        reference_seed: args.reference_seed,
        radius: (2.0 * (2.0 * comparisons as f64 / 0.05).ln() / f64::from(args.samples)).sqrt(),
        cross_slots: args.cross_slots,
    };
    let work = || {
        paths
            .par_iter()
            .map(|&(root, name, chooser, choice, seed)| {
                trace(root, name, chooser, choice, seed, &budget)
            })
            .collect::<vgc_gto_solver::Result<Vec<_>>>()
    };
    Ok(rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads as usize)
        .build()?
        .install(work)?)
}

fn comparisons_per_trace(cross_slots: bool) -> usize {
    POLICIES.len() * if cross_slots { 3 } else { 1 }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let started = Instant::now();
    let traces = traces(&args)?;
    serde_json::to_writer_pretty(
        std::io::stdout().lock(),
        &serde_json::json!({
            "reference_seed": args.reference_seed,
            "samples_per_action": args.samples,
            "elapsed_seconds": started.elapsed().as_secs_f64(),
            "threads": args.threads,
            "turn_cap": TURN_CAP,
            "planned_comparisons": traces.len() * comparisons_per_trace(args.cross_slots),
            "traces": traces,
        }),
    )?;
    Ok(())
}
