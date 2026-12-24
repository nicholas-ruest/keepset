//! Replay one isolated arm and produce event-indexed, causal evidence.
use keepset_causes::Causes;
use keepset_contract::{Arm, CheckResult, Event, Frame, Mode, Recipe, Trace};
use keepset_ledger::Record;
use keepset_retention::Cache;

pub fn run(trace: &Trace, recipe: Recipe, mode: Mode) -> Arm {
    let mut cache = Cache::new(recipe.slots);
    let mut causes = Causes::default();
    let mut frames = Vec::with_capacity(trace.events.len());
    let (mut cleared, mut checks) = (0, 0);
    for (index, event) in trace.events.iter().enumerate() {
        let now = event.at();
        let mut removed = cache.expire(now);
        match event {
            Event::Put { card, .. } => {
                causes.written(&card.key);
                removed.extend(cache.upsert(
                    Record {
                        revision: index,
                        admitted: index,
                        card: card.clone(),
                    },
                    now,
                ));
            }
            Event::Purge { key, .. } => removed.push(cache.purge(key)),
            Event::Restart { stale_puts, .. } => {
                let stale = stale_puts.iter().filter_map(|source| {
                    let index = usize::from(*source);
                    let Event::Put { card, .. } = trace.events.get(index)? else {
                        return None;
                    };
                    let active = cache
                        .records()
                        .find(|row| row.card.key == card.key && row.revision > index)?;
                    Some(Record {
                        revision: index,
                        admitted: active.admitted,
                        card: card.clone(),
                    })
                });
                cache = keepset_restore::restore(
                    cache.records().cloned().chain(stale),
                    recipe.slots,
                    now,
                );
            }
            Event::Advance { .. } | Event::Check { .. } => {}
        }
        causes.record(&removed);
        let resident = cache.keys();
        let check = if let Event::Check { probe, .. } = event {
            let returned = keepset_ranking::rank(
                cache.records().map(|row| &row.card),
                probe,
                mode,
                recipe.diversity,
            );
            let missing = keepset_coverage::missing(probe, &returned);
            let misses = causes.explain(missing, &resident);
            cleared += usize::from(misses.is_empty());
            checks += 1;
            Some(CheckResult {
                id: probe.id.clone(),
                title: probe.title.clone(),
                returned,
                misses,
                needed: probe.require.len(),
            })
        } else {
            None
        };
        frames.push(Frame {
            index,
            at: now,
            event: event.label(),
            resident,
            removed,
            check,
        });
    }
    Arm {
        mode,
        frames,
        cleared,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::{Card, Key, Loss, Origin, Probe};
    #[test]
    fn restart_then_expiry_reports_precise_cause() {
        let key = Key {
            namespace: "n".into(),
            name: "a".into(),
        };
        let card = Card {
            key: key.clone(),
            body: "x".into(),
            tags: ["a".into()].into(),
            expires_at: Some(3),
        };
        let probe = Probe {
            id: "p".into(),
            title: "p".into(),
            query: ["a".into()].into(),
            require: vec![key],
            top_k: 1,
        };
        let trace = Trace {
            version: 1,
            id: "t".into(),
            title: "t".into(),
            origin: Origin::Synthetic,
            events: vec![
                Event::Put { at: 1, card },
                Event::Restart {
                    at: 2,
                    stale_puts: vec![],
                },
                Event::Check { at: 3, probe },
            ],
        };
        let arm = run(
            &trace,
            Recipe {
                slots: 1,
                diversity: 50,
            },
            Mode::Diverse,
        );
        assert_eq!(arm.frames[1].resident.len(), 1);
        assert_eq!(
            arm.frames[2].check.as_ref().unwrap().misses[0].cause,
            Loss::Expired
        );
    }
}
