# Optional semantic retrieval

[Documentation](README.md) · [Project home](../README.md)

The default mode is keyword-only. No Python, embedding model, or network connection is required. Semantic search uses caller-supplied vectors or an explicitly configured trusted local embedding provider.

## Local provider example

1. Install Python and sentence-transformers in a virtual environment.
2. Obtain a compatible embedding model separately, review its license, and place it in a local directory. A multilingual E5 model is a reasonable candidate; for E5, use the e5 prefix option.
3. Choose a stable model identifier that includes the model revision and preprocessing, such as multilingual-e5-small-myrevision-e5. Changing the model or preprocessing requires a new id.
4. Run the following examples from the repository root. Replace /absolute/model/path and use the correct Python executable for your environment.

```sh
uam index --provider python --provider-arg providers/local_sentence_transformers.py --provider-arg=--model-dir --provider-arg /absolute/model/path --provider-arg=--prefix --provider-arg e5 --model multilingual-e5-small-myrevision-e5
uam semantic-recall "previous testing decisions" --provider python --provider-arg providers/local_sentence_transformers.py --provider-arg=--model-dir --provider-arg /absolute/model/path --provider-arg=--prefix --provider-arg e5 --model multilingual-e5-small-myrevision-e5 --always
```

Include the same --db and --scope arguments used when writing memories. Repeat index until selected is zero. A batch indexes up to 32 records. No existing vector is overwritten; edits invalidate the previous vector. A concurrent update may cause a stale batch item to be skipped. The example provider loads a local model on each invocation; a persistent in-process provider may be more efficient for long-lived hosts.

## Provider contract

A provider executable receives one JSON object on stdin:

```json
{"role":"query","inputs":["example"]}
```

Return a JSON object on stdout:

```json
{"vectors":[[0.1,0.2,0.3]]}
```

Return one nonzero finite vector per input, consistently dimensioned. The host validates batch size, vector dimensions, model identity, output size and a process timeout. Logs must go to stderr. The command is launched without shell expansion. It is trusted local code: UAM cannot sandbox it or guarantee that it will not send data elsewhere. Temporary files and provider processes may retain sensitive data, so only use trusted providers and protect the OS temporary directory.

## Adaptive recall

semantic-recall first runs keyword search. If enough results are found it skips embedding inference unless --always is supplied. If the provider is unavailable, no vectors exist, or hybrid retrieval fails, it returns the lexical results and a fallback reason. This is a simple heuristic, not a calibrated confidence estimator. The Rust EmbeddingProvider trait and CachedProvider wrapper support custom in-process providers and role-aware bounded caching.

The Python example is not a packaged model or independently evaluated embedding service. Automated tests include synthetic providers and a separate real BGE ONNX evaluation. See [evaluation](11-EVALUATION.md). Evaluate real semantic recall and model overhead on your own workload before adopting a model.

## Offline ONNX provider

`providers/local_onnx.py` supports BGE CLS pooling and E5 masked mean pooling using a local ONNX model and tokenizer.json; it requires numpy, onnxruntime and tokenizers. It never downloads model files. Specify the executable and arguments in the TOML configuration, including `--model /path/to/model.onnx --tokenizer /path/to/tokenizer.json --family bge`. Include the model revision and preprocessing in the model ID. The optional real semantic evaluation workflow downloads the MIT-licensed BAAI/bge-small-en-v1.5 model, records its resolved commit, and runs offline. Core operation remains model-free.
