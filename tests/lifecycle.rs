use uam::{lifecycle::Observation, Engine, NewMemory, Recall};
fn memory(s: &str) -> NewMemory {
    NewMemory {
        kind: "semantic".into(),
        content: s.into(),
        source: "test".into(),
        expires_at: None,
    }
}
#[test]
fn learning_and_session_deletion() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let s = e.start_session("test").unwrap();
    let event = Observation {
        event_type: "user_instruction".into(),
        content: "Keep tests deterministic".into(),
        source: "user:test".into(),
        learn_kind: Some("user".into()),
    };
    let r = e.observe(s.id, event).unwrap();
    let id = r.memory_id.unwrap();
    assert_eq!(e.session_context(s.id, 10, 8192).unwrap().len(), 1);
    assert!(e.session_context(s.id, 10, 1).unwrap().is_empty());
    e.close_session(s.id).unwrap();
    assert!(e
        .observe(
            s.id,
            Observation {
                event_type: "note".into(),
                content: "x".into(),
                source: "test".into(),
                learn_kind: None
            }
        )
        .is_err());
    assert!(e.forget_session(s.id).unwrap());
    assert!(e.get(id).is_err());
}
#[test]
fn notes_cannot_be_promoted_and_scope_is_fixed() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("db");
    let a = Engine::open(&p, "a").unwrap();
    let s = a.start_session("private").unwrap();
    let mut b = Engine::open(&p, "b").unwrap();
    assert!(b.session_context(s.id, 10, 8192).is_err());
    assert!(!b.forget_session(s.id).unwrap());
    let mut a = a;
    assert!(a
        .observe(
            s.id,
            Observation {
                event_type: "note".into(),
                content: "maybe true".into(),
                source: "test".into(),
                learn_kind: Some("semantic".into())
            }
        )
        .is_err());
    assert!(a.session_context(s.id, 10, 8192).unwrap().is_empty());
}
#[test]
fn revisions_and_derivative_invalidation() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let a = e.remember(memory("first fact")).unwrap();
    let b = e.remember(memory("second fact")).unwrap();
    let c = e
        .consolidate(&[a.id, b.id], memory("combined summary"))
        .unwrap();
    let d = e
        .consolidate(&[b.id, c.id], memory("nested summary"))
        .unwrap();
    assert_eq!(e.evidence(c.id).unwrap().len(), 3);
    e.relate(a.id, b.id, "supports").unwrap();
    assert_eq!(e.related(a.id, 10).unwrap().len(), 1);
    assert_eq!(e.feedback(a.id, true).unwrap().helpful, 1);
    e.update(a.id, a.version, "corrected fact", "correction")
        .unwrap();
    assert_eq!(e.revisions(a.id).unwrap()[0].content, "first fact");
    assert!(e.get(c.id).is_err());
    assert!(e.get(d.id).is_err());
    assert!(e
        .recall(&Recall {
            query: "summary".into(),
            kind: None,
            limit: 8,
            byte_budget: 8192,
            vector: None
        })
        .unwrap()
        .is_empty());
    e.forget(a.id).unwrap();
    assert!(e.revisions(a.id).is_err());
    assert!(e.related(b.id, 10).unwrap().is_empty());
}
#[test]
fn durable_jobs() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("db");
    let id = Engine::open(&p, "a").unwrap().schedule_prune().unwrap();
    let mut e = Engine::open(&p, "a").unwrap();
    assert_eq!(e.run_next_job().unwrap().unwrap().id, id);
    assert!(e.run_next_job().unwrap().is_none());
}
