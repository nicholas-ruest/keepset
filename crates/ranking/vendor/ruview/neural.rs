//! RuView neural vector operations and in-memory nearest-neighbor lookup.
//! MIT, RuvNet. Extracted from RuView 614d242967fa9f080fa8955a50130cf98276093a.

use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuvNeuralError {
    Embedding(String),
    DimensionMismatch { expected: usize, got: usize },
}
type Result<T> = std::result::Result<T, RuvNeuralError>;

#[derive(Debug, Clone)]
pub struct EmbeddingMetadata {
    pub subject_id: Option<String>,
}
#[derive(Debug, Clone)]
pub struct NeuralEmbedding {
    pub vector: Vec<f64>,
    pub dimension: usize,
    pub metadata: EmbeddingMetadata,
}

#[derive(Debug, Clone)]
pub struct NeuralMemoryStore {
    embeddings: VecDeque<NeuralEmbedding>,
    index: HashMap<String, Vec<usize>>,
    capacity: usize,
    evicted_count: usize,
}

impl NeuralEmbedding {
    pub fn new(vector: Vec<f64>, metadata: EmbeddingMetadata) -> Result<Self> {
        let dimension = vector.len();
        if dimension == 0 {
            return Err(RuvNeuralError::Embedding(
                "Embedding vector must not be empty".into(),
            ));
        }
        Ok(Self {
            vector,
            dimension,
            metadata,
        })
    }

    pub fn norm(&self) -> f64 {
        self.vector.iter().map(|x| x * x).sum::<f64>().sqrt()
    }

    pub fn cosine_similarity(&self, other: &NeuralEmbedding) -> Result<f64> {
        if self.dimension != other.dimension {
            return Err(RuvNeuralError::DimensionMismatch {
                expected: self.dimension,
                got: other.dimension,
            });
        }
        let dot: f64 = self
            .vector
            .iter()
            .zip(other.vector.iter())
            .map(|(a, b)| a * b)
            .sum();
        let norm_a = self.norm();
        let norm_b = other.norm();
        if norm_a == 0.0 || norm_b == 0.0 {
            return Ok(0.0);
        }
        Ok(dot / (norm_a * norm_b))
    }

    pub fn euclidean_distance(&self, other: &NeuralEmbedding) -> Result<f64> {
        if self.dimension != other.dimension {
            return Err(RuvNeuralError::DimensionMismatch {
                expected: self.dimension,
                got: other.dimension,
            });
        }
        let sum_sq: f64 = self
            .vector
            .iter()
            .zip(other.vector.iter())
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        Ok(sum_sq.sqrt())
    }
}

impl NeuralMemoryStore {
    pub fn new(capacity: usize) -> Self {
        Self {
            embeddings: VecDeque::with_capacity(capacity.min(1024)),
            index: HashMap::new(),
            capacity,
            evicted_count: 0,
        }
    }

    pub fn store(&mut self, embedding: NeuralEmbedding) -> Result<usize> {
        // Check dimension consistency with existing embeddings
        if let Some(first) = self.embeddings.front()
            && embedding.dimension != first.dimension
        {
            return Err(RuvNeuralError::DimensionMismatch {
                expected: first.dimension,
                got: embedding.dimension,
            });
        }

        if self.embeddings.len() >= self.capacity {
            self.evict_oldest();
        }

        let idx = self.embeddings.len();

        if let Some(ref subject_id) = embedding.metadata.subject_id {
            self.index.entry(subject_id.clone()).or_default().push(idx);
        }

        self.embeddings.push_back(embedding);
        Ok(idx)
    }

    pub fn get(&self, id: usize) -> Option<&NeuralEmbedding> {
        self.embeddings.get(id)
    }

    pub fn query_nearest(&self, query: &NeuralEmbedding, k: usize) -> Vec<(usize, f64)> {
        let mut distances: Vec<(usize, f64)> = self
            .embeddings
            .iter()
            .enumerate()
            .filter_map(|(i, emb)| emb.euclidean_distance(query).ok().map(|d| (i, d)))
            .collect();

        distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        distances.truncate(k);
        distances
    }

    fn evict_oldest(&mut self) {
        if self.embeddings.is_empty() {
            return;
        }

        let evicted = self.embeddings.pop_front().unwrap();
        self.evicted_count += 1;

        // Remove index 0 from the evicted embedding's subject entry.
        if let Some(ref subject_id) = evicted.metadata.subject_id
            && let Some(indices) = self.index.get_mut(subject_id)
        {
            indices.retain(|&i| i != 0);
        }

        // Decrement all indices by 1 since front was removed.
        for indices in self.index.values_mut() {
            for idx in indices.iter_mut() {
                *idx -= 1;
            }
        }

        // Clean up empty entries.
        self.index.retain(|_, v| !v.is_empty());
    }
}
