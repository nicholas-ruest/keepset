//! Versioned, serializable vocabulary shared by the replay and presentation boundaries.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use ts_rs::TS;

pub const VERSION: u8 = 1;
pub const MAX_EVENTS: usize = 512;
pub const MAX_INPUT: usize = 262_144;
pub const MAX_SLOTS: u16 = 64;

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub namespace: String,
    pub name: String,
}
impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} / {}", self.namespace, self.name)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Observed,
    Synthetic,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub key: Key,
    pub body: String,
    pub tags: BTreeSet<String>,
    pub expires_at: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub id: String,
    pub title: String,
    pub query: BTreeSet<String>,
    pub require: Vec<Key>,
    pub top_k: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Put {
        at: u32,
        card: Card,
    },
    Purge {
        at: u32,
        key: Key,
    },
    Restart {
        at: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        stale_puts: Vec<u16>,
    },
    Advance {
        at: u32,
    },
    Check {
        at: u32,
        probe: Probe,
    },
}
impl Event {
    pub fn at(&self) -> u32 {
        match self {
            Self::Put { at, .. }
            | Self::Purge { at, .. }
            | Self::Restart { at, .. }
            | Self::Advance { at }
            | Self::Check { at, .. } => *at,
        }
    }
    pub fn label(&self) -> String {
        match self {
            Self::Put { card, .. } => format!("Write {}", card.key),
            Self::Purge { key, .. } => format!("Purge {key}"),
            Self::Restart { .. } => "Restart".into(),
            Self::Advance { .. } => "Advance clock".into(),
            Self::Check { probe, .. } => probe.title.clone(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub version: u8,
    pub id: String,
    pub title: String,
    pub origin: Origin,
    pub events: Vec<Event>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub slots: u16,
    pub diversity: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Relevance,
    Diverse,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Loss {
    Expired,
    Purged,
    Capacity,
    NeverWritten,
    RankedOut,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Miss {
    pub key: Key,
    pub cause: Loss,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct CheckResult {
    pub id: String,
    pub title: String,
    pub returned: Vec<Key>,
    pub misses: Vec<Miss>,
    pub needed: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct Frame {
    pub index: usize,
    pub at: u32,
    pub event: String,
    pub resident: Vec<Key>,
    pub removed: Vec<Miss>,
    pub check: Option<CheckResult>,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct Arm {
    pub mode: Mode,
    pub frames: Vec<Frame>,
    pub cleared: usize,
    pub checks: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct Comparison {
    pub relevance: Arm,
    pub diverse: Arm,
    pub rescued: Vec<String>,
    pub regressed: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct Point {
    pub slots: u16,
    pub relevance: usize,
    pub diverse: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct View {
    pub title: String,
    pub origin: Origin,
    pub recipe: Recipe,
    pub comparison: Comparison,
    pub sweep: Vec<Point>,
    pub suggested_slots: Option<u16>,
    pub digest: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, PartialEq, Eq)]
pub struct Accepted {
    pub view: View,
    pub source: String,
    pub saved: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_does_not_define_typed_identity() {
        let a = Key {
            namespace: "a / b".into(),
            name: "c".into(),
        };
        let b = Key {
            namespace: "a".into(),
            name: "b / c".into(),
        };
        assert_eq!(a.to_string(), b.to_string());
        assert_ne!(a, b);
    }
}
