use anyhow::{ensure, Result};
use serde::Serialize;
use std::{collections::HashSet, time::Instant};
use uam::{advanced::RankOptions, Engine, NewMemory, Recall, Vector};

#[derive(Serialize)]
struct Metrics {
    mode: String,
    recall_at_5: f64,
    precision_at_5: f64,
    mrr: f64,
    ndcg_at_5: f64,
    p50_us: u128,
    p95_us: u128,
    p99_us: u128,
}
fn vector(topic: usize, variant: usize) -> Vector {
    let mut values = vec![0.0; 64];
    values[topic] = 1.;
    values[(topic + 17) % 64] = 0.03 + (variant % 7) as f32 * 0.007;
    Vector {
        model: "synthetic-topic-v1".into(),
        values,
    }
}
fn main() -> Result<()> {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1000".into())
        .parse()?;
    ensure!(
        (320..=10000).contains(&n),
        "record count must be 320..10000"
    );
    let d = tempfile::tempdir()?;
    let path = d.path().join("eval.db");
    let mut e = Engine::open(&path, "eval")?;
    let start = Instant::now();
    let mut relevance = vec![Vec::<i64>::new(); 64];
    for i in 0..n {
        let topic = i % 64;
        let m = e.remember(NewMemory {
            kind: "semantic".into(),
            content: format!("topic{topic} verified record {i}"),
            source: format!("fixture:{i}"),
            expires_at: None,
        })?;
        e.set_vector(m.id, m.version, &vector(topic, i))?;
        relevance[topic].push(m.id);
    }
    let build_ms = start.elapsed().as_millis();
    let mut results = Vec::new();
    for mode in [
        "none",
        "keyword",
        "vector",
        "hybrid",
        "weighted",
        "int8_hybrid",
    ] {
        if mode == "int8_hybrid" {
            for i in 0..n {
                e.quantize_vector(i as i64 + 1, 1, &vector(i % 64, i))?;
            }
        }
        let mut recall = 0.;
        let mut precision = 0.;
        let mut mrr = 0.;
        let mut ndcg = 0.;
        let mut times = Vec::new();
        for (topic, truth) in relevance.iter().enumerate() {
            let query = if mode == "vector" {
                String::new()
            } else {
                format!("topic{topic}")
            };
            let q = Recall {
                query,
                kind: None,
                limit: 5,
                byte_budget: 8192,
                vector: if matches!(mode, "vector" | "hybrid" | "weighted" | "int8_hybrid") {
                    Some(vector(topic, 0))
                } else {
                    None
                },
            };
            let timer = Instant::now();
            let hits = match mode {
                "none" => vec![],
                "weighted" => e.ranked_recall(&q, &RankOptions::default())?,
                _ => e.recall(&q)?,
            };
            times.push(timer.elapsed().as_micros());
            let relevant: HashSet<_> = truth.iter().copied().collect();
            let mut count = 0;
            let mut dcg = 0.;
            let mut rr = 0.;
            for (rank, h) in hits.iter().enumerate() {
                if relevant.contains(&h.memory.id) {
                    count += 1;
                    dcg += 1. / ((rank + 2) as f64).log2();
                    if rr == 0. {
                        rr = 1. / (rank + 1) as f64;
                    }
                }
            }
            let ideal: f64 = (0..truth.len().min(5))
                .map(|r| 1. / ((r + 2) as f64).log2())
                .sum();
            recall += count as f64 / truth.len() as f64;
            precision += count as f64 / 5.;
            mrr += rr;
            ndcg += dcg / ideal;
        }
        times.sort_unstable();
        let pct = |p: usize| times[(times.len() * p).div_ceil(100) - 1];
        let den = relevance.len() as f64;
        results.push(Metrics {
            mode: mode.into(),
            recall_at_5: recall / den,
            precision_at_5: precision / den,
            mrr: mrr / den,
            ndcg_at_5: ndcg / den,
            p50_us: pct(50),
            p95_us: pct(95),
            p99_us: pct(99),
        });
    }
    let records = e.count()?;
    drop(e);
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"dataset":"synthetic topic labels and engineered vectors; not real embedding/model quality","records":records,"queries_per_mode":64,"vector_dimensions":64,"float32_raw_bytes_per_vector":256,"int8_raw_bytes_per_vector":64,"build_ms":build_ms,"database_bytes_after_close":std::fs::metadata(path)?.len(),"results":results})
        )?
    );
    Ok(())
}
