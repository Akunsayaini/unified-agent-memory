//! Local memory storage. Scope selection is a trusted host operation, not user authentication.
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub mod advanced;
pub mod config;
pub mod context;
pub mod embedding;
pub mod lifecycle;
pub mod maintenance;
pub mod proposals;

const MAX_TEXT: usize = 64 * 1024;
const MAX_VECTOR: usize = 4096;
const MAX_SCAN: usize = 10_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Memory {
    pub id: i64,
    pub scope: String,
    pub kind: String,
    pub content: String,
    pub source: String,
    pub created_at: i64,
    pub version: i64,
    pub pinned: bool,
    pub expires_at: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMemory {
    pub kind: String,
    pub content: String,
    pub source: String,
    #[serde(default)]
    pub expires_at: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hit {
    pub memory: Memory,
    pub score: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vector {
    pub model: String,
    pub values: Vec<f32>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recall {
    pub query: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default = "default_budget")]
    pub byte_budget: usize,
    #[serde(default)]
    pub vector: Option<Vector>,
}
fn default_limit() -> usize {
    8
}
fn default_budget() -> usize {
    8192
}
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.trim().as_bytes()))
}
fn validate_kind(kind: &str) -> Result<()> {
    ensure!(
        matches!(
            kind,
            "working"
                | "episodic"
                | "semantic"
                | "procedural"
                | "user"
                | "project"
                | "prospective"
                | "relational"
        ),
        "unknown memory kind"
    );
    Ok(())
}
fn validate_text(s: &str, max: usize) -> Result<()> {
    ensure!(
        !s.trim().is_empty() && s.len() <= max && !s.contains('\0'),
        "invalid text length or NUL"
    );
    ensure!(
        !maintenance::looks_like_secret(s),
        "possible credential or private key; refusing to persist or process"
    );
    Ok(())
}
fn validate_vector(v: &Vector) -> Result<()> {
    validate_text(&v.model, 256)?;
    ensure!(
        !v.values.is_empty() && v.values.len() <= MAX_VECTOR,
        "invalid vector dimensions"
    );
    ensure!(v.values.iter().all(|x| x.is_finite()), "non-finite vector");
    ensure!(v.values.iter().any(|x| *x != 0.0), "zero vector");
    Ok(())
}
fn read_memory(r: &rusqlite::Row<'_>) -> rusqlite::Result<Memory> {
    Ok(Memory {
        id: r.get(0)?,
        scope: r.get(1)?,
        kind: r.get(2)?,
        content: r.get(3)?,
        source: r.get(4)?,
        created_at: r.get(5)?,
        version: r.get(6)?,
        pinned: r.get(7)?,
        expires_at: r.get(8)?,
    })
}
const FIELDS: &str =
    "m.id,m.scope,m.kind,m.content,m.source,m.created_at,m.version,m.pinned,m.expires_at";
const ACTIVE: &str = "(m.expires_at IS NULL OR m.expires_at > ?2) AND m.scope = ?1 AND NOT EXISTS (SELECT 1 FROM archived a WHERE a.memory_id=m.id) AND NOT EXISTS (SELECT 1 FROM tasks t WHERE t.memory_id=m.id AND t.resolved_at IS NOT NULL)";

