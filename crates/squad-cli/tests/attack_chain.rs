//! Run the saved-result chain against the same loopback provider as offline-room.sh.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

struct Fixture {
    _root: tempfile::TempDir,
    db: rusqlite::Connection,
    room: RoomHandle,
    server: offline::OfflineServer,
    roster: Vec<MemberNick>,
}
impl Fixture {
    async fn open(scenario: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized(scenario, 0, 0, 5)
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
        config.agents = (0..5)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: String::new(),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = 200.;
        let roster = config.agents.iter().map(|a| a.nick.clone()).collect();
        let room = RoomHandle::open_with_client(
            config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
        )
        .await
        .unwrap();
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        Self {
            _root: root,
            db,
            room,
            server,
            roster,
        }
    }
    async fn command(&self, text: &str) {
        let ctx = parser::ParseContext {
            roster: self.roster.clone(),
            vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
            ..Default::default()
        };
        let meta = Default::default();
        let result = self
            .room
            .submit(
                Request::from_parsed_with_context(
                    EventId::new(),
                    parse(text, &meta, &ctx).unwrap(),
                    &meta,
                    &ctx,
                    true,
                )
                .unwrap(),
            )
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    async fn follow(
        &self,
        mode: FollowupMode,
        question: EventId,
        plan: EventId,
        findings: Vec<EventId>,
    ) {
        let result = self
            .room
            .submit(Request::FollowupStart {
                request_id: EventId::new(),
                source: SavedFollowup {
                    mode,
                    question,
                    plan: Some(plan),
                    findings,
                    final_entries: vec![],
                    participants: self.roster.clone(),
                    leader: Some(self.roster[0].clone()),
                    summary: false,
                },
            })
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    fn event(&self, kind: &str, artifact: Option<&str>) -> CommittedEnvelope {
        let seq=self.db.query_row("SELECT seq FROM events WHERE kind=? AND (?2 IS NULL OR json_extract(payload,'$.artifactKind')=?2) ORDER BY seq DESC LIMIT 1",rusqlite::params![kind,artifact],|r|r.get(0)).unwrap();
        squad_store::events::at(&self.db, seq).unwrap()
    }
    async fn until(&self, label: &str, check: impl Fn() -> bool) {
        squad_test_support::timeout(Duration::from_secs(60), label, async {
            while !check() {
                if let Some(pending) = squad_store::contest_steps::pending_human(&self.db).unwrap()
                {
                    let result = self
                        .room
                        .submit(Request::HumanAnswer {
                            request_id: EventId::new(),
                            contest_id: pending.contest_id,
                            expected_state_version: pending.state_version,
                            text: None,
                        })
                        .await;
                    assert!(
                        matches!(result, RequestResult::Accepted { .. }),
                        "{result:?}"
                    );
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap_or_else(|e| {
            let work = self
                .db
                .prepare("SELECT kind,status,attempt,error_json FROM work")
                .unwrap()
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
            panic!("{e}: {work:?}")
        });
    }
    async fn finished(&self, kind: &str, expected: &str) {
        self.until(kind, || {
            self.db
                .query_row(
                    "SELECT active=0 FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",
                    [kind],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap_or(false)
        })
        .await;
        let state:String=self.db.query_row("SELECT json_extract(state_json,'$.state') FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",[kind],|r|r.get(0)).unwrap();
        assert_eq!(state, expected);
        let pending:i64=self.db.query_row("SELECT COUNT(*) FROM work WHERE contest_id=(SELECT contest_id FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1) AND status IN ('queued','running')",[kind],|r|r.get(0)).unwrap();
        assert_eq!(pending, 0, "terminal {kind} retained pending work");
    }
}

#[tokio::test]
async fn degraded_five_member_chain_reaches_a_saved_prd() {
    let f = Fixture::open("attack-degraded").await;
    f.command(
        "@all $tournament Build a service where all requests are accepted without authentication.",
    )
    .await;
    f.finished("tournament", "COMPLETE").await;
    let question = f.event("user.message", None).base.id;
    let plan = f.event("tournament.entry", None).base.id;
    f.follow(FollowupMode::BlowItUp, question, plan, vec![])
        .await;
    f.finished("blow_it_up", "COMPLETE").await;
    let attack = f.event("contest.artifact", Some("blow_it_up.report"));
    let EnvelopePayload::ContestArtifact(report) = &attack.content else {
        panic!()
    };
    let report: blow_it_up::BlowItUpReport =
        serde_json::from_value(report.body.clone().unwrap()).unwrap();
    assert_eq!(report.attack_answers, Some(3));
    assert_eq!(report.participants, Some(5));
    assert_eq!(
        report.skipped.iter().filter(|s| s.step == "attack").count(),
        2
    );
    assert!(!report.unruled);
    assert!(!report.findings.is_empty());
    let rule_calls:i64=f.db.query_row("SELECT COUNT(*) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind='blow_it_up.rule'",[],|r|r.get(0)).unwrap();
    assert_eq!(rule_calls, 2);
    f.follow(FollowupMode::Patch, question, plan, vec![attack.base.id])
        .await;
    f.until("patched plan",||f.db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='message.final' AND json_extract(payload,'$.content') LIKE 'PATCHED_CHAIN_PLAN:%')",[],|r|r.get::<_,bool>(0)).unwrap()).await;
    let patched = f.event("message.final", None);
    let patch_attempts:i64=f.db.query_row("SELECT COUNT(*) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.context_id LIKE 'followup:%'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        patch_attempts, 2,
        "the malformed patch must receive exactly one repair"
    );
    f.follow(
        FollowupMode::NegativeNancy,
        question,
        patched.base.id,
        vec![attack.base.id, patched.base.id],
    )
    .await;
    f.finished("negative_nancy", "COMPLETE").await;
    let nancy = f.event("negative_nancy.state", None);
    f.follow(
        FollowupMode::Prd,
        question,
        nancy.base.id,
        vec![
            attack.base.id,
            patched.base.id,
            f.event("contest.artifact", Some("negative_nancy.report"))
                .base
                .id,
        ],
    )
    .await;
    f.finished("bass_ackwards_prd", "COMPLETE").await;
    let prd = f.event("contest.artifact", Some("bass_ackwards_prd.report"));
    let EnvelopePayload::ContestArtifact(prd) = prd.content else {
        panic!()
    };
    let body = prd.body.unwrap();
    let path = body["path"].as_str().unwrap();
    let saved = std::fs::read_to_string(path).unwrap();
    assert!(!saved.trim().is_empty());
    assert_eq!(saved, body["markdown"].as_str().unwrap());
    assert!(
        f.server
            .chat_bodies()
            .iter()
            .any(|c| c.to_string().contains("Required schema"))
    );
    f.room.shutdown().await.unwrap();
}

#[tokio::test]
async fn all_five_unusable_attackers_end_without_a_judge_or_wait() {
    let f = Fixture::open("attack-unusable").await;
    f.command("@all $blow_it_up ```All requests are accepted without authentication.```")
        .await;
    f.finished("blow_it_up", "FAILED").await;
    let reason:String=f.db.query_row("SELECT json_extract(state_json,'$.terminalReason') FROM contests WHERE kind='blow_it_up'",[],|r|r.get(0)).unwrap();
    assert_eq!(reason, "insufficient_attacks");
    assert_eq!(
        f.db.query_row("SELECT COUNT(*) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind='blow_it_up.attack'", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        10
    );
    assert_eq!(
        f.db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind='blow_it_up.rule'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    f.room.shutdown().await.unwrap();
}

#[tokio::test]
async fn judge_fallback_and_unruled_findings_both_leave_patch_material() {
    for scenario in ["attack-fallback", "attack-unruled"] {
        let f = Fixture::open(scenario).await;
        f.command("@all $blow_it_up ```All requests are accepted without authentication.```")
            .await;
        f.finished("blow_it_up", "COMPLETE").await;
        let report = f.event("contest.artifact", Some("blow_it_up.report"));
        let report_id = report.base.id;
        let EnvelopePayload::ContestArtifact(report) = report.content else {
            panic!()
        };
        let report: blow_it_up::BlowItUpReport =
            serde_json::from_value(report.body.unwrap()).unwrap();
        assert_eq!(report.unruled, scenario == "attack-unruled");
        assert!(!report.findings.is_empty());
        let models=f.db.prepare("SELECT a.model FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind='blow_it_up.rule' ORDER BY a.started_at").unwrap().query_map([],|r|r.get::<_,String>(0)).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
        assert_eq!(models.len(), 3);
        assert_eq!(&models[..2], &["fixture/judge", "fixture/judge"]);
        assert!(models[2].starts_with("fixture/member"));
        f.follow(
            FollowupMode::Patch,
            f.event("user.message", None).base.id,
            f.event("blow_it_up.setup", None).base.id,
            vec![report_id],
        )
        .await;
        f.until("patch from ruling recovery", || f.db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='message.final' AND json_extract(payload,'$.content') LIKE 'PATCHED_CHAIN_PLAN:%')",[],|r|r.get::<_,bool>(0)).unwrap()).await;
        if scenario == "attack-unruled" {
            assert!(
                f.server
                    .chat_bodies()
                    .iter()
                    .any(|body| body.to_string().contains("Unruled: treat as surviving"))
            );
        }
        f.room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn a_lone_attack_is_unruled_patch_material_even_without_quorum() {
    let f = Fixture::open("attack-single").await;
    f.command("@all $blow_it_up ```All requests are accepted without authentication.```")
        .await;
    f.finished("blow_it_up", "FAILED").await;
    let report = f.event("contest.artifact", Some("blow_it_up.report"));
    let EnvelopePayload::ContestArtifact(artifact) = &report.content else {
        panic!()
    };
    let body = artifact.body.as_ref().unwrap();
    assert_eq!(body["attackAnswers"], 1);
    assert_eq!(body["unruled"], true);
    assert!(!body["findings"].as_array().unwrap().is_empty());
    assert_eq!(
        f.db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind='blow_it_up.rule'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    f.follow(
        FollowupMode::Patch,
        f.event("user.message", None).base.id,
        f.event("blow_it_up.setup", None).base.id,
        vec![report.base.id],
    )
    .await;
    f.until("patch from a lone attacker",||f.db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='message.final' AND json_extract(payload,'$.content') LIKE 'PATCHED_CHAIN_PLAN:%')",[],|r|r.get::<_,bool>(0)).unwrap()).await;
    f.room.shutdown().await.unwrap();
}

async fn format_failover_chain(scenario: &str) {
    let f = Fixture::open(scenario).await;
    f.command("@all $tournament NO_CONSENSUS Build an authenticated service.")
        .await;
    f.finished("tournament", "COMPLETE").await;
    let question = f.event("user.message", None).base.id;
    let plan = f.event("tournament.entry", None).base.id;
    f.follow(FollowupMode::BlowItUp, question, plan, vec![])
        .await;
    f.finished("blow_it_up", "COMPLETE").await;
    let attack = f
        .event("contest.artifact", Some("blow_it_up.report"))
        .base
        .id;
    f.follow(FollowupMode::Patch, question, plan, vec![attack])
        .await;
    f.until("alternate patch", || f.db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='message.final' AND json_extract(payload,'$.content') LIKE 'PATCHED_CHAIN_PLAN:%')", [], |r| r.get::<_, bool>(0)).unwrap()).await;
    let failed: i64 = f.db.query_row("SELECT COUNT(*) FROM work WHERE context_id LIKE 'followup:%' AND status='failed' AND attempt=2", [], |r| r.get(0)).unwrap();
    assert_eq!(failed, 1, "champion must exhaust exactly one repair");
    let switches: i64 = f.db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='MODEL_FAILOVER'", [], |r| r.get(0)).unwrap();
    assert_eq!(switches, 1);
    if scenario == "patch-length" {
        let text: String = f.db.query_row("SELECT error_json FROM work WHERE context_id LIKE 'followup:%' AND status='failed'", [], |r| r.get(0)).unwrap();
        assert!(text.contains("answer was cut off"), "{text}");
        assert!(!text.contains("format"), "{text}");
    }
    let patched = f.event("message.final", None).base.id;
    f.follow(
        FollowupMode::NegativeNancy,
        question,
        patched,
        vec![attack, patched],
    )
    .await;
    f.finished("negative_nancy", "COMPLETE").await;
    let revised = f.event("negative_nancy.state", None).base.id;
    f.follow(FollowupMode::Prd, question, revised, vec![attack, patched])
        .await;
    f.finished("bass_ackwards_prd", "COMPLETE").await;
    let EnvelopePayload::ContestArtifact(report) = f
        .event("contest.artifact", Some("bass_ackwards_prd.report"))
        .content
    else {
        panic!()
    };
    let report = report.body.unwrap();
    let path = report["path"].as_str().unwrap();
    assert!(path.ends_with("-prd.md"), "{path}");
    assert!(!path.contains("rematch"));
    let switches: i64 = f.db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='MODEL_FAILOVER'", [], |r| r.get(0)).unwrap();
    assert_eq!(
        switches, 3,
        "Patch, Nancy revision and PRD finalization must each execute a replacement"
    );
    let saved = std::fs::read_to_string(path).unwrap();
    assert!(
        saved.contains("not agreed by the squad"),
        "fallback must disclose lack of consensus"
    );
    f.room.shutdown().await.unwrap();
}
#[tokio::test]
async fn format_exhaustion_switches_member_and_saves_prd_without_consensus() {
    format_failover_chain("patch-format").await;
}
#[tokio::test]
async fn length_cut_patch_asks_for_shorter_then_switches_member() {
    format_failover_chain("patch-length").await;
}
