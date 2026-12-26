# Usage

## Install

Download the appropriate executable and SHA256SUMS.txt from [Releases](https://github.com/Akunsayaini/unified-agent-memory/releases).

| Platform | Asset | Verify SHA-256 |
|---|---|---|
| Linux x64 | uam-linux-x86_64 | `sha256sum uam-linux-x86_64` |
| Windows x64 | uam-windows-x86_64.exe | `Get-FileHash .\uam-windows-x86_64.exe -Algorithm SHA256` |
| macOS ARM64 | uam-macos-arm64 | `shasum -a 256 uam-macos-arm64` |

Compare the checksum. On Unix, use `chmod +x FILE`. Verify build provenance with `gh attestation verify FILE --repo Akunsayaini/unified-agent-memory`. Rename to uam (uam.exe on Windows) and add to PATH, or use its full path. For source builds see [development](04-DEVELOPMENT.md#build).

## Tutorial

Run in a fresh private directory. The commands assume an empty tutorial.db with IDs starting at 1.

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

The record has ID 1 and version 1. Another scope returns no hits:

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

Updates increment the version. Pinned records have priority; the budget is in UTF-8 bytes.

Create a session and explicitly record a user instruction.

```sh
uam --db tutorial.db --scope demo session-start "Tutorial session"
uam --db tutorial.db --scope demo observe 1 user_instruction "Keep examples simple." --source user:tutorial --learn-kind user
uam --db tutorial.db --scope demo session-context 1
uam --db tutorial.db --scope demo session-close 1
uam --db tutorial.db --scope demo recall "examples"
```

Notes require review; no transcript is imported automatically.

Make a backup, then delete the original rule.

```sh
uam --db tutorial.db --scope demo backup tutorial-backup.db
uam --db tutorial.db --scope demo forget 1
uam --db tutorial.db --scope demo recall "committing"
uam --db tutorial-backup.db --scope demo recall "committing"
```

The backup retains the rule and includes all scopes.
<!-- tutorial-smoke:end -->

## Advanced usage

All commands accept --db, --scope and --config. Defaults: uam.db, default scope. Use one consistent private database and actual returned IDs. Run `uam COMMAND --help` for arguments.

### Records and facts

Kinds: working, episodic, semantic, procedural, user, project, prospective, relational. Recall excludes expired, archived and resolved-task records. `--expires-at` accepts Unix seconds.

```sh
uam recall "tests" --kind procedural --limit 5
uam get 1
uam revisions 1
uam unpin 1
uam prune
uam fact-put project language "Python 3.13" --source user:confirmed --authority 3
uam fact-get project language
uam conflicts 1
uam relate 1 2 supports
uam feedback 1 --helpful true
```

Updates require the current version and invalidate vectors and dependent summaries. Fact authority: 1 confirmed, 2 verified, 3 explicit correction. Contradictions of equal/lower authority require review unless explicitly corrected at level 3. Duplicate suggestions are not automatically merged. Use `retention`, `archive ID`, `archived`, `restore ID` for archival; preferences, open tasks, pinned and keyed facts are protected.

### Learning

```sh
uam session-start "Build review"
uam observe 1 note "Run tests before committing" --source user:note
uam propose 1 procedural "Run tests before committing"
uam proposals
uam approve 1
uam session-close 1 --queue-learning --queue-consolidation
uam work-jobs
uam run-extraction --provider /absolute/path/to/trusted-extractor
uam run-consolidation
```

The caller can explicitly promote user_instruction, verified_observation and task_outcome with --learn-kind. Notes require review. The optional extractor receives up to 32 evidence events in JSON and returns:

```json
{"candidates":[{"event_id":1,"kind":"procedural","content":"Run tests","evidence_quote":"Run tests"}]}
```

Quotes must occur verbatim in the source. Approval is required; provenance is not proof of truth. Jobs use leases, bounded retries and cancellation (`cancel-work ID`); run workers explicitly. Scheduled consolidation bundles evidence-linked episodic memories, not model synthesis. For caller-reviewed summaries use `consolidate "Summary" --sources 1 2 --source review:1`. For expiry maintenance use `schedule-prune` and `run-job`.

### Context and tasks

```sh
uam task-add "Finish tests" --session 1 --source user:task
uam summary-save 1 1 "Reviewed early decisions" --source review
uam compact 1 --budget 8192
uam tasks --session 1
uam task-resolve 1
uam context "testing" --session 1 --budget 4096
```

Use actual task IDs and summary cutoff events. Compaction keeps the reviewed summary, open tracked tasks and recent events; fails if required material cannot fit. Raw history remains. Context packs whole records, pinned first, under a serialized payload byte budget.

For model tokens, install Python tokenizers and supply the matching tokenizer.json:

```sh
uam token-context "testing" --counter python --counter-arg providers/tokenizer_json.py --counter-arg=--tokenizer --counter-arg /path/to/tokenizer.json --budget 2048
```

`token-compact` uses the same counter. Reserve prompt framing, tool and output tokens separately.

### Transfer and deletion

```sh
uam --scope project export > records.json
uam --scope new-project import records.json
uam session-forget 1
```

Export is lossy: up to 10,000 active independent records, no vectors, pins, revisions, relations or linked evidence. Import is atomic. Use backup for the whole database. Forget removes linked derivatives and history; session-forget also removes associated source events and can delete shared-evidence records.

## Troubleshooting

| Problem | Check |
|---|---|
| Empty recall | Database, scope, query, expiry, archive status |
| Read-only MCP fails | Initialize or migrate with writable CLI |
| No semantic hits | Indexed vectors, model ID, provider settings |
| Agent cannot recall | Connection, permissions and tool name |

[Agent setup](02-INTEGRATION.md) · [Embeddings](03-EMBEDDINGS.md) · [Security](../SECURITY.md)
