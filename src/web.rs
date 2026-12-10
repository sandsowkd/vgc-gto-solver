//! Local HTTP application: native jobs, bounded work and replay-based exploration.
use crate::{
    actions,
    battle::{Pokemon, Position},
    control::{Control, Progress},
    data::{self, Regulation},
    search::{
        self, ReserveRoot, SamplingMode, SearchConfig, SearchResult, provisional::Checkpoint,
    },
};
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, Request, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use futures_util::stream;
use ninjask::{Battle, Dex, battle::log::Viewer, rng::Rng, state::RequestState};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use tower_http::services::{ServeDir, ServeFile};

mod draft;
mod manual;
mod replay;

type ApiResult<T> = Result<Json<T>, ApiError>;
pub struct ApiError(StatusCode, String);
impl From<String> for ApiError {
    fn from(s: String) -> Self {
        Self(StatusCode::UNPROCESSABLE_ENTITY, s)
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error":{"message":self.1}}))).into_response()
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub choices: [String; 2],
    pub seed: u64,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub position: Position,
    #[serde(default)]
    pub history: Vec<Step>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unknown_reserves: Option<UnknownReserves>,
}

const RESERVE_PAIRS: [[usize; 2]; 6] = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnknownReserves {
    candidates: [Pokemon; 4],
    #[serde(default = "equal_reserve_weights")]
    weights: [f64; 6],
}

fn equal_reserve_weights() -> [f64; 6] {
    [1.0; 6]
}

fn species_key(dex: &Dex, p: &Pokemon) -> String {
    dex.species_id(&p.species)
        .map(|i| data::id(&dex.species(i).base_species))
        .unwrap_or_else(|| data::id(&p.species))
}

fn unique_species(dex: &Dex, team: &[Pokemon]) -> crate::Result<()> {
    let keys: Vec<_> = team.iter().map(|p| species_key(dex, p)).collect();
    if keys
        .iter()
        .enumerate()
        .any(|(i, key)| keys[..i].contains(key))
    {
        return Err("Species Clause: duplicate species on a side".into());
    }
    Ok(())
}
impl Board {
    fn build(&self) -> crate::Result<Battle> {
        self.replay(|_| {})
    }

    fn replay(&self, mut observe: impl FnMut(&Battle)) -> crate::Result<Battle> {
        if self.history.len() > 80
            || !self.position.replay.is_empty()
            || self.position.projection.is_some()
            || self.position.packed_teams.is_some()
        {
            return Err("Web positions require explicit teams and at most 80 replay steps".into());
        }
        if let Some(teams) = &self.position.teams {
            let dex = self.position.regulation.dex();
            for team in teams {
                unique_species(&dex, team)?;
                for (i, p) in team.iter().enumerate() {
                    if p.item.as_ref().is_some_and(|item| {
                        team[..i].iter().any(|q| {
                            q.item
                                .as_ref()
                                .is_some_and(|q| data::id(q) == data::id(item))
                        })
                    }) {
                        return Err("Item Clause: duplicate held item on a side".into());
                    }
                }
            }
        }
        let mut b = self.position.build()?;
        b.log_enabled = true;
        observe(&b);
        for step in &self.history {
            if b.ended {
                return Err("History continues after the battle ended".into());
            }
            apply_step(&mut b, step)?;
            observe(&b);
        }
        Ok(b)
    }

