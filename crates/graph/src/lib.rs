//! Independently portable check evidence using RuGraph's compiled decision engine.
use keepset_contract::{CheckResult, Key};
use ruvector_language::{Context, Effect, Node, Observation, Receipt, Snapshot, parser, runtime};
use std::collections::{BTreeMap, BTreeSet};

const PROGRAM: &str = r#"program recall {
  effect graph.read; effect decision.emit; budget 4096;
  let facts = nodes "Fact";
  let recalled = observe facts "Recalled" within 1;
  let verdicts = assess recalled;
  emit verdicts;
}"#;

#[derive(serde::Serialize)]
pub struct Report {
    pub keys: BTreeMap<String, Key>,
    pub receipt: Receipt,
}

pub fn verify(check: &CheckResult, at: u32, grant_emit: bool) -> Result<Report, String> {
    let missed: BTreeSet<_> = check.misses.iter().map(|miss| &miss.key).collect();
    let facts: BTreeSet<_> = check
        .returned
        .iter()
        .chain(missed.iter().copied())
        .collect();
    let now = u64::from(at);
    let keys: BTreeMap<_, _> = facts
        .into_iter()
        .enumerate()
        .map(|(index, key)| (format!("fact-{index:02}"), key.clone()))
        .collect();
    let nodes = keys
        .keys()
        .map(|id| Node {
            id: id.clone(),
            label: "Fact".into(),
            properties: BTreeMap::new(),
            vector: None,
        })
        .collect();
    let observations = keys
        .iter()
        .map(|(id, key)| Observation {
            id: format!("recall-{id}"),
            subject: id.clone(),
            predicate: "Recalled".into(),
            value: !missed.contains(key),
            source: format!("probe-{}", check.id),
            observed_at: now,
            expires_at: now + 1,
        })
        .collect();
    let snapshot = Snapshot {
        version: 1,
        revision: check.id.clone(),
        nodes,
        edges: vec![],
        observations,
        rules: vec![],
    };
    let mut capabilities = BTreeSet::from([Effect::GraphRead]);
    if grant_emit {
        capabilities.insert(Effect::DecisionEmit);
    }
    let context = Context {
        now,
        capabilities,
        max_steps: 4096,
        max_results: 128,
    };
    let program = parser::parse(PROGRAM).map_err(|e| e.to_string())?;
    let receipt =
        runtime::execute(&program, &snapshot, &context, None).map_err(|e| e.to_string())?;
    Ok(Report { keys, receipt })
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::{Loss, Miss};
    use ruvector_language::{Output, Status};
    #[test]
    fn real_graph_emits_evidence_and_rejects_missing_capability() {
        let key = |name: &str| Key {
            namespace: "support".into(),
            name: name.into(),
        };
        let check = CheckResult {
            id: "probe".into(),
            title: "probe".into(),
            returned: vec![key("a")],
            misses: vec![Miss {
                key: key("b"),
                cause: Loss::Capacity,
            }],
            needed: 2,
        };
        let report = verify(&check, 5, true).unwrap();
        let Output::Decisions(values) = report.receipt.output else {
            panic!("expected decisions")
        };
        assert_eq!(values.len(), 2);
        assert!(values.iter().any(|item| item.status == Status::Supported));
        assert!(values.iter().any(|item| item.status == Status::Refuted));
        assert!(verify(&check, 5, false).is_err());
    }
}
