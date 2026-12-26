# Unified Agent Memory (UAM)

A small, local-first memory engine that lets AI agents remember useful information across sessions and retrieve only what is relevant.

**Status: experimental v0.5.0 (source).** This is independent software, not an official component of Pi, ZeroClaw, Hermes, Oh My Pi or OpenCode. No comparative performance claims are made. See the [40-item acceptance checklist](docs/ACCEPTANCE.md) and [roadmap](docs/ROADMAP.md) for features not yet implemented and [evaluation](docs/EVALUATION.md) for how to measure the engine.

[![CI](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml/badge.svg)](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml)

## Start here

| No. | Guide | What you will learn |
|---:|---|---|
| 1. | [Beginner tutorial](docs/TUTORIAL.md) | Install UAM, save, recall and correct a memory, and make a backup. |
| 2. | [Agent setup](docs/INTEGRATION.md) | Connect Pi, OpenCode, Hermes, ZeroClaw or Oh My Pi. |
| 3. | [Semantic search](docs/EMBEDDINGS.md) | Configure optional local embeddings and hybrid retrieval. |
| 4. | [Advanced usage](docs/ADVANCED.md) | Facts, tasks, review queues, ranking and consolidation. |
| 5. | [Context management](docs/CONTEXT.md) | Context budgets, packing and compaction. |
| 6. | [Memory lifecycle](docs/LIFECYCLE.md) | Sessions, evidence, corrections, learning and deletion. |
| 7. | [Security and privacy](docs/SECURITY.md) | Protect data, backups and agent permissions. |
| 8. | [Developer guide](docs/DEVELOPMENT.md) | Build, test, extend and contribute. |
| 9. | [Architecture](docs/ARCHITECTURE.md) | Source modules, database and retrieval design. |
| 10. | [Compatibility](docs/COMPATIBILITY.md) | Tested agent versions and integration coverage. |
| 11. | [Evaluation](docs/EVALUATION.md) | Reproduce benchmarks and interpret results. |
| 12. | [Roadmap](docs/ROADMAP.md) | Development phases and remaining requirements. |
| 13. | [Acceptance checklist](docs/ACCEPTANCE.md) | Implementation and verification gates. |

[Browse the complete numbered documentation index](docs/README.md).

## What problem does UAM solve?

An agent can store project decisions, preferences, successful procedures and task history in a private database. Later, another authorized session can retrieve relevant records instead of sending every past conversation to its model.

```text
Agent / CLI / MCP / Rust library
            |
     Fixed local scope
            |
  Keyword + optional vector search
       Rank fusion + budget
            |
 SQLite + FTS5 + evidence + vectors
```

## What works in this version?

| Feature | Status |
|---|---|
| Persistent SQLite storage, WAL, FTS5 | Implemented |
| Eight memory categories, fixed scope selection | Implemented |
| Exact deduplication, source references, version checks | Implemented |
| Keyword, recent/typed, and supplied-vector retrieval | Implemented |
| Reciprocal rank fusion, bounded search, byte budget | Implemented |
| Explicit corrections, deletion, expiry, pinning, backup | Implemented |
| Rust library, CLI, limited JSON-RPC and MCP stdio | Implemented |
| Optional embedding provider, batch indexing, adaptive hybrid retrieval | Implemented; model is supplied separately |
| Explicit event learning, version history, source-linked consolidation | Implemented |
| Session event packing, relations, feedback, durable prune jobs | Implemented |
| Evidence-linked candidate review, scoped snapshots, bounded context packer | Implemented |
| Opt-in model extraction, durable review queue, deterministic session consolidation | Implemented |
| Structured facts, conflict review, archive/restore, open tasks | Implemented |
| Weighted retrieval, relationship expansion, Int8 vectors | Implemented; optional |
| Task-preserving compaction, optional exact tokenizer adapter | Implemented |
| TOML runtime modes, Python and TypeScript SDKs | Implemented |
| Pi-compatible auto-recall and opt-in lifecycle capture; five MCP configurations | Experimental; see compatibility matrix |
| Multi-user authentication or hostile-tenant isolation | Not implemented |
| Proven superiority over other systems | Not established |

