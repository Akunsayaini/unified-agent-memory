# Roadmap and acceptance status

[Documentation](README.md) · [Project home](../README.md)

This table maps the original ten development phases to actual code and outstanding verification. Implementation does not equal independent production certification.

| Phase | Implemented | Open acceptance gates |
|---|---|---|
| 0 Foundation | Rust package, MIT license, API, locked CI | Full proposed workspace split not needed yet |
| 1 Storage | SQLite migrations, CRUD, scopes, FTS, protocol, deletion | Broader fuzz/crash scenarios; OS identity boundary |
| 2 Pi | Auto-recall, opt-in capture, persistent SDK process | Pinned native lifecycle passed; real host compaction still open |
| 3 Semantic | Provider interface, local example, cache, vector RRF, Int8, benchmark | Real BGE evaluation passed on eight curated and 20 LongMemEval queries; larger held-out evaluation and ANN remain open |
| 4 Learning | Deterministic event promotion, model-command extraction, evidence checks, candidate review, structured conflicts | Real extraction model quality, entailment verification |
| 5 Context | Stable pinned records, byte/token counters, task-safe compaction, reviewed summaries | Provider cache-hit and token efficiency experiments |
| 6 Consolidation | Durable queue, retries, leases, cancellation, linked evidence bundles, retention candidates, archive/restore | Autonomous semantic synthesis and calibrated retention |
| 7 Integrations | MCP, SDKs, five configurations, pinned matrix | Pinned probes passed for all five; full live-model tasks and native lifecycle verification remain open |
| 8 Advanced | Graph expansion, weighted RRF, lexical rerank, feedback, evidence reflection | Learned semantic reranker and calibrated routing |
| 9 Release | Cross-platform strict CI, synthetic ablations, public prerelease and SHA256 | LongMemEval subset evaluated; full end-to-end comparisons, security audit and stable release verification remain open |

All nine feature groups have substantive implementation. This is still an experimental release, not a v1.0 claim. Check [Issue #1](https://github.com/Akunsayaini/unified-agent-memory/issues/1) for unresolved acceptance gates.

The initial targets for RAM, latency, recall, token savings and model calls are engineering targets until evaluated against representative workloads. No benchmark can establish that the engine is universally best.

For a beginner-friendly explanation of the code, see [development](08-DEVELOPMENT.md). For hands-on usage, start with [tutorial](01-TUTORIAL.md).
