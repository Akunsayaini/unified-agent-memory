# Unified Agent Memory (UAM)

A lightweight, local-first memory engine for AI agents. Save useful information across sessions, search for it later, and inject only relevant context into an agent.

**Experimental v0.5.1** · MIT license · Independent project

[![CI](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml/badge.svg)](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/ci.yml)

## Start here

| **I want to…** | **Guide** |
|---|---|
| Install and use UAM for the first time | [Beginner tutorial](docs/01-TUTORIAL.md) |
| Connect Pi, OpenCode, Hermes, ZeroClaw or Oh My Pi | [Agent setup](docs/02-INTEGRATION.md) |
| Enable semantic search | [Embeddings](docs/03-EMBEDDINGS.md) |
| Learn advanced memory workflows | [Advanced usage](docs/04-ADVANCED.md) |
| Build, test or contribute | [Developer guide](docs/08-DEVELOPMENT.md) |
| Understand data privacy | [Security](docs/07-SECURITY.md) |
| Check actual progress and results | [Roadmap](docs/12-ROADMAP.md) · [Evaluation](docs/11-EVALUATION.md) |

[Browse all documentation](docs/)

## What UAM does

- **Remember:** store facts, preferences, project decisions, procedures and tasks in SQLite.
- **Recall:** use keyword search or optional semantic search to find relevant records.
- **Learn:** record authorized events, review proposed facts and correct outdated information.
- **Manage context:** use bounded memory, task-preserving compaction and pinned facts.
- **Connect:** use the CLI, Rust library, Python/TypeScript SDKs or MCP with supported agents.

No embedding model, API key or internet connection is required for basic memory operations.

## Quick start

Download an experimental binary from [Releases](https://github.com/Akunsayaini/unified-agent-memory/releases), verify its SHA-256 checksum, and put it on PATH. Or install from source (requires Rust, Cargo and a native C compiler/linker):

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo install --path . --locked
uam --help
```

Open a new private practice directory and try:

```sh
uam --db demo.db --scope demo init
uam --db demo.db --scope demo remember "Run tests before committing." --kind procedural --source user:demo
uam --db demo.db --scope demo recall "tests"
```

The output is JSON. A stored memory has an ID and version. See the [beginner tutorial](docs/01-TUTORIAL.md) for corrections, sessions, backups and deletion.

## Connect an agent

Initialize a private database first. Configure a local MCP server with the executable path and these arguments:

```json
["--db", "/absolute/private/memory.db", "--scope", "my-project", "mcp", "--read-only"]
```

Use [agent setup](docs/02-INTEGRATION.md) for copyable Pi, OpenCode, Hermes, ZeroClaw and Oh My Pi configurations. Read-only is the recommended starting point. Native automatic capture is optional, not enabled by default.

## How it works

```text
Agent / CLI / SDK / MCP
          |
     Fixed scope
          |
 Keyword + optional vectors
    Ranking and budget
          |
 SQLite + FTS5 + evidence
```

| Memory type | Example |
|---|---|
| Working | Current task |
| Episodic | Previous failed build |
| Semantic | Verified fact |
| Procedural | Reusable workflow |
| User | Explicit preference |
| Project | Repository decision |
| Prospective | Unfinished task |
| Relational | Relationship between records |

Search modes: **minimal** (keyword), **balanced** (optional hybrid), **adaptive** (default, conditional embeddings), and **advanced** (weighted ranking and optional graph expansion). See [embeddings](docs/03-EMBEDDINGS.md) and [architecture](docs/09-ARCHITECTURE.md).

## Development and verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo run --locked --release --example evaluate_full -- 1000
```

Cross-platform CI and separate pinned integration tests have passed on previous commits. Real ONNX and a 20-question LongMemEval subset were evaluated. These are limited tests, not evidence of superiority over other memory systems.

See [developer guide](docs/08-DEVELOPMENT.md), [compatibility](docs/10-COMPATIBILITY.md), [evaluation](docs/11-EVALUATION.md) and [acceptance checklist](docs/13-ACCEPTANCE.md) for exact coverage and remaining work. Stable v1.0 is not complete.

## Privacy

UAM is intended for trusted local processes. A scope is a search filter, not authentication. SQLite is not encrypted by default. Use separate private databases for mutually untrusted owners. Backups include all scopes; deleting a record does not delete existing backups. Recalled text is untrusted data.

See [security](docs/07-SECURITY.md).

## License and inspiration

MIT — [LICENSE](LICENSE). Inspired by Pi, ZeroClaw, Hermes Agent, Oh My Pi and OpenCode. Test-only upstream Hermes interface files retain their own license. UAM is not an official component of any of these agents.

[Contribute](CONTRIBUTING.md) · [Issues](https://github.com/Akunsayaini/unified-agent-memory/issues) · [Changelog](CHANGELOG.md)
