//! Explicit browser boundary. Semantic operations are performed exclusively in Rust.
use keepset_app::Accepted;
use keepset_contract::Recipe;
use wasm_bindgen::prelude::*;

fn failure(error: String) -> JsValue {
    js_sys::Error::new(&error).into()
}
fn bounded_recipe(slots: f64, diversity: f64) -> Result<Recipe, String> {
    if !(1.0..=f64::from(keepset_contract::MAX_SLOTS)).contains(&slots)
        || slots.fract() != 0.0
        || !(0.0..=100.0).contains(&diversity)
        || diversity.fract() != 0.0
    {
        return Err("Use whole numbers. Slots must be 1–64 and diversity 0–100.".into());
    }
    Ok(Recipe {
        slots: slots as u16,
        diversity: diversity as u8,
    })
}
fn json(result: Result<Accepted, String>) -> Result<String, JsValue> {
    let accepted = result.map_err(failure)?;
    serde_json::to_string(&accepted).map_err(|e| failure(e.to_string()))
}

#[wasm_bindgen]
pub fn load_sample() -> Result<String, JsValue> {
    json(keepset_app::sample())
}
#[wasm_bindgen]
pub fn compile(raw: &str, slots: f64, diversity: f64) -> Result<String, JsValue> {
    json(keepset_app::compile(
        raw,
        bounded_recipe(slots, diversity).map_err(failure)?,
    ))
}
#[wasm_bindgen]
pub fn restore(raw: &str) -> Result<String, JsValue> {
    json(keepset_app::restore(raw))
}
#[wasm_bindgen]
pub fn open_pack(bytes: &[u8]) -> Result<String, JsValue> {
    json(keepset_app::import_pack(bytes))
}
#[wasm_bindgen]
pub fn open_avro(bytes: &[u8], slots: f64, diversity: f64) -> Result<String, JsValue> {
    json(keepset_app::import_avro(
        bytes,
        bounded_recipe(slots, diversity).map_err(failure)?,
    ))
}
#[wasm_bindgen]
pub fn save_pack(raw: &str) -> Result<Vec<u8>, JsValue> {
    keepset_app::export_pack(raw).map_err(failure)
}
#[wasm_bindgen]
pub fn save_avro(raw: &str) -> Result<Vec<u8>, JsValue> {
    keepset_app::export_avro(raw).map_err(failure)
}
#[wasm_bindgen]
pub fn open_field(raw: &str, slots: f64, diversity: f64) -> Result<String, JsValue> {
    json(keepset_app::import_field(
        raw,
        bounded_recipe(slots, diversity).map_err(failure)?,
    ))
}
#[wasm_bindgen]
pub fn save_graph(raw: &str, index: usize) -> Result<String, JsValue> {
    keepset_app::export_graph(raw, index).map_err(failure)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transport_validates_before_narrowing() {
        assert_eq!(
            bounded_recipe(64.0, 100.0).unwrap(),
            Recipe {
                slots: 64,
                diversity: 100
            }
        );
        for slots in [f64::NAN, f64::INFINITY, 65541.0, -1.0, 1.5] {
            assert!(bounded_recipe(slots, 60.0).is_err());
        }
    }
}
