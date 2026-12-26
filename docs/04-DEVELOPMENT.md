# Development

## Build

Git, Rust (pinned in [rust-toolchain.toml](../rust-toolchain.toml)), Cargo and a native C compiler/linker. Python 3.12 and Node 22 are used in additional CI tests.

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo build --locked --release
cargo install --path . --locked
```

Binary: target/release/uam (uam.exe on Windows).

## Source layout

| Path | Responsibility |
|---|---|
| [src/lib.rs](../src/lib.rs), [schema.sql](../src/schema.sql), schema_v2–v5 | SQLite, migrations, CRUD, FTS5, vectors |
| [src/main.rs](../src/main.rs) | CLI, JSON-RPC, MCP |
| [src/config.rs](../src/config.rs), [src/embedding.rs](../src/embedding.rs) | Runtime modes, providers, cache |
| [src/context.rs](../src/context.rs) | Budgets, tokenizer, compaction |
| [src/lifecycle.rs](../src/lifecycle.rs), [src/proposals.rs](../src/proposals.rs) | Sessions, evidence, review |
| [src/advanced.rs](../src/advanced.rs), [src/maintenance.rs](../src/maintenance.rs) | Facts, ranking, tasks, retention, jobs |
| [adapters](../adapters), [sdk](../sdk), [providers](../providers) | Host integration |
| [tests](../tests), [examples](../examples) | Regression tests, benchmarks |

SQLite WAL, FULL synchronous, foreign keys and immediate write transactions. Schema v5; migrations are serialized. SHA-256 of trimmed content deduplicates within scope/kind. FTS5 triggers maintain the index. Revisions retain old content; updates invalidate vectors and derived summaries.

Retrieval uses read snapshots. Configured context packing revalidates candidate IDs and versions. FTS statistics can include other scopes; use separate databases for strict isolation.

## API

Rust: `uam::Engine`, `uam::embedding::EmbeddingProvider`, `uam::context::Counter`. CLI and stdio servers share the engine.

Python (add sdk/python to PYTHONPATH):

```python
from uam import UamClient
with UamClient("memory.db", "project", binary="uam") as client:
    print(client.call("memory.recall", {"query": "testing"}))
```

Node:

```js
import { UamClient } from "./sdk/typescript/client.mjs";
const client = new UamClient({ db: "memory.db", scope: "project" });
try { console.log(await client.call("memory.recall", { query: "testing" })); }
finally { client.close(); }
```

SDKs use a persistent local `uam serve` process with newline-delimited JSON-RPC and fixed scope.

## Tests

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
python tests/tutorial_smoke.py target/release/uam
python tests/protocol_robustness.py target/release/uam
python scripts/check_docs.py
```

Use uam.exe on Windows. [CI](https://github.com/Akunsayaini/unified-agent-memory/actions) covers migrations, backups, crash recovery, SDKs, providers and pinned agent probes. See [evaluation](05-EVALUATION.md) for benchmarks.

## Release

Keep migrations append-only; validate scope, bounds, version and provenance; add regression tests. Update Cargo.toml and Cargo.lock together for a release. Main CI builds, checksums, attests and publishes experimental tags. Verify assets and migration before promoting a stable release. Remaining tasks: [Issue #1](https://github.com/Akunsayaini/unified-agent-memory/issues/1).
