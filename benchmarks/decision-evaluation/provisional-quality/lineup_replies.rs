use super::Board;
use crate as engine;
use crate::{
    actions::{self, JointAction},
    policy::PolicyKind,
    rollout::{mix, sample_seed},
};
use ninjask::Battle;
use rayon::{ThreadPool, prelude::*};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    io::Write,
    time::Instant,
};

#[path = "reply_rollouts.rs"]
mod reply_rollouts;
use reply_rollouts::{Counts, Mixture, play_choices, uniform};

#[path = "prior_allocation.rs"]
mod prior_allocation;

const FIT_SEED: u64 = 3_318_129_907_823_630_969;
const VALIDATION_SEED: u64 = 10_587_028_792_631_191_571;
const FIT_DRAWS: usize = 64;
const VALIDATION_DRAWS: usize = 4_096;
const STAGES: [&str; 3] = ["depth_8_single", "depth_8_four", "depth_16_single"];
const ASYMMETRIC_STAGES: [&str; 3] = ["depth_8_four", "depth_16_single", "depth_8x16_two"];

#[derive(Clone, Copy)]
struct Sampling {
    selection_seed: u64,
    selection_draws: usize,
    validation_seed: u64,
}

fn shortlist(sweep: &Value, legal_count: usize, arms: usize) -> Vec<usize> {
    let counts: Vec<Vec<Counts>> =
        serde_json::from_value(sweep["response_counts"].clone()).unwrap();
    assert_eq!(counts.len(), legal_count);
    assert!(counts.iter().all(|row| row.len() == arms));
    let mut pool = BTreeSet::new();
    for (arm, _) in counts[0].iter().enumerate() {
        let mut indices: Vec<_> = (0..legal_count).collect();
        indices.sort_unstable_by_key(|&index| (counts[index][arm].twice_upper_sum(), index));
        pool.extend(indices.into_iter().take(3));
    }
    pool.into_iter().collect()
}

struct Lineup {
    pair: usize,
    names: Option<[String; 2]>,
    prior: f64,
    root: Battle,
    replies: Vec<JointAction>,
}

impl Lineup {
    fn new(pair: usize, names: Option<[String; 2]>, prior: f64, mut root: Battle) -> Self {
        root.log_enabled = false;
        root.log.clear();
        let replies = actions::legal(&root, 1);
        assert!(!replies.is_empty());
        Self {
            pair,
            names,
            prior,
            root,
            replies,
        }
    }
}

