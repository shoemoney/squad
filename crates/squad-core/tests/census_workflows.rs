#[path = "support/committed_progress.rs"]
mod committed_progress;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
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
        config.agents = (0..6)
            .map(|i| config::AgentConfig {
                nick: nick(&format!("member{i}")),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = 100.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers)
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
        let mut db = self.db();
        let tx = db.transaction().unwrap();
        let (spent,reserved,unknown):(i64,i64,i64)=tx.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
        let actual: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(reported_cost_micros),0) FROM attempts",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let held: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let pending: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM attempts WHERE unresolved=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!((spent, reserved, unknown), (actual, held, pending));
        assert!(spent >= 0 && reserved >= 0);
    }
    async fn wait(&self, check: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(15),
            "census_workflows.rs::wait committed progress",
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
fn request(config: &SquadConfig, text: &str) -> squad_protocol::Request {
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let meta = parser::SubmissionMeta::default();
    squad_protocol::Request::from_parsed(
        EventId::new(),
        parse(text, &meta, &ctx).unwrap(),
        &meta,
        false,
    )
    .unwrap()
}
#[derive(Clone)]
struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        if body["response_format"]["json_schema"]["name"] != "census_response" {
            return streaming("ordinary response", "stop");
        }
        let material = extract_data(text);
        let output = if text.contains("Hunt independently") {
            serde_json::json!({"gaps":[{"localId":"one","omission":"No backup process","consequence":"Data may be lost"}]})
        } else if text.contains("Merge the independent findings") {
            serde_json::json!({"ledger":[{"id":"gap","omission":"No backup process","consequence":"Data may be lost","lenses":["failure modes"],"sourceFindIds":material["sourceIds"]}]})
        } else if text.contains("Independently rate") {
            let covered = material["plan"].as_str().unwrap().contains("back up daily");
            let additions = if material["plan"].as_str().unwrap().contains("ADDITION_TEST") {
                vec![
                    serde_json::json!({"localId":"extra","omission":"No sunset process","consequence":"Unbounded operating costs","lens":"the day after success"}),
                ]
            } else {
                vec![]
            };
            serde_json::json!({"ratings":material["ledger"].as_array().unwrap().iter().map(|g|serde_json::json!({"gapId":g["id"],"rating":if covered{"covered"}else{"real"},"reason":"Evidence","citation":if covered{serde_json::json!({"location":"plan","quote":"back up daily"})}else{serde_json::Value::Null}})).collect::<Vec<_>>(),"additions":additions})
        } else if text.contains("Finalize the ledger") {
            let outcomes = material["outcomes"].as_array().unwrap();
            let additions = if material["additionIds"].as_array().unwrap().is_empty() {
                vec![]
            } else {
                vec![
                    serde_json::json!({"id":"addition","omission":"No sunset process","consequence":"Unbounded operating costs","sourceAdditionIds":material["additionIds"]}),
                ]
            };
            serde_json::json!({"confirmed":outcomes.iter().filter(|g|matches!(g["disposition"].as_str(),Some("confirmed"|"unresolved"))).map(|g|serde_json::json!({"gapId":g["gap"]["id"],"priority":"Prevent permanent loss"})).collect::<Vec<_>>(),"covered":outcomes.iter().filter(|g|g["disposition"]=="covered").map(|g|g["gap"]["id"].clone()).collect::<Vec<_>>(),"trivial":outcomes.iter().filter(|g|g["disposition"]=="trivial").map(|g|g["gap"]["id"].clone()).collect::<Vec<_>>(),"additions":additions})
        } else {
            return streaming("ordinary response", "stop");
        };
        if text.contains("FENCED_REPLIES") {
            // Live: Opus 5.5 without response_format wrapped its JSON in a ```json fence.
            return streaming(&format!("```json\n{output}\n```"), "stop");
        }
        streaming(&output.to_string(), "stop")
    }
}
fn extract_data(text: &str) -> serde_json::Value {
    for (i, c) in text.char_indices() {
        if c == '{' {
            let mut stream =
                serde_json::Deserializer::from_str(&text[i..]).into_iter::<serde_json::Value>();
            if let Some(Ok(v)) = stream.next()
                && v.get("plan").is_some()
            {
                return v;
            }
        }
    }
    panic!("No mode data in prompt: {text}")
}
#[tokio::test]
async fn complete_pass_wait_continue_restart_and_clear() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(&f.config, "@all $census Build a database service."))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("census.report") == 1).await;
    let (contest, version): (String, u64) = f
        .db()
        .query_row(
            "SELECT contest_id,state_version FROM contests WHERE active=1",
            [],
            |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)),
        )
        .unwrap();
    let count = f.fake.captured_bodies().await.len();
    assert_eq!(count, 14);
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='census.report'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let report: CensusReport = serde_json::from_str(&raw).unwrap();
    assert_eq!(report.f1, 0);
    assert_eq!(report.gaps[0].finders.len(), 6);
    assert_eq!(report.estimate_low, Some(0.0));
    assert_eq!(
        report.headline(),
        "Found 1; estimated 0.0 to 0.0 still unfound."
    );
    assert!(!report.quiet());
    report.validate().unwrap();
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 14);
    let result = room
        .submit(Request::CensusContinue {
            request_id: EventId::new(),
            contest_id: contest.parse().unwrap(),
            expected_state_version: version,
            plan_event_id: None,
            replacement_text: None,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("census.report") == 2).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='census.report' ORDER BY seq DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let report: CensusReport = serde_json::from_str(&raw).unwrap();
    assert_eq!(report.discovery[1].new_confirmed, 0);
    let bodies = f.fake.captured_bodies().await;
    for body in bodies {
        let text = body["messages"].to_string();
        if text.contains("Independently rate") {
            let material = extract_data(body["messages"][1]["content"].as_str().unwrap());
            let data = material.to_string();
            assert!(!data.contains("sourceFindIds"));
            assert!(!data.contains("lenses"));
            assert!(!data.contains("finders"));
            for i in 0..6 {
                assert!(!data.contains(&format!("member{i}")));
            }
        }
    }
    assert!(matches!(
        room.submit(Request::Clear {
            request_id: EventId::new()
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    let count: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM census_passes", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    room.shutdown().await.unwrap();
}
#[derive(Clone)]
struct JudgeFault {
    remaining: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl Respond for JudgeFault {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        use std::sync::atomic::Ordering;
        if self
            .remaining
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            streaming("{\"unseen\":0}", "stop")
        } else {
            Answers.respond(r)
        }
    }
}
impl Fixture {
    fn status(&self) -> String {
        self.db().query_row("SELECT json_extract(state_json,'$.status') FROM contests ORDER BY rowid DESC LIMIT 1",[],|r|r.get(0)).unwrap()
    }
    fn report(&self) -> CensusReport {
        let raw: String = self
            .db()
            .query_row(
                "SELECT payload FROM events WHERE kind='census.report' ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        serde_json::from_str(&raw).unwrap()
    }
    async fn judge_fault(&self, count: usize) {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .and(wiremock::matchers::body_partial_json(
                serde_json::json!({"model":"fixture/judge"}),
            ))
            .respond_with(JudgeFault {
                remaining: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(count)),
            })
            .with_priority(1)
            .mount(&self.fake.server)
            .await;
    }
}
#[tokio::test]
async fn skipped_member_and_judge_repair_preserve_missing_evidence() {
    let f = Fixture::new().await;
    f.judge_fault(1).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"model":"fixture/member0"}),
        ))
        .respond_with(
            ResponseTemplate::new(500)
                .set_body_json(serde_json::json!({"error":{"message":"upstream exploded"}})),
        )
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(&f.config, "@all $census Build a database service."))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("census.report") == 1).await;
    let report = f.report();
    assert_eq!(report.missing.len(), 2);
    assert_eq!(report.gaps[0].finders.len(), 5);
    assert_eq!(report.gaps[0].votes, 5);
    assert_eq!(report.gaps[0].disposition, CensusDisposition::Unresolved);
    assert!(!report.quiet());
    let repairs: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM judge_repairs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(repairs, 1);
    assert_provider_failure(&f.db(), 500, Some("upstream exploded"));
    assert_eq!(f.fake.captured_bodies().await.len(), 17);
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
        assert!(
            saved["reservations"].as_array().unwrap().is_empty(),
            "terminal releases unused capacity and settled physical holds"
        );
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

