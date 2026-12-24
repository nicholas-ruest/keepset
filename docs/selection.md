# Selection · 23 December 2026, America/Toronto

## Candidate 1 · Keepset

**Who and when**: Ruflo and other agent-memory maintainers adjusting a cache limit or deploying a persistent-memory change. They need to know which follow-up jobs lose supporting facts after an overwrite, eviction, expiry or restart.

**Recurring problem**: Cache hit rate and successful writes can both look healthy when the specific evidence a task needs has silently gone. A maintainer can now replay scoped traces and inspect the failed fact for a particular job, compare retrieval configurations, and share an exact recipe for repetition. A workload simulator or benchmark currently requires separate harness code to provide the equivalent granularity.

**Dated demand signals**:

- 23 Dec: full-cache same-key overwrite and duplicate-row hydration reproduced in an actual runtime. [Ruflo #5477](https://github.com/ruvnet/ruflo/issues/5477)
- 22 Dec: the actively used reasoning-memory search returned near duplicates until an opt-in diversification experiment. [Ruflo #5466](https://github.com/ruvnet/ruflo/issues/5466)
- 18 Dec: cache statistics included expired entries that retrieval correctly hid. [Ruflo #5430](https://github.com/ruvnet/ruflo/issues/5430)
- 18 Dec: delimiter-concatenated scoped keys collided across tenants. [Ruflo #5427](https://github.com/ruvnet/ruflo/issues/5427)
- 23 Dec: Frontier Scout emphasized before/after snapshots and evidence independently attributable to each observation. Its accountability thesis was used as research context for replay evidence, without importing the adjudication product.

## Candidate 2 · Hook Patchbench

**Who and when**: Ruflo and Codex integration maintainers comparing what a native editor event delivered with the normalized internal event. They need a repeatable reproduction case when edits silently disappear.

**Recurring problem and alternative**: Each client forwards different tool payloads and chunk boundaries, requiring manual log correlation. A portable event capture and normalization scenario would generate a minimized interoperability example for the affected client. Frequency across actual adopter organizations remains unverified.

**Dated demand**: [23 Dec, split UTF-8 chunk corruption](https://github.com/ruvnet/ruflo/issues/5473), [23 Dec, missing apply_patch event](https://github.com/ruvnet/ruflo/issues/5469), [23 Dec, recorded negative outcome exits with error](https://github.com/ruvnet/ruflo/issues/5470).

## Candidate 3 · Fixture Transfer

**Who and when**: An SDK or MCP engineer reporting that an action returned “success” despite missing a material stage. They need a portable minimal scenario that a different team can run on its own harness.

**Recurring problem and alternative**: Raw CI logs often lack the exact inputs and decision checkpoints that another harness needs. A browser tool would produce an executable, pruned reproducer for a declared action sequence. It overlaps existing portability and pre-deployment graph builds and has weaker integration fit.

**Dated demand**: [23 Dec, zero-update feedback accepted](https://github.com/ruvnet/ruflo/issues/5474), [23 Dec, verification workflow failures on main](https://github.com/ruvnet/ruflo/issues/5468), [19 Dec, phase-gate disagreement](https://github.com/ruvnet/ruflo/issues/5440).

## Scores

| Concept | Current /30 | Pain /20 | Repeat /15 | Outcome /15 | Integrations /10 | Delivery /10 | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Keepset | 29 | 18 | 13 | 14 | 9 | 8 | **91** |
| Hook Patchbench | 28 | 17 | 11 | 12 | 8 | 8 | 84 |
| Fixture Transfer | 25 | 16 | 12 | 10 | 7 | 7 | 77 |

| Concept | Customer value /25 | Originality /20 | Composition /20 | Feasibility /15 | Visual /10 | Demo /10 | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Keepset | 23 | 15 | 18 | 13 | 9 | 9 | **87** |
| Hook Patchbench | 21 | 13 | 15 | 12 | 8 | 9 | 78 |
| Fixture Transfer | 19 | 11 | 13 | 11 | 7 | 8 | 69 |

Prior reports supplied 15 success records with recorded project identities. The last three distinct success slots exclude Apple, Hugging Face, OpenTelemetry, NVIDIA, Temporal, OpenLineage, Cloudflare, AWS and Databricks. Apache Avro, Dropbox Brotli and Google zerocopy are distinct project identities outside the exclusion set. RuView, RuGraph and RuField are outside the ten-success project cooldown (RuGraph and RuField were earlier). Ruflo is a fresh research source. It is neither a package dependency nor one of the three counted Ruvnet runtime integrations. The durable local ledger and authenticated recent repos exposed no same-archetype trace-and-recipe application. Both Core Memory namespaces had empty unscreened returns, so no selected lessons were promoted. The Dream Machine architecture and independent review were separate read-only phases, followed by separate test authorship. The Enterprise Radar was used for shortlist filtering and the Frontier Scout for source/date context.

## Prior art and claims

Searches executed on 23 Dec through web, the public GitHub repository index and package discovery. Queries included “agent memory tier eviction replay simulator compare retention recipe budget retrieval tasks”; “cache simulation trace write overwrite TTL replay compare policies”; “semantic cache retention retrieval application benchmark simulate expiration memory agent”; “patent offline cache retention trace replay beyond hit rate”; and “site:crates.io cache simulator eviction trace TTL rust.” The independent reviewer searched compatible retention/replay terms and found Lethe Agent. Patent results were not conclusive.

- [Lethe Agent](https://pypi.org/project/lethe-agent/) combines agent-memory replay and comparison of retention strategies. Broad novelty in retention replay is unsupported.
- [CacheBench](https://github.com/facebook/CacheLib/tree/main/cachelib/cachebench), [Caffeine Simulator](https://github.com/ben-manes/caffeine/wiki/Simulator), and [libCacheSim](https://github.com/1a1a11a/libCacheSim) compare cache policies on traces.
- [LongMemEval](https://github.com/xiaowu0162/LongMemEval) and [Redis Agent Memory Benchmark](https://github.com/redis/agent-memory-server/tree/main/agent-memory-benchmark) measure retrieval and question answering, including knowledge updates and abstention.
- [From Requests to Sessions](https://opendata.agentic-system.org/pdf/paper/from-requests-to-sessions.pdf) compares TTL on agentic workload traces.

Keepset pursues a narrower combination that the bounded review did not find in those sources: interactive event-by-event, exact-key failure attribution for required recall facts across keyed writes and stale-row hydration, paired with a portable accepted trace and capacity recipe. Similar private or unindexed software may exist. No claim of being first, higher quality than a real agent, or applicable to commercial retention without task-specific workload evidence.
