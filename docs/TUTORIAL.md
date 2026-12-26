# UAM tutorial: from your first memory to an AI agent

[Home](../README.md) · [Agent setup](INTEGRATION.md) · [Developer guide](DEVELOPMENT.md)

## 1. What is UAM?

Unified Agent Memory is a local database and search engine for AI agents. It saves selected facts, retrieves relevant ones, and supplies a limited amount of context to an agent. It is not an LLM, and it does not automatically replace an agent's built-in memory.

```text
Your instruction → UAM stores a record → SQLite database
                                              |
A later question → search → relevant records ──┘
                           → agent reads selected context
```

Three words to know:

| Word | Meaning |
|---|---|
| Memory | One stored fact, preference, decision or task |
| Scope | A label separating one project's records from another |
| MCP | A standard way for an AI agent to call memory tools |

UAM works without an embedding model or internet access. Optional semantic search needs a separate trusted local model. A connected agent may transmit recalled data to its own model provider.

## 2. Install

**Option A — prebuilt executable:** open the [releases page](https://github.com/Akunsayaini/unified-agent-memory/releases), select the desired version explicitly (experimental releases may not appear as the default latest release), download the matching executable and its SHA256SUMS.txt, and compare the file hash.

| Platform | Typical release asset |
|---|---|
| Windows x64 | uam-windows-x86_64.exe |
| Linux x64 | uam-linux-x86_64 |
| macOS ARM64 | uam-macos-arm64 |

On Windows, run the following in PowerShell from the download directory:

```powershell
Get-FileHash .\uam-windows-x86_64.exe -Algorithm SHA256
.\uam-windows-x86_64.exe --help
```

On Linux, run:

```sh
sha256sum uam-linux-x86_64
chmod +x uam-linux-x86_64
./uam-linux-x86_64 --help
```

On macOS, use `shasum -a 256 uam-macos-arm64`, compare the checksum, then mark the executable runnable. Do not bypass operating-system warnings for untrusted downloads. Where signed GitHub build provenance is available, verify the binary using GitHub CLI: `gh attestation verify FILE --repo Akunsayaini/unified-agent-memory`.

Rename the executable to uam (uam.exe on Windows), or use its full path. For the rest of this guide, assume uam is on PATH. On PowerShell, use `.\uam.exe` instead of `uam` if the executable is in the current folder.

**Option B — source:** install Rust and the platform's native C compiler/linker, then:

```sh
git clone https://github.com/Akunsayaini/unified-agent-memory.git
cd unified-agent-memory
cargo install --path . --locked
uam --help
```

Source builds follow the checked-out commit, not necessarily the newest published binary.

## 3. Your first memory

Make a new, private, empty practice directory and open your terminal there. All examples below use tutorial.db and the demo scope. Do not use your real database. Numeric IDs in the walkthrough assume this fresh database; use returned IDs when adapting the commands.

<!-- tutorial-smoke:start -->
Initialize your database and inspect it.

```sh
uam --db tutorial.db --scope demo init
uam --db tutorial.db --scope demo doctor
```

Save a project rule, then search for it.

```sh
uam --db tutorial.db --scope demo remember "Run tests before committing." --kind procedural --source user:tutorial
uam --db tutorial.db --scope demo recall "tests"
```

The first command returns a JSON memory with id 1 and version 1. Recall returns a list of hits, with the memory inside each hit. A different scope cannot find that rule:

```sh
uam --db tutorial.db --scope another-project recall "tests"
```

Expected: an empty JSON array. Scopes are application-level filters, not authentication; mutually untrusted users need separate private databases.

Correct your original rule, pin it and request a bounded context.

```sh
uam --db tutorial.db --scope demo update 1 1 "Run all tests before committing." --source user:correction
uam --db tutorial.db --scope demo pin 1
uam --db tutorial.db --scope demo context "tests" --budget 4096
```

The correction increments the version; a stale version is rejected. A pinned memory is prioritized in the context payload. The budget is in UTF-8 bytes, not model tokens.

Create a session and explicitly record a user instruction.

```sh
uam --db tutorial.db --scope demo session-start "Tutorial session"
uam --db tutorial.db --scope demo observe 1 user_instruction "Keep examples simple." --source user:tutorial --learn-kind user
uam --db tutorial.db --scope demo session-context 1
uam --db tutorial.db --scope demo session-close 1
uam --db tutorial.db --scope demo recall "examples"
```

This demonstrates explicit learning. Unverified notes require review; no private transcript is imported automatically.

Make a backup, then delete the original rule.

```sh
uam --db tutorial.db --scope demo backup tutorial-backup.db
uam --db tutorial.db --scope demo forget 1
uam --db tutorial.db --scope demo recall "committing"
uam --db tutorial-backup.db --scope demo recall "committing"
```

Expected: the original no longer returns the rule; the backup still does. Protect or remove old backups separately. The backup includes all scopes, not just demo.
<!-- tutorial-smoke:end -->

## 4. Connect an AI agent

Start with read-only access. First initialize your private database and store an authorized practice fact using the CLI above. Replace the paths and scope in the corresponding configuration example.

| Agent | Start here |
|---|---|
| Pi | [MCP example](../adapters/pi/mcp.example.json) |
| OpenCode V1 | [V1 example](../adapters/opencode/opencode.v1.example.json) |
| OpenCode V2 | [V2 example](../adapters/opencode/opencode.v2.example.json), [runtime registration](../adapters/opencode/README.md) |
| Hermes | [MCP example](../adapters/hermes/config.example.yaml), [optional native provider](../adapters/hermes/uam/README.md) |
| ZeroClaw | [MCP bundle example](../adapters/zeroclaw/config.example.toml) |
| Oh My Pi | [MCP example](../adapters/oh-my-pi/mcp.example.json) |

Merge the snippet into the agent's own configuration; do not overwrite unrelated settings. Restart or reconnect the agent. Ask: "Use the UAM memory recall tool to find our rule about committing." Check that it calls UAM and not just its own built-in memory.

The read-only server exposes recall, get and context. To enable writes, explicitly remove --read-only only for a trusted agent and authorize particular write operations. Native automatic capture is separate and opt-in. See [agent setup](INTEGRATION.md) and the [verified compatibility matrix](COMPATIBILITY.md).

## 5. Choose a search mode

| Mode | How it behaves |
|---|---|
| Minimal | Keyword search; no vectors |
| Balanced | Use hybrid search when a provider and matching vectors are available |
| Adaptive (default) | Skip embedding when the keyword result count is sufficient |
| Advanced | Weighted ranking and optional relationship expansion |

Without an embedding provider, default recall remains keyword-based. For optional offline semantic search, follow [the embedding guide](EMBEDDINGS.md). Embedding models are not bundled. For tasks, reviewed summaries, exact tokenizer integration, and extraction jobs, see [advanced workflows](ADVANCED.md).

## 6. Troubleshooting

| Symptom | What to check |
|---|---|
| Command not found | Use the full executable path or add its directory to PATH |
| Empty search | Verify database, scope, spelling and whether the record is active |
| Read-only connection fails | Initialize or migrate the database with the writable CLI first |
| Permission denied | Check private directory permissions and agent tool approval |
| OpenCode V2 lists no MCP servers | Try its documented runtime registration helper |
| Embedding search returns keyword hits | Check model ID, indexed vectors, provider configuration and fallback reason |
| Memory was deleted but is still visible | Check agent-native memory, caches, backups and prior conversation context |

Keep secrets out of the database. For more information, see [security](SECURITY.md), [lifecycle](LIFECYCLE.md) and [development](DEVELOPMENT.md).
