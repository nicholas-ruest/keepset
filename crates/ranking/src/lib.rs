//! Deterministic tag relevance and maximum marginal relevance (MMR).
use keepset_contract::{Card, Key, Mode, Probe};
use std::collections::BTreeSet;

#[path = "../vendor/ruview/neural.rs"]
mod ruview;
use ruview::{EmbeddingMetadata, NeuralEmbedding, NeuralMemoryStore};

fn embedding(vocabulary: &BTreeSet<&str>, tags: &BTreeSet<String>) -> NeuralEmbedding {
    let norm = (tags.len().max(1) as f64).sqrt();
    let vector = vocabulary
        .iter()
        .map(|&tag| if tags.contains(tag) { 1.0 / norm } else { 0.0 })
        .collect();
    NeuralEmbedding::new(vector, EmbeddingMetadata { subject_id: None })
        .expect("nonempty uniform tag space")
}
fn quantize(value: f64) -> i32 {
    (value.clamp(0.0, 1.0) * 10_000.0).round() as i32
}

pub fn rank<'a>(
    cards: impl IntoIterator<Item = &'a Card>,
    probe: &Probe,
    mode: Mode,
    diversity: u8,
) -> Vec<Key> {
    let cards: Vec<_> = cards
        .into_iter()
        .filter(|card| !card.tags.is_disjoint(&probe.query))
        .collect();
    if cards.is_empty() {
        return vec![];
    }
    let vocabulary: BTreeSet<_> = cards
        .iter()
        .flat_map(|card| card.tags.iter())
        .chain(&probe.query)
        .map(String::as_str)
        .collect();
    let query = embedding(&vocabulary, &probe.query);
    let mut store = NeuralMemoryStore::new(cards.len());
    for card in &cards {
        store
            .store(embedding(&vocabulary, &card.tags))
            .expect("uniform memory dimensions");
    }
    let mut pool: Vec<_> = store
        .query_nearest(&query, cards.len())
        .into_iter()
        .map(|(i, distance)| (i, cards[i], quantize(1.0 - distance * distance / 2.0)))
        .collect();
    let d = if mode == Mode::Diverse {
        i32::from(diversity.min(100))
    } else {
        0
    };
    let mut selected: Vec<&Card> = Vec::new();
    let mut max_overlap = vec![0; pool.len()];
    while !pool.is_empty() && selected.len() < probe.top_k.into() {
        let best = pool
            .iter()
            .zip(&max_overlap)
            .enumerate()
            .max_by_key(|(_, ((_, card, relevance), overlap))| {
                let adjusted = if selected.is_empty() {
                    *relevance * 100
                } else {
                    (100 - d) * relevance - d * *overlap
                };
                (adjusted, *relevance, std::cmp::Reverse(&card.key))
            })
            .expect("pool checked")
            .0;
        let (picked_index, picked, _) = pool.swap_remove(best);
        max_overlap.swap_remove(best);
        if d != 0 {
            let vector = store.get(picked_index).expect("retained vector");
            for ((i, _, _), overlap) in pool.iter().zip(&mut max_overlap) {
                let other = store.get(*i).expect("retained vector");
                let similarity = vector
                    .cosine_similarity(other)
                    .expect("uniform memory dimensions");
                *overlap = (*overlap).max(quantize(similarity));
            }
        }
        selected.push(picked);
    }
    selected.into_iter().map(|card| card.key.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diversity_preserves_first_hit_and_suppresses_redundant_neighbor() {
        let card = |name: &str, tags: &[&str]| Card {
            key: Key {
                namespace: "n".into(),
                name: name.into(),
            },
            body: "x".into(),
            tags: tags.iter().map(|x| x.to_string()).collect(),
            expires_at: None,
        };
        let items = [
            card("a", &["incident", "api"]),
            card("b", &["incident", "api"]),
            card("c", &["incident", "handoff"]),
        ];
        let probe = Probe {
            id: "p".into(),
            title: "p".into(),
            query: ["incident".into(), "api".into()].into(),
            require: vec![items[2].key.clone()],
            top_k: 2,
        };
        let base = rank(&items, &probe, Mode::Relevance, 60);
        let alternative = rank(&items, &probe, Mode::Diverse, 60);
        assert_eq!(base[0], alternative[0]);
        assert_eq!(base[1].name, "b");
        assert_eq!(alternative[1].name, "c");
        assert_eq!(base, rank(&items, &probe, Mode::Diverse, 0));
    }
    #[test]
    fn ruview_refuses_an_incompatible_vector_space() {
        let one = BTreeSet::from(["alpha"]);
        let two = BTreeSet::from(["alpha", "beta"]);
        let tags = BTreeSet::from(["alpha".to_string()]);
        let mut store = NeuralMemoryStore::new(2);
        store.store(embedding(&one, &tags)).unwrap();
        assert_eq!(
            store.store(embedding(&two, &tags)),
            Err(ruview::RuvNeuralError::DimensionMismatch {
                expected: 1,
                got: 2
            })
        );
        assert_eq!(
            store.query_nearest(&embedding(&one, &tags), 1),
            vec![(0, 0.0)]
        );
    }
}