    fn reserve_roots(&self) -> crate::Result<Vec<ReserveRoot>> {
        let Some(unknown) = &self.unknown_reserves else {
            return Ok(Vec::new());
        };
        let mut position = self.position.clone();
        let teams = position
            .teams
            .as_mut()
            .ok_or("Unknown reserves require explicit teams")?;
        if teams[1].len() < 2 || !self.history.is_empty() {
            return Err(
                "Unknown reserves require two Player 2 leads and a starting position".into(),
            );
        }
        let leads = teams[1][..2].to_vec();
        let roster = [leads.as_slice(), &unknown.candidates].concat();
        unique_species(&position.regulation.dex(), &roster)?;
        for candidate in &unknown.candidates {
            validate_mon(candidate, position.regulation)?;
            if candidate.hp == Some(0) {
                return Err("A reserve candidate must be able to enter the battle".into());
            }
        }
        let weights = unknown.weights;
        if weights
            .iter()
            .any(|&w| !w.is_finite() || !(0.0..=100.0).contains(&w))
        {
            return Err("Reserve weights must be numbers from 0 to 100".into());
        }
        let total: f64 = weights.iter().sum();
        if total == 0.0 {
            return Err("Give at least one reserve pair positive weight".into());
        }
        RESERVE_PAIRS
            .iter()
            .zip(weights)
            .enumerate()
            .filter(|(_, (_, w))| *w > 0.0)
            .map(|(pair, (&[i, j], weight))| {
                let candidates = [&unknown.candidates[i], &unknown.candidates[j]];
                let mut position = position.clone();
                let team = &mut position.teams.as_mut().expect("explicit teams")[1];
                *team = leads.iter().chain(candidates).cloned().collect();
                let concrete = Board {
                    position,
                    history: Vec::new(),
                    unknown_reserves: None,
                };
                let battle = concrete.build().map_err(|e| {
                    format!(
                        "{} and {}: {e}",
                        candidates[0].species, candidates[1].species
                    )
                })?;
                let probability = weight / total;
                if probability < f64::MIN_POSITIVE {
                    return Err("A positive reserve weight is too small to represent".into());
                }
                Ok(ReserveRoot {
                    pair,
                    names: candidates.map(|p| p.species.clone()),
                    probability,
                    battle,
                })
            })
            .collect()
    }
}
fn select_choices(b: &Battle, choices: &[String; 2]) -> crate::Result<[actions::JointAction; 2]> {
    let mut chosen = [vec![], vec![]];
    for (s, out) in chosen.iter_mut().enumerate() {
        if !b.side_needs_choice(s) {
            if !choices[s].is_empty() {
                return Err("Side has no pending choice".into());
            }
            continue;
        }
        *out = actions::legal(b, s)
            .into_iter()
            .find(|a| b.choice_string(a) == choices[s])
            .ok_or_else(|| format!("Player {} choice is no longer legal", s + 1))?;
    }
    Ok(chosen)
}
fn apply_step(b: &mut Battle, step: &Step) -> crate::Result<()> {
    let chosen = select_choices(b, &step.choices)?;
    b.rng = Rng::new(step.seed);
    actions::apply(b, chosen);
    Ok(())
}
fn view(b: &Battle) -> Value {
    let a = [actions::legal(b, 0), actions::legal(b, 1)];
    let mut state = b.projection();
    for (side, team) in b.sides.iter().enumerate() {
        for (index, mon) in team.mons.iter().enumerate() {
            state["sides"][side]["pokemon"][index]["roster_species"] =
                json!(b.dex.species(mon.set_species).name);
            let view = &mut state["sides"][side]["pokemon"][index];
            view["mega_evolved"] = json!(mon.mega_evolved);
            view["protect_streak"] = json!(mon.vol.stall_counter.checked_ilog(3).unwrap_or(0));
        }
    }
    json!({"format":b.dex.format.id,"state":state,"actions":[actions::describe(b,0,&a[0]),actions::describe(b,1,&a[1])],"needs_choice":[b.side_needs_choice(0),b.side_needs_choice(1)],"events":b.log.iter().map(|l|l.render(Viewer::Omniscient)).collect::<Vec<_>>(),"ended":b.ended,"winner":b.winner})
}
#[derive(Default)]
struct Job {
    control: Arc<Control>,
    result: Mutex<Option<crate::Result<SearchResult>>>,
    started: Option<Instant>,
}
#[derive(Clone)]
struct App {
    jobs: Arc<Mutex<HashMap<u64, Arc<Job>>>>,
    next: Arc<AtomicU64>,
    permits: Arc<tokio::sync::Semaphore>,

