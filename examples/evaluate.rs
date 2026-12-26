use anyhow::{ensure, Result};
use std::time::Instant;
use uam::{Engine, NewMemory, Recall};
fn main() -> Result<()> {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1000".into())
        .parse()?;
    ensure!((1..=100_000).contains(&n), "record count must be 1..100000");
    let dir = tempfile::tempdir()?;
    let mut e = Engine::open(dir.path().join("eval.db"), "benchmark")?;
    let start = Instant::now();
    for i in 0..n {
        e.remember(NewMemory {
            kind: "semantic".into(),
            content: format!("recordkey{i} verified synthetic fact"),
            source: format!("fixture:{i}"),
            expires_at: None,
        })?;
    }
    let insertion_ms = start.elapsed().as_millis();
    let count = n.min(100);
    let mut times = Vec::new();
    let mut correct = 0;
    for j in 0..count {
        let i = j * n / count;
        let key = format!("recordkey{i}");
        let s = Instant::now();
        let hits = e.recall(&Recall {
            query: key.clone(),
            kind: None,
            limit: 1,
            byte_budget: 8192,
            vector: None,
        })?;
        times.push(s.elapsed().as_micros());
        if hits
            .first()
            .is_some_and(|h| h.memory.content.starts_with(&format!("{key} ")))
        {
            correct += 1;
        }
    }
    times.sort_unstable();
    let pct = |p: usize| times[(times.len() * p).div_ceil(100).saturating_sub(1)];
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"workload":"synthetic known-item keyword search","records":n,"queries":count,"recall_at_1":correct as f64/count as f64,"insertion_ms":insertion_ms,"p50_us":pct(50),"p95_us":pct(95)})
        )?
    );
    Ok(())
}
