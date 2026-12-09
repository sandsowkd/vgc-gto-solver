//! Pinned simulator and format data. No network is required at runtime.
use ninjask::Dex;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

pub const SIMULATOR_COMMIT: &str = "8a59175f3915771285cd16fce5d7f788610ff242";
pub const SHOWDOWN_COMMIT: &str = "3a766f2cfb5e51c1e428cfe87d0dba91a8f01640";
pub const FORMAT: &str = "gen9championsvgc2026regmc";
pub const FORMAT_JSON: &str = include_str!("../data/gen9championsvgc2026regmc.json");

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Regulation {
    #[serde(rename = "m-a")]
    Ma,
    #[default]
    #[serde(rename = "m-c")]
    Mc,
    #[serde(rename = "m-b")]
    Mb,
    #[serde(rename = "m-d")]
    Md,
}

impl Regulation {
    pub const ALL: [Self; 4] = [Self::Ma, Self::Mb, Self::Mc, Self::Md];

    pub const fn index(self) -> usize {
        match self {
            Self::Ma => 0,
            Self::Mb => 1,
            Self::Mc => 2,
            Self::Md => 3,
        }
    }

    fn json(self) -> &'static str {
        match self {
            Self::Ma => include_str!("../data/gen9championsvgc2026regma.json"),
            Self::Mb => include_str!("../data/gen9championsvgc2026regmb.json"),
            Self::Mc => FORMAT_JSON,
            Self::Md => include_str!("../data/gen9championsvgc2026regmd.json"),
        }
    }

    pub fn dex(self) -> Arc<Dex> {
        static DEX: [OnceLock<Arc<Dex>>; 4] = [const { OnceLock::new() }; 4];
        DEX[self.index()]
            .get_or_init(|| Arc::new(Dex::from_json(self.json()).expect("bundled pinned format")))
            .clone()
    }

    pub fn format_data(self) -> &'static serde_json::Value {
        static DATA: [OnceLock<serde_json::Value>; 4] = [const { OnceLock::new() }; 4];
        DATA[self.index()]
            .get_or_init(|| serde_json::from_str(self.json()).expect("bundled format JSON"))
    }
}

pub fn dex() -> Arc<Dex> {
    Regulation::Mc.dex()
}

pub fn format_data() -> &'static serde_json::Value {
    Regulation::Mc.format_data()
}

pub fn id(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .flat_map(char::to_lowercase)
        .collect()
}
