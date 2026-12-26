# Agent integration

Initialize the private database using the CLI. Configure a local stdio MCP server:

```json
{"command":"/absolute/uam","args":["--db","/absolute/memory.db","--scope","project","mcp","--read-only"]}
```

Merge the relevant snippet into existing agent settings; replace paths and scope.

| Agent | Configuration | Notes |
|---|---|---|
| Pi | [JSON](../adapters/pi/mcp.example.json) | [Upstream MCP docs](https://github.com/earendil-works/pi/blob/v1.12.0/packages/coding-agent/docs/mcp.md) |
| OpenCode V1 | [JSON](../adapters/opencode/opencode.v1.example.json) | Local command array |
| OpenCode V2 | [JSON](../adapters/opencode/opencode.v2.example.json) | Legacy transport; [runtime helper](../adapters/opencode/README.md) if file discovery fails |
| Hermes | [YAML](../adapters/hermes/config.example.yaml) | [Optional native provider](../adapters/hermes/uam/README.md) |
| ZeroClaw | [TOML](../adapters/zeroclaw/config.example.toml) | Scoped bundle; uam__memory_recall |
| Oh My Pi | [JSON](../adapters/oh-my-pi/mcp.example.json) | Local stdio MCP |

Restart or reconnect. Ask the agent to call UAM recall for a known record and inspect the tool result. Remove --read-only only for trusted, authorized writers. UAM does not replace the agent's built-in memory automatically.

## MCP tools

| Tool | Arguments | Access |
|---|---|---|
| memory_recall | query; optional kind, limit, byte_budget | Read |
| memory_get | id | Read |
| memory_context | query | Read |
| memory_remember | kind, content, source; optional expires_at | Write |
| memory_update | id, version, content, source | Write |
| memory_forget | id | Write |
| memory_feedback | id, helpful | Write |

Read-only mode opens SQLite read-only. MCP uses legacy stdio JSON-RPC; no HTTP, resources or prompts.

## Automatic memory

Load [pi/uam.ts](../adapters/pi/uam.ts) from a repository checkout. Set environment variables in the agent process:

| Variable | Value |
|---|---|
| UAM_DB | Absolute database path |
| UAM_SCOPE | Fixed scope |
| UAM_PROJECT_ROOT | Absolute allowed directory |
| UAM_BIN | Executable path |
| UAM_AUTO_RECALL | 1: inject bounded ephemeral context |
| UAM_CAPTURE | 1: create sessions |
| UAM_CAPTURE_USER_TEXT | 1: store user text as unverified notes |
| UAM_CAPTURE_TOOLS | Comma-separated tool allowlist; outcome metadata only |
| UAM_QUEUE_LEARNING | 1: queue extraction on close |
| UAM_QUEUE_CONSOLIDATION | 1: queue consolidation on close |

Capture is off by default. Assistant text and tool payloads are not copied. The hook checks the project directory and falls back on failure. Remote model providers may receive recalled data. The Oh My Pi extension is experimental; Hermes has a separate local-only native provider.

## Compatibility

| Pinned version | Verified |
|---|---|
| Pi v1.12.0 | [MCP discovery](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513134); [native lifecycle](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51938089005) on development/pi-native with local model fixture |
| OpenCode v2.6.7 | [Runtime registration](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513134); isolated file discovery failed |
| Hermes v1.1.1 | [Native provider contract](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513128) |
| ZeroClaw v0.9.1 | [MCP recall and model-interface delivery](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513165) with local model fixture |
| Oh My Pi v19.8.14 | [ACP MCP catalog request](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513165) |

These tests do not establish full live-model performance or compatibility with later versions. See [security](../SECURITY.md).
