# Unified Agent Memory (UAM)

Persistent local memory for AI agents, written in Rust.

[![CI](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml/badge.svg)](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Releases](https://github.com/Akunsayaini/unified-agent-memory/releases) · [Issues](https://github.com/Akunsayaini/unified-agent-memory/issues) · [Changelog](CHANGELOG.md)

## Quick start

Download a binary from [Releases](https://github.com/Akunsayaini/unified-agent-memory/releases), verify its checksum and add it to PATH. Or build with Rust and a native C compiler:

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo install --path . --locked
```

In a private practice directory:

```sh
uam --db demo.db --scope demo init
uam --db demo.db --scope demo remember "Run tests before committing." --kind procedural --source user:demo
uam --db demo.db --scope demo recall "tests"
```

Commands return JSON. Basic search works offline without a model or API key.

## Start here

| **I want to…** | **Guide** |
|---|---|
| Install and use UAM for the first time | [Beginner tutorial](docs/01-TUTORIAL.md) |
| Connect Pi, OpenCode, Hermes, ZeroClaw or Oh My Pi | [Agent setup](docs/02-INTEGRATION.md) |
| Enable semantic search | [Embeddings](docs/03-EMBEDDINGS.md) |
| Learn advanced memory workflows | [Advanced usage](docs/01-TUTORIAL.md#advanced-usage) |
| Build, test or contribute | [Developer guide](docs/04-DEVELOPMENT.md) |
| Understand data privacy | [Security](SECURITY.md) |
| Check actual progress and results | [Roadmap](https://github.com/Akunsayaini/unified-agent-memory/issues/1) · [Evaluation](docs/05-EVALUATION.md) |

## Features

- SQLite, FTS5/BM25, optional cosine vector search, hybrid ranking and Int8 vectors.
- Scoped records, versioned corrections, evidence, expiry, pinning and backup.
- Session capture, review-first learning, tasks and bounded context packing.
- CLI, Rust API, Python/TypeScript SDKs and local MCP tools.

## Development

```sh
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --release --example evaluate_full -- 1000
```

See [development](docs/04-DEVELOPMENT.md) and [contributing](CONTRIBUTING.md).

## Status

v0.5.1 is experimental. Cross-platform builds, pinned agent probes and small real-model retrieval evaluations passed. See [compatibility](docs/02-INTEGRATION.md#compatibility) and [results](docs/05-EVALUATION.md). Stable v1.0 remains [open](https://github.com/Akunsayaini/unified-agent-memory/issues/1).

Scopes are query filters, not authentication. Use private databases and read-only MCP by default.

MIT — [LICENSE](LICENSE).
