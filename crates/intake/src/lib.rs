//! Bounded trace ingress. Invalid input never reaches replay.
use keepset_contract::{Event, MAX_EVENTS, MAX_INPUT, MAX_SLOTS, Recipe, Trace, VERSION};
use keepset_identity::{key, token};
use std::collections::BTreeSet;

pub fn parse(raw: &str) -> Result<Trace, String> {
    if raw.len() > MAX_INPUT {
        return Err("Trace exceeds 256 KiB.".into());
    }
    let trace = serde_json::from_str(raw).map_err(|e| format!("Trace JSON: {e}"))?;
    validate(&trace)?;
    Ok(trace)
}

pub fn recipe(value: Recipe) -> Result<Recipe, String> {
    if !(1..=MAX_SLOTS).contains(&value.slots) || value.diversity > 100 {
        return Err("Slots must be 1–64 and diversity 0–100.".into());
    }
    Ok(value)
}

pub fn validate(trace: &Trace) -> Result<(), String> {
    if trace.version != VERSION || !token(&trace.id) || !text(&trace.title, 100) {
        return Err("Expected trace version 1, a valid ID and a nonempty title.".into());
    }
    if !(1..=MAX_EVENTS).contains(&trace.events.len()) {
        return Err("A trace must contain 1–512 events.".into());
    }
    keepset_clock::validate(&trace.events)?;
    let mut probes = BTreeSet::new();
    for (index, event) in trace.events.iter().enumerate() {
        let valid = match event {
            Event::Put { card, .. } => {
                key(&card.key)
                    && text(&card.body, 2048)
                    && (1..=12).contains(&card.tags.len())
                    && card.tags.iter().all(|v| token(v))
            }
            Event::Check { probe, .. } => {
                token(&probe.id)
                    && text(&probe.title, 100)
                    && probes.insert(&probe.id)
                    && (1..=12).contains(&probe.query.len())
                    && probe.query.iter().all(|v| token(v))
                    && (1..=12).contains(&probe.top_k)
                    && !probe.require.is_empty()
                    && probe.require.len() <= probe.top_k as usize
                    && probe.require.iter().all(key)
                    && probe.require.iter().collect::<BTreeSet<_>>().len() == probe.require.len()
            }
            Event::Purge { key: target, .. } => key(target),
            Event::Restart { stale_puts, .. } => {
                stale_puts.len() <= 64
                    && stale_puts.iter().all(|source| {
                        let prior = usize::from(*source);
                        prior < index && matches!(trace.events.get(prior), Some(Event::Put { .. }))
                    })
            }
            Event::Advance { .. } => true,
        };
        if !valid {
            return Err(format!(
                "Event {} violates card, identity or recall-check limits.",
                index + 1
            ));
        }
    }
    if probes.is_empty() {
        return Err("Add at least one recall check to the trace.".into());
    }
    Ok(())
}
fn text(value: &str, max: usize) -> bool {
    !value.trim().is_empty()
        && value.len() <= max
        && value
            .chars()
            .all(|c| !c.is_control() || c == '\n' || c == '\t')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_excess_input_before_deserialization() {
        assert_eq!(
            parse(&" ".repeat(MAX_INPUT + 1)).unwrap_err(),
            "Trace exceeds 256 KiB."
        );
        assert!(parse(r#"{"version":1}"#).is_err());
    }
    #[test]
    fn rejects_zero_capacity() {
        assert!(
            recipe(Recipe {
                slots: 0,
                diversity: 1
            })
            .is_err()
        );
    }
}
