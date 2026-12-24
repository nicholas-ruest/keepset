# Selected RuView memory source

Upstream is [RuView at 614d242967fa9f080fa8955a50130cf98276093a](https://github.com/ruvnet/RuView/tree/614d242967fa9f080fa8955a50130cf98276093a/rust-port/wifi-densepose-rs/crates/ruv-neural). The registry sources for ruv-neural-core 0.1.0 and ruv-neural-memory 0.1.0 identify this same revision in their VCS metadata. The included upstream MIT license is unchanged.

The extraction retains dimension rejection, vector norms, cosine, Euclidean distance, bounding, admission and brute-force neighbor lookup. Local compatibility types omit unused neuroscience and timestamp metadata. No upstream persistence, signing or model code is built. This narrow integration avoids bringing in unused, flagged bincode and curve25519 dependencies. `extract.py` reproduces the vendored subset from the two upstream module files and rustfmt standardizes its formatting.
