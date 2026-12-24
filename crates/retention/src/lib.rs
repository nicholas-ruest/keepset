//! Unique-key capacity aggregate. Live writes and hydration share the same upsert.
use keepset_contract::{Key, Loss, Miss};
use keepset_expiry::Expirations;
use keepset_ledger::Record;
use std::collections::BTreeMap;

pub struct Cache {
    slots: usize,
    rows: BTreeMap<Key, Record>,
    expires: Expirations,
}
impl Cache {
    pub fn new(slots: u16) -> Self {
        Self {
            slots: usize::from(slots.max(1)),
            rows: BTreeMap::new(),
            expires: Expirations::default(),
        }
    }
    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.rows.values()
    }
    pub fn keys(&self) -> Vec<Key> {
        self.rows.keys().cloned().collect()
    }

    pub fn expire(&mut self, now: u32) -> Vec<Miss> {
        self.expires
            .due(now)
            .into_iter()
            .map(|key| {
                self.rows.remove(&key);
                Miss {
                    key,
                    cause: Loss::Expired,
                }
            })
            .collect()
    }
    pub fn purge(&mut self, key: &Key) -> Miss {
        self.rows.remove(key);
        self.expires.forget(key);
        Miss {
            key: key.clone(),
            cause: Loss::Purged,
        }
    }
    pub fn upsert(&mut self, mut row: Record, now: u32) -> Vec<Miss> {
        let mut changes = self.expire(now);
        let key = row.card.key.clone();
        if self
            .rows
            .get(&key)
            .is_some_and(|old| old.revision >= row.revision)
        {
            return changes;
        }
        if keepset_expiry::is_expired(&row.card, now) {
            self.rows.remove(&key);
            self.expires.forget(&key);
            changes.push(Miss {
                key,
                cause: Loss::Expired,
            });
            return changes;
        }

        if let Some(previous) = self.rows.get(&key) {
            row.admitted = previous.admitted;
        } else if self.rows.len() == self.slots
            && let Some(victim) = self
                .rows
                .values()
                .min_by_key(|v| v.admitted)
                .map(|v| v.card.key.clone())
        {
            self.rows.remove(&victim);
            self.expires.forget(&victim);
            changes.push(Miss {
                key: victim,
                cause: Loss::Capacity,
            });
        }
        self.expires.track(&row.card);
        self.rows.insert(key, row);
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::Card;
    fn row(key: &str, revision: usize, expires_at: Option<u32>) -> Record {
        Record {
            revision,
            admitted: revision,
            card: Card {
                key: Key {
                    namespace: "n".into(),
                    name: key.into(),
                },
                body: "x".into(),
                tags: Default::default(),
                expires_at,
            },
        }
    }
    #[test]
    fn updating_full_cache_preserves_neighbor_and_admission_order() {
        let mut cache = Cache::new(2);
        cache.upsert(row("a", 1, None), 1);
        cache.upsert(row("b", 2, None), 2);
        assert!(cache.upsert(row("a", 3, None), 3).is_empty());
        assert_eq!(cache.upsert(row("c", 4, None), 4)[0].key.name, "a");
    }
    #[test]
    fn expired_write_never_displaces_unrelated_key() {
        let mut cache = Cache::new(1);
        cache.upsert(row("a", 1, None), 1);
        assert_eq!(
            cache.upsert(row("b", 2, Some(2)), 2)[0].cause,
            Loss::Expired
        );
        assert_eq!(cache.keys()[0].name, "a");
    }
}
