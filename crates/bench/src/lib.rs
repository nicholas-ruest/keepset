//! Held-out synthetic workload and independent retention witnesses.
use keepset_contract::{Card, Event, Key, Origin, Probe, Recipe, Trace, VERSION};
use keepset_ledger::Record;
use keepset_retention::Cache;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const HOLDOUT: std::ops::Range<u16> = 1000..1048;

fn key(seed: u16, index: usize) -> Key {
    Key {
        namespace: format!("tenant-{seed}"),
        name: format!("fact-{index:02}"),
    }
}
fn card(seed: u16, index: usize, tags: &[&str], expires_at: Option<u32>) -> Card {
    Card {
        key: key(seed, index),
        body: format!("Held-out fact {index} for case {seed}"),
        tags: tags.iter().map(|tag| tag.to_string()).collect(),
        expires_at,
    }
}
fn trace(seed: u16) -> Trace {
    let mut events = Vec::new();
    let query_terms = if seed.is_multiple_of(3) {
        ["handoff", "support", "region"]
    } else if seed % 3 == 1 {
        ["incident", "retry", "queue"]
    } else {
        ["customer", "owner", "renewal"]
    };
    let alternate_terms = [
        query_terms[0],
        if seed.is_multiple_of(2) {
            "change-window"
        } else {
            "owner-note"
        },
    ];
    let duplicate_count = 2 + usize::from(seed % 3);
    for i in 0..duplicate_count {
        events.push(Event::Put {
            at: i as u32,
            card: card(seed, i, &query_terms, None),
        });
    }
    let expires_at = (seed % 4 == 3).then_some(8);
    events.push(Event::Put {
        at: 5,
        card: card(seed, 9, &alternate_terms, expires_at),
    });
    if seed.is_multiple_of(2) {
        events.push(Event::Put {
            at: 6,
            card: card(seed, 1, &query_terms, None),
        });
    }
    events.push(Event::Restart {
        at: 7,
        stale_puts: vec![1],
    });
    let require = match seed % 4 {
        0 => vec![key(seed, 0), key(seed, 9)],
        1 => vec![key(seed, 0)],
        2 if (seed / 4).is_multiple_of(2) => vec![key(seed, 0), key(seed, 1)],
        2 => vec![key(seed, 9)],
        _ => vec![key(seed, 9)],
    };
    events.push(Event::Check {
        at: 8,
        probe: Probe {
            id: format!("check-{seed}"),
            title: "Restore issue evidence".into(),
            query: query_terms.iter().map(|v| v.to_string()).collect(),
            require,
            top_k: 2,
        },
    });
    Trace {
        version: VERSION,
        id: format!("held-out-{seed}"),
        title: "Held-out restore".into(),
        origin: Origin::Synthetic,
        events,
    }
}

fn check_retention() -> (usize, usize, usize) {
    let (mut guarded_failures, mut legacy_failures, mut unrelated_losses) = (0, 0, 0);
    for seed in 3000..3036u16 {
        let slots = 2 + seed % 5;
        let n = usize::from(slots);
        let row = |i, version, admitted| Record {
            card: card(seed, i, &["query"], None),
            revision: version,
            admitted,
        };
        let mut live = Cache::new(slots);
        let initial: Vec<_> = (0..n).map(|i| row(i, i, i)).collect();
        for record in initial.iter().cloned() {
            live.upsert(record, 0);
        }
        let updated = row(n - 1, n, n - 1);
        let effects = live.upsert(updated.clone(), 1);
        unrelated_losses += effects.len();
        let mut raw: Vec<_> = initial.into_iter().rev().collect();
        raw.insert(n / 2, updated.clone());
        let growth = seed.is_multiple_of(3);
        if growth {
            raw.insert(0, row(n, n + 1, n + 1));
        }
        let earliest = usize::from(growth);
        let oracle: BTreeSet<_> = (earliest..(n + usize::from(growth)))
            .map(|i| key(seed, i))
            .collect();
        let expected = if growth { Some(key(seed, n)) } else { None };
        let mut restored = keepset_restore::restore(raw.clone(), slots, 1);
        let observed = restored.keys().into_iter().collect::<BTreeSet<_>>();
        let next = row(n + 1, n + 2, n + 2);
        let victim = restored.upsert(next, 2).pop().map(|change| change.key);
        if observed != oracle
            || victim != Some(key(seed, earliest))
            || live.keys().len() != n
            || expected.is_some_and(|key| !observed.contains(&key))
        {
            guarded_failures += 1;
        }

        // Historical paths under review: unconditional live eviction and prefix-only hydration.
        let mut historical_live: Vec<_> = (0..n).map(|i| key(seed, i)).collect();
        if historical_live.len() == n {
            historical_live.remove(0);
        }
        if !historical_live.contains(&updated.card.key) {
            historical_live.push(updated.card.key.clone());
        }
        raw.sort_by_key(|row| row.revision);
        let mut historical_restore = BTreeSet::new();
        let mut versions = std::collections::BTreeMap::new();
        for record in raw {
            if historical_restore.len() == n {
                continue;
            }
            versions.insert(record.card.key.clone(), record.revision);
            historical_restore.insert(record.card.key);
        }
        if historical_live.len() != n
            || historical_restore != oracle
            || versions.get(&updated.card.key) != Some(&updated.revision)
        {
            legacy_failures += 1;
        }
    }
    (guarded_failures, legacy_failures, unrelated_losses)
}

pub fn evaluate() -> Value {
    let (mut base, mut alternative, mut regressions, mut nondeterministic) = (0, 0, 0, 0);
    let (mut by_class, mut rows) = (vec![[0usize; 3]; 4], Vec::new());
    for seed in HOLDOUT {
        let trace = trace(seed);
        let recipe = Recipe {
            slots: 8,
            diversity: keepset_sample::RECIPE.diversity,
        };
        let comparison = keepset_compare::compare(&trace, recipe);
        base += comparison.relevance.cleared;
        alternative += comparison.diverse.cleared;
        regressions += comparison.regressed.len();
        nondeterministic += usize::from(comparison != keepset_compare::compare(&trace, recipe));
        let class = &mut by_class[usize::from(seed % 4)];
        class[0] += 1;
        class[1] += comparison.relevance.cleared;
        class[2] += comparison.diverse.cleared;
        rows.push(json!({"seed":seed,"relevance":comparison.relevance.cleared,"diverse":comparison.diverse.cleared}));
    }
    let (guarded_failures, legacy_failures, unrelated_losses) = check_retention();
    let gain = (alternative as f64 - base as f64) / 48.0;
    let passed = gain >= 0.20
        && regressions <= 8
        && nondeterministic == 0
        && guarded_failures == 0
        && unrelated_losses == 0
        && legacy_failures > 0;
    json!({
        "passed":passed,
        "calibration":"authored support handoff; diversity=60",
        "held_out_retrieval_cases":48,
        "relevance_pass":base,
        "diverse_pass":alternative,
        "gain_percentage_points":gain*100.0,
        "regressions":regressions,
        "replay_differences":nondeterministic,
        "class_counts_total_relevance_diverse":by_class,
        "held_out_retention_cases":36,
        "guarded_reference_mismatches":guarded_failures,
        "legacy_reference_mismatches":legacy_failures,
        "unrelated_evictions_after_upsert":unrelated_losses,
        "retrieval_rows":rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_split_meets_registered_thresholds() {
        let receipt = evaluate();
        assert_eq!(receipt["passed"], true, "{receipt}");
    }
}
