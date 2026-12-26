# Development roadmap

The implementation deliberately starts with a small, inspectable engine. Features are completed only when the implementation, tests, documentation and evaluation agree.

| Milestone | Deliverables | Status |
|---|---|---|
| 0.1 | SQLite, FTS5, scoped CRUD, evidence, version checks, explicit vectors, CLI, MCP prototype, CI | Implemented, verify CI |
| 0.2 | Session events, explicit deterministic learning, version history, linked consolidation, relations, feedback, prune jobs | Implemented; verify CI |
| 0.3 | Provider interface, local command provider example, bounded LRU, batch indexing, adaptive fallback | Implemented; verify CI |
| Future storage | Vector quantization, measured ranking | Planned |
| 0.4 | Evidence-linked candidate queue, review, scoped snapshot transfer, context packer, integration examples | Implemented; verify CI |
| Future learning | Automatic extraction, semantic conflict handling and duplicate candidates | Planned |
| 0.5 | Tokenizer-aware context budgets, compaction, cache-aware context assembly | Planned |
| 0.6 | Durable maintenance queue, incremental consolidation and retention | Planned |
| 0.7 | Pi native adapter first; OpenCode, Hermes, ZeroClaw, Oh My Pi compatibility tests and adapters | Planned |
| 0.8 | Relational edges, prospective tasks, feedback, adaptive routing, optional reranking | Planned |
| 0.9 | Security review, resource benchmarks, fuzzing, migration tests, packaging | Planned |
| 1.0 | Stable API and verified release | Planned |

## Acceptance gates

- All scoped operations, derived indexes and vector updates pass correctness and isolation regression tests.
- Optional model failure never disables the keyword path.
- Model-generated memories reference evidence and cannot directly grant new permissions.
- Corrections supersede obsolete facts and prevent stale embeddings or cached results.
- Deletion propagates through all managed derived state; backup limitations are explicit.
- Every supported native adapter is tested against a pinned client version.
- Benchmark quality and resource metrics are published separately, with reproducible commands.

Provisional engineering goals, not measurements: low core RSS, low p95 retrieval latency, high recall, fewer unnecessary extraction calls and fewer injected tokens than fixed retrieval. Set numeric release gates after gathering baseline results.
