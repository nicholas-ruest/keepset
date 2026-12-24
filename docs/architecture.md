# Architecture and context map

Keepset replays two virtual memory stores inside a browser. The former represents ordinary cosine ranking through the current resident set. The latter uses the same memory transitions and a configured marginal-relevance diversity weight. Both evaluate full coverage of explicit required card keys. JSON, Apache Avro, normalized RuField batches and versioned compressed replay packs enter the same accepted-state façade.

```mermaid
flowchart LR
  Inputs[JSON · Avro · RuField · Pack] --> A[Admission]
  A --> E[Recipe experiment]
  A --> W[Workspace recovery]
  E --> M[Resident memory]
  M <--> R[Checkpoint recovery]
  M --> Q[Recall retrieval]
  Q --> T[Task evidence]
  T --> E
  T --> G[Check publication]
  E --> UI[Browser timeline]
  W <--> LS[Versioned local storage]
```

The production Rust dependency graph is executable from the WASM package. The crate inventory records direct workspace dependencies and the context inventory describes each consistency boundary, invariant, port and outcome event. Events are in-process domain values presented as replay frames or portable receipts. The model uses synchronous transactions and inline port contracts because there are no background producers or independent service writers.

| User action | Contexts exercised | Key decisions | Evidence |
|---|---|---|---|
| Import a trace and preserve the prior state on error | Admission, producer interchange, field handoff and workspace recovery | ADR-0002, 0015, 0017, 0019, 0021 | Malformed JSON and Avro, unsafe field detail rejection, valid imports |
| See what survives a restart | Resident memory, checkpoint recovery, task evidence | ADR-0005–0008, 0012–0013 | Active same-key replacement with stale referenced rows; unchanged baseline guards |
| Adjust capacity and shortlist diversity | Recall retrieval, recipe experiment | ADR-0009–0014 | Exact-key paired score, capacity sweep, independent held-out comparison |
| Export and reopen a replay | Workspace recovery, producer interchange | ADR-0015–0017 | Header rejection, Brotli bound, Avro fingerprint, exact round trip |
| Share one check result | Task evidence, check publication | ADR-0018 | Valid derived RuGraph receipt and bounded-mode rejection |

## Frontier derivation

The [23 December Ruflo change](https://github.com/ruvnet/ruflo/pull/5478) guards eviction when insertion increases distinct keys and changes restart hydration from keeping the incoming prefix to eviction-aware restore. The draft's material head is [41d49693544b93699788dadc4e4f5b9a86b6345e](https://github.com/ruvnet/ruflo/commit/41d49693544b93699788dadc4e4f5b9a86b6345e), published on 23 December 2026 UTC in the MIT project. It is independent of Keepset packaging. The source uses timestamp-ordered rows and JavaScript Map admission order. Keepset separates durable admission and revision explicitly. Its ledger canonicalizes stale rows first and follows the same guarded capacity invariant as live writes. At most one live version per key and at most configured slots are maintained. An expired update removes only its own prior value. Admission never silently loses a different record unless there is genuine capacity growth.

The [22 December MMR revision](https://github.com/ruvnet/ruflo/pull/5467) wires optional diversification into an actual ReasoningBank query path at [e3430d03b7d58d0dee975e144c670051f6c5b03e](https://github.com/ruvnet/ruflo/commit/e3430d03b7d58d0dee975e144c670051f6c5b03e). MMR predates that revision. Keepset applies the relevance-minus-redundancy structure using normalized explicit tag vectors. The first result maximizes quantized cosine relevance. Subsequent picks maximize `(100 - diversity) × relevance − diversity × largest cosine overlap with a retained result`, with relevance and scoped-key order as tie breakers. A cached maximum overlap is updated after each pick. Work per shortlist is O(cdk + c log c), with c matching cards, d vector dimensions, and k shortlist size. The guarded cache uses O((e+1) log(s+1)) expiry processing for e due cards and a worst-case O(s) eviction scan, with s configured slots. The restart projection is O(r log r + rs) for r durable rows and at most s residents. The app bounds rows, slots, query length and neighborhood count at admission.

The historical behavior is distinguished on 36 synthetic retention scenarios, compared against an independent guarded FIFO specification. The held-out diversity ablation uses the same RuView cosine scorer at weight zero as baseline. Diversity may displace a required near-duplicate. The UI records that as a regression, not an improvement. The test harness uses tagged synthetic workloads, without a deployed Ruflo backend or LLM as a judge.
