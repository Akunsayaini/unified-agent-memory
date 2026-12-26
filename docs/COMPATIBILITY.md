# Compatibility matrix

Pinned reference releases used for configuration review:

| Agent | Reference release | Integration | Verification scope |
|---|---|---|---|
| Pi | [v1.12.0](https://github.com/earendil-works/pi/tree/v1.12.0) | MCP and opt-in TypeScript hooks | Pinned client discovery passed; mocked lifecycle |
| OpenCode | [v2.6.7](https://github.com/anomalyco/opencode/tree/v2.6.7) | MCP V2 legacy transport; V1 example | V2 file discovery and runtime registration API smoke (see workflow logs) |
| Hermes | [v1.1.1](https://github.com/NousResearch/hermes-agent/tree/v1.1.1) | MCP configuration and native memory provider | Pinned upstream interface contract test; full agent task not tested |
| ZeroClaw | [v0.9.1](https://github.com/zeroclaw-labs/zeroclaw/tree/v0.9.1) | MCP scoped bundle | Configuration reviewed, real-agent task not tested |
| Oh My Pi | [v19.8.14](https://github.com/can1357/oh-my-pi/tree/v19.8.14) | MCP and shared experimental extension | Configuration reviewed, real-agent task not tested |

The official Python MCP SDK test exercises actual tool calls. The separate [pinned client discovery workflow](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/client-smoke.yml) downloads checksum-verified releases of Pi and OpenCode and checks their local server connection without a model account. Consult its results before claiming compatibility. Discovery does not prove an LLM will correctly use memory, nor does it verify native lifecycle hook behavior in every client.

Do not use these version pins as current-version claims. Check upstream release notes and verify local settings before upgrading.
