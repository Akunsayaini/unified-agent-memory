# Architecture

[Documentation](README.md) · [Project home](../README.md)

## Design boundaries

The executable and library operate on a local SQLite database. The trusted host chooses a database file and one scope when opening an Engine. A scope is not an identity or permission system. There is no network listener, model downloader, or background worker.

## Storage

- SQLite WAL, FULL synchronous mode, foreign keys, bounded SQLite page cache.
- Schema version 5; migrations are serialized in an immediate transaction.
- Memories have stable local integer ids, kind, content, source, hash, creation timestamp, version, optional expiration and pin flag.
- Exact deduplication uses trimmed content SHA-256 within a scope and kind. Multiple source labels are recorded in evidence.
- FTS5 external-content table is synchronized by triggers.
- Vectors are little-endian float32 blobs keyed by memory id and model identifier. Vector writes check the record version. Updates invalidate vectors and replace evidence; previous content and primary source are preserved in revision history.
- Deletion cascades to vectors and evidence and updates FTS. WAL, FTS segment storage, filesystem copies and backups can retain previous bytes; logical deletion is not guaranteed physical erasure.
- Expired records are excluded from search; prune deletes expired unpinned records. Direct get can inspect expired records. An exact duplicate retains the original expiry, pin and content; use a new record after pruning an expired duplicate.
- Backup uses SQLite's backup mechanism; it includes all scopes.

## Retrieval

1. Validate scope, kind, request bounds and supplied vector.
2. Escape lexical terms and query FTS5 with a scope/kind/expiry filter.
3. If a vector is supplied, scan matching vectors, calculate exact cosine similarity and sort deterministically. The model identifier and dimensions must match; callers are responsible for consistent embedding preprocessing.
4. Combine up to 50 results per channel using unweighted reciprocal rank fusion with k=60. A blank query without a vector lists recent records, pinned first.
5. Sort by fused score and id; pack up to the requested number of records under a serialized-record byte budget.

RRF scores are ranking signals, not probabilities. FTS corpus statistics may include other scopes; use distinct files when even indirect cross-scope influence is unacceptable. Search is not a transactionally frozen snapshot across concurrent edits. There is no relevance threshold, ANN index, confidence-based ranking, or learned ranking yet. Optional provider-assisted retrieval starts with lexical results and invokes a configured provider only when requested or when results are sparse. A bounded LRU wrapper is available for long-lived Rust callers; CLI processes do not retain it.

## Core API

Engine::open, remember, get, evidence, update, forget, pin, prune, count, set_vector, recall, backup.

The CLI wraps the library. The line-oriented JSON-RPC server exposes memory.remember, memory.recall, memory.get, memory.stats, memory.revisions, memory.session_start, memory.observe and memory.session_context. MCP stdio exposes memory_remember, memory_recall, memory_get, memory_context and supports a limited 2024-11-05 through 2025-11-25 legacy handshake. This is not a complete MCP implementation: no streaming HTTP, resources, prompts, notifications beyond ignored notifications, batch requests, or client-specific compatibility guarantee.

## Extension path

Keep the storage and retrieval interfaces stable before adding model-dependent features. The lifecycle implementation adds explicit event learning, linked consolidation, revisions, relations, feedback, a durable prune queue, reviewable event-linked proposals, scoped snapshot transfer and bounded context packing. Embedding providers and a pluggable context counter exist. Optional extraction and consolidation workers, task-safe compaction, configurable ranking and command tokenizer integration are implemented; model-driven semantic synthesis and complete real-client tests remain future work. Each added component must have a deterministic failure path and tests.

The advanced module adds fact keys, conflict records, metadata, archive/restore, tasks, summaries and configurable retrieval. Maintenance uses durable, scoped work jobs and reviewed proposals. The config module validates TOML and owns a bounded provider cache. Int8 vector encoding is inferred from blob length; the model id and dimensions must still match.
