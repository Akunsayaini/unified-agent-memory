# Memory lifecycle

[Documentation](README.md) · [Project home](../README.md)

The engine does not automatically ingest private chat logs. A trusted caller explicitly creates sessions and records authorized events. The event classifications are user_instruction, verified_observation, task_outcome and note. Only the first three can be promoted with --learn-kind. A classification is an assertion by the caller, not proof of factual accuracy. Secrets and unverified model claims must be excluded by the host.

## Sessions

```sh
uam session-start "Build investigation"
uam observe 1 task_outcome "Tests passed after changing dependency X" --source build:123 --learn-kind procedural
uam session-context 1 --limit 10 --byte-budget 4096
uam session-close 1
```

Use returned ids. Session context contains complete recent events in chronological order within a serialized-event byte budget. It is not a token counter or a generated summary.

## Corrections and consolidation

Use update with the current version to replace a memory. The old primary source and content are retained in revisions; vectors are invalidated. View history with uam revisions ID.

To consolidate two or more active records, supply a verified summary and source reference:

```sh
uam consolidate "Verified reusable procedure" --sources 1 2 --kind procedural --source review:1
```

The result has explicit dependency edges. Originals remain unchanged. Correcting or deleting any source recursively deletes linked summaries to prevent outdated derived content. Consolidation does not perform semantic inference; the caller supplies the verified summary.

## Relationships and feedback

```sh
uam relate 1 2 supports
uam related 1
uam feedback 1 --helpful true
uam feedback-stats 1
```

Relationships are scoped explicit links. Feedback is recorded, but not used in ranking until a benchmark justifies a weighting policy.

## Maintenance

```sh
uam schedule-prune
uam run-job
```

A scheduled prune is stored durably. Running the job atomically prunes expired unpinned records and marks the job complete. There is no background worker; schedule and run jobs explicitly.

## Deletion

Forget removes the memory, its history, vectors, feedback, relations and linked summaries, not an independent source event. Session-forget deletes the session's events and any memories linked to them, even if those memories also have evidence from another session. This conservative policy avoids retaining facts from an explicitly deleted session; it may remove shared evidence. Backups and external copies are separate.
