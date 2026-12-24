"""Reproduce the RuView embedding and bounded in-memory lookup subset."""
from pathlib import Path
import sys

def read(file):
    return Path(file).read_text()

embedding_src, store_src = map(read, sys.argv[1:])
embedding_methods = embedding_src.split('impl NeuralEmbedding {\n',1)[1].split('\n}',1)[0]
store_methods = store_src.split('impl NeuralMemoryStore {\n',1)[1].split('\n}\n\nimpl NeuralMemory',1)[0]
# Select methods used by the product. Persistence, graph metadata and unrelated queries are excluded.
starts = [
    '    pub fn new', '    pub fn store', '    pub fn get', '    pub fn query_nearest', '    fn evict_oldest'
]
def take_methods(body, names):
    return '\n\n'.join(body[body.index(name):].split('\n    }',1)[0]+'\n    }' for name in names)

output = '''//! RuView neural vector operations and in-memory nearest-neighbor lookup.
//! MIT, RuvNet. Extracted from RuView 614d242967fa9f080fa8955a50130cf98276093a.

use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuvNeuralError {
    Embedding(String),
    DimensionMismatch { expected: usize, got: usize },
}
type Result<T> = std::result::Result<T, RuvNeuralError>;

#[derive(Debug, Clone)]
pub struct EmbeddingMetadata { pub subject_id: Option<String> }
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

'''
embedding = take_methods(embedding_methods, [
    '    pub fn new', '    pub fn norm', '    pub fn cosine_similarity', '    pub fn euclidean_distance'
]).replace(', timestamp: f64','').replace('            timestamp,\n','')
store = take_methods(store_methods, starts).replace('ruv_neural_core::error::','')
store = store.replace(
    "if let Some(first) = self.embeddings.front() {\n            if embedding.dimension != first.dimension {",
    "if let Some(first) = self.embeddings.front() && embedding.dimension != first.dimension {",
).replace(
    "                });\n            }\n        }",
    "                });\n        }",
).replace(
    "if let Some(ref subject_id) = evicted.metadata.subject_id {\n            if let Some(indices) = self.index.get_mut(subject_id) {",
    "if let Some(ref subject_id) = evicted.metadata.subject_id && let Some(indices) = self.index.get_mut(subject_id) {",
).replace(
    "                indices.retain(|&i| i != 0);\n            }\n        }",
    "                indices.retain(|&i| i != 0);\n        }",
)
print(output + 'impl NeuralEmbedding {\n' + embedding + '\n}\n\nimpl NeuralMemoryStore {\n' + store + '\n}')
