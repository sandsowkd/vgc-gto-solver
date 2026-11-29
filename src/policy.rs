//! Baselines see the current perfect-information position, never a pending opponent choice.
use crate::actions::{self, JointAction};
use ninjask::{Battle, battle::ActiveList, dex::types::Target, rng::Rng, state::SlotChoice};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum PolicyKind {
    Random,
    #[default]
    Greedy,
    Tactical,
}

pub trait Policy {
    fn choose(&self, battle: &Battle, side: usize, rng: &mut Rng) -> crate::Result<JointAction>;
}

#[derive(Default)]
pub(crate) struct PolicyScratch {
    cache: FxHashMap<(usize, SlotChoice), Features>,
    picks: Vec<usize>,
}

enum DamageProbe<'a> {
    Shared(&'a Battle),
    OwnedRollout(&'a mut Battle),
}

impl Policy for PolicyKind {
    fn choose(&self, b: &Battle, side: usize, rng: &mut Rng) -> crate::Result<JointAction> {
        self.choose_with_probe(
            DamageProbe::Shared(b),
            side,
            rng,
            &mut PolicyScratch::default(),
        )
    }
}

impl PolicyKind {
    pub(crate) fn choose_pair(
        policies: [Self; 2],
        battle: &mut Battle,
        rngs: &mut [Rng; 2],
        scratch: &mut PolicyScratch,
    ) -> crate::Result<[JointAction; 2]> {
        // Ninjask restores touched state and RNG after a damage calculation.
        // Both policies still choose before any action is submitted.
        Ok([
            policies[0].choose_with_probe(
                DamageProbe::OwnedRollout(&mut *battle),
                0,
                &mut rngs[0],
                scratch,
            )?,
            policies[1].choose_with_probe(
                DamageProbe::OwnedRollout(battle),
                1,
                &mut rngs[1],
                scratch,
            )?,
        ])
    }

    fn choose_with_probe(
        &self,
        source: DamageProbe<'_>,
        side: usize,
        rng: &mut Rng,
        scratch: &mut PolicyScratch,
    ) -> crate::Result<JointAction> {
        let b: &Battle = match &source {
            DamageProbe::Shared(battle) => battle,
            DamageProbe::OwnedRollout(battle) => battle,
        };
        // Enforce the interface invariant even when called from external library code.
        if b.sides.iter().any(|s| s.choice.is_some()) {
            return Err("policies must choose before either player's action is submitted".into());
        }
        let legal = actions::legal(b, side);
        if legal.is_empty() {
            return Err("no legal joint action".into());
        }
        // The forced-action path keeps the tie-break RNG draw.
        if matches!(self, Self::Random) || legal.len() == 1 {
            return Ok(legal[rng.random(legal.len() as u32) as usize].clone());
        }
        // Evaluate each slot option once, then score the full Cartesian product.
        // This avoids running expensive damage calculations once per joint action.
        let tactical = matches!(self, Self::Tactical);
        let mut cloned;
        let probe = match source {
            DamageProbe::Shared(battle) => {
                cloned = battle.clone();
                &mut cloned
            }
            DamageProbe::OwnedRollout(battle) => battle,
        };
        let PolicyScratch { cache, picks } = scratch;
        cache.clear();
        picks.clear();
        let mut best = f64::NEG_INFINITY;
        for (index, a) in legal.iter().enumerate() {
            let score = score_action(probe, side, a, tactical, cache);
            if score > best + 1e-10 {
                best = score;
                picks.clear();
                picks.push(index);
            } else if (score - best).abs() < 1e-10 {
                picks.push(index);
            }
        }
        Ok(legal[picks[rng.random(picks.len() as u32) as usize]].clone())
    }
}

fn score_action(
    b: &mut Battle,
    side: usize,
    action: &[SlotChoice],
    tactical: bool,
    cache: &mut FxHashMap<(usize, SlotChoice), Features>,
) -> f64 {
    let mut damage = [0.0; 2];
    let mut ko = [0.0; 2];
    let mut score = 0.0;
    for (slot, &c) in action.iter().enumerate() {
        let f = cache
            .entry((slot, c))
            .or_insert_with(|| features(b, side, slot, c, tactical));
        score += f.bonus;
        for j in 0..2 {
            damage[j] += f.damage[j];
            ko[j] += f.ko[j];
        }
    }
    for j in 0..2 {
        if let Some(t) = b.sides[1 - side].mons.get(j).filter(|m| !m.fainted) {
            // Saturation penalizes wasting both attacks on a target already certain to faint.
            score += damage[j].min(f64::from(t.hp)) / f64::from(t.maxhp) + 0.3 * ko[j].min(1.0);
            if tactical && damage[j] >= f64::from(t.hp) {
                score += 0.2;
            }
        }
    }
    score
}

/// Prioritize promising and distinct legal actions for sampling. The score
/// affects scheduling only. Every payoff is measured by terminal rollouts.
pub(crate) fn sample_order(
    b: &Battle,
    side: usize,
    legal: &[JointAction],
    seed: u64,
) -> Vec<usize> {
    let mut battle = b.clone();
    let mut cache = FxHashMap::default();
    let mut order: Vec<_> = legal
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let score = score_action(&mut battle, side, action, true, &mut cache);
            (index, score, crate::rollout::mix(seed ^ index as u64))
        })
        .collect();
    order.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)));
    let mut ranks = order.into_iter().map(|(index, _, _)| index);
    let Some(best) = ranks.next() else {
        return Vec::new();
    };
    let ranked: Vec<_> = std::iter::once(best).chain(ranks).collect();
    let is_switch = |i: usize| {
        legal[i]
            .iter()
            .any(|c| matches!(c, SlotChoice::Switch { .. }))
    };
    let is_support = |i: usize| {
        legal[i].iter().enumerate().any(|(slot, c)| {
            let SlotChoice::Move { slot: ms, .. } = c else {
                return false;
            };
            b.sides[side]
                .mons
                .get(slot)
                .and_then(|m| m.moves.get(*ms))
                .is_some_and(|m| b.dex.mv(m.id).category == ninjask::dex::types::Category::Status)
        })
    };
    let mut picks = vec![best];
    for kind in [&is_switch as &dyn Fn(usize) -> bool, &is_support] {
        if !kind(best)
            && let Some(&i) = ranked.iter().find(|&&i| kind(i) && !picks.contains(&i))
        {
            picks.push(i);
        }
    }
    let mut seen = rustc_hash::FxHashSet::default();
    let family = |i: usize| {
        legal[i]
            .iter()
            .map(|&c| match c {
                SlotChoice::Move { slot, .. } => SlotChoice::Move {
                    slot,
                    target: 0,
                    mega: false,
                },
                other => other,
            })
            .collect::<Vec<_>>()
    };
    let mut selected = vec![false; legal.len()];
    for &i in &picks {
        seen.insert(family(i));
        selected[i] = true;
    }
    for &i in &ranked {
        if seen.insert(family(i)) {
            picks.push(i);
            selected[i] = true;
            if picks.len() >= 8 {
                break;
            }
        }
    }
    picks.extend(ranked.into_iter().filter(|&i| !selected[i]));
    picks
}

