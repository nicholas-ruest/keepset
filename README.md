# 🧵 Keepset

Ruflo and agent-memory engineers use Keepset to see which facts a task loses when memory fills up, a card is rewritten, or a process restarts. Load a trace, test a capacity and recall recipe, inspect each missing fact, and export the exact replay for a teammate. All replay and import processing runs in Rust/WASM on the current device.

## Try a replay

Load the synthetic support handoff. Select **Explain the rollback** to see how two similar API notes crowd the rollback record out of relevance-only recall. Increase or decrease **Memory slots**, change **Recall diversity**, and run the recipe again. The event rail and side-by-side outcome panels show exactly where the runs differ. Open a real trace when you have one.

![Keepset desktop, showing recall outcomes and exact missing-fact causes](docs/assets/desktop.png)

## Enterprise integrations

| Official project | Maintainer · license | Pin | Runtime execution and evidence | Capability lost |
|---|---|---|---|---|
| [Apache Avro for Rust](https://github.com/apache/avro-rs) | Apache Software Foundation · Apache-2.0 | [0.23.0 · a4e9e99](https://github.com/apache/avro-rs/commit/a4e9e99f91099aed997e2d119adda51d82d435b8) | [Avro codec](crates/avro/src/lib.rs) reads and writes typed single-object traces. Native and browser tests round-trip events and reject a wrong fingerprint or truncated file. | Typed trace interchange with Avro producers |
| [rust-brotli](https://github.com/dropbox/rust-brotli) | Dropbox · BSD-3-Clause AND MIT | [9.1.6 · 013d682](https://github.com/dropbox/rust-brotli/commit/013d682bc5b8b80208e27e461c747018d1f59aa3) | [Pack codec](crates/pack/src/lib.rs) compresses accepted snapshots and expands under a fixed limit. Tests cover successful restore and a deliberately false expansion size. | Compressed, size-bounded portable replay packs |
| [zerocopy](https://github.com/google/zerocopy) | Google · BSD-2-Clause OR Apache-2.0 OR MIT | [0.8.66 · 6ad9091](https://github.com/google/zerocopy/commit/6ad9091bae1e9e2d7007c3c77ee85a3386e688e2) | [Pack header](crates/pack/src/lib.rs) encodes and checks a fixed endian layout. Tests reject short headers, trailing data and inconsistent fields. | Checked binary framing for portable packs |

## Ruvnet integrations

| Official project | Maintainer · license | Pin | Runtime execution and evidence | Capability lost |
|---|---|---|---|---|
| [RuView](https://github.com/ruvnet/RuView) | Ruvnet · MIT source distribution | [Neural core and memory 0.1.0 · 614d242](https://github.com/ruvnet/RuView/commit/614d242967fa9f080fa8955a50130cf98276093a) | [Pinned source subset](crates/ranking/vendor/ruview/neural.rs) runs nearest-neighbor retrieval and pairwise cosine for both arms. Native tests verify a result and rejection of an incompatible dimension. | Ranked recall and diversity comparison |
| [RuGraph](https://github.com/ruvnet/ruGraph) | Ruvnet · MIT | [0.1.0 snapshot · d66d976](https://github.com/ruvnet/ruGraph/commit/d66d976c0ba8fa792fcf024c2a07b51480e4fbf1) | [Graph receipt port](crates/graph/src/lib.rs) compiles a fixed evidence program, evaluates supported/refuted observations and emits a work-bounded receipt. The browser downloads a real receipt and native tests cover a denied capability. | Portable, independently interpretable recall decisions |
| [RuField](https://github.com/ruvnet/rufield) | Ruvnet · MIT | [rufield-core 0.1.0 · 509d8ae](https://github.com/ruvnet/rufield/commit/509d8ae29e654a322910bd504d325b0dd1fdd895) | [Field adapter](crates/field/src/lib.rs) normalizes P3 aggregate observations after validating the actual tensor model. Native and browser tests exercise a valid trace, incompatible shape and rejected P2 upload. | Import of anonymous RuField sensor-agent handoffs |

Exact registry VCS identities and license details for the RuView source slice are in [vendor provenance](crates/ranking/vendor/ruview/README.md). [Candidate discovery](evidence/discovery.json) includes pinned metadata for alternatives, while [selection](docs/selection.md) records dated demand, rotation and prior art.

## What the replay shows

![Same-key writes preserve the other slot](docs/assets/upsert.svg)
![Restart keeps the newest row for each key](docs/assets/restart.svg)
![Compare relevance-only and diversified shortlists](docs/assets/shortlist.svg)
![Reopen a bounded compressed replay pack](docs/assets/pack.svg)

The engine applies a guarded capacity transition derived from [Ruflo's same-day TieredMemoryStore revision](https://github.com/ruvnet/ruflo/pull/5478) and compares cosine recall with the MMR pattern wired into [the 22 December ReasoningBank change](https://github.com/ruvnet/ruflo/pull/5467). On 36 synthetic retention cases, corrected replay matched all guarded FIFO expectations. The historical behavior differed in all 36. On 48 disjoint synthetic recall cases, relevance passed 18 and diversity passed 30, a **25-point gain**. Six individual checks regressed under diversification and no replay differed on a second run. [Benchmark protocol](docs/benchmark-plan.md) · [Results](evidence/benchmark.json) · [Derivation and bounds](docs/architecture.md).

## Build and verify

Install the pinned Rust toolchain and WASM target in `rust-toolchain.toml`, Node 22.13 or newer, wasm-pack 0.15.1, cargo-audit 0.22.2, Python 3.11+, ripgrep, and xmllint. Set up the browser once, then run the same entry point used by CI.

```sh
npm ci --prefix frontend
cd frontend && npx playwright install chromium && cd ..
./scripts/validate.sh
npm --prefix frontend exec -- vite preview --host 127.0.0.1 --port 4175
```

The static production build is in `dist/`. For GitHub Pages, the CI job writes its exact commit to `revision.json` before packaging. The validation command writes bounded step logs and checksums to `evidence/runtime/`.

## Architecture

```mermaid
flowchart LR
  T[JSON · Avro · RuField · Pack] --> I[Rust import]
  I --> W[Versioned accepted replay]
  W --> C[Guarded capacity and checkpoint]
  C --> R[Cosine and diverse recall]
  R --> E[Exact checks and failure causes]
  E --> V[Timeline and capacity trials]
  E --> G[RuGraph receipt]
  W --> P[Brotli replay pack]
```

[Context map and acceptance trace](docs/architecture.md) · [Crates](inventories/crates.json) · [Decisions](inventories/adrs.json) · [Bounded contexts](inventories/contexts.json) · [Language counts](evidence/language.json).

## Trace and data boundaries

- [Versioned trace example](docs/sample.json) and [Avro schema](crates/avro/src/keepset-trace.avsc) are producer references. A restart can refer to previous put events by their zero-based index in `stale_puts`. Only older rows for still-live keys enter duplicate hydration.
- Trace input is limited to 256 KiB, 512 events, 64 memory slots and a bounded shortlist. SHA-256 identifies accepted inputs for replay integrity. Input, inference and outcomes are represented separately.
- The example is synthetic. “Declared observed” represents what the importer declared. Recall facts are matched against explicit tags and required keys. Neither an LLM's response quality nor live Ruflo production behavior is measured.
- Accepted traces are stored in the current browser profile. Treat exported packs as containing the underlying trace. RuField removes sample arrays and device metadata before admission. The deployment serves static assets and has no user account, analytics or trace-collection endpoint.

<img src="docs/assets/mobile.png" width="390" alt="Mobile replay with the relevance and diverse outcomes and selected event details">

Keepset is [MIT licensed](LICENSE). Third-party licenses and source notices retain their upstream terms.
