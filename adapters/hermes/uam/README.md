# Native Hermes memory provider (v1.1.1 reference interface)

Install this directory as a local Hermes memory provider using its documented plugin admission procedure. Configure memory.provider: uam. Set UAM_HERMES_LOCAL=1, UAM_BIN (absolute executable), UAM_DB (absolute private initialized database), UAM_SCOPE and UAM_PROJECT_ROOT (absolute allowed working directory) in the trusted local CLI process. Only this fixed workspace and primary CLI sessions are supported; gateway, hosted, cron and subagent use is intentionally disabled.

Prefetch reads UAM's bounded context. To optionally capture user-authored text as unverified notes, also set UAM_CAPTURE_USER_TEXT=1. A bounded nonblocking writer stores notes and queues a review-first learning job on session close. The assistant's responses and tool output are not copied. Shutdown can drop pending notes. This provider does not expose administrative tools; add the separate read-only MCP configuration if desired. The engine never treats model outputs as trusted facts.

The native provider contract test imports the actual upstream MemoryProvider ABC at the pinned commit and exercises prefetch, scope checks and capture against the compiled Rust binary. It does not exercise a complete Hermes model turn or hosted profile.
