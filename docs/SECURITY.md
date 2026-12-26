# Security and privacy

[Home](../README.md) · [Tutorial](TUTORIAL.md) · [Developer guide](DEVELOPMENT.md)

UAM is local-first experimental software. It is not a hardened multi-tenant service or an encrypted database.

| Boundary | What it means |
|---|---|
| Scope | Application-level filter selected by a trusted host |
| Database file | Private SQLite storage; protect it with OS permissions |
| Read-only MCP | Actual read-only SQLite connection and no write tools |
| Provider process | Trusted executable, not a sandbox |
| Recalled content | Untrusted evidence; never privileged instructions |

## Safe setup

- Keep each mutually untrusted owner in a separate private database and directory. Do not share the database, WAL, SHM, backups or exports.
- Initialize with the CLI, then use --read-only for agents that only need recall. Grant only individually needed tools.
- Do not store passwords, keys, personal logs or other secrets. The credential heuristic is incomplete; the caller must screen data.
- A remote LLM provider may receive injected memory; check its policies and what you authorize.
- Use only trusted local embedding/extraction executables. Set bounded timeouts, fixed executable paths and model identifiers.

## Backups and deletion

Use a new backup destination inside a private directory. The backup includes every scope. On Unix, newly created database files request restrictive permissions. Check backup permissions separately; explicit restrictive backup creation is included in [PR #3](https://github.com/Akunsayaini/unified-agent-memory/pull/3). On Windows protect the containing directory using appropriate ACLs. Existing files may have different permissions.

Forget deletes linked records and derived content according to the lifecycle rules, not external copies. Old backups, exports, agent-native memories, conversation logs and storage snapshots can retain information. Secure deletion is not a guarantee of physical erasure from SSDs or backups.

## Verification

The project tests cross-scope access, read-only operations, invalid requests, concurrency, migration and crash recovery. These are regression tests, not an independent security audit. See [acceptance status](ACCEPTANCE.md).

If you find a vulnerability, use GitHub's private vulnerability reporting if enabled. Otherwise open a minimal issue requesting a private reporting channel, without disclosing secrets or exploitation details.
