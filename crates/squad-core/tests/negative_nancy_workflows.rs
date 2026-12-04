#[path = "support/committed_progress.rs"]
mod committed_progress;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use serde_json::{Value, json};
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::{negative_nancy::*, *};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
#[derive(Clone, Copy)]
enum Scenario {
    Happy,
    Repair,
    SlowAttack,
    SkipOne,
    Free,
    RateLimit,
    LongNonAnswer,
    SmallContext,
    InvalidAuthor,
    InvalidAllAuthors,
    UnknownDuplicate,
    MissingCost,
}
struct Answers {
    scenario: Scenario,
    counts: Arc<Mutex<BTreeMap<String, usize>>>,
    inputs: Mutex<BTreeMap<String, Value>>,
}
fn input(body: &Value) -> Value {
    let user = body["messages"][1]["content"].as_str().unwrap();
    let start = user.find("Authorized input: ").unwrap() + "Authorized input: ".len();
    serde_json::Deserializer::from_str(&user[start..])
        .into_iter::<Value>()
        .next()
        .unwrap()
        .unwrap()
}
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        if body["stream"] == false {
            let prompt = body["messages"][0]["content"].as_str().unwrap();
            let probe = squad_agents::readiness::Probe::ALL
                .into_iter()
                .find(|probe| prompt.contains(probe.prompt()))
                .unwrap_or_else(|| panic!("Unexpected offline proof request: {body}"));
            let canonical = probe.prompt();
            let answer = &canonical[canonical.find('{').unwrap()..=canonical.rfind('}').unwrap()];
            assert!(probe.valid(answer));
            return ResponseTemplate::new(200).set_body_json(json!({
                "choices":[{"message":{"content":answer}}],
                "usage":{"prompt_tokens":8,"completion_tokens":2,"total_tokens":10,"cost":0.0}
            }));
        }
        let model = body["model"].as_str().unwrap();
        let prompt = body["messages"][1]["content"]
            .as_str()
            .unwrap_or_else(|| panic!("Unexpected offline Nancy request: {body}"));
        // Generic repair prompts carry rejected output and diagnostics instead
        // of repeating the original authorized-input block.
        let mut inputs = self.inputs.lock().unwrap();
        let d = if prompt.contains("Authorized input: ") {
            let d = input(&body);
            inputs.insert(model.to_owned(), d.clone());
            d
        } else {
            inputs
                .get(model)
                .expect("repair follows an original request")
                .clone()
        };
        drop(inputs);
        let revision =
            prompt.contains("Rewrite the WHOLE") || prompt.contains("negative_nancy.revision");
        let key = format!("{model}:{}", d["round"]);
        let mut counts = self.counts.lock().unwrap();
        let count = counts.entry(key).or_default();
        *count += 1;
        let count = *count;
        drop(counts);
        if (matches!(self.scenario, Scenario::InvalidAuthor) && model.ends_with("member0")
            || matches!(self.scenario, Scenario::InvalidAllAuthors))
            && revision
        {
            let output = "{\"plan\":\"Incomplete rewrite\",\"dispositions\":[]}";
            return if matches!(self.scenario, Scenario::InvalidAllAuthors) {
                raw_sse(
                    stream_body(output, "stop")
                        .replace(&format!("\"cost\":{}", json!(0.000045)), "\"cost\":0"),
                )
            } else {
                streaming(output, "stop")
            };
        }
        if matches!(self.scenario, Scenario::RateLimit) && model.ends_with("member0") && count == 1
        {
            return ResponseTemplate::new(429)
                .insert_header("retry-after", "1")
                .set_body_json(json!({"error":{"message":"fixture cooldown"}}));
        }
        if matches!(self.scenario, Scenario::LongNonAnswer) && !revision {
            return streaming(
                &"This is a great plan and you should add a fix. ".repeat(100),
                "stop",
            );
        }
        if matches!(self.scenario, Scenario::SkipOne) && model.ends_with("member2") {
            return ResponseTemplate::new(500);
        }
        let mut output = if revision {
            json!({"plan":"The revised service authenticates requests, stages rollout and monitors capacity.","dispositions":d["reasons"].as_array().unwrap().iter().map(|r|json!({"reasonId":r["reasonId"],"addressed":true,"why":"The rewritten plan now requires verification."})).collect::<Vec<_>>()})
        } else if matches!(self.scenario, Scenario::Repair) {
            json!({"reasons":[],"offTask":if count==1{"Great plan, you should add authentication."}else{"The plan is sound and will succeed."}})
        } else {
            let title = if d["afterRevision"] == true {
                "Capacity overload"
            } else {
                "Unauthenticated requests"
            };
            json!({"reasons":[{"title":title,"evidence":"The frozen plan leaves an explicit operational failure unbounded.","severity":"high","duplicateOf":null}],"offTask":null})
        };
        if matches!(self.scenario, Scenario::UnknownDuplicate) && !revision && count == 1 {
            output["reasons"][0]["duplicateOf"] = json!("not-a-collected-reason");
        }
        let response = if matches!(self.scenario, Scenario::MissingCost) {
            raw_sse(format!(
                "{}{}data: [DONE]\r\n\r\n",
                event(
                    json!({"id":GENERATION,"model":MODEL,"choices":[{"delta":{"content":output.to_string()},"finish_reason":"stop"}]})
                ),
                event(
                    json!({"choices":[],"usage":{"prompt_tokens":11,"completion_tokens":17,"total_tokens":28}})
                )
            ))
        } else if matches!(self.scenario, Scenario::Free | Scenario::InvalidAllAuthors) {
            raw_sse(
                stream_body(&output.to_string(), "stop")
                    .replace(&format!("\"cost\":{}", json!(0.000045)), "\"cost\":0"),
            )
        } else {
            streaming(&output.to_string(), "stop")
        };
        if matches!(self.scenario, Scenario::SlowAttack) && !revision {
            response.set_delay(Duration::from_millis(350))
        } else {
            response
        }
    }
}
struct Fixture {
    _dir: tempfile::TempDir,
    config: SquadConfig,
    fake: FakeOpenRouter,
}
impl Fixture {
    async fn new(scenario: Scenario) -> Self {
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
        config.agents = (0..3)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 150.;
        config.budget.debate_confirm_usd = 100.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        let mut models = models;
        if matches!(scenario, Scenario::SmallContext) {
            for model in &mut models {
                model["context_length"] = json!(131072);
            }
        }
        if matches!(scenario, Scenario::Free | Scenario::InvalidAllAuthors) {
            for model in &mut models {
                model["pricing"] = json!({"prompt":"0","completion":"0"});
            }
        }
        fake.catalog(json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers {
                scenario,
                counts: Arc::new(Mutex::new(BTreeMap::new())),
                inputs: Mutex::new(BTreeMap::new()),
            })
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
        }
    }
    async fn open(&self) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&self.fake.base_url(), "fake-key").unwrap(),
        )
        .await
        .unwrap()
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    fn state(&self) -> Option<NegativeNancyState> {
        self.db()
            .query_row(
                "SELECT state_json FROM contests WHERE kind='negative_nancy'",
                [],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .map(|s| serde_json::from_str(&s).unwrap())
    }
    async fn wait(&self, check: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(25),
            "negative_nancy_workflows.rs::wait committed progress",
            check,
            || {},
            Duration::from_millis(25),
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
                        r.get::<_, u32>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            panic!("{timeout}; state {:?}: {rows:?}", self.state());
        });
    }
    fn request(&self, text: &str) -> Request {
        let ctx = parser::ParseContext {
            roster: self.config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        let meta = parser::SubmissionMeta::default();
        Request::from_parsed(
            EventId::new(),
            parse(text, &meta, &ctx).unwrap(),
            &meta,
            false,
        )
        .unwrap()
    }
}
async fn run(rounds: u8, scenario: Scenario) -> (Fixture, RoomHandle, NegativeNancyReport) {
    let f = Fixture::new(scenario).await;
    let room = f.open().await;
    let result=room.submit(f.request(&format!("@all $negative_nancy --rounds {rounds} All requests are accepted without authentication. -- access abuse"))).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.state().is_some_and(|s| s.state.is_terminal()))
        .await;
    if f.state().unwrap().state != NegativeNancyStatus::Complete {
        let db = f.db();
        let mut q = db
            .prepare("SELECT kind,status,attempt,scheduling_meta,error_json FROM work")
            .unwrap();
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        panic!("Nancy did not complete: {:?}; work: {rows:?}", f.state());
    }
    let report = f
        .db()
        .query_row(
            "SELECT body FROM contest_artifacts WHERE artifact_kind='negative_nancy.report'",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap();
    (f, room, serde_json::from_str(&report).unwrap())
}
#[tokio::test]
async fn rounds_1_3_5_complete_dedupe_export_and_settle_below_reservation() {
    for rounds in [1, 3, 5] {
        let (f, room, report) = run(rounds, Scenario::Happy).await;
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            usize::from(rounds) * 6 + 1
        );
        assert_eq!(report.reasons.len(), 2);
        assert_eq!(report.reasons[0].member_count, 3);
        assert!(
            report
                .reasons
                .iter()
                .all(|r| r.already_raised == u32::from(rounds) * 3 - 1)
        );
        assert!(
            report
                .reasons
                .iter()
                .any(|r| r.status == ReasonStatus::FixedByRevision)
        );
        assert!(
            report
                .reasons
                .iter()
                .any(|r| r.status == ReasonStatus::NewAfterRevision)
        );
        assert_eq!(report.finished.surviving_reasons.len(), 1);
        let saved =
            std::fs::read_to_string(report.finished.saved_result_path.as_ref().unwrap()).unwrap();
        assert!(saved.contains(report.revision.plan.as_str()));
        assert!(saved.contains("round 1"));
        let db = f.db();
        let raw: String = db
            .query_row("SELECT plan_json FROM contests", [], |r| r.get(0))
            .unwrap();
        let p: ContestPreflight = serde_json::from_str(&raw).unwrap();
        let (spent, held): (i64, i64) = db
            .query_row(
                "SELECT sum(spent_micros),sum(reserved_micros) FROM spend_daily",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(held, 0);
        assert!(spent > 0);
        assert!(spent as f64 / 1e6 <= p.estimate.reserved_usd);
        assert!(spent <= 150_000_000);
        assert_eq!(p.estimate.model_calls, u32::from(rounds) * 6 + 1);
        let state = f.state().unwrap();
        let exported = room
            .export(parser::ExportScope::NegativeNancy, Some(state.contest_id))
            .await
            .unwrap();
        assert!(exported.contains(report.revision.plan.as_str()));
        assert!(exported.contains("Target snapshot"));
        assert!(exported.contains("negative_nancy.attack"));
        assert!(!exported.contains("repairSystem"));
        assert_eq!(state.finished, Some(report.finished));
        room.shutdown().await.unwrap();
    }
}
#[tokio::test]
async fn exhausted_revision_roster_stops_honestly_and_keeps_critiques() {
    let f = Fixture::new(Scenario::InvalidAllAuthors).await;
    let room = f.open().await;
    let result = room
        .submit(f.request(
            "@all $negative_nancy --rounds 1 All requests are accepted without authentication.",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.state().is_some_and(|s| s.state.is_terminal()))
        .await;
    let state = f.state().unwrap();
    assert_eq!(state.state, NegativeNancyStatus::Failed);
    assert!(state.terminal_reason.unwrap().as_str().contains("/save"));
    let db = f.db();
    let critiques: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM work WHERE kind='negative_nancy.attack' AND status='completed'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(critiques, 3);
    let revisions: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM work WHERE kind='negative_nancy.revision'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(revisions, 3, "each eligible model is used at most once");
    let misleading: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM events WHERE payload LIKE '%Other members continue%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(misleading, 0);
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(
        bodies.iter().filter(|body| body["stream"] == true).count(),
        9
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn exhausted_revision_author_fails_over_and_preserves_completed_critiques() {
    let (f, room, report) = run(1, Scenario::InvalidAuthor).await;
    let captured = f.fake.captured_bodies().await;
    let bodies = captured
        .iter()
        .filter(|body| body["stream"] == true)
        .collect::<Vec<_>>();
    let revisions = bodies
        .iter()
        .filter(|b| {
            b["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("Rewrite the WHOLE")
                || b["messages"][1]["content"]
                    .as_str()
                    .unwrap()
                    .contains("negative_nancy.revision")
        })
        .collect::<Vec<_>>();
    assert_eq!(
        revisions.len(),
        3,
        "two invalid author attempts, then one replacement"
    );
    let failed_attempts: i64 = f.db().query_row(
        "SELECT count(*) FROM events e JOIN work w ON w.work_id=json_extract(e.payload,'$.workId') WHERE e.kind='system.notice' AND w.kind='negative_nancy.revision' AND json_extract(e.payload,'$.code')='NANCY_REVISION_RETRY' AND json_extract(e.payload,'$.text') LIKE '%attempt 1 failed: address or reject every collected reason exactly once; retrying attempt 2%'",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(
        failed_attempts, 1,
        "the retry must publish its real failure reason before resetting the timer"
    );
    assert_eq!(revisions[0]["model"], "fixture/member0");
    assert_eq!(revisions[1]["model"], "fixture/member0");
    assert_eq!(revisions[2]["model"], "fixture/member1");
    assert_eq!(
        input(revisions[0]),
        input(revisions[2]),
        "the replacement receives the exact collected critiques"
    );
    assert_eq!(
        bodies.len(),
        9,
        "completed attack rounds are never replayed"
    );
    assert_eq!(
        report
            .reasons
            .iter()
            .find(|r| r.title.as_str() == "Unauthenticated requests")
            .unwrap()
            .member_count,
        3
    );
    let db = f.db();
    let failures: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE kind='negative_nancy.revision' AND status='failed' AND json_extract(error_json,'$.code')='MODE_INVALID_OUTPUT'", [], |r|r.get(0)).unwrap();
    assert_eq!(failures, 1);
    let notices: i64 = db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='MODEL_FAILOVER'", [], |r|r.get(0)).unwrap();
    assert_eq!(notices, 1);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn one_reminder_goes_through_real_router_and_retains_labelled_reply() {
    let (f, room, r) = run(1, Scenario::Repair).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 13);
    assert_eq!(r.labelled_replies.len(), 6);
    assert!(r.reasons.is_empty());
    let n:i64=f.db().query_row("SELECT count(*) FROM attempts a JOIN work w USING(work_id) WHERE w.kind='negative_nancy.attack' AND a.attempt=2",[],|r|r.get(0)).unwrap();
    assert_eq!(n, 6);
    let notices: i64 = f.db().query_row(
        "SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PROVIDER_RETRY' AND json_extract(payload,'$.text') LIKE 'Nancy critique %attempt 1 failed because the reply included praise, defence or fixes; reminder attempt 2%'",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(
        notices, 6,
        "each admitted reminder names the actor, failure and next purpose"
    );
    let reminder_budget =
        squad_agents::agents::tournament::generation_timeout_ms(2048) as f64 / 1000.;
    let enlarged: i64 = f.db().query_row(
        "SELECT count(*) FROM work w JOIN attempts a USING(work_id) WHERE w.kind='negative_nancy.attack' AND a.attempt=2 AND abs((julianday(w.execution_deadline)-julianday(a.started_at))*86400-?)>1",
        [reminder_budget], |row| row.get(0),
    ).unwrap();
    assert_eq!(
        enlarged, 0,
        "a critique reminder preserves the trunk token-derived generation allowance"
    );
    assert!(
        r.labelled_replies
            .iter()
            .all(|s| s.contains("will succeed"))
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn quit_and_resume_preserves_rounds_author_and_committed_attacks() {
    let f = Fixture::new(Scenario::SlowAttack).await;
    let room = f.open().await;
    let r=room.submit(f.request("@all $negative_nancy --rounds 3 --author member1 All requests are accepted without authentication.")).await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait(|| f.state().is_some_and(|s| s.round >= 2)).await;
    let before = f.state().unwrap();
    let setup = squad_store::negative_nancy::setup(&f.db(), before.contest_id).unwrap();
    room.shutdown().await.unwrap();
    let room = f.open().await;
    f.wait(|| f.state().is_some_and(|s| s.state.is_terminal()))
        .await;
    assert_eq!(f.state().unwrap().state, NegativeNancyStatus::Complete);
    assert_eq!(
        squad_store::negative_nancy::setup(&f.db(), before.contest_id).unwrap(),
        setup
    );
    assert_eq!(setup.author.as_str(), "member1");
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn failed_member_has_plain_words_forfeit_and_other_members_finish() {
    let (f, room, r) = run(1, Scenario::SkipOne).await;
    assert_eq!(r.forfeits.len(), 2);
    assert!(r.forfeits[0].contains("could not finish"));
    assert_eq!(f.state().unwrap().state, NegativeNancyStatus::Complete);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn saved_file_uses_champion_and_saves_beside_original() {
    let f = Fixture::new(Scenario::Happy).await;
    // Keep a directory alias in the submitted path. On Darwin /var itself is
    // also a symlink; saving must use the user's spelling on every platform.
    let directory = f._dir.path().join("plans");
    std::fs::create_dir(&directory).unwrap();
    #[cfg(unix)]
    let directory = {
        let alias = f._dir.path().join("my-plans");
        std::os::unix::fs::symlink(&directory, &alias).unwrap();
        alias
    };
    let path = directory.join("winner.md");
    let original =
        "**Champion:** member2 · trophies 1\n\nAll requests are accepted without authentication.";
    std::fs::write(&path, original).unwrap();
    let room = f.open().await;
    let r = room
        .submit(f.request(&format!(
            "@all $negative_nancy {} --rounds 1 --author member1",
            path.display()
        )))
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait(|| f.state().is_some_and(|s| s.state.is_terminal()))
        .await;
    let state = f.state().unwrap();
    let setup = squad_store::negative_nancy::setup(&f.db(), state.contest_id).unwrap();
    assert_eq!(setup.author.as_str(), "member2");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    assert_eq!(
        state.finished.unwrap().saved_result_path,
        Some(
            directory
                .join("winner-nancy.md")
                .to_string_lossy()
                .into_owned()
        )
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn stop_releases_unallocated_plan_fences_work_and_retains_unknown_attempt_holds() {
    let f = Fixture::new(Scenario::SlowAttack).await;
    let room = f.open().await;
    room.submit(f.request("@all $negative_nancy --rounds 5 A plan to deploy requests."))
        .await;
    f.wait(|| f.state().is_some_and(|s| s.step_id.is_some()))
        .await;
    let r = room.submit(f.request("/stop")).await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait(|| {
        f.state()
            .is_some_and(|s| s.state == NegativeNancyStatus::Stopped)
    })
    .await;
    room.shutdown().await.unwrap();
    let db = f.db();
    let (held, unknown): (i64, i64) = db
        .query_row(
            "SELECT sum(reserved_micros),sum(unknown_calls) FROM spend_daily",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let attempt_holds: i64 = db
        .query_row(
            "SELECT coalesce(sum(amount_micros),0) FROM reservations WHERE attempt IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let plan_holds: i64 = db
        .query_row(
            "SELECT count(*) FROM reservations WHERE attempt IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let pending:i64=db.query_row("SELECT count(*) FROM work WHERE contest_id IS NOT NULL AND status IN ('queued','running')",[],|r|r.get(0)).unwrap();
    assert_eq!(held, attempt_holds);
    assert_eq!(plan_holds, 0);
    assert_eq!(pending, 0);
    // Calls cancelled before response headers have no receipt to reconcile. Their
    // already-admitted shares must stay held, rather than becoming spendable again.
    if held > 0 {
        assert!(unknown > 0);
    }
    let raw: String = db
        .query_row("SELECT plan_json FROM contests", [], |r| r.get(0))
        .unwrap();
    let plan: ContestPreflight = serde_json::from_str(&raw).unwrap();
    assert!(
        held <= squad_store::accounting::reservation_micros(plan.estimate.reserved_usd).unwrap()
    );
}
#[tokio::test]
async fn preflight_confirms_or_cancels_before_calls_and_cap_refusal_spends_nothing() {
    let mut f = Fixture::new(Scenario::Happy).await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = f.open().await;
    let r = room
        .submit(f.request("@all $negative_nancy --rounds 5 Release this plan."))
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(p),
        ..
    } = r
    else {
        panic!("{r:?}")
    };
    assert!(p.estimate.estimated_usd > 0.);
    assert!(p.estimate.reserved_usd >= p.estimate.estimated_usd);
    assert_eq!(p.estimate.model_calls, 31);
    assert!(f.fake.captured_bodies().await.is_empty());
    let r = room
        .submit(Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        })
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }));
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
    let mut f = Fixture::new(Scenario::Happy).await;
    f.config.budget.daily_max_usd = 0.02;
    let room = f.open().await;
    let r = room
        .submit(f.request("@all $negative_nancy --rounds 5 Release this plan."))
        .await;
    assert!(matches!(r, RequestResult::Rejected { .. }), "{r:?}");
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn free_room_estimate_reservation_and_spend_are_zero() {
    let (f, room, _) = run(1, Scenario::Free).await;
    let raw: String = f
        .db()
        .query_row("SELECT plan_json FROM contests", [], |r| r.get(0))
        .unwrap();
    let p: ContestPreflight = serde_json::from_str(&raw).unwrap();
    assert_eq!(p.estimate.estimated_usd, 0.);
    assert_eq!(p.estimate.reserved_usd, 0.);
    let spend: i64 = f
        .db()
        .query_row("SELECT sum(spent_micros) FROM spend_daily", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(spend, 0);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn rate_limit_wait_uses_tournament_deadline_credit_without_extra_attempts() {
    let (f, room, _) = run(1, Scenario::RateLimit).await;
    let credited:i64=f.db().query_row("SELECT coalesce(sum(json_extract(scheduling_meta,'$.tournamentWaitMs')),0) FROM work WHERE kind LIKE 'negative_nancy.%'",[],|r|r.get(0)).unwrap();
    assert!(credited >= 1000, "{credited}");
    let attempts:i64=f.db().query_row("SELECT count(*) FROM attempts a JOIN work w USING(work_id) WHERE w.kind LIKE 'negative_nancy.%'",[],|r|r.get(0)).unwrap();
    let bodies = f.fake.captured_bodies().await;
    let db = f.db();
    let mut q = db.prepare("SELECT w.kind,w.target,a.attempt,a.ended_at,a.reported_cost_micros,a.unresolved,w.scheduling_meta FROM attempts a JOIN work w USING(work_id) WHERE w.kind LIKE 'negative_nancy.%' ORDER BY a.rowid").unwrap();
    let rows = q.query_map([], |r| Ok(serde_json::json!({"kind":r.get::<_,String>(0)?,"target":r.get::<_,String>(1)?,"attempt":r.get::<_,u32>(2)?,"endedAt":r.get::<_,Option<String>>(3)?,"reportedCostMicros":r.get::<_,Option<i64>>(4)?,"unresolved":r.get::<_,i64>(5)?,"meta":r.get::<_,String>(6)?}))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
    eprintln!(
        "NANCY_ORDERED_SENDS {}",
        serde_json::json!({"httpBodies":bodies,"attempts":rows})
    );
    assert_eq!(attempts, 7);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn prose_over_limit_is_still_retained_and_labelled_after_one_reminder() {
    let (f, room, r) = run(1, Scenario::LongNonAnswer).await;
    assert_eq!(r.labelled_replies.len(), 6);
    assert!(
        r.labelled_replies
            .iter()
            .all(|s| s.split_whitespace().count() > 700)
    );
    assert_eq!(f.fake.captured_bodies().await.len(), 13);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn default_three_rounds_fit_a_128k_context_using_reason_digests() {
    let (f, room, r) = run(3, Scenario::SmallContext).await;
    assert_eq!(r.reasons.len(), 2);
    assert_eq!(f.fake.captured_bodies().await.len(), 19);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn missing_plan_path_is_refused_before_calls_or_reservation() {
    let f = Fixture::new(Scenario::Happy).await;
    let room = f.open().await;
    let missing = f._dir.path().join("missing-plan.md");
    let result = room
        .submit(f.request(&format!("@all $negative_nancy {}", missing.display())))
        .await;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("{result:?}")
    };
    assert!(error.text.as_str().contains("could not be found"));
    assert!(f.fake.captured_bodies().await.is_empty());
    let count: i64 = f
        .db()
        .query_row("SELECT count(*) FROM contests", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_rounds_reference_projection_excludes_its_concurrent_replies() {
    let (f, room, _) = run(1, Scenario::Happy).await;
    let db = f.db();
    let id = f.state().unwrap().contest_id;
    let first = squad_core::orchestrator::negative_nancy::collected_before(&db, id, 1).unwrap();
    assert!(first.is_empty());
    let after_revision =
        squad_core::orchestrator::negative_nancy::collected_before(&db, id, 3).unwrap();
    assert_eq!(after_revision.len(), 1);
    assert!(
        after_revision[0]
            .occurrences
            .iter()
            .all(|o| !o.after_revision)
    );
    assert_eq!(
        squad_core::orchestrator::negative_nancy::collected(&db, id)
            .unwrap()
            .len(),
        2
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn compact_report_names_findings_instead_of_internal_reason_ids() {
    let (_fixture, room, report) = run(1, Scenario::Happy).await;
    let compact = squad_core::export::negative_nancy::report_text(&report, false);
    let full = squad_core::export::negative_nancy::report_text(&report, true);
    for reason in &report.reasons {
        assert!(compact.contains(reason.title.as_str()));
        assert!(!compact.contains(reason.reason_id.as_str()));
        assert_eq!(compact.matches(reason.title.as_str()).count(), 1);
        assert!(full.contains(reason.reason_id.as_str()));
    }
    for disposition in &report.revision.dispositions {
        assert!(compact.contains(disposition.why.as_str()));
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn nancy_schema_repairs_publish_the_rejecting_check_before_retry() {
    let (f, room, _) = run(1, Scenario::UnknownDuplicate).await;
    let notices: i64 = f.db().query_row(
        "SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='NANCY_ATTACK_RETRY' AND json_extract(payload,'$.text') LIKE '%critique attempt 1 failed: unknown repeated reason; retrying attempt 2%'",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(notices, 6);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn nancy_preserves_existing_policy_copy_and_saved_grant_deadlines() {
    let (f, room, _) = run(1, Scenario::Happy).await;
    let db = f.db();
    let limits: i64 = db.query_row(
        "SELECT count(*) FROM events e JOIN work w ON w.work_id=json_extract(e.payload,'$.workId') WHERE e.kind='system.notice' AND w.kind LIKE 'negative_nancy.%' AND json_extract(e.payload,'$.code')='PROVIDER_LIMITS'",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(limits, 7);
    let deadlines: i64 = db.query_row("SELECT count(*) FROM work WHERE kind LIKE 'negative_nancy.%' AND execution_deadline IS NOT NULL", [], |row| row.get(0)).unwrap();
    assert_eq!(deadlines, 7);
    let mut notices = db.prepare("SELECT w.kind,json_extract(e.payload,'$.text') FROM events e JOIN work w ON w.work_id=json_extract(e.payload,'$.workId') WHERE e.kind='system.notice' AND w.kind LIKE 'negative_nancy.%' AND json_extract(e.payload,'$.code')='PROVIDER_LIMITS'").unwrap();
    for row in notices
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
    {
        let (kind, text) = row.unwrap();
        let tokens = if kind == "negative_nancy.attack" {
            2048
        } else {
            8192
        };
        let expected = squad_agents::openrouter::DeadlineClass::TournamentEntry {
            visible_tokens: tokens,
        }
        .footer(false);
        assert_eq!(
            text, expected,
            "use the existing policy footer without inventing a generation cap"
        );
    }
    let oversized: i64 = db.query_row(
        "SELECT count(*) FROM work w JOIN attempts a USING(work_id) WHERE w.kind LIKE 'negative_nancy.%' AND (julianday(w.execution_deadline)-julianday(a.started_at))*86400>181",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(oversized, 0);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn nancy_cost_receipt_wait_is_named_without_regenerating_finished_answers() {
    let f = Fixture::new(Scenario::MissingCost).await;
    Mock::given(method("GET")).and(path("/api/v1/generation"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":{"native_tokens_prompt":11,"native_tokens_completion":17,"total_cost":0.0}})).set_delay(Duration::from_millis(30)))
        .mount(&f.fake.server).await;
    let room = f.open().await;
    room.submit(f.request(
        "@all $negative_nancy --rounds 1 All requests are accepted without authentication.",
    ))
    .await;
    f.wait(|| {
        f.state()
            .is_some_and(|s| s.state == NegativeNancyStatus::Complete)
    })
    .await;
    let db = f.db();
    let count = |code: &str| {
        db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')=?",[code],|r|r.get::<_,i64>(0)).unwrap()
    };
    assert_eq!(count("COST_RECEIPT_WAIT"), 7);
    assert_eq!(count("COST_RECEIPT_DONE"), 7);
    let calls = f.fake.captured_bodies().await;
    assert_eq!(
        calls.iter().filter(|b| b["stream"] == true).count(),
        7,
        "receipt lookup must not repeat a generation"
    );
    room.shutdown().await.unwrap();
}
