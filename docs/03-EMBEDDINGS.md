# Embeddings and retrieval

No embedding model is required for basic search.

| Mode | Retrieval |
|---|---|
| minimal | Keyword only |
| balanced | Hybrid with configured provider and matching vectors |
| adaptive (default) | Embeddings when keyword results are sparse |
| advanced | Weighted rank fusion, metadata, optional graph expansion |

Defaults: [config/default.toml](../config/default.toml). CLI --db and --scope override TOML. Unknown keys are rejected.

## ONNX setup

Install numpy, onnxruntime and tokenizers. Obtain local model.onnx and tokenizer.json files. [BGE-small-en-v1.5](https://huggingface.co/BAAI/bge-small-en-v1.5) was evaluated.

From the repository root:

```sh
uam --db memory.db --scope project index --provider python --provider-arg providers/local_onnx.py --provider-arg=--model --provider-arg /path/model.onnx --provider-arg=--tokenizer --provider-arg /path/tokenizer.json --model bge-small-revision
```

Repeat until selected is zero; maximum batch 32. Use a model ID identifying the exact revision and preprocessing.

Create a private memory.toml:

```toml
[engine]
mode = "balanced"
[storage]
path = "/absolute/memory.db"
scope = "project"
[embeddings]
enabled = true
program = "/absolute/python"
args = ["/absolute/repo/providers/local_onnx.py", "--model", "/path/model.onnx", "--tokenizer", "/path/tokenizer.json", "--family", "bge"]
model = "bge-small-revision"
```

```sh
uam --config memory.toml recall "testing decisions"
uam --config memory.toml context "testing decisions"
```

Match database, scope and model ID during indexing and recall. BGE uses CLS pooling; E5 uses --family e5 for masked mean pooling and role prefixes. Alternatively use [local_sentence_transformers.py](../providers/local_sentence_transformers.py) with --model-dir and optional --prefix e5. Providers load local models on invocation.

## Provider contract

Read one JSON object from stdin:

```json
{"role":"query","inputs":["example"]}
```

Write one JSON object to stdout:

```json
{"vectors":[[0.1,0.2,0.3]]}
```

Role: query or passage. One finite nonzero vector per input, consistent dimensions, at most 4096. Logs go to stderr. Programs are trusted, not sandboxed. See [embedding.rs](../src/embedding.rs) for timeouts, provider interface and bounded cache.

## Ranking

FTS5/BM25 + exact cosine search (maximum 10,000 matching vectors). Basic hybrid fuses up to 50 hits per channel using RRF, k=60. Advanced weights are configurable. Scores are not probabilities; no ANN or learned reranker. Edits invalidate vectors. Provider failure can fall back to lexical retrieval.

`vector ID VERSION JSON` stores Float32; `quantize-vector ID VERSION JSON` stores symmetric Int8. JSON format: {"model":"model-id","values":[0.1,0.2,0.3]}. Int8 uses 75% less raw vector storage, not necessarily total database size.

[Evaluation](05-EVALUATION.md)
