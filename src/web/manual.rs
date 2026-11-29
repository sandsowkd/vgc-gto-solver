//! Match observed turn events against bounded native simulations.
use super::{ApiError, ApiResult, App, Board, Step, select_choices, view};
use axum::{Json, extract::State};
use ninjask::{Battle, battle::log::Viewer, rng::Rng, state::RequestState};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum MoveOutcome {
    Used,
    Flinched,
    Prevented,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum HitOutcome {
    Hit,
    Miss,
    Critical,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SlotOutcomes {
    action: Option<MoveOutcome>,
    targets: [Option<HitOutcome>; 4],
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Outcomes {
    order: Vec<usize>,
    slots: [SlotOutcomes; 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    board: Board,
    choices: [String; 2],
    outcomes: Outcomes,
}

pub(super) async fn advance(
    State(app): State<App>,
    Json(request): Json<Request>,
) -> ApiResult<Value> {
    let permit = app.permits.try_acquire_owned().map_err(|_| {
        ApiError(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "Wait for the current solve or turn to finish.".into(),
        )
    })?;
    let (step, battle) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        find_turn(request)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Json(json!({"step": step, "inspection": view(&battle)})))
}

fn find_turn(request: Request) -> crate::Result<(Step, Battle)> {
    if request.board.unknown_reserves.is_some() || request.board.history.len() >= 80 {
        return Err("Manual play requires known reserves and fewer than 80 decisions".into());
    }
    let root = request.board.build()?;
    if root.ended || root.request != RequestState::Move {
        return Err("Manual move outcomes are available on move turns".into());
    }
    let order = &request.outcomes.order;
    if order.len() > 4
        || order
            .iter()
            .enumerate()
            .any(|(i, slot)| *slot >= 4 || order[..i].contains(slot))
    {
        return Err("Move order must contain distinct active slots".into());
    }
    let choices = select_choices(&root, &request.choices)?;
    for (slot, wanted) in request.outcomes.slots.iter().enumerate() {
        let is_move = matches!(
            choices[slot / 2].get(slot % 2),
            Some(ninjask::state::SlotChoice::Move { .. })
        );
        if !is_move
            && (order.contains(&slot)
                || wanted.action.is_some()
                || wanted.targets.iter().any(Option::is_some))
        {
            return Err("Select a move for every slot with a manual outcome".into());
        }
    }

    let deadline = Instant::now() + Duration::from_secs(2);
    for attempt in 0..4096 {
        if Instant::now() >= deadline {
            break;
        }
        let seed = u64::from(crate::rollout::mix(u64::from(root.turn) << 32 | attempt) as u32);
        let mut candidate = root.clone();
        candidate.rng = Rng::new(seed);
        crate::actions::apply(&mut candidate, choices.clone());
        if matches_events(&candidate, root.log.len(), &request.outcomes) {
            return Ok((
                Step {
                    choices: request.choices,
                    seed,
                },
                candidate,
            ));
        }
    }
    Err("No legal replay matched those outcomes in the search limit. Try leaving an outcome on Auto.".into())
}

fn event_slot(ident: &str) -> Option<usize> {
    match ident.split(':').next()? {
        "p1a" => Some(0),
        "p1b" => Some(1),
        "p2a" => Some(2),
        "p2b" => Some(3),
        _ => None,
    }
}

fn matches_events(battle: &Battle, start: usize, wanted: &Outcomes) -> bool {
    let mut actions = [None; 4];
    let mut hits = [[None; 4]; 4];
    let mut order = Vec::with_capacity(4);
    let mut fainted = [false; 4];
    let mut source = None;
    for entry in &battle.log[start..] {
        let line = entry.render(Viewer::Omniscient);
        let mut fields = line.split('|').skip(1);
        let event = fields.next().unwrap_or_default();
        let slot = event_slot(fields.next().unwrap_or_default());
        match (event, slot) {
            ("move", Some(slot)) => {
                if !order.contains(&slot) {
                    order.push(slot);
                }
                actions[slot] = Some(MoveOutcome::Used);
                source = Some(slot);
                for field in fields {
                    if let Some(spread) = field.strip_prefix("[spread] ") {
                        for target in spread.split(',').filter_map(event_slot) {
                            hits[slot][target] = Some(HitOutcome::Hit);
                        }
                    }
                }
            }
            ("cant", Some(slot)) => {
                actions[slot] = Some(if fields.next() == Some("flinch") {
                    MoveOutcome::Flinched
                } else {
                    MoveOutcome::Prevented
                });
                source = None;
            }
            ("-miss", Some(slot)) => {
                if let Some(target) = fields.next().and_then(event_slot) {
                    hits[slot][target] = Some(HitOutcome::Miss);
                }
            }
            ("-damage" | "-crit", Some(target)) => {
                if let Some(slot) = source {
                    if event == "-crit" {
                        hits[slot][target] = Some(HitOutcome::Critical);
                    } else if !fields.any(|f| f.starts_with("[from]")) {
                        hits[slot][target].get_or_insert(HitOutcome::Hit);
                    }
                }
            }
            ("faint", Some(slot)) => fainted[slot] = true,
            ("switch" | "drag" | "upkeep" | "turn", _) => source = None,
            _ => {}
        }
    }
    order.starts_with(&wanted.order)
        && wanted.slots.iter().enumerate().all(|(slot, outcome)| {
            outcome.action.is_none_or(|action| {
                actions[slot] == Some(action)
                    || (action == MoveOutcome::Prevented
                        && (actions[slot] == Some(MoveOutcome::Flinched)
                            || (actions[slot].is_none() && fainted[slot])))
            }) && outcome
                .targets
                .iter()
                .zip(hits[slot])
                .all(|(&want, actual)| {
                    want.is_none_or(|want| {
                        actual == Some(want)
                            || (want == HitOutcome::Hit && actual == Some(HitOutcome::Critical))
                    })
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_spread_miss_and_fake_out_replay_the_native_turn() {
        let mut request: Request = serde_json::from_value(json!({
            "board": {"position": {"teams": [
                [
                    {"species":"Incineroar","ability":"Intimidate","moves":["Fake Out"]},
                    {"species":"Garchomp","ability":"Rough Skin","moves":["Rock Slide"]}
                ],
                [
                    {"species":"Tyranitar","ability":"Sand Stream","moves":["Rock Slide"]},
                    {"species":"Gardevoir","ability":"Trace","moves":["Moonblast"]}
                ]
            ]}},
            "choices":["move 1 1, move 1", "move 1, move 1 2"],
            "outcomes":{
                "order":[0,1],
                "slots":[{},{"targets":[null,null,"hit","miss"]},{"action":"flinched"},{}]
            }
        }))
        .unwrap();
        let mut board = request.board.clone();
        let (step, native) = find_turn(Request {
            board: board.clone(),
            choices: request.choices.clone(),
            outcomes: std::mem::take(&mut request.outcomes),
        })
        .unwrap();
        board.history.push(step);
        let replay = board.build().unwrap();
        assert_eq!(native.state_key(), replay.state_key());
        let events = view(&replay)["events"].to_string();
        assert!(events.contains("|cant|p2a: Tyranitar|flinch"), "{events}");
        assert!(
            events.contains("|-miss|p1b: Garchomp|p2b: Gardevoir"),
            "{events}"
        );
    }
}
