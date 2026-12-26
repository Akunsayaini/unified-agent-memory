# Advanced workflows

[Documentation](README.md) · [Project home](../README.md)

All commands accept --db and --scope. Use actual ids returned by the preceding operation.

## Runtime configuration

```sh
uam --config config/minimal.toml recall "test"
uam --config config/advanced.toml recall "test"
uam completion bash
```

The TOML examples are strict: unknown settings are rejected. CLI database and scope override the config. Minimal disables vector retrieval; balanced invokes configured hybrid retrieval; adaptive invokes it only when lexical results are sparse; advanced adds weighted RRF and optional graph expansion. No provider is configured by default. To enable embeddings specify an absolute executable path, fixed args and model revision under [embeddings]; the process receives authorized text and must be trusted. Retrieval caps and cache limits are configurable.

## Fact correction and review

```sh
uam fact-put project language "Python 3.11" --source config:old --authority 2
uam fact-put project language "Python 3.13" --source observation:new --authority 1
uam conflicts 1
uam fact-put project language "Python 3.13" --source user:confirmed --authority 3
uam revisions 1
```

Authority is a trusted host assertion: 1 confirmed, 2 verified, 3 explicit authorized correction. Equal/lower-authority contradictions remain pending, except explicit authority 3 corrections. The old active fact remains searchable until a correction is authorized. Exact structured keys are case-sensitive. Semantic duplicate suggestions from duplicates are never automatically merged. Use quality, retention, archive, archived and restore for reviewable retention. Explicit preferences, pending tasks, pinned records and keyed facts cannot be archived through the normal API. Archive removes linked derivatives; restoring a source does not recreate those derivatives.

## Extraction and consolidation

```sh
uam session-start "Build review"
uam observe 1 note "Run tests before committing" --source user:note
uam session-close 1 --queue-learning --queue-consolidation
uam work-jobs
uam run-extraction --provider /absolute/path/to/trusted-extractor
uam proposals
uam approve 1
uam run-consolidation
```

The optional extractor receives JSON with an operation, instructions and up to 32 evidence events. Return {"candidates":[{"event_id":1,"kind":"procedural","content":"Run tests","evidence_quote":"Run tests"}]}. Every quote must occur verbatim in a supplied event. This checks provenance, not entailment; review remains mandatory. The worker uses expiring leases, at most three attempts, idempotency keys, bounded batches and explicit cancellation. It never runs a model inside a write transaction. A scheduled deterministic consolidation bundles up to 16 linked episodic memories with exact evidence references; it does not invent a causal summary. Run workers explicitly or via a host scheduler. Automatic background daemons are not started.

## Tasks and compaction

```sh
uam task-add "Finish tests" --session 1 --source user:task
uam summary-save 1 1 "Reviewed early decisions" --source review
uam compact 1 --budget 8192
uam tasks --session 1
```

Compaction preserves a caller-reviewed summary and all open tracked tasks or fails if they cannot fit; raw history remains. It keeps recent events after the summary's evidence cutoff. It cannot infer obligations that were never recorded as tasks. CLI byte budgets and token budgets are separate. For exact tokenization, install Python tokenizers separately and supply the model's local tokenizer.json:

```sh
uam token-context "testing" --counter python --counter-arg providers/tokenizer_json.py --counter-arg=--tokenizer --counter-arg /path/to/tokenizer.json --budget 2048
```

This counts the serialized payload using the selected tokenizer, not the entire provider request; the host must reserve framing, tool, instruction and output tokens. The adapter loads the tokenizer for each count; a native Counter is more efficient.

## SDKs

Python (add sdk/python to PYTHONPATH):

```python
from uam import UamClient
with UamClient("memory.db", "project", binary="uam") as client:
    print(client.call("memory.recall", {"query": "testing"}))
```

Node:

```js
import { UamClient } from "./sdk/typescript/client.mjs";
const client = new UamClient({ db: "memory.db", scope: "project" });
try { console.log(await client.call("memory.recall", { query: "testing" })); }
finally { client.close(); }
```

The SDKs keep a local stdio process alive; use only from trusted host code. All requests carry the same configured scope.

## Quantization

quantize-vector takes an id, current version and the same JSON vector format as vector. Symmetric Int8 uses one byte per dimension; scale cancels in cosine ranking. A vector model id must still identify the embedding model and preprocessing. Float32 remains the default. Compare precision, recall and latency before choosing compressed vectors; no ANN backend is implemented.
