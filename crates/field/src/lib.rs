//! Import normalized RuField P3 event batches for sensor-agent handoff rehearsal.
use keepset_contract::{Card, Event, Key, MAX_INPUT, Origin, Probe, Trace, VERSION};
use keepset_identity::token;
use rufield_core::{FieldEvent, PrivacyClass, SPEC_VERSION};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    id: String,
    title: String,
    observations: Vec<FieldEvent>,
    checks: Vec<Check>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    at_seconds: u32,
    event_ids: Vec<String>,
    id: String,
    title: String,
}

pub fn import(raw: &str) -> Result<Trace, String> {
    if raw.len() > MAX_INPUT {
        return Err("RuField batch exceeds 256 KiB.".into());
    }
    let batch: Batch = serde_json::from_str(raw).map_err(|e| format!("RuField batch: {e}"))?;
    if !(1..=256).contains(&batch.observations.len()) || !(1..=64).contains(&batch.checks.len()) {
        return Err("RuField batch requires 1–256 observations and 1–64 recall checks.".into());
    }
    let first = batch.observations[0].timestamp_ns;
    let synthetic = batch.observations[0].provenance.synthetic;
    let mut events = Vec::with_capacity(batch.observations.len() + batch.checks.len());
    let key = |id: &str| Key {
        namespace: "rufield".into(),
        name: id.into(),
    };
    for field in batch.observations {
        if field.spec_version != SPEC_VERSION
            || field.tensor.spec_version != SPEC_VERSION
            || field.tensor.timestamp_ns != field.timestamp_ns
            || !token(&field.event_id)
            || field.provenance.synthetic != synthetic
            || field.tensor.privacy_class != PrivacyClass::P3
            || field.observation.privacy_class != PrivacyClass::P3
            || field.tensor.shape.len() > 6
            || field
                .tensor
                .shape
                .iter()
                .any(|&axis| !(1..=16).contains(&axis))
        {
            return Err("RuField import requires a homogeneous v0.1 batch with bounded anonymous aggregate observations.".into());
        }
        field
            .tensor
            .validate()
            .map_err(|e| format!("RuField tensor: {e}"))?;
        let at = field
            .timestamp_ns
            .checked_sub(first)
            .and_then(|delta| u32::try_from(delta / 1_000_000_000).ok())
            .ok_or("RuField clock is out of range.")?;
        if events
            .last()
            .is_some_and(|previous: &Event| previous.at() > at)
        {
            return Err("RuField observations must be in capture order.".into());
        }
        events.push(Event::Put {
            at,
            card: Card {
                key: key(&field.event_id),
                body: format!("Anonymous aggregate from RuField event {}.", field.event_id),
                tags: ["field-observation".into()].into(),
                expires_at: None,
            },
        });
    }
    for check in batch.checks {
        let top_k =
            u8::try_from(check.event_ids.len()).map_err(|_| "Too many RuField evidence keys.")?;
        events.push(Event::Check {
            at: check.at_seconds,
            probe: Probe {
                id: check.id,
                title: check.title,
                query: ["field-observation".into()].into(),
                require: check.event_ids.iter().map(|id| key(id)).collect(),
                top_k,
            },
        });
    }
    events.sort_by_key(Event::at);
    Ok(Trace {
        version: VERSION,
        id: batch.id,
        title: batch.title,
        origin: if synthetic {
            Origin::Synthetic
        } else {
            Origin::Observed
        },
        events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(shape: &str) -> String {
        format!(
            r#"{{"id":"field-demo","title":"Field handoff","observations":[{{
          "spec_version":"rufield.mfs.v0.1","event_id":"obs-1","timestamp_ns":10,
          "sensor":{{"modality":"wifi_csi","vendor":"synthetic","device_id":"test","placement":"lab","clock_domain":"test"}},
          "tensor":{{"spec_version":"rufield.mfs.v0.1","timestamp_ns":10,"modality":"wifi_csi","axes":["time"],
            "shape":{shape},"values":[0.2],"confidence":0.4,"noise_floor":0.1,"privacy_class":"P3"}},
          "observation":{{"confidence":0.4,"labels":[],"privacy_class":"P3"}},
          "provenance":{{"raw_hash":"synthetic","firmware_hash":"synthetic","model_id":"fixture","calibration_id":"fixture","synthetic":true}}
        }}],"checks":[{{"at_seconds":1,"event_ids":["obs-1"],"id":"lookup","title":"Recover observation"}}]}}"#
        )
    }
    #[test]
    fn integrates_real_tensor_validation_and_strips_raw_samples() {
        let trace = import(&sample("[1]")).unwrap();
        let Event::Put { card, .. } = &trace.events[0] else {
            panic!("expected field card")
        };
        assert_eq!(card.key.name, "obs-1");
        assert!(!serde_json::to_string(&trace).unwrap().contains("0.2"));
        assert!(
            import(&sample("[2]"))
                .unwrap_err()
                .contains("RuField tensor")
        );
        assert!(import(&sample("[1]").replace("P3", "P2")).is_err());
    }
}
