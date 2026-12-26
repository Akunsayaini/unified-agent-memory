use anyhow::Result;
use uam::{
    lifecycle::Observation,
    maintenance::{Candidate, EvidenceEvent, ExtractionResponse, Extractor},
    Engine,
};
struct Fixture {
    fail: bool,
    wrong: bool,
}
impl Extractor for Fixture {
    fn extract(&mut self, events: &[EvidenceEvent]) -> Result<ExtractionResponse> {
        anyhow::ensure!(!self.fail, "fixture error");
        Ok(ExtractionResponse {
            candidates: vec![Candidate {
                event_id: events[0].id,
                kind: "procedural".into(),
                content: "Run tests".into(),
                evidence_quote: if self.wrong {
                    "not present"
                } else {
                    "Run tests"
                }
                .into(),
            }],
        })
    }
}
fn session(e: &mut Engine) -> i64 {
    let s = e.start_session("test").unwrap();
    e.observe(
        s.id,
        Observation {
            event_type: "note".into(),
            content: "Run tests before committing".into(),
            source: "fixture".into(),
            learn_kind: None,
        },
    )
    .unwrap();
    e.close_session(s.id).unwrap();
    s.id
}
#[test]
fn extraction_review_and_idempotency() {
    let mut e = Engine::open(":memory:", "scope").unwrap();
    let s = session(&mut e);
    let id = e.schedule_extraction(s, 0).unwrap();
    assert_eq!(e.schedule_extraction(s, 0).unwrap(), id);
    let mut p = Fixture {
        fail: false,
        wrong: false,
    };
    let job = e.run_extraction(&mut p).unwrap().unwrap();
    assert_eq!(job.state, "completed");
    assert_eq!(e.count().unwrap(), 0);
    assert_eq!(e.proposals(10).unwrap().len(), 1);
    let proposed = e.proposals(10).unwrap()[0].id;
    e.approve(proposed).unwrap();
    assert!(e.run_extraction(&mut p).unwrap().is_none());
    assert_eq!(e.count().unwrap(), 1);
    e.forget_session(s).unwrap();
    assert_eq!(e.count().unwrap(), 0);
    assert!(e.work_jobs(10).unwrap().is_empty());
}
#[test]
fn invalid_evidence_retries_then_fails() {
    let mut e = Engine::open(":memory:", "scope").unwrap();
    let s = session(&mut e);
    e.schedule_extraction(s, 0).unwrap();
    let mut p = Fixture {
        fail: false,
        wrong: true,
    };
    for _ in 0..3 {
        assert!(e.run_extraction(&mut p).is_err());
    }
    assert_eq!(e.work_jobs(10).unwrap()[0].state, "failed");
    assert!(e.proposals(10).unwrap().is_empty());
    let s = session(&mut e);
    let id = e.schedule_extraction(s, 0).unwrap();
    assert!(e.cancel_work(id).unwrap());
    assert!(e.run_extraction(&mut p).unwrap().is_none());
}
#[test]
fn obvious_secret_is_rejected() {
    let mut e = Engine::open(":memory:", "a").unwrap();
    let s = e.start_session("test").unwrap();
    let secret = format!("ghp_{}", "a".repeat(36));
    assert!(e
        .observe(
            s.id,
            Observation {
                event_type: "note".into(),
                content: secret,
                source: "test".into(),
                learn_kind: None
            }
        )
        .is_err());
}
