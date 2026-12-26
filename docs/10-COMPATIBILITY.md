# Compatibility matrix

[Documentation](README.md) · [Project home](../README.md)

Pinned reference releases used for configuration review:

| Agent | Reference release | Integration | Verification scope |
|---|---|---|---|
| Pi | [v1.12.0](https://github.com/earendil-works/pi/tree/v1.12.0) | MCP and opt-in TypeScript hooks | Pinned client discovery passed; mocked lifecycle |
| OpenCode | [v2.6.7](https://github.com/anomalyco/opencode/tree/v2.6.7) | MCP V2 legacy transport; V1 example | V2 runtime registration API passed; isolated file discovery failed. See [runtime helper](../adapters/opencode/README.md). |
| Hermes | [v1.1.1](https://github.com/NousResearch/hermes-agent/tree/v1.1.1) | MCP configuration and native memory provider | Pinned upstream interface contract passed; full agent task not tested |
| ZeroClaw | [v0.9.1](https://github.com/zeroclaw-labs/zeroclaw/tree/v0.9.1) | MCP scoped bundle | Actual MCP recall and model-interface result delivery passed with deterministic local fixture |
| Oh My Pi | [v19.8.14](https://github.com/can1357/oh-my-pi/tree/v19.8.14) | MCP and shared experimental extension | Actual ACP MCP catalog request passed; full agent task not tested |

The official Python MCP SDK test exercises actual tool calls. The Hermes provider contract test uses the unmodified tagged upstream interface under its MIT license; the full agent is not run. The Oh My Pi ACP and ZeroClaw loopback-provider probes are separate checks and must pass before compatibility is claimed. The separate [pinned client discovery workflow](https://github.com/Akunsayaini/unified-agent-memory/actions/workflows/client-smoke.yml) downloads checksum-verified releases of Pi and OpenCode and checks their local server connection without a model account. Consult its results before claiming compatibility. Discovery does not prove an LLM will correctly use memory, nor does it verify native lifecycle hook behavior in every client.

Do not use these version pins as current-version claims. Check upstream release notes and verify local settings before upgrading.

Verified v0.5 evidence: [Pi and OpenCode](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513134), [Hermes](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513128), [ZeroClaw and Oh My Pi](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931513165). These have different coverage levels and are not equivalent to five successful live-model tasks.

Additional verification: [Pi v1.12.0 native lifecycle](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51938089005) passed with a deterministic local model fixture on the separate development/pi-native branch. The test currently lives on the separate native Pi development branch.
