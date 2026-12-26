BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS memory_versions (
 memory_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 version INTEGER NOT NULL, content TEXT NOT NULL, source TEXT NOT NULL,
 changed_at INTEGER NOT NULL, PRIMARY KEY(memory_id,version)
);
CREATE TRIGGER IF NOT EXISTS record_previous_version BEFORE UPDATE OF version ON memories
WHEN new.version > old.version BEGIN
 INSERT INTO memory_versions(memory_id,version,content,source,changed_at)
 VALUES(old.id,old.version,old.content,old.source,unixepoch());
END;
CREATE TABLE IF NOT EXISTS sessions (
 id INTEGER PRIMARY KEY AUTOINCREMENT, scope TEXT NOT NULL,
 title TEXT NOT NULL, created_at INTEGER NOT NULL, closed_at INTEGER
);
CREATE INDEX IF NOT EXISTS session_scope ON sessions(scope,id);
CREATE TABLE IF NOT EXISTS events (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
 event_type TEXT NOT NULL, content TEXT NOT NULL, source TEXT NOT NULL, created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS session_event ON events(session_id,id);
CREATE TABLE IF NOT EXISTS learned_from (
 event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
 memory_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 PRIMARY KEY(event_id,memory_id)
);
CREATE TABLE IF NOT EXISTS derivations (
 source_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 derived_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 PRIMARY KEY(source_id,derived_id), CHECK(source_id<>derived_id)
);
CREATE TRIGGER IF NOT EXISTS delete_derivatives BEFORE DELETE ON memories BEGIN
 DELETE FROM memories WHERE id IN (SELECT derived_id FROM derivations WHERE source_id=old.id);
END;
CREATE TRIGGER IF NOT EXISTS invalidate_derivatives BEFORE UPDATE OF version ON memories
WHEN new.version > old.version BEGIN
 DELETE FROM memories WHERE id IN (SELECT derived_id FROM derivations WHERE source_id=old.id);
END;
CREATE TABLE IF NOT EXISTS relations (
 source_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 target_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 relation TEXT NOT NULL, PRIMARY KEY(source_id,target_id,relation), CHECK(source_id<>target_id)
);
CREATE TABLE IF NOT EXISTS feedback (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 memory_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 helpful INTEGER NOT NULL CHECK(helpful IN (0,1)), created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS jobs (
 id INTEGER PRIMARY KEY AUTOINCREMENT, scope TEXT NOT NULL,
 kind TEXT NOT NULL, state TEXT NOT NULL, created_at INTEGER NOT NULL,
 completed_at INTEGER, result_count INTEGER
);
CREATE INDEX IF NOT EXISTS pending_jobs ON jobs(scope,state,id);
PRAGMA user_version=2;
COMMIT;
