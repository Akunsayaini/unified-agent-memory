//! Structured facts, conservative conflict handling, retention, and optional retrieval improvements.
use super::{
    cosine, hash, now, read_memory, validate_text, validate_vector, Engine, Hit, Memory, NewMemory,
    Recall, Vector, FIELDS, MAX_TEXT,
};
use anyhow::{ensure, Result};
use rusqlite::{params, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Serialize, Deserialize)]
pub struct FactInput {
    pub subject: String,
    pub predicate: String,
    pub value: String,
    pub source: String,
    /// 0=unverified, 1=confirmed, 2=verified, 3=explicit authorized correction.
    pub authority: u8,
}
#[derive(Debug, Serialize)]
pub struct FactResult {
    pub memory_id: i64,
    pub outcome: String,
    pub conflict_id: Option<i64>,
}
#[derive(Debug, Serialize)]
pub struct Conflict {
    pub id: i64,
    pub content: String,
    pub source: String,
    pub authority: u8,
}
#[derive(Debug, Serialize)]
pub struct Doctor {
    pub quick_check: String,
    pub foreign_key_errors: i64,
    pub schema_version: i64,
}
#[derive(Debug, Serialize)]
pub struct Task {
    pub memory: Memory,
    pub resolved_at: Option<i64>,
}
#[derive(Debug, Serialize)]
pub struct Summary {
    pub through_event: i64,
    pub content: String,
    pub source: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RankOptions {
    pub keyword_weight: f64,
    pub vector_weight: f64,
    pub structured_weight: f64,
    pub rrf_k: f64,
    pub metadata_weight: f64,
    pub relationship_weight: f64,
    pub lexical_rerank_weight: f64,
}
impl Default for RankOptions {
    fn default() -> Self {
        Self {
            keyword_weight: 0.4,
            vector_weight: 0.4,
            structured_weight: 0.2,
            rrf_k: 60.,
            metadata_weight: 0.15,
            relationship_weight: 0.,
            lexical_rerank_weight: 0.,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct DuplicateCandidate {
    pub memory_id: i64,
    pub lexical: f64,
    pub semantic: Option<f64>,
}
fn tokens(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(str::to_lowercase)
        .collect()
}
fn overlap(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    let n = a.union(b).count();
    if n == 0 {
        0.
    } else {
        a.intersection(b).count() as f64 / n as f64
    }
}
pub(crate) fn decode_vector(bytes: &[u8], dims: usize) -> Result<Vec<f32>> {
    if bytes.len() == dims * 4 {
        return Ok(bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|x| f32::from_le_bytes(*x))
            .collect());
    }
    ensure!(bytes.len() == dims, "corrupt vector");
    Ok(bytes.iter().map(|x| (*x as i8) as f32).collect())
}
impl Engine {
    pub fn doctor(&self) -> Result<Doctor> {
        Ok(Doctor {
            quick_check: self
                .conn
                .query_row("PRAGMA quick_check", [], |r| r.get(0))?,
            foreign_key_errors: self.conn.query_row(
                "SELECT count(*) FROM pragma_foreign_key_check",
                [],
                |r| r.get(0),
            )?,
            schema_version: self
                .conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))?,
        })
    }
    pub fn archive(&mut self, id: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let allowed:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM memories m WHERE m.id=?1 AND m.scope=?2 AND m.pinned=0 AND m.kind NOT IN ('user','prospective') AND NOT EXISTS(SELECT 1 FROM fact_keys f WHERE f.memory_id=m.id))",params![id,self.scope],|r|r.get(0))?;
        ensure!(allowed, "memory missing or protected");
        tx.execute(
            "INSERT OR IGNORE INTO archived(memory_id,archived_at) VALUES(?1,?2)",
            params![id, now()],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn restore(&mut self, id: i64) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM archived WHERE memory_id=?1 AND EXISTS(SELECT 1 FROM memories WHERE id=?1 AND scope=?2)",params![id,self.scope])?==1)
    }
    pub fn archived(&self, limit: usize) -> Result<Vec<Memory>> {
        ensure!(limit <= 1000, "limit exceeds maximum");
        let sql=format!("SELECT {FIELDS} FROM memories m JOIN archived a ON a.memory_id=m.id WHERE m.scope=?1 ORDER BY a.archived_at DESC,m.id LIMIT ?2");
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map(params![self.scope, limit as i64], read_memory)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn set_quality(&self, id: i64, importance: f64, confidence: f64) -> Result<()> {
        ensure!(
            (0.0..=1.0).contains(&importance) && (0.0..=1.0).contains(&confidence),
            "invalid quality"
        );
        self.get(id)?;
        self.conn.execute("INSERT INTO memory_quality VALUES(?1,?2,?3) ON CONFLICT(memory_id) DO UPDATE SET importance=excluded.importance,confidence=excluded.confidence",params![id,importance,confidence])?;
        Ok(())
    }
    /// Suggest low-utility records for archival; no automatic permanent deletion.
    pub fn retention_candidates(&self, limit: usize) -> Result<Vec<i64>> {
        ensure!(limit <= 1000, "limit exceeds maximum");
        let mut st=self.conn.prepare("SELECT m.id FROM memories m LEFT JOIN memory_quality q ON q.memory_id=m.id WHERE m.scope=?1 AND m.pinned=0 AND m.kind IN ('working','episodic') AND NOT EXISTS(SELECT 1 FROM archived a WHERE a.memory_id=m.id) AND NOT EXISTS(SELECT 1 FROM fact_keys f WHERE f.memory_id=m.id) AND (0.35*COALESCE(q.importance,0.5)+0.30*COALESCE(q.confidence,0.5)+0.20*COALESCE((SELECT AVG(helpful) FROM feedback WHERE memory_id=m.id),0.5)+0.15*MAX(0.0,1.0-(?2-m.created_at)/2592000.0))<0.25 ORDER BY m.created_at,m.id LIMIT ?3")?;
        let rows = st.query_map(params![self.scope, now(), limit as i64], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Exact fact keys identify possible contradictions. Authority is assigned by the trusted host.
    /// Equal/lower-authority contradictory claims are held outside active retrieval.
    pub fn put_fact(&mut self, f: &FactInput) -> Result<FactResult> {
        validate_text(&f.subject, 512)?;
        validate_text(&f.predicate, 512)?;
        validate_text(&f.value, MAX_TEXT / 2)?;
        validate_text(&f.source, 1024)?;
        ensure!(
            (1..=3).contains(&f.authority),
            "unverified facts require proposal review"
        );
        let subject = f.subject.trim().to_owned();
        let predicate = f.predicate.trim().to_owned();
        let content = format!("{subject} | {predicate} | {}", f.value.trim());
        let h = hash(&content);
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old:Option<(i64,u8,String)>=tx.query_row("SELECT m.id,f.authority,m.content FROM fact_keys f JOIN memories m ON m.id=f.memory_id WHERE f.scope=?1 AND f.subject=?2 AND f.predicate=?3",params![self.scope,subject,predicate],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
        let result = match old {
            Some((id, _, previous)) if previous == content => {
                tx.execute(
                    "INSERT OR IGNORE INTO evidence VALUES(?1,?2)",
                    params![id, f.source],
                )?;
                tx.execute(
                    "UPDATE fact_keys SET authority=MAX(authority,?1) WHERE memory_id=?2",
                    params![f.authority, id],
                )?;
                FactResult {
                    memory_id: id,
                    outcome: "confirmed".into(),
                    conflict_id: None,
                }
            }
            Some((id, authority, _)) if f.authority <= authority && f.authority != 3 => {
                tx.execute("INSERT INTO fact_conflicts(memory_id,content,source,authority,created_at) VALUES(?1,?2,?3,?4,?5)",params![id,content,f.source,f.authority,now()])?;
                FactResult {
                    memory_id: id,
                    outcome: "conflict_pending".into(),
                    conflict_id: Some(tx.last_insert_rowid()),
                }
            }
            Some((id, _, _)) => {
                tx.execute("UPDATE memories SET content=?1,source=?2,content_hash=?3,version=version+1 WHERE id=?4",params![content,f.source,h,id])?;
                tx.execute("DELETE FROM vectors WHERE memory_id=?1", [id])?;
                tx.execute("DELETE FROM evidence WHERE memory_id=?1", [id])?;
                tx.execute("INSERT INTO evidence VALUES(?1,?2)", params![id, f.source])?;
                tx.execute(
                    "UPDATE fact_keys SET authority=?1 WHERE memory_id=?2",
                    params![f.authority, id],
                )?;
                FactResult {
                    memory_id: id,
                    outcome: "superseded".into(),
                    conflict_id: None,
                }
            }
            None => {
                tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at) VALUES(?1,'semantic',?2,?3,?4,?5)",params![self.scope,content,f.source,h,now()])?;
                let id = tx.last_insert_rowid();
                tx.execute("INSERT INTO evidence VALUES(?1,?2)", params![id, f.source])?;
                tx.execute(
                    "INSERT INTO fact_keys VALUES(?1,?2,?3,?4,?5)",
                    params![self.scope, subject, predicate, id, f.authority],
                )?;
                FactResult {
                    memory_id: id,
                    outcome: "created".into(),
                    conflict_id: None,
                }
            }
        };
        tx.commit()?;
        Ok(result)
    }
    pub fn conflicts(&self, id: i64) -> Result<Vec<Conflict>> {
        self.get(id)?;
        let mut st=self.conn.prepare("SELECT id,content,source,authority FROM fact_conflicts WHERE memory_id=?1 ORDER BY id LIMIT 1000")?;
        let rows = st.query_map([id], |r| {
            Ok(Conflict {
                id: r.get(0)?,
                content: r.get(1)?,
                source: r.get(2)?,
                authority: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn fact(&self, subject: &str, predicate: &str) -> Result<Option<Memory>> {
        let id: Option<i64> = self
            .conn
            .query_row(
                "SELECT memory_id FROM fact_keys WHERE scope=?1 AND subject=?2 AND predicate=?3",
                params![self.scope, subject.trim(), predicate.trim()],
                |r| r.get(0),
            )
            .optional()?;
        id.map(|i| self.get(i)).transpose()
    }
    /// Int8 symmetric quantization. The scale cancels in cosine ranking.
    pub fn quantize_vector(&mut self, id: i64, version: i64, v: &Vector) -> Result<()> {
        validate_vector(v)?;
        let max = v.values.iter().map(|x| x.abs()).fold(0.0_f32, f32::max) as f64;
        let bytes: Vec<u8> = v
            .values
            .iter()
            .map(|x| (((*x as f64 / max) * 127.).round() as i8) as u8)
            .collect();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed=tx.execute("INSERT INTO vectors(memory_id,model,dimensions,vector) SELECT id,?1,?2,?3 FROM memories WHERE scope=?4 AND id=?5 AND version=?6 ON CONFLICT(memory_id,model) DO UPDATE SET dimensions=excluded.dimensions,vector=excluded.vector",params![v.model,v.values.len() as i64,bytes,self.scope,id,version])?;
        ensure!(changed == 1, "memory not found or stale version");
        tx.commit()?;
        Ok(())
    }
    /// Similarity is only a review signal; never automatically merge or discard contradictory statements.
    pub fn duplicate_candidates(&self, query: &Recall) -> Result<Vec<DuplicateCandidate>> {
        let _snapshot = self.conn.unchecked_transaction()?;
        let mut q = query.clone();
        q.limit = 100;
        q.byte_budget = 1024 * 1024;
        let a = tokens(&q.query);
        let mut out = Vec::new();
        for hit in self.recall_snapshot(&q)? {
            let lexical = overlap(&a, &tokens(&hit.memory.content));
            let semantic = if let Some(v) = &q.vector {
                let bytes:Option<Vec<u8>>=self.conn.query_row("SELECT vector FROM vectors WHERE memory_id=?1 AND model=?2 AND dimensions=?3",params![hit.memory.id,v.model,v.values.len() as i64],|r|r.get(0)).optional()?;
                bytes
                    .map(|b| decode_vector(&b, v.values.len()).and_then(|x| cosine(&x, &v.values)))
                    .transpose()?
            } else {
                None
            };
            if lexical >= 0.4 || semantic.is_some_and(|s| s >= 0.8) {
                out.push(DuplicateCandidate {
                    memory_id: hit.memory.id,
                    lexical,
                    semantic,
                });
            }
        }
        Ok(out)
    }
    /// Optional weighted RRF with exact structured lookup, bounded one-hop expansion and lexical reranking.
    pub fn ranked_recall(&self, request: &Recall, opt: &RankOptions) -> Result<Vec<Hit>> {
        ensure!(
            request.limit <= 100 && request.byte_budget <= 1024 * 1024,
            "request exceeds limits"
        );
        for weight in [
            opt.keyword_weight,
            opt.vector_weight,
            opt.structured_weight,
            opt.metadata_weight,
            opt.relationship_weight,
            opt.lexical_rerank_weight,
        ] {
            ensure!((0.0..=1.0).contains(&weight), "invalid ranking weight");
        }
        ensure!((1.0..=1000.0).contains(&opt.rrf_k), "invalid rrf k");
        if request.limit == 0 || request.byte_budget == 0 {
            return Ok(vec![]);
        }
        let _snapshot = self.conn.unchecked_transaction()?;
        let mut scores: HashMap<i64, (Memory, f64)> = HashMap::new();
        let mut lex = request.clone();
        lex.vector = None;
        lex.limit = 50;
        lex.byte_budget = 1024 * 1024;
        let mut vecq = lex.clone();
        vecq.query.clear();
        vecq.vector = request.vector.clone();
        let structured: Vec<Hit> = if request.query.trim().is_empty() {
            vec![]
        } else {
            let sql=format!("SELECT {FIELDS} FROM memories m JOIN fact_keys f ON f.memory_id=m.id WHERE m.scope=?1 AND (f.subject=?2 COLLATE NOCASE OR f.predicate=?2 COLLATE NOCASE OR m.content=?2 COLLATE NOCASE) AND (?3 IS NULL OR m.kind=?3) AND (m.expires_at IS NULL OR m.expires_at>?4) LIMIT 20");
            let mut st = self.conn.prepare(&sql)?;
            let rows = st.query_map(
                params![self.scope, request.query.trim(), request.kind, now()],
                read_memory,
            )?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .map(|memory| Hit { memory, score: 0. })
                .collect()
        };
        let lexical = if request.query.trim().is_empty() && request.vector.is_some() {
            vec![]
        } else {
            self.recall_snapshot(&lex)?
        };
        let vector = if request.vector.is_some() {
            self.recall_snapshot(&vecq)?
        } else {
            vec![]
        };
        for (hits, w) in [
            (lexical, opt.keyword_weight),
            (vector, opt.vector_weight),
            (structured, opt.structured_weight),
        ] {
            if w == 0. {
                continue;
            }
            for (i, h) in hits.into_iter().enumerate() {
                let entry = scores.entry(h.memory.id).or_insert((h.memory, 0.));
                entry.1 += w / (opt.rrf_k + 1. + i as f64);
            }
        }
        if opt.relationship_weight > 0. {
            let mut seeds: Vec<_> = scores.iter().map(|(id, (_, s))| (*id, *s)).collect();
            seeds.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            let mut added = 0;
            for (id, s) in seeds.into_iter().take(5) {
                for rel in self.related(id, 10)? {
                    let other = if rel.source_id == id {
                        rel.target_id
                    } else {
                        rel.source_id
                    };
                    if scores.contains_key(&other) {
                        continue;
                    }
                    let m = self.get(other)?;
                    let active: bool = self.conn.query_row(
                        "SELECT NOT EXISTS(SELECT 1 FROM archived WHERE memory_id=?1) AND NOT EXISTS(SELECT 1 FROM tasks WHERE memory_id=?1 AND resolved_at IS NOT NULL)",
                        [other],
                        |r| r.get(0),
                    )?;
                    if !active
                        || m.expires_at.is_some_and(|t| t <= now())
                        || request.kind.as_ref().is_some_and(|k| k != &m.kind)
                    {
                        continue;
                    }
                    scores.insert(other, (m, s * opt.relationship_weight));
                    added += 1;
                    if added >= 10 {
                        break;
                    }
                }
                if added >= 10 {
                    break;
                }
            }
        }
        let peak = scores.values().map(|(_, s)| *s).fold(0.0_f64, f64::max);
        let q = tokens(&request.query);
        for (id, (m, s)) in &mut scores {
            let (importance,confidence):(f64,f64)=self.conn.query_row("SELECT COALESCE((SELECT importance FROM memory_quality WHERE memory_id=?1),0.5),COALESCE((SELECT confidence FROM memory_quality WHERE memory_id=?1),0.5)",[id],|r|Ok((r.get(0)?,r.get(1)?)))?;
            let f = self.feedback_summary(*id)?;
            let helpful = (f.helpful as f64 + 1.) / ((f.helpful + f.unhelpful) as f64 + 2.);
            let recent = if matches!(m.kind.as_str(), "working" | "episodic") {
                (-((now() - m.created_at).max(0) as f64) / 2592000.).exp()
            } else {
                1.
            };
            let metadata = 0.3 * confidence + 0.2 * importance + 0.25 * helpful + 0.25 * recent;
            *s = (*s / peak) * (1. - opt.metadata_weight)
                + metadata * opt.metadata_weight
                + opt.lexical_rerank_weight * overlap(&q, &tokens(&m.content));
        }
        let mut hits: Vec<_> = scores
            .into_values()
            .map(|(memory, score)| Hit { memory, score })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then(a.memory.id.cmp(&b.memory.id))
        });
        let mut remaining = request.byte_budget;
        let mut out = Vec::new();
        for h in hits {
            let cost = serde_json::to_vec(&h.memory)?.len();
            if cost <= remaining {
                remaining -= cost;
                out.push(h);
                if out.len() == request.limit {
                    break;
                }
            }
        }
        Ok(out)
    }
    pub fn add_task(&mut self, session: Option<i64>, content: &str, source: &str) -> Result<Task> {
        validate_text(content, MAX_TEXT)?;
        validate_text(source, 1024)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(s) = session {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sessions WHERE scope=?1 AND id=?2)",
                params![self.scope, s],
                |r| r.get(0),
            )?;
            ensure!(exists, "session not found");
        }
        let h = hash(content);
        tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at) VALUES(?1,'prospective',?2,?3,?4,?5)",params![self.scope,content.trim(),source,h,now()])?;
        let id = tx.last_insert_rowid();
        tx.execute("INSERT INTO evidence VALUES(?1,?2)", params![id, source])?;
        tx.execute(
            "INSERT INTO tasks(memory_id,session_id) VALUES(?1,?2)",
            params![id, session],
        )?;
        tx.commit()?;
        Ok(Task {
            memory: self.get(id)?,
            resolved_at: None,
        })
    }
    pub fn resolve_task(&self, id: i64) -> Result<()> {
        self.get(id)?;
        ensure!(
            self.conn.execute(
                "UPDATE tasks SET resolved_at=COALESCE(resolved_at,?1) WHERE memory_id=?2",
                params![now(), id]
            )? == 1,
            "task not found"
        );
        Ok(())
    }
    pub fn tasks(&self, session: Option<i64>, open_only: bool) -> Result<Vec<Task>> {
        if let Some(s) = session {
            self.session(s)?;
        }
        let sql=format!("SELECT {FIELDS},t.resolved_at FROM tasks t JOIN memories m ON m.id=t.memory_id WHERE m.scope=?1 AND (?2 IS NULL OR t.session_id=?2) AND (?3=0 OR t.resolved_at IS NULL) ORDER BY m.id LIMIT 1000");
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map(params![self.scope, session, open_only], |r| {
            Ok(Task {
                memory: read_memory(r)?,
                resolved_at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn save_summary(
        &self,
        session: i64,
        through_event: i64,
        content: &str,
        source: &str,
    ) -> Result<()> {
        validate_text(content, MAX_TEXT)?;
        validate_text(source, 1024)?;
        let changed=self.conn.execute("INSERT INTO session_summaries(session_id,through_event,content,source) SELECT s.id,e.id,?1,?2 FROM sessions s JOIN events e ON e.session_id=s.id WHERE s.scope=?3 AND s.id=?4 AND e.id=?5 ON CONFLICT(session_id) DO UPDATE SET through_event=excluded.through_event,content=excluded.content,source=excluded.source WHERE excluded.through_event>=session_summaries.through_event",params![content,source,self.scope,session,through_event])?;
        ensure!(changed == 1, "missing evidence or outdated summary");
        Ok(())
    }
    pub fn summary(&self, session: i64) -> Result<Option<Summary>> {
        self.session(session)?;
        Ok(self
            .conn
            .query_row(
                "SELECT through_event,content,source FROM session_summaries WHERE session_id=?1",
                [session],
                |r| {
                    Ok(Summary {
                        through_event: r.get(0)?,
                        content: r.get(1)?,
                        source: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }
    /// Reviewable reflection: evidence-backed candidate summaries, not generated claims.
    pub fn reflect(&self, query: &str) -> Result<Vec<Hit>> {
        self.recall(&Recall {
            query: query.into(),
            kind: Some("episodic".into()),
            limit: 8,
            byte_budget: 8192,
            vector: None,
        })
    }
    pub fn consolidate_exact_events(&mut self, ids: &[i64], kind: &str) -> Result<Memory> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        ensure!(
            (2..=32).contains(&ids.len()),
            "require 2..32 evidence records"
        );
        let mut contents = Vec::new();
        for id in &ids {
            let m = self.get(*id)?;
            contents.push(format!("[memory:{}] {}", m.id, m.content));
        }
        let content = contents.join("\n");
        self.consolidate(
            &ids,
            NewMemory {
                kind: kind.into(),
                content,
                source: "deterministic:evidence_bundle".into(),
                expires_at: None,
            },
        )
    }
}
