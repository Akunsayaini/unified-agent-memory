//! Optional caller-configured embedding providers. No network or model is loaded by default.
use super::{now, validate_text, validate_vector, Engine, Hit, Recall, Vector, MAX_TEXT};
use anyhow::{ensure, Context, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Query,
    Passage,
}

pub trait EmbeddingProvider {
    fn model_id(&self) -> &str;
    fn embed(&mut self, role: Role, inputs: &[String]) -> Result<Vec<Vec<f32>>>;
}
/// Runs a trusted, explicitly configured local executable, without shell expansion.
/// Each invocation reads one JSON object from stdin and returns one JSON object to stdout.
pub struct CommandProvider {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub model: String,
    pub timeout: Duration,
}
#[derive(Serialize)]
struct ProviderRequest<'a> {
    role: Role,
    inputs: &'a [String],
}
#[derive(Deserialize)]
struct ProviderResponse {
    vectors: Vec<Vec<f32>>,
}
impl EmbeddingProvider for CommandProvider {
    fn model_id(&self) -> &str {
        &self.model
    }
    fn embed(&mut self, role: Role, inputs: &[String]) -> Result<Vec<Vec<f32>>> {
        validate_text(&self.model, 256)?;
        ensure!(
            (1..=32).contains(&inputs.len()),
            "embedding batch must contain 1..32 records"
        );
        for s in inputs {
            validate_text(s, MAX_TEXT)?;
        }
        ensure!(
            !self.timeout.is_zero() && self.timeout <= Duration::from_secs(600),
            "invalid provider timeout"
        );
        let mut input = tempfile::tempfile()?;
        serde_json::to_writer(&mut input, &ProviderRequest { role, inputs })?;
        input.flush()?;
        input.seek(SeekFrom::Start(0))?;
        let mut output = tempfile::tempfile()?;
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::from(input))
            .stdout(Stdio::from(output.try_clone()?))
            .stderr(Stdio::null())
            .spawn()
            .context("could not launch configured embedding provider")?;
        let status = match child.wait_timeout(self.timeout)? {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                anyhow::bail!("embedding provider timed out");
            }
        };
        ensure!(status.success(), "embedding provider failed");
        ensure!(
            output.metadata()?.len() <= 8 * 1024 * 1024,
            "provider response too large"
        );
        output.seek(SeekFrom::Start(0))?;
        let mut data = Vec::new();
        Read::take(&mut output, 8 * 1024 * 1024 + 1).read_to_end(&mut data)?;
        ensure!(data.len() <= 8 * 1024 * 1024, "provider response too large");
        let parsed: ProviderResponse = serde_json::from_slice(&data)?;
        validate_batch(self.model_id(), inputs.len(), &parsed.vectors)?;
        Ok(parsed.vectors)
    }
}
fn validate_batch(model: &str, count: usize, vectors: &[Vec<f32>]) -> Result<()> {
    ensure!(
        vectors.len() == count,
        "provider returned wrong vector count"
    );
    let dims = vectors.first().map(Vec::len).unwrap_or(0);
    for values in vectors {
        ensure!(
            values.len() == dims,
            "provider returned inconsistent dimensions"
        );
        validate_vector(&Vector {
            model: model.to_owned(),
            values: values.clone(),
        })?;
    }
    Ok(())
}
struct CacheEntry {
    role: Role,
    text: String,
    vector: Vec<f32>,
    bytes: usize,
}
/// LRU bounded by both entry count and approximate payload bytes.
pub struct CachedProvider<P> {
    inner: P,
    entries: VecDeque<CacheEntry>,
    max_entries: usize,
    max_bytes: usize,
    used_bytes: usize,
}
impl<P: EmbeddingProvider> CachedProvider<P> {
    pub fn new(inner: P, max_entries: usize, max_bytes: usize) -> Self {
        Self {
            inner,
            entries: VecDeque::new(),
            max_entries,
            max_bytes,
            used_bytes: 0,
        }
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }
}
impl<P: EmbeddingProvider> EmbeddingProvider for CachedProvider<P> {
    fn model_id(&self) -> &str {
        self.inner.model_id()
    }
    fn embed(&mut self, role: Role, inputs: &[String]) -> Result<Vec<Vec<f32>>> {
        ensure!(
            (1..=32).contains(&inputs.len()),
            "embedding batch must contain 1..32 records"
        );
        let mut result = vec![None; inputs.len()];
        let mut missing = Vec::<String>::new();
        let mut mapping = Vec::<(usize, usize)>::new();
        for (i, s) in inputs.iter().enumerate() {
            validate_text(s, MAX_TEXT)?;
            if let Some(pos) = self
                .entries
                .iter()
                .position(|e| e.role == role && e.text == *s)
            {
                let e = self.entries.remove(pos).expect("cache position exists");
                result[i] = Some(e.vector.clone());
                self.entries.push_back(e);
            } else {
                let p = match missing.iter().position(|x| x == s) {
                    Some(p) => p,
                    None => {
                        missing.push(s.clone());
                        missing.len() - 1
                    }
                };
                mapping.push((i, p));
            }
        }
        if !missing.is_empty() {
            let vectors = self.inner.embed(role, &missing)?;
            validate_batch(self.inner.model_id(), missing.len(), &vectors)?;
            for (i, p) in mapping {
                result[i] = Some(vectors[p].clone());
            }
            for (s, v) in missing.into_iter().zip(vectors) {
                let bytes = s.len() + v.len() * 4;
                if self.max_entries == 0 || bytes > self.max_bytes {
                    continue;
                }
                while self.entries.len() >= self.max_entries
                    || self.used_bytes + bytes > self.max_bytes
                {
                    if let Some(e) = self.entries.pop_front() {
                        self.used_bytes -= e.bytes;
                    } else {
                        break;
                    }
                }
                self.entries.push_back(CacheEntry {
                    role,
                    text: s,
                    vector: v,
                    bytes,
                });
                self.used_bytes += bytes;
            }
        }
        let result = result
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .context("missing embedding")?;
        validate_batch(self.inner.model_id(), inputs.len(), &result)?;
        Ok(result)
    }
}
#[derive(Debug, Serialize)]
pub struct IndexReport {
    pub selected: usize,
    pub indexed: usize,
    pub stale: usize,
}
#[derive(Debug, Serialize)]
pub struct AdaptiveResult {
    pub hits: Vec<Hit>,
    pub strategy: String,
    pub fallback: Option<String>,
}
impl Engine {
    /// Select a bounded batch; provider inference is outside the write transaction.
    pub fn index_batch(
        &mut self,
        p: &mut impl EmbeddingProvider,
        limit: usize,
    ) -> Result<IndexReport> {
        ensure!((1..=32).contains(&limit), "index batch must be 1..32");
        let model = p.model_id().to_owned();
        validate_text(&model, 256)?;
        let rows: Vec<(i64, i64, String)> = {
            let mut st=self.conn.prepare("SELECT m.id,m.version,m.content FROM memories m WHERE m.scope=?1 AND (m.expires_at IS NULL OR m.expires_at>?2) AND NOT EXISTS(SELECT 1 FROM archived a WHERE a.memory_id=m.id) AND NOT EXISTS(SELECT 1 FROM tasks t WHERE t.memory_id=m.id AND t.resolved_at IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM vectors v WHERE v.memory_id=m.id AND v.model=?3) ORDER BY m.id LIMIT ?4")?;
            let rows = st.query_map(params![self.scope, now(), model, limit as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        if rows.is_empty() {
            return Ok(IndexReport {
                selected: 0,
                indexed: 0,
                stale: 0,
            });
        }
        let inputs: Vec<_> = rows.iter().map(|x| x.2.clone()).collect();
        let vectors = p.embed(Role::Passage, &inputs)?;
        validate_batch(&model, rows.len(), &vectors)?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let mut indexed = 0;
        for ((id, version, _), v) in rows.iter().zip(vectors) {
            let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
            indexed+=tx.execute("INSERT INTO vectors(memory_id,model,dimensions,vector) SELECT id,?1,?2,?3 FROM memories WHERE scope=?4 AND id=?5 AND version=?6 AND (expires_at IS NULL OR expires_at>?7) ON CONFLICT(memory_id,model) DO NOTHING",params![model,v.len() as i64,bytes,self.scope,id,version,now()])?;
        }
        tx.commit()?;
        Ok(IndexReport {
            selected: rows.len(),
            indexed,
            stale: rows.len() - indexed,
        })
    }
    /// Use keyword retrieval first, then semantic retrieval if explicitly requested or results are sparse.
    /// Provider failure degrades to lexical search rather than failing the task.
    pub fn adaptive_recall(
        &self,
        request: &Recall,
        p: &mut impl EmbeddingProvider,
        always: bool,
    ) -> Result<AdaptiveResult> {
        let initial = self.recall(request)?;
        if request.vector.is_some()
            || request.query.trim().is_empty()
            || request.limit == 0
            || request.byte_budget == 0
        {
            return Ok(AdaptiveResult {
                hits: initial,
                strategy: if request.vector.is_some() {
                    "supplied_vector"
                } else {
                    "keyword_or_recent"
                }
                .into(),
                fallback: None,
            });
        }
        if !always && initial.len() >= request.limit {
            return Ok(AdaptiveResult {
                hits: initial,
                strategy: "keyword".into(),
                fallback: None,
            });
        }
        let model = p.model_id().to_owned();
        validate_text(&model, 256)?;
        let has:bool=self.conn.query_row("SELECT EXISTS(SELECT 1 FROM vectors v JOIN memories m ON m.id=v.memory_id WHERE m.scope=?1 AND v.model=?2 AND (m.expires_at IS NULL OR m.expires_at>?3) AND NOT EXISTS(SELECT 1 FROM archived a WHERE a.memory_id=m.id) AND (?4 IS NULL OR m.kind=?4))",params![self.scope,model,now(),request.kind],|r|r.get(0))?;
        if !has {
            return Ok(AdaptiveResult {
                hits: initial,
                strategy: "keyword".into(),
                fallback: Some("no indexed vectors".into()),
            });
        }
        let embeddings = p.embed(Role::Query, std::slice::from_ref(&request.query));
        let values = match embeddings.and_then(|v| {
            validate_batch(&model, 1, &v)?;
            Ok(v)
        }) {
            Ok(mut v) => v.remove(0),
            Err(_) => {
                return Ok(AdaptiveResult {
                    hits: initial,
                    strategy: "keyword".into(),
                    fallback: Some("embedding provider unavailable or invalid".into()),
                })
            }
        };
        let mut enriched = request.clone();
        enriched.vector = Some(Vector { model, values });
        match self.recall(&enriched) {
            Ok(hits) => Ok(AdaptiveResult {
                hits,
                strategy: "hybrid".into(),
                fallback: None,
            }),
            Err(_) => Ok(AdaptiveResult {
                hits: initial,
                strategy: "keyword".into(),
                fallback: Some("hybrid search failed".into()),
            }),
        }
    }
}
