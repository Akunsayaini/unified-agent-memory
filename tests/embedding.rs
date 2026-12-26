use anyhow::Result;
use uam::{
    embedding::{CachedProvider, EmbeddingProvider, Role},
    Engine, NewMemory, Recall,
};
struct Mock {
    calls: usize,
    fail: bool,
}
impl EmbeddingProvider for Mock {
    fn model_id(&self) -> &str {
        "test-model"
    }
    fn embed(&mut self, _: Role, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        self.calls += 1;
        anyhow::ensure!(!self.fail, "failed");
        Ok(texts
            .iter()
            .map(|s| {
                if s.contains("fruit") || s.contains("apple") {
                    vec![1., 0.]
                } else {
                    vec![0., 1.]
                }
            })
            .collect())
    }
}
fn q(text: &str) -> Recall {
    Recall {
        query: text.into(),
        kind: None,
        limit: 1,
        byte_budget: 8192,
        vector: None,
    }
}
#[test]
fn index_recall_fallback() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let a = e
        .remember(NewMemory {
            kind: "semantic".into(),
            content: "apple".into(),
            source: "test".into(),
            expires_at: None,
        })
        .unwrap();
    e.remember(NewMemory {
        kind: "semantic".into(),
        content: "vehicle".into(),
        source: "test".into(),
        expires_at: None,
    })
    .unwrap();
    let mut p = Mock {
        calls: 0,
        fail: false,
    };
    assert_eq!(e.index_batch(&mut p, 32).unwrap().indexed, 2);
    assert_eq!(e.index_batch(&mut p, 32).unwrap().selected, 0);
    let r = e.adaptive_recall(&q("fruit"), &mut p, true).unwrap();
    assert_eq!(r.strategy, "hybrid");
    assert_eq!(r.hits[0].memory.id, a.id);
    let before = p.calls;
    assert_eq!(
        e.adaptive_recall(&q("apple"), &mut p, false)
            .unwrap()
            .strategy,
        "keyword"
    );
    assert_eq!(p.calls, before);
    p.fail = true;
    assert_eq!(
        e.adaptive_recall(&q("apple"), &mut p, true).unwrap().hits[0]
            .memory
            .id,
        a.id
    );
}
#[test]
fn cached_roles_and_duplicate_batch() {
    struct Counting;
    impl EmbeddingProvider for Counting {
        fn model_id(&self) -> &str {
            "counting"
        }
        fn embed(&mut self, role: Role, inputs: &[String]) -> Result<Vec<Vec<f32>>> {
            Ok(inputs
                .iter()
                .enumerate()
                .map(|(i, _)| vec![(i + 1) as f32, if role == Role::Query { 1. } else { 2. }])
                .collect())
        }
    }
    let mut c = CachedProvider::new(Counting, 2, 1024);
    let v = c
        .embed(Role::Query, &["a".into(), "a".into(), "b".into()])
        .unwrap();
    assert_eq!(v[0], v[1]);
    assert_ne!(v[0], v[2]);
    assert_eq!(c.embed(Role::Query, &["b".into()]).unwrap()[0], v[2]);
    assert_ne!(c.embed(Role::Passage, &["a".into()]).unwrap()[0], v[0]);
}
