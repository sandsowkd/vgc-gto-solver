use super::{
    Board, Lineup, Mixture, Sampling, VALIDATION_DRAWS, score_lineup, shortlist, validate_choices,
};
use crate::{
    actions,
    policy::{PolicyKind, sample_order},
    rollout::{play, sample_seed},
    solver::{self, Algorithm, ColumnGroup, SolverConfig},
};
use rayon::{ThreadPool, prelude::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, io::Write, time::Instant};

const STAGES: [&str; 2] = ["uniform", "prior_weighted"];
const ROWS: usize = 8;
const SAMPLES_PER_PAIR: u64 = 2;
const MAX_TURNS: u32 = 256;

struct Experiment {
    fixture: &'static str,
    weights: [u32; 6],
    depths: [[usize; 6]; 2],
    fit_seeds: [u64; 2],
    exhaustive: Sampling,
    confirmation: Option<Sampling>,
}

const EXPERIMENTS: [Experiment; 2] = [
    Experiment {
        fixture: "unequal-rain-sand",
        weights: [6, 3, 2, 1, 1, 1],
        depths: [[16; 6], [28, 20, 14, 12, 11, 11]],
        fit_seeds: [211, 431],
        exhaustive: Sampling {
            selection_seed: 6_432_393_186_145_031_109,
            selection_draws: 64,
            validation_seed: 11_772_682_419_935_737_683,
        },
        confirmation: Some(Sampling {
            selection_seed: 15_095_086_209_649_613_461,
            selection_draws: 256,
            validation_seed: 8_076_286_676_440_147_527,
        }),
    },
    Experiment {
        fixture: "reversed-rain-sand",
        weights: [1, 1, 1, 2, 3, 6],
        depths: [[16; 6], [11, 11, 12, 14, 20, 28]],
        fit_seeds: [619, 773],
        exhaustive: Sampling {
            selection_seed: 2_940_842_062_684_514_287,
            selection_draws: 64,
            validation_seed: 13_726_743_892_967_177_237,
        },
        confirmation: None,
    },
];

#[derive(Serialize, Deserialize)]
struct WeightedAction {
    choice: String,
    probability: f64,
    probability_bits: u64,
}

#[derive(Serialize, Deserialize)]
struct Fit {
    stage: String,
    depths: [usize; 6],
    attempts: usize,
    runtime_ms: f64,
    value: f64,
    nash_gap: f64,
    iterations: u64,
    support: Vec<WeightedAction>,
}

