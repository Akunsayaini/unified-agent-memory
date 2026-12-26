//! Explicit, evidence-linked memory lifecycle operations.
//! The caller is trusted to distinguish verified observations from guesses.
use super::{hash, now, validate_kind, validate_text, Engine, Memory, NewMemory, MAX_TEXT};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub title: String,
    pub created_at: i64,
    pub closed_at: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub event_type: String,
    pub content: String,
    pub source: String,
    #[serde(default)]
    pub learn_kind: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    pub session_id: i64,
    pub event_type: String,
    pub content: String,
    pub source: String,
    pub created_at: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResult {
    pub event_id: i64,
    pub memory_id: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Revision {
    pub version: i64,
    pub content: String,
    pub source: String,
    pub changed_at: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relation {
    pub source_id: i64,
    pub target_id: i64,
    pub relation: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackSummary {
    pub helpful: i64,
    pub unhelpful: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub id: i64,
    pub deleted: usize,
}

impl Engine {
    pub fn start_session(&self, title: &str) -> Result<Session> {
        validate_text(title, 1024)?;
        self.conn.execute(
            "INSERT INTO sessions(scope,title,created_at) VALUES(?1,?2,?3)",
            params![self.scope, title, now()],
        )?;
        self.session(self.conn.last_insert_rowid())
    }
    pub fn session(&self, id: i64) -> Result<Session> {
        self.conn
            .query_row(
                "SELECT id,title,created_at,closed_at FROM sessions WHERE scope=?1 AND id=?2",
                params![self.scope, id],
                |r| {
                    Ok(Session {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        created_at: r.get(2)?,
                        closed_at: r.get(3)?,
                    })
                },
            )
            .optional()?
            .context("session not found")
    }
    pub fn close_session(&self, id: i64) -> Result<()> {
        ensure!(
            self.conn.execute(
                "UPDATE sessions SET closed_at=COALESCE(closed_at,?1) WHERE scope=?2 AND id=?3",
                params![now(), self.scope, id]
            )? == 1,
            "session not found"
        );
        Ok(())
    }
    /// Persist an explicitly authorized event and optionally learn a memory in one transaction.
    /// Notes and unverified hypotheses cannot be promoted by this deterministic path.
    pub fn observe(&mut self, session: i64, o: Observation) -> Result<IngestResult> {
        validate_text(&o.content, MAX_TEXT)?;
        validate_text(&o.source, 1024)?;
        ensure!(
            matches!(
                o.event_type.as_str(),
                "user_instruction" | "verified_observation" | "task_outcome" | "note"
            ),
            "unsupported event type"
        );
        if let Some(k) = &o.learn_kind {
            validate_kind(k)?;
            ensure!(
                o.event_type != "note",
                "notes cannot be automatically promoted"
            );
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let active: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sessions WHERE scope=?1 AND id=?2 AND closed_at IS NULL)",
            params![self.scope, session],
            |r| r.get(0),
        )?;
        ensure!(active, "session not found or closed");
        tx.execute("INSERT INTO events(session_id,event_type,content,source,created_at) VALUES(?1,?2,?3,?4,?5)",params![session,o.event_type,o.content,o.source,now()])?;
        let event_id = tx.last_insert_rowid();
        let memory_id = if let Some(kind) = o.learn_kind {
            let content = o.content.trim();
            let h = hash(content);
            let reference = format!("session:{session}:event:{event_id}");
            tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope,kind,content_hash) DO NOTHING",params![self.scope,kind,content,reference,h,now(),if kind=="working" {Some(now()+86400)}else{None}])?;
            let id: i64 = tx.query_row(
                "SELECT id FROM memories WHERE scope=?1 AND kind=?2 AND content_hash=?3",
                params![self.scope, kind, h],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO evidence(memory_id,source) VALUES(?1,?2)",
                params![id, reference],
            )?;
            tx.execute(
                "INSERT INTO learned_from(event_id,memory_id) VALUES(?1,?2)",
                params![event_id, id],
            )?;
            Some(id)
        } else {
            None
        };
        tx.commit()?;
        Ok(IngestResult {
            event_id,
            memory_id,
        })
    }
    /// Packs recent complete events, preserving chronology. Budget counts serialized events, not tokens.
    pub fn session_context(
        &self,
        session: i64,
        limit: usize,
        byte_budget: usize,
    ) -> Result<Vec<Event>> {
        self.session(session)?;
        ensure!(
            limit <= 1000 && byte_budget <= 1024 * 1024,
            "context request exceeds limits"
        );
        if limit == 0 || byte_budget == 0 {
            return Ok(vec![]);
        }
        let mut stmt=self.conn.prepare("SELECT e.id,e.session_id,e.event_type,e.content,e.source,e.created_at FROM events e JOIN sessions s ON s.id=e.session_id WHERE s.scope=?1 AND s.id=?2 ORDER BY e.id DESC LIMIT ?3")?;
        let rows = stmt.query_map(params![self.scope, session, limit as i64], |r| {
            Ok(Event {
                id: r.get(0)?,
                session_id: r.get(1)?,
                event_type: r.get(2)?,
                content: r.get(3)?,
                source: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        let mut budget = byte_budget;
        let mut out = Vec::new();
        for row in rows {
            let e = row?;
            let size = serde_json::to_vec(&e)?.len();
            if size > budget {
                break;
            }
            budget -= size;
            out.push(e);
        }
        out.reverse();
        Ok(out)
    }
    /// Removes the session and all memories linked to its events, even if other evidence exists.
    pub fn forget_session(&mut self, id: i64) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sessions WHERE scope=?1 AND id=?2)",
            params![self.scope, id],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(false);
        }
        tx.execute("DELETE FROM memories WHERE scope=?1 AND id IN (SELECT l.memory_id FROM learned_from l JOIN events e ON e.id=l.event_id WHERE e.session_id=?2)",params![self.scope,id])?;
        tx.execute("DELETE FROM memories WHERE scope=?1 AND id IN (SELECT memory_id FROM tasks WHERE session_id=?2)",params![self.scope,id])?;
        tx.execute(
            "DELETE FROM sessions WHERE scope=?1 AND id=?2",
            params![self.scope, id],
        )?;
        tx.commit()?;
        Ok(true)
    }
    pub fn revisions(&self, id: i64) -> Result<Vec<Revision>> {
        self.get(id)?;
        let mut stmt=self.conn.prepare("SELECT v.version,v.content,v.source,v.changed_at FROM memory_versions v JOIN memories m ON m.id=v.memory_id WHERE m.scope=?1 AND m.id=?2 ORDER BY v.version")?;
        let rows = stmt.query_map(params![self.scope, id], |r| {
            Ok(Revision {
                version: r.get(0)?,
                content: r.get(1)?,
                source: r.get(2)?,
                changed_at: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// A trusted caller supplies a summary; UAM links evidence and never pretends to verify its truth.
    /// A changed or deleted input invalidates its derivatives recursively.
    pub fn consolidate(&mut self, ids: &[i64], new: NewMemory) -> Result<Memory> {
        validate_kind(&new.kind)?;
        validate_text(&new.content, MAX_TEXT)?;
        validate_text(&new.source, 1024)?;
        ensure!(
            new.expires_at.is_none_or(|t| t > now()),
            "expiration must be in the future"
        );
        let mut unique = ids.to_vec();
        unique.sort_unstable();
        unique.dedup();
        ensure!(
            (2..=32).contains(&unique.len()),
            "consolidation requires 2..32 distinct sources"
        );
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut effective_expiry = new.expires_at;
        for id in &unique {
            let active:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM memories WHERE scope=?1 AND id=?2 AND (expires_at IS NULL OR expires_at>?3) AND NOT EXISTS(SELECT 1 FROM archived a WHERE a.memory_id=memories.id))",params![self.scope,id,now()],|r|r.get(0))?;
            ensure!(active, "source memory missing, expired or outside scope");
            let expiry: Option<i64> =
                tx.query_row("SELECT expires_at FROM memories WHERE id=?1", [id], |r| {
                    r.get(0)
                })?;
            if let Some(t) = expiry {
                effective_expiry = Some(effective_expiry.map_or(t, |x| x.min(t)));
            }
        }
        let content = new.content.trim();
        // Do not attach a derivation to an existing memory: this also prevents dependency cycles.
        tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![self.scope,new.kind,content,new.source,hash(content),now(),effective_expiry])?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO evidence(memory_id,source) VALUES(?1,?2)",
            params![id, new.source],
        )?;
        for source_id in unique {
            tx.execute(
                "INSERT INTO derivations(source_id,derived_id) VALUES(?1,?2)",
                params![source_id, id],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO evidence(memory_id,source) VALUES(?1,?2)",
                params![id, format!("memory:{source_id}")],
            )?;
        }
        tx.commit()?;
        self.get(id)
    }
    pub fn relate(&mut self, from: i64, to: i64, relation: &str) -> Result<()> {
        validate_text(relation, 128)?;
        ensure!(from != to, "self relation not allowed");
        self.get(from)?;
        self.get(to)?;
        self.conn.execute(
            "INSERT OR IGNORE INTO relations(source_id,target_id,relation) VALUES(?1,?2,?3)",
            params![from, to, relation],
        )?;
        Ok(())
    }
    pub fn related(&self, id: i64, limit: usize) -> Result<Vec<Relation>> {
        self.get(id)?;
        ensure!(limit <= 1000, "limit exceeds maximum");
        let mut stmt=self.conn.prepare("SELECT r.source_id,r.target_id,r.relation FROM relations r JOIN memories a ON a.id=r.source_id JOIN memories b ON b.id=r.target_id WHERE a.scope=?1 AND b.scope=?1 AND (r.source_id=?2 OR r.target_id=?2) ORDER BY r.source_id,r.target_id,r.relation LIMIT ?3")?;
        let rows = stmt.query_map(params![self.scope, id, limit as i64], |r| {
            Ok(Relation {
                source_id: r.get(0)?,
                target_id: r.get(1)?,
                relation: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn feedback(&self, id: i64, helpful: bool) -> Result<FeedbackSummary> {
        self.get(id)?;
        self.conn.execute(
            "INSERT INTO feedback(memory_id,helpful,created_at) VALUES(?1,?2,?3)",
            params![id, helpful, now()],
        )?;
        self.feedback_summary(id)
    }
    pub fn feedback_summary(&self, id: i64) -> Result<FeedbackSummary> {
        self.get(id)?;
        Ok(self.conn.query_row("SELECT COALESCE(SUM(helpful),0),COALESCE(SUM(1-helpful),0) FROM feedback WHERE memory_id=?1",[id],|r|Ok(FeedbackSummary{helpful:r.get(0)?,unhelpful:r.get(1)?}))?)
    }
    /// Durable, explicitly run maintenance. No background process is started.
    pub fn schedule_prune(&self) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO jobs(scope,kind,state,created_at) VALUES(?1,'prune','pending',?2)",
            params![self.scope, now()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }
    pub fn run_next_job(&mut self) -> Result<Option<JobResult>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id:Option<i64>=tx.query_row("SELECT id FROM jobs WHERE scope=?1 AND state='pending' AND kind='prune' ORDER BY id LIMIT 1",[&self.scope],|r|r.get(0)).optional()?;
        let Some(id) = id else {
            return Ok(None);
        };
        let deleted = tx.execute(
            "DELETE FROM memories WHERE scope=?1 AND pinned=0 AND expires_at<=?2",
            params![self.scope, now()],
        )?;
        tx.execute(
            "UPDATE jobs SET state='completed',completed_at=?1,result_count=?2 WHERE id=?3",
            params![now(), deleted as i64, id],
        )?;
        tx.commit()?;
        Ok(Some(JobResult { id, deleted }))
    }
}
