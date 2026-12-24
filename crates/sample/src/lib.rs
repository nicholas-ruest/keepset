//! Authored support-agent trace used to teach the workflow.
use keepset_contract::{Card, Event, Key, Origin, Probe, Recipe, Trace, VERSION};

pub const RECIPE: Recipe = Recipe {
    slots: 5,
    diversity: 60,
};

pub fn authored() -> Trace {
    let key = |name: &str| Key {
        namespace: "handoff".into(),
        name: name.into(),
    };
    let put = |at, name, body: &str, tags: &[&str], expires_at| Event::Put {
        at,
        card: Card {
            key: key(name),
            body: body.into(),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            expires_at,
        },
    };
    let check =
        |at, id: &str, title: &str, query: &[&str], required: &[&str], top_k| Event::Check {
            at,
            probe: Probe {
                id: id.into(),
                title: title.into(),
                query: query.iter().map(|v| v.to_string()).collect(),
                require: required.iter().map(|v| key(v)).collect(),
                top_k,
            },
        };
    Trace {
        version: VERSION,
        id: "customer-handoff".into(),
        title: "A support handoff after restart".into(),
        origin: Origin::Synthetic,
        events: vec![
            put(
                0,
                "api-summary",
                "API returns HTTP 429 for one customer.",
                &["incident", "api"],
                None,
            ),
            put(
                1,
                "api-ticket",
                "The API alert links to the same 429 ticket.",
                &["incident", "api"],
                None,
            ),
            put(
                2,
                "rollback-note",
                "The rollback is reversible until the traffic cutover.",
                &["incident", "rollback"],
                None,
            ),
            put(
                3,
                "temporary-window",
                "Temporary change window closes at tick 9.",
                &["schedule", "window"],
                Some(9),
            ),
            put(
                4,
                "customer-contact",
                "Hand off to the customer’s named support lead.",
                &["customer", "contact"],
                None,
            ),
            put(
                5,
                "api-ticket",
                "Updated API ticket narrows impact to one endpoint.",
                &["incident", "api"],
                None,
            ),
            Event::Restart {
                at: 6,
                stale_puts: vec![1],
            },
            check(
                7,
                "rollback",
                "Explain the rollback",
                &["incident", "api"],
                &["api-summary", "rollback-note"],
                2,
            ),
            check(
                8,
                "handoff",
                "Find the customer owner",
                &["customer", "contact"],
                &["customer-contact"],
                1,
            ),
            Event::Advance { at: 8 },
            check(
                8,
                "window",
                "Recall the change window",
                &["schedule", "window"],
                &["temporary-window"],
                1,
            ),
            Event::Advance { at: 9 },
        ],
    }
}

pub fn json() -> String {
    serde_json::to_string_pretty(&authored()).expect("authored sample serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_discloses_synthetic_origin_and_includes_restart() {
        let trace: Trace = serde_json::from_str(&json()).unwrap();
        assert_eq!(trace.origin, Origin::Synthetic);
        assert!(
            trace
                .events
                .iter()
                .any(|e| matches!(e, Event::Restart { .. }))
        );
    }
}
