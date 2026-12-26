use uam::{Engine, NewMemory};
#[test]
fn migration_and_read_only_boundary() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("memory.db");
    {
        let conn = rusqlite::Connection::open(&p).unwrap();
        conn.execute_batch(include_str!("../src/schema.sql"))
            .unwrap();
        conn.execute("INSERT INTO memories(scope,kind,content,source,content_hash,created_at) VALUES('a','semantic','old record','fixture','unique',0)",[]).unwrap();
    }
    let e = Engine::open(&p, "a").unwrap();
    assert_eq!(e.doctor().unwrap().schema_version, 5);
    assert_eq!(e.count().unwrap(), 1);
    let mut ro = Engine::open_read_only(&p, "a").unwrap();
    assert_eq!(ro.count().unwrap(), 1);
    assert!(ro
        .remember(NewMemory {
            kind: "semantic".into(),
            content: "new".into(),
            source: "fixture".into(),
            expires_at: None
        })
        .is_err());
    assert!(ro.forget(1).is_err());
}
#[test]
fn concurrent_open_and_writes() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("db");
    Engine::open(&path, "a").unwrap();
    let mut threads = Vec::new();
    for thread in 0..4 {
        let path = path.clone();
        threads.push(std::thread::spawn(move || {
            let mut e = Engine::open(path, "a").unwrap();
            for i in 0..20 {
                e.remember(NewMemory {
                    kind: "semantic".into(),
                    content: format!("thread {thread} record {i}"),
                    source: "fixture".into(),
                    expires_at: None,
                })
                .unwrap();
            }
        }));
    }
    for t in threads {
        t.join().unwrap();
    }
    let e = Engine::open(path, "a").unwrap();
    assert_eq!(e.count().unwrap(), 80);
    assert_eq!(e.doctor().unwrap().foreign_key_errors, 0);
}
