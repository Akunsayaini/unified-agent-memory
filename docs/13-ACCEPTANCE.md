# Specification acceptance checklist

[Documentation](README.md) · [Project home](../README.md)

This is the explicit 40-item tracker for the original 10-phase blueprint. A feature is implemented when code exists and a gate is verified only when the corresponding test has completed successfully. The status of workflow runs is authoritative.

| Phase | Item | Implementation / acceptance gate |
|---|---|---|
| 0 | Architecture and license | MIT, README and ARCHITECTURE.md |
| 0 | Rust workspace | Single library + binary package; modular source rather than 13 mostly empty crates |
| 0 | Data model and contracts | Typed Rust records, migrations, CLI/JSON-RPC/MCP, SDKs |
| 0 | CI and baseline tests | Strict locked tests and Clippy across Linux, Windows, macOS |
| 1 | SQLite and migrations | schema.sql and v2-v5; migration regression |
| 1 | CRUD, scope checks, FTS5 | Engine methods and tests/core.rs, security.rs |
| 1 | CLI and JSON-RPC | src/main.rs, SDK smoke and malformed-request tests |
| 1 | Crash and deletion tests | tests/crash_protocol.py, deletion/derivation tests |
| 2 | Pi TypeScript adapter | adapters/pi/uam.ts |
| 2 | Session lifecycle | Opt-in start, note/tool capture, close; pinned native lifecycle passed; real host compaction remains open |
| 2 | Authorized keyword injection | Scoped context hook; real Pi MCP discovery and mock context test |
| 2 | Durable event ingestion | SDK and observe API, opt-in capture |
| 3 | Embedding abstraction | CommandProvider, CachedProvider |
| 3 | Local backend | Offline ONNX and sentence-transformers; real-model evaluation workflow |
| 3 | Vector indexing and RRF | Exact bounded scan, Float32, Int8, weighted rank |
| 3 | Retrieval benchmarks | evaluate, evaluate_full, evaluate_semantic |
| 4 | Deterministic extraction | Explicit authorized events |
| 4 | Optional model extraction | CommandExtractor, queued review |
| 4 | Evidence validation | Scoped events and exact quotes; independent semantic entailment remains open |
| 4 | Duplicate and conflict resolution | Hash, lexical/semantic suggestions, explicit keyed facts and authority; never merge contradictions automatically |
| 5 | Budgeting | Byte Counter and optional exact model tokenizer adapter |
| 5 | Compaction | Reviewed summaries, recent events and tracked unresolved tasks; full host compaction hook remains open |
| 5 | Stable prefixes | Deterministic pinned section; provider cache experiment remains open |
| 5 | Token efficiency benchmark | Token counter and bounded context; controlled full-agent token savings remains open |
| 6 | Durable jobs | Queue, leases, bounded retries, idempotency, cancellation |
| 6 | Episodic consolidation | Source-linked evidence bundle; model synthesis remains review/manual |
| 6 | Retention and archival | TTL, protected records, utility candidates and archive/restore |
| 6 | Procedural learning | Verified outcome events and reviewed extraction |
| 7 | MCP | Official SDK protocol smoke, read-only connection |
| 7 | OpenCode and Hermes | OpenCode config and runtime API smoke, Hermes MCP and native provider contract |
| 7 | ZeroClaw and Oh My Pi | ZeroClaw real MCP round trip with deterministic model fixture and Oh My Pi ACP catalog passed; full live-model tasks remain open |
| 7 | Compatibility matrix | COMPATIBILITY.md; version-pinned checks |
| 8 | Relationships | Bounded one-hop graph expansion |
| 8 | Reranking | Configurable lexical rerank and metadata; learned cross-encoder remains optional future work |
| 8 | Reflection and feedback | Evidence retrieval, usefulness recording; model-generated reflection needs review |
| 8 | Adaptive routing | Minimal, balanced, advanced and adaptive modes; calibrated cost-quality study remains open |
| 9 | Security and fuzz | Scope, read-only, malformed input, concurrent writes, crash tests; comprehensive fuzz/audit remains open |
| 9 | Controlled comparative evaluation | Synthetic ablation, real ONNX fixture and 20-question LongMemEval evaluation passed; five-agent controlled task comparison remains open |
| 9 | Signed cross-platform binaries | CI checksum and signed build-provenance gate; published artifact verification required |
| 9 | Documentation and migration | Beginner tutorial, developer guide, and advanced/security/evaluation/integration guides; production upgrade/restore validation required |

## Trust boundary and non-goals

Local scope selection is a trusted-host operation, not multi-tenant authentication. Use separate private databases and OS permissions for mutually untrusted owners. Model executables are trusted local programs, not sandboxed code. No claim of general production certification, error-free software, or measured superiority over another agent is made.

## Release requirements

Keep experimental prereleases independently usable. Publish a stable v1.0 only once every open acceptance gate has corresponding passing evidence, and retain the actual benchmark and integration reports. Do not turn proposed targets into measured results.
