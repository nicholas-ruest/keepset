//! Canonical persisted workflow input, with an integrity identifier for reproducibility.
use keepset_contract::{MAX_INPUT, Recipe, Trace, VERSION};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_STATE: usize = MAX_INPUT + 256;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u8,
    pub trace: Trace,
    pub recipe: Recipe,
    pub digest: String,
}

pub fn seal(trace: Trace, recipe: Recipe) -> Result<Snapshot, String> {
    let digest = digest(&trace, recipe)?;
    Ok(Snapshot {
        version: VERSION,
        trace,
        recipe,
        digest,
    })
}

fn digest(trace: &Trace, recipe: Recipe) -> Result<String, String> {
    let bytes = serde_json::to_vec(&(VERSION, trace, recipe)).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

pub fn encode(state: &Snapshot) -> Result<String, String> {
    let raw = serde_json::to_string(state).map_err(|e| e.to_string())?;
    if raw.len() > MAX_STATE {
        Err("Canonical replay state exceeds the storage limit.".into())
    } else {
        Ok(raw)
    }
}

pub fn decode(raw: &str) -> Result<Snapshot, String> {
    if raw.len() > MAX_STATE {
        return Err("Saved replay exceeds the storage limit.".into());
    }
    let saved: Snapshot =
        serde_json::from_str(raw).map_err(|e| format!("Saved replay JSON: {e}"))?;
    if saved.version != VERSION || digest(&saved.trace, saved.recipe)? != saved.digest {
        return Err("Saved replay version or integrity check does not match.".into());
    }
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::Origin;
    #[test]
    fn detects_recipe_edit_and_round_trips_canonical_state() {
        let trace = Trace {
            version: 1,
            id: "test".into(),
            title: "test".into(),
            origin: Origin::Synthetic,
            events: vec![],
        };
        let mut state = seal(
            trace,
            Recipe {
                slots: 5,
                diversity: 60,
            },
        )
        .unwrap();
        assert_eq!(decode(&encode(&state).unwrap()).unwrap(), state);
        state.recipe.slots = 6;
        assert!(decode(&encode(&state).unwrap()).is_err());
    }
}
