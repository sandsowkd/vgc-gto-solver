//! Read-only replay frames for recorded turns and sampled solver continuations.
use super::{ApiError, ApiResult, App, Board, select_choices};
use crate::{Result, policy::PolicyKind, rollout};
use axum::{Json, extract::State, http::StatusCode};
use ninjask::{Battle, battle::log::Viewer, state::RequestState};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    time::{Duration, Instant},
};

const SAMPLES: u64 = 16;
const TURN_LIMIT: u32 = 32;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    board: Board,
    preview: Option<Preview>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    choices: [String; 2],
    policies: [PolicyKind; 2],
    seed: u64,
    max_turns: u32,
    pair: Option<usize>,
}

#[derive(Serialize)]
pub(super) struct Replay {
    frames: Vec<Frame>,
    /// Player 1 wins, Player 2 wins, draws and unfinished samples.
    sample_counts: Option<[u32; 4]>,
}

#[derive(Serialize)]
struct Frame {
    turn: u32,
    active: [[Option<ActiveMon>; 2]; 2],
    remaining: [usize; 2],
    weather: Option<&'static str>,
    terrain: Option<&'static str>,
    trick_room: u8,
    replacement: bool,
    ended: bool,
    winner: Option<usize>,
    events: Vec<String>,
}

#[derive(Serialize)]
struct ActiveMon {
    species: String,
    hp: u16,
    max_hp: u16,
    status: &'static str,
}

#[derive(Default)]
struct Recorder {
    frames: Vec<Frame>,
    logged: usize,
}

impl Recorder {
    fn capture(&mut self, b: &Battle) {
        self.frames.push(Frame {
            turn: b.turn,
            active: std::array::from_fn(|side| {
                std::array::from_fn(|slot| {
                    let team = &b.sides[side];
                    let mon = team
                        .mons
                        .get(slot)
                        .filter(|mon| slot < team.n_active && (mon.is_active || mon.hp == 0))?;
                    Some(ActiveMon {
                        species: b.dex.species(mon.species).name.clone(),
                        hp: mon.hp,
                        max_hp: mon.maxhp,
                        status: mon.status.id(),
                    })
                })
            }),
            remaining: b.sides.each_ref().map(|side| side.pokemon_left),
            weather: b.field.weather.map(|weather| weather.id()),
            terrain: b.field.terrain.map(|terrain| terrain.id()),
            trick_room: b.field.trick_room,
            replacement: b.request == RequestState::Switch,
            ended: b.ended,
            winner: b.winner,
            events: b.log_lines(Viewer::Omniscient, self.logged),
        });
        self.logged = b.log.len();
    }
}

pub(super) async fn load(
    State(app): State<App>,
    Json(request): Json<Request>,
) -> ApiResult<Replay> {
    let permit = if request.preview.is_some() {
        Some(app.permits.clone().try_acquire_owned().map_err(|_| {
            ApiError(
                StatusCode::TOO_MANY_REQUESTS,
                "The solver is busy. Try the sample battle again in a moment.".into(),
            )
        })?)
    } else {
        None
    };
    let replay = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        match request.preview {
            Some(preview) => sample(request.board, preview),
            None => history(request.board),
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Json(replay))
}

fn history(board: Board) -> Result<Replay> {
    if board.unknown_reserves.is_some() || board.history.is_empty() {
        return Err("Replay needs a concrete board with at least one played decision".into());
    }
    let mut recorder = Recorder::default();
    board.replay(|b| recorder.capture(b))?;
    Ok(Replay {
        frames: recorder.frames,
        sample_counts: None,
    })
}

fn sample(board: Board, preview: Preview) -> Result<Replay> {
    let mut root = match preview.pair {
        Some(pair) => {
            board
                .reserve_roots()?
                .into_iter()
                .find(|lineup| lineup.pair == pair)
                .ok_or("This reserve pair is no longer available")?
                .battle
        }
        None if board.unknown_reserves.is_none() => board.build()?,
        None => return Err("Choose a concrete reserve pair for the sample battle".into()),
    };
    if root.ended {
        return Err("This battle has already ended".into());
    }
    let actions = select_choices(&root, &preview.choices)?;
    let limit = preview.max_turns.clamp(1, TURN_LIMIT);
    root.log_enabled = false;
    root.log.clear();
    let deadline = Instant::now() + Duration::from_millis(2_000);
    let mut counts = [0; 4];
    let mut first_seed = [None; 4];
    for i in 0..SAMPLES {
        let seed = rollout::sample_seed(preview.seed, 0, i);
        let outcome = rollout::play(
            &root,
            Some(actions.clone()),
            preview.policies,
            seed,
            limit,
            Some(deadline),
        )?;
        let category = match outcome.utility {
            Some(1.0) => 0,
            Some(0.0) => 1,
            Some(_) => 2,
            None => 3,
        };
        counts[category] += 1;
        first_seed[category].get_or_insert(seed);
        if outcome.cancelled_for_budget || Instant::now() >= deadline {
            break;
        }
    }
    // Prefer a completed result. Frequency ties keep the first outcome in this order.
    let category = (0..3).max_by_key(|&i| (counts[i], Reverse(i))).unwrap();
    let seed = first_seed[category]
        .or(first_seed[3])
        .expect("one sample attempted");
    root.log_enabled = true;
    let mut recorder = Recorder::default();
    recorder.capture(&root);
    rollout::trace(
        &root,
        actions,
        preview.policies,
        seed,
        limit,
        Instant::now() + Duration::from_secs(2),
        |b| recorder.capture(b),
    )?;
    Ok(Replay {
        frames: recorder.frames,
        sample_counts: Some(counts),
    })
}
