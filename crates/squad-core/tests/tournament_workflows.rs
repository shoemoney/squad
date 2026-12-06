#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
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

#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

async fn committed_events(room: &RoomHandle) -> Vec<CommittedEnvelope> {
    let mut after = None;
    let mut events = Vec::new();
    loop {
        let page = room.events_after(after, 256).await.unwrap();
        let Some(last) = page.last() else {
            return events;
        };
        after = Some(last.commit.seq);
        events.extend(page);
    }
}

#[tokio::test]
async fn tournament_happy_path_is_blind_private_and_exactly_once() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::ERROR)
        .with_test_writer()
        .try_init();
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge @judge",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("tournament.champion") == 1).await;
    assert_eq!(f.count("tournament.entry"), 5);
    assert_eq!(f.count("tournament.ranking"), 2);
    assert_eq!(f.count("tournament.result"), 5);
    assert_eq!(f.count("contest.picked"), 0);
    let db = f.db();
    let trophies: i64 = db
        .query_row("SELECT SUM(trophies) FROM scores", [], |r| r.get(0))
        .unwrap();
    assert_eq!(trophies, 1);
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM tournament_results WHERE eliminated=1",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        2
    );
    for body in f.fake.captured_bodies().await {
        if body["model"] != "fixture/judge" {
            let last = body["messages"].as_array().unwrap().last().unwrap();
            assert_eq!(last["role"], "user");
            let task = last["content"].as_str().unwrap();
            assert!(task.contains("Design a bridge"), "{task}");
            assert!(task.contains("complete improved answer"), "{task}");
            assert!(
                !body["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("Keep ordinary replies within")
            );
            assert!(!task.contains("500-word default"));
            assert!(
                task.contains("Upper bound: 4096 words, within 8192 visible output tokens"),
                "{task}"
            );
            assert!(body["max_tokens"].as_u64().unwrap() >= 8192);
            if task.contains("entering round 2") {
                assert!(
                    task.contains("<previous-result-data>")
                        && task.contains("</previous-result-data>"),
                    "{task}"
                );
            }
        }
        if body["model"] == "fixture/judge"
            && body["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge")
        {
            let messages = body["messages"].to_string();
            for token in ["member0", "MEMBER0", "fixture/", "PERSONA_", "labelMap"] {
                assert!(!messages.contains(token), "{messages}");
            }
            assert_eq!(body["messages"].as_array().unwrap().len(), 2);
        }
    }
    for i in 0..3 {
        let own = format!("member{i}");
        let mut q=db.prepare("SELECT content FROM history WHERE context_id=? AND projection_key IN ('tournament.entry','tournament.result')").unwrap();
        let rows = q
            .query_map([&own], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        for other in 0..3 {
            if other != i {
                assert!(
                    rows.iter()
                        .all(|row| !row.contains(&format!("ANSWER_{other}")))
                );
            }
        }
    }
    let contest: String = db
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='tournament'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let export = room
        .export(ExportScope::Tournament, Some(contest.parse().unwrap()))
        .await
        .unwrap();
    assert!(
        export.contains("Champion")
            && export.contains("Supported proposal")
            && export.contains("Eliminated"),
        "{export}"
    );
    assert!(!export.contains("labelMap") && !export.contains("Entrant A"));
    let before: i64 = db
        .query_row("SELECT SUM(trophies) FROM scores", [], |r| r.get(0))
        .unwrap();
    for _ in 0..3 {
        let state = room.try_state().await.unwrap();
        assert_eq!(state.scoreboard.iter().map(|s| s.trophies).sum::<u64>(), 1);
    }
    assert_eq!(
        before,
        db.query_row("SELECT SUM(trophies) FROM scores", [], |r| r
            .get::<_, i64>(0))
            .unwrap()
    );
    room.shutdown().await.unwrap();
}
#[derive(Clone)]
struct Scripted {
    invalid: usize,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    fail_member: bool,
    judge_delay: Duration,
    judge_hold: Option<(
        u8,
        std::sync::Arc<std::sync::atomic::AtomicBool>,
        std::sync::Arc<std::sync::atomic::AtomicBool>,
    )>,
    db_path: std::path::PathBuf,
}
impl Respond for Scripted {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge")
        {
            if let Some((replay, hold, accepted)) = &self.judge_hold
                && hold.load(std::sync::atomic::Ordering::SeqCst)
            {
                let db = rusqlite::Connection::open(&self.db_path).unwrap();
                let matching:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE kind='tournament' AND json_extract(state_json,'$.round')=1 AND json_extract(state_json,'$.replay')=?)",[i64::from(*replay)],|r|r.get(0)).unwrap();
                if matching {
                    accepted.store(true, std::sync::atomic::Ordering::SeqCst);
                    return Answers.respond(r).set_delay(Duration::from_secs(30));
                }
            }
            // Keep the original judge's repair count visible, while applying
            // exhaustion to the logical judging step on every replacement.
            let primary = body["model"] == "fixture/judge";
            let n = if primary {
                self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            } else {
                self.calls.load(std::sync::atomic::Ordering::SeqCst)
            };
            let first_round_before_replay = if self.invalid == 3 {
                let db = rusqlite::Connection::open(&self.db_path).unwrap();
                db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM contests WHERE kind='tournament' AND json_extract(state_json,'$.round')=1 AND json_extract(state_json,'$.replay')=0)",
                    [], |row| row.get::<_, bool>(0),
                ).unwrap()
            } else {
                false
            };
            if self.invalid == usize::MAX
                || first_round_before_replay
                || (self.invalid != 3 && primary && n < self.invalid)
            {
                return streaming("{\"ranking\":[]}", "stop").set_delay(self.judge_delay);
            }
            Answers.respond(r).set_delay(self.judge_delay)
        } else if self.fail_member && body["model"] == "fixture/member0" {
            ResponseTemplate::new(500).set_body_json(serde_json::json!({"usage":{"cost":0}}))
        } else {
            Answers.respond(r)
        }
    }
}
impl Fixture {
    async fn script(
        &self,
        invalid: usize,
        fail_member: bool,
        judge_delay: Duration,
    ) -> std::sync::Arc<std::sync::atomic::AtomicUsize> {
        self.script_with_judge_hold(invalid, fail_member, judge_delay, None)
            .await
    }
    async fn script_with_judge_hold(
        &self,
        invalid: usize,
        fail_member: bool,
        judge_delay: Duration,
        judge_hold: Option<(
            u8,
            std::sync::Arc<std::sync::atomic::AtomicBool>,
            std::sync::Arc<std::sync::atomic::AtomicBool>,
        )>,
    ) -> std::sync::Arc<std::sync::atomic::AtomicUsize> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Scripted {
                invalid,
                calls: calls.clone(),
                fail_member,
                judge_delay,
                judge_hold,
                db_path: self.config.data_dir.join("squad.db"),
            })
            .with_priority(1)
            .mount(&self.fake.server)
            .await;
        calls
    }
}
const COMMAND: &str = "@member0 @member1 @member2 $tournament Design a bridge @judge";
#[tokio::test]
async fn tournament_repairs_twice_then_accepts_without_replay() {
    let f = Fixture::new().await;
    let calls = f.script(2, false, Duration::ZERO).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 4);
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM judge_repairs", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(f.count("tournament.entry"), 5);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_judge_exhaustion_replays_once_and_preserves_failed_evidence() {
    let f = Fixture::new().await;
    let calls = f.script(usize::MAX, false, Duration::ZERO).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("FAILED")).await;
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 6);
    assert_eq!(f.count("tournament.entry"), 6);
    assert_eq!(f.count("tournament.result"), 0);
    assert_eq!(f.count("tournament.champion"), 0);
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM tournament_rounds", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_single_forfeit_is_last_with_nullable_score_and_critique() {
    let f = Fixture::new().await;
    f.script(0, true, Duration::ZERO).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let (rank, score, critique, eliminated): (i64, Option<i64>, Option<String>, bool) = f
        .db()
        .query_row(
            "SELECT rank,score,critique,eliminated FROM tournament_results WHERE nick='member0'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!((rank, score, critique, eliminated), (3, None, None, true));
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_stop_fences_judge_releases_holds_and_clear_removes_trophies() {
    let f = Fixture::new().await;
    f.script(0, false, Duration::from_secs(2)).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.count("tournament.entry") == 3).await;
    let held = room
        .submit(request(&f.config, "@member0 ordinary held canary"))
        .await;
    assert!(matches!(held, RequestResult::Rejected { error, .. }
        if error.code == ErrorCode::DEBATE_BUSY
            && error.recovery.as_ref().is_some_and(|r| r.details["deferredRecipients"] == true)));
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM history WHERE content LIKE '%ordinary held canary%'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    let result = room
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: Some(nick("member1")),
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    assert!(f.terminal("STOPPED"));
    assert_eq!(f.count("tournament.champion"), 0);
    let resumed = room
        .submit(request(&f.config, "@member0 ordinary held canary"))
        .await;
    assert!(
        matches!(resumed, RequestResult::Accepted { .. }),
        "{resumed:?}"
    );
    f.wait(|| f.count("message.final") == 1).await;
    room.submit(Request::Clear {
        request_id: EventId::new(),
    })
    .await;
    for t in [
        "tournament_labels",
        "tournament_rounds",
        "tournament_results",
        "scores",
    ] {
        assert_eq!(
            f.db()
                .query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_restart_mid_judging_retains_entries_and_only_one_champion() {
    let f = Fixture::new().await;
    let judge_hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let judge_accepted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    f.script_with_judge_hold(
        0,
        false,
        Duration::ZERO,
        Some((0, judge_hold.clone(), judge_accepted.clone())),
    )
    .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| judge_accepted.load(std::sync::atomic::Ordering::SeqCst) && f.count("tournament.entry") == 3 && f.terminal("JUDGING")
        && f.db().query_row("SELECT EXISTS(SELECT 1 FROM work w JOIN attempts a USING(work_id) WHERE w.kind='judge.tournament' AND w.status='running')", [], |r| r.get::<_, bool>(0)).unwrap())
        .await;
    let old_judge: String = f
        .db()
        .query_row(
            "SELECT judge_work_id FROM tournament_rounds WHERE round=1 AND replay=0",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let entries: Vec<String> = f
        .db()
        .prepare("SELECT payload FROM events WHERE kind='tournament.entry' ORDER BY seq")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    room.shutdown().await.unwrap();
    judge_hold.store(false, std::sync::atomic::Ordering::SeqCst);
    let before = f.fake.captured_bodies().await;
    let entrant_calls = before
        .iter()
        .filter(|b| {
            !b["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge")
        })
        .count();
    let calls = before.len();
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("FAILED")).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "a started judge without a committed answer must not be resubmitted on reopen"
    );
    assert_eq!(f.count("tournament.entry"), 3);
    assert_eq!(f.count("tournament.champion"), 0);
    let (status, unknown): (String, bool) = f.db().query_row("SELECT status,json_extract(scheduling_meta,'$.resultUnknown') FROM work WHERE work_id=?", [&old_judge], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!((status.as_str(), unknown), ("failed", true));
    assert_eq!(
        old_judge,
        f.db()
            .query_row(
                "SELECT judge_work_id FROM tournament_rounds WHERE round=1 AND replay=0",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap()
    );
    let raw: String = f.db().query_row("SELECT payload FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.tournamentRecovery')=1 ORDER BY seq DESC LIMIT 1", [], |r| r.get(0)).unwrap();
    let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
    let option = error
        .recovery
        .unwrap()
        .options
        .into_iter()
        .find(|o| o.label.starts_with("Continue with existing answers"))
        .unwrap();
    let source: SavedFollowup = serde_json::from_str(option.draft.as_deref().unwrap()).unwrap();
    let result = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(
        f.count("tournament.entry"),
        8,
        "recovery carries the three original answers and then the two survivors"
    );
    for entry in entries {
        assert_eq!(
            f.db()
                .query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND payload=?",
                    [entry],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            1,
            "the accepted original entry stays immutable"
        );
    }
    assert_eq!(
        f.fake
            .captured_bodies()
            .await
            .iter()
            .filter(|b| !b["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge"))
            .count(),
        entrant_calls,
        "Continue must buy judges only, never another entrant answer"
    );
    assert_eq!(f.count("tournament.champion"), 1);
    assert_eq!(
        f.db()
            .query_row("SELECT SUM(trophies) FROM scores", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_daily_max_refuses_without_dispatch() {
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 0.0001;
    f.config.ping.enabled = false;
    let room = f.open(OpenMode::Interactive).await;
    let result = room.submit(request(&f.config, COMMAND)).await;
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
    assert_eq!(f.count("tournament.entry"), 0);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    room.shutdown().await.unwrap();
}
#[test]
fn tournament_call_counts_and_unicode_redaction() {
    use squad_core::orchestrator::tournament::*;
    assert_eq!(call_counts(3), (7, 32));
    assert_eq!(call_counts(6), (25, 110));
    let tokens = vec![
        "fable".into(),
        "anthropic/claude-sonnet".into(),
        "anthropic".into(),
        "claude".into(),
        "Friendly expert".into(),
        "éclair".into(),
    ];
    assert_eq!(
        redact(
            "FABLE, anthropic/claude-sonnet; Friendly Expert! ÉCLAIR fableish",
            &tokens
        ),
        "[redacted], [redacted]; [redacted]! [redacted] fableish"
    );
}
#[tokio::test]
async fn tournament_fable_competes_without_judge_substitution_and_oneshot_drives_successors() {
    let mut f = Fixture::new().await;
    f.config.agents[0].nick = nick("fable");
    f.config.agents[0].model = f.config.judge.model.clone();
    let room = f.open(OpenMode::OneShot).await;
    let result = room
        .submit(request(
            &f.config,
            "@fable @member1 @member2 $tournament Design a bridge @judge",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='tournament.setup'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let setup: TournamentSetup = serde_json::from_str(&raw).unwrap();
    assert_eq!(setup.judge_model, "fixture/judge");
    assert_eq!(f.count("tournament.entry"), 5);
    assert_eq!(f.count("contest.picked"), 0);
    for body in f.fake.captured_bodies().await {
        if body["model"] == "fixture/judge"
            && body["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge")
        {
            assert!(!body["messages"].to_string().contains("fable"));
            assert_eq!(body["reasoning"]["max_tokens"], 8192);
        }
    }
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM history WHERE context_id IN ('member3','member4','member5')",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_confirm_cancel_and_busy_entrant_queue_are_durable() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let room = f.open(OpenMode::Interactive).await;
    let result = room.submit(request(&f.config, COMMAND)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    assert_eq!(plan.estimate.model_calls, 7);
    assert_eq!(f.count("tournament.entry"), 0);
    let r = room
        .submit(Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }));
    assert!(f.terminal("STOPPED"));
    let retained = room.cancelled_admission_inputs().await.unwrap();
    assert_eq!(
        retained.get(&plan.contest_id).unwrap().text.as_str(),
        COMMAND
    );
    assert!(room.events_after(None, 500).await.unwrap().iter().all(|event| !matches!(&event.content, EnvelopePayload::UserMessage(message) if message.contest_id == Some(plan.contest_id))));

    let result = room.submit(request(&f.config, COMMAND)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    let r = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(f.count("tournament.champion"), 1);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn six_entrant_tournament_has_k_minus_one_rounds_and_only_one_preceding_result() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    confirm_tournament_review(&f, &room, "@all $tournament Design a bridge @judge").await;
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(f.count("tournament.entry"), 20);
    assert_eq!(f.count("tournament.ranking"), 5);
    let calls = f.fake.captured_bodies().await;
    assert_eq!(calls.len(), 25);
    for body in calls {
        if body["model"] == "fixture/judge" {
            continue;
        }
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.iter().filter(|m| m["role"] == "system").count(), 1);
        let own = body["model"]
            .as_str()
            .unwrap()
            .trim_start_matches("fixture/member")
            .parse::<usize>()
            .unwrap();
        let rendered = body["messages"].to_string();
        for other in 0..6 {
            if other != own {
                assert!(!rendered.contains(&format!("ANSWER_{other}")));
            }
        }
        let task = messages.last().unwrap();
        assert_eq!(task["role"], "user");
        let task = task["content"].as_str().unwrap();
        assert!(task.contains("Design a bridge"), "{task}");
        assert!(task.contains("complete improved answer"), "{task}");
        let first = task.contains("entering round 1 ");
        assert_eq!(
            rendered.matches("Your result for tournament").count(),
            usize::from(!first)
        );
    }
    room.shutdown().await.unwrap();
}
#[derive(Clone)]
struct SlowEntrant;
impl Respond for SlowEntrant {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        Answers
            .respond(r)
            .set_delay(if body["model"] == "fixture/member2" {
                Duration::from_millis(700)
            } else {
                Duration::ZERO
            })
    }
}
#[tokio::test]
async fn tournament_restart_during_answering_keeps_completed_slots() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(SlowEntrant)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.count("tournament.entry") == 2).await;
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(f.count("tournament.entry"), 5);
    assert_eq!(f.count("tournament.champion"), 1);
    room.shutdown().await.unwrap();
}
fn assert_frozen_prompts_with_recovery_aliases(
    original: &serde_json::Value,
    current: &serde_json::Value,
    aliases: &[(&str, &str)],
) {
    let mut expected = original.clone();
    let original_instructions = original["instructions"]
        .as_object()
        .expect("frozen instructions");
    let instructions = expected["instructions"]
        .as_object_mut()
        .expect("frozen instructions");
    for (physical, logical) in aliases {
        assert!(
            !original_instructions.contains_key(*physical),
            "frozen original round cannot be an added alias"
        );
        assert!(
            instructions
                .insert(
                    (*physical).into(),
                    original_instructions
                        .get(*logical)
                        .expect("frozen logical instruction")
                        .clone()
                )
                .is_none(),
            "frozen recovery aliases must be unique"
        );
    }
    assert_eq!(
        current, &expected,
        "frozen prompts may change only by explicitly listed recovery aliases"
    );
}

#[test]
#[should_panic(expected = "frozen")]
fn tournament_frozen_prompt_control_rejects_unlisted_added_system_field() {
    let original = serde_json::json!({"systems":{"member0":"SYSTEM"},"instructions":{"1":"ROUND_ONE"},"version":"frozen"});
    let mut current = original.clone();
    current["systems"]["unexpected"] = "CHANGED".into();
    assert_frozen_prompts_with_recovery_aliases(&original, &current, &[]);
}

#[test]
#[should_panic(expected = "frozen")]
fn tournament_frozen_prompt_control_rejects_unlisted_added_round_alias() {
    let original = serde_json::json!({"systems":{"member0":"SYSTEM"},"instructions":{"1":"ROUND_ONE"},"version":"frozen"});
    let mut current = original.clone();
    current["instructions"]["999"] = "ROUND_ONE".into();
    assert_frozen_prompts_with_recovery_aliases(&original, &current, &[]);
}

#[tokio::test]
async fn tournament_restart_during_replay_keeps_execution_identity_and_frozen_prompts() {
    let mut f = Fixture::new().await;
    let prompts = f._dir.path().join("prompts");
    std::fs::create_dir(&prompts).unwrap();
    f.config.prompts.directory = Some(prompts.clone());
    let replay_hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let replay_accepted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    f.script_with_judge_hold(
        3,
        false,
        Duration::from_millis(100),
        Some((1, replay_hold.clone(), replay_accepted.clone())),
    )
    .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| replay_accepted.load(std::sync::atomic::Ordering::SeqCst) && f.db().query_row("SELECT EXISTS(SELECT 1 FROM contests c JOIN tournament_rounds r USING(contest_id) JOIN work w ON w.work_id=r.judge_work_id JOIN attempts a ON a.work_id=w.work_id WHERE json_extract(c.state_json,'$.replay')=1 AND json_extract(c.state_json,'$.state')='JUDGING' AND r.replay=1 AND w.status='running')",[],|r|r.get::<_,bool>(0)).unwrap()).await;
    let before: String = f
        .db()
        .query_row(
            "SELECT judge_work_id FROM tournament_rounds WHERE replay=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let frozen: String = f
        .db()
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key='tournament.member_prompts'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let entries: Vec<String> = f
        .db()
        .prepare("SELECT payload FROM events WHERE kind='tournament.entry' ORDER BY seq")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    room.shutdown().await.unwrap();
    replay_hold.store(false, std::sync::atomic::Ordering::SeqCst);
    let bodies = f.fake.captured_bodies().await;
    let calls = bodies.len();
    let entrant_calls = bodies
        .iter()
        .filter(|b| {
            !b["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge")
        })
        .count();
    std::fs::write(
        prompts.join("tournament.judge.md"),
        "CHANGED_AFTER_ADMISSION {{tournament_schema_json}} {{tournament_judge_data_json}}",
    )
    .unwrap();
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("FAILED")).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        calls,
        f.fake.captured_bodies().await.len(),
        "reopen cannot automatically buy another started judge request"
    );
    let (status, unknown): (String, bool) = f.db().query_row("SELECT status,json_extract(scheduling_meta,'$.resultUnknown') FROM work WHERE work_id=?", [&before], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!((status.as_str(), unknown), ("failed", true));
    assert_eq!(f.count("tournament.champion"), 0);
    let raw: String = f.db().query_row("SELECT payload FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.tournamentRecovery')=1 ORDER BY seq DESC LIMIT 1", [], |r| r.get(0)).unwrap();
    let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
    let source: SavedFollowup = serde_json::from_str(
        error
            .recovery
            .unwrap()
            .options
            .into_iter()
            .find(|o| o.label.starts_with("Continue with existing answers"))
            .unwrap()
            .draft
            .as_deref()
            .unwrap(),
    )
    .unwrap();
    let result = room
        .submit(Request::FollowupStart {
            request_id: EventId::new(),
            source,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(
        before,
        f.db()
            .query_row(
                "SELECT judge_work_id FROM tournament_rounds WHERE round=1 AND replay=1",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap()
    );
    assert_eq!(
        f.count("tournament.entry"),
        11,
        "original/replay evidence remains and Continue only carries saved answers"
    );
    for entry in entries {
        assert_eq!(
            f.db()
                .query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND payload=?",
                    [entry],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            1
        );
    }
    let current: String = f
        .db()
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key='tournament.member_prompts'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    // This three-entrant recovery aliases only physical rounds 3/4 to the
    // original logical rounds 1/2. No other frozen field or alias may change.
    let aliases: serde_json::Value = serde_json::from_str(&f.db().query_row(
        "SELECT map_json FROM contest_private_maps WHERE scope_key='tournament.recovery.rounds'", [], |r| r.get::<_, String>(0)
    ).unwrap()).unwrap();
    assert_eq!(aliases, serde_json::json!({"3":1,"4":2}));
    assert_frozen_prompts_with_recovery_aliases(
        &serde_json::from_str(&frozen).unwrap(),
        &serde_json::from_str(&current).unwrap(),
        &[("3", "1"), ("4", "2")],
    );
    assert_eq!(frozen, f.db().query_row("SELECT map_json FROM contest_private_maps WHERE scope_key='tournament.recovery.original_prompts'", [], |r| r.get::<_, String>(0)).unwrap());
    assert_eq!(
        f.fake
            .captured_bodies()
            .await
            .iter()
            .filter(|b| !b["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("summoned judge"))
            .count(),
        entrant_calls
    );
    assert_eq!(f.count("tournament.champion"), 1);
    assert!(f.fake.captured_bodies().await.iter().all(|b| {
        !b["messages"]
            .to_string()
            .contains("CHANGED_AFTER_ADMISSION")
    }));
    room.shutdown().await.unwrap();
    let calls = f.fake.captured_bodies().await.len();
    let room = f.open(OpenMode::Interactive).await;
    assert!(f.terminal("COMPLETE"));
    assert_eq!(calls, f.fake.captured_bodies().await.len());
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn duplicate_accepted_ranking_returns_receipt_without_second_trophy() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    room.shutdown().await.unwrap();
    let db = f.db();
    let raw: String = db
        .query_row(
            "SELECT payload FROM events WHERE kind='tournament.ranking' ORDER BY seq DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let ranking: TournamentRanking = serde_json::from_str(&raw).unwrap();
    let id:String=db.query_row("SELECT judge_work_id FROM tournament_rounds WHERE contest_id=? AND round=? AND replay=?",rusqlite::params![ranking.contest_id.to_string(),ranking.round,ranking.replay],|r|r.get(0)).unwrap();
    let id: WorkId = id.parse().unwrap();
    let (mut w, _) = squad_store::work::template(&db, id).unwrap().unwrap();
    let record = squad_store::work::record(&db, id).unwrap().unwrap();
    w.attempt = record.attempt;
    let (fence, epoch): (i64, i64) = db
        .query_row(
            "SELECT lease_fence-1,epoch FROM work WHERE work_id=?",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let labels =
        squad_store::tournaments::labels(&db, ranking.contest_id, ranking.round, ranking.replay)
            .unwrap();
    let response = TournamentJudgeResponse {
        ranking: ranking
            .ranking
            .iter()
            .map(|row| TournamentJudgeEntry {
                label: labels
                    .iter()
                    .find(|(_, n)| n == &row.nick)
                    .unwrap()
                    .0
                    .clone(),
                score: row.score.unwrap(),
                critique: row.critique.clone().unwrap(),
            })
            .collect(),
    };
    let output = EnvelopePayload::TournamentJudgment(TournamentJudgment {
        generation: GenerationIdentity {
            work_id: id,
            message_id: w.message_id,
            trigger_event_id: w.trigger_event_id,
            attempt: w.attempt,
        },
        contest_id: ranking.contest_id,
        case_id: ranking.case_id,
        round: ranking.round,
        replay: ranking.replay,
        response,
    });
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let mut router = squad_core::router::Router::new(
        store,
        f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        BTreeMap::new(),
        20_000_000,
    )
    .unwrap();
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Result {
                work_id: id,
                attempt: w.attempt,
                fence: fence as u64,
                epoch: epoch as u64,
                output,
            })),
            Some(ExecutorKey::Case(ranking.case_id)),
        )
        .unwrap();
    assert!(outcome.duplicate);
    assert!(outcome.events.is_empty());
    assert_eq!(f.count("tournament.champion"), 1);
    assert_eq!(
        db.query_row("SELECT SUM(trophies) FROM scores", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
}
#[tokio::test]
async fn tournament_drains_earlier_work_holds_later_input_and_excludes_nonentrants() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(SlowEntrant)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@member2 EARLIER_ORDINARY"))
        .await;
    room.submit(request(
        &f.config,
        "@all -member3 -member4 -member5 $tournament Design a bridge @judge",
    ))
    .await;
    assert!(f.terminal("WAITING_FOR_ENTRANTS"));
    assert_eq!(f.count("tournament.entry"), 0);
    let held = room
        .submit(request(&f.config, "@member2 LATER_HELD_INPUT"))
        .await;
    assert!(matches!(held, RequestResult::Rejected { error, .. }
        if error.code == ErrorCode::DEBATE_BUSY
            && error.recovery.as_ref().is_some_and(|r| r.details["deferredRecipients"] == true)));
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM history WHERE content LIKE '%LATER_HELD_INPUT%'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    let blocked = room
        .submit(request(
            &f.config,
            "@member3 @member4 $debate Compare plans",
        ))
        .await;
    assert!(
        matches!(
            blocked,
            RequestResult::Rejected {
                error: ErrorPayload {
                    code: ErrorCode::DEBATE_BUSY,
                    ..
                },
                ..
            }
        ),
        "{blocked:?}"
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    let resumed = room
        .submit(request(&f.config, "@member2 LATER_HELD_INPUT"))
        .await;
    assert!(
        matches!(resumed, RequestResult::Accepted { .. }),
        "{resumed:?}"
    );
    f.wait(|| f.terminal("COMPLETE") && f.count("message.final") == 2)
        .await;
    assert_eq!(f.count("tournament.entry"), 5);
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL AND target IN ('member3','member4','member5')",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn tournament_daily_cap_interruption_fails_and_releases_unused_plan_reservation() {
    let mut f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(SlowEntrant)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, "@member2 earlier ordinary"))
        .await;
    room.submit(request(&f.config, COMMAND)).await;
    assert!(f.terminal("WAITING_FOR_ENTRANTS"));
    room.shutdown().await.unwrap();
    f.config.budget.daily_max_usd = 0.0001;
    f.config.ping.enabled = false;
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("FAILED")).await;
    let reason:String=f.db().query_row("SELECT json_extract(state_json,'$.terminalReason') FROM contests WHERE kind='tournament'",[],|r|r.get(0)).unwrap();
    assert_eq!(reason, "DAILY_MAX_REACHED");
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM reservations WHERE work_id IS NULL AND contest_id IS NOT NULL",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    assert_eq!(f.count("tournament.champion"), 0);
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn judge_http_failure_carries_sanitized_provider_status_and_message() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(wiremock::matchers::body_string_contains("summoned judge"))
        .respond_with(
            ResponseTemplate::new(500)
                .insert_header("x-private", "header-secret")
                .set_body_json(serde_json::json!({"error":{"message":"judge upstream exploded"},"usage":{"cost":0}})),
        )
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("FAILED")).await;
    let rows: Vec<String> = f
        .db()
        .prepare("SELECT error_json FROM work WHERE target='judge' AND json_extract(error_json,'$.providerStatus')=500")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(!rows.is_empty());
    for raw in &rows {
        let error: ErrorPayload = serde_json::from_str(raw).unwrap();
        assert_eq!(error.code, ErrorCode::PROVIDER_ERROR);
        assert_eq!(error.provider_status, Some(500));
        assert_eq!(
            error.provider_message.as_ref().unwrap().as_str(),
            "The upstream provider failed. Retry later or choose another model"
        );
        assert!(!raw.contains("judge upstream exploded"), "{raw}");
        assert!(
            !raw.contains("header-secret") && !raw.contains("Bearer"),
            "{raw}"
        );
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn peer_jury_keeps_eliminated_voters_and_delivers_private_critiques() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::ERROR)
        .with_test_writer()
        .try_init();
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 100.;
    f.config.budget.debate_confirm_usd = 100.;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@member0 @member1 @member2 @member3 $tournament Design a bridge @peers",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.count("tournament.champion") == 1).await;
    let db = f.db();
    let mut frozen = db
        .prepare("SELECT state_json FROM tournament_rounds")
        .unwrap();
    for raw in frozen.query_map([], |r| r.get::<_, String>(0)).unwrap() {
        let value: serde_json::Value = serde_json::from_str(&raw.unwrap()).unwrap();
        assert!(
            value.get("labels").is_none() && value.get("voter").is_none(),
            "executor capability must not expose identity mappings"
        );
    }
    let mut q = db
        .prepare("SELECT payload FROM events WHERE kind='tournament.ranking' ORDER BY seq")
        .unwrap();
    let rounds = q
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(|r| serde_json::from_str::<TournamentRanking>(&r.unwrap()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rounds.len(), 3);
    for r in &rounds {
        let p = r.peer.as_ref().unwrap();
        assert_eq!(p.ballots.len(), 4);
        assert_eq!(p.actual_voters, 4);
        for b in &p.ballots {
            assert!(b.response.is_some());
            assert!(!b.labels.iter().any(|(_, n)| n == &b.voter));
        }
    }
    assert!(
        rounds.iter().flat_map(|r| &r.ranking).all(|r| r
            .critique
            .as_ref()
            .unwrap()
            .contains("Voter "))
    );
    let feedback: String = db
        .query_row(
            "SELECT content FROM history WHERE projection_key='tournament.result' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(feedback.contains("Voter "), "{feedback}");
    assert!(
        feedback.contains("\"score\":8.0") || feedback.contains("\"score\": 8.0"),
        "{feedback}"
    );
    f.assert_ledger();
    let reserved: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reserved, 0);
    room.shutdown().await.unwrap();
}

#[derive(Clone)]
struct PeerCases {
    quorum_failure: bool,
    judge_failure: bool,
    delay: bool,
}
impl Respond for PeerCases {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let b: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = b["messages"][1]["content"].as_str().unwrap_or("");
        if user.contains("You are a peer voter.") {
            if self.quorum_failure && b["model"] != "fixture/member0" {
                return structured_judge(serde_json::json!({"invalid":true}));
            }
            let raw = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:")
                .nth(1)
                .unwrap()
                .trim_start();
            let data = serde_json::Deserializer::from_str(raw)
                .into_iter::<serde_json::Value>()
                .next()
                .unwrap()
                .unwrap();
            if !self.quorum_failure
                && !self.judge_failure
                && data["round"] == 1
                && b["model"] == "fixture/member0"
            {
                return structured_judge(serde_json::json!({"invalid":true}));
            }
            if !self.quorum_failure
                && !self.judge_failure
                && data["round"] == 2
                && b["model"] == "fixture/member1"
            {
                return ResponseTemplate::new(503)
                    .set_body_json(serde_json::json!({"usage":{"cost":0}}));
            }
            let voter = b["model"]
                .as_str()
                .unwrap()
                .strip_prefix("fixture/")
                .unwrap();
            let round = data["round"].as_u64().unwrap();
            let reply = structured_judge(serde_json::json!({
                "ranking": data["entries"].as_array().unwrap().iter().map(|entry| {
                    let label = entry["label"].as_str().unwrap();
                    serde_json::json!({"label":label,"score":8,"critique":format!("Ballot {voter}/{round}/{label} | distinct note  ")})
                }).collect::<Vec<_>>()
            }));
            return if self.delay && voter == "member2" {
                reply.set_delay(Duration::from_millis(500))
            } else {
                reply
            };
        } else if self.judge_failure && user.contains("Tournament prompt and anonymized answers") {
            return ResponseTemplate::new(503)
                .set_body_json(serde_json::json!({"usage":{"cost":0}}));
        }
        Answers.respond(r)
    }
}
#[tokio::test]
async fn a_forfeited_finalist_cannot_win_after_the_jury_fails() {
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 100.;
    f.config.budget.debate_confirm_usd = 100.;
    f.config.agents.truncate(3);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(|request: &HttpRequest| {
            let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
            let messages = body["messages"].as_array().unwrap();
            let text = messages.iter().filter_map(|msg| msg["content"].as_str()).collect::<Vec<_>>();
            if text.iter().any(|line| line.starts_with("Tournament entry task: round 2."))
                && body["model"] == "fixture/member0"
            {
                return ResponseTemplate::new(400);
            }
            let user = messages[1]["content"].as_str().unwrap_or("");
            if let Some(raw) = user.split("Tournament prompt and anonymized answers, supplied as evidence:").nth(1) {
                let Some(Ok(data)) = serde_json::Deserializer::from_str(raw.trim_start())
                    .into_iter::<serde_json::Value>().next() else {
                    return ResponseTemplate::new(400);
                };
                if data["round"] == 2 || !user.contains("You are a peer voter.") {
                    return ResponseTemplate::new(400);
                }
                return structured_judge(serde_json::json!({"ranking": data["entries"].as_array().unwrap().iter().map(|entry| serde_json::json!({"label":entry["label"],"score":8,"critique":"Even round"})).collect::<Vec<_>>() }));
            }
            Answers.respond(request)
        })
        .with_priority(1)
        .mount(&f.fake.server).await;
    let room = f.open(OpenMode::Interactive).await;
    let run = room
        .submit(request(&f.config, "@all $tournament Design a bridge"))
        .await;
    assert!(matches!(run, RequestResult::Accepted { .. }), "{run:?}");
    f.wait(|| f.terminal("COMPLETE")).await;
    let events = committed_events(&room).await;
    let final_rank = events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::TournamentRanking(rank) if rank.round == 2 => Some(rank),
            _ => None,
        })
        .unwrap();
    assert_eq!(final_rank.ranking[0].nick, nick("member1"));
    assert!(!final_rank.ranking[0].forfeited);
    assert_eq!(final_rank.ranking[1].nick, nick("member0"));
    assert!(final_rank.ranking[1].forfeited);
    assert!(events.iter().any(|event| matches!(&event.content, EnvelopePayload::TournamentChampion(champion) if champion.champion == nick("member1"))));
    room.shutdown().await.unwrap();
}
async fn peer_fixture(cases: PeerCases) -> Fixture {
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 100.;
    f.config.budget.debate_confirm_usd = 100.;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(cases)
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    f
}
const PEER_COMMAND: &str = "@member0 @member1 @member2 @member3 $tournament Design a bridge @peers";

#[tokio::test]
async fn renamed_legacy_peer_finishes_saved_bracket_under_its_original_identity() {
    check_renamed_legacy_peer_resume("@all $tournament Design a bridge").await;
}

#[tokio::test]
async fn renamed_legacy_peer_finishes_a_saved_single_judge_bracket() {
    check_renamed_legacy_peer_resume("@all $tournament Design a bridge @judge").await;
}

async fn check_renamed_legacy_peer_resume(command: &str) {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::ERROR)
        .with_test_writer()
        .try_init();
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 100.;
    f.config.budget.debate_confirm_usd = 100.;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(PeerCases {
            quorum_failure: false,
            judge_failure: false,
            delay: false,
        })
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    f.config.agents.truncate(4);
    // Save the bracket before dispatch. The billing RC preserves an already-sent
    // interruption as result-unknown, which is intentionally not retried.
    let room = f.open(OpenMode::OneShot).await;
    let result = room.submit_commit_only(request(&f.config, command)).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let count_entries = |fixture: &Fixture, name: &str| {
        fixture.db().query_row(
            "SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')=? AND json_extract(payload,'$.outcome.status')='completed'",
            [name], |row| row.get::<_, i64>(0),
        ).unwrap()
    };
    assert_eq!(count_entries(&f, "member0"), 0);
    room.shutdown().await.unwrap();

    // Construct the pre-reservation fixture without admitting a new reserved
    // roster using today's model resolution path.
    f.db().execute_batch(r#"
        UPDATE contests SET state_json=replace(state_json, '"member0"', '"peers"')
            WHERE active=1 AND kind='tournament';
        UPDATE contest_private_maps SET map_json=replace(map_json, '"member0"', '"peers"')
            WHERE contest_id IN (SELECT contest_id FROM contests WHERE active=1 AND kind='tournament');
        UPDATE history SET context_id='peers' WHERE context_id='member0';
        UPDATE work SET target='peers', context_id=replace(context_id,'member0','peers'),
            scheduling_meta=replace(replace(scheduling_meta, '"member0"', '"peers"'), ':member0"', ':peers"')
            WHERE target='member0' AND contest_id IN (SELECT contest_id FROM contests WHERE active=1 AND kind='tournament');
    "#).unwrap();
    f.config.agents[0].nick = nick("analyst");
    f.config.resume_tournament_peer_as = Some(nick("analyst"));
    let room = f.open(OpenMode::Interactive).await;
    let roster = room.state().await.participants;
    assert!(
        roster
            .iter()
            .any(|presence| presence.nick.as_str() == "analyst")
    );
    assert!(
        roster
            .iter()
            .all(|presence| presence.nick.as_str() != "peers")
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    assert!(
        count_entries(&f, "peers") > 0,
        "legacy entry: {}. Worker result: {}",
        f.db().query_row(
            "SELECT COALESCE(group_concat(payload), 'missing') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='peers'",
            [],
            |row| row.get::<_, String>(0),
        ).unwrap(),
        f.db().query_row(
            "SELECT COALESCE(group_concat(error_json), 'missing') FROM work WHERE target='peers'",
            [],
            |row| row.get::<_, String>(0),
        ).unwrap()
    );
    f.assert_ledger();
    let fresh = room
        .submit(request(&f.config, "@analyst Summarize the bridge plan."))
        .await;
    assert!(matches!(fresh, RequestResult::Accepted { .. }), "{fresh:?}");
    f.wait(|| f.count("message.final") > 0).await;
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn disconnected_submission_keeps_its_checkpoint_after_reopen() {
    const PREFIX: &str = "A partial bridge plan from the disconnected fixture.";
    let f = Fixture::new().await;
    // The configured fixture credential and two recognized formats each
    // straddle provider chunk boundaries. Each surrounding marker must stay.
    let parts = [
        PREFIX,
        "\nconfigured=fake-",
        "key\nopenai=sk-proj-12345678",
        "87654321\ngithub=ghp_abcdefgh",
        "ijklmnop\nend of interrupted text",
    ];
    let body = parts
        .iter()
        .map(|part| {
            event(serde_json::json!({
                "choices": [{"index": 0, "delta": {"content": part}, "finish_reason": null}]
            }))
        })
        .collect::<String>();
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(wiremock::matchers::body_string_contains(
            "\"model\":\"fixture/member0\"",
        ))
        .respond_with(raw_sse(body))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge @judge"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.count("tournament.entry") >= 3).await;
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    let events = committed_events(&room).await;
    let id = events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::ContestReport(report)
                if report
                    .entry_checkpoint()
                    .is_some_and(|chunk| chunk.text.contains(PREFIX)) =>
            {
                Some(report.contest_id)
            }
            _ => None,
        })
        .expect("the streamed prefix must be durable");
    let log = std::fs::read_to_string(room.full_log_path()).unwrap();
    let export = room
        .export(ExportScope::Tournament, Some(id))
        .await
        .unwrap();
    for text in [log, export] {
        assert!(text.contains(PREFIX));
        assert!(text.contains("Interrupted submission"));
        for label in ["configured", "openai", "github"] {
            assert!(text.contains(&format!("{label}=[REDACTED]")));
        }
        assert!(text.contains("end of interrupted text"));
        for fragment in parts
            .iter()
            .skip(1)
            .flat_map(|part| part.split_whitespace())
        {
            assert!(
                !text.contains(fragment) || fragment.len() < 5 || matches!(fragment, "interrupted")
            );
        }
    }
    room.shutdown().await.unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn peer_log_recovers_after_sigkill() {
    const CHILD_DIR: &str = "SQUAD_TEST_KILL_LOG_DIR";
    const FIXTURE_URL: &str = "SQUAD_TEST_KILL_LOG_URL";
    if let Some(root) = std::env::var_os(CHILD_DIR) {
        let root = std::path::Path::new(&root);
        let mut config = Fixture::config(root);
        config.budget.daily_max_usd = 100.;
        config.budget.debate_confirm_usd = 100.;
        let client =
            OpenRouterClient::new(&std::env::var(FIXTURE_URL).unwrap(), "fake-key").unwrap();
        let room =
            RoomHandle::open_with_client(config.clone(), "main", OpenMode::Interactive, client)
                .await
                .unwrap();
        assert!(matches!(
            room.submit(request(&config, PEER_COMMAND)).await,
            RequestResult::Accepted { .. }
        ));
        std::future::pending::<()>().await;
        return;
    }

    let f = peer_fixture(PeerCases {
        quorum_failure: false,
        judge_failure: false,
        delay: true,
    })
    .await;
    let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "peer_log_recovers_after_sigkill", "--nocapture"])
        .env_clear()
        .env(CHILD_DIR, f._dir.path())
        .env(FIXTURE_URL, f.fake.base_url())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let path = f.config.data_dir.join("log.md");
    tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            if std::fs::read_to_string(&path)
                .is_ok_and(|log| log.contains(" · accepted") && !log.contains("Round 2 ·"))
            {
                break;
            }
            assert!(
                child.try_wait().unwrap().is_none(),
                "fixture child exited early"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("a ballot must commit while round one is active");
    child.start_kill().unwrap();
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(child.wait().await.unwrap().signal(), Some(9));

    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let events = committed_events(&room).await;
    let evidence_ids = events
        .iter()
        .filter(|event| match &event.content {
            EnvelopePayload::TournamentEntry(_)
            | EnvelopePayload::TournamentRanking(_)
            | EnvelopePayload::TournamentChampion(_) => true,
            EnvelopePayload::TournamentResult(result) => !result.survived,
            EnvelopePayload::ContestReport(report) => report.data.get("peerBallot").is_some(),
            _ => false,
        })
        .map(|event| event.base.id.to_string())
        .collect::<Vec<_>>();
    assert!(evidence_ids.len() > 20);
    let log = std::fs::read_to_string(path).unwrap();
    let frames = log
        .lines()
        .filter_map(|line| line.strip_prefix("<!-- squad-end ")?.strip_suffix(" -->"))
        .collect::<Vec<_>>();
    assert_eq!(
        frames.len(),
        frames
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    );
    let logged = frames
        .into_iter()
        .filter(|id| evidence_ids.iter().any(|expected| expected == id))
        .collect::<Vec<_>>();
    assert_eq!(
        logged, evidence_ids,
        "every saved submission, ballot, ranking and champion appears exactly once and in order"
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn peer_invalid_and_failed_ballots_are_recorded_and_quorum_survives() {
    let f = peer_fixture(PeerCases {
        quorum_failure: false,
        judge_failure: false,
        delay: false,
    })
    .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(&f.config, PEER_COMMAND)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    let db = f.db();
    let mut q = db
        .prepare("SELECT payload FROM events WHERE kind='tournament.ranking'")
        .unwrap();
    let rounds = q
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(|r| serde_json::from_str::<TournamentRanking>(&r.unwrap()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rounds.len(), 3);
    for (round, missing) in [(1, "member0"), (2, "member1")] {
        let text = squad_core::export::tournament_votes::missing_votes(
            rounds[(round - 1) as usize].peer.as_ref().unwrap(),
            round,
        );
        assert!(
            text.contains(&format!("{missing} did not vote in round {round}")),
            "{text}"
        );
    }
    let log_path = room.full_log_path();
    let exported = room
        .export(ExportScope::Tournament, Some(rounds[0].contest_id))
        .await
        .unwrap();
    let live_log = std::fs::read_to_string(&log_path).unwrap();
    // Follow the durable event order, including the eliminated entries and
    // failed ballots. Every complete fixture entry and critique is exported.
    let events = committed_events(&room).await;
    let mut rest = exported
        .split_once("### Tournament exchange (verbatim)")
        .unwrap()
        .1;
    let mut saved = live_log.as_str();
    let mut submissions = 0;
    let mut critiques = 0;
    let mut failures = 0;
    for event in events {
        match event.content {
            EnvelopePayload::TournamentEntry(entry) => {
                let DebateTurnOutcome::Completed { content, .. } = entry.outcome else {
                    panic!("fixture entry forfeited");
                };
                let name = entry.entrant.as_str().strip_prefix("member").unwrap();
                assert_eq!(
                    content,
                    format!("ANSWER_{name}: I am MEMBER0 from fixture/member0. PERSONA_0")
                );
                let section = format!(
                    "Round {} · replay {} · {} · attempt {}",
                    entry.round, entry.replay, entry.entrant, entry.generation.attempt
                );
                rest = rest.split_once(&section).unwrap().1;
                rest = rest.split_once(&content).unwrap().1;
                saved = saved.split_once(&section).unwrap().1;
                saved = saved.split_once(&content).unwrap().1;
                submissions += 1;
            }
            EnvelopePayload::ContestReport(report) if report.data.get("peerBallot").is_some() => {
                let ballot: TournamentBallot =
                    serde_json::from_value(report.data["peerBallot"].clone()).unwrap();
                let heading = format!(
                    "Peer ballot · round {} · {} · ",
                    report.data["round"], ballot.voter
                );
                rest = rest.split_once(&heading).unwrap().1;
                saved = saved.split_once(&heading).unwrap().1;
                if let Some(response) = ballot.response {
                    for note in response.ranking {
                        assert_eq!(
                            note.critique,
                            format!(
                                "Ballot {}/{}/{} | distinct note  ",
                                ballot.voter, report.data["round"], note.label
                            )
                        );
                        rest = rest.split_once(&note.critique).unwrap().1;
                        saved = saved.split_once(&note.critique).unwrap().1;
                        critiques += 1;
                    }
                } else {
                    assert!(rest.starts_with("unavailable"));
                    rest = rest
                        .split_once(ballot.failure.as_deref().unwrap())
                        .unwrap()
                        .1;
                    failures += 1;
                }
            }
            _ => {}
        }
    }
    assert_eq!(submissions, 9);
    assert_eq!(critiques, 22);
    assert_eq!(failures, 2);
    let saved =
        squad_core::export::result::render(&exported, ContestKind::Tournament, &Default::default());
    let summary = saved
        .split("## Full result")
        .next()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        summary.contains("member0 did not vote in round 1"),
        "{saved}"
    );
    assert!(
        summary.contains("member1 did not vote in round 2"),
        "{saved}"
    );
    assert_eq!(rounds[0].peer.as_ref().unwrap().actual_voters, 3);
    assert_eq!(rounds[1].peer.as_ref().unwrap().actual_voters, 3);
    assert!(
        rounds[0].peer.as_ref().unwrap().ballots[0]
            .failure
            .is_some()
    );
    assert!(
        rounds[1].peer.as_ref().unwrap().ballots[1]
            .failure
            .is_some()
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
    // Simulate a torn append after SQLite commits the last display event.
    let end = live_log.rfind("<!-- squad-end ").unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&log_path)
        .unwrap()
        .set_len(u64::try_from(end + 7).unwrap())
        .unwrap();
    let reopened = f.open(OpenMode::Interactive).await;
    assert_eq!(std::fs::read_to_string(&log_path).unwrap(), live_log);
    reopened.shutdown().await.unwrap();
}
#[tokio::test]
async fn peer_below_quorum_is_labelled_as_judge_fallback() {
    let f = peer_fixture(PeerCases {
        quorum_failure: true,
        judge_failure: false,
        delay: false,
    })
    .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, PEER_COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='tournament.ranking' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let r: TournamentRanking = serde_json::from_str(&raw).unwrap();
    assert!(r.peer.unwrap().rule.starts_with("judge fallback"));
    let events = committed_events(&room).await;
    let labels = events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::ContestReport(report) => {
                squad_core::export::honorary_judge_labels(report)
            }
            _ => None,
        })
        .expect("the accepted honorary judgment records its blind labels");
    assert_eq!(
        labels
            .lines()
            .filter(|line| line.starts_with("Blind entry "))
            .count(),
        4
    );
    let markdown = room
        .export(ExportScope::Tournament, Some(r.contest_id))
        .await
        .unwrap();
    let log = std::fs::read_to_string(room.full_log_path()).unwrap();
    assert!(markdown.contains(&labels));
    assert!(log.contains(&labels));
    assert!(
        r.ranking
            .iter()
            .all(|r| r.critique.as_ref().unwrap().contains("Judge (fallback):"))
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn peer_restart_retains_completed_ballots_without_rebilling_and_stop_releases() {
    let f = peer_fixture(PeerCases {
        quorum_failure: false,
        judge_failure: false,
        delay: false,
    })
    .await;
    let hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let delayed = hold.clone();
    let accepted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observed = accepted.clone();
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(move |r: &HttpRequest| {
            let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
            let peer = body["messages"][1]["content"]
                .as_str()
                .unwrap_or("")
                .contains("You are a peer voter.");
            if delayed.load(std::sync::atomic::Ordering::SeqCst)
                && peer
                && body["model"] == "fixture/member3"
            {
                observed.store(true, std::sync::atomic::Ordering::SeqCst);
                Answers.respond(r).set_delay(Duration::from_secs(30))
            } else {
                PeerCases {
                    quorum_failure: false,
                    judge_failure: false,
                    delay: false,
                }
                .respond(r)
            }
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, PEER_COMMAND)).await;
    f.wait(|| accepted.load(std::sync::atomic::Ordering::SeqCst) &&  f.db().query_row("SELECT COUNT(*) FROM work WHERE kind='judge.tournament' AND status='completed'", [], |r| r.get::<_,i64>(0)).unwrap() >= 2
        && f.db().query_row("SELECT EXISTS(SELECT 1 FROM work w JOIN attempts a USING(work_id) WHERE w.kind='judge.tournament' AND w.status='running')", [], |r| r.get::<_,bool>(0)).unwrap()).await;
    let completed: Vec<String> = f
        .db()
        .prepare("SELECT work_id FROM work WHERE kind='judge.tournament' AND status='completed'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let interrupted: Vec<String> = f.db().prepare("SELECT DISTINCT w.work_id FROM work w JOIN attempts a USING(work_id) WHERE w.kind='judge.tournament' AND w.status='running'").unwrap()
        .query_map([], |r| r.get(0)).unwrap().collect::<Result<_,_>>().unwrap();
    assert!(!interrupted.is_empty());
    let completed_count = completed.len();
    let log_path = room.full_log_path();
    room.shutdown().await.unwrap();
    let prefix = std::fs::read_to_string(&log_path).unwrap();
    let trailer = prefix.rfind("<!-- squad-end ").unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&log_path)
        .unwrap()
        .set_len(u64::try_from(trailer + 6).unwrap())
        .unwrap();
    hold.store(false, std::sync::atomic::Ordering::SeqCst);
    let unknown_holds: Vec<_> = interrupted
        .iter()
        .map(|work| {
            let held = unknown_exposure::unresolved_holds(&f.db(), work);
            assert!(
                !held.is_empty(),
                "an unfinished sent ballot retains its possible charge"
            );
            (work.clone(), held)
        })
        .collect();
    let before = f.fake.captured_bodies().await;
    let entrant_calls = before
        .iter()
        .filter(|b| {
            b["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap_or("")
                .starts_with("Tournament entry task:")
        })
        .count();
    let room = f.open(OpenMode::Interactive).await;
    f.wait(|| f.terminal("FAILED") || f.terminal("COMPLETE"))
        .await;
    for work in &interrupted {
        let (status, unknown, attempts): (String,bool,i64) = f.db().query_row("SELECT status,json_extract(scheduling_meta,'$.resultUnknown'),(SELECT COUNT(*) FROM attempts a WHERE a.work_id=w.work_id) FROM work w WHERE work_id=?", [work], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
        assert_eq!(
            (status.as_str(), unknown, attempts),
            ("failed", true, 1),
            "started unfinished ballot is unknown and never rebilled automatically"
        );
    }
    if f.terminal("FAILED") {
        assert_eq!(
            before.len(),
            f.fake.captured_bodies().await.len(),
            "no automatic replacement judge before explicit saved recovery"
        );
        let raw: String = f.db().query_row("SELECT payload FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.tournamentRecovery')=1 ORDER BY seq DESC LIMIT 1", [], |r| r.get(0)).unwrap();
        let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
        let source: SavedFollowup = serde_json::from_str(
            error
                .recovery
                .unwrap()
                .options
                .into_iter()
                .find(|o| o.label.starts_with("Continue with existing answers"))
                .unwrap()
                .draft
                .as_deref()
                .unwrap(),
        )
        .unwrap();
        let result = room
            .submit(Request::FollowupStart {
                request_id: EventId::new(),
                source,
            })
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        f.wait(|| f.terminal("COMPLETE")).await;
    }
    assert_eq!(f.count("tournament.champion"), 1);
    assert!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM work WHERE kind='judge.tournament' AND status='completed'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap()
            >= completed_count as i64
    );
    for work in completed {
        let (status,attempts): (String,i64) = f.db().query_row("SELECT status,(SELECT COUNT(*) FROM attempts a WHERE a.work_id=w.work_id) FROM work w WHERE work_id=?", [work], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
        assert_eq!(
            (status.as_str(), attempts),
            ("completed", 1),
            "completed ballots retain identity and never rebill"
        );
    }
    assert_eq!(
        f.fake
            .captured_bodies()
            .await
            .iter()
            .filter(
                |b| b["messages"].as_array().unwrap().last().unwrap()["content"]
                    .as_str()
                    .unwrap_or("")
                    .starts_with("Tournament entry task:")
            )
            .count(),
        entrant_calls,
        "Continue buys judging only, never entrant answers"
    );
    for (work, held) in unknown_holds {
        assert_eq!(
            unknown_exposure::unresolved_holds(&f.db(), &work),
            held,
            "manual recovery must not make an earlier sent ballot free"
        );
    }
    let restored_log = std::fs::read_to_string(&log_path).unwrap();
    assert!(restored_log.starts_with(&prefix));
    let ids = restored_log
        .lines()
        .filter_map(|line| line.strip_prefix("<!-- squad-end "))
        .collect::<Vec<_>>();
    assert_eq!(
        ids.len(),
        ids.iter().collect::<std::collections::BTreeSet<_>>().len()
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn peer_tied_judge_unavailable_uses_roster_and_records_rule() {
    let f = peer_fixture(PeerCases {
        quorum_failure: false,
        judge_failure: true,
        delay: false,
    })
    .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, PEER_COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='tournament.ranking' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let r: TournamentRanking = serde_json::from_str(&raw).unwrap();
    assert!(
        r.peer
            .unwrap()
            .rule
            .contains("judge unavailable; later roster order")
    );
    assert_eq!(r.ranking.last().unwrap().nick, nick("member3"));
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn peer_stop_releases_unstarted_votes() {
    let f = peer_fixture(PeerCases {
        quorum_failure: false,
        judge_failure: false,
        delay: true,
    })
    .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, PEER_COMMAND)).await;
    f.wait(|| f.terminal("JUDGING")).await;
    room.submit(request(&f.config, "/stop")).await;
    f.wait(|| f.terminal("STOPPED")).await;
    let events = committed_events(&room).await;
    let ballots = events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::ContestReport(report) => report.data.get("peerBallot"),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(ballots.len(), 4);
    assert!(
        ballots
            .iter()
            .any(|ballot| ballot["failure"] == "voting stopped before this ballot resolved")
    );
    let log = std::fs::read_to_string(room.full_log_path()).unwrap();
    assert!(log.contains("voting stopped before this ballot resolved"));
    let reserved: i64 = f
        .db()
        .query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE unresolved=0",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reserved, 0);
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn legacy_v050_judge_tournament_reopens_with_identical_events_and_export() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(&f.config, COMMAND)).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let contest: String = f
        .db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='tournament'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let contest: ContestId = contest.parse().unwrap();
    let before = room
        .export(ExportScope::Tournament, Some(contest))
        .await
        .unwrap();
    let events = |db: &rusqlite::Connection| {
        let mut q = db
            .prepare("SELECT payload FROM events WHERE kind LIKE 'tournament.%' ORDER BY seq")
            .unwrap();
        q.query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    };
    room.shutdown().await.unwrap();
    f.db().execute_batch(
        "UPDATE events SET payload=json_remove(payload,'$.jury') WHERE kind='tournament.setup';
         UPDATE events SET payload=json_remove(payload,'$.base.settings.jury') WHERE kind='tournament.preflight';
         UPDATE contest_private_maps SET map_json=json_remove(map_json,'$.jury') WHERE scope_key='tournament.setup';"
    ).unwrap();
    let old_events = events(&f.db());
    assert!(
        old_events
            .iter()
            .all(|s| !s.contains("\"jury\"") && !s.contains("\"peer\""))
    );
    // Restore the complete version-20 schema, including removing every later migration object.
    f.db().execute_batch("ALTER TABLE attempts DROP COLUMN settled_cost_micros; DROP TABLE session_lifecycle; DROP INDEX work_round_judge_idx; CREATE UNIQUE INDEX work_round_judge_idx ON work(debate_id,round) WHERE kind='judge.round'; DROP TRIGGER tournament_judge_round_slot; DROP TRIGGER tournament_judge_round_slot_update; DROP INDEX question_reply_trigger; DROP TABLE room_questions; DROP TABLE negative_nancy_ballots; DROP TABLE negative_nancy_runs; DROP INDEX tournament_jury_case_slot; DROP INDEX tournament_work_slot; CREATE UNIQUE INDEX tournament_work_slot ON work(contest_id,round,replay,target) WHERE kind='judge.tournament' OR (kind='reply' AND round IS NOT NULL AND debate_id IS NULL); PRAGMA user_version=20;").unwrap();
    if let Err(error) = squad_store::Store::open(f.config.data_dir.join("squad.db")) {
        panic!("LEGACY_VERSION20_REOPEN_SQLITE: {error:?}");
    }
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(events(&f.db()), old_events);
    assert_eq!(
        room.export(ExportScope::Tournament, Some(contest))
            .await
            .unwrap(),
        before
    );
    room.shutdown().await.unwrap();
}

fn long_entry_text() -> String {
    format!(
        "BEGIN_FULL_ENTRY\n## Plan\n{}\n### Milestone 1\nVerify acceptance criteria.\n```json\n{{\"check\":\"# preserved\"}}\n```\nEND_FULL_ENTRY",
        "A concrete milestone with acceptance criteria. ".repeat(450)
    )
}
#[derive(Clone)]
struct LongEntries;
impl Respond for LongEntries {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge")
        {
            Answers.respond(request)
        } else {
            raw_sse(stream_body_chunked(&long_entry_text(), "stop", 512))
        }
    }
}
#[tokio::test]
async fn ballots_receive_complete_long_entries_and_end_with_strict_json_instructions() {
    let mut f = Fixture::new().await;
    // Each ballot seat is priced at its own model, so this field's ceiling is now
    // below the fixture's $10 default; keep the review reachable.
    f.config.budget.debate_confirm_usd = 1.;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(LongEntries)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    confirm_tournament_review(&f, &room, PEER_COMMAND).await;
    f.wait(|| f.terminal("COMPLETE")).await;
    let mut ballots = 0;
    for body in f.fake.captured_bodies().await {
        let messages = body["messages"].as_array().unwrap();
        let last = messages.last().unwrap();
        let text = last["content"].as_str().unwrap();
        if !text.contains("You are a peer voter.") {
            continue;
        }
        ballots += 1;
        assert_eq!(last["role"], "user");
        assert!(text.contains("{\"ranking\":[{\"label\":\"A\",\"score\":7,"));
        let evidence = text
            .split("Tournament prompt and anonymized answers, supplied as evidence:")
            .nth(1)
            .unwrap()
            .trim_start();
        let data = serde_json::Deserializer::from_str(evidence)
            .into_iter::<serde_json::Value>()
            .next()
            .unwrap()
            .unwrap();
        for entry in data["entries"].as_array().unwrap() {
            let answer = entry["answer"].as_str().unwrap();
            assert!(answer.starts_with("BEGIN_FULL_ENTRY\n"));
            assert!(answer.ends_with("\nEND_FULL_ENTRY"));
            assert_eq!(
                answer
                    .matches("A concrete milestone with acceptance criteria.")
                    .count(),
                450
            );
        }
        assert!(
            text.rfind("Now return exactly one strict JSON object")
                .unwrap()
                > text.rfind("END_FULL_ENTRY").unwrap()
        );
    }
    assert_eq!(ballots, 12);
    let raw: String = f
        .db()
        .query_row(
            "SELECT contest_id FROM contests WHERE kind='tournament'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let exported = room
        .export(ExportScope::Tournament, Some(raw.parse().unwrap()))
        .await
        .unwrap();
    let saved =
        squad_core::export::result::render(&exported, ContestKind::Tournament, &Default::default());
    assert!(
        saved.contains(&long_entry_text())
            || saved.contains(
                &serde_json::to_string(&long_entry_text())
                    .unwrap()
                    .replace('`', "\\u0060")
            ),
        "The champion's entire Markdown plan must survive /save"
    );
    assert!(!saved.contains("<!-- squad tournament answer -->"));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn entry_admission_bound_covers_the_question_in_history_and_current_task() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let question = "Explain milestones, owners and acceptance checks. ".repeat(150);
    let command = format!("@member0 @member1 @member2 $tournament {question} @judge");
    assert!(matches!(
        room.submit(request(&f.config, &command)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT plan_json FROM contests WHERE kind='tournament'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let plan: TournamentPreflight = serde_json::from_str(&raw).unwrap();
    let pack = squad_core::prompts::PromptPack::from_override_dir(None).unwrap();
    let steps =
        squad_core::router::tournaments::steps(&pack, &plan.base.participants, &question, 0)
            .unwrap();
    let entry_steps = steps
        .iter()
        .filter(|step| step.kind == WorkKind::Reply)
        .collect::<Vec<_>>();
    // Admission stores the maximum per kind. Remove only later-round history growth
    // to check the first-round allowance against the actual first-round requests.
    let later_history = entry_steps.last().unwrap().data - entry_steps[0].data;
    let bound = plan.base.settings["stepInputBounds"]["reply"]
        .as_u64()
        .unwrap()
        - later_history;
    let mut entries = 0;
    for body in f.fake.captured_bodies().await {
        if body["model"] == "fixture/judge" {
            continue;
        }
        if !body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap()
            .contains("Tournament entry task: round 1.")
        {
            continue;
        }
        entries += 1;
        let messages = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| squad_agents::openrouter::ChatMessage {
                role: m["role"].as_str().unwrap().into(),
                name: m["name"].as_str().map(str::to_owned),
                content: m["content"].as_str().unwrap().into(),
            })
            .collect::<Vec<_>>();
        let actual = squad_agents::context::estimate(&messages);
        assert!(
            bound >= actual,
            "admitted input bound {bound} is smaller than actual {actual}"
        );
        assert!(
            messages
                .iter()
                .map(|m| m.content.matches(question.trim_end()).count())
                .sum::<usize>()
                >= 2
        );
    }
    assert_eq!(entries, 3);
    room.shutdown().await.unwrap();
}

#[derive(Clone, Copy, Debug)]
enum ReminderCase {
    NonAnswer,
    SlowFirst,
    Refused,
    ProviderFailure,
}
#[derive(Clone)]
struct ReminderAnswers {
    db: std::path::PathBuf,
    case: ReminderCase,
}
impl Respond for ReminderAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        let task = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        if !task.starts_with("Tournament entry task: round 2.") {
            return Answers.respond(request);
        }
        let reminder = task.contains("an acknowledgement is not an answer");
        let db = rusqlite::Connection::open(&self.db).unwrap();
        let model = body["model"].as_str().unwrap();
        if !reminder {
            match self.case {
                ReminderCase::SlowFirst => {
                    // Reproduce the durable state of a call that consumed 550 s
                    // of its 600 s deadline, without a wall-clock sleep.
                    let now = chrono::Utc::now();
                    db.execute("UPDATE work SET execution_deadline=? WHERE round=2 AND kind='reply' AND work_id IN (SELECT work_id FROM attempts WHERE model=?)", rusqlite::params![(now + chrono::Duration::seconds(50)).to_rfc3339(), model]).unwrap();
                    db.execute("UPDATE attempts SET started_at=? WHERE model=? AND work_id IN (SELECT work_id FROM work WHERE round=2 AND kind='reply')", rusqlite::params![(now - chrono::Duration::seconds(550)).to_rfc3339(), model]).unwrap();
                }
                ReminderCase::Refused => {
                    // Missing prices must refuse admission before a second call.
                    db.execute("DELETE FROM catalog WHERE slug=?", [model])
                        .unwrap();
                    // Model a slow first call with little time to finalize its
                    // retained answer after reminder admission is refused.
                    db.execute("UPDATE work SET execution_deadline=? WHERE round=2 AND kind='reply' AND work_id IN (SELECT work_id FROM attempts WHERE model=?)", rusqlite::params![(chrono::Utc::now() + chrono::Duration::seconds(50)).to_rfc3339(), model]).unwrap();
                }
                _ => {}
            }
            return streaming("Noted.", "stop");
        }
        if matches!(self.case, ReminderCase::SlowFirst) {
            let deadline: String = db.query_row("SELECT execution_deadline FROM work WHERE round=2 AND kind='reply' AND work_id IN (SELECT work_id FROM attempts WHERE model=? AND attempt=2)", [model], |r| r.get(0)).unwrap();
            let deadline = chrono::DateTime::parse_from_rfc3339(&deadline).unwrap();
            assert!(
                deadline.with_timezone(&chrono::Utc)
                    > chrono::Utc::now() + chrono::Duration::seconds(590)
            );
        }
        if matches!(self.case, ReminderCase::ProviderFailure) {
            ResponseTemplate::new(400)
        } else {
            streaming("Noted.", "stop")
        }
    }
}
async fn check_real_router_normal_stop(case: ReminderCase) {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ReminderAnswers {
            db: f.config.data_dir.join("squad.db"),
            case,
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let started = tokio::time::Instant::now();
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge @judge"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    assert!(
        started.elapsed() < Duration::from_millis(constants::WORK_LEASE_MS),
        "normal answer stalled until lease recovery: {case:?}"
    );
    let db = f.db();
    let mut query = db
        .prepare("SELECT work_id,attempt,status FROM work WHERE kind='reply' AND round=2")
        .unwrap();
    let rows = query
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2);
    for (work, attempt, status) in rows {
        assert_eq!(attempt, 1, "normal Stop text never buys a prose reminder");
        assert_eq!(status, "completed");
        let (calls, spent): (i64, i64) = db
            .query_row(
                "SELECT COUNT(*),SUM(reported_cost_micros) FROM attempts WHERE work_id=?",
                [&work],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(
            spent, 45,
            "retain exactly the first actual provider receipt"
        );
        let (unknown, held): (i64, i64) = db.query_row("SELECT (SELECT COUNT(*) FROM attempts WHERE work_id=?1 AND unresolved=1 AND reported_cost_micros IS NULL AND settled_cost_micros IS NULL), (SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?1)", [&work], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(
            (unknown, held),
            (0, 0),
            "the unused synthetic reminder failure creates no call or charge hold"
        );
        if matches!(case, ReminderCase::SlowFirst | ReminderCase::Refused) {
            let (deadline, ended): (String, String) = db.query_row("SELECT w.execution_deadline,a.ended_at FROM work w JOIN attempts a ON a.work_id=w.work_id AND a.attempt=1 WHERE w.work_id=?", [&work], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
            let deadline = chrono::DateTime::parse_from_rfc3339(&deadline).unwrap();
            let ended = chrono::DateTime::parse_from_rfc3339(&ended).unwrap();
            assert!(
                deadline > ended && deadline - ended <= chrono::Duration::seconds(51),
                "a prose answer must not reset its existing provider deadline"
            );
        }
    }
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE status='running'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(f.count("tournament.champion"), 1);
    assert_eq!(
        f.count("tournament.ranking"),
        2,
        "both normal rounds are judged"
    );
    let mut entries = db.prepare("SELECT payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.round')=2").unwrap();
    let entries = entries
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(entries.len(), 2);
    for raw in entries {
        let entry: TournamentEntry = serde_json::from_str(&raw).unwrap();
        let DebateTurnOutcome::Completed { content, usage, .. } = entry.outcome else {
            panic!("normal Stop answer was forfeited");
        };
        assert!(content.contains("Noted."));
        assert_eq!(usage.unwrap().cost_usd, Some(0.000045));
    }
    let transcript = room.export(ExportScope::Room, None).await.unwrap();
    assert!(
        !transcript.contains("No accepted plan was saved."),
        "{transcript}"
    );
    let calls = f.fake.captured_bodies().await;
    let reminders = calls
        .iter()
        .filter(|body| {
            body["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("an acknowledgement is not an answer")
        })
        .count();
    assert_eq!(
        reminders, 0,
        "normal nonempty text never triggers a paid prose reminder"
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn real_router_accepts_short_normal_stop_without_reminder_or_extra_charge() {
    check_real_router_normal_stop(ReminderCase::NonAnswer).await;
}
#[tokio::test]
async fn real_router_slow_normal_stop_keeps_one_call_and_original_deadline() {
    check_real_router_normal_stop(ReminderCase::SlowFirst).await;
}
#[tokio::test]
async fn real_router_short_answer_needs_no_reminder_admission() {
    check_real_router_normal_stop(ReminderCase::Refused).await;
}
#[tokio::test]
async fn real_router_short_answer_never_reaches_synthetic_reminder_failure() {
    check_real_router_normal_stop(ReminderCase::ProviderFailure).await;
}

#[tokio::test]
async fn cancelled_initial_debate_keeps_private_editor_input_without_publishing_it() {
    let mut fixture = Fixture::new().await;
    fixture.config.budget.debate_confirm_usd = 0.;
    let room = fixture.open(OpenMode::Interactive).await;
    let command = "@member0 @member1 $debate Choose a durable queue";
    let receipt = room.submit(request(&fixture.config, command)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Debate(plan),
        ..
    } = receipt
    else {
        panic!("{receipt:?}");
    };
    let cancelled = room
        .submit(Request::DebateCancel {
            request_id: EventId::new(),
            debate_id: plan.debate_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(cancelled, RequestResult::Accepted { .. }),
        "{cancelled:?}"
    );
    let inputs = room.cancelled_admission_inputs().await.unwrap();
    assert_eq!(inputs.get(&plan.debate_id).unwrap().text.as_str(), command);
    assert!(room.events_after(None, 500).await.unwrap().iter().all(|event| !matches!(&event.content, EnvelopePayload::UserMessage(message) if message.debate_id == Some(plan.debate_id))));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn held_paid_tournament_prices_stable_later_round_through_settlement() {
    held_paid_tournament_later_round(false, false).await;
}

#[tokio::test]
async fn held_paid_rolling_tournament_cannot_replenish_past_accepted_quote() {
    held_paid_tournament_later_round(true, false).await;
}

#[tokio::test]
async fn unchanged_catalog_refresh_preserves_the_held_paid_quote_across_reopen() {
    held_paid_tournament_later_round(false, true).await;
}

async fn held_paid_tournament_later_round(raise_price: bool, reopen_review: bool) {
    let mut f = Fixture::new().await;
    f.config.ping.enabled = false;
    f.config.agents[0].model = "fixture/member0:free".into();
    f.fake.server.reset().await;
    let models = (0..6)
        .map(|i| format!("fixture/member{i}"))
        .chain(["fixture/member0:free".into(), "fixture/judge".into()])
        .map(|id| {
            let price = if id.ends_with(":free") {
                "0"
            } else {
                "0.000000001"
            };
            serde_json::json!({
                "id": id, "context_length": 1_000_000,
                "top_provider": { "max_completion_tokens": 65536 },
                "supported_parameters": ["reasoning"],
                "pricing": {"prompt": price, "completion": price}
            })
        })
        .collect::<Vec<_>>();
    f.fake.catalog(serde_json::json!({"data": models})).await;
    let db_path = f.config.data_dir.join("squad.db");
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(move |req: &HttpRequest| {
            let body: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
            let db = rusqlite::Connection::open(&db_path).unwrap();
            db.busy_timeout(Duration::from_secs(1)).unwrap();
            if body["model"] == "fixture/member0:free" {
                // Model the last refusal of an existing quota episode. The
                // actual Failed handler allocates and parks the held seat.
                let updated = db.execute(
                    "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticReplacements',2)
                     WHERE target='member0' AND kind='reply' AND round=1 AND status='running'", [],
                ).unwrap();
                assert_eq!(updated, 1);
                let reset = (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp_millis();
                return ResponseTemplate::new(429)
                    .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                    .set_body_json(serde_json::json!({"error":{"code":429,"message":"free-models-per-day"}}));
            }
            if body["model"] == "fixture/judge" {
                let round: u32 = db.query_row(
                    "SELECT max(round) FROM work WHERE kind='judge.tournament' AND status='running'", [],
                    |r| r.get(0)
                ).unwrap();
                if round == 1 {
                    // All opening replies are already saved. Keep member0 in
                    // contention and change the catalog before round two exists.
                    let mut query = db.prepare(
                        "SELECT label,nick FROM tournament_labels WHERE round=1 ORDER BY (nick='member0') DESC,nick",
                    ).unwrap();
                    let ranking = query.query_map([], |r| Ok(serde_json::json!({
                        "label":r.get::<_,String>(0)?,
                        "score": if r.get::<_,String>(1)?=="member0" {10} else {7},
                        "critique":"Supported proposal"
                    }))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
                    if raise_price {
                        db.execute(
                            "UPDATE catalog SET pricing_json='{\"prompt\":\"0.0005\",\"completion\":\"0.0005\"}' WHERE slug='fixture/member0'",
                            [],
                        ).unwrap();
                    }
                    return structured_judge(serde_json::json!({"ranking":ranking}));
                }
            }
            Answers.respond(req)
        })
        .mount(&f.fake.server)
        .await;

    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );

    f.wait(|| {
        f.db().query_row(
        "SELECT EXISTS(SELECT 1 FROM work WHERE target='member0' AND round=1 AND status='queued'
           AND json_extract(scheduling_meta,'$.quotaAutomaticHold')=true)", [], |r| r.get(0),
    ).unwrap()
    })
    .await;
    let (contest, held, rolling): (String, String, bool) = f.db().query_row(
        "SELECT w.contest_id,w.work_id,json_extract(c.plan_json,'$.base.settings.rollingReservation')
          FROM work w JOIN contests c USING(contest_id) WHERE w.target='member0' AND w.round=1
          AND json_extract(w.scheduling_meta,'$.quotaAutomaticHold')=true", [],
          |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert!(rolling);
    let select = |quote_id| Request::FreeQuotaPaidFor {
        request_id: EventId::new(),
        quote_id,
        contest_id: Some(contest.parse().unwrap()),
        work_id: Some(held.parse().unwrap()),
    };
    // The quote freezes contest rows, including the earlier peers' replies.
    // Let those replies commit before capturing the reviewed material.
    f.wait(|| {
        f.db()
            .query_row(
                "SELECT COUNT(*)=2 FROM work WHERE kind='reply' AND round=1
         AND target IN ('member1','member2') AND status='completed'",
                [],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
    })
    .await;
    if reopen_review {
        f.db()
            .execute("UPDATE catalog SET fetched_at='2026-12-01T00:00:00Z'", [])
            .unwrap();
    }
    let preview = room.submit(select(None)).await;
    assert!(
        matches!(preview, RequestResult::Accepted { .. }),
        "{preview:?}"
    );
    let (quote_id, ceiling): (String, i64) = f
        .db()
        .query_row(
            "SELECT json_extract(map_json,'$.quoteId'),json_extract(map_json,'$.amountMicros')
        FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let room = if reopen_review {
        room.shutdown().await.unwrap();
        drop(room);
        let reopened = f.open(OpenMode::Interactive).await;
        let fetched: String = f
            .db()
            .query_row(
                "SELECT fetched_at FROM catalog WHERE slug='fixture/member0'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_ne!(fetched, "2026-12-01T00:00:00Z");
        reopened
    } else {
        room
    };
    let approval = room.submit(select(Some(quote_id.parse().unwrap()))).await;
    assert!(
        matches!(approval, RequestResult::Accepted { .. }),
        "{approval:?}"
    );
    let saved_cap: i64 = f
        .db()
        .query_row(
            "SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros')
         FROM contests WHERE contest_id=?",
            [&contest],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(saved_cap, ceiling);
    let resolved_round_two = || {
        f.db().query_row(
        "SELECT EXISTS(SELECT 1 FROM work WHERE target='member0' AND kind='reply' AND round=2
         AND status IN ('completed','failed','cancelled'))", [], |r| r.get(0),
    ).unwrap()
    };
    f.wait(resolved_round_two).await;
    let db = f.db();
    let (state, error, sends, settled): (String, Option<String>, i64, i64) = db.query_row(
        "SELECT w.status,json_extract(w.error_json,'$.code'),
           (SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=w.work_id AND sent_at IS NOT NULL),
           (SELECT COALESCE(SUM(settled_cost_micros),0) FROM attempts WHERE work_id=w.work_id AND model='fixture/member0' AND reported_cost_micros IS NOT NULL)
         FROM work w WHERE target='member0' AND kind='reply' AND round=2", [],
         |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    if raise_price {
        assert_eq!(
            (state.as_str(), error.as_deref(), sends),
            ("failed", Some("COST_EXCEEDED_APPROVAL"), 0)
        );
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM attempts a JOIN work w USING(work_id)
                 WHERE w.target='member0' AND w.kind='reply' AND w.round=2",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap(),
            0,
        );
        f.wait(|| f.terminal("FAILED")).await;
        assert_eq!(
            db.query_row(
                "SELECT json_extract(state_json,'$.terminalReason') FROM contests WHERE contest_id=?",
                [contest.to_string()], |row| row.get::<_, String>(0),
            ).unwrap(),
            "COST_EXCEEDED_APPROVAL",
        );
        let menu: String = db
            .query_row(
                "SELECT payload FROM events WHERE kind='error'
             AND json_extract(payload,'$.recovery.details.tournamentRecovery')=true
             ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let menu: ErrorPayload = serde_json::from_str(&menu).unwrap();
        let options = menu.recovery.unwrap().options;
        assert!(
            options
                .iter()
                .any(|item| item.label.contains("Approve a new amount") && item.draft.is_some())
        );
        assert!(
            options
                .iter()
                .any(|item| item.selected && item.label.contains("keep saved answers"))
        );
        assert!(
            options
                .iter()
                .any(|item| item.action == RecoveryAction::Cancel)
        );
    } else {
        assert_eq!((state.as_str(), sends), ("completed", 1));
        assert_eq!(
            settled, 45,
            "the mapped paid model's later-stage receipt settled at its exact reported cost"
        );
    }
    let (spent, reserved, rows): (i64, i64, String) = db.query_row(
        "SELECT spent_micros,reserved_micros,
           json_object(
             'reservations',(SELECT json_group_array(json_array(plan_id IS NOT NULL,attempt,amount_micros,unresolved)) FROM reservations),
             'physical',(SELECT json_group_array(json_array(w.kind,w.round,w.target,s.attempt_no,s.state,s.amount_micros,s.settled_cost_micros))
                         FROM admission_starts s JOIN work w ON w.work_id=s.generation_work_id ORDER BY s.prepared_at),
             'attempts',(SELECT json_group_array(json_array(w.kind,w.round,w.target,a.attempt,a.settled_cost_micros,a.unresolved))
                         FROM attempts a JOIN work w USING(work_id)))
         FROM spend_daily WHERE reserved_micros+spent_micros>0", [],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert!(
        spent + reserved <= ceiling,
        "spent {spent} + reserved {reserved} exceeded approved {ceiling}; same-snapshot rows {rows}"
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    room.shutdown().await.unwrap();
}

#[path = "support/paid_tournament_kill.rs"]
mod paid_tournament_kill;
