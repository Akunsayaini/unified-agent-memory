# Integration examples

Each directory contains a copyable read-only MCP configuration. Replace the executable, database path and scope; merge into the installed agent's configuration, rather than overwriting it. Remove --read-only only when the agent is trusted to write memories with evidence. Never include live databases or credentials in project configuration.

The opt-in Pi-compatible hook at pi/uam.ts also provides ephemeral automatic keyword recall for hosts supporting the context event. It is shared with Oh My Pi because their extension interfaces are similar; there is no guarantee across releases.

Set these environment variables in the agent process:
- UAM_AUTO_RECALL=1
- UAM_DB: absolute private database path
- UAM_SCOPE: fixed scope name
- UAM_PROJECT_ROOT: absolute working directory allowed to receive memory
- UAM_BIN: optional absolute executable path

Load pi/uam.ts as a trusted extension using the agent's extension mechanism. It performs a bounded context query only in the configured working directory, injects a nonpersistent custom message before the latest user message, and degrades to normal operation on failure. It does not collect chats or modify the original transcript. A model provider may receive the injected text as part of the prompt, so only enable this for data approved for that provider.

The hook passed mock tests and a pinned native Pi lifecycle test on the development branch. MCP tests are separate from native lifecycle tests. See [agent setup](../docs/02-INTEGRATION.md).

## Optional lifecycle capture

Load the extension from the repository checkout (it imports the TypeScript SDK). Set UAM_CAPTURE=1 to create a scoped session. UAM_CAPTURE_USER_TEXT=1 separately enables saving user text as unverified notes. UAM_CAPTURE_TOOLS is a comma-separated allowlist of tool names for outcome metadata only; arguments and outputs are not copied. UAM_QUEUE_LEARNING=1 and UAM_QUEUE_CONSOLIDATION=1 queue explicit workers on session close. All settings are opt-in. The extension does not automatically promote text to active memory. Test the real host version before enabling capture.
