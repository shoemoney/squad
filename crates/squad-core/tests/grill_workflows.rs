#[path = "support/committed_progress.rs"]
mod committed_progress;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
#[path = "support/ledger.rs"]
mod ledger;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

struct Fixture {
    _dir: tempfile::TempDir,
    config: SquadConfig,
    fake: FakeOpenRouter,
}
impl Fixture {
    async fn new() -> Self {
        Self::scenario(3, Scenario::Happy).await
    }
    async fn scenario(count: usize, scenario: Scenario) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().join("data")),
            working_dir: dir.path().into(),
            config_dir: None,
            default_data_dir: dir.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
        )
        .unwrap();
        config.agents = (0..count)
            .map(|i| config::AgentConfig {
                nick: nick(&format!("member{i}")),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 20.;
        config.budget.debate_confirm_usd = 100.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers {
                scenario,
                calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            })
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
        }
    }
    async fn open(&self, mode: OpenMode) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            mode,
            OpenRouterClient::new(&self.fake.base_url(), "fake-key").unwrap(),
        )
        .await
        .unwrap()
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    fn count(&self, kind: &str) -> i64 {
        self.db()
            .query_row("SELECT COUNT(*) FROM events WHERE kind=?", [kind], |r| {
                r.get(0)
            })
            .unwrap()
    }
    fn assert_ledger(&self) {
        ledger::assert_ledger(&self.db(), 0);
    }
    async fn wait(&self, check: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(15),
            "grill_workflows.rs::wait committed progress",
            check,
            || self.assert_ledger(),
            Duration::from_millis(20),
        )
        .await
        .unwrap_or_else(|timeout| {
            let db = self.db();
            let mut q = db
                .prepare("SELECT kind,status,attempt,error_json FROM work")
                .unwrap();
            let rows = q
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            panic!("{timeout}; last observed work: {rows:?}")
        });
    }
}
fn nick(s: &str) -> MemberNick {
    s.parse().unwrap()
}
#[derive(Clone, Copy)]
enum Scenario {
    Happy,
    Pass,
    InvalidQuestion,
    LeaderFailure,
    SlowQuestion,
}
#[derive(Clone)]
struct Answers {
    scenario: Scenario,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        if user.contains("Return exactly PASS") {
            let count = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return match self.scenario {
                Scenario::Pass => streaming("PASS", "stop"),
                Scenario::InvalidQuestion => streaming(" PASS ", "stop"),
                Scenario::SlowQuestion => {
                    streaming("PASS", "stop").set_delay(Duration::from_secs(2))
                }
                _ => streaming(
                    &serde_json::json!({"questions":[format!("How does mechanism {count} work?")]})
                        .to_string(),
                    "stop",
                ),
            };
        }
        if user.contains("Return a JSON object with only answers") {
            let answer = if matches!(self.scenario, Scenario::LeaderFailure) {
                streaming("{}", "stop")
            } else {
                streaming(
                    r#"{"answers":[{"questionIndex":0,"answer":"Use a bounded queue.","planChanges":"Add backpressure."}]}"#,
                    "stop",
                )
            };
            return answer;
        }
        if user.contains("Return only the complete standalone revised plan") {
            return streaming(
                "A complete revised plan with bounded queues and backpressure.",
                "stop",
            );
        }
        streaming("Initial plan with one writer and a bounded queue.", "stop")
    }
}
async fn send(f: &Fixture, room: &RoomHandle, text: &str) -> RequestResult {
    send_meta(f, room, text, parser::SubmissionMeta::default()).await
}
async fn send_meta(
    f: &Fixture,
    room: &RoomHandle,
    text: &str,
    meta: parser::SubmissionMeta,
) -> RequestResult {
    let state = room.state().await;
    let events = room.page_events(None, 500).await.unwrap();
    let mut ctx = parser::ParseContext {
        roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        active_contest: state.active_contest.clone(),
        ..Default::default()
    };
    for e in events {
        let (message_id, body, reply) = match &e.content {
            EnvelopePayload::UserMessage(m) => (Some(m.input.message_id), m.body.clone(), None),
            EnvelopePayload::MessageFinal(m) => (
                Some(m.completed.generation.message_id),
                m.content.clone(),
                Some(m.in_reply_to_message_id),
            ),
            _ => (None, String::new(), None),
        };
        ctx.records.push(parser::RecordSummary {
            event_id: e.base.id,
            seq: e.commit.seq,
            message_id,
            author: e.base.sender,
            recipients: e.base.recipients,
            kind: Text::new(if reply.is_some() {
                "message.final"
            } else {
                "user.message"
            })
            .unwrap(),
            content: body,
            in_reply_to_message_id: reply,
            eligible: true,
            superseded: false,
            cell_ids: vec![],
            contest_id: None,
            case_id: None,
            plan_event_id: None,
            grid_event_id: None,
            state_version: None,
        });
    }

    if let Some(ContestState::Selection(s)) = &ctx.active_contest
        && s.state == ContestSelectionStatus::AwaitingPick
    {
        ctx.pending_pick = Some(parser::PendingPick {
            contest_id: s.contest_id,
            mode: parser::QuestionFirstMode::Grill,
            eligible: s.answers.iter().map(|a| a.nick.clone()).collect(),
        });
    }
    let parsed = parse(text, &meta, &ctx).unwrap();
    room.submit(
        Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, false).unwrap(),
    )
    .await
}
fn terminal(f: &Fixture) -> bool {
    f.db()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM contests WHERE kind='grill' AND active=0)",
            [],
            |r| r.get(0),
        )
        .unwrap()
}
async fn seed(f: &Fixture, room: &RoomHandle) {
    assert!(matches!(
        send(f, room, "@member0 Design a plan").await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.count("message.final") == 1).await;
}

#[tokio::test]
async fn sequential_floor_and_export() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    assert!(matches!(
        send(&f, &room, "@member0 $grill $GRILL_ROUNDS=2").await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| terminal(&f)).await;
    assert_eq!(f.count("grill.question"), 4);
    assert_eq!(f.count("grill.answer"), 4);
    assert_eq!(f.count("grill.plan"), 3);
    assert_eq!(f.count("grill.complete"), 1);
    let state: String = f
        .db()
        .query_row(
            "SELECT json_extract(state_json,'$.state') FROM contests WHERE kind='grill'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(state, "COMPLETE");
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

fn status(f: &Fixture) -> String {
    f.db()
        .query_row(
            "SELECT json_extract(state_json,'$.state') FROM contests WHERE kind='grill'",
            [],
            |r| r.get(0),
        )
        .unwrap()
}
fn calls(f: &Fixture, kind: &str) -> i64 {
    f.db()
        .query_row(
            "SELECT COUNT(*) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind=?",
            [kind],
            |r| r.get(0),
        )
        .unwrap()
}
// Each paid logical step exhausts the original two attempts, then an
// affordable replacement; its next repair may be refused by the frozen cap.
fn assert_bounded_replacements(f: &Fixture, kind: &str, logical_steps: i64) {
    let db = f.db();
    let unbounded: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM work WHERE kind=? AND attempt>2",
            [kind],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unbounded, 0);
    let replacements: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE kind=? AND json_type(scheduling_meta,'$.replacedBy') IS NOT NULL", [kind], |r|r.get(0)).unwrap();
    assert_eq!(replacements, logical_steps);
    let changed_inputs: i64 = db.query_row("SELECT COUNT(*) FROM work original JOIN work replacement ON replacement.work_id=json_extract(original.scheduling_meta,'$.replacedBy') WHERE original.kind=? AND (original.context_id<>replacement.context_id OR original.history_through<>replacement.history_through OR json_extract(original.scheduling_meta,'$.binding.model')=json_extract(replacement.scheduling_meta,'$.binding.model'))", [kind], |r|r.get(0)).unwrap();
    assert_eq!(
        changed_inputs, 0,
        "replacement changes model while preserving frozen inputs"
    );
    let repeated_model: i64 = db.query_row("SELECT COUNT(*) FROM (SELECT w.step_id,a.model,COUNT(*) n FROM attempts a JOIN work w USING(work_id) WHERE w.kind=? GROUP BY w.step_id,a.model HAVING n>2)", [kind], |r|r.get(0)).unwrap();
    assert_eq!(repeated_model, 0);
}
fn no_reservation(f: &Fixture) {
    let held: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM reservations WHERE attempt IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(held, 0);
    f.assert_ledger();
}
#[tokio::test]
async fn voluntary_pass_finishes_early() {
    let f = Fixture::scenario(3, Scenario::Pass).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill").await;
    f.wait(|| terminal(&f)).await;
    assert_eq!(f.count("grill.pass"), 2);
    assert_eq!(f.count("grill.answer"), 0);
    assert_eq!(f.count("grill.plan"), 1);
    assert_eq!(calls(&f, "grill.question"), 2);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
        "survived"
    );
    no_reservation(&f);
    room.shutdown().await.unwrap();
}

// Capture the database at HTTP acceptance, before returning this response.
// This is diagnostic evidence; it does not infer a saved result from accounting.
#[derive(Clone)]
struct SendTrace {
    db_path: std::path::PathBuf,
    records: std::sync::Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
}
impl SendTrace {
    fn new(config: &SquadConfig) -> Self {
        Self {
            db_path: config.data_dir.join("squad.db"),
            records: Default::default(),
        }
    }
    fn record(&self, request: &HttpRequest, response: &ResponseTemplate) {
        // Serialize simultaneous accepts into one recorded order. The read
        // transaction keeps every table at the same committed snapshot.
        let mut records = self.records.lock().unwrap();
        let saved = self.snapshot();
        // wiremock exposes the exact template through Debug, but no body getter.
        // Decode its byte array as well so the receipt contains readable SSE.
        let template = format!("{response:?}");
        let body = template
            .split_once("body: Some(")
            .and_then(|(_, tail)| tail.split_once("), delay:"))
            .and_then(|(bytes, _)| serde_json::from_str::<Vec<u8>>(bytes).ok())
            .map(|bytes| String::from_utf8(bytes).unwrap())
            .expect("diagnostic receipt must contain the exact readable provider response body");
        let ordinal = records.len() + 1;

        let request_body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        let starts: Vec<_> = saved["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["model"] == request_body["model"] && a["ended_at"].is_null())
            .collect();
        assert_eq!(
            starts.len(),
            1,
            "send {ordinal}: one identifiable durable provider start"
        );
        let start = starts[0];
        let work = saved["work"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["work_id"] == start["work_id"])
            .unwrap();
        let seat = if work["step_id"].is_null() {
            serde_json::Value::Null
        } else {
            serde_json::json!({"kind":work["kind"],"stepId":work["step_id"],"target":work["target"]})
        };
        if !seat.is_null()
            && let Some(previous) = records
                .iter()
                .rev()
                .find(|record| record["logicalSeat"] == seat)
        {
            assert!(
                start["work_id"] != previous["workId"] || start["attempt"] != previous["attempt"],
                "send {ordinal}: never resend one physical attempt"
            );
            let prior = saved["work"]
                .as_array()
                .unwrap()
                .iter()
                .find(|w| w["work_id"] == previous["workId"])
                .unwrap();
            let metadata: serde_json::Value =
                serde_json::from_str(prior["scheduling_meta"].as_str().unwrap()).unwrap();
            assert_ne!(
                metadata["resultUnknown"], true,
                "send {ordinal}: an unknown predecessor cannot authorize another request"
            );
            let key = format!("attempt{}", previous["attempt"].as_u64().unwrap());
            let proof = &metadata["privateAttemptResults"][&key];
            // These are response-body facts committed before HTTP acceptance,
            // rather than an inference from settled billing or the final DB.
            assert_eq!(
                proof["outcome"], "completed",
                "send {ordinal}: prior terminal response must already be saved"
            );
            assert_eq!(proof["attempt"], previous["attempt"]);
            assert_eq!(proof["model"], previous["request"]["model"]);
            let mut expected_content = String::new();
            let mut expected_finish = None;
            for event in previous["providerAnswer"]
                .as_str()
                .unwrap()
                .lines()
                .filter_map(|line| line.strip_prefix("data: "))
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            {
                for choice in event["choices"].as_array().unwrap() {
                    if let Some(content) = choice["delta"]["content"].as_str() {
                        expected_content.push_str(content);
                    }
                    if let Some(finish) = choice["finish_reason"].as_str() {
                        expected_finish = Some(finish.to_owned());
                    }
                }
            }
            assert_eq!(
                proof["providerResult"]["finishReason"],
                expected_finish.expect("fixture response has a terminal finish reason")
            );
            let content = &proof["providerResult"]["content"];
            assert_eq!(
                content["prefix"], expected_content,
                "send {ordinal}: exact predecessor response is saved before continuation"
            );
            assert_eq!(
                content["bytes"].as_u64(),
                Some(expected_content.len() as u64)
            );
            assert_eq!(content["truncated"], false);
            assert_eq!(
                content["digest"],
                squad_store::commit::digest(&expected_content.as_str()).unwrap()
            );
        }
        records.push(serde_json::json!({
            "send": ordinal,
            "request": request_body,
            "logicalSeat": seat,
            "workId": start["work_id"],
            "attempt": start["attempt"],
            "providerAnswer": body,
            "providerResponseTemplate": template,
            "committedBeforeThisResponse": saved,
        }));
    }
    fn snapshot(&self) -> serde_json::Value {
        let mut db = rusqlite::Connection::open_with_flags(
            &self.db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let tx = db.transaction().unwrap();
        let mut saved = serde_json::Map::new();
        for (name, sql) in [
            ("attempts", "SELECT * FROM attempts ORDER BY rowid"),
            (
                "admission_runs",
                "SELECT * FROM admission_runs ORDER BY rowid",
            ),
            (
                "admission_jobs",
                "SELECT * FROM admission_jobs ORDER BY rowid",
            ),
            (
                "admission_approvals",
                "SELECT * FROM admission_approvals ORDER BY rowid",
            ),
            (
                "admission_starts",
                "SELECT * FROM admission_starts ORDER BY rowid",
            ),
            (
                "work",
                "SELECT work_id,kind,target,step_id,context_id,history_through,attempt,status,error_json,scheduling_meta FROM work ORDER BY rowid",
            ),
            (
                "judge_repairs",
                "SELECT * FROM judge_repairs ORDER BY rowid",
            ),
            ("mode_repairs", "SELECT * FROM mode_repairs ORDER BY rowid"),
            ("contests", "SELECT * FROM contests ORDER BY rowid"),
            ("reservations", "SELECT * FROM reservations ORDER BY rowid"),
            ("spend_daily", "SELECT * FROM spend_daily ORDER BY rowid"),
            (
                "results_and_errors",
                "SELECT seq,kind,payload FROM events WHERE kind IN ('message.final','error','work.state') ORDER BY seq",
            ),
        ] {
            let mut query = tx.prepare(sql).unwrap();
            let columns: Vec<String> = query.column_names().map(|s| s.to_string()).collect();
            let values = query
                .query_map([], |row| {
                    let mut object = serde_json::Map::new();
                    for (i, column) in columns.iter().enumerate() {
                        use rusqlite::types::ValueRef;
                        let value = match row.get_ref(i)? {
                            ValueRef::Null => serde_json::Value::Null,
                            ValueRef::Integer(n) => n.into(),
                            ValueRef::Real(n) => serde_json::json!(n),
                            ValueRef::Text(s) => String::from_utf8_lossy(s).into_owned().into(),
                            ValueRef::Blob(b) => format!("{b:?}").into(),
                        };
                        object.insert(column.clone(), value);
                    }
                    Ok(serde_json::Value::Object(object))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            saved.insert(name.into(), values.into());
        }
        serde_json::Value::Object(saved)
    }

    fn emit_terminal_and_check(&self, label: &str) {
        let saved = self.snapshot();
        eprintln!(
            "TERMINAL_DATABASE_RECEIPT {label}\n{}",
            serde_json::to_string_pretty(&saved).unwrap()
        );
        let records = self.records.lock().unwrap();
        let attempts = saved["attempts"].as_array().unwrap();
        let work = saved["work"].as_array().unwrap();
        let mut traced = std::collections::BTreeSet::new();
        let mut expected_spent = 0_i64;
        let mut capacity_consumed = 0_i64;
        let mut accepted_estimate = None;
        let mut accepted_shares = None;
        for send in records.iter() {
            let before = &send["committedBeforeThisResponse"];
            let model = &send["request"]["model"];
            let candidates: Vec<_> = before["attempts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|a| a["model"] == *model && a["ended_at"].is_null())
                .collect();
            assert_eq!(
                candidates.len(),
                1,
                "each HTTP send has one identifiable durable start"
            );
            let start = candidates[0];
            let key = (
                start["work_id"].as_str().unwrap().to_owned(),
                start["attempt"].as_u64().unwrap(),
            );
            assert!(
                traced.insert(key.clone()),
                "one HTTP send per physical attempt"
            );
            let final_attempt = attempts
                .iter()
                .find(|a| a["work_id"] == start["work_id"] && a["attempt"] == start["attempt"])
                .unwrap();
            let usage = send["providerAnswer"]
                .as_str()
                .unwrap()
                .lines()
                .filter_map(|line| line.strip_prefix("data: "))
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .find_map(|value| value.get("usage").cloned())
                .expect("scripted provider response includes exact usage");
            let cost = (usage["cost"].as_f64().unwrap() * 1_000_000.0).round() as i64;
            expected_spent += cost;
            assert_eq!(final_attempt["outcome"], "completed");
            assert_eq!(final_attempt["unresolved"], 0);
            assert_eq!(final_attempt["reported_cost_micros"], cost);
            assert_eq!(final_attempt["settled_cost_micros"], cost);
            let retained_usage: serde_json::Value =
                serde_json::from_str(final_attempt["usage_json"].as_str().unwrap()).unwrap();
            assert_eq!(retained_usage["inputTokens"], usage["prompt_tokens"]);
            assert_eq!(retained_usage["outputTokens"], usage["completion_tokens"]);
            assert_eq!(
                (retained_usage["costUsd"].as_f64().unwrap() * 1_000_000.0).round() as i64,
                cost
            );
            let current = before["work"]
                .as_array()
                .unwrap()
                .iter()
                .find(|w| w["work_id"] == start["work_id"])
                .unwrap();
            if !current["step_id"].is_null() {
                // Parallel fanout can durably start several requests before
                // the first HTTP acceptance. Count every durable contest start
                // in this snapshot, rather than only earlier trace ordinals.
                capacity_consumed = before["attempts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|a| !a["contest_id"].is_null())
                    .map(|a| {
                        let w = before["work"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|w| w["work_id"] == a["work_id"])
                            .unwrap();
                        let m: serde_json::Value =
                            serde_json::from_str(w["scheduling_meta"].as_str().unwrap()).unwrap();
                        m["attemptReservationMicros"].as_i64().unwrap()
                    })
                    .sum();
                let plan: serde_json::Value =
                    serde_json::from_str(before["contests"][0]["plan_json"].as_str().unwrap())
                        .unwrap();
                let estimate = &plan["estimate"];
                let shares = &plan["settings"]["attemptShares"];
                if let Some(original) = &accepted_estimate {
                    assert_eq!(estimate, original, "accepted quote stays frozen");
                } else {
                    accepted_estimate = Some(estimate.clone());
                }
                if let Some(original) = &accepted_shares {
                    assert_eq!(shares, original, "accepted attempt prices stay frozen");
                } else {
                    accepted_shares = Some(shares.clone());
                }
                let quote =
                    (estimate["reservedUsd"].as_f64().unwrap() * 1_000_000.0).round() as i64;
                let remainder: i64 = before["reservations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|r| !r["plan_id"].is_null() && r["work_id"].is_null())
                    .map(|r| r["amount_micros"].as_i64().unwrap())
                    .sum();
                assert!(quote > 0 && capacity_consumed <= quote);
                assert_eq!(
                    remainder,
                    quote - capacity_consumed,
                    "every physical start consumes only frozen quoted capacity"
                );
            }
        }
        for attempt in attempts {
            let key = (
                attempt["work_id"].as_str().unwrap().to_owned(),
                attempt["attempt"].as_u64().unwrap(),
            );
            if !traced.contains(&key) {
                assert!(
                    attempt["target"].as_str().unwrap().starts_with("ping:"),
                    "unlisted attempt must be a native fixture ping"
                );
                assert_eq!(attempt["reported_cost_micros"], 0);
                assert_eq!(attempt["settled_cost_micros"], 0);
                assert_eq!(attempt["unresolved"], 0);
            }
        }
        let quote = (accepted_estimate.unwrap()["reservedUsd"].as_f64().unwrap() * 1_000_000.0)
            .round() as i64;
        let final_plan: serde_json::Value =
            serde_json::from_str(saved["contests"][0]["plan_json"].as_str().unwrap()).unwrap();
        assert_eq!(
            (final_plan["estimate"]["reservedUsd"].as_f64().unwrap() * 1_000_000.0).round() as i64,
            quote
        );
        assert!(
            saved["contests"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["active"] == 0)
        );
        for row in saved["reservations"].as_array().unwrap() {
            assert_eq!(
                (row["amount_micros"].as_i64(), row["unresolved"].as_i64()),
                (Some(0), Some(0))
            );
            assert!(row["work_id"].is_string() && row["attempt"].is_u64());
            assert!(
                saved["admission_starts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|start| {
                        start["generation_work_id"] == row["work_id"]
                            && start["generation_attempt"] == row["attempt"]
                            && start["state"] == "settled"
                    }),
                "a terminal reservation must identify its settled physical send: {row}"
            );
        }
        for row in saved["spend_daily"].as_array().unwrap() {
            assert_eq!(row["reserved_micros"], 0);
            assert_eq!(row["unknown_calls"], 0);
        }
        let spent: i64 = saved["spend_daily"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["spent_micros"].as_i64().unwrap())
            .sum();
        assert_eq!(
            spent, expected_spent,
            "terminal cost equals exact scripted provider usage, including any zero-cost calls"
        );
        assert!(work.iter().all(|w| {
            let metadata: serde_json::Value =
                serde_json::from_str(w["scheduling_meta"].as_str().unwrap()).unwrap();
            metadata["resultUnknown"] != true
        }));
        eprintln!(
            "TERMINAL_MONEY_CHECK {label}: accepted={quote}, consumed_capacity={capacity_consumed}, unused_capacity_released={}, spent={spent}, reserved=0, unknown=0",
            quote - capacity_consumed
        );
    }

    fn emit(&self, label: &str) {
        eprintln!(
            "HTTP_ACCEPTANCE_RECEIPT {label}\n{}",
            serde_json::to_string_pretty(&*self.records.lock().unwrap()).unwrap()
        );
    }
}

#[derive(Clone)]
struct TracedAnswers {
    inner: Answers,
    trace: SendTrace,
}
impl Respond for TracedAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let response = self.inner.respond(request);
        self.trace.record(request, &response);
        response
    }
}
async fn trace_sends(f: &Fixture, scenario: Scenario) -> SendTrace {
    let trace = SendTrace::new(&f.config);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(TracedAnswers {
            inner: Answers {
                scenario,
                calls: Default::default(),
            },
            trace: trace.clone(),
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    trace
}

#[tokio::test]
async fn invalid_pass_is_retried_and_skipped_without_survival() {
    let f = Fixture::scenario(3, Scenario::InvalidQuestion).await;
    let trace = trace_sends(&f, Scenario::InvalidQuestion).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill").await;
    f.wait(|| terminal(&f)).await;
    trace.emit("grill invalid_pass_is_retried_and_skipped_without_survival");
    trace.emit_terminal_and_check("grill invalid_pass_is_retried_and_skipped_without_survival");
    no_reservation(&f);
    // Three complete six-call known-rejection chains, then one final
    // question. Its 49,443µ$ remainder cannot fund another 65,427µ$ share.
    assert_eq!(calls(&f, "grill.question"), 19);
    assert_bounded_replacements(&f, "grill.question", 6);
    assert_eq!(f.count("grill.pass"), 4);
    assert_eq!(f.count("grill.plan"), 1);
    assert_eq!(status(&f), "COMPLETE");
    let voluntary:i64=f.db().query_row("SELECT COUNT(*) FROM events WHERE kind='grill.pass' AND json_extract(payload,'$.reason')='pass'",[],|r|r.get(0)).unwrap();
    assert_eq!(voluntary, 0);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn leader_exhaustion_preserves_last_plan() {
    let f = Fixture::scenario(3, Scenario::LeaderFailure).await;
    let trace = trace_sends(&f, Scenario::LeaderFailure).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill").await;
    f.wait(|| terminal(&f)).await;
    trace.emit("grill leader_exhaustion_preserves_last_plan");
    trace.emit_terminal_and_check("grill leader_exhaustion_preserves_last_plan");
    no_reservation(&f);
    assert_eq!(status(&f), "FAILED");
    assert_eq!(calls(&f, "grill.answer"), 6);
    assert_bounded_replacements(&f, "grill.answer", 2);
    assert_eq!(f.count("grill.plan"), 1);
    assert_eq!(f.count("grill.answer"), 0);
    let export = room
        .export(ExportScope::Grill, Some(contest(&f)))
        .await
        .unwrap();
    assert!(export.contains("Initial plan"));
    assert!(export.contains("How does mechanism"));
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn confirmation_cancel_and_restart_without_duplicate_calls() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    let result = send(&f, &room, "@member0 $grill").await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    assert_eq!(calls(&f, "grill.question"), 0);
    assert_eq!(room.state().await.pending_preflights.len(), 1);
    room.shutdown().await.unwrap();
    drop(room);
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(calls(&f, "grill.question"), 0);
    assert!(matches!(
        room.submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| terminal(&f)).await;
    let before = calls(&f, "grill.question");
    assert_eq!(before, 4);
    room.shutdown().await.unwrap();
    drop(room);
    let room = f.open(OpenMode::Interactive).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(calls(&f, "grill.question"), before);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn cancellation_and_expiry_do_not_call_provider() {
    for expire in [false, true] {
        let mut f = Fixture::new().await;
        f.config.budget.debate_confirm_usd = 0.;
        let room = f.open(OpenMode::Interactive).await;
        seed(&f, &room).await;
        let result = send(&f, &room, "@member0 $grill").await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } = result
        else {
            panic!("{result:?}")
        };
        if expire {
            let mut changed = plan.clone();
            changed.expires_at = chrono::Utc::now() - chrono::Duration::seconds(1);
            f.db()
                .execute(
                    "UPDATE contests SET plan_json=?,expires_at=?",
                    rusqlite::params![
                        serde_json::to_string(&changed).unwrap(),
                        changed.expires_at.to_rfc3339()
                    ],
                )
                .unwrap();
        }
        let req = if expire {
            Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: plan.contest_id,
                plan_id: plan.plan_id,
            }
        } else {
            Request::ContestCancel {
                request_id: EventId::new(),
                contest_id: plan.contest_id,
                plan_id: plan.plan_id,
            }
        };
        room.submit(req).await;
        assert_eq!(status(&f), "STOPPED");
        assert_eq!(calls(&f, "grill.question"), 0);
        no_reservation(&f);
        room.shutdown().await.unwrap();
    }
}
#[tokio::test]
async fn daily_refusal_before_any_grill_attempt() {
    let mut f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    room.shutdown().await.unwrap();
    // The ordinary seed call must itself fit its priced reservation. Apply the
    // small cap after collecting the plan, before admitting the grill.
    f.config.budget.daily_max_usd = 0.05;
    let room = f.open(OpenMode::Interactive).await;
    let result = send(&f, &room, "@member0 $grill").await;
    assert!(
        matches!(
            result,
            RequestResult::Rejected {
                error: ErrorPayload {
                    code: ErrorCode::DAILY_MAX_REACHED,
                    ..
                },
                ..
            }
        ),
        "{result:?}"
    );
    assert_eq!(calls(&f, "grill.question"), 0);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn question_first_pick_reuses_ordinary_answers() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let result = send(&f, &room, "@all $grill Design a plan").await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("contest.pick_requested") == 1).await;
    assert_eq!(calls(&f, "reply"), 3);
    let result = send(&f, &room, "@member1").await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| terminal(&f)).await;
    assert_eq!(status(&f), "COMPLETE");
    assert_eq!(calls(&f, "reply"), 3);
    assert_eq!(f.count("contest.picked"), 1);
    assert_eq!(f.count("grill.question"), 4);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn stop_fences_inflight_floor_and_releases_hold() {
    let f = Fixture::scenario(3, Scenario::SlowQuestion).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill").await;
    f.wait(|| calls(&f, "grill.question") == 1).await;
    let later = send(&f, &room, "@member2 Later ordinary request").await;
    assert!(matches!(later, RequestResult::Rejected { error, .. }
        if error.code == ErrorCode::DEBATE_BUSY
            && error.recovery.as_ref().is_some_and(|r| r.details["deferredRecipients"] == true)));
    let held: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM work WHERE held_by_contest_id IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(held, 0);
    let result = room
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: Some(nick("member0")),
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    assert_eq!(status(&f), "STOPPED");
    tokio::time::sleep(Duration::from_millis(2200)).await;
    let later = send(&f, &room, "@member2 Later ordinary request").await;
    assert!(matches!(later, RequestResult::Accepted { .. }), "{later:?}");
    f.wait(|| f.count("message.final") == 2).await;
    assert_eq!(f.count("grill.pass"), 0);
    assert_eq!(f.count("grill.question"), 0);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
fn contest(f: &Fixture) -> ContestId {
    f.db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='grill'",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap()
        .parse()
        .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum GrillRestartBoundary {
    SavedAnswer,
    UnstartedAnswer,
}

fn accepted_grill_events(f: &Fixture) -> Vec<(i64, String, String)> {
    let db = f.db();
    db.prepare("SELECT seq,kind,payload FROM events WHERE kind LIKE 'grill.%' ORDER BY seq")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

async fn restart_at_grill_boundary(boundary: GrillRestartBoundary) {
    let mut f = Fixture::scenario(3, Scenario::Happy).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    let saved_answer = matches!(boundary, GrillRestartBoundary::SavedAnswer);
    let gated_kind = if saved_answer {
        "grill.question"
    } else {
        "grill.answer"
    };
    // A test-owned queue barrier prevents claim/StartAttempt, rather than
    // racing a running counter against HTTP acceptance. No time-based gate.
    let condition = if saved_answer {
        "NEW.kind='grill.question' AND EXISTS(SELECT 1 FROM events WHERE kind='grill.answer')"
    } else {
        "NEW.kind='grill.answer' AND NOT EXISTS(SELECT 1 FROM events WHERE kind='grill.answer')"
    };
    f.db().execute_batch(&format!(
        "CREATE TRIGGER grill_restart_barrier AFTER INSERT ON work WHEN {condition} BEGIN UPDATE work SET runnable=0 WHERE work_id=NEW.work_id; END;"
    )).unwrap();
    assert!(matches!(
        send(&f, &room, "@member0 $grill $GRILL_ROUNDS=1").await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| {
        let paused: bool = f.db().query_row(
            "SELECT EXISTS(SELECT 1 FROM work WHERE kind=? AND status='queued' AND runnable=0 AND attempt=0)",
            [gated_kind], |r| r.get(0),
        ).unwrap();
        paused && f.count("grill.question") == 1 && f.count("grill.answer") == i64::from(saved_answer)
    }).await;
    let gated: String = f.db().query_row(
        "SELECT work_id FROM work WHERE kind=? AND status='queued' AND runnable=0 AND attempt=0",
        [gated_kind], |r| r.get(0),
    ).unwrap();
    let assert_boundary = || {
        let db = f.db();
        let untouched: bool = db.query_row(
            "SELECT status='queued' AND runnable=0 AND attempt=0 AND NOT EXISTS(SELECT 1 FROM attempts WHERE work_id=work.work_id) FROM work WHERE work_id=?",
            [&gated], |r| r.get(0),
        ).unwrap();
        assert!(
            untouched,
            "{boundary:?}: the blocked assignment has never durably started"
        );
        assert_eq!(f.count("grill.question"), 1);
        assert_eq!(f.count("grill.answer"), i64::from(saved_answer));
        assert_eq!(calls(&f, "grill.answer"), i64::from(saved_answer));
        let unknown: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM work WHERE json_extract(scheduling_meta,'$.resultUnknown')=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            unknown, 0,
            "{boundary:?}: this is a proven safe boundary, not automatic unknown-result recovery"
        );
        if saved_answer {
            let (state, raw): (String, String) = db.query_row(
                "SELECT status,json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE kind='grill.answer'",
                [], |r| Ok((r.get(0)?, r.get(1)?)),
            ).unwrap();
            assert_eq!(state, "completed");
            let proof: serde_json::Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(proof["outcome"], "completed");
            assert_eq!(proof["model"], f.config.agents[0].model);
            assert_eq!(proof["providerResult"]["finishReason"], "stop");
            assert_eq!(proof["providerResult"]["content"]["truncated"], false);
            let body: serde_json::Value = serde_json::from_str(
                proof["providerResult"]["content"]["prefix"]
                    .as_str()
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                body,
                serde_json::json!({"answers":[{"questionIndex":0,"answer":"Use a bounded queue.","planChanges":"Add backpressure."}]})
            );
        }
    };
    assert_boundary();
    let answer_posts_before = f
        .fake
        .captured_bodies()
        .await
        .iter()
        .filter(|body| {
            body["messages"]
                .to_string()
                .contains("Return a JSON object with only answers")
        })
        .count();
    assert_eq!(answer_posts_before, usize::from(saved_answer));
    let accepted = accepted_grill_events(&f);
    let saved_answer_proof: Option<(String, String)> = if saved_answer {
        Some(f.db().query_row("SELECT work_id,json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE kind='grill.answer' AND status='completed'", [], |r|Ok((r.get(0)?,r.get(1)?))).unwrap())
    } else {
        None
    };
    room.shutdown().await.unwrap();
    assert_boundary();
    assert_eq!(
        accepted_grill_events(&f),
        accepted,
        "shutdown preserves every accepted turn"
    );
    assert_eq!(
        f.fake
            .captured_bodies()
            .await
            .iter()
            .filter(|body| body["messages"]
                .to_string()
                .contains("Return a JSON object with only answers"))
            .count(),
        answer_posts_before
    );
    drop(room);
    // There are no workers between close and reopen; release only the exact
    // assignment the fixture prevented from starting.
    let mut db = f.db();
    let tx = db.transaction().unwrap();
    tx.execute_batch("DROP TRIGGER grill_restart_barrier")
        .unwrap();
    assert_eq!(tx.execute("UPDATE work SET runnable=1 WHERE work_id=? AND status='queued' AND runnable=0 AND attempt=0", [&gated]).unwrap(), 1);
    tx.commit().unwrap();
    drop(db);
    f.config.agents[0].persona = "CHANGED_PERSONA_AFTER_ADMISSION".into();
    let overrides = f._dir.path().join("overrides");
    std::fs::create_dir(&overrides).unwrap();
    std::fs::write(
        overrides.join("grill.answer.md"),
        format!(
            "CHANGED_TEMPLATE_AFTER_ADMISSION\n{}",
            include_str!("../prompts/grill.answer.md")
        ),
    )
    .unwrap();
    f.config.prompts.directory = Some(overrides);
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| terminal(&f)).await;
    assert_eq!(f.count("grill.question"), 2);
    assert_eq!(calls(&f, "grill.question"), 2);
    assert_eq!(f.count("grill.answer"), 2);
    assert_eq!(calls(&f, "grill.answer"), 2);
    assert_eq!(status(&f), "COMPLETE");
    assert_eq!(f.count("grill.complete"), 1);
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM attempts a JOIN work w USING(work_id) WHERE w.kind='grill.answer' AND a.model=?", [&f.config.agents[0].model], |r|r.get::<_,i64>(0)).unwrap(), 2, "both accepted answers use the admitted leader model");
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='trigger' AND name='grill_restart_barrier'", [], |r|r.get::<_,i64>(0)).unwrap(), 0);
    assert_eq!(
        f.db()
            .query_row("SELECT status FROM work WHERE work_id=?", [&gated], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
        "completed",
        "the exact unstarted assignment continues after release"
    );
    if let Some((id, proof)) = saved_answer_proof {
        assert_eq!(f.db().query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=? AND status='completed'", [id], |r|r.get::<_,String>(0)).unwrap(), proof, "saved accepted answer proof survives unchanged");
    }
    let after = accepted_grill_events(&f);
    assert!(
        accepted.iter().all(|event| after.contains(event)),
        "every saved turn remains byte-for-byte identical after reopen"
    );
    let requests = f.fake.server.received_requests().await.unwrap();
    let mut answer_posts = 0;
    for r in requests
        .into_iter()
        .filter(|r| r.url.path().ends_with("completions"))
    {
        let body = String::from_utf8(r.body).unwrap();
        if body.contains("Return a JSON object with only answers") {
            answer_posts += 1;
            assert!(!body.contains("CHANGED_PERSONA_AFTER_ADMISSION"));
            assert!(!body.contains("CHANGED_TEMPLATE_AFTER_ADMISSION"));
        }
    }
    assert_eq!(
        answer_posts, 2,
        "exactly two physical answer requests across the safe restart"
    );
    no_reservation(&f);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn restart_preserves_accepted_turns_and_frozen_prompts() {
    restart_at_grill_boundary(GrillRestartBoundary::SavedAnswer).await;
}

#[tokio::test]
async fn restart_before_first_answer_dispatch_preserves_frozen_prompts() {
    restart_at_grill_boundary(GrillRestartBoundary::UnstartedAnswer).await;
}

#[tokio::test]
async fn real_floor_is_limited_to_selected_participants() {
    let f = Fixture::scenario(4, Scenario::Happy).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 @member1 $grill").await;
    f.wait(|| terminal(&f)).await;
    let outsiders:i64=f.db().query_row("SELECT COUNT(*) FROM history WHERE context_id IN ('member2','member3') AND projection_key LIKE 'grill.%'",[],|r|r.get(0)).unwrap();
    assert_eq!(outsiders, 0);
    let events = room.page_events(None, 500).await.unwrap();
    for e in events {
        if matches!(
            e.content,
            EnvelopePayload::GrillQuestion(_)
                | EnvelopePayload::GrillAnswer(_)
                | EnvelopePayload::GrillPlan(_)
        ) {
            assert_eq!(
                e.base.recipients,
                vec![
                    Recipient::Me,
                    Recipient::Member(nick("member0")),
                    Recipient::Member(nick("member1"))
                ]
            );
        }
    }
    let export = room
        .export(ExportScope::Grill, Some(contest(&f)))
        .await
        .unwrap();
    assert!(export.contains("Plan changes"));
    assert!(export.contains("bounded queues"));
    assert!(!export.contains("PERSONA"));
    let projections:i64=f.db().query_row("SELECT COUNT(*) FROM history WHERE context_id LIKE 'contest:%' AND projection_key='grill.working'",[],|r|r.get(0)).unwrap();
    assert!(projections > 0);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn quoted_plan_source_is_frozen_and_clear_removes_all_floor_records() {
    let f = Fixture::scenario(3, Scenario::Pass).await;
    let room = f.open(OpenMode::Interactive).await;
    let ctx = parser::ParseContext {
        roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let err = parse("@member0 $grill", &Default::default(), &ctx).unwrap_err();
    assert_eq!(
        err.message,
        "@member0 has no plan to grill yet. Ask it something first."
    );
    seed(&f, &room).await;
    let source = room
        .page_events(None, 500)
        .await
        .unwrap()
        .into_iter()
        .find(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
        .unwrap();
    send(&f, &room, "@member0 A different plan").await;
    f.wait(|| f.count("message.final") == 2).await;
    let result = send_meta(
        &f,
        &room,
        "@member0 $grill Focus on cost",
        parser::SubmissionMeta {
            quote: vec![source.base.id],
            ..Default::default()
        },
    )
    .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| terminal(&f)).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key='grill.settings'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let frozen: GrillPreflight = serde_json::from_str(&raw).unwrap();
    let EnvelopePayload::MessageFinal(reply) = source.content else {
        panic!()
    };
    assert_eq!(
        frozen.setup.source_message_id,
        reply.completed.generation.message_id
    );
    assert_eq!(frozen.setup.focus, "Focus on cost");
    assert_eq!(f.count("verdict"), 0);
    assert_eq!(calls(&f, "judge"), 0);
    let trophies: i64 = f
        .db()
        .query_row(
            "SELECT COALESCE(SUM(wins+losses+trophies),0) FROM scores",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(trophies, 0);
    let result = room
        .submit(Request::Clear {
            request_id: EventId::new(),
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    for table in [
        "grill_plans",
        "grill_turns",
        "contest_private_maps",
        "contests",
    ] {
        let count: i64 = f
            .db()
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "{table}");
    }
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn generation_identity_bound_readers_and_durable_deadline_are_enforced() {
    let f = Fixture::scenario(3, Scenario::SlowQuestion).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill").await;
    f.wait(|| calls(&f, "grill.question") == 1).await;
    let db = f.db();
    let (raw,attempt,fence,epoch):(String,u32,i64,i64)=db.query_row("SELECT scheduling_meta,attempt,lease_fence,epoch FROM work WHERE kind='grill.question'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let mut work: Work = serde_json::from_value(value["work"].clone()).unwrap();
    work.attempt = attempt;
    let owner = ExecutorKey::Member(nick("member1"));
    let record = squad_store::work::record(&db, work.work_id)
        .unwrap()
        .unwrap();
    let deadline = record.deadline.unwrap();
    assert!(
        deadline > chrono::Utc::now()
            && deadline <= chrono::Utc::now() + chrono::Duration::seconds(180)
    );
    db.execute(
        "UPDATE work SET lease_until=? WHERE work_id=?",
        rusqlite::params![
            (deadline + chrono::Duration::seconds(10)).to_rfc3339(),
            work.work_id.to_string()
        ],
    )
    .unwrap();
    assert!(
        squad_store::work::check_fence(
            &db,
            work.work_id,
            &owner,
            attempt,
            fence as u64,
            epoch as u64,
            deadline + chrono::Duration::milliseconds(1)
        )
        .is_err()
    );
    let make = |message_id| {
        EnvelopePayload::ContestArtifact(ContestArtifact {
            kind: None,
            round: None,
            actor: None,
            audience: None,
            body: None,
            contest_id: work.contest_id.unwrap(),
            step_id: work.step_id.unwrap(),
            artifact_kind: Text::new("grill.question").unwrap(),
            work_id: Some(work.work_id),
            source_refs: vec![],
            data: serde_json::json!({"generation":GenerationIdentity{message_id,work_id:work.work_id,trigger_event_id:work.trigger_event_id,attempt},"raw":"PASS","finishReason":"stop"}),
        })
    };
    assert!(squad_core::router::grill::canonical(&db, &work, &make(work.message_id)).is_ok());
    assert!(squad_core::router::grill::canonical(&db, &work, &make(MessageId::new())).is_err());
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let foreign = squad_store::readers::ScopedReaders::new(
        store.clone(),
        ExecutorKey::Member(nick("member2")),
        epoch as u64,
    );
    assert_eq!(
        foreign.for_work(work.work_id).await.unwrap_err(),
        ReaderError::Forbidden
    );
    assert_eq!(
        foreign
            .prompt_values_for_work(work.work_id)
            .await
            .unwrap_err(),
        ReaderError::Forbidden
    );
    room.submit(Request::Stop {
        request_id: EventId::new(),
        target: None,
    })
    .await;
    assert!(squad_core::router::grill::canonical(&db, &work, &make(work.message_id)).is_err());
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn confirmation_rechecks_daily_cap_after_restart() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    let result = send(&f, &room, "@member0 $grill").await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    room.shutdown().await.unwrap();
    drop(room);
    f.config.budget.daily_max_usd = 0.05;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(&result,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED&&error.text.as_str().starts_with("This step may cost up to $1.30;")&&error.text.as_str().contains("this session limit of $0.05")&&error.text.as_str().contains("New sessions have separate ledgers.")),
        "{result:?}"
    );
    assert_eq!(status(&f), "FAILED");
    assert_eq!(calls(&f, "grill.question"), 0);
    no_reservation(&f);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn expired_started_question_keeps_unknown_cost_without_retry_or_late_acceptance() {
    let f = Fixture::scenario(3, Scenario::SlowQuestion).await;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    send(&f, &room, "@member0 $grill $GRILL_ROUNDS=1").await;
    squad_test_support::timeout(
        Duration::from_secs(15),
        "grill_workflows::question accepted before deadline control",
        async {
            loop {
                if f.fake.captured_bodies().await.iter().any(|body| {
                    body["model"] == "fixture/member1"
                        && body["messages"].to_string().contains("Return exactly PASS")
                }) {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    let unknown:String=f.db().query_row("SELECT work_id FROM work WHERE kind='grill.question' AND target='member1' ORDER BY rowid DESC LIMIT 1",[],|row|row.get(0)).unwrap();
    // Preserve the original deadline-expiry control. Only the started first
    // attempt is expired; an unknown provider result cannot fund attempt two.
    f.wait(|| {
        let mut db=f.db();
        let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).unwrap();
        let now=chrono::Utc::now();
        let changed=tx.execute("UPDATE work SET execution_deadline=?1 WHERE work_id=?2 AND status='running' AND attempt=1 AND provider_may_have_started=1",rusqlite::params![(now-chrono::Duration::milliseconds(1)).to_rfc3339(),&unknown]).unwrap();
        if changed==1 {squad_store::leases::recover(&tx,false,now).unwrap();}
        tx.commit().unwrap();
        changed==1
    }).await;
    f.wait(||f.db().query_row("SELECT status='failed' AND completed_event_seq IS NOT NULL AND json_extract(error_json,'$.recovery.details.resultUnknown')=1 FROM work WHERE work_id=?",[&unknown],|row|row.get::<_,bool>(0)).unwrap()).await;
    let before = f.fake.captured_bodies().await;
    assert_eq!(
        before
            .iter()
            .filter(|body| body["model"] == "fixture/member1"
                && body["messages"].to_string().contains("Return exactly PASS"))
            .count(),
        1
    );
    let error: String = f
        .db()
        .query_row(
            "SELECT error_json FROM work WHERE work_id=?",
            [&unknown],
            |row| row.get(0),
        )
        .unwrap();
    let error: ErrorPayload = serde_json::from_str(&error).unwrap();
    assert_eq!(
        error.code,
        ErrorCode::PROVIDER_TIMEOUT,
        "deadline cause stays distinct from the unknown result"
    );
    let recovery = error
        .recovery
        .expect("unknown timeout exposes labelled recovery");
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert!(
        recovery
            .options
            .iter()
            .any(|option| option.action == RecoveryAction::Cancel)
    );
    assert_eq!(calls(&f, "grill.question"), 1);
    assert_eq!(f.count("grill.question"), 0);
    assert_eq!(f.count("grill.complete"), 0);
    assert_eq!(f.count("grill.plan"), 1);
    let witness: String = f.db().query_row(
        "SELECT json_object(
            'logical',(SELECT json_group_array(json_array(attempt,outcome,unresolved,estimated_cost_usd,reported_cost_micros,settled_cost_micros)) FROM attempts WHERE work_id=?1),
            'wire',(SELECT json_group_array(json_array(generation_attempt,day,state,amount_micros,settled_cost_micros)) FROM admission_starts WHERE generation_work_id=?1),
            'reservations',(SELECT json_group_array(json_array(w.kind,r.attempt,r.day,r.amount_micros,r.unresolved,r.plan_id IS NOT NULL))
                FROM reservations r LEFT JOIN work w USING(work_id)),
            'all_wires',(SELECT json_group_array(json_array(w.kind,s.generation_attempt,s.day,s.state,s.amount_micros))
                FROM admission_starts s LEFT JOIN work w ON s.generation_work_id=w.work_id
                WHERE s.state IN ('prepared','sending','unknown')),
            'prepaid',(SELECT json_group_array(json_array(day,held_micros)) FROM admission_jobs WHERE held_micros<>0),
            'daily',(SELECT json_group_array(json_array(day,spent_micros,reserved_micros,unknown_calls)) FROM spend_daily))",
        [&unknown], |row| row.get(0),
    ).unwrap();
    eprintln!("PHASE_HOLD_WITNESS {witness}");
    let retained_wire = || {
        f.db()
            .query_row(
                "SELECT start_id,day,amount_micros FROM admission_starts
         WHERE generation_work_id=? AND generation_attempt=1 AND state IN ('sending','unknown')",
                [&unknown],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .unwrap()
    };
    let held = retained_wire();
    assert!(held.2 > 0, "the one started wire keeps its possible charge");
    let (remainder, pool_count, plan_pool, daily_held): (i64,i64,i64,i64) = f.db().query_row(
        "SELECT
         (SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?1),
         (SELECT COUNT(*) FROM reservations r JOIN contests c ON c.plan_id=r.plan_id JOIN work w ON w.contest_id=c.contest_id WHERE w.work_id=?1 AND r.work_id IS NULL),
         (SELECT COALESCE(SUM(r.amount_micros),0) FROM reservations r JOIN contests c ON c.plan_id=r.plan_id JOIN work w ON w.contest_id=c.contest_id WHERE w.work_id=?1 AND r.work_id IS NULL),
         (SELECT reserved_micros FROM spend_daily WHERE day=?2)",
        rusqlite::params![&unknown,&held.1],
        |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
    ).unwrap();
    assert_eq!(
        (remainder, pool_count, plan_pool, daily_held),
        (0, 1, 0, held.2),
        "pause releases unused scopes and retains the canonical plan and original wire"
    );
    f.assert_ledger();
    let stopped = room
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    assert!(
        matches!(stopped, RequestResult::Accepted { .. }),
        "{stopped:?}"
    );
    assert_eq!(status(&f), "STOPPED");
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    assert_eq!(
        f.db()
            .query_row(
                "SELECT attempt FROM work WHERE work_id=?",
                [&unknown],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
    assert_eq!(retained_wire(), held);
    assert_eq!(
        f.fake.captured_bodies().await,
        before,
        "explicit Stop cannot cause a retry or accept the delayed result"
    );
    assert_eq!(f.count("grill.complete"), 0);
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn preflight_plan_expires_after_ten_minutes() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = f.open(OpenMode::Interactive).await;
    seed(&f, &room).await;
    let result = send(&f, &room, "@member0 $grill").await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    let ttl = plan.expires_at - chrono::Utc::now();
    assert!(
        ttl > chrono::Duration::minutes(9) && ttl <= chrono::Duration::minutes(10),
        "{ttl}"
    );
}

#[tokio::test]
async fn paid_grill_completes_under_its_exact_reviewed_receipt() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::OneShot).await;
    let request = Request::GrillPlanPreview {
        input: UserMessageInput {
            message_id: MessageId::new(),
            text: Text::diagnostic("Review this plan"),
            quote: None,
            reply_to: None,
            tournament_entry_tokens: None,
        },
        plan: "Build a database service with rollback and authentication.".into(),
        participants: f
            .config
            .agents
            .iter()
            .map(|agent| agent.nick.clone())
            .collect(),
        rounds: 1,
        focus: "Review this plan".into(),
    };
    let quote = room
        .quote_contest(request, Some(100_000_000))
        .await
        .unwrap();
    assert_eq!(quote.kind, ContestKind::Grill);
    assert!(quote.maximum_micros > 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    let result = room.confirm_contest_quote(quote.receipt_id).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| terminal(&f)).await;
    let db = f.db();
    let exposure: (i64, i64, i64) = db
        .query_row(
            "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    let mut q = db
        .prepare("SELECT kind,status,error_json FROM work ORDER BY rowid")
        .unwrap();
    let work = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        status(&f),
        "COMPLETE",
        "quote={quote:?}, exposure={exposure:?}, work={work:?}"
    );
    assert_eq!(
        f.count("grill.question"),
        2,
        "quote={quote:?}, exposure={exposure:?}, work={work:?}"
    );
    assert_eq!(f.count("grill.answer"), 2);
    assert_eq!(f.count("grill.complete"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 5);
    assert!(exposure.0 > 0 && exposure.0 <= quote.maximum_micros as i64);
    assert_eq!((exposure.1, exposure.2), (0, 0));
    assert!(matches!(
        room.confirm_contest_quote(quote.receipt_id).await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.fake.captured_bodies().await.len(), 5);
    room.shutdown().await.unwrap();
}
