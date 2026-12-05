#[path = "support/committed_progress.rs"]
mod committed_progress;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
#[path = "support/ledger.rs"]
mod ledger;
#[path = "support/unknown_exposure.rs"]
mod unknown_exposure;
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
    paused: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl Fixture {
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
        config.ping.enabled = false;
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 20.;
        config.budget.debate_confirm_usd = 0.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        let paused = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers {
                paused: paused.clone(),
                scenario,
                calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                executions: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            })
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
            paused,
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
    async fn admit(&self, room: &RoomHandle, named: bool) -> RequestResult {
        let prepared = self.admit_with_confirmation(room, named, false).await;
        self.confirm_tune_if_needed(room, prepared).await
    }

    async fn confirm_tune_if_needed(
        &self,
        room: &RoomHandle,
        prepared: RequestResult,
    ) -> RequestResult {
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(quote),
            ..
        } = prepared
        else {
            return prepared;
        };
        assert_eq!(quote.kind, ContestKind::Tune);
        assert!(quote.estimate.estimated_usd > self.config.budget.debate_confirm_usd);
        let work: i64 = self
            .db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE contest_id=?",
                [quote.contest_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        let posts = self.fake.captured_bodies().await;
        assert_eq!(work, 0);
        assert!(!posts.iter().any(|body| {
            body["messages"]
                .to_string()
                .contains("Build a blind test proposal")
        }));
        room.submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: quote.contest_id,
            plan_id: quote.plan_id,
        })
        .await
    }

    async fn admit_with_confirmation(
        &self,
        room: &RoomHandle,
        named: bool,
        preconfirmed: bool,
    ) -> RequestResult {
        let ctx = ParseContext {
            roster: self.config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        let meta = SubmissionMeta::default();
        let raw = format!(
            "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers{}",
            if named { "\n--\n@member0" } else { "" }
        );
        let parsed = parse(&raw, &meta, &ctx).unwrap();
        room.submit(
            squad_protocol::Request::from_parsed(EventId::new(), parsed, &meta, preconfirmed)
                .unwrap(),
        )
        .await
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
            "tune_workflows.rs::wait committed progress",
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scenario {
    Happy,
    Perfect,
    NoImprovement,
    HoldoutReject,
    LeakRepair,
    BadMember,
    Insufficient,
    FreezeFail,
    ScoreFail,
    ExecuteFail,
    HoldoutMissing,
    OneHoldoutMissing,
    OneBaselineMissing,
    Incomplete,
    EmptyGeneration,
    Slow,
    Pause(&'static str),
}
#[derive(Clone)]
struct Answers {
    paused: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    scenario: Scenario,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    executions: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
fn streaming(text: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).insert_header("content-type","text/event-stream").set_body_string(format!("data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",serde_json::json!({"id":"fixture-gen","model":"fixture/model","choices":[{"index":0,"delta":{"content":text}}]}),serde_json::json!({"id":"fixture-gen","choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":30,"completion_tokens":30,"total_tokens":60,"cost":0.0001}})))
}
fn input_from(body: &serde_json::Value) -> Option<serde_json::Value> {
    let user = body["messages"].as_array()?.last()?["content"].as_str()?;
    user.char_indices()
        .filter(|(_, c)| *c == '{')
        .find_map(|(i, _)| {
            serde_json::Deserializer::from_str(&user[i..])
                .into_iter::<serde_json::Value>()
                .next()
                .and_then(Result::ok)
                .filter(|v| v.get("step").is_some())
        })
}
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        use serde_json::json;
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let Some(input) = input_from(&body) else {
            if body["messages"].as_array().unwrap().len() == 2
                && body["messages"][0]["content"]
                    .as_str()
                    .unwrap_or("")
                    .starts_with("PROMPT")
            {
                let execution = self
                    .executions
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mutation = body["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("improved");
                if self.scenario == Scenario::ExecuteFail
                    || (self.scenario == Scenario::HoldoutMissing && execution >= 12)
                    || (self.scenario == Scenario::OneHoldoutMissing
                        && (12..14).contains(&execution))
                    || (self.scenario == Scenario::OneBaselineMissing && execution < 2)
                    || (self.scenario == Scenario::Incomplete && mutation)
                {
                    return ResponseTemplate::new(500)
                        .set_body_json(serde_json::json!({"usage":{"cost":0}}));
                }
                let improved = body["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("improved");
                let response = streaming(if improved {
                    "IMPROVED output"
                } else {
                    "BASELINE output"
                });
                return if matches!(self.scenario, Scenario::Pause("execute"))
                    || (self.scenario == Scenario::Pause("holdout_execute") && execution >= 12)
                {
                    self.paused
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    response.set_delay(Duration::from_millis(300))
                } else {
                    response
                };
            }
            let response = streaming("startup answer");
            return if self.scenario == Scenario::Pause("reply") {
                response.set_delay(Duration::from_secs(2))
            } else {
                response
            };
        };
        let stage = input["step"].as_str().unwrap();
        let answer = match stage {
            "cases" => {
                if self.scenario == Scenario::Insufficient
                    || (self.scenario == Scenario::BadMember && body["model"] == "fixture/member0")
                {
                    return streaming("{}");
                }
                json!({"cases":[{"localId":"a","kind":"typical","input":"SECRET_CASE one two three four five six seven","expect":["SECRET_EXPECT useful answer"],"mustNot":["SECRET_FORBIDDEN fabrication"]},{"localId":"b","kind":"edge","input":"SECRET_EDGE input","expect":["SECRET_EXPECT concise"],"mustNot":[]}],"criteria":[{"localId":"r","name":"Correctness","description":"SECRET_RUBRIC correct response to every requirement"},{"localId":"s","name":"Conciseness","description":"SECRET_RUBRIC avoid padding"}]})
            }
            "freeze" => {
                if self.scenario == Scenario::FreezeFail {
                    return streaming("{}");
                }
                let proposals = input["proposals"].as_array().unwrap();
                let selected: Vec<_> = proposals
                    .iter()
                    .take(3)
                    .flat_map(|p| {
                        [
                            format!("{}:a", p["label"].as_str().unwrap()),
                            format!("{}:b", p["label"].as_str().unwrap()),
                        ]
                    })
                    .collect();
                let dropped:Vec<_>=proposals.iter().skip(3).flat_map(|p|[json!({"caseRef":format!("{}:a",p["label"].as_str().unwrap()),"why":"duplicate"}),json!({"caseRef":format!("{}:b",p["label"].as_str().unwrap()),"why":"duplicate"})]).collect();
                json!({"cases":selected,"dropped":dropped,"rubric":[{"name":"Correctness","description":"SECRET_RUBRIC correct response to every requirement","sourceRefs":["P1:r"]},{"name":"Conciseness","description":"SECRET_RUBRIC avoid padding","sourceRefs":["P1:s"]}]})
            }
            "mutate" => {
                if self.scenario == Scenario::EmptyGeneration {
                    return streaming("{}");
                }
                json!({"prompt":"PROMPT improved and concise; handle uncertainty.","changes":[{"what":"Add precision","why":"Avoid incomplete answers","targets":[input["digest"]["cases"][0]["caseLabel"].clone()]}]})
            }
            "score" => {
                if self.scenario == Scenario::ScoreFail {
                    return streaming("{}");
                }
                let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let rows:Vec<_>=input["cases"].as_array().unwrap().iter().map(|c|{
                    let outputs:Vec<_>=c["outputs"].as_array().unwrap().iter().map(|o|{
                        let improved=o["output"].as_str().unwrap().contains("IMPROVED");let holdout=c["caseLabel"].as_str().unwrap().starts_with('H');
                        let score=if self.scenario==Scenario::Perfect || (improved&&self.scenario!=Scenario::NoImprovement&&!(holdout&&self.scenario==Scenario::HoldoutReject)){4}else{2};
                        json!({"label":o["label"],"scores":[{"criterion":"Correctness","score":score},{"criterion":"Conciseness","score":score}],"note":if self.scenario==Scenario::LeakRepair&&n==0{"SECRET_RUBRIC correct response to every requirement"}else{"Partially addresses requested behavior"}})
                    }).collect();json!({"caseLabel":c["caseLabel"],"outputs":outputs})
                }).collect();
                json!({"cases":rows})
            }
            _ => panic!("unknown stage {stage}"),
        };
        let response = streaming(&answer.to_string());
        if matches!(self.scenario,Scenario::Pause(p) if p==stage)
            || (self.scenario == Scenario::Pause("holdout_score")
                && stage == "score"
                && input["cases"][0]["caseLabel"]
                    .as_str()
                    .unwrap()
                    .starts_with('H'))
        {
            self.paused
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            response.set_delay(Duration::from_millis(300))
        } else if self.scenario == Scenario::Slow && stage == "cases" {
            response.set_delay(Duration::from_secs(2))
        } else {
            response
        }
    }
}
async fn run(scenario: Scenario) -> (Fixture, RoomHandle, ContestId) {
    let f = Fixture::scenario(6, scenario).await;
    let room = f.open(OpenMode::Interactive).await;
    let receipt = f.admit(&room, false).await;
    assert!(
        matches!(receipt, RequestResult::Accepted { .. }),
        "{receipt:?}"
    );
    let id: String = f
        .db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='tune'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    f.wait(|| {
        f.db()
            .query_row("SELECT active=0 FROM contests WHERE kind='tune'", [], |r| {
                r.get::<_, bool>(0)
            })
            .unwrap_or(false)
    })
    .await;
    (f, room, id.parse().unwrap())
}
#[tokio::test]
async fn complete_blind_tune_reuses_outputs_and_balances_ledger() {
    let (f, room, id) = run(Scenario::Happy).await;
    let run = squad_store::tune::load(&f.db(), id).unwrap();
    assert_eq!(run.report.as_ref().unwrap().reason, "tuned", "{run:#?}");
    assert_eq!(run.candidates.len(), 4);
    assert_eq!(run.sheets.len(), 3);
    assert_eq!(run.setup.generations, 1);
    let requests = f.fake.server.received_requests().await.unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    for r in requests.iter().filter(|r| r.method == "POST") {
        let b: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if let Some(input) = input_from(&b) {
            let text = b.to_string();
            match input["step"].as_str().unwrap() {
                "mutate" => {
                    for forbidden in [
                        "SECRET_CASE",
                        "SECRET_EXPECT",
                        "SECRET_FORBIDDEN",
                        "SECRET_RUBRIC",
                        "BASELINE output",
                        "IMPROVED output",
                        "H1",
                        "PERSONA_",
                    ] {
                        assert!(!text.contains(forbidden), "leak {forbidden}");
                    }
                }
                "score" => {
                    for forbidden in ["PROMPT", "member0", "PERSONA_", "generation", "champion"] {
                        assert!(
                            !input.to_string().contains(forbidden),
                            "score leak {forbidden}"
                        );
                    }
                }
                _ => {}
            }
        } else if b["messages"][0]["content"]
            .as_str()
            .unwrap_or("")
            .starts_with("PROMPT")
        {
            assert_eq!(b["messages"].as_array().unwrap().len(), 2);
            // 1,024 visible tokens plus the judge binding's High reasoning allowance
            // (the fixture models support reasoning).
            assert_eq!(b["max_tokens"], 1024 + 8192);
            assert!(b.get("response_format").is_none());
            // Cases may have equal input text; the durable pair key, not input
            // text, is what must never repeat.
        }
    }
    for e in squad_store::tune::executions(&f.db(), id).unwrap() {
        assert!(pairs.insert((e.candidate_id, e.case_label)));
    }
    let calls:i64=f.db().query_row("SELECT COUNT(*) FROM attempts a JOIN work w USING(work_id) WHERE w.kind='tune.execute'",[],|r|r.get(0)).unwrap();
    assert_eq!(calls, pairs.len() as i64);
    assert!(calls <= 21);
    let export = room.export(ExportScope::Tune, Some(id)).await.unwrap();
    assert!(export.contains("Tuned:"));
    assert!(export.contains("Reusable suite"));
    assert!(export.contains("SECRET_CASE"));
    assert!(export.contains("maps"));
    f.assert_ledger();
    let outstanding: (i64, i64) = f.db().query_row(
        "SELECT COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily",
        [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!(outstanding, (0, 0));
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn early_ends_and_failures_are_explicit() {
    for (scenario, reason) in [
        (Scenario::Perfect, "nothing_to_fix"),
        (Scenario::NoImprovement, "no_improvement"),
        (Scenario::HoldoutReject, "original_kept"),
        (Scenario::Insufficient, "insufficient_cases"),
        (Scenario::FreezeFail, "judge_failed"),
        (Scenario::ScoreFail, "judge_failed"),
        (Scenario::ExecuteFail, "insufficient_cases"),
        (Scenario::HoldoutMissing, "holdout_unavailable"),
        (Scenario::Incomplete, "no_improvement"),
        (Scenario::EmptyGeneration, "no_improvement"),
    ] {
        let (f, room, id) = run(scenario).await;
        let run = squad_store::tune::load(&f.db(), id).unwrap();
        assert_eq!(run.report.as_ref().unwrap().reason, reason, "{scenario:?}");
        if scenario == Scenario::HoldoutMissing {
            let report = squad_core::export::tune::report(&run);
            for c in &run.suite.as_ref().unwrap().holdout {
                assert!(report.contains(&format!("Dropped held-out case {}", c.label)));
            }
        }

        if matches!(scenario, Scenario::Perfect | Scenario::NoImprovement) {
            assert!(run.holdout.is_none());
        }
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}
#[tokio::test]
async fn invalid_notes_repair_once_and_skipped_member_keeps_quorum() {
    for scenario in [Scenario::LeakRepair, Scenario::BadMember] {
        let (f, room, id) = run(scenario).await;
        let run = squad_store::tune::load(&f.db(), id).unwrap();
        assert_eq!(run.report.as_ref().unwrap().reason, "tuned");
        if scenario == Scenario::LeakRepair {
            let repairs: i64 = f
                .db()
                .query_row("SELECT COUNT(*) FROM mode_repairs", [], |r| r.get(0))
                .unwrap();
            assert_eq!(repairs, 1);
        } else {
            assert_eq!(run.proposals.len(), 5);
            assert_eq!(run.skipped.len(), 1);
            let exported = room.export(ExportScope::Tune, Some(id)).await.unwrap();
            assert!(exported.contains("Skipped member @member0 at tune.cases"));
            assert!(
                squad_core::export::tune::report(&run)
                    .contains("Skipped member @member0 at tune.cases")
            );
        }
        room.shutdown().await.unwrap();
    }
}
#[tokio::test]
async fn named_executor_is_removed_and_stop_fences_work() {
    let f = Fixture::scenario(4, Scenario::Slow).await;
    let room = f.open(OpenMode::Interactive).await;
    let receipt = f.admit(&room, true).await;
    assert!(
        matches!(receipt, RequestResult::Accepted { .. }),
        "{receipt:?}"
    );
    f.wait(|| f.count("work.state") > 0).await;
    let id: String = f
        .db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='tune'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let run = squad_store::tune::load(&f.db(), id.parse().unwrap()).unwrap();
    assert_eq!(run.setup.participants.len(), 3);
    assert!(!run.setup.participants.contains(&nick("member0")));
    assert_eq!(run.setup.executor.model.as_str(), "fixture/member0");
    let held = room
        .submit(request(&f.config, "@member1 follow up after tune"))
        .await;
    assert!(matches!(held, RequestResult::Rejected { error, .. }
        if error.code == ErrorCode::DEBATE_BUSY
            && error.recovery.as_ref().is_some_and(|r| r.details["deferredRecipients"] == true)));
    assert!(!f.db().query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND held_by_contest_id=? AND runnable=0)",[id.clone()],|r|r.get::<_,bool>(0)).unwrap());
    let _ = room.submit(request(&f.config, "/stop")).await;
    f.wait(|| {
        f.db()
            .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
            .unwrap()
    })
    .await;
    assert_eq!(
        squad_core::router::tune::load_state(&f.db(), id.parse().unwrap())
            .unwrap()
            .state,
        TuneStatus::Stopped
    );
    let resumed = room
        .submit(request(&f.config, "@member1 follow up after tune"))
        .await;
    assert!(
        matches!(resumed, RequestResult::Accepted { .. }),
        "{resumed:?}"
    );
    room.shutdown().await.unwrap();
    f.assert_ledger();
}

// Test-only graceful shutdown/reopen control, not a native hard kill.
fn restart_contract_rows(config: &SquadConfig, sql: &str) -> Vec<String> {
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    let mut q = db.prepare(sql).unwrap();
    let width = q.column_count();
    q.query_map([], |r| {
        Ok((0..width)
            .map(|i| match r.get_ref(i).unwrap() {
                rusqlite::types::ValueRef::Text(v) => String::from_utf8_lossy(v).into_owned(),
                v => format!("{v:?}"),
            })
            .collect::<Vec<_>>()
            .join("|"))
    })
    .unwrap()
    .collect::<Result<Vec<_>, _>>()
    .unwrap()
}
async fn stop_reopened_unknown(
    config: &SquadConfig,
    room: &RoomHandle,
    attempts: &[String],
    work: &[String],
) -> bool {
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    let mut q=db.prepare("SELECT work_id,error_json FROM work WHERE json_extract(scheduling_meta,'$.resultUnknown')=1 ORDER BY work_id").unwrap();
    let unknown = q
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(
        !unknown.is_empty(),
        "server-accepted request with a withheld result must reopen as unknown"
    );
    assert_eq!(
        restart_contract_rows(
            config,
            "SELECT work_id,attempt,started_at,model FROM attempts ORDER BY work_id,attempt"
        ),
        attempts,
        "reopen must not admit another physical attempt"
    );
    assert_eq!(
        restart_contract_rows(config, "SELECT work_id FROM work ORDER BY work_id"),
        work,
        "reopen must not allocate a replacement"
    );
    for (id, raw) in &unknown {
        let error: ErrorPayload = serde_json::from_str(raw).unwrap();
        assert_eq!(
            error.code,
            ErrorCode::WORK_CANCELLED,
            "preserve the shutdown cause"
        );
        let menu = error
            .recovery
            .expect("unknown result needs labelled choices");
        assert_eq!(menu.details["automaticResubmission"], false);
        assert!(
            menu.options
                .iter()
                .any(|o| o.selected && o.label.contains("recommended") && !o.key.is_empty())
        );
        assert!(
            menu.options
                .iter()
                .any(|o| o.action == RecoveryAction::Submit && o.draft.as_deref() == Some("/stop"))
        );
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?", [id], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            1,
            "first interrupted request is sent once"
        );
        assert!(
            !unknown_exposure::unresolved_holds(&db, id).is_empty(),
            "unknown provider cost remains counted"
        );
        assert!(db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='error' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.code')='WORK_CANCELLED' AND json_extract(payload,'$.recovery.details.resultUnknown')=1)",[id],|r|r.get::<_,bool>(0)).unwrap(),"publish original cause and recovery to the person");
    }
    let holds: Vec<_> = unknown
        .iter()
        .map(|(id, _)| (id.clone(), unknown_exposure::unresolved_holds(&db, id)))
        .collect();
    let pending = restart_contract_rows(
        config,
        "SELECT work_id,attempt,unresolved,reported_cost_micros,settled_cost_micros FROM attempts WHERE unresolved=1 ORDER BY work_id,attempt",
    );
    drop(q);
    drop(db);
    let result = room
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    assert!(
        db.query_row(
            "SELECT active=0 AND lower(json_extract(state_json,'$.state'))='stopped' FROM contests",
            [],
            |r| r.get::<_, bool>(0)
        )
        .unwrap()
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE status IN('queued','running') AND runnable=1",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0,
        "release unused plan pool only"
    );
    for (id, raw) in unknown {
        assert_eq!(
            db.query_row("SELECT error_json FROM work WHERE work_id=?", [id], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            raw,
            "Stop retains original uncertainty"
        );
    }
    for (id, expected) in holds {
        assert_eq!(
            unknown_exposure::unresolved_holds(&db, &id),
            expected,
            "Stop retains exact unknown wire identity, day and amount"
        );
    }
    assert_eq!(
        restart_contract_rows(
            config,
            "SELECT work_id,attempt,unresolved,reported_cost_micros,settled_cost_micros FROM attempts WHERE unresolved=1 ORDER BY work_id,attempt"
        ),
        pending
    );
    assert_eq!(
        restart_contract_rows(
            config,
            "SELECT work_id,attempt,started_at,model FROM attempts ORDER BY work_id,attempt"
        ),
        attempts
    );
    assert_eq!(
        restart_contract_rows(config, "SELECT work_id FROM work ORDER BY work_id"),
        work
    );
    true
}

#[tokio::test]
async fn restart_keeps_seed_suite_and_accepted_execution_pairs() {
    for (phase, state) in [
        ("cases", "BUILDING_CASES"),
        ("freeze", "FREEZING"),
        ("execute", "EXECUTING"),
        ("score", "SCORING"),
        ("mutate", "MUTATING"),
        ("holdout_execute", "HOLDOUT_EXECUTING"),
        ("holdout_score", "HOLDOUT_SCORING"),
    ] {
        let f = Fixture::scenario(6, Scenario::Pause(phase)).await;
        let room = f.open(OpenMode::Interactive).await;
        f.admit(&room, false).await;
        f.wait(|| {
            f.db()
                .query_row(
                    "SELECT json_extract(state_json,'$.state')=? FROM contests",
                    [state],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap_or(false)
        })
        .await;
        let id: String = f
            .db()
            .query_row("SELECT contest_id FROM contests", [], |r| r.get(0))
            .unwrap();
        let id: ContestId = id.parse().unwrap();
        let before = squad_store::tune::load(&f.db(), id).unwrap();
        let accepted = squad_store::tune::executions(&f.db(), id).unwrap();
        let completed: Vec<String> = f
            .db()
            .prepare("SELECT work_id FROM work WHERE status='completed' AND kind LIKE 'tune.%'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        // Phase/Running alone does not prove the provider accepted a request.
        f.wait(|| f.paused.load(std::sync::atomic::Ordering::SeqCst) > 0)
            .await;
        room.shutdown().await.unwrap();
        let calls_before = f.fake.captured_bodies().await.len();
        let attempts_before = restart_contract_rows(
            &f.config,
            "SELECT work_id,attempt,started_at,model FROM attempts ORDER BY work_id,attempt",
        );
        let work_before =
            restart_contract_rows(&f.config, "SELECT work_id FROM work ORDER BY work_id");
        let room = f.open(OpenMode::Interactive).await;
        let stopped_unknown =
            stop_reopened_unknown(&f.config, &room, &attempts_before, &work_before).await;
        if stopped_unknown {
            assert_eq!(
                f.fake.captured_bodies().await.len(),
                calls_before,
                "reopen and Stop send no replacement request"
            );
        }
        if !stopped_unknown {
            f.wait(|| {
                f.db()
                    .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
                    .unwrap_or(false)
            })
            .await;
        }
        let after = squad_store::tune::load(&f.db(), id).unwrap();
        assert_eq!(before.setup, after.setup);
        for sheet in &before.sheets {
            let restored = after
                .sheets
                .iter()
                .find(|s| s.generation == sheet.generation && s.holdout == sheet.holdout)
                .unwrap();
            assert_eq!(
                serde_json::to_value(sheet).unwrap(),
                serde_json::to_value(restored).unwrap()
            );
        }
        for work in completed {
            let attempts: i64 = f
                .db()
                .query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(attempts, 1, "accepted work was repeated");
        }
        if let Some(suite) = before.suite {
            assert_eq!(suite, after.suite.unwrap());
        }
        for e in accepted {
            assert_eq!(
                squad_store::tune::execution(&f.db(), id, &e.candidate_id, &e.case_label).unwrap(),
                Some(e)
            );
        }
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn stop_at_each_paid_phase_fences_results_and_releases_unstarted_reservations() {
    for (phase, state) in [
        ("cases", "BUILDING_CASES"),
        ("freeze", "FREEZING"),
        ("execute", "EXECUTING"),
        ("score", "SCORING"),
        ("mutate", "MUTATING"),
        ("holdout_execute", "HOLDOUT_EXECUTING"),
        ("holdout_score", "HOLDOUT_SCORING"),
    ] {
        let f = Fixture::scenario(6, Scenario::Pause(phase)).await;
        let room = f.open(OpenMode::Interactive).await;
        f.admit(&room, false).await;
        f.wait(|| {
            f.db()
                .query_row(
                    "SELECT json_extract(state_json,'$.state')=? FROM contests",
                    [state],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap_or(false)
        })
        .await;
        assert!(matches!(
            room.submit(request(&f.config, "/stop")).await,
            RequestResult::Accepted { .. }
        ));
        room.shutdown().await.unwrap();
        let id: String = f
            .db()
            .query_row("SELECT contest_id FROM contests", [], |r| r.get(0))
            .unwrap();
        let id: ContestId = id.parse().unwrap();
        let state = squad_core::router::tune::load_state(&f.db(), id).unwrap();
        assert_eq!(state.state, TuneStatus::Stopped);
        let accepted = squad_store::tune::executions(&f.db(), id).unwrap();
        let run = squad_store::tune::load(&f.db(), id).unwrap();
        let room = f.open(OpenMode::Interactive).await;
        assert_eq!(
            squad_core::router::tune::load_state(&f.db(), id).unwrap(),
            state
        );
        assert_eq!(
            squad_store::tune::executions(&f.db(), id).unwrap(),
            accepted
        );
        assert_eq!(
            squad_store::tune::load(&f.db(), id).unwrap().setup,
            run.setup
        );
        assert!(!f.db().query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind LIKE 'tune.%' AND status IN ('queued','running'))", [], |r| r.get::<_, bool>(0)).unwrap());
        // A cancelled in-flight call may still be billed. Keep unknown-attempt
        // holds, but release every unstarted reservation and conserve the ledger.
        let invalid: i64 = f.db().query_row(
            "SELECT COUNT(*) FROM reservations r WHERE r.unresolved=0 AND (
                r.amount_micros<>0 OR r.work_id IS NULL OR r.attempt IS NULL
                OR NOT (EXISTS(SELECT 1 FROM admission_starts s
                   WHERE s.generation_work_id=r.work_id AND s.generation_attempt=r.attempt
                     AND s.state='settled')
                 OR EXISTS(SELECT 1 FROM admission_starts s JOIN attempts a
                   ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt
                   WHERE s.generation_work_id=r.work_id AND s.generation_attempt=r.attempt
                     AND s.state IN ('sending','unknown') AND s.amount_micros>0
                     AND a.unresolved=1 AND a.settled_cost_micros IS NULL)
                 OR (NOT EXISTS(SELECT 1 FROM admission_starts s
                   WHERE s.generation_work_id=r.work_id AND s.generation_attempt=r.attempt)
                  AND EXISTS(SELECT 1 FROM work w JOIN attempts a ON a.work_id=w.work_id
                   WHERE w.work_id=r.work_id AND a.attempt=r.attempt AND w.status='cancelled'
                     AND w.provider_may_have_started=0 AND a.provider_request_id IS NULL
                     AND a.unresolved=0 AND COALESCE(json_extract(w.scheduling_meta,'$.resultUnknown'),0)=0))))",
            [], |row| row.get(0),
        ).unwrap();
        if invalid != 0 {
            let rows: String = f.db().query_row(
                "SELECT json_group_array(json_array(w.kind,w.status,w.provider_may_have_started,r.attempt,r.amount_micros,r.unresolved,a.outcome,a.unresolved,a.provider_request_id IS NULL,
                  json_extract(w.scheduling_meta,'$.resultUnknown'),
                  (SELECT json_group_array(json_array(s.state,s.amount_micros)) FROM admission_starts s
                   WHERE s.generation_work_id=r.work_id AND s.generation_attempt=r.attempt)))
                 FROM reservations r LEFT JOIN work w USING(work_id)
                 LEFT JOIN attempts a ON a.work_id=r.work_id AND a.attempt=r.attempt
                 WHERE r.unresolved=0", [], |row| row.get(0),
            ).unwrap();
            panic!("{phase}: {invalid} invalid terminal reservation rows; {rows}");
        }
        let events = room.page_events(None, 500).await.unwrap();
        let cancelled: Vec<String> = f
            .db()
            .prepare(
                "SELECT w.work_id FROM work w JOIN reservations r ON r.work_id=w.work_id
             WHERE w.status='cancelled' AND r.amount_micros=0 AND r.unresolved=0 AND NOT EXISTS(
               SELECT 1 FROM admission_starts s WHERE s.generation_work_id=w.work_id)",
            )
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        for work in cancelled {
            let work_id: WorkId = work.parse().unwrap();
            assert!(events.iter().any(|e| matches!(&e.content, EnvelopePayload::WorkState(state)
                if state.work_id == work_id && state.status == WorkStatus::Cancelled && state.error.is_none())));
            for event in &events {
                if let EnvelopePayload::UsageRecord(record) = &event.content
                    && record.work_id == work_id
                {
                    assert_eq!(record.outcome, UsageOutcome::Cancelled, "{record:?}");
                    assert_eq!(billing::reported_cost_usd(record), Some(0.0), "{record:?}");
                    assert!(record.provider_request_id.is_none(), "{record:?}");
                    assert!(
                        !record.provider_metadata.contains_key("resultUnknown"),
                        "{record:?}"
                    );
                }
            }
        }
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn report_commit_is_atomic_and_terminal_restart_makes_no_provider_call() {
    let (f, room, id) = run(Scenario::Happy).await;
    let before = room.export(ExportScope::Tune, Some(id)).await.unwrap();
    room.shutdown().await.unwrap();
    let calls = f
        .fake
        .server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.method == "POST")
        .count();
    // REPORTING and COMPLETE share the final transaction. There is no durable
    // gap in which a report exists while its terminal state is missing.
    let reports: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM events WHERE kind='contest.report' AND json_type(payload,'$.data.tuneArchive')='object'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reports, 1);
    let state = squad_core::router::tune::load_state(&f.db(), id).unwrap();
    assert_eq!(state.state, TuneStatus::Complete);
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(
        room.export(ExportScope::Tune, Some(id)).await.unwrap(),
        before
    );
    assert_eq!(
        squad_core::router::tune::load_state(&f.db(), id).unwrap(),
        state
    );
    room.shutdown().await.unwrap();
    assert_eq!(
        f.fake
            .server
            .received_requests()
            .await
            .unwrap()
            .into_iter()
            .filter(|r| r.method == "POST")
            .count(),
        calls
    );
    f.assert_ledger();
}

#[tokio::test]
async fn named_executor_completes_without_proposing_or_mutating() {
    let f = Fixture::scenario(4, Scenario::Happy).await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        f.admit(&room, true).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| {
        f.db()
            .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
            .unwrap_or(false)
    })
    .await;
    let id: String = f
        .db()
        .query_row("SELECT contest_id FROM contests", [], |r| r.get(0))
        .unwrap();
    let run = squad_store::tune::load(&f.db(), id.parse().unwrap()).unwrap();
    assert_eq!(run.report.as_ref().unwrap().reason, "tuned");
    assert_eq!(run.proposals.len(), 3);
    assert!(!run.proposals.contains_key(&nick("member0")));
    assert!(
        run.candidates
            .iter()
            .all(|c| c.author.as_ref() != Some(&nick("member0")))
    );
    for r in f
        .fake
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method == "POST")
    {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if input_from(&body).is_some() {
            assert_ne!(body["model"], "fixture/member0");
        } else if body["messages"][0]["content"]
            .as_str()
            .unwrap_or("")
            .starts_with("PROMPT")
        {
            assert_eq!(body["model"], "fixture/member0");
        }
    }
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn preflight_restart_preserves_setup_and_can_confirm_or_stop_without_calls() {
    for confirm in [false, true] {
        let f = Fixture::scenario(6, Scenario::Happy).await;
        let room = f.open(OpenMode::Interactive).await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } = f.admit_with_confirmation(&room, false, false).await
        else {
            panic!("missing preflight")
        };
        assert_eq!(
            squad_core::router::tune::load_state(&f.db(), plan.contest_id)
                .unwrap()
                .state,
            TuneStatus::Preflight
        );
        let before = squad_store::tune::load(&f.db(), plan.contest_id).unwrap();
        room.shutdown().await.unwrap();
        let room = f.open(OpenMode::Interactive).await;
        assert_eq!(
            squad_store::tune::load(&f.db(), plan.contest_id)
                .unwrap()
                .setup,
            before.setup
        );
        assert!(
            f.fake
                .server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .all(|r| r.method != "POST")
        );
        let request = if confirm {
            squad_protocol::Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: plan.contest_id,
                plan_id: plan.plan_id,
            }
        } else {
            request(&f.config, "/stop")
        };
        assert!(matches!(
            room.submit(request).await,
            RequestResult::Accepted { .. }
        ));
        f.wait(|| {
            f.db()
                .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
                .unwrap_or(false)
        })
        .await;
        assert_eq!(
            squad_core::router::tune::load_state(&f.db(), plan.contest_id)
                .unwrap()
                .state,
            if confirm {
                TuneStatus::Complete
            } else {
                TuneStatus::Stopped
            }
        );
        assert_eq!(
            squad_store::tune::load(&f.db(), plan.contest_id)
                .unwrap()
                .setup,
            before.setup
        );
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn one_shot_default_launcher_drives_tune_to_report() {
    let f = Fixture::scenario(6, Scenario::Happy).await;
    let room = f.open(OpenMode::OneShot).await;
    assert!(matches!(
        f.admit(&room, false).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| {
        f.db()
            .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
            .unwrap_or(false)
    })
    .await;
    let id: String = f
        .db()
        .query_row("SELECT contest_id FROM contests", [], |r| r.get(0))
        .unwrap();
    let run = squad_store::tune::load(&f.db(), id.parse().unwrap()).unwrap();
    assert_eq!(run.report.unwrap().reason, "tuned");
    assert!(
        room.export(ExportScope::Tune, Some(id.parse().unwrap()))
            .await
            .unwrap()
            .contains("Reusable suite")
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn missing_case_is_dropped_consistently_without_discarding_the_pass() {
    for scenario in [Scenario::OneBaselineMissing, Scenario::OneHoldoutMissing] {
        let (f, room, id) = run(scenario).await;
        let run = squad_store::tune::load(&f.db(), id).unwrap();
        assert_eq!(run.report.as_ref().unwrap().reason, "tuned");
        let suite = run.suite.as_ref().unwrap();
        if scenario == Scenario::OneBaselineMissing {
            assert_eq!(suite.train.len(), 2);
            assert!(
                suite
                    .dropped
                    .iter()
                    .any(|c| c.why == "baseline execution missing")
            );
            assert!(squad_core::export::tune::report(&run).contains("baseline execution missing"));
        } else {
            let holdout = run.holdout.as_ref().unwrap();
            assert_eq!(holdout.dropped, ["H1"]);
            let sheet = &run.sheets.iter().find(|s| s.holdout).unwrap().sheet;
            assert_eq!(sheet.cases.len(), 2);
            assert!(sheet.cases.iter().all(|c| c.case_label != "H1"));
            assert!(
                sheet
                    .cases
                    .iter()
                    .all(|c| c.outputs.len() == holdout.finalists.len())
            );
            assert!(squad_core::export::tune::report(&run).contains("Dropped held-out case H1"));
        }
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn waiting_for_prior_member_work_survives_restart_and_can_stop() {
    for resume in [false, true] {
        let f = Fixture::scenario(6, Scenario::Pause("reply")).await;
        let room = f.open(OpenMode::Interactive).await;
        assert!(matches!(
            room.submit(request(&f.config, "@member0 earlier question"))
                .await,
            RequestResult::Accepted { .. }
        ));
        f.wait(|| {
            f.db()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND status='running')",
                    [],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap()
        })
        .await;
        assert!(matches!(
            f.admit(&room, false).await,
            RequestResult::Accepted { .. }
        ));
        let id: String = f
            .db()
            .query_row("SELECT contest_id FROM contests", [], |r| r.get(0))
            .unwrap();
        let id: ContestId = id.parse().unwrap();
        assert_eq!(
            squad_core::router::tune::load_state(&f.db(), id)
                .unwrap()
                .state,
            TuneStatus::WaitingForParticipants
        );
        let setup = squad_store::tune::load(&f.db(), id).unwrap().setup;
        let calls: i64 = f.db().query_row("SELECT COUNT(*) FROM attempts a JOIN work w USING(work_id) WHERE w.kind LIKE 'tune.%'", [], |r| r.get(0)).unwrap();
        assert_eq!(calls, 0);
        room.shutdown().await.unwrap();
        let room = f.open(OpenMode::Interactive).await;
        if !resume {
            assert!(matches!(
                room.submit(request(&f.config, "/stop")).await,
                RequestResult::Accepted { .. }
            ));
        }
        f.wait(|| {
            f.db()
                .query_row("SELECT active=0 FROM contests", [], |r| r.get::<_, bool>(0))
                .unwrap()
        })
        .await;
        assert_eq!(
            squad_core::router::tune::load_state(&f.db(), id)
                .unwrap()
                .state,
            if resume {
                TuneStatus::Complete
            } else {
                TuneStatus::Stopped
            }
        );
        assert_eq!(squad_store::tune::load(&f.db(), id).unwrap().setup, setup);
        f.assert_ledger();
        room.shutdown().await.unwrap();
    }
}

/// A OneShot contest deliberately receives no wake. Prove the real queued state
/// is reported by a failing child, without making the normal suite fail.
#[tokio::test]
async fn stalled_contest_deadline_diagnostic() {
    const CHILD: &str = "SQUAD_STALLED_CONTEST_PROOF";
    if std::env::var_os(CHILD).is_some() {
        let mut f = Fixture::scenario(3, Scenario::Happy).await;
        f.config.budget.debate_confirm_usd = 100.;
        let room = f.open(OpenMode::OneShot).await;
        let result = room.submit_commit_only(request(&f.config, "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers")).await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        squad_test_support::wait_until(
            Duration::from_millis(100),
            "deliberately stalled tune contest to complete",
            || {
                let rows = f
                    .db()
                    .prepare("SELECT kind,status FROM work")
                    .unwrap()
                    .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                    .unwrap()
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap();
                let complete = f.count("tune.report") > 0;
                (complete, rows)
            },
        )
        .await;
        panic!("stalled contest unexpectedly completed");
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "stalled_contest_deadline_diagnostic",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env(squad_test_support::MULTIPLIER_ENV, "1")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "timed out",
        "deliberately stalled tune contest",
        "SQUAD_TEST_TIMEOUT_MULTIPLIER=1",
        "queued",
    ] {
        assert!(
            diagnostic.contains(expected),
            "missing {expected}: {diagnostic}"
        );
    }
    println!("Expected stalled-contest failure:\n{diagnostic}");
}
#[tokio::test]
async fn structured_capable_tune_candidate_prices_and_sends_plain_wire_request() {
    let f = Fixture::scenario(6, Scenario::Happy).await;
    let room = f.open(OpenMode::Interactive).await;
    let admitted = f.admit(&room, false).await;
    assert!(
        matches!(admitted, RequestResult::Accepted { .. }),
        "{admitted:?}"
    );
    let db = f.db();
    let status = || {
        db.query_row(
            "SELECT w.status FROM work w
             WHERE w.kind='tune.execute' AND w.status IN ('completed','failed')
             ORDER BY w.rowid LIMIT 1",
            [],
            |row| row.get::<_, String>(0),
        )
    };
    committed_progress::wait(
        &db,
        Duration::from_secs(15),
        "first Tune candidate receipt",
        || status().is_ok(),
        || {},
        Duration::from_millis(20),
    )
    .await
    .unwrap();
    assert_eq!(status().unwrap(), "completed");
    let priced: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM admission_starts s JOIN work w ON w.work_id=s.generation_work_id
                      WHERE w.kind='tune.execute' AND w.status='completed' AND s.amount_micros>0
                        AND s.state='settled')",
        [],
        |row| row.get(0),
    ).unwrap();
    assert!(priced);
    let bodies = f.fake.captured_bodies().await;
    let candidates = bodies
        .iter()
        .filter(|body| {
            body["messages"][0]["content"]
                .as_str()
                .is_some_and(|text| text.starts_with("PROMPT"))
        })
        .collect::<Vec<_>>();
    assert!(!candidates.is_empty());
    assert!(
        candidates
            .iter()
            .all(|body| body.get("response_format").is_none())
    );
    room.shutdown().await.unwrap();
}