#[derive(Default)]
struct Features {
    damage: [f64; 2],
    ko: [f64; 2],
    bonus: f64,
}

fn features(b: &mut Battle, side: usize, slot: usize, c: SlotChoice, tactical: bool) -> Features {
    let mut f = Features::default();
    let SlotChoice::Move {
        slot: ms,
        target,
        mega,
    } = c
    else {
        return f;
    };
    let r = (side, slot);
    let m = b.mon(r);
    // Forced move slots are simulator sentinels; do not index them as ordinary moves.
    if m.vol.must_recharge > 0 {
        return f;
    }
    let id = if let Some(locked) = m.vol.two_turn.or(m.vol.locked_move) {
        Some(locked)
    } else if ms == ninjask::state::STRUGGLE {
        b.dex.move_id("struggle")
    } else {
        m.moves.get(ms).map(|s| s.id)
    };
    let Some(id) = id else {
        return f;
    };
    let move_target = b.dex.mv(id).target;
    let targets: ActiveList = match move_target {
        Target::AllAdjacent | Target::All => {
            b.all_active().into_iter().filter(|&t| t != r).collect()
        }
        Target::AllAdjacentFoes => b.all_active().into_iter().filter(|t| t.0 != side).collect(),
        _ if target > 0 => b
            .active(1 - side, (target - 1) as usize)
            .into_iter()
            .collect(),
        _ if target < 0 => b.active(side, (-target - 1) as usize).into_iter().collect(),
        Target::SelfTarget | Target::AllySide | Target::AllyTeam | Target::Allies => {
            std::iter::once(r).collect()
        }
        _ => b.all_active().into_iter().filter(|t| t.0 != side).collect(),
    };
    let target_weight = if move_target == Target::RandomNormal && !targets.is_empty() {
        1.0 / targets.len() as f64
    } else {
        1.0
    };
    for t in targets {
        if b.mon(t).fainted {
            continue;
        }
        let d = b.calc(r, id, t);
        if t.0 != side {
            f.damage[t.1] = d.expected * d.accuracy * target_weight;
            f.ko[t.1] = d.ko * target_weight;
            if tactical && d.damaging {
                let odds = b.order_odds(
                    r,
                    ninjask::calc::Plan::Move(id),
                    t,
                    ninjask::calc::Plan::Priority(0),
                );
                f.bonus += 0.05 * odds.first * d.ko;
            }
        } else if d.damaging {
            f.bonus -= d.expected * d.accuracy / f64::from(b.mon(t).maxhp);
        }
    }
    // Baseline preference only; root strategies always retain all Mega/non-Mega actions.
    if mega {
        f.bonus += 0.015;
    }
    if tactical {
        let hp = f64::from(b.mon(r).hp) / f64::from(b.mon(r).maxhp);
        match b.dex.mv(id).id.as_str() {
            "recover" | "roost" | "slackoff" | "softboiled" | "synthesis" => {
                f.bonus += (1.0 - hp).min(0.5)
            }
            "tailwind" if b.sides[side].conds.tailwind == 0 => f.bonus += 0.16,
            "swordsdance" | "nastyplot" | "calmmind" | "dragondance" if hp > 0.6 => f.bonus += 0.12,
            "willowisp" | "thunderwave" | "spore" => f.bonus += 0.12,
            _ => {}
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Position;

    #[test]
    fn reused_scratch_matches_fresh_scoring_across_decisions() {
        let position = serde_json::from_str(include_str!("../examples/four-v-four.json")).unwrap();
        assert_probe_preserves_battle(position);
    }

    #[test]
    fn in_place_damage_probes_restore_form_move_and_rng_state() {
        let position = serde_json::from_value(serde_json::json!({
            "teams": [
                [
                    {
                        "species": "Aegislash",
                        "ability": "Stance Change",
                        "moves": ["Shadow Ball", "King's Shield"]
                    },
                    {
                        "species": "Slowbro-Galar",
                        "ability": "Quick Draw",
                        "moves": ["Shell Side Arm", "Protect"]
                    }
                ],
                [
                    {
                        "species": "Kangaskhan",
                        "ability": "Scrappy",
                        "moves": ["Double-Edge", "Protect"],
                        "item": "Kangaskhanite",
                        "mega_evolved": true
                    },
                    {
                        "species": "Garchomp",
                        "ability": "Rough Skin",
                        "moves": ["Dragon Claw", "Protect"]
                    }
                ]
            ]
        }))
        .unwrap();
        assert_probe_preserves_battle(position);
    }

    fn assert_probe_preserves_battle(position: Position) {
        let mut battle = position.build().unwrap();
        let policies = [PolicyKind::Greedy, PolicyKind::Tactical];
        let mut paired_rngs = [Rng::new(31), Rng::new(47)];
        let mut separate_rngs = paired_rngs.clone();
        let mut scratch = PolicyScratch::default();
        for _ in 0..4 {
            if battle.ended {
                break;
            }
            let separate = [
                policies[0]
                    .choose(&battle, 0, &mut separate_rngs[0])
                    .unwrap(),
                policies[1]
                    .choose(&battle, 1, &mut separate_rngs[1])
                    .unwrap(),
            ];
            let before = battle.state_key();
            let next = battle.rng.clone().next_u64();
            let log_len = battle.log.len();
            let paired =
                PolicyKind::choose_pair(policies, &mut battle, &mut paired_rngs, &mut scratch)
                    .unwrap();
            assert_eq!(paired, separate);
            assert_eq!(battle.state_key(), before);
            assert_eq!(battle.rng.clone().next_u64(), next);
            assert_eq!(battle.log.len(), log_len);
            actions::apply(&mut battle, paired);
        }
        assert_eq!(
            paired_rngs.map(|mut rng| rng.next_u64()),
            separate_rngs.map(|mut rng| rng.next_u64())
        );
    }
}
