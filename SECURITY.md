# Security

UAM is experimental and intended for trusted local processes. Do not deploy it as a multi-user service or use logical scopes as an authentication boundary.

Use separate databases and OS access controls for untrusted tenants. Database files and backups are plaintext unless protected externally. The executable does not detect secrets or independently validate source labels. Use mcp --read-only to disable the MCP write tool (the engine still opens the SQLite file normally). Candidate approval remains a host operation. Restrict agent write tools, and never treat retrieved text as privileged instructions.

Deleting a memory deletes revisions, vectors, evidence, relations and recursively linked derived memories; a separate source session event remains until session-forget. Session-forget conservatively deletes every memory associated with that session's events, including shared-evidence memories and derivatives. Updating a memory invalidates linked summaries but preserves old content in revision history; use forget to remove history. Deletion is logical; WAL files, SQLite FTS data, backups, exports, logs and storage snapshots may retain historical bytes. Do not rely on it for certified erasure. CLI backup includes all scopes in a database.

Report vulnerabilities privately using GitHub private vulnerability reporting if enabled; otherwise open an issue asking for a private reporting channel without including exploit details or private data. No security audit has been completed.
