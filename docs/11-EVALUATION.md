# Evaluation protocol

[Documentation](README.md) · [Project home](../README.md)

Never infer memory quality from an agent's RAM consumption or coding success alone.

## Reproduce the included smoke benchmark

Run cargo test --locked, then cargo run --release --locked --example evaluate -- 1000 (or 10000). It generates deterministic synthetic facts, measures insertion time and known-item keyword retrieval latency, and checks recall@1. It prints JSON with the record count, sample count, recall@1 and observed p50/p95 in microseconds.

CI uploads the measured JSON along with each platform binary; public pre-releases include those reports and SHA256SUMS.txt. These results are workload-specific, warm-process measurements, not a representative long-term memory benchmark. Record the commit, Rust version, OS, CPU, memory, storage, database size, embedding provider (if any), and cache state when publishing numbers. Do not compare cached and uncached trials without disclosure.

## Planned quality benchmark

Use a held-out collection of project histories, user corrections, procedural outcomes, multilingual facts, and adversarial irrelevant documents. Include public long-term memory datasets such as LoCoMo and LongMemEval, after reviewing their licenses and formats. Preserve the same data, generation model, token budget and retrieval settings for each compared system.

Measure recall@k, precision@k, MRR, nDCG, temporal and correction accuracy, downstream answer accuracy, source validity, deletion and scope isolation, model calls, tokens per task, p50/p95/p99 latency, peak RSS, CPU time and disk usage. Define relevance labels before running experiments. Repeat runs, report uncertainty and failures, and publish raw results and exact commands.

Ablations: no memory, keyword only, vector only, hybrid, learning/consolidation, context packing, complete pipeline. Do not claim superiority until comparable experiments have actually run.

## Additional ablation

Run `cargo run --release --locked --example evaluate_full -- 1000`. This compares no memory, keyword, synthetic vector, hybrid, weighted and Int8 hybrid retrieval over identical known relevant sets. It reports recall@5, precision@5, MRR, nDCG@5 and p50/p95/p99. Because each topic has more than five relevant records at larger n, recall@5 is bounded by 5 divided by the relevant-set size; compare it consistently. The synthetic vectors are engineered labels, not real embeddings. Linux CI additionally measures GNU time peak RSS and CPU for the entire benchmark process. These numbers do not establish model-level recall quality or cross-agent superiority.

## Real local embedding evaluation

The `semantic-evaluation.yml` workflow evaluates actual BGE-small-en-v1.5 ONNX embeddings using the public original fixture in `benchmarks/semantic_fixture.json`. It reports per-strategy recall@5, precision@5, MRR, latency and embedding calls/time. This is a small curated fixture, not a comprehensive accuracy benchmark. `scripts/evaluate_semantic.py --dataset /path/to/longmemeval_s_cleaned.json --max-questions 20` also accepts the official LongMemEval session-level format; supply a lawfully obtained dataset and retain its license. Only aggregate metrics are emitted. Compare the same questions, records and model revision. Downstream answer accuracy is not measured.
