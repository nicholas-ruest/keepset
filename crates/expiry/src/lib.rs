//! Exclusive expiry and a bounded schedule shared by live writes and hydrated cards.
use keepset_contract::{Card, Key};
use std::collections::{BTreeMap, BTreeSet};

pub fn is_expired(card: &Card, now: u32) -> bool {
    card.expires_at.is_some_and(|end| end <= now)
}

/// Maintains one deadline per resident expiring key.
#[derive(Default)]
pub struct Expirations {
    ordered: BTreeSet<(u32, Key)>,
    current: BTreeMap<Key, u32>,
}
impl Expirations {
    pub fn track(&mut self, card: &Card) {
        self.forget(&card.key);
        if let Some(end) = card.expires_at {
            self.ordered.insert((end, card.key.clone()));
            self.current.insert(card.key.clone(), end);
        }
    }

    pub fn forget(&mut self, key: &Key) {
        if let Some(end) = self.current.remove(key) {
            self.ordered.remove(&(end, key.clone()));
        }
    }

    pub fn due(&mut self, now: u32) -> Vec<Key> {
        let mut due = Vec::new();
        while self.ordered.first().is_some_and(|(end, _)| *end <= now) {
            let (_, key) = self.ordered.pop_first().expect("nonempty deadline queue");
            self.current.remove(&key);
            due.push(key);
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expires_at_tick_and_nonexpiring_entries_survive_last_tick() {
        let mut card = Card {
            key: Key {
                namespace: "n".into(),
                name: "k".into(),
            },
            body: "x".into(),
            tags: Default::default(),
            expires_at: Some(4),
        };
        assert!(!is_expired(&card, 3));
        assert!(is_expired(&card, 4));
        card.expires_at = None;
        assert!(!is_expired(&card, u32::MAX));
    }
    #[test]
    fn expiry_schedule_replaces_old_deadlines_and_releases_memory() {
        let key = Key {
            namespace: "n".into(),
            name: "k".into(),
        };
        let mut card = Card {
            key: key.clone(),
            body: "x".into(),
            tags: Default::default(),
            expires_at: Some(4),
        };
        let mut events = Expirations::default();
        events.track(&card);
        card.expires_at = Some(6);
        events.track(&card);
        assert!(events.due(4).is_empty());
        assert_eq!(events.due(6), vec![key.clone()]);
        assert!(events.due(6).is_empty());
        events.track(&card);
        events.forget(&key);
        assert!(events.due(10).is_empty());
    }
}
