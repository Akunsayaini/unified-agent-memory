use uam::{
    config::{Config, Mode, Runtime},
    Engine, NewMemory, Recall,
};
#[test]
fn strict_modes_and_budget() {
    let mut config: Config =
        toml::from_str("[engine]\nmode='minimal'\n[retrieval]\nlimit=1").unwrap();
    assert_eq!(config.engine.mode, Mode::Minimal);
    let mut e = Engine::open(":memory:", "a").unwrap();
    for content in ["apple one", "apple two"] {
        e.remember(NewMemory {
            kind: "semantic".into(),
            content: content.into(),
            source: "fixture".into(),
            expires_at: None,
        })
        .unwrap();
    }
    let mut r = Runtime::new(config).unwrap();
    let mut q = Recall {
        query: "apple".into(),
        kind: None,
        limit: 8,
        byte_budget: 8192,
        vector: None,
    };
    assert_eq!(r.recall(&e, q.clone()).unwrap().len(), 1);
    q.vector = Some(uam::Vector {
        model: "test".into(),
        values: vec![1.],
    });
    assert!(r.recall(&e, q).is_err());
    assert!(toml::from_str::<Config>("[engine]\nmode='unknown'").is_err());
    config = toml::from_str("[engine]\nmode='minimal'\n[embeddings]\nenabled=true").unwrap();
    assert!(config.validate().is_err());
}
