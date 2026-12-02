use super::engine::{
    actions::JointAction,
    policy::PolicyKind,
    rollout::{mix, play},
};
use ninjask::Battle;
use serde::{Deserialize, Serialize};

const MAX_TURNS: u32 = 256;

pub(super) fn uniform(bits: u64) -> f64 {
    (bits >> 11) as f64 / ((1_u64 << 53) as f64)
}

pub(super) type Mixture<'a> = Vec<(f64, &'a JointAction)>;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
pub(super) struct Counts {
    wins: usize,
    losses: usize,
    draws: usize,
    censored: usize,
}

impl Counts {
    pub(super) fn add(&mut self, value: Option<f64>) {
        match value {
            Some(1.0) => self.wins += 1,
            Some(0.0) => self.losses += 1,
            Some(0.5) => self.draws += 1,
            None => self.censored += 1,
            _ => panic!("invalid terminal utility"),
        }
    }

    pub(super) fn twice_upper_sum(self) -> usize {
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

pub(super) fn play_choices<const N: usize>(
    root: &Battle,
    mixtures: &[Mixture<'_>; N],
    replies: [&JointAction; N],
    policy: PolicyKind,
    seed: u64,
) -> [Option<f64>; N] {
    let unit = uniform(mix(seed ^ 0x22));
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
