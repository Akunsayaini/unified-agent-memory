BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS work_queue(
 id INTEGER PRIMARY KEY AUTOINCREMENT, scope TEXT NOT NULL, kind TEXT NOT NULL,
 subject_id INTEGER NOT NULL, idempotency_key TEXT NOT NULL,
 state TEXT NOT NULL DEFAULT 'pending' CHECK(state IN ('pending','running','completed','failed','cancelled')),
 attempts INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL,
 lease_until INTEGER, result_count INTEGER,
 UNIQUE(scope,kind,idempotency_key)
);
CREATE INDEX IF NOT EXISTS work_queue_lookup ON work_queue(scope,state,id);
CREATE TABLE IF NOT EXISTS extraction_results(
 event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
 kind TEXT NOT NULL, content_hash TEXT NOT NULL,
 PRIMARY KEY(event_id,kind,content_hash)
);
CREATE TRIGGER IF NOT EXISTS remove_session_jobs BEFORE DELETE ON sessions BEGIN
 DELETE FROM work_queue WHERE scope=old.scope AND subject_id=old.id AND kind IN ('extract_session','consolidate_session');
END;
PRAGMA user_version=5;
COMMIT;
