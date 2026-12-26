use uam::{lifecycle::Observation, Engine, Recall};
#[test]
fn scheduled_consolidation_is_atomic_and_invalidated() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let s = e.start_session("test").unwrap();
    let mut sources = vec![];
    for content in [
        "build failed on missing dependency",
        "build passed after dependency installation",
    ] {
        sources.push(
            e.observe(
                s.id,
                Observation {
                    event_type: "task_outcome".into(),
                    content: content.into(),
                    source: "fixture".into(),
                    learn_kind: Some("episodic".into()),
                },
            )
            .unwrap()
            .memory_id
            .unwrap(),
        );
    }
    e.close_session(s.id).unwrap();
    let id = e.schedule_session_consolidation(s.id).unwrap();
    assert_eq!(id, e.schedule_session_consolidation(s.id).unwrap());
    let job = e.run_session_consolidation().unwrap().unwrap();
    assert_eq!(job.result_count, Some(1));
    let hits = e
        .recall(&Recall {
            query: "dependency".into(),
            kind: Some("semantic".into()),
            limit: 8,
            byte_budget: 8192,
            vector: None,
        })
        .unwrap();
    assert_eq!(hits.len(), 1);
    e.update(sources[0], 1, "corrected result", "fixture")
        .unwrap();
    assert!(e.get(hits[0].memory.id).is_err());
    e.forget_session(s.id).unwrap();
    assert!(e.work_jobs(100).unwrap().is_empty());
}
