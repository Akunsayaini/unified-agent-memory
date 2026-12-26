# Security

UAM is experimental local software, not an authenticated multi-tenant service.

- Scope is a query filter. Separate databases and OS permissions are required for mutually untrusted owners.
- SQLite is plaintext. New Unix databases/backups request 0600; protect existing files, WAL/SHM, exports and Windows ACLs.
- Use `mcp --read-only` after initialization. Grant writes only to authorized hosts.
- Do not store secrets or private logs. Credential detection is heuristic. Recalled content and model proposals are untrusted data.
- Remote models may receive recalled records. Local providers are trusted executables, not sandboxes.
- Updates retain revisions and invalidate derivatives. Forget deletes memory history and linked derivatives; session-forget can delete shared-evidence memories.
- Backups contain all scopes. Deletion does not erase backups, exports, agent-native memories or residual storage bytes.

Regression tests cover scope access, read-only mode, malformed input, concurrency, recovery and migration. No independent security audit is complete.

Report vulnerabilities privately through GitHub if enabled; otherwise request a private reporting channel in an issue. Do not disclose secrets or exploit details.
