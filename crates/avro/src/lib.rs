//! Typed Apache Avro single-object interchange for external trace producers.
use apache_avro::{
    GenericSingleObjectWriter, Schema,
    headers::{HeaderBuilder, RabinFingerprintHeader},
};
use keepset_contract::{Card, Event, Key, MAX_INPUT, Origin, Probe, Trace};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = include_str!("keepset-trace.avsc");

#[derive(Deserialize, Serialize)]
struct Wire {
    version: u8,
    id: String,
    title: String,
    origin: String,
    events: Vec<Row>,
}
#[derive(Deserialize, Serialize)]
struct Row {
    at: u32,
    kind: String,
    card: Option<Card>,
    key: Option<Key>,
    probe: Option<Probe>,
    stale_puts: Vec<u16>,
}
impl From<Event> for Row {
    fn from(event: Event) -> Self {
        let mut row = Self {
            at: event.at(),
            kind: String::new(),
            card: None,
            key: None,
            probe: None,
            stale_puts: vec![],
        };
        row.kind = match event {
            Event::Put { card, .. } => {
                row.card = Some(card);
                "put"
            }
            Event::Purge { key, .. } => {
                row.key = Some(key);
                "purge"
            }
            Event::Check { probe, .. } => {
                row.probe = Some(probe);
                "check"
            }
            Event::Restart { stale_puts, .. } => {
                row.stale_puts = stale_puts;
                "restart"
            }
            Event::Advance { .. } => "advance",
        }
        .into();
        row
    }
}
impl TryFrom<Row> for Event {
    type Error = String;
    fn try_from(row: Row) -> Result<Self, String> {
        let Row {
            at,
            kind,
            card,
            key,
            probe,
            stale_puts,
        } = row;
        if kind != "restart" && !stale_puts.is_empty() {
            return Err("Stale write references require a restart.".into());
        }
        match (kind.as_str(), card, key, probe) {
            ("put", Some(card), None, None) => Ok(Self::Put { at, card }),
            ("purge", None, Some(key), None) => Ok(Self::Purge { at, key }),
            ("check", None, None, Some(probe)) => Ok(Self::Check { at, probe }),
            ("restart", None, None, None) => Ok(Self::Restart { at, stale_puts }),
            ("advance", None, None, None) => Ok(Self::Advance { at }),
            _ => Err("Avro event kind and fields disagree.".into()),
        }
    }
}

pub fn encode(trace: &Trace) -> Result<Vec<u8>, String> {
    keepset_intake::validate(trace)?;
    let wire = Wire {
        version: trace.version,
        id: trace.id.clone(),
        title: trace.title.clone(),
        origin: match trace.origin {
            Origin::Observed => "observed",
            Origin::Synthetic => "synthetic",
        }
        .into(),
        events: trace.events.iter().cloned().map(Row::from).collect(),
    };
    let schema = Schema::parse_str(SCHEMA).map_err(message)?;
    let mut writer =
        GenericSingleObjectWriter::new_with_capacity(&schema, 4096).map_err(message)?;
    let mut bytes = Vec::new();
    writer
        .write_value(apache_avro::to_value(wire).map_err(message)?, &mut bytes)
        .map_err(message)?;
    if bytes.len() > MAX_INPUT {
        return Err("Avro trace exceeds the file budget.".into());
    }
    Ok(bytes)
}

pub fn decode(bytes: &[u8]) -> Result<Trace, String> {
    if bytes.len() > MAX_INPUT {
        return Err("Avro trace exceeds the file budget.".into());
    }
    apache_avro::util::max_allocation_bytes(MAX_INPUT);
    let schema = Schema::parse_str(SCHEMA).map_err(message)?;
    let header = RabinFingerprintHeader::from_schema(&schema).build_header();
    let mut bytes = bytes
        .strip_prefix(header.as_slice())
        .ok_or("Avro trace schema fingerprint does not match.")?;
    let value = apache_avro::reader::datum::GenericDatumReader::builder(&schema)
        .build()
        .map_err(message)?
        .read_value(&mut bytes)
        .map_err(message)?;
    if !bytes.is_empty() {
        return Err("Unexpected bytes after the Avro trace.".into());
    }
    let wire: Wire = apache_avro::from_value(&value).map_err(message)?;
    let origin = match wire.origin.as_str() {
        "observed" => Origin::Observed,
        "synthetic" => Origin::Synthetic,
        _ => return Err("Avro trace origin is invalid.".into()),
    };
    let trace = Trace {
        version: wire.version,
        id: wire.id,
        title: wire.title,
        origin,
        events: wire
            .events
            .into_iter()
            .map(Event::try_from)
            .collect::<Result<_, _>>()?,
    };
    keepset_intake::validate(&trace)?;
    Ok(trace)
}
fn message(error: apache_avro::Error) -> String {
    format!("Avro trace: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avro_round_trip_and_schema_fingerprint_rejection() {
        let trace = keepset_sample::authored();
        let bytes = encode(&trace).unwrap();
        assert_eq!(decode(&bytes).unwrap(), trace);
        assert!(decode(&bytes[..9]).is_err());
        let mut wrong = bytes;
        wrong[2] ^= 1;
        assert!(decode(&wrong).is_err());
    }
}