#[derive(Serialize)]
#[serde(bound(
    serialize = "[Counts; N]: Serialize, [usize; N]: Serialize, [String; N]: Serialize"
))]
struct Selection<const N: usize> {
    pair: usize,
    names: Option<[String; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    candidate_indices: Option<Vec<usize>>,
    response_counts: Vec<[Counts; N]>,
    selected: [usize; N],
    selected_choices: [String; N],
}

fn score_lineup<const N: usize>(
    pool: &ThreadPool,
    lineup: &Lineup,
    mixtures: &[Mixture<'_>; N],
    policy: PolicyKind,
    scope: usize,
    sampling: Sampling,
    candidate_indices: Option<Vec<usize>>,
) -> Selection<N> {
    let all_indices: Vec<_> = (0..lineup.replies.len()).collect();
    let indices = candidate_indices.as_ref().unwrap_or(&all_indices);
    let response_counts = pool.install(|| {
        indices
            .par_iter()
            .map(|&index| {
                let reply = &lineup.replies[index];
                let mut counts = [Counts::default(); N];
                for draw in 0..sampling.selection_draws {
                    let seed = sample_seed(
                        sampling.selection_seed,
                        scope * 6 + lineup.pair,
                        draw as u64,
                    );
                    let outcomes = play_choices(&lineup.root, mixtures, [reply; N], policy, seed);
                    for (count, utility) in counts.iter_mut().zip(outcomes) {
                        count.add(utility);
                    }
                }
                counts
            })
            .collect::<Vec<_>>()
    });
    let selected = std::array::from_fn(|arm| {
        let index = response_counts
            .iter()
            .enumerate()
            .min_by_key(|(index, counts)| (counts[arm].twice_upper_sum(), indices[*index]))
            .expect("legal opponent replies")
            .0;
        indices[index]
    });
    let selected_choices = selected.map(|index| lineup.root.choice_string(&lineup.replies[index]));
    Selection {
        pair: lineup.pair,
        names: lineup.names.clone(),
        candidate_indices,
        response_counts,
        selected,
        selected_choices,
    }
}

fn validate_choices<const N: usize>(
    pool: &ThreadPool,
    lineups: &[Lineup],
    selected: &[[usize; N]],
    mixtures: &[Mixture<'_>; N],
    policy: PolicyKind,
    scope: usize,
    validation_seed: u64,
) -> (Vec<[Option<f64>; N]>, Vec<usize>) {
    let total: f64 = lineups.iter().map(|lineup| lineup.prior).sum();
    let choices = pool.install(|| {
        (0..VALIDATION_DRAWS)
            .into_par_iter()
            .map(|draw| {
                let seed = sample_seed(validation_seed, scope, draw as u64);
                let target = uniform(mix(seed ^ 0x11)) * total;
                let mut cumulative = 0.0;
                let index = lineups
                    .iter()
                    .position(|lineup| {
                        cumulative += lineup.prior;
                        cumulative > target
                    })
                    .unwrap_or(lineups.len() - 1);
                let lineup = &lineups[index];
                let replies = selected[index].map(|column| &lineup.replies[column]);
                (
                    play_choices(&lineup.root, mixtures, replies, policy, seed),
                    index,
                )
            })
            .collect::<Vec<_>>()
    });
    let mut counts = vec![0; lineups.len()];
    let outcomes = choices
        .into_iter()
        .map(|(outcomes, index)| {
            counts[index] += 1;
            outcomes
        })
        .collect();
    (outcomes, counts)
}

fn fixtures() -> [(&'static str, Board); 3] {
    let parse_board = |text: &str| {
        let mut request: Value = serde_json::from_str(text).unwrap();
        serde_json::from_value(request["board"].take()).unwrap()
    };
    [
        (
            "weighted-rain-sand",
            parse_board(include_str!(
                "../sampling-window/weighted-rain-sand-request.json"
            )),
        ),
        (
            "gengar-snow",
            parse_board(include_str!(
                "../solve-stream-parser/gengar-snow-request.json"
            )),
        ),
        (
            "trick-room-rain",
            Board {
                position: serde_json::from_str(include_str!("../fixtures/trick-room-rain.json"))
                    .unwrap(),
                history: Vec::new(),
                unknown_reserves: None,
            },
        ),
    ]
}

#[test]
#[ignore = "run explicitly to generate the targeted reserve reply audit"]
fn audit() {
    let input = std::env::var_os("VGC_LINEUP_REPLY_INPUT").expect("set input archive path");
    let output = std::env::var_os("VGC_LINEUP_REPLY_OUTPUT").expect("set new results path");
    let source = std::fs::read_to_string(input).unwrap();
    let exhaustive = std::env::var_os("VGC_LINEUP_REPLY_SHORTLIST")
        .map(|path| std::fs::read_to_string(path).unwrap());
    let mut sweeps = exhaustive.as_ref().map(|text| {
        text.lines()
            .skip(1)
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
    });
    let mut fits = source
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    let header = fits.next().expect("archived fit metadata");
    let archive_seed = header["audit_seed"].as_u64().expect("archived audit seed");
    let (stages, fit_seeds, sampling) = match (archive_seed, exhaustive.is_some()) {
        (15_677_661_961_700_238_113, false) => (
            STAGES,
            [23, 73],
            Sampling {
                selection_seed: FIT_SEED,
                selection_draws: FIT_DRAWS,
                validation_seed: VALIDATION_SEED,
            },
        ),
        (15_677_661_961_700_238_113, true) => (
            STAGES,
            [23, 73],
            Sampling {
                selection_seed: 15_458_403_699_634_345_001,
                selection_draws: 256,
                validation_seed: 4_927_223_825_110_397_307,
            },
        ),
        (8_833_587_423_577_708_841, false) => (
            ASYMMETRIC_STAGES,
            [103, 149],
            Sampling {
                selection_seed: 9_619_193_552_030_454_139,
                selection_draws: FIT_DRAWS,
                validation_seed: 4_545_166_403_582_908_583,
            },
        ),
        _ => panic!("unsupported archived fit metadata"),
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
    writeln!(
        out,
        "{}",
        json!({"audit_seed":sampling.validation_seed,"trials":VALIDATION_DRAWS,"max_turns":256,
                            "selection_seed":sampling.selection_seed,"selection_trials":sampling.selection_draws})
    )
    .unwrap();
    for (fixture_index, (fixture, board)) in fixtures().into_iter().enumerate() {
        let reserves = board.reserve_roots().unwrap();
        let lineups: Vec<_> = if reserves.is_empty() {
            vec![Lineup::new(0, None, 1.0, board.build().unwrap())]
        } else {
            reserves
                .into_iter()
                .map(|r| Lineup::new(r.pair, Some(r.names), r.probability, r.battle))
                .collect()
        };
        let rows = actions::legal(&lineups[0].root, 0);
        assert!(
            lineups
                .iter()
                .all(|lineup| actions::legal(&lineup.root, 0) == rows)
        );
        let legal: HashMap<_, _> = rows
            .iter()
            .map(|a| (lineups[0].root.choice_string(a), a))
            .collect();
        assert_eq!(rows.len(), legal.len());
        let prior: Vec<_> = lineups.iter().map(|lineup| lineup.prior).collect();
        for (fit_index, fit_seed) in fit_seeds.into_iter().enumerate() {
            let fit = fits.next().expect("archived fit");
            assert_eq!(fit["fixture"], fixture);
            assert_eq!(fit["fit_seed"], fit_seed);
            let sweep = sweeps.as_mut().map(|records| {
                let record = records
                    .next()
                    .expect("exhaustive reply results for archived fit");
                for key in ["fixture", "fit_seed", "prior", "strategies"] {
                    assert_eq!(record[key], fit[key]);
                }
                record
            });
            let archived: Vec<f64> = serde_json::from_value(fit["prior"].clone()).unwrap();
            assert_eq!(prior.len(), archived.len());
            assert!(
                prior
                    .iter()
                    .zip(&archived)
                    .all(|(a, b)| (a - b).abs() < 1e-12)
            );
            let strategies = fit["strategies"].as_array().unwrap();
            assert_eq!(strategies.len(), stages.len());
            let mixtures: [Mixture<'_>; 3] = std::array::from_fn(|arm| {
                assert_eq!(strategies[arm]["stage"], stages[arm]);
                let mixture: Mixture<'_> = strategies[arm]["support"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|a| {
                        (
                            a["probability"].as_f64().unwrap(),
                            legal[a["choice"].as_str().unwrap()],
                        )
                    })
                    .collect();
                assert!(
                    (mixture.iter().map(|(weight, _)| weight).sum::<f64>() - 1.0).abs() < 1e-10
                );
                mixture
            });
            let mut references = Vec::new();
            for (policy_index, policy) in [PolicyKind::Greedy, PolicyKind::Tactical]
                .into_iter()
                .enumerate()
            {
                let scope = (fixture_index * 2 + fit_index) * 2 + policy_index;
                let start = Instant::now();
                let selections: Vec<_> = lineups
                    .iter()
                    .enumerate()
                    .map(|(lineup_index, lineup)| {
                        let candidates = sweep.as_ref().map(|record| {
                            let result =
                                &record["references"][policy_index]["selections"][lineup_index];
                            assert_eq!(result["pair"], lineup.pair);
                            shortlist(result, lineup.replies.len(), mixtures.len())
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
                eprintln!("{fixture} seed {fit_seed} {policy:?} in {fit_ms} + {audit_ms} ms");
            }
            serde_json::to_writer(
                &mut out,
                &json!({"fixture":fixture,"fit_seed":fit_seed,"prior":prior,
                "strategies":strategies,"references":references}),
            )
            .unwrap();
            writeln!(out).unwrap();
        }
    }
    assert!(fits.next().is_none());
    assert!(
        sweeps
            .as_mut()
            .is_none_or(|records| records.next().is_none())
    );
}
