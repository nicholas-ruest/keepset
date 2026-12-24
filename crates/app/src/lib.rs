//! Transactional application façade shared by native validation and the browser.
pub use keepset_contract::Accepted;
use keepset_contract::{Recipe, Trace, View};
use keepset_snapshot::{Snapshot, seal};
pub fn compile(raw: &str, recipe: Recipe) -> Result<Accepted, String> {
    accept(keepset_intake::parse(raw)?, recipe)
}
pub fn sample() -> Result<Accepted, String> {
    accept(keepset_sample::authored(), keepset_sample::RECIPE)
}
pub fn restore(raw: &str) -> Result<Accepted, String> {
    let saved = keepset_snapshot::decode(raw)?;
    accept(saved.trace, saved.recipe)
}
pub fn import_pack(bytes: &[u8]) -> Result<Accepted, String> {
    let saved = keepset_pack::unpack(bytes)?;
    accept(saved.trace, saved.recipe)
}
pub fn import_avro(bytes: &[u8], recipe: Recipe) -> Result<Accepted, String> {
    accept(keepset_avro::decode(bytes)?, recipe)
}
pub fn export_pack(raw: &str) -> Result<Vec<u8>, String> {
    keepset_pack::pack(&validated_saved(raw)?)
}
pub fn export_avro(raw: &str) -> Result<Vec<u8>, String> {
    keepset_avro::encode(&validated_saved(raw)?.trace)
}

pub fn import_field(raw: &str, recipe: Recipe) -> Result<Accepted, String> {
    accept(keepset_field::import(raw)?, recipe)
}
pub fn export_graph(raw: &str, index: usize) -> Result<String, String> {
    let saved = validated_saved(raw)?;
    let arm = keepset_replay::run(&saved.trace, saved.recipe, keepset_contract::Mode::Diverse);
    let frame = arm
        .frames
        .get(index)
        .ok_or("Replay event does not exist.")?;
    let check = frame
        .check
        .as_ref()
        .ok_or("Select a recall check to export evidence.")?;
    let report = keepset_graph::verify(check, frame.at, true)?;
    serde_json::to_string_pretty(&(saved.digest, report)).map_err(|error| error.to_string())
}

fn validated_saved(raw: &str) -> Result<Snapshot, String> {
    let saved = keepset_snapshot::decode(raw)?;
    keepset_intake::validate(&saved.trace)?;
    keepset_intake::recipe(saved.recipe)?;
    Ok(saved)
}
fn accept(trace: Trace, recipe: Recipe) -> Result<Accepted, String> {
    keepset_intake::validate(&trace)?;
    let recipe = keepset_intake::recipe(recipe)?;
    let snapshot = seal(trace, recipe)?;
    let saved = keepset_snapshot::encode(&snapshot)?;
    let comparison = keepset_compare::compare(&snapshot.trace, recipe);
    let sweep = keepset_sweep::sweep(&snapshot.trace, recipe, &comparison);
    let suggested_slots = keepset_recipe::suggest(&sweep, comparison.diverse.checks);
    let view = View {
        title: snapshot.trace.title.clone(),
        origin: snapshot.trace.origin,
        recipe,
        comparison,
        sweep,
        suggested_slots,
        digest: snapshot.digest,
    };
    let source = serde_json::to_string(&snapshot.trace).map_err(|e| e.to_string())?;
    if source.len() > keepset_contract::MAX_INPUT {
        return Err("Canonical trace exceeds 256 KiB.".into());
    }
    Ok(Accepted {
        view,
        source,
        saved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_pack_and_saved_state_replay() {
        let a = sample().unwrap();
        let saved = restore(&a.saved).unwrap();
        let from_pack = import_pack(&export_pack(&a.saved).unwrap()).unwrap();
        assert_eq!(saved.view, a.view);
        assert_eq!(from_pack.view, a.view);
        assert_eq!(from_pack.saved, a.saved);
        assert!(compile("{}", a.view.recipe).is_err());
    }
}
