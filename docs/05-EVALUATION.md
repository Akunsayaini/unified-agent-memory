# Evaluation

## Run

```sh
cargo run --locked --release --example evaluate -- 1000
cargo run --locked --release --example evaluate_full -- 1000
```

First: known-item keyword recall@1, insertion and retrieval latency. Second: synthetic no-memory, keyword, vector, hybrid, weighted and Int8 ablations. Linux CI also records peak RSS and CPU. JSON reports: [v0.5.1 assets](https://github.com/Akunsayaini/unified-agent-memory/releases/tag/v0.5.1).

## Real embeddings

BGE-small-en-v1.5 ONNX, actual embeddings and labeled records.

| Dataset | Queries | Keyword recall@5 | Vector recall@5 | Hybrid recall@5 |
|---|---:|---:|---:|---:|
| Curated paraphrases | 8 | 37.5% | 100% | 100% |
| LongMemEval cleaned subset | 20 | 100% | 65% | 90% |

Sources: [curated run](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51929649498), [LongMemEval run](https://github.com/Akunsayaini/unified-agent-memory/actions/runs/51931278041). Small retrieval tests, not downstream answer accuracy.

Reproduce with local model files and [embedding dependencies](03-EMBEDDINGS.md):

```sh
python scripts/evaluate_semantic.py target/release/uam --model /path/model.onnx --tokenizer /path/tokenizer.json --revision MODEL_REVISION
```

For LongMemEval add --dataset /path/longmemeval_s_cleaned.json --dataset-revision DATASET_REVISION --max-questions 20. Obtain the dataset under its applicable license. [Workflow](../.github/workflows/semantic-evaluation.yml) records revisions.

## Measurement

Use identical data, model, budget and relevance labels. Report recall@k, precision@k, MRR, nDCG, latency, embedding calls, CPU, peak RSS and exact commit. Separate retrieval from embedding time. Larger held-out tests, full agent comparisons and token savings remain [open](https://github.com/Akunsayaini/unified-agent-memory/issues/1).