fn fit_prefix(
    pool: &ThreadPool,
    lineups: &[Lineup],
    seed: u64,
    stage: &str,
    depths: [usize; 6],
) -> Fit {
    let started = Instant::now();
    let root = &lineups[0].root;
    let legal = actions::legal(root, 0);
    let order = sample_order(root, 0, &legal, seed);
    let rows = &order[..ROWS];
    let mut columns = Vec::new();
    let mut groups = Vec::new();
    let mut full_width = 0;
    for (lineup, depth) in lineups.iter().zip(depths) {
        let ranked = sample_order(&lineup.root, 1, &lineup.replies, seed);
        let start = columns.len();
        for &index in &ranked[..depth] {
            columns.push((&lineup.root, full_width + index, &lineup.replies[index]));
        }
        groups.push(ColumnGroup {
            columns: start..columns.len(),
            probability: lineup.prior,
        });
        full_width += lineup.replies.len();
    }
    let payoff = pool.install(|| {
        rows.par_iter()
            .map(|&row| {
                columns
                    .iter()
                    .map(|(battle, column, reply)| {
                        let sum: f64 = (0..SAMPLES_PER_PAIR)
                            .map(|draw| {
                                let sample = sample_seed(seed, row * full_width + *column, draw);
                                let first = [legal[row].clone(), (*reply).clone()];
                                play(
                                    battle,
                                    Some(first),
                                    [PolicyKind::Greedy; 2],
                                    sample,
                                    MAX_TURNS,
                                    None,
                                )
                                .unwrap()
                                .utility
                                .expect("censored fit rollout prevents a point fit")
                            })
                            .sum();
                        sum / SAMPLES_PER_PAIR as f64
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    });
    let config = SolverConfig {
        algorithm: Algorithm::AlternatingRmPlus,
        ..SolverConfig::default()
    };
    let solution = solver::solve_grouped(&payoff, &groups, &config, None, None).unwrap();
    let support = rows
        .iter()
        .zip(solution.player1)
        .filter(|(_, probability)| *probability > 0.0)
        .map(|(&row, probability)| WeightedAction {
            choice: root.choice_string(&legal[row]),
            probability,
            probability_bits: probability.to_bits(),
        })
        .collect();
    Fit {
        stage: stage.into(),
        depths,
        attempts: rows.len() * columns.len() * SAMPLES_PER_PAIR as usize,
        runtime_ms: started.elapsed().as_secs_f64() * 1000.0,
        value: solution.value,
        nash_gap: solution.nash_gap,
        iterations: solution.iterations,
        support,
    }
}

#[test]
#[ignore = "run explicitly to generate the reserve prior allocation experiment"]
fn audit() {
    let fixture = std::env::var_os("VGC_PRIOR_FIXTURE").expect("set derived fixture path");
    let output = std::env::var_os("VGC_PRIOR_OUTPUT").expect("set new results path");
    let mut request: Value = serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    let board: Board = serde_json::from_value(request["board"].take()).unwrap();
    let lineups: Vec<_> = board
        .reserve_roots()
        .unwrap()
        .into_iter()
        .map(|r| Lineup::new(r.pair, Some(r.names), r.probability, r.battle))
        .collect();
    assert_eq!(lineups.len(), 6);
    let prior: Vec<_> = lineups.iter().map(|lineup| lineup.prior).collect();
    let experiment = EXPERIMENTS
        .iter()
        .find(|experiment| {
            let total = f64::from(experiment.weights.iter().sum::<u32>());
            prior
                .iter()
                .zip(experiment.weights)
                .all(|(actual, weight)| (actual - f64::from(weight) / total).abs() < 1e-15)
        })
        .expect("frozen reserve prior");
    let fixture = experiment.fixture;
    let root = &lineups[0].root;
    let rows = actions::legal(root, 0);
    for (pair, lineup) in lineups.iter().enumerate() {
        assert_eq!(lineup.pair, pair);
        assert_eq!(lineup.replies.len(), 178);
        assert_eq!(actions::legal(&lineup.root, 0), rows);
    }
    let legal: HashMap<_, _> = rows
        .iter()
        .map(|row| (root.choice_string(row), row))
        .collect();
    assert_eq!(legal.len(), rows.len());

    let prior_result =
        std::env::var_os("VGC_PRIOR_EXHAUSTIVE").map(|p| std::fs::read_to_string(p).unwrap());
    let mut sweeps = prior_result.as_ref().map(|text| {
        text.lines()
            .skip(1)
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
    });
    let sampling = if sweeps.is_some() {
        experiment
            .confirmation
            .expect("frozen shortlist confirmation")
    } else {
        experiment.exhaustive
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .unwrap();
    writeln!(out,"{}",json!({"audit_seed":sampling.validation_seed,"trials":VALIDATION_DRAWS,"max_turns":MAX_TURNS,
        "selection_seed":sampling.selection_seed,"selection_trials":sampling.selection_draws})).unwrap();
    for (fit_index, seed) in experiment.fit_seeds.into_iter().enumerate() {
        let original = sweeps.as_mut().map(|records| {
            let result = records
                .next()
                .expect("exhaustive reply results for this seed");
            assert_eq!(result["fixture"], fixture);
            assert_eq!(result["fit_seed"], seed);
            result
        });
        let fit_arm =
            |arm: usize| fit_prefix(&pool, &lineups, seed, STAGES[arm], experiment.depths[arm]);
        let strategies: [Fit; 2] = if let Some(result) = &original {
            serde_json::from_value(result["strategies"].clone()).unwrap()
        } else if fit_index == 0 {
            [fit_arm(0), fit_arm(1)]
        } else {
            let weighted = fit_arm(1);
            [fit_arm(0), weighted]
        };
        let mixtures: [Mixture<'_>; 2] = std::array::from_fn(|arm| {
            let fit = &strategies[arm];
            assert_eq!(fit.stage, STAGES[arm]);
            assert_eq!(fit.depths, experiment.depths[arm]);
            assert_eq!(fit.attempts, 1536);
            let mix: Mixture<'_> = fit
                .support
                .iter()
                .map(|a| {
                    let weight = f64::from_bits(a.probability_bits);
                    assert!((weight - a.probability).abs() < 1e-15);
                    (weight, legal[&a.choice])
                })
                .collect();
            assert!((mix.iter().map(|(weight, _)| weight).sum::<f64>() - 1.0).abs() < 1e-10);
            mix
        });
        let mut references = Vec::new();
        for (policy_index, policy) in [PolicyKind::Greedy, PolicyKind::Tactical]
            .into_iter()
            .enumerate()
        {
            let scope = fit_index * 2 + policy_index;
            let start = Instant::now();
            let selections: Vec<_> = lineups
                .iter()
                .enumerate()
                .map(|(i, lineup)| {
                    let candidates = original.as_ref().map(|r| {
                        let sweep = &r["references"][policy_index]["selections"][i];
                        assert_eq!(sweep["pair"], lineup.pair);
                        shortlist(sweep, lineup.replies.len(), mixtures.len())
                    });
                    score_lineup(
                        &pool, lineup, &mixtures, policy, scope, sampling, candidates,
                    )
                })
                .collect();
            let fit_ms = start.elapsed().as_millis();
            let selected: Vec<_> = selections.iter().map(|s| s.selected).collect();
            let start = Instant::now();
            let (outcomes, lineup_counts) = validate_choices(
                &pool,
                &lineups,
                &selected,
                &mixtures,
                policy,
                scope,
                sampling.validation_seed,
            );
            let audit_ms = start.elapsed().as_millis();
            references.push(
                json!({"policy":policy,"reply_fit_runtime_ms":fit_ms,"runtime_ms":audit_ms,
                "outcomes":outcomes,"lineup_counts":lineup_counts,"selections":selections}),
            );
            eprintln!("{fixture} seed {seed} {policy:?} in {fit_ms} + {audit_ms} ms");
        }
        serde_json::to_writer(
            &mut out,
            &json!({"fixture":fixture,"fit_seed":seed,"prior":prior,
            "strategies":strategies,"references":references}),
        )
        .unwrap();
        writeln!(out).unwrap();
    }
    assert!(
        sweeps
            .as_mut()
            .is_none_or(|records| records.next().is_none())
    );
}