#[tokio::test]
async fn judge_exhaustion_and_daily_refusal() {
    let f = Fixture::new().await;
    // Paid failover can now reach the member roster after the judge exhausts
    // its repair. Make every eligible replacement fail the same merge contract.
    #[derive(Clone)]
    struct ExhaustAllJudges {
        trace: SendTrace,
    }
    impl Respond for ExhaustAllJudges {
        fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
            let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
            let response = if body["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("Merge the independent findings")
            {
                streaming("{\"unseen\":0}", "stop")
            } else {
                Answers.respond(request)
            };
            self.trace.record(request, &response);
            response
        }
    }
    let trace = SendTrace::new(&f.config);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ExhaustAllJudges {
            trace: trace.clone(),
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@all $census Build a database service."))
        .await;
    f.wait(|| f.status() == "FAILED").await;
    trace.emit("census judge exhaustion");
    trace.emit_terminal_and_check("census judge exhaustion");
    f.assert_ledger();
    let bodies = f.fake.captured_bodies().await;
    let merge_calls = bodies
        .iter()
        .filter(|body| {
            body["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("Merge the independent findings")
        })
        .collect::<Vec<_>>();
    // Each rejected merge is committed before the next physical send. The
    // unchanged accepted plan can fund two attempts on each of seven models.
    // SendTrace checks the prior private response and frozen capacity at every
    // send and exact settled money/unused release before these literal counts.
    assert_eq!(bodies.len(), 20);
    assert_eq!(merge_calls.len(), 14);
    let mut per_model = std::collections::BTreeMap::new();
    for body in merge_calls {
        *per_model
            .entry(body["model"].as_str().unwrap())
            .or_insert(0) += 1;
    }
    assert_eq!(per_model.len(), 7);
    assert_eq!(per_model[f.config.judge.model.as_str()], 2);
    assert!(per_model.values().all(|calls| *calls <= 2));
    let replacements: i64 = f.db().query_row("SELECT COUNT(*) FROM work WHERE kind='census.merge' AND json_type(scheduling_meta,'$.replacedBy') IS NOT NULL", [], |r| r.get(0)).unwrap();
    assert_eq!(replacements, 6);
    assert_eq!(f.count("census.report"), 0);
    room.shutdown().await.unwrap();
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 0.001;
    f.config.ping.enabled = false;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(&f.config, "@all $census Build a database service."))
        .await;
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
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}
#[derive(Clone)]
struct SlowOnce(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Respond for SlowOnce {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        if !self.0.swap(true, std::sync::atomic::Ordering::SeqCst) {
            Answers.respond(r).set_delay(Duration::from_secs(5))
        } else {
            Answers.respond(r)
        }
    }
}
#[tokio::test]
async fn restart_mid_hunt_reuses_accepted_outputs_and_stop_fences_work() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"model":"fixture/member0"}),
        ))
        .respond_with(SlowOnce(std::sync::Arc::new(
            std::sync::atomic::AtomicBool::new(false),
        )))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@all $census Build a database service."))
        .await;
    f.wait(|| {
        let n: i64 = f
            .db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE kind='census.hunt' AND status='completed'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        n == 5
    })
    .await;
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let epoch: i64 = f
        .db()
        .query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))
        .unwrap();
    let own: String = f
        .db()
        .query_row(
            "SELECT work_id FROM work WHERE kind='census.hunt' AND target='member0'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let peer: String = f
        .db()
        .query_row(
            "SELECT work_id FROM work WHERE kind='census.hunt' AND target='member1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let readers = squad_store::readers::ScopedReaders::new(
        store.clone(),
        ExecutorKey::Member(nick("member0")),
        epoch as u64,
    );
    let values = readers
        .prompt_values_for_work(own.parse().unwrap())
        .await
        .unwrap();
    let projection: serde_json::Value = serde_json::from_str(&values["mode_data_json"]).unwrap();
    assert_eq!(projection.as_object().unwrap().len(), 3);
    assert!(!projection.to_string().contains("finds"));
    assert!(matches!(
        readers.prompt_values_for_work(peer.parse().unwrap()).await,
        Err(ReaderError::Forbidden)
    ));
    assert!(matches!(
        readers.for_work(peer.parse().unwrap()).await,
        Err(ReaderError::Forbidden)
    ));
    assert!(matches!(readers.get(WorkId::new()).await, Ok(None)));
    for h in readers.for_work(own.parse().unwrap()).await.unwrap() {
        assert!(matches!(h.meta, HistoryMetadata::Anonymous { .. }));
        assert_eq!(h.name.as_deref(), Some("squad"));
    }
    drop(store);
    room.shutdown().await.unwrap();
    let calls_before = f.fake.captured_bodies().await;
    let saved = census_saved_inputs_and_outputs(&f.db());
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| census_unknown(&f.db(), &own)).await;
    assert_eq!(
        f.count("census.report"),
        0,
        "a lost hunt cannot silently buy the rest of the census"
    );
    assert_eq!(saved, census_saved_inputs_and_outputs(&f.db()));
    assert_census_unknown_hold(&f.db(), &own, 1);
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(
        bodies, calls_before,
        "reopen cannot send another provider call"
    );
    assert_eq!(
        bodies
            .iter()
            .filter(|body| body["model"] == "fixture/member0"
                && body["messages"][1]["content"]
                    .as_str()
                    .unwrap()
                    .contains("Hunt independently"))
            .count(),
        1
    );
    for i in 1..6 {
        assert_eq!(
            bodies
                .iter()
                .filter(|b| b["model"] == format!("fixture/member{i}")
                    && b["messages"][1]["content"]
                        .as_str()
                        .unwrap()
                        .contains("Hunt independently"))
                .count(),
            1
        );
    }
    let accepted_hunts = census_accepted_hunt_projections(&f.db());
    assert_eq!(accepted_hunts.len(), 5);
    assert_eq!(
        f.count("census.hunt"),
        0,
        "the paused barrier has not yet published peer hunt projections"
    );
    let stop = Request::Stop {
        request_id: EventId::new(),
        target: None,
    };
    let result = room.submit(stop.clone()).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    assert_eq!(f.status(), "STOPPED");
    let contest: String = f
        .db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='census'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let export = room
        .export(ExportScope::Census, Some(contest.parse().unwrap()))
        .await
        .unwrap();
    assert!(
        export.contains("No backup process"),
        "accepted peer evidence stays readable"
    );
    assert_census_unknown_hold(&f.db(), &own, 1);
    assert_eq!(
        f.count("census.hunt"),
        5,
        "publish exactly five accepted peers, never the unknown hunt"
    );
    assert_census_stop_projects_only_accepted_hunts(&f.db(), &saved, &accepted_hunts);
    let replay = room.submit(stop).await;
    assert!(
        matches!(replay, RequestResult::Accepted { .. }),
        "{replay:?}"
    );
    assert_eq!(
        f.count("census.hunt"),
        5,
        "duplicate Stop receipt must not duplicate projections"
    );
    assert_census_stop_projects_only_accepted_hunts(&f.db(), &saved, &accepted_hunts);
    assert_eq!(
        f.fake.captured_bodies().await,
        calls_before,
        "publishing accepted hunts cannot buy a call"
    );
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0,
        "explicit Stop fences pending work without forgiving the unknown call"
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(f.status(), "STOPPED");
    assert_eq!(
        f.count("census.hunt"),
        5,
        "reopen retains each accepted projection once"
    );
    assert_census_stop_projects_only_accepted_hunts(&f.db(), &saved, &accepted_hunts);
    assert_eq!(
        f.fake.captured_bodies().await,
        calls_before,
        "reopening a stopped partial Census cannot buy a call"
    );
    assert_census_unknown_hold(&f.db(), &own, 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn revised_plan_preflight_idempotency_and_persisted_variable_precedence() {
    let mut f = Fixture::new().await;
    f.config.defaults.census_passes = 2;
    let room = f.open(OpenMode::Interactive).await;
    let first = request(&f.config, "@all $census Build a database service.");
    let accepted = room.submit(first.clone()).await;
    let duplicate = room.submit(first).await;
    assert_eq!(accepted, duplicate);
    f.wait(|| f.count("census.report") == 1).await;
    let (contest, version): (String, i64) = f
        .db()
        .query_row(
            "SELECT contest_id,state_version FROM contests WHERE active=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let continuation = Request::CensusContinue {
        request_id: EventId::new(),
        contest_id: contest.parse().unwrap(),
        expected_state_version: version as u64,
        plan_event_id: None,
        replacement_text: Some(
            Text::new(
                "Build a database service with replication, monitoring, and tested daily backups.",
            )
            .unwrap(),
        ),
    };
    let result = room.submit(continuation.clone()).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    assert_eq!(result, room.submit(continuation).await);
    f.wait(|| f.count("census.report") == 2).await;
    assert_eq!(f.count("contest.preflight"), 2);
    assert_eq!(f.report().plan_version, 2);
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='census.report' ORDER BY seq LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        serde_json::from_str::<CensusReport>(&raw)
            .unwrap()
            .plan_version,
        1
    );
    let state = room.state().await;
    assert!(state.pending_preflights.is_empty());
    assert!(matches!(
        room.submit(Request::SetVars {
            request_id: EventId::new(),
            updates: vec![VariableUpdate {
                name: VariableName::CensusPasses,
                value: 3
            }]
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    room.shutdown().await.unwrap();
    f.config.defaults.census_passes = 5;
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(room.state().await.vars.census_passes, 3);
    room.submit(Request::Clear {
        request_id: EventId::new(),
    })
    .await;
    assert_eq!(room.state().await.vars.census_passes, 5);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn stop_during_hunt_cancels_all_outstanding_slots() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"model":"fixture/member0"}),
        ))
        .respond_with(SlowOnce(std::sync::Arc::new(
            std::sync::atomic::AtomicBool::new(false),
        )))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@all $census Build a database service."))
        .await;
    f.wait(|| {
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE kind='census.hunt' AND status='completed'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
            == 5
    })
    .await;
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
    assert_eq!(f.status(), "STOPPED");
    assert_eq!(f.count("census.report"), 0);
    let pending: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(pending, 0);
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(f.status(), "STOPPED");
    assert_eq!(f.count("census.report"), 0);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn latest_member_and_quoted_plans_use_all_room_members() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@member0 Propose a service."))
        .await;
    f.wait(|| f.count("message.final") == 1).await;
    let event = room
        .page_events(None, 500)
        .await
        .unwrap()
        .into_iter()
        .find(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
        .unwrap();
    let EnvelopePayload::MessageFinal(reply) = &event.content else {
        unreachable!()
    };
    let mut ctx = parser::ParseContext {
        roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    ctx.records.push(RecordSummary {
        event_id: event.base.id,
        message_id: Some(reply.completed.generation.message_id),
        seq: event.commit.seq,
        kind: Text::new("message.final").unwrap(),
        author: event.base.sender.clone(),
        recipients: event.base.recipients.clone(),
        content: reply.content.clone(),
        in_reply_to_message_id: Some(reply.in_reply_to_message_id),
        contest_id: None,
        case_id: None,
        plan_event_id: None,
        grid_event_id: None,
        cell_ids: vec![],
        state_version: None,
        superseded: false,
        eligible: true,
    });
    for (index, command) in ["@member0 $census", "@all $census"].into_iter().enumerate() {
        let meta = if index == 0 {
            parser::SubmissionMeta::default()
        } else {
            parser::SubmissionMeta {
                quote: vec![event.base.id],
                reply_to: vec![],
            }
        };
        let parsed = parse(command, &meta, &ctx).unwrap();
        let result = room
            .submit(Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap())
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        f.wait(|| f.count("census.report") == index as i64 + 1)
            .await;
        let raw: String = f
            .db()
            .query_row(
                "SELECT payload FROM events WHERE kind='census.setup' ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let setup: CensusSetup = serde_json::from_str(&raw).unwrap();
        assert_eq!(setup.participants.len(), 6);
        assert_eq!(setup.plan.text.as_str(), reply.content);
        assert_eq!(setup.plan.source_event_ids, vec![event.base.id]);
        if index == 1 {
            let (contest, version): (String, i64) = f
                .db()
                .query_row(
                    "SELECT contest_id,state_version FROM contests WHERE active=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            let result = room
                .submit(Request::CensusContinue {
                    request_id: EventId::new(),
                    contest_id: contest.parse().unwrap(),
                    expected_state_version: version as u64,
                    plan_event_id: Some(event.base.id),
                    replacement_text: None,
                })
                .await;
            assert!(
                matches!(result, RequestResult::Accepted { .. }),
                "{result:?}"
            );
            f.wait(|| f.count("census.report") == 3).await;
            assert_eq!(f.report().plan_version, 2);
        }
        room.submit(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    }
    assert_eq!(f.fake.captured_bodies().await.len(), 43);
    let report_event = room
        .page_events(None, 500)
        .await
        .unwrap()
        .into_iter()
        .rev()
        .find(|e| matches!(e.content, EnvelopePayload::CensusReport(_)))
        .unwrap();
    let automatic:i64=f.db().query_row("SELECT COUNT(*) FROM history WHERE context_id='member0' AND content LIKE '%CENSUS · pass%'",[],|r|r.get(0)).unwrap();
    assert_eq!(automatic, 0);
    ctx.records.push(RecordSummary {
        event_id: report_event.base.id,
        message_id: None,
        seq: report_event.commit.seq,
        kind: Text::new("census.report").unwrap(),
        author: Actor::System,
        recipients: vec![Recipient::Me],
        content: "Census report".into(),
        in_reply_to_message_id: None,
        contest_id: None,
        case_id: None,
        plan_event_id: None,
        grid_event_id: None,
        cell_ids: vec![],
        state_version: None,
        superseded: false,
        eligible: true,
    });
    let meta = parser::SubmissionMeta {
        quote: vec![report_event.base.id],
        reply_to: vec![],
    };
    let parsed = parse("@member0 Inspect this report.", &meta, &ctx).unwrap();
    let result = room
        .submit(Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap())
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("message.final") == 2).await;
    let quoted:i64=f.db().query_row("SELECT COUNT(*) FROM history WHERE context_id='member0' AND content LIKE '%CENSUS · pass%'",[],|r|r.get(0)).unwrap();
    assert_eq!(quoted, 1);

    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn additions_never_inflate_initial_finders_and_covered_majority_keeps_citations() {
    for plan in [
        "ADDITION_TEST Build a database.",
        "Build a database and back up daily.",
    ] {
        let f = Fixture::new().await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(request(&f.config, &format!("@all $census {plan}")))
            .await;
        f.wait(|| f.count("census.report") == 1).await;
        let report = f.report();
        report.validate().unwrap();
        assert_eq!(report.gaps[0].finders.len(), 6);
        if plan.contains("ADDITION_TEST") {
            assert_eq!(report.additions.len(), 1);
            assert_eq!(report.additions[0].source_addition_ids.len(), 6);
            assert_eq!(report.discovery[0].new_confirmed, 2);
        } else {
            assert_eq!(report.gaps[0].disposition, CensusDisposition::Covered);
            assert_eq!(report.gaps[0].citations.len(), 6);
            assert!(report.input_gap_ids.is_empty());
            assert_eq!(report.unseen, 0.0);
            assert!(!report.quiet());
        }
        let finders: i64 = f
            .db()
            .query_row("SELECT COUNT(*) FROM census_finders", [], |r| r.get(0))
            .unwrap();
        assert_eq!(finders, 6);
        room.shutdown().await.unwrap();
    }
}
#[derive(Clone)]
struct DelayStep {
    needle: &'static str,
    seen: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Respond for DelayStep {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let matches = body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains(self.needle)
            && (body["model"] == "fixture/judge" || body["model"] == "fixture/member0");
        let response = Answers.respond(r);
        if matches && !self.seen.swap(true, std::sync::atomic::Ordering::SeqCst) {
            response.set_delay(Duration::from_secs(5))
        } else {
            response
        }
    }
}
#[tokio::test]
async fn restart_and_stop_each_later_step_preserve_committed_inputs_and_fences() {
    for needle in [
        "Merge the independent findings",
        "Independently rate",
        "Finalize the ledger",
    ] {
        for restart in [true, false] {
            let f = Fixture::new().await;
            let seen = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            Mock::given(method("POST"))
                .and(path("/api/v1/chat/completions"))
                .respond_with(DelayStep {
                    needle,
                    seen: seen.clone(),
                })
                .with_priority(1)
                .mount(&f.fake.server)
                .await;
            let room = f.open(OpenMode::Interactive).await;
            room.submit(request(
                &f.config,
                "@all $census Build for MEMBER0 and PERSONA_0 using fixture/member0.",
            ))
            .await;
            f.wait(|| seen.load(std::sync::atomic::Ordering::SeqCst) && (needle!="Independently rate" || f.db().query_row("SELECT COUNT(*) FROM work WHERE kind='census.rate' AND status='completed'",[],|r|r.get::<_,i64>(0)).unwrap()==5)).await;
            if restart {
                room.shutdown().await.unwrap();
                let before_reopen = f.fake.captured_bodies().await;
                let saved_before_reopen = census_saved_inputs_and_outputs(&f.db());
                let changed = f._dir.path().join("changed-prompts");
                std::fs::create_dir_all(&changed).unwrap();
                let (file, original) = match needle {
                    "Merge the independent findings" => (
                        "census.merge.md",
                        include_str!("../prompts/census.merge.md"),
                    ),
                    "Independently rate" => {
                        ("census.rate.md", include_str!("../prompts/census.rate.md"))
                    }
                    _ => (
                        "census.final.md",
                        include_str!("../prompts/census.final.md"),
                    ),
                };
                std::fs::write(
                    changed.join(file),
                    format!("CHANGED_PROMPT_CANARY\n{original}"),
                )
                .unwrap();
                let mut changed_config = f.config.clone();
                changed_config.prompts.directory = Some(changed);
                let room = RoomHandle::open_with_client(
                    changed_config,
                    "main",
                    OpenMode::Interactive,
                    OpenRouterClient::new(&f.fake.base_url(), "fake-key").unwrap(),
                )
                .await
                .unwrap();

                let unknown:String=f.db().query_row("SELECT work_id FROM work WHERE status='failed' AND json_extract(error_json,'$.recovery.details.resultUnknown')=1 ORDER BY rowid DESC LIMIT 1",[],|row|row.get(0)).unwrap();
                let before = before_reopen;
                let saved = saved_before_reopen;
                f.wait(|| census_unknown(&f.db(), &unknown)).await;
                assert_eq!(
                    f.count("census.report"),
                    0,
                    "{needle}: no fresh stage after a lost accepted request"
                );
                let bodies = f.fake.captured_bodies().await;
                assert_eq!(bodies, before, "{needle}: reopen must not resubmit");
                assert_eq!(saved, census_saved_inputs_and_outputs(&f.db()));
                assert_census_unknown_hold(&f.db(), &unknown, 1);
                assert!(
                    bodies
                        .iter()
                        .all(|b| !b["messages"].to_string().contains("CHANGED_PROMPT_CANARY"))
                );
                let target = if needle == "Independently rate" {
                    "fixture/member0"
                } else {
                    "fixture/judge"
                };
                assert_eq!(
                    bodies
                        .iter()
                        .filter(|body| body["model"] == target
                            && body["messages"][1]["content"]
                                .as_str()
                                .unwrap()
                                .contains(needle))
                        .count(),
                    1
                );
                for body in &bodies {
                    let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
                    let plan = data["plan"].as_str().unwrap();
                    assert!(!plan.contains("MEMBER0"));
                    assert!(!plan.contains("PERSONA_0"));
                    assert!(!plan.contains("fixture/member0"));
                }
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
                assert_eq!(f.status(), "STOPPED");
                assert_census_unknown_hold(&f.db(), &unknown, 1);
                assert_eq!(saved, census_saved_inputs_and_outputs(&f.db()));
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
                f.assert_ledger();
                room.shutdown().await.unwrap();
            } else {
                room.submit(Request::Stop {
                    request_id: EventId::new(),
                    target: None,
                })
                .await;
                assert_eq!(f.status(), "STOPPED");
                assert_eq!(f.count("census.report"), 0);
                let mut q = f.db();
                let tx = q.transaction().unwrap();
                let (work,attempt,fence,epoch):(String,i64,i64,i64)=tx.query_row("SELECT work_id,attempt,lease_fence,epoch FROM work WHERE status='cancelled' ORDER BY rowid DESC LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
                let work: WorkId = work.parse().unwrap();
                let (template, _) = squad_store::work::template(&tx, work).unwrap().unwrap();
                let owner = squad_store::work::owner(&template).unwrap();
                assert!(
                    squad_store::work::check_fence(
                        &tx,
                        work,
                        &owner,
                        attempt as u32,
                        fence.saturating_sub(1) as u64,
                        epoch as u64,
                        chrono::Utc::now()
                    )
                    .is_err()
                );
                tx.commit().unwrap();
                room.shutdown().await.unwrap();
            }
        }
    }
}
#[derive(Clone)]
struct WordyOnce {
    judge: bool,
    seen: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Respond for WordyOnce {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        let selected = if self.judge {
            user.contains("Merge the independent findings")
        } else {
            user.contains("Hunt independently")
        };
        if selected && !self.seen.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let omission = "word ".repeat(1000);
            let output = if self.judge {
                let data = extract_data(user);
                serde_json::json!({"ledger":[{"id":"g1","omission":omission,"consequence":"Loss","lenses":["failure modes"],"sourceFindIds":data["sourceIds"]}]})
            } else {
                serde_json::json!({"gaps":[{"localId":"one","omission":omission,"consequence":"Loss"}]})
            };
            return streaming(&output.to_string(), "stop");
        }
        Answers.respond(r)
    }
}
#[tokio::test]
async fn prose_budget_failures_use_member_plain_retry_and_one_private_judge_repair() {
    for judge in [false, true] {
        let mut f = Fixture::new().await;
        f.config.prompts.limits.room_words = 40;
        f.config.prompts.limits.plan_words = 80;
        let model = if judge {
            "fixture/judge"
        } else {
            "fixture/member0"
        };
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .and(wiremock::matchers::body_partial_json(
                serde_json::json!({"model":model}),
            ))
            .respond_with(WordyOnce {
                judge,
                seen: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            })
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(request(&f.config, "@all $census Build a database service."))
            .await;
        f.wait(|| f.count("census.report") == 1).await;
        assert!(f.report().missing.is_empty());
        assert_eq!(f.fake.captured_bodies().await.len(), 15);
        let repairs: i64 = f
            .db()
            .query_row("SELECT COUNT(*) FROM judge_repairs", [], |r| r.get(0))
            .unwrap();
        assert_eq!(repairs, i64::from(judge));
        room.shutdown().await.unwrap();
    }
}

/// Live regression (2026-11-25): a rater whose rating misses ledger entries fails
/// twice while a slower rater is still running. The engine settles the failed
/// member, returns early, and used to meet the settled assignment on its next
/// pass ("Assignment already settled"), which failed the whole census.
#[derive(Clone)]
struct RatingTrouble;
impl Respond for RatingTrouble {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap_or_default();
        if !text.contains("Independently rate") {
            return Answers.respond(r);
        }
        match body["model"].as_str().unwrap() {
            "fixture/member0" => streaming(r#"{"ratings":[],"additions":[]}"#, "stop"),
            _ => Answers.respond(r).set_delay(Duration::from_millis(1500)),
        }
    }
}
#[tokio::test]
async fn failed_rater_beside_a_slow_rater_does_not_fail_the_census() {
    let f = Fixture::new().await;
    for model in ["fixture/member0", "fixture/member1"] {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .and(wiremock::matchers::body_partial_json(
                serde_json::json!({"model":model}),
            ))
            .respond_with(RatingTrouble)
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
    }
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@all $census Build a database service."))
        .await;
    f.wait(|| f.count("census.report") == 1).await;
    let report = f.report();
    assert!(
        report.missing.iter().any(|m| m.member == nick("member0")),
        "{:?}",
        report.missing
    );
    room.shutdown().await.unwrap();
}

fn assert_provider_failure(db: &rusqlite::Connection, status: i64, message: Option<&str>) {
    let rows: Vec<String> = db
        .prepare("SELECT error_json FROM work WHERE json_extract(error_json,'$.providerStatus')=?")
        .unwrap()
        .query_map([status], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(
        !rows.is_empty(),
        "no work row carries providerStatus {status}"
    );
    for raw in &rows {
        assert!(
            !raw.contains("Bearer") && !raw.contains("fake-key"),
            "{raw}"
        );
        if let Some(message) = message {
            assert!(raw.contains(message), "{raw}");
        }
    }
}

#[tokio::test]
async fn replies_wrapped_in_one_markdown_fence_complete_a_census() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@all $census Build a database service. FENCED_REPLIES",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("census.report") == 1).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 14);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn explicitly_free_census_completes_at_zero_and_exhausted_paid_caps() {
    for spent in [0, 1_000_000] {
        let mut f = Fixture::new().await;
        f.config.budget.daily_max_usd = 0.;
        f.config.ping.enabled = false;
        let models = f
            .config
            .agents
            .iter()
            .map(|a| &a.model)
            .chain(std::iter::once(&f.config.judge.model))
            .map(|id| {
                serde_json::json!({"id":id,"context_length":1000000,
                "top_provider":{"max_completion_tokens":65536},
                "supported_parameters":["reasoning","response_format","structured_outputs"],
                "pricing":{"prompt":"0","completion":"0"}})
            })
            .collect::<Vec<_>>();
        Mock::given(method("GET"))
            .and(path("/api/v1/models"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":models})),
            )
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let room = f.open(OpenMode::Interactive).await;
        if spent > 0 {
            f.db().execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?, ?,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=excluded.spent_micros",
                rusqlite::params![chrono::Local::now().format("%Y-%m-%d").to_string(),spent]).unwrap();
        }
        let result = room
            .submit(request(&f.config, "@all $census Build a database service."))
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        // This fixture's ledger assertion accounts for attempt charges, so wait
        // directly when the daily row includes previously paid work.
        squad_test_support::timeout(Duration::from_secs(15), "free census report", async {
            while f.count("census.report") == 0 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(f.report().gaps.len(), 1);
        room.shutdown().await.unwrap();
    }
}

/// Allowed Stop additions are exact typed projections of these accepted rows,
/// never edits to frozen inputs, maps or already committed public evidence.
fn census_accepted_hunt_projections(
    db: &rusqlite::Connection,
) -> BTreeMap<WorkId, (i64, String, CensusHunt)> {
    let state: CensusState = serde_json::from_str(
        &db.query_row(
            "SELECT state_json FROM contests WHERE kind='census'",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap(),
    )
    .unwrap();
    let mut query=db.prepare("SELECT w.work_id,w.target,w.completed_event_seq,e.payload,i.values_json FROM work w JOIN events e ON e.seq=w.completed_event_seq JOIN census_work_inputs i USING(work_id) WHERE w.kind='census.hunt' AND w.status='completed' AND w.contest_id=? AND w.step_id=? AND (CASE WHEN json_valid(w.scheduling_meta) THEN json_type(w.scheduling_meta,'$.replacedBy') IS NULL ELSE 0 END) ORDER BY w.work_id").unwrap();
    query
        .query_map(
            rusqlite::params![
                state.contest_id.to_string(),
                state.step_id.unwrap().to_string()
            ],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            },
        )
        .unwrap()
        .map(|row| {
            let (work, member, seq, raw, values) = row.unwrap();
            let artifact: ContestArtifact = serde_json::from_str(&raw).unwrap();
            let values: BTreeMap<String, String> = serde_json::from_str(&values).unwrap();
            let input: serde_json::Value = serde_json::from_str(&values["mode_data_json"]).unwrap();
            let work_id = work.parse().unwrap();
            let hunt = CensusHunt {
                contest_id: state.contest_id,
                pass: state.pass,
                plan_version: state.plan_version,
                work_id,
                member: member.parse().unwrap(),
                lens: Text::new(input["lens"].as_str().unwrap()).unwrap(),
                output: serde_json::from_value(artifact.data).unwrap(),
            };
            (work_id, (seq, raw, hunt))
        })
        .collect()
}
fn assert_census_stop_projects_only_accepted_hunts(
    db: &rusqlite::Connection,
    original: &[(String, String)],
    expected: &BTreeMap<WorkId, (i64, String, CensusHunt)>,
) {
    let original = original.iter().cloned().collect::<BTreeMap<_, _>>();
    let current = census_saved_inputs_and_outputs(db)
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    for (key, value) in &original {
        assert_eq!(
            current.get(key),
            Some(value),
            "Stop changed original frozen input or public event {key}"
        );
    }
    let added = current
        .iter()
        .filter(|(key, _)| !original.contains_key(*key))
        .collect::<Vec<_>>();
    assert_eq!(
        added.len(),
        expected.len(),
        "only the exact accepted hunt projections may be added"
    );
    let mut projected = std::collections::BTreeSet::new();
    for (key, raw) in added {
        let seq = key
            .strip_prefix("event:")
            .expect("a new map/input is not an allowed Stop projection")
            .parse::<i64>()
            .unwrap();
        assert_eq!(
            db.query_row("SELECT kind FROM events WHERE seq=?", [seq], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "census.hunt"
        );
        let hunt: CensusHunt = serde_json::from_str(raw).unwrap();
        assert!(
            projected.insert(hunt.work_id),
            "duplicate public hunt for a work id"
        );
        let (source_seq, source_raw, accepted) = expected
            .get(&hunt.work_id)
            .expect("Stop exposed an unaccepted or retired hunt");
        assert_eq!(
            &hunt, accepted,
            "typed projection must retain exact accepted output and original input identity"
        );
        assert_eq!(
            db.query_row(
                "SELECT payload FROM events WHERE seq=?",
                [source_seq],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            *source_raw,
            "accepted raw artifact must stay byte-exact"
        );
    }
    assert_eq!(projected, expected.keys().copied().collect());
}

fn census_saved_inputs_and_outputs(db: &rusqlite::Connection) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for sql in [
        "SELECT 'input:'||work_id,values_json FROM census_work_inputs ORDER BY work_id",
        "SELECT 'map:'||scope_key,map_json FROM contest_private_maps WHERE scope_key='census.prompts' ORDER BY scope_key",
        "SELECT 'event:'||seq,payload FROM events WHERE kind LIKE 'census.%' AND kind NOT IN ('census.state') ORDER BY seq",
    ] {
        rows.extend(
            db.prepare(sql)
                .unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap(),
        );
    }
    rows
}
fn census_unknown(db: &rusqlite::Connection, id: &str) -> bool {
    db.query_row("SELECT status='failed' AND json_extract(error_json,'$.recovery.details.resultUnknown')=1 FROM work WHERE work_id=?",[id],|row|row.get(0)).unwrap()
}
fn assert_census_unknown_hold(db: &rusqlite::Connection, id: &str, attempt: i64) {
    let (status, ordinal, error): (String, i64, String) = db
        .query_row(
            "SELECT status,attempt,error_json FROM work WHERE work_id=?",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(status, "failed");
    assert_eq!(ordinal, attempt);
    let error: ErrorPayload = serde_json::from_str(&error).unwrap();
    assert_eq!(
        error.code,
        ErrorCode::WORK_CANCELLED,
        "shutdown cause remains visible beside the unknown result"
    );
    let recovery = error
        .recovery
        .expect("unknown result has labelled recovery");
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
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM attempts WHERE work_id=?",
            [id],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        attempt
    );
    assert!(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND unresolved=1",[id],|row|row.get::<_,i64>(0)).unwrap()>0,"started unknown call keeps its possible charge");
}
