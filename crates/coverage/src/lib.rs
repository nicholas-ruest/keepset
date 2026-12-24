//! Evaluate explicit task evidence only after retrieval has finished.
use keepset_contract::{Key, Probe};

pub fn missing<'a>(probe: &'a Probe, returned: &[Key]) -> Vec<&'a Key> {
    probe
        .require
        .iter()
        .filter(|key| !returned.contains(key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_requires_every_scoped_fact() {
        let a = Key {
            namespace: "first".into(),
            name: "ticket".into(),
        };
        let b = Key {
            namespace: "second".into(),
            name: "ticket".into(),
        };
        let probe = Probe {
            id: "p".into(),
            title: "p".into(),
            query: Default::default(),
            require: vec![a.clone(), b.clone()],
            top_k: 2,
        };
        assert_eq!(missing(&probe, &[a]), vec![&b]);
    }
}