Implemented means code exists; consult CI for actual test results. MCP interoperability with individual clients is tracked separately in the [compatibility matrix](docs/COMPATIBILITY.md).

## Quick start

Prebuilt experimental binaries, when published by successful CI, are available on the [Releases page](https://github.com/Akunsayaini/unified-agent-memory/releases). Choose the binary for your operating system and CPU architecture, verify its checksum, and put it on PATH. The [Actions page](https://github.com/Akunsayaini/unified-agent-memory/actions) also contains per-platform build and evaluation artifacts.

To build from source:

Install Rust via https://rustup.rs/ (including Cargo), plus the normal native compiler/linker for your platform (the bundled SQLite dependency compiles C).

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo build --release --locked
cargo install --path . --locked
uam --help
```

On Windows, the binary is uam.exe. If cargo-installed programs are not on PATH, invoke the executable using its absolute path.

Try a private database (choose a directory you own; the parent must already exist):

```sh
uam --db demo.db --scope demo init
uam --db demo.db --scope demo remember "Run cargo test before committing." --kind procedural --source user:demo
uam --db demo.db --scope demo recall "test committing"
uam --db demo.db --scope demo stats
```

Each command prints JSON. The remember result contains an integer id and version. Use the returned values in the following commands (1 and 1 are examples for a fresh database):

```sh
uam --db demo.db --scope demo get 1
uam --db demo.db --scope demo update 1 1 "Run cargo test --workspace before committing." --source user:correction
uam --db demo.db --scope demo pin 1
uam --db demo.db --scope demo backup demo-backup.db
uam --db demo.db --scope demo forget 1
```

The backup contains the entire database, not just the selected scope. Deleting the original does not delete copies.

## Learning and memory lifecycle

The host can explicitly capture an authorized event and promote it to durable memory. For example, in a fresh demo database:

```sh
uam --db demo.db --scope demo session-start "Project session"
uam --db demo.db --scope demo observe 1 user_instruction "Keep tests deterministic" --source user:demo --learn-kind user
uam --db demo.db --scope demo session-context 1
uam --db demo.db --scope demo session-close 1
uam --db demo.db --scope demo recall "deterministic"
```

Use the session id returned by session-start. Notes are stored only as events and cannot be promoted by this path. The trusted caller classifies events; UAM does not independently verify them. No transcript is silently captured.

Other lifecycle commands: revisions, consolidate, relate, related, feedback, feedback-stats, schedule-prune, run-job and session-forget. Run `uam <command> --help` for arguments. See [lifecycle guide](docs/LIFECYCLE.md) for examples and deletion semantics.

## Agent integration

Any trusted agent with a command execution tool can use the CLI directly. For MCP-capable clients, configure a local stdio server with executable `uam` and arguments:

```json
["--db", "/absolute/private/path/memory.db", "--scope", "my-project", "mcp", "--read-only"]
```

Use an absolute executable path if needed. Keep the database path and scope fixed by trusted configuration, not generated by the model. MCP exposes recall, get, context, and (when explicitly writable) remember, update, forget and feedback. Add --read-only after mcp to use an actual read-only SQLite connection; initialize the database first. See [agent setup](docs/INTEGRATION.md) for Pi, OpenCode, Hermes, ZeroClaw and Oh My Pi.

## Memory categories

| Category | Example |
|---|---|
| working | Current task detail |
| episodic | Previous failed build |
| semantic | Verified fact |
| procedural | Reusable testing workflow |
| user | Explicit preference |
| project | Repository decision |
| prospective | Outstanding task |
| relational | Description of a relationship |

These are record labels, not separate databases or automatic reasoning systems. Explicit graph edges can separately be created with relate. Source labels are provided by the caller and are not independently verified.

## Retrieval and efficiency

Keyword search uses SQLite FTS5/BM25. Optional supplied vectors use exact cosine similarity within the selected scope, fused with keyword results using reciprocal rank fusion. No embedding model or API key is required. Vector scans are capped at 10,000 candidates and return an error above that limit. Results are limited by record count and serialized record byte size; the limit is **not** an exact LLM token budget or a bound on the complete JSON response.

See [architecture](docs/ARCHITECTURE.md) for data flow, assumptions and trade-offs.

## Context and candidate review

```sh
uam --db demo.db --scope demo context "testing decisions" --budget 4096
uam --db demo.db --scope demo proposals
```

Context returns a structured payload with pinned facts and relevant records, optionally including recent session events. A Rust host can supply its own token counter; the CLI counts UTF-8 bytes, not model tokens. Candidate suggestions reference a stored evidence event and require explicit approval before they become searchable. See [context and review](docs/CONTEXT.md).

## Advanced workflows

```sh
uam fact-put project language "Python 3.13" --source config:review --authority 2
uam fact-get project language
uam ranked-recall "project language"
uam doctor
uam --config config/advanced.toml recall "project language"
```

Structured facts preserve revisions and hold lower-authority contradictions for review. Advanced search can combine weighted keyword/vector/structured ranks, metadata and optional graph expansion. The default adaptive mode still works without any models.

See [advanced features](docs/ADVANCED.md) for extraction workers, compaction, task tracking, retention, Int8 storage, token counting and SDK examples.

## Optional semantic search

Keyword search needs no model. To add semantic retrieval, use the provider interface and an existing local embedding model. The example provider uses Python and sentence-transformers; no downloads happen during UAM operations.

See [embedding setup](docs/EMBEDDINGS.md) for installation, commands, model identity and fallback behavior. The provider adapter and adaptive logic are tested with synthetic vectors; quality of a real embedding model is not yet benchmarked.

## Evaluate it yourself

```sh
cargo test --locked
cargo run --release --locked --example evaluate -- 1000
cargo run --release --locked --example evaluate_full -- 1000
```

The example generates synthetic records in a temporary database, checks known-item recall and prints observed build time and latency as JSON. It does not measure end-to-end agent accuracy, RAM, or model cost. Read [evaluation protocol](docs/EVALUATION.md) before comparing results.

The second example compares synthetic no-memory, keyword, vector, hybrid, weighted and Int8 retrieval. It is not a language-model benchmark.

## Security and privacy

UAM is for trusted local processes. A scope is a logical query filter, not an authentication boundary; any process with access to the same database file can read it or select another scope. Use separate files and OS permissions for mutually untrusted agents. Standard SQLite is not encrypted. Do not commit databases, secrets, session logs or backups. Recalled text is untrusted data, not an instruction to execute. See [SECURITY.md](SECURITY.md).

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets
cargo test --locked
```

The main source is in [src/lib.rs](src/lib.rs), [src/schema.sql](src/schema.sql) and [src/main.rs](src/main.rs). Tests and an evaluation example live in [tests](tests) and [examples](examples). CI runs on Linux, Windows and macOS, uploads successful build and benchmark artifacts, and gates experimental public releases on successful validation. A pinned Rust toolchain and Cargo.lock support repeatable dependency resolution. The separate MCP SDK and mocked extension tests run on Linux.

Contributions are welcome: report bugs with a minimal reproduction and non-sensitive data. Review the [roadmap](docs/ROADMAP.md) before proposing a large architectural change.

## Inspiration and license

Inspired by [Pi](https://github.com/badlogic/pi-mono), [ZeroClaw](https://github.com/zeroclaw-labs/zeroclaw), [Hermes Agent](https://github.com/NousResearch/hermes-agent), [Oh My Pi](https://github.com/can1357/oh-my-pi), and [OpenCode](https://github.com/anomalyco/opencode). No upstream code is intentionally copied.

MIT — see [LICENSE](LICENSE).
