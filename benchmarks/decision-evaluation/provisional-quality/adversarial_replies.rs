use ninjask::Battle;
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::HashMap, io::Write, path::PathBuf, time::Instant};
use vgc_gto_solver::{
    actions::{self, JointAction},
    battle::Position,
    policy::PolicyKind,
    rollout::{mix, play, sample_seed},
};

const SELECTION_SEED: u64 = 12_476_982_897_784_155_211;
const AUDIT_SEED: u64 = 17_204_746_616_972_002_019;
const SELECTION_TRIALS: usize = 64;
const TRIALS: usize = 4_096;
const MAX_TURNS: u32 = 256;

type Mixture<'a> = Vec<(f64, &'a JointAction)>;

#[derive(Clone, Copy, Default, Serialize)]
struct Counts {
    wins: usize,
    losses: usize,
    draws: usize,
    censored: usize,
}

impl Counts {
    fn add(&mut self, value: Option<f64>) {
        match value {
            Some(1.0) => self.wins += 1,
            Some(0.0) => self.losses += 1,
            Some(0.5) => self.draws += 1,
            None => self.censored += 1,
            _ => panic!("invalid terminal utility"),
        }
    }

    fn twice_upper_sum(self) -> usize {
        2 * self.wins + self.draws + 2 * self.censored
    }
}

fn row_from_uniform<'a>(mixture: &Mixture<'a>, unit: f64) -> &'a JointAction {
    let threshold = unit * mixture.iter().map(|(weight, _)| weight).sum::<f64>();
    let mut cumulative = 0.0;
    mixture
        .iter()
        .find_map(|(weight, action)| {
            cumulative += weight;
            (cumulative > threshold).then_some(*action)
        })
        .expect("positive normalized weights")
}

fn play_triple(
    root: &Battle,
    mixtures: &[Mixture<'_>; 3],
    replies: [&JointAction; 3],
    policy: PolicyKind,
    seed: u64,
) -> [Option<f64>; 3] {
    let unit = (mix(seed ^ 0x22) >> 11) as f64 / ((1_u64 << 53) as f64);
    let rollout_seed = mix(seed ^ 0x44);
    std::array::from_fn(|i| {
        let row = row_from_uniform(&mixtures[i], unit);
        let result = play(
            root,
            Some([row.clone(), replies[i].clone()]),
            [policy; 2],
            rollout_seed,
            MAX_TURNS,
            None,
        )
        .expect("terminal rollout");
        assert!(!result.cancelled_for_budget);
        result.utility
    })
}

fn main() {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [fixture, archive, output] = paths.as_slice() else {
        panic!("usage: adversarial_replies FIXTURE ARCHIVE_JSONL OUTPUT_JSONL");
    };
    let request: Value = serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    let board = &request["board"];
    assert!(board["unknown_reserves"].is_null());
    assert!(board["history"].is_null() || board["history"].as_array().is_some_and(Vec::is_empty));
    let position: Position = serde_json::from_value(board["position"].clone()).unwrap();
    let mut root = position.build().unwrap();
    root.log_enabled = false;
    root.log.clear();
    let row_actions = actions::legal(&root, 0);
    assert_eq!(row_actions.len(), 214);
    let legal_rows: HashMap<_, _> = row_actions
        .iter()
        .map(|a| (root.choice_string(a), a))
        .collect();
    assert_eq!(legal_rows.len(), row_actions.len());
    let columns = actions::legal(&root, 1);
    assert_eq!(columns.len(), 306);

    let source = std::fs::read_to_string(archive).unwrap();
    let fit = source
        .lines()
        .skip(1)
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|fit| fit["fixture"] == "gengar-snow" && fit["fit_seed"] == 1)
        .expect("archived Gengar–snow seed 1 fit");
    let strategies = fit["strategies"].as_array().unwrap();
    assert_eq!(strategies.len(), 3);
    let mixtures: [Mixture<'_>; 3] = std::array::from_fn(|i| {
        assert_eq!(strategies[i]["stage"], ["depth_8", "depth_96", "full"][i]);
        let mixture: Mixture<'_> = strategies[i]["support"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["probability"].as_f64().unwrap(),
                    legal_rows[r["choice"].as_str().unwrap()],
                )
            })
            .collect();
        assert!((mixture.iter().map(|(w, _)| w).sum::<f64>() - 1.0).abs() < 1e-10);
        mixture
    });

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let mut references = Vec::new();
    for (scope, policy) in [PolicyKind::Greedy, PolicyKind::Tactical]
        .into_iter()
        .enumerate()
    {
        let start = Instant::now();
        let response_counts = pool.install(|| {
            columns
                .par_iter()
                .map(|reply| {
                    let mut counts = [Counts::default(); 3];
                    for trial in 0..SELECTION_TRIALS {
                        let seed = sample_seed(SELECTION_SEED, scope, trial as u64);
                        let outcomes = play_triple(&root, &mixtures, [reply; 3], policy, seed);
                        for (count, outcome) in counts.iter_mut().zip(outcomes) {
                            count.add(outcome);
                        }
                    }
                    counts
                })
                .collect::<Vec<_>>()
        });
        let selected: [usize; 3] = std::array::from_fn(|i| {
            response_counts
                .iter()
                .enumerate()
                .min_by_key(|(column, counts)| (counts[i].twice_upper_sum(), *column))
                .unwrap()
                .0
        });
        let fit_ms = start.elapsed().as_millis();
        let replies = selected.map(|i| &columns[i]);
        let start = Instant::now();
        let outcomes = pool.install(|| {
            (0..TRIALS)
                .into_par_iter()
                .map(|trial| {
                    let seed = sample_seed(AUDIT_SEED, scope, trial as u64);
                    play_triple(&root, &mixtures, replies, policy, seed)
                })
                .collect::<Vec<_>>()
        });
        let audit_ms = start.elapsed().as_millis();
        references.push(
            json!({"policy":policy, "runtime_ms":audit_ms, "reply_fit_runtime_ms":fit_ms,
            "lineup_counts":[TRIALS], "outcomes":outcomes, "response_counts":response_counts,
            "selected":selected, "selected_choices": replies.map(|r| root.choice_string(r))}),
        );
        eprintln!("audited {policy:?} replies in {fit_ms} + {audit_ms} ms");
    }

    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .unwrap();
    writeln!(
        out,
        "{}",
        json!({"audit_seed":AUDIT_SEED, "trials":TRIALS, "max_turns":MAX_TURNS,
                              "selection_seed":SELECTION_SEED, "selection_trials":SELECTION_TRIALS})
    )
    .unwrap();
    serde_json::to_writer(
        &mut out,
        &json!({"fixture":"gengar-snow", "fit_seed":1,
        "strategies":strategies, "prior":[1.0], "references":references}),
    )
    .unwrap();
    writeln!(out).unwrap();
}
