//! Durable projection used as the restart boundary. Explicitly stores only valid residents.
use keepset_contract::{Card, Key};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub card: Card,
    pub revision: usize,
    pub admitted: usize,
}

pub struct Ledger {
    rows: BTreeMap<Key, Record>,
}
impl Ledger {
    pub fn seal(rows: impl IntoIterator<Item = Record>) -> Self {
        let mut ledger = Self {
            rows: BTreeMap::new(),
        };
        for row in rows {
            let slot = ledger
                .rows
                .entry(row.card.key.clone())
                .or_insert_with(|| row.clone());
            if slot.revision < row.revision {
                *slot = row;
            }
        }
        ledger
    }

    pub fn chronological(self) -> Vec<Record> {
        let mut rows: Vec<_> = self.rows.into_values().collect();
        rows.sort_by_key(|row| (row.admitted, row.revision));
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rec(rev: usize) -> Record {
        Record {
            revision: rev,
            admitted: rev,
            card: Card {
                key: Key {
                    namespace: "n".into(),
                    name: "k".into(),
                },
                body: rev.to_string(),
                tags: Default::default(),
                expires_at: None,
            },
        }
    }
    #[test]
    fn durable_projection_uses_newest_revision_despite_row_order() {
        assert_eq!(
            Ledger::seal([rec(8), rec(2), rec(8)]).chronological(),
            vec![rec(8)]
        );
    }
}
