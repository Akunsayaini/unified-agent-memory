BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS memories (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 scope TEXT NOT NULL, kind TEXT NOT NULL, content TEXT NOT NULL,
 source TEXT NOT NULL, content_hash TEXT NOT NULL, created_at INTEGER NOT NULL,
 version INTEGER NOT NULL DEFAULT 1, pinned INTEGER NOT NULL DEFAULT 0,
 expires_at INTEGER, UNIQUE(scope,kind,content_hash)
);
CREATE INDEX IF NOT EXISTS scoped_memory ON memories(scope,kind,expires_at);
CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(content, content='memories', content_rowid='id', tokenize='unicode61');
CREATE TRIGGER IF NOT EXISTS memory_insert AFTER INSERT ON memories BEGIN
 INSERT INTO memory_fts(rowid,content) VALUES(new.id,new.content);
END;
CREATE TRIGGER IF NOT EXISTS memory_delete AFTER DELETE ON memories BEGIN
 INSERT INTO memory_fts(memory_fts,rowid,content) VALUES('delete',old.id,old.content);
END;
CREATE TRIGGER IF NOT EXISTS memory_update AFTER UPDATE OF content ON memories BEGIN
 INSERT INTO memory_fts(memory_fts,rowid,content) VALUES('delete',old.id,old.content);
 INSERT INTO memory_fts(rowid,content) VALUES(new.id,new.content);
END;
CREATE TABLE IF NOT EXISTS evidence (
 memory_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 source TEXT NOT NULL, PRIMARY KEY(memory_id,source)
);
CREATE TABLE IF NOT EXISTS vectors (
 memory_id INTEGER NOT NULL REFERENCES memories(id) ON DELETE CASCADE,
 model TEXT NOT NULL, dimensions INTEGER NOT NULL, vector BLOB NOT NULL,
 PRIMARY KEY(memory_id,model)
);
PRAGMA user_version=1;
COMMIT;
