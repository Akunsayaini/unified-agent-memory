use uam::{
    advanced::{FactInput, RankOptions},
    context::Bytes,
    lifecycle::Observation,
    Engine, NewMemory, Recall, Vector,
};
fn mem(content: &str) -> NewMemory {
    NewMemory {
        kind: "semantic".into(),
        content: content.into(),
        source: "fixture".into(),
        expires_at: None,
    }
}
fn q(query: &str) -> Recall {
    Recall {
        query: query.into(),
        kind: None,
        limit: 8,
        byte_budget: 8192,
        vector: None,
    }
}
#[test]
fn fact_conflict_correction_and_archive() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let mut f = FactInput {
        subject: "project".into(),
        predicate: "language".into(),
        value: "Python 3.11".into(),
        source: "config:1".into(),
        authority: 2,
    };
    let a = e.put_fact(&f).unwrap();
    f.value = "Python 3.13".into();
    f.authority = 1;
    assert_eq!(e.put_fact(&f).unwrap().outcome, "conflict_pending");
    assert_eq!(e.conflicts(a.memory_id).unwrap().len(), 1);
    f.authority = 3;
    assert_eq!(e.put_fact(&f).unwrap().outcome, "superseded");
    assert!(e
        .fact("project", "language")
        .unwrap()
        .unwrap()
        .content
        .contains("3.13"));
    assert!(e.revisions(a.memory_id).unwrap()[0]
        .content
        .contains("3.11"));
    assert!(e.archive(a.memory_id).is_err());
    let m = e.remember(mem("archivable kumquat")).unwrap();
    e.archive(m.id).unwrap();
    assert!(e.recall(&q("kumquat")).unwrap().is_empty());
    assert!(e
        .export_records(100)
        .unwrap()
        .iter()
        .all(|x| !x.content.contains("kumquat")));
    assert!(e.restore(m.id).unwrap());
    assert_eq!(e.recall(&q("kumquat")).unwrap()[0].memory.id, m.id);
    assert_eq!(e.doctor().unwrap().quick_check, "ok");
}
#[test]
fn int8_and_relationship_ranking() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let a = e.remember(mem("fruit apple")).unwrap();
    let b = e.remember(mem("vehicle")).unwrap();
    let v = Vector {
        model: "fixture".into(),
        values: vec![1., 0.2],
    };
    e.quantize_vector(a.id, a.version, &v).unwrap();
    e.set_vector(
        b.id,
        b.version,
        &Vector {
            model: "fixture".into(),
            values: vec![0., 1.],
        },
    )
    .unwrap();
    let mut query = q("fruit");
    query.vector = Some(v);
    assert_eq!(e.recall(&query).unwrap()[0].memory.id, a.id);
    assert!(e
        .duplicate_candidates(&query)
        .unwrap()
        .iter()
        .any(|c| c.memory_id == a.id));
    e.relate(a.id, b.id, "related").unwrap();
    let opt = RankOptions {
        relationship_weight: 0.2,
        ..Default::default()
    };
    let r = e.ranked_recall(&q("apple"), &opt).unwrap();
    assert_eq!(r[0].memory.id, a.id);
    assert!(r.iter().any(|h| h.memory.id == b.id));
    e.archive(b.id).unwrap();
    assert!(e
        .ranked_recall(&q("apple"), &opt)
        .unwrap()
        .iter()
        .all(|h| h.memory.id != b.id));
}
#[test]
fn compact_preserves_open_tasks() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let s = e.start_session("session").unwrap();
    let event = e
        .observe(
            s.id,
            Observation {
                event_type: "note".into(),
                content: "early decisions".into(),
                source: "fixture".into(),
                learn_kind: None,
            },
        )
        .unwrap();
    let task = e.add_task(Some(s.id), "finish tests", "fixture").unwrap();
    e.save_summary(s.id, event.event_id, "early decisions", "review")
        .unwrap();
    e.observe(
        s.id,
        Observation {
            event_type: "note".into(),
            content: "latest detail".into(),
            source: "fixture".into(),
            learn_kind: None,
        },
    )
    .unwrap();
    let out = e.compact_session(s.id, 4096, &Bytes).unwrap();
    assert_eq!(out.open_tasks.len(), 1);
    assert_eq!(out.recent.len(), 1);
    assert!(out.units <= 4096);
    assert!(e.compact_session(s.id, 128, &Bytes).is_err());
    e.resolve_task(task.memory.id).unwrap();
    assert!(e.tasks(Some(s.id), true).unwrap().is_empty());
    e.forget_session(s.id).unwrap();
    assert!(e.get(task.memory.id).is_err());
}
