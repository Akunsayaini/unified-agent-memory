//! Evidence-linked proposal review; model suggestions never become active without approval.
use super::{hash, now, validate_kind, validate_text, Engine, Memory, NewMemory, MAX_TEXT};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Proposal {
    pub id: i64,
    pub event_id: i64,
    pub kind: String,
    pub content: String,
    pub created_at: i64,
}
fn read(r: &rusqlite::Row<'_>) -> rusqlite::Result<Proposal> {
    Ok(Proposal {
        id: r.get(0)?,
        event_id: r.get(1)?,
        kind: r.get(2)?,
        content: r.get(3)?,
        created_at: r.get(4)?,
    })
}
impl Engine {
    pub fn propose(&mut self, event_id: i64, kind: &str, content: &str) -> Result<Proposal> {
        validate_kind(kind)?;
        validate_text(content, MAX_TEXT)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM events e JOIN sessions s ON s.id=e.session_id WHERE s.scope=?1 AND e.id=?2)",params![self.scope,event_id],|r|r.get(0))?;
        ensure!(exists, "evidence event not found");
        let content = content.trim();
        let h = hash(content);
        tx.execute("INSERT INTO proposals(event_id,kind,content,content_hash,created_at) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(event_id,kind,content_hash) DO NOTHING",params![event_id,kind,content,h,now()])?;
        let p=tx.query_row("SELECT id,event_id,kind,content,created_at FROM proposals WHERE event_id=?1 AND kind=?2 AND content_hash=?3",params![event_id,kind,h],read)?;
        tx.commit()?;
        Ok(p)
    }
    pub fn proposals(&self, limit: usize) -> Result<Vec<Proposal>> {
        ensure!(limit <= 1000, "limit exceeds maximum");
        let mut st=self.conn.prepare("SELECT p.id,p.event_id,p.kind,p.content,p.created_at FROM proposals p JOIN events e ON e.id=p.event_id JOIN sessions s ON s.id=e.session_id WHERE s.scope=?1 ORDER BY p.id LIMIT ?2")?;
        let rows = st.query_map(params![self.scope, limit as i64], read)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Approval is a trusted host/user action. It does not independently prove a claim.
    pub fn approve(&mut self, proposal: i64) -> Result<Memory> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (p,session)=tx.query_row("SELECT p.id,p.event_id,p.kind,p.content,p.created_at,e.session_id FROM proposals p JOIN events e ON e.id=p.event_id JOIN sessions s ON s.id=e.session_id WHERE s.scope=?1 AND p.id=?2",params![self.scope,proposal],|r|Ok((read(r)?,r.get::<_,i64>(5)?))).optional()?.context("proposal not found")?;
        let source = format!("session:{session}:event:{}", p.event_id);
        let h = hash(&p.content);
        tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope,kind,content_hash) DO NOTHING",params![self.scope,p.kind,p.content,source,h,now(),if p.kind=="working" {Some(now()+86400)}else{None}])?;
        let id: i64 = tx.query_row(
            "SELECT id FROM memories WHERE scope=?1 AND kind=?2 AND content_hash=?3",
            params![self.scope, p.kind, h],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO evidence(memory_id,source) VALUES(?1,?2)",
            params![id, source],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO learned_from(event_id,memory_id) VALUES(?1,?2)",
            params![p.event_id, id],
        )?;
        tx.execute("DELETE FROM proposals WHERE id=?1", [proposal])?;
        tx.commit()?;
        self.get(id)
    }
    pub fn reject(&mut self, proposal: i64) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM proposals WHERE id=?1 AND event_id IN (SELECT e.id FROM events e JOIN sessions s ON s.id=e.session_id WHERE s.scope=?2)",params![proposal,self.scope])?==1)
    }
    /// A lossy, scoped export of current active independent records, not a database backup.
    /// Linked derived summaries and event-linked memories are omitted to avoid orphan provenance.
    pub fn export_records(&self, limit: usize) -> Result<Vec<NewMemory>> {
        ensure!(limit <= 10000, "limit exceeds maximum");
        let mut st=self.conn.prepare("SELECT kind,content,source,expires_at FROM memories m WHERE scope=?1 AND (expires_at IS NULL OR expires_at>?2) AND NOT EXISTS(SELECT 1 FROM archived a WHERE a.memory_id=m.id) AND NOT EXISTS(SELECT 1 FROM tasks t WHERE t.memory_id=m.id AND t.resolved_at IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM derivations d WHERE d.derived_id=m.id) AND NOT EXISTS(SELECT 1 FROM learned_from l WHERE l.memory_id=m.id) ORDER BY id LIMIT ?3")?;
        let rows = st.query_map(params![self.scope, now(), limit as i64], |r| {
            Ok(NewMemory {
                kind: r.get(0)?,
                content: r.get(1)?,
                source: r.get(2)?,
                expires_at: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Import a bounded array in one transaction; exact duplicates retain existing metadata.
    pub fn import_records(&mut self, records: &[NewMemory]) -> Result<usize> {
        ensure!(records.len() <= 10000, "too many records");
        let mut bytes = 0usize;
        for r in records {
            validate_kind(&r.kind)?;
            validate_text(&r.content, MAX_TEXT)?;
            validate_text(&r.source, 1024)?;
            ensure!(
                r.expires_at.is_none_or(|t| t > now()),
                "expiration must be in the future"
            );
            bytes = bytes.saturating_add(r.content.len() + r.source.len());
            ensure!(bytes <= 16 * 1024 * 1024, "import payload too large");
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut inserted = 0;
        for r in records {
            let content = r.content.trim();
            let h = hash(content);
            inserted+=tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope,kind,content_hash) DO NOTHING",params![self.scope,r.kind,content,r.source,h,now(),r.expires_at])?;
            let id: i64 = tx.query_row(
                "SELECT id FROM memories WHERE scope=?1 AND kind=?2 AND content_hash=?3",
                params![self.scope, r.kind, h],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO evidence(memory_id,source) VALUES(?1,?2)",
                params![id, r.source],
            )?;
        }
        tx.commit()?;
        Ok(inserted)
    }
}
