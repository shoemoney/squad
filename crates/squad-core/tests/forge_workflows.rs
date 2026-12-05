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
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 20.;
        config.budget.debate_confirm_usd = 100.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        let paused = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers {
                paused: paused.clone(),
                scenario,
                report_calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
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
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    fn assert_ledger(&self) {
        ledger::assert_ledger(&self.db(), 0);
    }
    async fn wait(&self, check: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(15),
            "forge_workflows.rs::wait committed progress",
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
            let state = db
                .query_row("SELECT state_json FROM contests", [], |r| {
                    r.get::<_, String>(0)
                })
                .unwrap_or_default();
            panic!("{timeout}; {rows:?} state {state}")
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

#[derive(Clone, Copy)]
enum Scenario {
    Happy,
    NoFusions,
    DraftQuorum,
    BallotQuorum,
    JudgeFail,
    RepairFusion,
    OneFusion,
    Original,
    InterruptedDraft,
    IdlessDraft,
    OverbilledDraft,
    InterruptedJudge,
    SlowDraft,
    SlowRank,
    SlowFuse,
    SlowJudge,
}
#[derive(Clone)]
struct Answers {
    paused: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    scenario: Scenario,
    report_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
fn authorized(user: &str) -> serde_json::Value {
    let start = user.find("Authorized input: ").unwrap() + "Authorized input: ".len();
    serde_json::Deserializer::from_str(&user[start..])
        .into_iter::<serde_json::Value>()
        .next()
        .unwrap()
        .unwrap()
}
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        let d = authorized(user);
        let stage = if d.get("candidates").is_some() {
            "judge"
        } else if d.get("maxWords").is_some() {
            "fuse"
        } else if d.get("drafts").is_some() {
            "rank"
        } else {
            "draft"
        };
        if matches!(self.scenario, Scenario::IdlessDraft) && stage == "draft" {
            return raw_sse(event(serde_json::json!({
                "choices":[{"index":0,"delta":{"content":"An interrupted draft without a generation identifier."},"finish_reason":null}]
            })));
        }
        if matches!(self.scenario, Scenario::InterruptedJudge) && stage == "judge" {
            return ResponseTemplate::new(500)
                .set_body_json(serde_json::json!({"usage":{"cost":0}}));
        }
        if (matches!(self.scenario, Scenario::InterruptedDraft) && stage == "draft")
            || (matches!(self.scenario, Scenario::NoFusions) && stage == "fuse")
            || (matches!(self.scenario, Scenario::DraftQuorum)
                && stage == "draft"
                && !body["model"].as_str().unwrap().ends_with(['0', '1']))
            || (matches!(self.scenario, Scenario::BallotQuorum)
                && stage == "rank"
                && !body["model"].as_str().unwrap().ends_with('0'))
            || (matches!(self.scenario, Scenario::JudgeFail) && stage == "judge")
        {
            return streaming("{}", "stop");
        }
        let value = match stage {
            "draft" => {
                serde_json::json!({"body":format!("Deliverable {} with a careful useful sentence and a final recommendation.",body["model"].as_str().unwrap().chars().last().unwrap())})
            }
            "rank" => {
                let labels = d["labels"].as_array().unwrap();
                serde_json::json!({"ranking":labels,"notes":labels.iter().map(|l|serde_json::json!({"label":l,"steal":"Clear opening","fatalFlaw":null})).collect::<Vec<_>>()})
            }
            "fuse" => {
                let count = self
                    .report_calls
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let over = (matches!(self.scenario, Scenario::RepairFusion) && count == 0)
                    || (matches!(self.scenario, Scenario::OneFusion) && count.is_multiple_of(2));
                serde_json::json!({"body":if over{"too long ".repeat(100)}else{"Fused deliverable with the best opening.".into()},"provenance":[{"element":"Opening","sourceLabels":[d["labels"][0]]}],"handledFlaws":[]})
            }
            "judge" => {
                let mut labels = d["labels"].as_array().unwrap().clone();
                if matches!(self.scenario, Scenario::Original) {
                    let original = d["candidates"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .find(|(_, b)| b.as_str().unwrap().starts_with("Deliverable"))
                        .unwrap()
                        .0;
                    labels.sort_by_key(|l| l.as_str() != Some(original));
                } else {
                    let fusion = d["candidates"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .find(|(_, b)| b.as_str().unwrap().starts_with("Fused"))
                        .unwrap()
                        .0;
                    labels.sort_by_key(|l| l.as_str() != Some(fusion));
                }
                serde_json::json!({"ranking":labels,"reasons":labels.iter().map(|l|serde_json::json!({"label":l,"reason":"Coherent and direct"})).collect::<Vec<_>>(),"seamIssues":[]})
            }
            _ => unreachable!(),
        };
        if matches!(self.scenario, Scenario::OverbilledDraft) && stage == "draft" {
            let model = body["model"].as_str().unwrap();
            let cost = if model.ends_with('0') { 3.0 } else { 0.000045 };
            return raw_sse(format!(
                "{}data: [DONE]\n\n",
                event(serde_json::json!({
                    "id":format!("overbill-{model}"), "model":model,
                    "choices":[{"index":0,"delta":{"content":value.to_string()},"finish_reason":"stop"}],
                    "usage":{"prompt_tokens":12,"completion_tokens":3,"cost":cost}
                }))
            ));
        }
        let result = streaming(&value.to_string(), "stop");
        if matches!(
            (self.scenario, stage),
            (Scenario::SlowDraft, "draft")
                | (Scenario::SlowRank, "rank")
                | (Scenario::SlowFuse, "fuse")
                | (Scenario::SlowJudge, "judge")
        ) {
            self.paused
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            result.set_delay(Duration::from_millis(600))
        } else {
            result
        }
    }
}
const BRIEF: &str = "@all $forge Write a concise announcement -- Keep it direct";
fn terminal(f: &Fixture) -> bool {
    f.db()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM contests WHERE kind='forge' AND active=0)",
            [],
            |r| r.get(0),
        )
        .unwrap()
}
fn report(f: &Fixture) -> forge::ForgeReport {
    let raw: String = f
        .db()
        .query_row(
            "SELECT body FROM contest_artifacts WHERE artifact_kind='forge.report'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    serde_json::from_str(&raw).unwrap()
}
async fn run(s: Scenario) -> Fixture {
    controlled_run(s, None, false).await
}
#[tokio::test]
async fn six_members_fifteen_calls_thirty_one_attempts_blind_and_exact_winner() {
    let f = run(Scenario::Happy).await;
    let r = report(&f);
    assert_eq!(r.reason, "fusion_won");
    assert_eq!(r.body, "Fused deliverable with the best opening.");
    let db = f.db();
    let calls: i64 = db
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(calls, 15);
    let reserved: i64 = db
        .query_row(
            "SELECT json_extract(plan_json,'$.settings.reservedAttempts') FROM contests",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reserved, 31);
    let remaining: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(remaining, 0);
    let contest: ContestId = db
        .query_row("SELECT contest_id FROM contests", [], |r| {
            r.get::<_, String>(0)
        })
        .unwrap()
        .parse()
        .unwrap();
    let snapshot = squad_core::export::ExportSnapshot {
        events: squad_store::forge::events(&db, contest).unwrap(),
        ..Default::default()
    };
    let exported = squad_core::export::forge::render(&snapshot, contest).unwrap();
    for text in [
        &r.body,
        "forge.draft",
        "forge.rank",
        "forge.fuse",
        "forge.judge",
        "Ballot label maps",
    ] {
        assert!(exported.contains(text));
    }
    assert!(!exported.contains("repairSystem"));
    let mut q=db.prepare("SELECT w.target,i.input_json FROM forge_inputs i JOIN work w USING(work_id) WHERE w.kind='forge.rank'").unwrap();
    for row in q
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .unwrap()
    {
        let (target, raw) = row.unwrap();
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let idx = target.trim_start_matches("member");
        assert!(
            !v["data"]["drafts"]
                .to_string()
                .contains(&format!("Deliverable {idx} "))
        );
    }
    for body in f.fake.captured_bodies().await {
        let messages = body["messages"].to_string();
        for n in &f.config.agents {
            assert!(!messages.contains(n.nick.as_str()));
            assert!(!messages.contains(&n.model));
            assert!(!messages.contains(&n.persona));
        }
        let d = authorized(body["messages"][1]["content"].as_str().unwrap());
        if let Some(c) = d.get("candidates") {
            assert_eq!(c.as_object().unwrap().len(), 3);
            assert!(d.get("identities").is_none());
        }
    }
}
#[tokio::test]
async fn no_fusions_skips_judge() {
    let f = run(Scenario::NoFusions).await;
    assert_eq!(report(&f).reason, "no_fusion");
    let n: i64 = f
        .db()
        .query_row(
            "SELECT COUNT(*) FROM work WHERE kind='forge.judge'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 0);
}
#[tokio::test]
async fn quorum_and_judge_exhaustion_are_explicit() {
    for (s, reason) in [
        (Scenario::DraftQuorum, "insufficient_drafts"),
        (Scenario::BallotQuorum, "insufficient_ballots"),
        (Scenario::JudgeFail, "judge_failed"),
    ] {
        let f = run(s).await;
        let r: String = f
            .db()
            .query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(r, reason);
    }
}
#[tokio::test]
async fn fusion_overrun_is_repaired_once() {
    let f = run(Scenario::RepairFusion).await;
    assert_eq!(report(&f).reason, "fusion_won");
    assert!(f.fake.captured_bodies().await.iter().any(|b| {
        b["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("Lmax")
    }));
    let calls: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(calls, 16);
}
#[tokio::test]
async fn original_winner_is_byte_identical() {
    let f = run(Scenario::Original).await;
    let r = report(&f);
    assert_eq!(r.reason, "original_won");
    let ds = squad_store::forge::artifacts(
        &f.db(),
        f.db()
            .query_row("SELECT contest_id FROM contests", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap()
            .parse()
            .unwrap(),
        "forge.draft",
    )
    .unwrap();
    assert_eq!(
        ds.iter().find(|(n, _)| n == &r.winner).unwrap().1["body"]
            .as_str()
            .unwrap(),
        r.body
    );
}
#[tokio::test]
async fn full_room_completes_with_fifteen_blind_calls() {
    let mut f = Fixture::scenario(6, Scenario::Happy).await;
    for (agent, name) in f
        .config
        .agents
        .iter_mut()
        .zip(["claude", "fable", "openai", "gemini", "grok", "muse"])
    {
        agent.nick = nick(name);
    }
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(&f.config, BRIEF)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| terminal(&f)).await;
    assert_eq!(report(&f).reason, "fusion_won");
    assert_eq!(report(&f).body, "Fused deliverable with the best opening.");
    let requests = f.fake.captured_bodies().await;
    assert_eq!(requests.len(), 15);
    for request in requests {
        let messages = request["messages"].to_string();
        for member in &f.config.agents {
            assert!(!messages.contains(member.nick.as_str()));
            assert!(!messages.contains(&member.model));
            assert!(!messages.contains(&member.persona));
        }
        // This literal is present in the default judge identity header even
        // when a fixture uses a different roster and anonymous placeholders.
        assert!(!messages.contains("@fable"));
    }
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

fn private_maps(f: &Fixture) -> Vec<(String, String)> {
    f.db()
        .prepare("SELECT scope_key,map_json FROM contest_private_maps ORDER BY scope_key")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn accepted_work(f: &Fixture) -> Vec<String> {
    f.db()
        .prepare("SELECT work_id FROM work WHERE status='completed' ORDER BY work_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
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
    let funded = |db: &rusqlite::Connection| {
        unknown
            .iter()
            .map(|(id, _)| unknown_exposure::unresolved_holds(db, id))
            .collect::<Vec<_>>()
    };
    let holds = funded(&db);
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
    for (id, raw) in &unknown {
        assert_eq!(
            db.query_row("SELECT error_json FROM work WHERE work_id=?", [id], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            *raw,
            "Stop retains original uncertainty"
        );
    }
    assert_eq!(funded(&db), holds, "Stop retains unknown holds");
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
async fn restart_and_stop_fence_each_provider_state() {
    for scenario in [
        Scenario::SlowDraft,
        Scenario::SlowRank,
        Scenario::SlowFuse,
        Scenario::SlowJudge,
    ] {
        let f = Fixture::scenario(6, scenario).await;
        let room = f.open(OpenMode::Interactive).await;
        assert!(matches!(
            room.submit(request(&f.config, BRIEF)).await,
            RequestResult::Accepted { .. }
        ));
        let desired = match scenario {
            Scenario::SlowDraft => "forge.draft",
            Scenario::SlowRank => "forge.rank",
            Scenario::SlowFuse => "forge.fuse",
            _ => "forge.judge",
        };
        f.wait(|| {
            f.db()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM work WHERE kind=? AND status='running')",
                    [desired],
                    |r| r.get(0),
                )
                .unwrap()
        })
        .await;
        // Phase/Running alone does not prove the provider accepted a request.
        f.wait(|| f.paused.load(std::sync::atomic::Ordering::SeqCst) > 0)
            .await;
        room.shutdown().await.unwrap();
        let maps_before = private_maps(&f);
        let accepted_before = accepted_work(&f);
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
            f.wait(|| terminal(&f)).await;
            assert_eq!(report(&f).reason, "fusion_won");
        }
        let maps_after = private_maps(&f);
        for entry in &maps_before {
            assert!(maps_after.contains(entry), "committed label map changed");
        }
        let accepted_after = accepted_work(&f);
        for id in accepted_before {
            assert!(accepted_after.contains(&id), "accepted work was replaced");
        }
        let duplicates:i64=f.db().query_row("SELECT COUNT(*) FROM (SELECT target,kind,COUNT(*) n FROM work GROUP BY target,kind HAVING n>1)",[],|r|r.get(0)).unwrap();
        assert_eq!(duplicates, 0);
        assert!(!maps_before.is_empty());
        room.shutdown().await.unwrap();
        let f = Fixture::scenario(6, scenario).await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(request(&f.config, BRIEF)).await;
        f.wait(|| {
            f.db()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM work WHERE kind=? AND status='running')",
                    [desired],
                    |r| r.get(0),
                )
                .unwrap()
        })
        .await;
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
        f.wait(|| terminal(&f)).await;
        tokio::time::sleep(Duration::from_millis(700)).await;
        let r: String = f
            .db()
            .query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(r, "stopped");
        room.shutdown().await.unwrap();
    }
}

// Owned runtime integration uses the same scoped readers and acknowledged router
// ingress while bypassing the shared outer JudgeExecutor gate (see docs/modes/forge.md).
struct Submitter {
    router: std::sync::Arc<std::sync::Mutex<squad_core::router::Router>>,
    owner: ExecutorKey,
}
impl ExecutorSubmit for Submitter {
    fn submit(&self, r: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            self.router
                .lock()
                .unwrap()
                .process(
                    Request::Internal(InternalRequest::Executor(r)),
                    Some(self.owner.clone()),
                )
                .unwrap()
                .result
        })
    }
}
struct UnusedRenderer;
impl PromptRenderer for UnusedRenderer {
    fn render(&self, _: &PromptRef, _: &BTreeMap<String, String>) -> Result<String, ReaderError> {
        Err(ReaderError::Forbidden)
    }
}
async fn controlled_run(s: Scenario, stop: Option<WorkKind>, recover: bool) -> Fixture {
    let f = Fixture::scenario(6, s).await;
    std::fs::create_dir_all(&f.config.data_dir).unwrap();
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let config = f.config.clone();
    let roster = config
        .agents
        .iter()
        .map(|a| a.nick.clone())
        .collect::<Vec<_>>();
    let bindings = config
        .agents
        .iter()
        .map(|a| {
            (
                a.nick.to_string(),
                ExecutorBinding {
                    model: a.model.parse().unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: config.judge.model.parse().unwrap(),
                effort: constants::NEW_MODE_JUDGE_REASONING_EFFORT,
            },
        )))
        .collect::<BTreeMap<_, _>>();
    let models = bindings.clone();
    store.call(move|db|{for b in models.values(){db.execute("INSERT INTO catalog VALUES (?,1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[\"reasoning\"]','2026-11-26T00:00:00Z')",[b.model.as_str()])?;}Ok(())}).unwrap();
    let id = EventId::new();
    let parsed = ParsedInput::Forge {
        input: parser::ConversationalInput {
            raw: BRIEF.into(),
            quote: vec![],
            variable_updates: vec![],
        },
        participants: roster.clone(),
        brief: "Write a concise announcement".into(),
        constraints: Some("Keep it direct".into()),
    };
    let input = UserMessageInput {
        tournament_entry_tokens: None,
        message_id: MessageId::new(),
        text: BRIEF.parse().unwrap(),
        quote: None,
        reply_to: None,
    };
    let b = bindings.clone();
    let conf = config.clone();
    store
        .commit(id, "fixture".into(), id.to_string(), move |tx, g| {
            squad_core::router::forge::prepare(
                tx,
                g,
                id,
                &input,
                &parsed,
                &squad_core::router::NewModeAdmission {
                    bindings: &b,
                    config: Some(&conf),
                    daily_max: 200_000_000,
                    confirmation_threshold: 100.,
                    preconfirmed: true,
                },
            )
        })
        .unwrap();
    let router = std::sync::Arc::new(std::sync::Mutex::new(
        squad_core::router::Router::new(store.clone(), roster, bindings, 200_000_000).unwrap(),
    ));
    let pack = squad_core::prompts::PromptPack::embedded().unwrap();
    let client = OpenRouterClient::new(&f.fake.base_url(), "fake-key").unwrap();
    for _ in 0..32 {
        squad_core::orchestrator::forge::drive(&mut router.lock().unwrap()).unwrap();
        if terminal(&f) {
            break;
        }
        if recover {
            let before = store
                .call(|db| {
                    let mut q = db.prepare(
                        "SELECT scope_key,map_json FROM contest_private_maps ORDER BY scope_key",
                    )?;
                    Ok(
                        q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                            .collect::<rusqlite::Result<Vec<_>>>()?,
                    )
                })
                .unwrap();
            squad_core::router::recovery::recover_on_open_mode(
                &store,
                OpenMode::Interactive,
                chrono::Utc::now(),
            )
            .unwrap();
            let after = store
                .call(|db| {
                    let mut q = db.prepare(
                        "SELECT scope_key,map_json FROM contest_private_maps ORDER BY scope_key",
                    )?;
                    Ok(
                        q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                            .collect::<rusqlite::Result<Vec<_>>>()?,
                    )
                })
                .unwrap();
            assert_eq!(before, after);
        }
        let ids = store
            .call(|db| {
                let mut q =
                    db.prepare("SELECT work_id FROM work WHERE status='queued' ORDER BY rowid")?;
                Ok(q.query_map([], |r| r.get::<_, String>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?)
            })
            .unwrap();
        for id in ids {
            let w: WorkId = id.parse().unwrap();
            let grant = store
                .call(move |db| {
                    let work = squad_store::work::template(db, w)?.unwrap().0;
                    let owner = match work.target {
                        Target::Member(n) => ExecutorKey::Member(n),
                        Target::Judge => ExecutorKey::Case(work.case_id.unwrap()),
                    };
                    squad_store::leases::claim(db, w, &owner, chrono::Utc::now(), None)
                })
                .unwrap()
                .unwrap();
            let reader = std::sync::Arc::new(squad_store::readers::ScopedReaders::new(
                store.clone(),
                grant.owner.clone(),
                grant.epoch,
            ));
            let (_, mailbox) = tokio::sync::mpsc::channel(1);
            let context = AgentContext {
                executor: grant.owner.clone(),
                mailbox,
                history: reader.clone(),
                work: reader,
                submit: std::sync::Arc::new(Submitter {
                    router: router.clone(),
                    owner: grant.owner.clone(),
                }),
                render: std::sync::Arc::new(UnusedRenderer),
                cancel: tokio_util::sync::CancellationToken::new(),
            };
            // Match the live native worker: the renderer prices the complete
            // immutable request and starts its ordinal once. Only intentional
            // before-execute Stop/interruption checkpoints admit here.
            let interrupted_final = (matches!(s, Scenario::InterruptedDraft)
                && grant.work.kind == WorkKind::ForgeDraft
                && grant.work.attempt == 2)
                || (matches!(s, Scenario::InterruptedJudge)
                    && grant.work.kind == WorkKind::ForgeJudge
                    && grant.work.attempt == 3);
            let grant = if interrupted_final || stop.as_ref() == Some(&grant.work.kind) {
                squad_agents::worker::start_attempt(&context, &grant, grant.work.attempt)
                    .await
                    .unwrap()
            } else {
                grant
            };
            if interrupted_final {
                // This harness has durably admitted the final ordinal, but
                // deliberately interrupts before execute: no POST for this
                // ordinal is claimed. Admission alone preserves uncertainty.
                let calls_before = f.fake.captured_bodies().await.len();
                let attempts_before: i64 = f
                    .db()
                    .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
                    .unwrap();
                let work_before: i64 = f
                    .db()
                    .query_row("SELECT COUNT(*) FROM work", [], |r| r.get(0))
                    .unwrap();
                let completed_before:Vec<(String,i64,String,Option<i64>)>=f.db().prepare("SELECT work_id,attempt,outcome,reported_cost_micros FROM attempts WHERE outcome='completed' ORDER BY work_id,attempt").unwrap().query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap().collect::<Result<_,_>>().unwrap();
                store
                    .call(|db| squad_store::leases::recover(db, true, chrono::Utc::now()))
                    .unwrap();
                squad_core::router::recovery::recover_on_open_mode(
                    &store,
                    OpenMode::Interactive,
                    chrono::Utc::now(),
                )
                .unwrap();
                let db = f.db();
                let (status,unknown,error):(String,bool,String)=db.query_row("SELECT status,json_extract(scheduling_meta,'$.resultUnknown'),error_json FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
                assert_eq!((status.as_str(), unknown), ("failed", true));
                let failure: ErrorPayload = serde_json::from_str(&error).unwrap();
                assert_eq!(
                    failure.code,
                    ErrorCode::PROVIDER_ERROR,
                    "a missing result is not an elapsed deadline or an invalid repaired output"
                );
                let menu = failure
                    .recovery
                    .expect("unknown final ordinal exposes labelled recovery");
                assert_eq!(menu.details["automaticResubmission"], false);
                assert!(
                    menu.options
                        .iter()
                        .any(|o| o.selected && o.label.contains("recommended"))
                );
                assert!(
                    menu.options
                        .iter()
                        .any(|o| o.draft.as_deref() == Some("/stop")
                            && o.action == RecoveryAction::Submit)
                );
                let held:i64=db.query_row("SELECT COUNT(*) FROM attempts a JOIN reservations r ON r.work_id=a.work_id AND r.attempt=a.attempt WHERE a.work_id=? AND a.attempt=? AND a.unresolved=1 AND a.reported_cost_micros IS NULL AND a.settled_cost_micros IS NULL AND r.amount_micros>0",rusqlite::params![grant.work.work_id.to_string(),grant.work.attempt],|r|r.get(0)).unwrap();
                assert_eq!(
                    held, 1,
                    "the one durable final start retains its possible cost despite no fixture POST"
                );
                let reservation: i64 = db
                    .query_row(
                        "SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=?",
                        rusqlite::params![grant.work.work_id.to_string(), grant.work.attempt],
                        |r| r.get(0),
                    )
                    .unwrap();
                drop(db);
                let result = router
                    .lock()
                    .unwrap()
                    .process(
                        Request::Stop {
                            request_id: EventId::new(),
                            target: None,
                        },
                        None,
                    )
                    .unwrap();
                assert!(matches!(result.result, RequestResult::Accepted { .. }));
                let db = f.db();
                assert_eq!(
                    db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
                        .unwrap(),
                    attempts_before
                );
                assert_eq!(
                    db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))
                        .unwrap(),
                    work_before
                );
                assert_eq!(
                    db.query_row(
                        "SELECT error_json FROM work WHERE work_id=?",
                        [grant.work.work_id.to_string()],
                        |r| r.get::<_, String>(0)
                    )
                    .unwrap(),
                    error,
                    "Stop preserves original uncertainty cause"
                );
                assert_eq!(
                    db.query_row(
                        "SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=?",
                        rusqlite::params![grant.work.work_id.to_string(), grant.work.attempt],
                        |r| r.get::<_, i64>(0)
                    )
                    .unwrap(),
                    reservation,
                    "Stop does not forgive unknown cost"
                );
                let completed_after:Vec<(String,i64,String,Option<i64>)>=db.prepare("SELECT work_id,attempt,outcome,reported_cost_micros FROM attempts WHERE outcome='completed' ORDER BY work_id,attempt").unwrap().query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap().collect::<Result<_,_>>().unwrap();
                assert_eq!(
                    completed_after, completed_before,
                    "prior known invalid-output/HTTP receipts remain immutable"
                );
                assert_eq!(
                    db.query_row(
                        "SELECT COUNT(*) FROM work WHERE status IN('queued','running')",
                        [],
                        |r| r.get::<_, i64>(0)
                    )
                    .unwrap(),
                    0
                );
                assert_eq!(
                    f.fake.captured_bodies().await.len(),
                    calls_before,
                    "recovery and explicit Stop send no new request"
                );
                assert!(terminal(&f));
                f.assert_ledger();
                return f;
            }
            if stop.as_ref() == Some(&grant.work.kind) {
                let result = router
                    .lock()
                    .unwrap()
                    .process(
                        Request::Stop {
                            request_id: EventId::new(),
                            target: None,
                        },
                        None,
                    )
                    .unwrap();
                assert!(matches!(result.result, RequestResult::Accepted { .. }));
                let stale = router
                    .lock()
                    .unwrap()
                    .process(
                        Request::Internal(InternalRequest::Executor(ExecutorRequest::Result {
                            work_id: grant.work.work_id,
                            attempt: grant.work.attempt,
                            fence: grant.fence,
                            epoch: grant.epoch,
                            output: EnvelopePayload::ContestArtifact(ContestArtifact {
                                kind: Some(ContestKind::Forge),
                                round: Some(0),
                                actor: Some(Actor::System),
                                audience: Some(ArtifactAudience::Human),
                                body: Some(serde_json::json!({"body":"late"})),
                                contest_id: grant.work.contest_id.unwrap(),
                                step_id: grant.work.step_id.unwrap(),
                                artifact_kind: "forge.draft".parse().unwrap(),
                                work_id: Some(grant.work.work_id),
                                source_refs: vec![],
                                data: serde_json::json!({}),
                            }),
                        })),
                        Some(grant.owner.clone()),
                    )
                    .unwrap_err();
                assert!(
                    matches!(
                        stale,
                        squad_store::StoreError::Domain(ErrorCode::STALE_WORK_ATTEMPT, _)
                    ),
                    "{stale:?}"
                );
                f.assert_ledger();
                return f;
            }
            squad_core::runtime::forge::execute(
                &context,
                &grant,
                &client,
                &pack,
                &config,
                tokio_util::sync::CancellationToken::new(),
            )
            .await
            .unwrap();
        }
    }
    assert!(terminal(&f));
    f.assert_ledger();
    f
}

#[tokio::test]
async fn second_fusion_overrun_leaves_one_candidate() {
    let f = run(Scenario::OneFusion).await;
    let r = report(&f);
    assert_eq!(r.reason, "fusion_won");
    assert_eq!(r.verdict.unwrap().ranking.len(), 2);
    assert_eq!(r.skipped.len(), 1);
    let n: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM mode_repairs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn owned_stop_fences_late_results_at_each_provider_phase() {
    for kind in [
        WorkKind::ForgeDraft,
        WorkKind::ForgeRank,
        WorkKind::ForgeFuse,
        WorkKind::ForgeJudge,
    ] {
        let f = controlled_run(Scenario::Happy, Some(kind), false).await;
        let reason: String = f
            .db()
            .query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(reason, "stopped");
    }
}
#[tokio::test]
async fn owned_recovery_preserves_labels_tally_and_accepted_work() {
    let f = controlled_run(Scenario::Happy, None, true).await;
    assert_eq!(report(&f).reason, "fusion_won");
    let n: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 15);
}

#[tokio::test]
async fn interrupted_last_attempt_settles_without_an_immortal_queue() {
    for s in [Scenario::InterruptedDraft, Scenario::InterruptedJudge] {
        let f = run(s).await;
        let r: String = f
            .db()
            .query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            r, "stopped",
            "explicit Stop preserves the unresolved attempt without automatic resend"
        );
        let queued: i64 = f
            .db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(queued, 0);
    }
}

#[tokio::test]
async fn paid_fixed_plan_ignores_caller_preconfirmation_until_exact_plan_review() {
    for supplied in [false, true] {
        let mut f = Fixture::scenario(6, Scenario::Happy).await;
        f.config.budget.debate_confirm_usd = 0.0;
        let room = f.open(OpenMode::Interactive).await;
        let Request::UserMessage { input, parsed, .. } = request(&f.config, BRIEF) else {
            panic!("expected a parsed Forge request")
        };
        let result = room
            .submit(Request::UserMessage {
                input,
                parsed,
                preconfirmed: supplied,
            })
            .await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(quote),
            ..
        } = result
        else {
            panic!("preconfirmed={supplied}: exact quote review required; got {result:?}")
        };
        assert_eq!(quote.kind, ContestKind::Forge);
        assert!(quote.estimate.reserved_usd > 0.0);
        let db = f.db();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            db.query_row(
                "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        assert!(f.fake.captured_bodies().await.is_empty());
        let approved = room
            .submit(Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: quote.contest_id,
                plan_id: quote.plan_id,
            })
            .await;
        assert!(
            matches!(approved, RequestResult::Accepted { .. }),
            "{approved:?}"
        );
        f.wait(|| {
            !f.db()
                .query_row(
                    "SELECT active FROM contests WHERE contest_id=?",
                    [quote.contest_id.to_string()],
                    |row| row.get::<_, bool>(0),
                )
                .unwrap()
        })
        .await;
        assert!(!f.fake.captured_bodies().await.is_empty());
        room.shutdown().await.unwrap();
    }
}
#[tokio::test]
async fn paid_forge_reviews_the_reserved_ceiling_when_its_forecast_fits() {
    let mut forecast = Fixture::scenario(6, Scenario::Happy).await;
    forecast.config.budget.debate_confirm_usd = 0.0;
    let room = forecast.open(OpenMode::OneShot).await;
    let result = room
        .submit_commit_only(request(&forecast.config, BRIEF))
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(quote),
        ..
    } = result
    else {
        panic!("expected a paid Forge quote: {result:?}")
    };
    let expected = quote.estimate.estimated_usd;
    let ceiling = quote.estimate.reserved_usd;
    assert!(0.0 < expected && expected < ceiling);
    let threshold = (expected + ceiling) / 2.0;
    assert!(expected < threshold && threshold < ceiling);
    room.shutdown().await.unwrap();

    let mut f = Fixture::scenario(6, Scenario::Happy).await;
    f.config.budget.debate_confirm_usd = threshold;
    let room = f.open(OpenMode::Interactive).await;
    let result = room.submit(request(&f.config, BRIEF)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(quote),
        ..
    } = result
    else {
        panic!("Forge reserved ceiling requires review: {result:?}")
    };
    assert!(quote.estimate.estimated_usd < threshold);
    assert!(quote.estimate.reserved_usd > threshold);
    let (work,reserved): (i64,i64) = f.db().query_row(
        "SELECT (SELECT COUNT(*) FROM work),(SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)",
        [], |row| Ok((row.get(0)?,row.get(1)?))
    ).unwrap();
    assert_eq!((work, reserved), (0, 0));
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn forge_plan_confirmation_persists_the_reviewed_ceiling() {
    let mut f = Fixture::scenario(6, Scenario::Happy).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::OneShot).await;
    let result = room.submit_commit_only(request(&f.config, BRIEF)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(quote),
        ..
    } = result
    else {
        panic!("expected a paid Forge review: {result:?}");
    };
    let expected =
        squad_store::accounting::reservation_micros(quote.estimate.reserved_usd).unwrap();
    assert!(expected > 0);
    let result = room
        .submit_commit_only(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: quote.contest_id,
            plan_id: quote.plan_id,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let (cap, reserved): (Option<i64>, i64) = f.db().query_row(
        "SELECT json_extract(c.plan_json,'$.settings.remainingBudgetCapMicros'), r.amount_micros
         FROM contests c JOIN reservations r ON r.contest_id=c.contest_id AND r.plan_id=c.plan_id
         WHERE c.contest_id=?",
        [quote.contest_id.to_string()],
        |row| Ok((row.get(0)?,row.get(1)?)),
    ).unwrap();
    assert_eq!(reserved, expected);
    assert_eq!(cap, Some(expected));
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn forge_quote_above_the_caller_ceiling_reports_the_typed_refusal() {
    let f = Fixture::scenario(6, Scenario::Happy).await;
    let room = f.open(OpenMode::OneShot).await;
    let Request::UserMessage { input, parsed, .. } = request(&f.config, BRIEF) else {
        panic!("fixture uses a canonical Forge request");
    };
    let preview = Request::ContestPreview {
        input,
        parsed,
        material: "Write a concise announcement.".into(),
        focus: None,
    };
    let quote = room.quote_contest(preview.clone(), None).await.unwrap();
    let error = room
        .quote_contest(preview, Some(quote.maximum_micros - 1))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::COST_EXCEEDED_APPROVAL);
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn unknown_forge_releases_only_the_unused_plan_pool() {
    let mut f = Fixture::scenario(6, Scenario::IdlessDraft).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::Interactive).await;
    let result = room.submit(request(&f.config, BRIEF)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("expected a reviewed Forge run: {result:?}");
    };
    let result = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.db().query_row(
        "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key='resultUnknown')",
        [plan.contest_id.to_string()], |r| r.get::<_,bool>(0)
    ).unwrap()).await;
    // The pause commits before every peer has finished its already-running
    // worker. Let each peer settle or release its refused preparation first.
    f.wait(|| {
        f.db()
            .query_row(
                "SELECT NOT EXISTS(SELECT 1 FROM work
            WHERE contest_id=?1 AND kind='forge.draft' AND status='running')
          AND NOT EXISTS(SELECT 1 FROM admission_starts s
            JOIN work w ON w.work_id=s.generation_work_id
            WHERE w.contest_id=?1 AND s.state='prepared')",
                [plan.contest_id.to_string()],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
    })
    .await;
    let ledger: (i64, i64, i64, i64) = f.db().query_row(
        "SELECT
            (SELECT amount_micros FROM reservations WHERE reservation_id=?),
            (SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily),
            (SELECT COALESCE(SUM(amount_micros),0) FROM admission_starts WHERE state IN ('sending','unknown')),
            (SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily)",
        [format!("plan:{}", plan.plan_id)],
        |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
    ).unwrap();
    assert!(ledger.2 > 0 && ledger.3 > 0, "{ledger:?}");
    assert_eq!(
        (ledger.0, ledger.1),
        (0, ledger.2),
        "only confirmed physical exposure stays held"
    );
    let posts = f.fake.captured_bodies().await;
    assert!(!posts.is_empty());
    assert!(posts.iter().all(|body| {
        authorized(body["messages"][1]["content"].as_str().unwrap())
            .get("drafts")
            .is_none()
    }));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn approved_forge_overbill_blocks_every_later_stage_send() {
    let mut f = Fixture::scenario(6, Scenario::OverbilledDraft).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::Interactive).await;
    let result = room.submit(request(&f.config, BRIEF)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("expected a reviewed Forge run: {result:?}");
    };
    let bound = squad_store::accounting::reservation_micros(plan.estimate.reserved_usd).unwrap();
    assert!(
        bound < 3_000_000,
        "fixture receipt must exceed the whole plan"
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    let result = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| {
        f.db()
            .query_row(
                "SELECT NOT active FROM contests WHERE contest_id=?",
                [plan.contest_id.to_string()],
                |r| r.get::<_, bool>(0),
            )
            .unwrap()
    })
    .await;
    let db = f.db();
    assert_eq!(db.query_row(
        "SELECT settled_cost_micros FROM admission_starts WHERE provider_request_id='overbill-fixture/member0'",
        [], |r| r.get::<_,i64>(0),
    ).unwrap(), 3_000_000);
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    let latch: (String, i64, i64) = db
        .query_row(
            "SELECT json_extract(map_json,'$.code'),json_extract(map_json,'$.approvedMicros'),
                json_extract(map_json,'$.exposureMicros')
         FROM contest_private_maps WHERE contest_id=? AND scope_key='billing.approval.exceeded'",
            [plan.contest_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((&*latch.0, latch.1), ("COST_EXCEEDED_APPROVAL", bound));
    assert!(latch.2 >= 3_000_000);
    let posts = f.fake.captured_bodies().await;
    assert_eq!(
        posts
            .iter()
            .filter(|body| body["model"] == "fixture/member0")
            .count(),
        1
    );
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap(),
        0
    );
    let later_posts = posts
        .into_iter()
        .filter(|body| {
            let input = authorized(body["messages"][1]["content"].as_str().unwrap());
            input.get("drafts").is_some()
                || input.get("maxWords").is_some()
                || input.get("candidates").is_some()
        })
        .count();
    assert_eq!(
        later_posts, 0,
        "a later stage cannot replenish the consumed approval"
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn paused_forge_refuses_a_prepared_paid_peer_before_post() {
    use futures::StreamExt;
    use squad_agents::openrouter::{
        ChatMessage, ChatRequest, ExecutionPolicy, NativeFailureDisposition, StreamEvent,
        TransportError,
    };
    use squad_core::admission::*;
    use tokio_util::sync::CancellationToken;

    const MAX: i64 = 20_000_000;
    let mut f = Fixture::scenario(6, Scenario::IdlessDraft).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::OneShot).await;
    let outcome = room.submit_commit_only(request(&f.config, BRIEF)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = outcome
    else {
        panic!("expected paid Forge review: {outcome:?}");
    };
    let outcome = room
        .submit_commit_only(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(outcome, RequestResult::Accepted { .. }),
        "{outcome:?}"
    );
    room.shutdown().await.unwrap();
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let policy = AdmissionPolicy {
        daily_limit_micros: MAX as u64,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut prepared =
        store
            .call({
                let day = day.clone();
                let policy = policy.clone();
                move |db| {
                    let tx = db.transaction()?;
                    let ids = tx.prepare(
                "SELECT work_id FROM work WHERE kind='forge.draft' ORDER BY target LIMIT 2",
            )?.query_map([], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
                    let mut run = RunBudget::open_in(&tx, "forge-peer-gate", None).unwrap();
                    let mut prepared = Vec::new();
                    for id in ids {
                        let id = id.parse().unwrap();
                        let (work, _) = squad_store::work::template(&tx, id)?.unwrap();
                        let Target::Member(member) = work.target else {
                            panic!("Forge draft member")
                        };
                        let now = chrono::Utc::now();
                        let mut grant = squad_store::leases::claim(
                            &tx,
                            id,
                            &ExecutorKey::Member(member),
                            now,
                            None,
                        )?
                        .unwrap();
                        let request = ChatRequest {
                            model: grant.binding.model.to_string(),
                            messages: vec![ChatMessage {
                                role: "user".into(),
                                name: None,
                                content: "Write a concise Forge draft.".into(),
                            }],
                            visible_ceiling: 16,
                            published_output_limit: 65_536,
                            supports_reasoning: true,
                            supports_structured_output: false,
                            reasoning_effort: grant.binding.effort,
                            reasoning_explicit: false,
                            response_format: None,
                            policy: ExecutionPolicy::OrdinaryReply,
                        };
                        let input = squad_agents::context::estimate_request(&request);
                        prepare_native_generation_in(&tx, &mut grant, now, &day, Some(input), MAX)?;
                        let decision =
                            decide_native_send_in(&tx, &mut run, &grant, request, &policy, None);
                        let NativeSendDecision::Run(send) = decision else {
                            panic!("draft must prepare: {decision:?}");
                        };
                        prepared.push((grant, send));
                    }
                    tx.commit()?;
                    Ok(prepared)
                }
            })
            .unwrap();
    assert_eq!(prepared.len(), 2);
    let (peer, pending) = prepared.pop().unwrap();
    let (first, sending) = prepared.pop().unwrap();
    let pending_id = pending.start_id().to_owned();
    let first_id = sending.start_id().to_owned();
    let exposure = sending.quote().upper_bound_micros() as i64;
    assert!(exposure > 0);
    assert!(pending.quote().upper_bound_micros() > 0);
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(raw_sse(event(serde_json::json!({
            "choices":[{"delta":{"content":"partial Forge draft"},"finish_reason":null}]
        }))))
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
    let owner = AdmissionOwner::new(store.clone(), policy);
    let events = sending
        .start_provider(&owner, &client, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(events.iter().any(|event| matches!(event,
        StreamEvent::AttemptFailed {error, ..}
            if matches!(error.native_failure(), Some((NativeFailureDisposition::OutcomeUnknown, _)))
    )), "{events:?}");
    let mut record =
        squad_agents::accounting::AttemptAccounting::new(&first, chrono::Utc::now(), day.clone())
            .record;
    record.outcome = UsageOutcome::Failed;
    record.ended_at = Some(chrono::Utc::now());
    record.provider_metadata.insert(
        billing::NATIVE_SEND_START_ID_KEY.into(),
        serde_json::json!(first_id),
    );
    record
        .provider_metadata
        .insert("resultUnknown".into(), serde_json::json!(true));
    squad_core::router::executor::account(&store, first.owner, first.epoch, record, MAX).unwrap();
    assert!(f.db().query_row(
        "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key='resultUnknown')",
        [plan.contest_id.to_string()], |row| row.get::<_, bool>(0),
    ).unwrap());
    assert!(f.db().query_row(
        "SELECT state='prepared' AND sent_at IS NULL FROM admission_starts WHERE start_id=?",
        [&pending_id], |row| row.get::<_, bool>(0),
    ).unwrap());

    let events = pending
        .start_provider(&owner, &client, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed {
        error: TransportError::AdmissionRefused { code: ErrorCode::CONTEST_BUSY, message, .. }, ..
    } if message.contains("No provider call was started"))),
        "{events:?}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let db = f.db();
    assert!(
        db.query_row(
            "SELECT state='abandoned' AND sent_at IS NULL FROM admission_starts WHERE start_id=?",
            [&pending_id],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
    );
    let daily = squad_store::accounting::daily(&db, &day).unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (0, exposure, 1)
    );
    assert_eq!(
        unknown_exposure::unresolved_holds(&db, &first.work.work_id.to_string()),
        vec![(format!("wire:{first_id}"), 1, day, exposure)]
    );
    assert!(unknown_exposure::unresolved_holds(&db, &peer.work.work_id.to_string()).is_empty());
    assert_eq!(
        db.query_row(
            "SELECT amount_micros FROM reservations WHERE plan_id=? AND work_id IS NULL",
            [plan.plan_id.to_string()],
            |row| row.get::<_, i64>(0),
        )
        .unwrap(),
        0
    );
}
