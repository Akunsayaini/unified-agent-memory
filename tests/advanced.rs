use uam::{
    context::{Bytes, Counter},
    lifecycle::Observation,
    Engine, NewMemory,
};
fn mem(s: &str) -> NewMemory {
    NewMemory {
        kind: "semantic".into(),
        content: s.into(),
        source: "test".into(),
        expires_at: None,
    }
}
#[test]
fn proposed_claim_requires_approval() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let s = e.start_session("test").unwrap();
    let event = e
        .observe(
            s.id,
            Observation {
                event_type: "note".into(),
                content: "possible answer".into(),
                source: "test".into(),
                learn_kind: None,
            },
        )
        .unwrap();
    let p = e
        .propose(event.event_id, "semantic", "reviewable claim")
        .unwrap();
    assert_eq!(e.count().unwrap(), 0);
    assert_eq!(e.proposals(10).unwrap().len(), 1);
    assert_eq!(
        e.propose(event.event_id, "semantic", "reviewable claim")
            .unwrap()
            .id,
        p.id
    );
    let m = e.approve(p.id).unwrap();
    assert_eq!(e.count().unwrap(), 1);
    assert!(e.proposals(10).unwrap().is_empty());
    assert!(e.export_records(10).unwrap().is_empty());
    e.forget_session(s.id).unwrap();
    assert!(e.get(m.id).is_err());
}
#[test]
fn scoped_snapshot_atomic_import() {
    let mut a = Engine::open(":memory:", "a").unwrap();
    a.remember(mem("one")).unwrap();
    let export = a.export_records(10).unwrap();
    let mut b = Engine::open(":memory:", "b").unwrap();
    assert_eq!(b.import_records(&export).unwrap(), 1);
    assert_eq!(b.import_records(&export).unwrap(), 0);
    let mut invalid = mem("invalid");
    invalid.kind = "bad".into();
    assert!(b.import_records(&[mem("another"), invalid]).is_err());
    assert_eq!(b.count().unwrap(), 1);
}
#[test]
fn context_budget_and_dedup() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let m = e.remember(mem("important tests")).unwrap();
    e.pin(m.id, true).unwrap();
    e.remember(mem("tests another")).unwrap();
    let p = e.pack_context("tests", None, 4096, &Bytes).unwrap();
    assert_eq!(p.payload.pinned.len(), 1);
    assert_eq!(p.payload.relevant.len(), 1);
    assert_eq!(p.units, serde_json::to_string(&p.payload).unwrap().len());
    let tiny = e.pack_context("tests", None, 180, &Bytes).unwrap();
    assert!(tiny.units <= 180);
    assert!(tiny.truncated);
    struct CounterMock;
    impl Counter for CounterMock {
        fn count(&self, text: &str) -> anyhow::Result<usize> {
            Ok(text.len() * 2)
        }
        fn unit(&self) -> &str {
            "mock"
        }
    }
    let custom = e.pack_context("tests", None, 4096, &CounterMock).unwrap();
    assert_eq!(
        custom.units,
        serde_json::to_string(&custom.payload).unwrap().len() * 2
    );
}
