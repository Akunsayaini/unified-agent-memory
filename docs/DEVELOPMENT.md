# Developer guide

[Home](../README.md) · [Tutorial](TUTORIAL.md) · [Contributing](../CONTRIBUTING.md) · [Roadmap](ROADMAP.md)

This guide explains how to work on UAM, not just how to use it.

## 1. Build from source

Install Git, Rust with Cargo (and rustfmt and Clippy), plus a native C compiler/linker. Python 3.12 and Node 22 are used by additional CI tests. Core Rust operation does not require either runtime.

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo build --locked
cargo test --locked --all-targets
cargo run -- --help
```

Use a disposable database for experiments. Build output goes under target/. The release binary is target/release/uam (uam.exe on Windows).

## 2. Where is the code?

| Path | Responsibility |
|---|---|
| src/lib.rs | Core engine, SQLite, CRUD, exact search and vector ranking |
| src/schema*.sql | Ordered database migrations |
| src/main.rs | CLI, JSON-RPC and MCP transport |
| src/config.rs | TOML and retrieval routing |
| src/embedding.rs | Provider contract, bounded cache, indexing |
| src/context.rs | Context budgets, token counter and compaction |
| src/lifecycle.rs | Sessions, events, evidence and relations |
| src/advanced.rs | Facts, tasks, ranking, archive and reflection |
| src/proposals.rs | Review-first candidate learning |
| src/maintenance.rs | Durable work and optional extraction |
| adapters/ | Agent-specific configuration and experimental hooks |
| sdk/ | Python and TypeScript clients |
| providers/ | Optional local model examples |
| tests/, examples/ | Regression tests and benchmark executables |
| .github/workflows/ | CI, integration, evaluation and publishing |

See [architecture](ARCHITECTURE.md) for details.

## 3. How a request moves through the engine

```text
CLI / SDK / MCP
       |
Validate request and fixed scope
       |
Runtime retrieval configuration
       |
SQLite FTS5 + optional vector search
       |
Rank, filter expired/archived records, enforce budget
       |
Return JSON / context payload
```

Writes validate the caller's input, execute a transaction, and maintain evidence, revisions and derived indexes. Do not acknowledge a successful write before commit. Retrieved text is data, never privileged instructions.

## 4. Make a change

Create a branch, make one focused change, and add a regression test that would fail before your fix.

```sh
git switch -c fix/my-change
cargo fmt --all
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
```

The additional executable tutorial and protocol tests are included in [PR #3](https://github.com/Akunsayaini/unified-agent-memory/pull/3). Once those files are present in your checkout, run `python tests/tutorial_smoke.py target/release/uam` to execute the tutorial's actual commands. On Windows add .exe to the binary path.

Other important checks (from repository root):

| Goal | Command |
|---|---|
| Python SDK | python tests/sdk_smoke.py target/release/uam |
| Provider configuration | python tests/command_provider.py target/release/uam |
| Crash and restore | python tests/crash_protocol.py target/release/uam |
| Protocol robustness (PR #3) | python tests/protocol_robustness.py target/release/uam |
| Documentation links (PR #3) | python scripts/check_docs.py |
| Synthetic retrieval | cargo run --locked --release --example evaluate -- 1000 |
| Comparative ablation | cargo run --locked --release --example evaluate_full -- 1000 |

The pinned real-client and ONNX workflows install their own dependencies and download test assets. See [Actions](https://github.com/Akunsayaini/unified-agent-memory/actions).

## 5. Extend a feature safely

- Add database migrations in order. Never edit an already released migration to silently reinterpret an existing database. Test both fresh and upgraded databases.
- Keep every query and relationship scoped. Scope selection is trusted host configuration; it is not user authentication.
- Validate sizes, types, versions, evidence and timeouts before allocating or writing.
- Treat model output as an untrusted proposal. Exact source quotes prove provenance, not truth or entailment.
- For semantic providers, preserve model identity and preprocessing, invalidate stale vectors and retain keyword fallback.
- For an MCP adapter, use read-only by default, test the actual wire request and check the returned result. Discovery alone does not prove execution.

## 6. Measure instead of guessing

Benchmark on labeled queries, with identical data and budgets for each retrieval strategy. Report recall@k, MRR, latency, embedding calls and the exact model and dataset revisions. Retrieval latency excludes embedding inference unless explicitly included. Never present synthetic results as real task accuracy. See [evaluation](EVALUATION.md).

## 7. Release process

A pull request must pass the checks for its exact head commit. The main-branch CI builds artifacts for three platforms and publishes a new experimental tag when its Cargo version has not already been released. Update Cargo.toml and the package entry in Cargo.lock together for a new version. The release workflow generates SHA-256 sums and GitHub build attestations.

Check the uploaded binaries, matching checksums, provenance and migration tests before declaring a release verified. Stable v1.0 additionally requires the unresolved [acceptance gates](ACCEPTANCE.md). Do not close Issue #1 simply because the core builds.

## 8. Report a problem

Open a GitHub issue with the UAM version, operating system, exact command, expected behavior, actual error and minimal reproducible fixture. Redact personal records, credentials and real database paths. Never upload a private database or complete transcript.
