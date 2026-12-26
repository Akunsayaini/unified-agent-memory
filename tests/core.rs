use uam::{now, Engine, NewMemory, Recall, Vector};
fn new(content: &str) -> NewMemory {
    NewMemory {
        kind: "semantic".into(),
        content: content.into(),
        source: "test".into(),
        expires_at: None,
    }
}
fn query(q: &str) -> Recall {
    Recall {
        query: q.into(),
        kind: None,
        limit: 8,
        byte_budget: 8192,
        vector: None,
    }
}
#[test]
fn persistence_and_scope() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("db");
    let id = Engine::open(&p, "a")
        .unwrap()
        .remember(new("unique kiwi"))
        .unwrap()
        .id;
    let a = Engine::open(&p, "a").unwrap();
    assert_eq!(a.recall(&query("kiwi")).unwrap()[0].memory.id, id);
    let mut b = Engine::open(&p, "b").unwrap();
    assert!(b.recall(&query("kiwi")).unwrap().is_empty());
    assert!(b.get(id).is_err());
    assert!(!b.forget(id).unwrap());
    assert!(b.update(id, 1, "bad", "test").is_err());
    assert!(b.pin(id, true).is_err());
}
#[test]
fn duplicate_update_delete_indexes() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let m = e.remember(new("old orange")).unwrap();
    let mut n = new(" old orange ");
    n.source = "second".into();
    assert_eq!(m.id, e.remember(n).unwrap().id);
    assert_eq!(e.count().unwrap(), 1);
    assert_eq!(e.evidence(m.id).unwrap().len(), 2);
    let u = e.update(m.id, m.version, "new pear", "correction").unwrap();
    assert_eq!(u.version, 2);
    assert!(e.update(m.id, 1, "stale", "test").is_err());
    assert!(e.recall(&query("orange")).unwrap().is_empty());
    assert_eq!(e.recall(&query("pear")).unwrap()[0].memory.id, m.id);
    assert!(e.forget(m.id).unwrap());
    assert!(e.recall(&query("pear")).unwrap().is_empty());
    assert!(e.get(m.id).is_err());
}
#[test]
fn vectors_version_scope_and_budget() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let a = e.remember(new("apple")).unwrap();
    let b = e.remember(new("car")).unwrap();
    let v = Vector {
        model: "test".into(),
        values: vec![1., 0.],
    };
    e.set_vector(a.id, a.version, &v).unwrap();
    e.set_vector(
        b.id,
        b.version,
        &Vector {
            model: "test".into(),
            values: vec![0., 1.],
        },
    )
    .unwrap();
    let mut q = query("apple");
    q.vector = Some(v.clone());
    assert_eq!(e.recall(&q).unwrap()[0].memory.id, a.id);
    q.byte_budget = 1;
    assert!(e.recall(&q).unwrap().is_empty());
    e.update(a.id, a.version, "changed", "test").unwrap();
    assert!(e.set_vector(a.id, a.version, &v).is_err());
    q = query("");
    q.vector = Some(v);
    assert_eq!(e.recall(&q).unwrap()[0].memory.id, b.id);
}
#[test]
fn malformed_queries_and_validation() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    e.remember(new("cat")).unwrap();
    assert!(e.recall(&query("\" OR * NEAR(")).is_ok());
    let mut q = query("cat");
    q.limit = 101;
    assert!(e.recall(&q).is_err());
    let mut n = new("expired");
    n.expires_at = Some(now() - 1);
    assert!(e.remember(n).is_err());
    let mut n = new("wrong");
    n.kind = "invalid".into();
    assert!(e.remember(n).is_err());
}
#[test]
fn backup_reopens() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("db");
    let backup = d.path().join("backup");
    let mut e = Engine::open(&p, "a").unwrap();
    e.remember(new("saved fact")).unwrap();
    e.backup(&backup).unwrap();
    assert_eq!(Engine::open(&backup, "a").unwrap().count().unwrap(), 1);
    assert!(e.backup(&backup).is_err());
}
