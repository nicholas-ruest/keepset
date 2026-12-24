//! Rehydrate a restart checkpoint through the live upsert transition.
use keepset_ledger::{Ledger, Record};
use keepset_retention::Cache;

pub fn restore(rows: impl IntoIterator<Item = Record>, slots: u16, now: u32) -> Cache {
    let mut cache = Cache::new(slots);
    for row in Ledger::seal(rows).chronological() {
        cache.upsert(row, now);
    }
    cache
}

pub fn checkpoint(cache: &Cache, slots: u16, now: u32) -> Cache {
    restore(cache.records().cloned(), slots, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::{Card, Key};
    #[test]
    fn restore_discards_stale_duplicates_and_expired_latest_versions() {
        let row = |name: &str, revision, expires_at| Record {
            revision,
            admitted: revision,
            card: Card {
                key: Key {
                    namespace: "n".into(),
                    name: name.into(),
                },
                body: "x".into(),
                tags: Default::default(),
                expires_at,
            },
        };
        let store = restore(
            [row("x", 3, Some(3)), row("x", 1, None), row("y", 2, None)],
            2,
            3,
        );
        assert_eq!(store.keys()[0].name, "y");
        assert_eq!(store.keys().len(), 1);
        assert_eq!(checkpoint(&store, 2, 3).keys(), store.keys());
    }
}