    threads: usize,
    client: reqwest::Client,
}
async fn origin_guard(req: Request<axum::body::Body>, next: Next) -> Response {
    if let Some(origin) = req.headers().get("origin").and_then(|h| h.to_str().ok()) {
        let host = req
            .headers()
            .get("host")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");
        let allowed = origin == format!("http://{host}")
            || origin == format!("https://{host}")
            || ["http://localhost:5173", "http://127.0.0.1:5173"].contains(&origin)
            || std::env::var("VGC_APP_ORIGIN").is_ok_and(|o| o == origin);
        if !allowed {
            return ApiError(StatusCode::FORBIDDEN, "Cross-origin request refused".into())
                .into_response();
        }
    }
    next.run(req).await
}
#[derive(Deserialize)]
struct FormatQuery {
    #[serde(default)]
    regulation: Regulation,
}

fn catalog(regulation: Regulation) -> Value {
    let snapshot = match regulation {
        Regulation::Ma => include_str!("../data/web-catalog-ma.json"),
        Regulation::Mb => include_str!("../data/web-catalog-mb.json"),
        Regulation::Mc => include_str!("../data/web-catalog.json"),
        Regulation::Md => include_str!("../data/web-catalog-md.json"),
    };
    let mut c: Value = serde_json::from_str(snapshot).expect("catalog snapshot");
    c["regulation"] = json!(regulation);
    let dex = regulation.dex();
    use ninjask::dex::{support, types::Support};
    for (key, kind) in [("moves", 0), ("abilities", 1), ("items", 2)] {
        if let Some(entries) = c[key].as_array_mut() {
            entries.retain(|e| {
                let id = e["id"].as_str().unwrap_or("");
                match kind {
                    0 => dex.move_id(id).is_some_and(|i| {
                        !matches!(
                            support::move_support(&dex, dex.mv(i)),
                            Support::Unsupported(_)
                        )
                    }),
                    1 => dex.ability_id(id).is_some_and(|i| {
                        !matches!(support::ability_support(&dex, i), Support::Unsupported(_))
                    }),
                    _ => dex.item_id(id).is_some_and(|i| {
                        !matches!(
                            support::item_support(&dex, Some(i)),
                            Support::Unsupported(_)
                        )
                    }),
                }
            });
        }
    }
    if let Some(forms) = c["battle_forms"].as_array_mut() {
        forms.retain(|form| {
            dex.species_id(form["id"].as_str().unwrap_or(""))
                .is_some_and(|species| {
                    dex.species(species).abilities.iter().any(|(_, name)| {
                        dex.ability_id(name).is_some_and(|a| {
                            !matches!(support::ability_support(&dex, a), Support::Unsupported(_))
                        })
                    })
                })
        });
    }
    for m in c["moves"].as_array_mut().expect("moves") {
        if let Some(i) = dex.move_id(m["id"].as_str().unwrap_or("")) {
            m["max_pp"] = json!(ninjask::dex::team::champions_max_pp(
                dex.mv(i).pp,
                dex.mv(i).no_pp_boosts
            ));
        }
    }
    for sp in c["species"].as_array_mut().expect("species") {
        if let Some(p) = sp["presets"].as_array_mut() {
            p.retain(|p| {
                serde_json::from_value::<Pokemon>(p["set"].clone())
                    .is_ok_and(|p| validate_mon(&p, regulation).is_ok())
            });
        }
    }
    c["limits"] = json!({"max_budget_ms":60000,"max_threads":std::thread::available_parallelism().map_or(1,usize::from).min(8),"max_pairs":65536});
    c
}
fn validate_mon(p: &Pokemon, regulation: Regulation) -> crate::Result<[u16; 6]> {
    let s = crate::battle::checked_set_in(p, regulation)?;
    let dex = regulation.dex();
    let nature = dex.nature(&s.nature);
    let mut stats =
        ninjask::dex::team::champions_stats(&dex.species(s.species).base_stats, &s.points, nature);
    if p.mega_evolved {
        let (species, _) = crate::battle::starting_mega(&dex, &s)?;
        let mega_stats = ninjask::dex::team::champions_stats(
            &dex.species(species).base_stats,
            &s.points,
            nature,
        );
        stats[1..].copy_from_slice(&mega_stats[1..]);
    }
    Ok(stats)
}

async fn validate(Query(query): Query<FormatQuery>, Json(p): Json<Pokemon>) -> ApiResult<Value> {
    let stats = validate_mon(&p, query.regulation)?;
    if p.hp.is_some_and(|hp| hp > stats[0]) {
        return Err("Current HP exceeds maximum".to_string().into());
    }
    let dex = query.regulation.dex();
    if p.pp.as_ref().is_some_and(|pp| {
        pp.len() != p.moves.len()
            || pp.iter().zip(&p.moves).any(|(pp, m)| {
                dex.move_id(m).is_none_or(|id| {
                    *pp > ninjask::dex::team::champions_max_pp(
                        dex.mv(id).pp,
                        dex.mv(id).no_pp_boosts,
                    )
                })
            })
    }) {
        return Err("PP exceeds the move maximum".to_string().into());
    }
    Ok(Json(json!({"valid":true,"stats":stats})))
}
async fn inspect(Json(board): Json<Board>) -> ApiResult<Value> {
    let b = tokio::task::spawn_blocking(move || -> crate::Result<Battle> {
        if let Some(root) = board.reserve_roots()?.into_iter().next() {
            Ok(root.battle)
        } else {
            board.build()
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Json(view(&b)))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Advance {
    board: Board,
    step: Step,
}
async fn advance(Json(mut r): Json<Advance>) -> ApiResult<Value> {
    if r.board.unknown_reserves.is_some() {
        return Err("Select Player 2's actual reserves before advancing"
            .to_string()
            .into());
    }
    r.board.history.push(r.step);
    inspect(Json(r.board)).await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Solve {
    board: Board,
    config: SearchConfig,
    #[serde(default)]
    anytime: bool,
}
async fn prepare_solve(
    app: &App,
    r: Solve,
) -> Result<
    (
        SolvePosition,
        SearchConfig,
        tokio::sync::OwnedSemaphorePermit,
    ),
    ApiError,
> {
    let mut c = r.config;
    if !(1..=60000).contains(&c.budget_ms.unwrap_or(0))
        || c.sampling.samples_per_cell == 0
        || c.sampling.samples_per_cell > 4096
        || !(1..=512).contains(&c.sampling.max_turns)
        || c.sampling.threads > app.threads
        || c.solver.iterations > 500000
    {
        return Err("Limits: budget 1–60000 ms, samples 1–4096, turns 1–512, iterations ≤500000; threads must respect server limit".to_string().into());
    }
    c.solver.validate()?;
    c.sampling.threads = if c.sampling.threads == 0 {
        app.threads.min(4)
    } else {
        c.sampling.threads
    };
    let permit = app.permits.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "A solve is already running. Cancel it or wait.".into(),
        )
    })?;
    let position = tokio::task::spawn_blocking(move || -> crate::Result<SolvePosition> {
        let mut reserves = r.board.reserve_roots()?;
        let mut root = match reserves.first() {
            Some(scenario) => scenario.battle.clone(),
            None => r.board.build()?,
        };
        for b in std::iter::once(&mut root).chain(reserves.iter_mut().map(|r| &mut r.battle)) {
            crate::battle::validate_boundary(b)?;
            if actions::legal(b, 0)
                .len()
                .saturating_mul(actions::legal(b, 1).len())
                > 65536
            {
                return Err("This position exceeds the 65,536 action-pair limit per lineup".into());
            }
            b.log_enabled = false;
            b.log.clear();
        }
        Ok(SolvePosition {
            root,
            reserves,
            anytime: r.anytime,
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok((position, c, permit))
}

struct SolvePosition {
    root: Battle,
    reserves: Vec<ReserveRoot>,
    anytime: bool,
}

fn run_solve(
    position: &SolvePosition,
    c: &SearchConfig,
    control: &Control,
    checkpoint: Option<&dyn Fn(Checkpoint)>,
) -> crate::Result<SearchResult> {
    let mode = if position.anytime {
        SamplingMode::Breadth(checkpoint)
    } else {
        SamplingMode::Full
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        search::solve_roots(
            &position.root,
            &position.reserves,
            c,
            Instant::now(),
            Some(control),
            mode,
        )
    }))
    .unwrap_or_else(|_| Err("Simulator failed for this position".into()));
    control.phase.store(3, Ordering::Relaxed);
    result
}

struct CancelOnDrop(Arc<Control>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum SolveEvent<'a> {
    Result(&'a SearchResult),
    #[serde(rename = "result")]
    DisplayResult {
        #[serde(flatten)]
        result: &'a SearchResult,
        display_summary: DisplaySummary,
    },
    Error(&'a str),
    Progress(Progress),
    Checkpoint(&'a Checkpoint),
}

#[derive(Serialize)]
struct DisplaySummary {
    covered: usize,
    outcomes: [f64; 3],
    worst_case: [Vec<f64>; 2],
}

fn summarize_display(result: &SearchResult) -> Option<DisplaySummary> {
    let solution = result.solution.as_ref()?;
    let payoff = result.matrix.payoff.as_ref()?;
    let mut outcomes = [0.0; 3];
    let mut worst_case = [
        vec![1.0_f64; result.matrix.rows],
        vec![1.0_f64; result.matrix.columns],
    ];
    for (i, row) in result.matrix.cells.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            let weight = solution.player1[i] * solution.player2[j] / cell.samples as f64;
            for (outcome, count) in outcomes
                .iter_mut()
                .zip([cell.wins, cell.draws, cell.losses])
            {
                *outcome += weight * count as f64;
            }
            let value = payoff[i][j];
            worst_case[0][i] = worst_case[0][i].min(value);
            worst_case[1][j] = worst_case[1][j].min(1.0 - value);
        }
    }
    Some(DisplaySummary {
        covered: result.matrix.rows * result.matrix.columns,
        outcomes,
        worst_case,
    })
}

fn encode_solve_event(event: SolveEvent<'_>) -> Bytes {
    let mut bytes = b"data: ".to_vec();
    serde_json::to_writer(&mut bytes, &event).expect("serialize a solver event into memory");
    bytes.extend_from_slice(b"\n\n");
    Bytes::from(bytes)
}

fn encode_solve_result(mut result: SearchResult, display_only: bool) -> Bytes {
    if display_only && let Some(display_summary) = summarize_display(&result) {
        result.matrix.cells.clear();
        result.matrix.payoff = None;
        return encode_solve_event(SolveEvent::DisplayResult {
            result: &result,
            display_summary,
        });
    }
    encode_solve_event(SolveEvent::Result(&result))
}

async fn solve_stream(
    State(app): State<App>,
    headers: HeaderMap,
    Json(r): Json<Solve>,
) -> Result<Response, ApiError> {
    let (battle, config, permit) = prepare_solve(&app, r).await?;
    let display_only = battle.root.request == RequestState::Move
        && headers
            .get("vgc-result-format")
            .is_some_and(|format| format == "display-v1");
    let control = Arc::new(Control::default());
    let guard = CancelOnDrop(control.clone());
    let (sender, checkpoints) = tokio::sync::mpsc::channel(1);
    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        run_solve(
            &battle,
            &config,
            &control,
            Some(&|checkpoint| {
                let _ = sender.try_send(checkpoint);
            }),
        )
    });
    let ticks = tokio::time::interval(Duration::from_millis(300));
    let events = stream::unfold(
        Some((guard, task, ticks, checkpoints)),
        move |state| async move {
            let (guard, mut task, mut ticks, mut checkpoints) = state?;
            let (bytes, next) = tokio::select! {
                result = &mut task => {
                    let bytes = match result {
                        Ok(Ok(result)) => encode_solve_result(result, display_only),
                        Ok(Err(error)) => encode_solve_event(SolveEvent::Error(&error)),
                        Err(_) => encode_solve_event(SolveEvent::Error("Native solve interrupted")),
                    };
                    (bytes, None)
                }
                Some(checkpoint) = checkpoints.recv() => {
                    let bytes = encode_solve_event(SolveEvent::Checkpoint(&checkpoint));
                    (bytes, Some((guard, task, ticks, checkpoints)))
                }
                _ = ticks.tick() => {
                    let bytes = encode_solve_event(SolveEvent::Progress(guard.0.snapshot()));
                    (bytes, Some((guard, task, ticks, checkpoints)))
                }
            };
            Some((Ok::<_, std::convert::Infallible>(bytes), next))
        },
    );
    Ok((
        [
            ("content-type", "text/event-stream"),
            ("cache-control", "no-store"),
        ],
        Body::from_stream(events),
    )
        .into_response())
}

async fn solve(State(app): State<App>, Json(r): Json<Solve>) -> ApiResult<Value> {
    let (b, c, permit) = prepare_solve(&app, r).await?;
    let id = app.next.fetch_add(1, Ordering::Relaxed);
    let job = Arc::new(Job {
        started: Some(Instant::now()),
        ..Default::default()
    });
    {
        let mut jobs = app.jobs.lock().expect("jobs");
        jobs.retain(|_, j| {
            j.result.lock().expect("result").is_none()
                || j.started
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(900))
        });
        if jobs.len() >= 16 {
            let oldest = jobs.keys().copied().min().unwrap();
            jobs.remove(&oldest);
        }
        jobs.insert(id, job.clone());
    }
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let result = run_solve(&b, &c, &job.control, None);
        *job.result.lock().expect("result") = Some(result);
    });
    Ok(Json(json!({"id":id})))
}
async fn job(State(app): State<App>, Path(id): Path<u64>) -> ApiResult<Value> {
    let j = app
        .jobs
        .lock()
        .expect("jobs")
        .get(&id)
        .cloned()
        .ok_or_else(|| {
            ApiError(
                StatusCode::NOT_FOUND,
                "Job expired or does not exist".into(),
            )
        })?;
    let result = j.result.lock().expect("result");
    Ok(Json(
        json!({"id":id,"elapsed_ms":j.started.map_or(0,|t|t.elapsed().as_millis()),"progress":j.control.snapshot(),"status":if j.control.cancelled.load(Ordering::Relaxed){"cancelled"}else if result.is_none(){"running"}else if result.as_ref().is_some_and(Result::is_ok){"complete"}else{"error"},"result":result.as_ref().and_then(|r|r.as_ref().ok()),"error":result.as_ref().and_then(|r|r.as_ref().err())}),
    ))
}
async fn cancel(State(app): State<App>, Path(id): Path<u64>) -> ApiResult<Value> {
    let j = app
        .jobs
        .lock()
        .expect("jobs")
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "Unknown job".into()))?;
    j.control.cancelled.store(true, Ordering::Relaxed);
    Ok(Json(json!({"cancelled":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paste {
    url: String,
}
pub fn paste_id(s: &str) -> crate::Result<String> {
    let url = reqwest::Url::parse(s).map_err(|_| "Invalid PokePaste URL")?;
    let id = url.path().trim_matches('/');
    if url.scheme() != "https"
        || url.host_str() != Some("pokepast.es")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || id.len() != 16
        || !id.chars().all(|c| c.is_ascii_hexdigit())
    {
        return Err("Use an https://pokepast.es/ URL with a 16-character paste ID".into());
    }
    Ok(id.into())
}
async fn paste(State(app): State<App>, Json(p): Json<Paste>) -> ApiResult<Value> {
    let id = paste_id(&p.url)?;
    let mut response = app
        .client
        .get(format!("https://pokepast.es/{id}/json"))
        .send()
        .await
        .map_err(|_| "PokePaste did not respond".to_string())?;
    if !response.status().is_success() {
        return Err("PokePaste returned an error or redirect".to_string().into());
    }
    let mut bytes = vec![];
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Paste download failed".to_string())?
    {
        if bytes.len() + chunk.len() > 524288 {
            return Err("Paste exceeds 512 KiB".to_string().into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let v: Value =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid PokePaste response".to_string())?;
    let text = v["paste"]
        .as_str()
        .ok_or_else(|| "PokePaste has no team text".to_string())?;
    Ok(Json(
        json!({"text":text,"title":v["title"],"author":v["author"]}),
    ))
}
async fn get_catalog(State(app): State<App>, Query(query): Query<FormatQuery>) -> Json<Value> {
    static CATALOGS: [OnceLock<Value>; 4] = [const { OnceLock::new() }; 4];
    let mut value = CATALOGS[query.regulation.index()]
        .get_or_init(|| catalog(query.regulation))
        .clone();
    value["limits"]["max_threads"] = json!(app.threads);
    Json(value)
}

pub fn api_router(include_local_jobs: bool) -> crate::Result<Router> {
    let available = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8);
    let threads = std::env::var("VGC_THREADS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(available)
        .clamp(1, available);
    let app = App {
        jobs: Default::default(),
        next: Arc::new(AtomicU64::new(1)),
        permits: Arc::new(tokio::sync::Semaphore::new(1)),
        threads,
        client: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .map_err(|e| e.to_string())?,
    };
    let mut router = Router::new()
        .route(
            "/api/health",
            get(|| async {
                Json(json!({"ok":true,"name":"vgc-gto-solver","format":data::FORMAT,"regulations":Regulation::ALL}))
            }),
        )
        .route(
            "/api/catalog",
            get(get_catalog),
        )
        .route("/api/validate", post(validate))
        .route("/api/inspect", post(inspect))
        .route("/api/advance", post(advance))
        .route("/api/advance-manual", post(manual::advance))
        .route("/api/replay", post(replay::load))
        .route("/api/solve-stream", post(solve_stream))
        .route("/api/draft", post(draft::solve))
        .route("/api/import", post(paste));
    if include_local_jobs {
        router = router
            .route("/api/solve", post(solve))
            .route("/api/jobs/{id}", get(job))
            .route("/api/jobs/{id}/cancel", post(cancel));
    } else {
        router = router.route("/api/solve", post(solve_stream));
    }
    Ok(router
        .with_state(app)
        .layer(DefaultBodyLimit::max(1048576))
        .layer(middleware::from_fn(origin_guard)))
}

pub async fn serve() -> crate::Result<()> {
    let router = api_router(true)?
        .route_service("/vgc-draft", ServeFile::new("web/dist/draft.html"))
        .fallback_service(
            ServeDir::new("web/dist").not_found_service(ServeFile::new("web/dist/index.html")),
        );
    let bind = std::env::var("VGC_BIND").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .map_err(|e| e.to_string())?;
    println!("vgc-gto-solver → http://{bind}");
    axum::serve(listener, router)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserve_pairs_use_the_prior_and_keep_player_two_actions_separate() {
        let mut board: Board = serde_json::from_value(json!({
            "position":{"teams":[
                [{"species":"Incineroar","ability":"Intimidate","moves":["Flare Blitz"]}],
                [
                    {"species":"Garchomp","ability":"Rough Skin","moves":["Dragon Claw"]},
                    {"species":"Gardevoir","ability":"Trace","moves":["Moonblast"]}
                ]
            ]},
            "unknown_reserves":{"candidates":[
                {"species":"Tyranitar","ability":"Sand Stream","moves":["Rock Slide"]},
                {"species":"Pelipper","ability":"Drizzle","moves":["Weather Ball"]},
                {"species":"Clefable","ability":"Magic Guard","moves":["Moonblast"]},
                {"species":"Lucario","ability":"Inner Focus","moves":["Aura Sphere"]}
            ]}
        }))
        .unwrap();
        let uniform = board.reserve_roots().unwrap();
        assert_eq!(uniform.len(), 6);
        assert!(
            uniform
                .iter()
                .all(|scenario| scenario.probability == 1.0 / 6.0)
        );
        board.unknown_reserves.as_mut().unwrap().weights = [1.0, 0.0, 3.0, 0.0, 0.0, 0.0];
        let roots = board.reserve_roots().unwrap();
        let config = SearchConfig {
            sampling: crate::matrix::SamplingConfig {
                samples_per_cell: 1,
                threads: 1,
                ..Default::default()
            },
            ..Default::default()
        };
        let result = search::solve_roots(
            &roots[0].battle,
            &roots,
            &config,
            Instant::now(),
            None,
            SamplingMode::Full,
        )
        .unwrap();
        let summary = result.reserves.unwrap();
        assert!(result.matrix.coverage_complete);
        assert_eq!(
            summary.covered_pairs,
            result.matrix.rows * result.matrix.columns
        );
        assert_eq!(
            summary
                .lineups
                .iter()
                .map(|l| (l.pair, l.probability))
                .collect::<Vec<_>>(),
            vec![(0, 0.25), (2, 0.75)]
        );
        let solution = result.solution.unwrap();
        let first = summary.lineups[0].action_count;
        assert!((solution.player2[..first].iter().sum::<f64>() - 0.25).abs() < 1e-12);
        assert!((solution.player2[first..].iter().sum::<f64>() - 0.75).abs() < 1e-12);
        assert!(
            result.actions[1]
                .iter()
                .enumerate()
                .all(|(i, a)| i == a.index)
        );
    }

    fn board() -> Board {
        serde_json::from_value(json!({"position":{"teams":[[{"species":"Garchomp","ability":"Rough Skin","moves":["Dragon Claw","Protect"],"points":[0,32,0,0,2,32],"nature":"Jolly"}],[{"species":"Charizard","ability":"Blaze","item":"Charizardite Y","moves":["Air Slash","Protect"],"points":[0,0,0,32,2,32],"nature":"Timid"}]],"seed":1},"history":[]})).unwrap()
    }
    #[test]
    fn paste_fetch_only_accepts_canonical_pokepaste_ids() {
        assert_eq!(
            paste_id("https://pokepast.es/0123456789abcdef").unwrap(),
            "0123456789abcdef"
        );
        for s in [
            "http://pokepast.es/0123456789abcdef",
            "https://pokepast.es.evil/0123456789abcdef",
            "https://evil@pokepast.es/0123456789abcdef",
            "https://pokepast.es:8443/0123456789abcdef",
            "https://pokepast.es/../secrets",
            "https://127.0.0.1/0123456789abcdef",
            "https://pokepast.es/0123456789abcdef?url=x",
            "https://pokepast.es/0123456789abcdef#x",
        ] {
            assert!(paste_id(s).is_err(), "{s}");
        }
    }
    #[test]
    fn replay_preserves_seeded_events_mega_and_state() {
        let mut b = board();
        let before = b.build().unwrap().projection();
        let root = b.build().unwrap();
        let first = actions::legal(&root, 0)
            .into_iter()
            .find(|a| root.choice_string(a).starts_with("move 2"))
            .unwrap();
        let second = actions::legal(&root, 1)
            .into_iter()
            .find(|a| root.choice_string(a).contains("mega"))
            .unwrap();
        b.history.push(Step {
            choices: [root.choice_string(&first), root.choice_string(&second)],
            seed: 42,
        });
        let a = b.build().unwrap();
        let c = b.build().unwrap();
        assert_eq!(a.projection(), c.projection());
        assert_eq!(
            a.log
                .iter()
                .map(|l| l.render(Viewer::Omniscient))
                .collect::<Vec<_>>(),
            c.log
                .iter()
                .map(|l| l.render(Viewer::Omniscient))
                .collect::<Vec<_>>()
        );
        assert!(a.dex.species(a.sides[1].mons[0].species).is_mega);
        assert!(!a.log.is_empty());
        b.history.clear();
        assert_eq!(before, b.build().unwrap().projection());
    }
    #[test]
    fn setup_mega_and_protect_match_native_battle_state() {
        let mut board = board();
        let previous = board.build().unwrap();
        let mon = &mut board.position.teams.as_mut().unwrap()[1][0];
        mon.mega_evolved = true;
        mon.protect_streak = 2;
        let stats = validate_mon(mon, Regulation::Mc).unwrap();
        let initial = board.build().unwrap();
        let mega = initial.mon((1, 0));
        assert_eq!(initial.dex.species(mega.species).name, "Charizard-Mega-Y");
        assert_eq!(initial.dex.ability(mega.ability).name, "Drought");
        assert_eq!(initial.field.weather, Some(ninjask::state::Weather::Sun));
        assert_eq!(mega.maxhp, previous.mon((1, 0)).maxhp);
        assert_eq!(mega.stats, stats);
        assert!(initial.sides[1].mega_used);
        assert!(initial.can_mega_evo((1, 0)).is_none());
        assert_eq!(mega.vol.stall_counter, 9);
        assert_eq!(mega.vol.stall_duration, 1);
        assert_eq!(mega.active_move_actions, 2);
        assert_eq!(mega.active_turns, 3);
        let mon_view = &view(&initial)["state"]["sides"][1]["pokemon"][0];
        assert_eq!(mon_view["mega_evolved"], true);
        assert_eq!(mon_view["protect_streak"], 2);

        let choice = |side, prefix: &str| {
            actions::legal(&initial, side)
                .iter()
                .map(|action| initial.choice_string(action))
                .find(|choice| choice.starts_with(prefix))
                .unwrap()
        };
        board.history.push(Step {
            choices: [choice(0, "move 2"), choice(1, "move 1")],
            seed: 2,
        });
        let after = board.build().unwrap();
        assert_eq!(after.mon((1, 0)).vol.stall_counter, 0);

        let mon = &mut board.position.teams.as_mut().unwrap()[1][0];
        mon.item = None;
        assert!(validate_mon(mon, Regulation::Mc).is_err());
        assert!(board.build().is_err());
    }
    #[test]
    fn setup_mega_reserve_holds_the_side_mega_slot() {
        let mut position: Position =
            serde_json::from_str(include_str!("../examples/four-v-four.json")).unwrap();
        {
            let teams = position.teams.as_mut().unwrap();
            teams[0][1] = teams[1][2].clone();
            teams[0][2].mega_evolved = true;
        }
        let initial = position.build().unwrap();
        assert_eq!(initial.field.weather, Some(ninjask::state::Weather::Sand));
        assert!(initial.sides[0].mega_used);
        assert!(initial.mon((0, 2)).mega_evolved);
        assert!(!initial.mon((0, 2)).is_active);
        assert!(initial.can_mega_evo((0, 1)).is_some());
        assert!(
            actions::legal(&initial, 0)
                .iter()
                .all(|choice| !initial.choice_string(choice).contains("mega"))
        );
        position.teams.as_mut().unwrap()[0][1].mega_evolved = true;
        assert!(position.build().is_err());
        position.teams.as_mut().unwrap()[0][1].mega_evolved = false;
        position.teams.as_mut().unwrap()[0][2].protect_streak = 1;
        assert!(position.build().is_err());
    }
    #[test]
    fn four_on_four_replays_a_switch_and_a_knockout_replacement() {
        let mut b = Board {
            position: serde_json::from_str(include_str!("../examples/four-v-four.json")).unwrap(),
            history: Vec::new(),
            unknown_reserves: None,
        };
        let threatened = &mut b.position.teams.as_mut().unwrap()[0][1];
        threatened.hp = Some(1);
        threatened.item = None;
        let root = b.build().unwrap();
        let legal = actions::legal(&root, 0);
        assert!(
            legal
                .iter()
                .any(|a| root.choice_string(a) == "switch 3, switch 4")
        );
        assert!(
            !legal
                .iter()
                .any(|a| root.choice_string(a) == "switch 3, switch 3")
        );
        b.history.push(Step {
            choices: ["switch 3, move 1 1".into(), "move 4, move 1 2".into()],
            seed: 17,
        });
        let replacing = b.build().unwrap();
        let state = view(&replacing);
        assert_eq!(
            state["state"]["requestState"], "switch",
            "{}",
            state["events"]
        );
        assert_eq!(state["needs_choice"], json!([true, false]));
        assert_eq!(
            state["state"]["sides"][0]["pokemon"][0]["species"],
            "Charizard"
        );
        assert_eq!(
            state["state"]["sides"][0]["pokemon"][2]["roster_species"],
            "Garchomp"
        );
        assert_eq!(state["actions"][1][0]["choice"], "");
        let mut config = SearchConfig::default();
        config.sampling.samples_per_cell = 1;
        let solved = search::solve_battle(&replacing, &config, Instant::now(), None).unwrap();
        assert_eq!((solved.matrix.rows, solved.matrix.columns), (2, 1));
        assert!(solved.solution.is_some());

        let step = Step {
            choices: ["pass, switch 4".into(), String::new()],
            seed: 42,
        };
        b.history.push(step.clone());
        let after = b.build().unwrap();
        assert_eq!(
            view(&after)["state"]["sides"][0]["pokemon"][1]["species"],
            "Clefable"
        );
        b.history.pop();
        assert_eq!(view(&b.build().unwrap()), state);
        b.history.push(step);
        assert_eq!(view(&b.build().unwrap()), view(&after));
    }
    #[test]
    fn replacement_after_pivot_resumes_the_queued_turn() {
        let mut b = Board {
            position: serde_json::from_str(include_str!("../examples/four-v-four.json")).unwrap(),
            history: Vec::new(),
            unknown_reserves: None,
        };
        b.position.teams.as_mut().unwrap()[0][1].moves[0] = "Volt Switch".into();
        b.history.push(Step {
            choices: ["move 4, move 1 1".into(), "move 1, move 4".into()],
            seed: 17,
        });
        let pivot = b.build().unwrap();
        assert_eq!(pivot.request, ninjask::state::RequestState::Switch);
        assert_eq!(pivot.turn, 1);
        assert!(!pivot.queue.is_empty());
        crate::battle::validate_boundary(&pivot).unwrap();
        b.history.push(Step {
            choices: ["pass, switch 4".into(), String::new()],
            seed: 42,
        });
        let after = b.build().unwrap();
        assert_eq!(after.turn, 2);
        assert_eq!(after.request, ninjask::state::RequestState::Move);
        assert!(
            after
                .log
                .iter()
                .any(|l| l.render(Viewer::Omniscient).contains("Rock Slide"))
        );
    }
    #[test]
    fn all_bundled_presets_validate_with_native_stats() {
        for regulation in Regulation::ALL {
            let c = catalog(regulation);
            for sp in c["species"].as_array().unwrap() {
                let presets = sp["presets"].as_array().unwrap();
                assert!(
                    (1..=5).contains(&presets.len()),
                    "{regulation:?}: {}",
                    sp["name"]
                );
                for p in presets {
                    let set: Pokemon = serde_json::from_value(p["set"].clone()).unwrap();
                    assert!(
                        validate_mon(&set, regulation)
                            .unwrap()
                            .iter()
                            .all(|n| *n > 0)
                    );
                }
            }
        }
    }
    #[test]
    fn m_d_items_change_damage_and_legal_moves() {
        let mut b = board();
        assert_eq!(b.position.regulation, Regulation::Mc);
        let teams = b.position.teams.as_mut().unwrap();
        teams[0][0].item = Some("Choice Band".into());
        teams[1][0].item = Some("Assault Vest".into());
        assert!(b.build().is_err());
        b.position.regulation = Regulation::Md;
        let root = b.build().unwrap();
        let none = {
            let mut plain = b.clone();
            for team in plain.position.teams.as_mut().unwrap() {
                team[0].item = None;
            }
            plain.build().unwrap()
        };
        let damage = |battle: &Battle, side, name| {
            let target = (1 - side, 0);
            let id = battle.dex.move_id(name).unwrap();
            battle.damage_calc((side, 0), id, target).range().1
        };
        assert!(damage(&root, 0, "Dragon Claw") > damage(&none, 0, "Dragon Claw"));
        let both: [Vec<_>; 2] = std::array::from_fn(|side| {
            actions::legal(&root, side)
                .into_iter()
                .map(|a| root.choice_string(&a))
                .collect()
        });
        assert!(both[1].iter().all(|choice| !choice.contains("move 2")));
        assert!(both[0].iter().any(|choice| choice.contains("move 2")));
        b.history.push(Step {
            choices: [both[0][0].clone(), both[1][0].clone()],
            seed: 1,
        });
        let after = b.build().unwrap();
        assert!(
            actions::legal(&after, 0)
                .iter()
                .all(|a| !after.choice_string(a).contains("move 2"))
        );
    }

    #[test]
    fn cancellation_reaches_sampling_and_matrix_solver() {
        let control = Control::default();
        control.cancelled.store(true, Ordering::Relaxed);
        let b = board().build().unwrap();
        let mut config = SearchConfig::default();
        config.sampling.samples_per_cell = 1;
        assert!(
            search::solve_battle(&b, &config, Instant::now(), Some(&control))
                .unwrap_err()
                .contains("cancelled")
        );
        assert!(
            crate::solver::solve_controlled(
                &[vec![1.0, 0.0], vec![0.0, 1.0]],
                &Default::default(),
                None,
                Some(&control)
            )
            .is_err()
        );
    }
}
