//! Explain missing recall using the latest transition per scoped key.
use keepset_contract::{Key, Loss, Miss};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Causes(BTreeMap<Key, Loss>);
impl Causes {
    pub fn record(&mut self, updates: &[Miss]) {
        self.0
            .extend(updates.iter().map(|miss| (miss.key.clone(), miss.cause)));
    }
    pub fn written(&mut self, key: &Key) {
        self.0.remove(key);
    }
    pub fn explain<'a>(
        &self,
        missing: impl IntoIterator<Item = &'a Key>,
        resident: &[Key],
    ) -> Vec<Miss> {
        let resident: BTreeSet<_> = resident.iter().collect();
        missing
            .into_iter()
            .map(|key| Miss {
                key: key.clone(),
                cause: if resident.contains(key) {
                    Loss::RankedOut
                } else {
                    self.0.get(key).copied().unwrap_or(Loss::NeverWritten)
                },
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reinsert_replaces_old_capacity_explanation() {
        let key = Key {
            namespace: "n".into(),
            name: "a".into(),
        };
        let mut causes = Causes::default();
        causes.record(&[Miss {
            key: key.clone(),
            cause: Loss::Capacity,
        }]);
        assert_eq!(causes.explain([&key], &[])[0].cause, Loss::Capacity);
        causes.written(&key);
        assert_eq!(
            causes.explain([&key], std::slice::from_ref(&key))[0].cause,
            Loss::RankedOut
        );
    }
}
