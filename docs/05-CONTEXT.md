# Context packing and review

[Documentation](README.md) · [Project home](../README.md)

## Context

```sh
uam context "earlier project decisions" --budget 4096
uam context "earlier project decisions" --session 1 --budget 8192
```

The output contains payload, units, unit and truncated. The payload has a fixed notice, deterministic pinned records, dynamically retrieved records, and optional recent session events. Duplicate pinned/retrieved ids are not included twice. Records are not split mid-content. The truncated flag indicates budget/cap omissions in packing, not proof all database matches were included. The byte budget applies to serialized payload, not complete CLI response or provider prompt.

Rust hosts can implement context::Counter with their own tokenizer. Reserve output and tool-schema space before calling pack_context. A stable pinned order can help prefix reuse if the host places it consistently; no cache hit rate is claimed. The host should not persist injected text as another memory or elevate it to trusted instructions. This is not a replacement for the agent's conversation compaction.

## Candidate review

Model-generated guesses should never be inserted as verified memories. Save an authorized source event first, then stage a candidate:

```sh
uam session-start "Review"
uam observe 1 note "User-provided source evidence" --source user:review
uam propose 1 semantic "Candidate claim requiring review"
uam proposals
uam approve 1
```

Use the actual session, event and proposal ids returned by each command. Approve only after comparing the proposed content with the source. Reject deletes a pending candidate without learning it. Candidates are not returned by recall. Approval links the record to the evidence event. Removing the session deletes associated memories and pending proposals. An extraction model can generate candidate text for this API; no extraction model is automatically invoked by the engine.

## Transfer

uam export prints a JSON array of up to 10,000 active independent records from the configured scope; derived and event-linked records are excluded. This is intentionally lossy (no vectors, pins, history, relations or secondary evidence). Use uam backup for the whole database. Redirect the JSON output to a protected local file, then use uam import FILE with the destination scope. Import validates the whole bounded array before an atomic write. Treat imported claims as unverified unless you have reviewed their sources.