pub struct Engine {
    conn: Connection,
    scope: String,
}
impl Engine {
    pub fn open(path: impl AsRef<Path>, scope: &str) -> Result<Self> {
        validate_text(scope, 512)?;
        let path = path.as_ref();
        #[cfg(unix)]
        if path != Path::new(":memory:") && !path.exists() {
            use std::os::unix::fs::OpenOptionsExt;
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
            {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA secure_delete=ON; PRAGMA recursive_triggers=ON; PRAGMA cache_size=-8192;")?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        ensure!(
            (0..=5).contains(&version),
            "unsupported schema version {version}"
        );
        let migrations = [
            include_str!("schema.sql"),
            include_str!("schema_v2.sql"),
            include_str!("schema_v3.sql"),
            include_str!("schema_v4.sql"),
            include_str!("schema_v5.sql"),
        ];
        for sql in migrations.iter().skip(version as usize) {
            let sql = sql
                .trim()
                .strip_prefix("BEGIN IMMEDIATE;")
                .context("missing migration transaction")?
                .trim()
                .strip_suffix("COMMIT;")
                .context("missing migration commit")?;
            tx.execute_batch(sql)?;
        }
        tx.commit()?;
        Ok(Self {
            conn,
            scope: scope.to_owned(),
        })
    }
    /// Read-only service mode: the database must already exist and be migrated.
    pub fn open_read_only(path: impl AsRef<Path>, scope: &str) -> Result<Self> {
        validate_text(scope, 512)?;
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(
            "PRAGMA query_only=ON; PRAGMA foreign_keys=ON; PRAGMA cache_size=-8192;",
        )?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        ensure!(
            version == 5,
            "initialize or migrate the database with a writable command first"
        );
        Ok(Self {
            conn,
            scope: scope.to_owned(),
        })
    }
    pub fn remember(&mut self, mut new: NewMemory) -> Result<Memory> {
        if new.kind == "working" && new.expires_at.is_none() {
            new.expires_at = Some(now() + 86400);
        }
        validate_kind(&new.kind)?;
        validate_text(&new.content, MAX_TEXT)?;
        validate_text(&new.source, 1024)?;
        ensure!(
            new.expires_at.is_none_or(|t| t > now()),
            "expiration must be in the future"
        );
        let content = new.content.trim();
        let h = hash(content);
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope,kind,content_hash) DO NOTHING", params![self.scope,new.kind,content,new.source,h,now(),new.expires_at])?;
        let id: i64 = tx.query_row(
            "SELECT id FROM memories WHERE scope=?1 AND kind=?2 AND content_hash=?3",
            params![self.scope, new.kind, h],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO evidence(memory_id,source) VALUES(?1,?2)",
            params![id, new.source],
        )?;
        tx.commit()?;
        self.get(id)
    }
    pub fn get(&self, id: i64) -> Result<Memory> {
        self.conn
            .query_row(
                &format!("SELECT {FIELDS} FROM memories m WHERE m.scope=?1 AND m.id=?2"),
                params![self.scope, id],
                read_memory,
            )
            .optional()?
            .context("memory not found")
    }
    pub fn update(
        &mut self,
        id: i64,
        expected_version: i64,
        content: &str,
        source: &str,
    ) -> Result<Memory> {
        validate_text(content, MAX_TEXT)?;
        validate_text(source, 1024)?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let changed = tx.execute("UPDATE memories SET content=?1,source=?2,content_hash=?3,version=version+1 WHERE scope=?4 AND id=?5 AND version=?6 AND NOT EXISTS(SELECT 1 FROM fact_keys WHERE memory_id=memories.id)", params![content.trim(),source,hash(content),self.scope,id,expected_version])?;
        ensure!(changed == 1, "memory not found or version conflict");
        tx.execute("DELETE FROM vectors WHERE memory_id=?1", [id])?;
        tx.execute("DELETE FROM evidence WHERE memory_id=?1", [id])?;
        tx.execute(
            "INSERT INTO evidence(memory_id,source) VALUES(?1,?2)",
            params![id, source],
        )?;
        tx.commit()?;
        self.get(id)
    }
    pub fn forget(&mut self, id: i64) -> Result<bool> {
        Ok(self.conn.execute(
            "DELETE FROM memories WHERE scope=?1 AND id=?2",
            params![self.scope, id],
        )? == 1)
    }
    pub fn pin(&mut self, id: i64, pinned: bool) -> Result<Memory> {
        ensure!(
            self.conn.execute(
                "UPDATE memories SET pinned=?1 WHERE scope=?2 AND id=?3",
                params![pinned, self.scope, id]
            )? == 1,
            "memory not found"
        );
        self.get(id)
    }
    pub fn prune(&mut self) -> Result<usize> {
        Ok(self.conn.execute(
            "DELETE FROM memories WHERE scope=?1 AND pinned=0 AND expires_at<=?2",
            params![self.scope, now()],
        )?)
    }
    pub fn count(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT count(*) FROM memories WHERE scope=?1",
            [&self.scope],
            |r| r.get(0),
        )?)
    }
    pub fn evidence(&self, id: i64) -> Result<Vec<String>> {
        self.get(id)?;
        let mut stmt = self
            .conn
            .prepare("SELECT source FROM evidence WHERE memory_id=?1 ORDER BY source")?;
        let rows = stmt.query_map([id], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn set_vector(&mut self, id: i64, version: i64, v: &Vector) -> Result<()> {
        validate_vector(v)?;
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let actual: Option<i64> = tx
            .query_row(
                "SELECT version FROM memories WHERE scope=?1 AND id=?2",
                params![self.scope, id],
                |r| r.get(0),
            )
            .optional()?;
        ensure!(
            actual == Some(version),
            "memory not found or stale vector version"
        );
        let bytes: Vec<u8> = v.values.iter().flat_map(|f| f.to_le_bytes()).collect();
        tx.execute("INSERT INTO vectors(memory_id,model,dimensions,vector) VALUES(?1,?2,?3,?4) ON CONFLICT(memory_id,model) DO UPDATE SET dimensions=excluded.dimensions,vector=excluded.vector", params![id,v.model,v.values.len() as i64,bytes])?;
        tx.commit()?;
        Ok(())
    }
    /// Searches only the selected scope. FTS input is escaped; vector scans are bounded.
    pub fn recall(&self, request: &Recall) -> Result<Vec<Hit>> {
        let _snapshot = self.conn.unchecked_transaction()?;
        self.recall_snapshot(request)
    }
    pub(crate) fn recall_snapshot(&self, request: &Recall) -> Result<Vec<Hit>> {
        ensure!(
            request.query.len() <= MAX_TEXT
                && request.limit <= 100
                && request.byte_budget <= 1024 * 1024,
            "request exceeds limits"
        );
        if let Some(kind) = &request.kind {
            validate_kind(kind)?;
        }
        if let Some(v) = &request.vector {
            validate_vector(v)?;
        }
        if request.limit == 0 || request.byte_budget == 0 {
            return Ok(vec![]);
        }
        let stamp = now();
        let mut scores: HashMap<i64, f64> = HashMap::new();
        let terms = request
            .query
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|s| !s.is_empty())
            .take(32)
            .map(|s| format!("\"{}\"", s))
            .collect::<Vec<_>>()
            .join(" OR ");
        if !terms.is_empty() {
            let sql = format!("SELECT m.id FROM memory_fts JOIN memories m ON m.id=memory_fts.rowid WHERE {ACTIVE} AND (?3 IS NULL OR m.kind=?3) AND memory_fts MATCH ?4 ORDER BY bm25(memory_fts),m.id LIMIT 50");
            let mut st = self.conn.prepare(&sql)?;
            let ids = st
                .query_map(params![self.scope, stamp, request.kind, terms], |r| {
                    r.get::<_, i64>(0)
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            for (i, id) in ids.into_iter().enumerate() {
                *scores.entry(id).or_default() += 1.0 / (61.0 + i as f64);
            }
        }
        if let Some(v) = &request.vector {
            let sql = format!("SELECT m.id,v.vector FROM vectors v JOIN memories m ON m.id=v.memory_id WHERE {ACTIVE} AND (?3 IS NULL OR m.kind=?3) AND v.model=?4 AND v.dimensions=?5 ORDER BY m.id LIMIT ?6");
            let mut st = self.conn.prepare(&sql)?;
            let rows = st.query_map(
                params![
                    self.scope,
                    stamp,
                    request.kind,
                    v.model,
                    v.values.len() as i64,
                    (MAX_SCAN + 1) as i64
                ],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )?;
            let mut candidates = Vec::new();
            for row in rows {
                let (id, bytes) = row?;
                ensure!(
                    candidates.len() < MAX_SCAN,
                    "vector scan limit exceeded; narrow the scope or kind"
                );
                let a = advanced::decode_vector(&bytes, v.values.len())?;
                candidates.push((id, cosine(&a, &v.values)?));
            }
            candidates.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            for (i, (id, _)) in candidates.into_iter().take(50).enumerate() {
                *scores.entry(id).or_default() += 1.0 / (61.0 + i as f64);
            }
        }
        if terms.is_empty() && request.vector.is_none() {
            let sql = format!("SELECT m.id FROM memories m WHERE {ACTIVE} AND (?3 IS NULL OR m.kind=?3) ORDER BY m.pinned DESC,m.created_at DESC,m.id DESC LIMIT 100");
            let mut st = self.conn.prepare(&sql)?;
            let ids = st
                .query_map(params![self.scope, stamp, request.kind], |r| {
                    r.get::<_, i64>(0)
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            for (i, id) in ids.into_iter().enumerate() {
                scores.insert(id, 1.0 / (61.0 + i as f64));
            }
        }
        let mut ranked: Vec<_> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut budget = request.byte_budget;
        let mut hits = Vec::new();
        for (id, score) in ranked {
            let memory = self.get(id)?;
            if memory.expires_at.is_some_and(|t| t <= now()) {
                continue;
            }
            let cost = serde_json::to_vec(&memory)?.len();
            if cost > budget {
                continue;
            }
            budget -= cost;
            hits.push(Hit { memory, score });
            if hits.len() == request.limit {
                break;
            }
        }
        Ok(hits)
    }
    pub fn backup(&self, target: impl AsRef<Path>) -> Result<()> {
        let target = target.as_ref();
        // Atomically reserve a new path, rather than checking then opening it.
        // The caller must choose a private directory.
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        drop(
            options
                .open(target)
                .context("cannot create new backup destination")?,
        );
        if let Err(error) = self.conn.backup(rusqlite::DatabaseName::Main, target, None) {
            let _ = std::fs::remove_file(target);
            return Err(error.into());
        }
        Ok(())
    }
}
fn cosine(a: &[f32], b: &[f32]) -> Result<f64> {
    let (mut dot, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (&x, &y) in a.iter().zip(b) {
        let (x, y) = (x as f64, y as f64);
        dot += x * y;
        aa += x * x;
        bb += y * y;
    }
    ensure!(
        aa > 0.0 && bb > 0.0 && dot.is_finite() && aa.is_finite() && bb.is_finite(),
        "invalid vector norm"
    );
    Ok(dot / (aa.sqrt() * bb.sqrt()))
}
