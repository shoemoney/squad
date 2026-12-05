//! Round 4, package F: a failed reply recovers once, and only once, in one session.
//!
//! The `fail-once-*` fixture scenarios reject the first reply's provider attempts for
//! `fixture/member0`; every later request succeeds. These tests drive the real room
//! through `Request::Retry`, the request the TUI's `t` key submits.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

const MEMBER0: &str = "fixture/member0";

struct Rig {
    _root: tempfile::TempDir,
    server: offline::OfflineServer,
    config: SquadConfig,
    room: Option<RoomHandle>,
}

impl Rig {
    async fn new(scenario: &str) -> Self {
        Self::with_delay(scenario, 0).await
    }
    /// `delay_ms` holds each successful reply back, so a retry can be caught in flight.
    async fn with_delay(scenario: &str, delay_ms: u64) -> Self {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start(scenario, 0, delay_ms)
            .await
            .unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                ("SQUAD_ROUNDS".into(), "1".into()),
            ]),
        )
        .unwrap();
        config.agents = (0..2)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: String::new(),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = 100.;
        let mut rig = Self {
            _root: root,
            server,
            config,
            room: None,
        };
        rig.open().await;
        rig
    }
    /// Open the room on the existing data directory: a first start, or a resume (`squad -r`).
    async fn open(&mut self) {
        self.room = Some(
            RoomHandle::open_with_client(
                self.config.clone(),
                "main",
                OpenMode::Interactive,
                OpenRouterClient::new(&self.server.base_url, "fixture-key").unwrap(),
            )
            .await
            .unwrap(),
        );
    }
    fn room(&self) -> &RoomHandle {
        self.room.as_ref().unwrap()
    }
    async fn close(&mut self) {
        self.room.take().unwrap().shutdown().await.unwrap();
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    fn request(&self, text: &str) -> Request {
        let ctx = parser::ParseContext {
            roster: self.config.agents.iter().map(|a| a.nick.clone()).collect(),
            vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
            ..Default::default()
        };
        let meta = Default::default();
        let parsed = parse(text, &meta, &ctx).unwrap();
        Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true).unwrap()
    }
    async fn say(&self, text: &str) {
        let result = self.room().submit(self.request(text)).await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    async fn retry(&self, work_id: WorkId) -> RequestResult {
        self.room()
            .submit(Request::Retry {
                request_id: EventId::new(),
                work_id,
            })
            .await
    }
    async fn confirm_unknown_retry(&self, work_id: WorkId) {
        let error: String = self
            .db()
            .query_row(
                "SELECT error_json FROM work WHERE work_id=?",
                [work_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        let error: ErrorPayload = serde_json::from_str(&error).unwrap();
        assert_eq!(error.code, ErrorCode::PROVIDER_ERROR);
        assert!(!error.retryable);
        assert!(error.recovery.as_ref().is_some_and(|recovery| {
            recovery.details["resultUnknown"] == true
                && recovery.details["automaticResubmission"] == false
        }));
        let (state, status, held): (String, u16, i64) = self
            .db()
            .query_row(
                "SELECT state, outcome_status, amount_micros FROM admission_starts
                 WHERE generation_work_id=? AND sent_at IS NOT NULL",
                [work_id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!((state.as_str(), status), ("unknown", 500));
        assert!(held > 0);
        assert!(
            error
                .text
                .as_str()
                .contains("Its result and possible charge are unknown."),
            "{error:?}"
        );
        assert_eq!(self.member0_statuses(), [500]);

        let result = self.retry(work_id).await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(review),
            ..
        } = result
        else {
            panic!("an unknown outcome requires fresh consent: {result:?}");
        };
        assert_eq!(review.reason, QuestionReviewReason::Requested);
        assert!(review.quote.upper_bound_micros > 0);
        assert!(review.work_ids.is_empty());
        assert!(self.superseded().is_empty());
        assert_eq!(self.server.chat_requests(MEMBER0), 1);

        let confirmed = self
            .room()
            .submit(Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: review.run_id,
                confirm: true,
            })
            .await;
        assert!(
            matches!(confirmed, RequestResult::Accepted { .. }),
            "{confirmed:?}"
        );
    }
    /// Poll the durable work table until `done` holds; the table is the room's own record.
    async fn until<T>(
        &self,
        what: &str,
        mut done: impl FnMut(&rusqlite::Connection) -> Option<T>,
    ) -> T {
        let db = self.db();
        squad_test_support::timeout(Duration::from_secs(30), what, async {
            loop {
                if let Some(found) = done(&db) {
                    return found;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap_or_else(|timed_out| panic!("{timed_out}: {:?}", self.snapshot()))
    }
    fn snapshot(&self) -> Vec<(String, String, String, bool)> {
        let db = self.db();
        let mut statement = db
            .prepare(
                "SELECT work_id, target, status, error_json IS NOT NULL FROM work ORDER BY rowid",
            )
            .unwrap();
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }
    async fn first_failed_reply(&self) -> WorkId {
        self.until("a failed reply", |db| {
            db.query_row(
                "SELECT work_id FROM work WHERE status='failed' AND kind='reply' ORDER BY rowid LIMIT 1",
                [],
                |r| r.get::<_, String>(0),
            )
            .ok()
        })
        .await
        .parse()
        .unwrap()
    }
    async fn count_completed(&self, expected: usize) {
        self.until("completed replies", |db| {
            let n: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM work WHERE status='completed' AND kind='reply'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            (n as usize == expected).then_some(())
        })
        .await;
    }
    fn superseded(&self) -> Vec<(String, String)> {
        let db = self.db();
        let mut statement = db
            .prepare("SELECT superseded_message_id, replacement_work_id FROM superseded ORDER BY marker_event_seq")
            .unwrap();
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }
    fn member0_statuses(&self) -> Vec<u16> {
        self.server
            .chat_log()
            .into_iter()
            .filter(|(model, _)| model == MEMBER0)
            .map(|(_, status)| status)
            .collect()
    }
}

fn assert_stale_rejection(result: &RequestResult) {
    match result {
        RequestResult::Rejected { error, .. } => {
            assert_eq!(error.code, ErrorCode::INVALID_STATE_TRANSITION, "{error:?}");
        }
        other => panic!("a stale retry must be rejected, got {other:?}"),
    }
}

/// A failed reply, then one explicit retry, then exactly one successful replacement.
async fn failed_then_one_replacement(scenario: &str, failure: u16) {
    let rig = Rig::new(scenario).await;
    rig.say("@member0 hello").await;
    let failed = rig.first_failed_reply().await;
    assert_eq!(
        rig.member0_statuses(),
        vec![failure; offline::fail_once_requests(scenario) as usize],
        "the first reply must fail on every provider attempt, and nowhere else"
    );
    let state = rig.room().state().await;
    assert!(
        state
            .participants
            .iter()
            .any(|p| p.nick.as_str() == "member0"),
        "the room is still usable after the failure"
    );

    if failure == 500 {
        rig.confirm_unknown_retry(failed).await;
    } else {
        assert!(matches!(
            rig.retry(failed).await,
            RequestResult::Accepted { .. }
        ));
    }
    rig.count_completed(1).await;
    let mut expected = vec![failure; offline::fail_once_requests(scenario) as usize];
    expected.push(200);
    assert_eq!(
        rig.member0_statuses(),
        expected,
        "one retry sends one request"
    );
    let replaced = rig.superseded();
    assert_eq!(replaced.len(), 1, "{replaced:?}");
    assert_ne!(replaced[0].1, failed.to_string());

    // The failed source is no longer eligible, and neither is its successful replacement.
    assert_stale_rejection(&rig.retry(failed).await);
    let replacement: WorkId = replaced[0].1.parse().unwrap();
    assert_stale_rejection(&rig.retry(replacement).await);
    assert_eq!(
        rig.member0_statuses().len(),
        expected.len(),
        "no stray request"
    );
    assert_eq!(rig.superseded().len(), 1);
}

#[tokio::test]
async fn fail_once_429_failed_reply_has_one_successful_replacement() {
    failed_then_one_replacement("fail-once-429", 429).await;
}

#[tokio::test]
async fn fail_once_500_requires_confirmation_for_one_successful_replacement() {
    failed_then_one_replacement("fail-once-500", 500).await;
}

#[tokio::test]
async fn rapid_double_retry_sends_one_request() {
    let rig = Rig::new("fail-once-429").await;
    rig.say("@member0 hello").await;
    let failed = rig.first_failed_reply().await;
    let before = rig.server.chat_requests(MEMBER0);
    let (a, b) = tokio::join!(rig.retry(failed), rig.retry(failed));
    let accepted = [&a, &b]
        .iter()
        .filter(|r| matches!(r, RequestResult::Accepted { .. }))
        .count();
    assert_eq!(accepted, 1, "{a:?} / {b:?}");
    for rejected in [&a, &b]
        .into_iter()
        .filter(|r| matches!(r, RequestResult::Rejected { .. }))
    {
        assert_stale_rejection(rejected);
    }
    rig.count_completed(1).await;
    assert_eq!(rig.server.chat_requests(MEMBER0) - before, 1);
    assert_eq!(rig.superseded().len(), 1);
}

#[tokio::test]
async fn back_to_back_retries_while_the_replacement_is_in_flight_send_one_request() {
    let rig = Rig::with_delay("fail-once-500", 1500).await;
    rig.say("@member0 hello").await;
    let failed = rig.first_failed_reply().await;
    rig.confirm_unknown_retry(failed).await;
    rig.until("the replacement to reach the provider", |_| {
        (rig.server.chat_requests(MEMBER0) == 2).then_some(())
    })
    .await;
    assert_stale_rejection(&rig.retry(failed).await);
    assert_stale_rejection(&rig.retry(failed).await);
    rig.count_completed(1).await;
    assert_eq!(rig.member0_statuses(), [500, 200]);
}

#[tokio::test]
async fn resume_keeps_a_failed_reply_retryable_and_a_retried_one_retired() {
    let mut rig = Rig::new("fail-once-429").await;
    rig.say("@member0 hello").await;
    let failed = rig.first_failed_reply().await;

    // Stop before retrying, then resume: the failure is still there and still retryable.
    rig.close().await;
    rig.open().await;
    assert_eq!(rig.superseded().len(), 0);
    assert!(matches!(
        rig.retry(failed).await,
        RequestResult::Accepted { .. }
    ));
    rig.count_completed(1).await;

    // Stop after recovery, then resume: the source stays retired and nothing is re-sent.
    let sent = rig.server.chat_requests(MEMBER0);
    rig.close().await;
    rig.open().await;
    assert_stale_rejection(&rig.retry(failed).await);
    rig.say("@member0 resume barrier").await;
    rig.until("the post-resume barrier reply", |db| {
        db.query_row(
            "SELECT status FROM work ORDER BY rowid DESC LIMIT 1",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .filter(|status| status == "completed")
    })
    .await;
    rig.close().await;
    assert_eq!(
        rig.server.chat_requests(MEMBER0),
        sent + 1,
        "only the explicit barrier is sent after resume"
    );
    assert_eq!(rig.superseded().len(), 1);
    rig.count_completed(2).await;
}

#[tokio::test]
async fn other_members_are_untouched_by_the_failure_and_its_retry() {
    let rig = Rig::new("fail-once-429").await;
    rig.say("@member0 @member1 hello").await;
    let failed = rig.first_failed_reply().await;
    rig.count_completed(1).await;
    let sibling = rig.server.chat_requests("fixture/member1");
    assert_eq!(sibling, 1, "the successful sibling is never restarted");
    assert!(matches!(
        rig.retry(failed).await,
        RequestResult::Accepted { .. }
    ));
    rig.count_completed(2).await;
    assert_eq!(rig.server.chat_requests("fixture/member1"), sibling);
}

#[tokio::test]
async fn stop_during_a_retry_then_resume_leaves_no_request_in_flight() {
    let mut rig = Rig::with_delay("fail-once-500", 1500).await;
    rig.say("@member0 hello").await;
    let failed = rig.first_failed_reply().await;
    rig.confirm_unknown_retry(failed).await;
    rig.until("the replacement to reach the provider", |_| {
        (rig.server.chat_requests(MEMBER0) == 2).then_some(())
    })
    .await;
    let stop = rig
        .room()
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    assert!(matches!(stop, RequestResult::Accepted { .. }), "{stop:?}");
    let replacement: WorkId = rig.superseded()[0].1.parse().unwrap();
    let status = rig
        .until("the stopped replacement to settle", |db| {
            db.query_row(
                "SELECT status FROM work WHERE work_id=?",
                [replacement.to_string()],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .filter(|s| s != "queued" && s != "running")
        })
        .await;
    assert_eq!(status, "cancelled");
    let sent = rig.server.chat_requests(MEMBER0);
    assert_eq!(sent, 2);
    rig.close().await;
    rig.open().await;
    rig.say("@member0 stopped-reply barrier").await;
    rig.until("the post-resume barrier reply", |db| {
        db.query_row(
            "SELECT status FROM work ORDER BY rowid DESC LIMIT 1",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .filter(|status| status == "completed")
    })
    .await;
    assert_eq!(rig.server.chat_requests(MEMBER0), sent + 1);
    let db = rig.db();
    let status: String = db
        .query_row(
            "SELECT status FROM work WHERE work_id=?",
            [replacement.to_string()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "cancelled", "resume must not restart stopped work");
    assert_eq!(rig.superseded().len(), 1);
    assert_stale_rejection(&rig.retry(failed).await);
}

async fn post(server: &offline::OfflineServer, model: &str) -> (u16, String) {
    let response = reqwest::Client::new()
        .post(format!("{}chat/completions", server.base_url))
        .json(&serde_json::json!({"model":model,"messages":[{"content":"system"},{"content":"hello"}]}))
        .send()
        .await
        .unwrap();
    (response.status().as_u16(), response.text().await.unwrap())
}

#[tokio::test]
async fn fail_once_fixture_fails_the_documented_requests_only_for_member0() {
    for (scenario, status) in [("fail-once-429", 429), ("fail-once-500", 500)] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        for _ in 0..offline::fail_once_requests(scenario) {
            assert_eq!(post(&server, "fixture/member1").await.0, 200, "{scenario}");
        }
        for n in 0..offline::fail_once_requests(scenario) {
            assert_eq!(post(&server, MEMBER0).await.0, status, "{scenario} #{n}");
        }
        for _ in 0..3 {
            let (code, body) = post(&server, MEMBER0).await;
            assert_eq!(code, 200, "{scenario}");
            assert!(body.contains("[DONE]"));
        }
        let log = server.chat_log();
        assert_eq!(
            log.iter().filter(|(m, _)| m == MEMBER0).count(),
            offline::fail_once_requests(scenario) as usize + 3
        );
        assert_eq!(
            server.chat_requests(MEMBER0),
            offline::fail_once_requests(scenario) as usize + 3
        );
    }
}

#[tokio::test]
async fn soak_fixture_serves_twelve_members_and_substantial_replies() {
    let server = offline::OfflineServer::start_sized("soak", 0, 0, 12)
        .await
        .unwrap();
    let env = server.environment();
    assert!(
        env.contains("SQUAD_MODEL_MEMBER11=fixture/member11"),
        "{env}"
    );
    assert_eq!(env.matches("SQUAD_MODEL_MEMBER").count(), 12);
    let catalog: serde_json::Value = reqwest::get(format!("{}models", server.base_url))
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(catalog["data"].as_array().unwrap().len(), 13);
    let (code, body) = post(&server, "fixture/member11").await;
    assert_eq!(code, 200);
    assert!(
        body.len() > 2500,
        "a soak reply is substantial: {} bytes",
        body.len()
    );
    assert!(body.contains("SOAK-0-3"));
    assert!(
        offline::OfflineServer::start_sized("soak", 0, 0, 13)
            .await
            .is_err()
    );
}
