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
        Self::open_sized(scenario, 5, OpenMode::Interactive).await
    }

    async fn open_sized(scenario: &str, members: usize, mode: OpenMode) -> Self {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized(scenario, 0, 0, members)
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
        config.agents = (0..members)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: String::new(),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = if scenario == "paid-singleton-429" {
            0.
        } else {
            200.
        };
        let roster = config.agents.iter().map(|a| a.nick.clone()).collect();
        let room = RoomHandle::open_with_client(
            config.clone(),
            "main",
            mode,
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
        let result = self.submit(text).await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    async fn submit(&self, text: &str) -> RequestResult {
        let ctx = parser::ParseContext {
            roster: self.roster.clone(),
            vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
            ..Default::default()
        };
        let meta = Default::default();
        self.room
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
            .await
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
                    prd_staged: false,
                    prd_free_roster: false,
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
                if let Some(ContestState::Selection(selection)) = self.room.state().await.active_contest
                    && selection.state == ContestSelectionStatus::AwaitingPick {
                    let result=self.room.submit(Request::ContestPick{request_id:EventId::new(),contest_id:selection.contest_id,nicks:selection.answers.iter().take(selection.required_picks as usize).map(|a|a.nick.clone()).collect()}).await;
                    assert!(matches!(result,RequestResult::Accepted{..}),"{result:?}");
                }
                let waiting:Option<(String,u64)>=self.db.query_row("SELECT contest_id,state_version FROM contests WHERE active=1 AND kind='census' AND json_extract(state_json,'$.status')='WAITING_FOR_PLAN'",[],|r|Ok((r.get(0)?,r.get::<_,i64>(1)? as u64))).ok();
                if let Some((contest,version))=waiting {
                    let result=self.room.submit(Request::CensusContinue{request_id:EventId::new(),contest_id:contest.parse().unwrap(),expected_state_version:version,plan_event_id:None,replacement_text:None}).await;
                    assert!(matches!(result,RequestResult::Accepted{..}),"{result:?}");
                }
                if let Some(pending) = squad_store::contest_steps::pending_human(&self.db).unwrap()
                {
                    let result = self
                        .room
                        .submit(Request::HumanAnswer {
                            request_id: EventId::new(),
                            contest_id: pending.contest_id,
                            expected_state_version: pending.state_version,
                            text: if self.db.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE kind='debug' AND active=1)",[],|r|r.get::<_,bool>(0)).unwrap() {Some("O1 resolver returned no address".into())} else {None},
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
        let state:String=self.db.query_row("SELECT COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",[kind],|r|r.get(0)).unwrap();
        assert_eq!(
            state,
            expected,
            "{kind}: {} / {:?}",
            self.db
                .query_row(
                    "SELECT state_json FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",
                    [kind],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            self.db
                .prepare("SELECT kind,status,error_json FROM work WHERE status='failed'")
                .unwrap()
                .query_map([], |r| Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?
                )))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        );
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
async fn compact_paid_ruling_quotes_and_sends_three_bounded_attempts() {
    let target = "x".repeat(4000);
    let command = format!("@all $blow_it_up ```{target}```");
    let mut standard = None::<ContestPreflight>;
    for (scenario, expected_visible) in
        [("attack-fallback", 4096), ("attack-fallback-compact", 2048)]
    {
        let f = Fixture::open_sized(scenario, 4, OpenMode::Interactive).await;
        f.command(&command).await;
        let EnvelopePayload::BlowItUpPreflight(plan) =
            f.event("blow_it_up.preflight", None).content
        else {
            panic!("missing frozen attack quote");
        };
        let contest_id = plan.contest_id;
        assert_eq!(plan.settings["ruleVisibleTokens"], expected_visible);
        assert_eq!(plan.settings["reservedAttempts"], 19);
        assert_eq!(plan.estimate.model_calls, 9);
        let micros = |usd: f64| (usd * 1_000_000.).round() as u64;
        let input = &plan.settings["stepInputBounds"];
        let attempt = |kind: &str, visible| {
            // Fixture prices are 1 micro per input token and 2 per output
            // token. The repair allowance includes the prior answer, JSON
            // framing and diagnostics. Medium reasoning adds 4,096 tokens.
            input[kind].as_u64().unwrap() + 4 * visible + 256 + 2048 + 2 * (visible + 4096)
        };
        let ceiling = 8 * attempt("blow_it_up.attack", 2048)
            + 8 * attempt("blow_it_up.challenge", 4096)
            + 3 * attempt("blow_it_up.rule", expected_visible);
        assert_eq!(micros(plan.estimate.reserved_usd), ceiling);
        if let Some(standard) = &standard {
            assert_eq!(
                plan.settings["stepInputBounds"],
                standard.settings["stepInputBounds"]
            );
            // Each of the three ruling attempts loses 2,048 output tokens
            // (2 micros each) and four repair-input bytes per removed token
            // (1 micro per byte under the conservative fixture bound).
            assert_eq!(
                micros(standard.estimate.reserved_usd) - micros(plan.estimate.reserved_usd),
                3 * 2048 * (2 + 4)
            );
        } else {
            standard = Some(plan);
        }
        f.finished("blow_it_up", "COMPLETE").await;
        let mut ruling = Vec::new();
        for body in f.server.chat_bodies() {
            let Some((_, input)) = body["messages"][1]["content"]
                .as_str()
                .and_then(|prompt| prompt.split_once("Authorized input: "))
            else {
                continue;
            };
            let Some(Ok(input)) = serde_json::Deserializer::from_str(input)
                .into_iter::<serde_json::Value>()
                .next()
            else {
                continue;
            };
            if input.get("tallies").is_some() {
                assert_eq!(
                    body["max_tokens"].as_u64().unwrap()
                        - body["reasoning"]["max_tokens"].as_u64().unwrap_or(0),
                    expected_visible
                );
                let mut input = input;
                // Parallel challenge answers may be projected in a different
                // order on a subsequent send. Compare every evidence row.
                input["challenges"]
                    .as_array_mut()
                    .unwrap()
                    .sort_by_cached_key(|row| row.to_string());
                ruling.push((body["model"].as_str().unwrap().to_owned(), input));
            }
        }
        assert_eq!(ruling.len(), 3);
        assert_eq!(ruling[0].0, "fixture/judge");
        assert_eq!(ruling[1].0, "fixture/judge");
        assert!(ruling[2].0.starts_with("fixture/member"));
        assert!(ruling[0].1.to_string().contains(&target));
        assert_eq!(ruling[0].1, ruling[1].1);
        // The participant must abstain from ruling on their own vectors.
        let pool = squad_store::blow_it_up::pool(&f.db, contest_id).unwrap();
        let participant = ruling[2].0.strip_prefix("fixture/").unwrap();
        let own: Vec<_> = pool
            .provenance
            .iter()
            .filter(|entry| entry.attacker.as_str() == participant)
            .map(|entry| entry.vector_id.as_str())
            .collect();
        assert!(!own.is_empty());
        let mut expected = ruling[0].1.clone();
        for rows in ["vectors", "challenges"] {
            expected[rows]
                .as_array_mut()
                .unwrap()
                .retain(|row| !own.contains(&row["vectorId"].as_str().unwrap()));
        }
        expected["tallies"]["vectors"]
            .as_array_mut()
            .unwrap()
            .retain(|row| !own.contains(&row["vectorId"].as_str().unwrap()));
        assert_eq!(expected, ruling[2].1);
        f.room.shutdown().await.unwrap();
    }

    let f = Fixture::open_sized("attack-context-refusal", 4, OpenMode::Interactive).await;
    let spend = || {
        f.db.query_row(
        "SELECT COALESCE(SUM(spent_micros),0), COALESCE(SUM(reserved_micros),0) FROM spend_daily",
        [], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
    ).unwrap()
    };
    let before = spend();
    let result = f.submit(&command).await;
    assert!(
        matches!(result, RequestResult::Rejected { error, .. } if error.code == ErrorCode::CONTEXT_TOO_LARGE)
    );
    assert!(f.server.chat_bodies().is_empty());
    assert_eq!(
        f.db.query_row(
            "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id IS NOT NULL",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(spend(), before);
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
        assert_eq!(&models[..2], &["fixture/judge", "fixture/judge"]);
        // Both outcomes use two primary attempts and one participant attempt.
        // An invalid participant response leaves the accepted findings unruled.
        assert_eq!(models.len(), 3, "{models:?}");
        assert!(models[2].starts_with("fixture/member"));
        let ruling_models = f
            .server
            .chat_bodies()
            .iter()
            .filter_map(|body| {
                let prompt = body["messages"][1]["content"].as_str()?;
                let (_, input) = prompt.split_once("Authorized input: ")?;
                let input = serde_json::Deserializer::from_str(input)
                    .into_iter::<serde_json::Value>()
                    .next()?
                    .ok()?;
                input.get("tallies")?;
                Some(body["model"].as_str()?.to_owned())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            ruling_models, models,
            "every recorded ruling attempt reached the fixture"
        );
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

async fn singleton_smoke(mode: &str, command: &str) {
    eprintln!("faulted singleton smoke: {mode}");
    let f = Fixture::open("singleton-429").await;
    f.command(command).await;
    f.finished(
        mode,
        if mode == "debate" {
            "COMPLETED"
        } else {
            "COMPLETE"
        },
    )
    .await;
    let replacements:i64=f.db.query_row("SELECT COUNT(*) FROM work WHERE status='failed' AND json_extract(scheduling_meta,'$.replacedBy') IS NOT NULL",[],|r|r.get(0)).unwrap();
    assert!(replacements > 0, "{mode} must use a replacement");
    let completed: i64 = f
        .db
        .query_row(
            "SELECT COUNT(*) FROM work old JOIN work replacement
               ON replacement.work_id=json_extract(old.scheduling_meta,'$.replacedBy')
             WHERE old.status='failed' AND replacement.status='completed'
               AND json_extract(old.scheduling_meta,'$.binding.model')
                   <> json_extract(replacement.scheduling_meta,'$.binding.model')
               AND json_extract(old.scheduling_meta,'$.planId')
                   IS json_extract(replacement.scheduling_meta,'$.planId')
               AND json_extract(old.scheduling_meta,'$.attemptReservationMicros')
                   IS json_extract(replacement.scheduling_meta,'$.attemptReservationMicros')
               AND json_extract(old.scheduling_meta,'$.selectedPriceClass')
                   IS json_extract(replacement.scheduling_meta,'$.selectedPriceClass')
               AND (SELECT COUNT(*) FROM admission_starts s
                    WHERE s.generation_work_id=old.work_id
                      AND s.generation_attempt=json_extract(old.scheduling_meta,'$.knownResponseAttempt')
                      AND s.state<>'abandoned')=?1
               AND (SELECT COUNT(*) FROM admission_starts s
                    WHERE s.generation_work_id=old.work_id
                      AND s.generation_attempt=json_extract(old.scheduling_meta,'$.knownResponseAttempt')
                      AND s.state='settled' AND s.outcome_status=429
                      AND s.estimated=0 AND s.settled_cost_micros=0
                      AND s.generation_no_charge=1)=?1",
            [constants::MAX_RATE_LIMIT_SENDS],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        completed > 0,
        "{mode} must accept output from a different model under the original admission after exhausting the rejected sends"
    );
    let successor_counts: Vec<i64> =
        f.db.prepare(
            "SELECT COUNT(candidate.work_id)
           FROM work old
           JOIN work chosen ON chosen.work_id=json_extract(old.scheduling_meta,'$.replacedBy')
           JOIN work candidate ON candidate.kind=chosen.kind AND candidate.target=chosen.target
             AND candidate.step_id IS chosen.step_id AND candidate.context_id=chosen.context_id
             AND candidate.round IS chosen.round AND candidate.replay IS chosen.replay
             AND candidate.trigger_event_id=chosen.trigger_event_id AND candidate.rowid>old.rowid
          WHERE old.status='failed' AND chosen.status='completed'
          GROUP BY old.work_id",
        )
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        !successor_counts.is_empty(),
        "{mode} had no successful successor"
    );
    assert!(
        successor_counts.iter().all(|count| *count == 1),
        "{mode}: {successor_counts:?}"
    );
    f.room.shutdown().await.unwrap();
}
#[tokio::test]
async fn paid_429_successor_settles_once_under_the_original_approval() {
    let f = Fixture::open("paid-singleton-429").await;
    let ledger = || {
        f.db.query_row(
        "SELECT COALESCE(SUM(spent_micros),0), COALESCE(SUM(reserved_micros),0), COALESCE(SUM(unknown_calls),0) FROM spend_daily",
        [], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)),
    ).unwrap()
    };
    let (startup_spent, 0, 0) = ledger() else {
        panic!("startup has unsettled charges")
    };
    let result = f
        .submit("@all $forecast Will the project launch by 2027-12-31?")
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("paid forecast needs approval: {result:?}");
    };
    assert!(plan.estimate.reserved_usd > 0.);
    assert!(f.server.chat_bodies().is_empty());
    let approved = f
        .room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(approved, RequestResult::Accepted { .. }),
        "{approved:?}"
    );
    f.finished("forecast", "COMPLETE").await;
    f.room.shutdown().await.unwrap();

    let plan_id = plan.plan_id.to_string();
    let replacements =
        f.db.prepare(
            "SELECT predecessor.work_id, successor.work_id
         FROM work predecessor JOIN work successor
           ON successor.work_id=json_extract(predecessor.scheduling_meta,'$.replacedBy')
         WHERE predecessor.target='judge' AND predecessor.status='failed'
           AND successor.status='completed'
           AND json_extract(predecessor.scheduling_meta,'$.planId')=?1
           AND json_extract(successor.scheduling_meta,'$.planId')=?1
           AND predecessor.kind=successor.kind
           AND predecessor.step_id IS successor.step_id",
        )
        .unwrap()
        .query_map([&plan_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        replacements.len(),
        2,
        "one replacement for each judge stage"
    );
    let count = |sql: &str, identity: &str| {
        f.db.query_row(sql, [identity], |row| row.get::<_, i64>(0))
            .unwrap()
    };
    for (old, successor) in &replacements {
        assert_eq!(
            count(
                "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=? AND state='settled' AND outcome_status=429 AND generation_no_charge=1 AND settled_cost_micros=0",
                old
            ),
            i64::from(constants::MAX_RATE_LIMIT_SENDS)
        );
        assert_eq!(
            count(
                "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=?",
                successor
            ),
            1
        );
        assert_eq!(
            count(
                "SELECT settled_cost_micros FROM admission_starts WHERE generation_work_id=? AND state='settled' AND estimated=0 AND provider_request_id='gen-fixture-1'",
                successor
            ),
            45
        );
    }
    assert_eq!(
        count(
            "SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.planId')=? AND json_extract(payload,'$.confirmation')='explicit'",
            &plan_id
        ),
        1
    );
    assert_eq!(
        count(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE plan_id=?",
            &plan_id
        ),
        0
    );
    let billable = count(
        "SELECT COUNT(*) FROM admission_starts s JOIN work w ON w.work_id=s.generation_work_id WHERE json_extract(w.scheduling_meta,'$.planId')=? AND s.state='settled' AND s.estimated=0 AND s.settled_cost_micros=45",
        &plan_id,
    );
    let total = count(
        "SELECT COUNT(*) FROM admission_starts s JOIN work w ON w.work_id=s.generation_work_id WHERE json_extract(w.scheduling_meta,'$.planId')=?",
        &plan_id,
    );
    assert_eq!(billable, 12);
    assert_eq!(
        total - billable,
        2 * i64::from(constants::MAX_RATE_LIMIT_SENDS)
    );
    assert_eq!(ledger(), (startup_spent + 45 * billable, 0, 0));
}

#[tokio::test]
async fn singleton_uncertain_429_history_never_posts_a_replacement() {
    let f = Fixture::open("singleton-429").await;
    f.command("@all $forecast UNCERTAIN_429_WITNESS: Will the project launch by 2027-12-31?")
        .await;
    f.until("accepted idless failure records an unknown native wire", || {
        f.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM admission_starts WHERE state='unknown' AND generation_work_id IS NOT NULL)",
            [], |row| row.get::<_, bool>(0),
        ).unwrap()
    }).await;
    f.room.shutdown().await.unwrap();
    let (zeros, unknown, work): (i64, i64, i64) = f.db.query_row(
        "SELECT SUM(state='settled' AND outcome_status=429 AND settled_cost_micros=0 AND generation_no_charge=1),
                SUM(state='unknown' AND provider_request_id IS NULL),
                COUNT(DISTINCT generation_work_id)
           FROM admission_starts WHERE generation_work_id IS NOT NULL",
        [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).unwrap();
    assert_eq!((zeros, unknown, work), (3, 1, 1));
    assert_eq!(f.db.query_row(
        "SELECT COUNT(*) FROM work WHERE json_extract(scheduling_meta,'$.replacedBy') IS NOT NULL",
        [], |row| row.get::<_, i64>(0),
    ).unwrap(), 0);
    let requests = f.server.chat_bodies();
    assert_eq!(requests.len(), 4);
    assert!(
        requests
            .iter()
            .all(|request| request["model"] == "fixture/judge")
    );
}

macro_rules! singleton_smoke_test {
    ($name:ident, $mode:literal, $command:literal) => {
        #[tokio::test]
        async fn $name() {
            singleton_smoke($mode, $command).await;
        }
    };
}
singleton_smoke_test!(
    singleton_census,
    "census",
    "$CENSUS_PASSES=1 @all $census Build a database service"
);
singleton_smoke_test!(
    singleton_crosscheck,
    "crosscheck",
    "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff."
);
singleton_smoke_test!(
    singleton_grill,
    "grill",
    "$GRILL_ROUNDS=1 @all $grill Build a database service"
);
singleton_smoke_test!(
    singleton_debate,
    "debate",
    "@member0 @member1 $debate Compare offline designs @judge"
);
singleton_smoke_test!(
    singleton_probe,
    "probe",
    "@all $probe Intermittent noise, fan ruled out, inspect indicator only"
);
singleton_smoke_test!(
    singleton_forge,
    "forge",
    "@all $forge Write a concise announcement -- Keep it direct"
);
singleton_smoke_test!(
    singleton_forecast,
    "forecast",
    "@all $forecast Will the project launch by 2027-12-31?"
);
singleton_smoke_test!(singleton_decide, "decide", "@all $decide Choose a database");
singleton_smoke_test!(
    singleton_negotiate,
    "negotiate",
    "$NEGOTIATE_ROUNDS=1 @all $negotiate Reliable delivery -- Supplier needs cash"
);
singleton_smoke_test!(
    singleton_readback,
    "readback",
    "@all $readback The service retains records. The operator deletes backups. The client retries requests."
);
singleton_smoke_test!(singleton_debug, "debug", "@all $debug DNS resolution fails");
singleton_smoke_test!(
    singleton_trace,
    "trace",
    "@all $trace Retention\n--\nRecords are retained for thirty days."
);
singleton_smoke_test!(
    singleton_rank,
    "rank",
    "@all $rank User impact\n--\nRepair data loss\nImprove search\nRefresh icons"
);
singleton_smoke_test!(
    singleton_survey,
    "survey",
    "@all $survey Why test software?"
);
singleton_smoke_test!(
    singleton_tune,
    "tune",
    "$TUNE_GENERATIONS=1 @all $tune Answer clearly\n--\nprovide helpful concise answers"
);

#[tokio::test]
async fn nancy_critique_cutoffs_exhaust_repair_instead_of_becoming_nonanswers() {
    let f = Fixture::open("chaos-chain").await;
    f.command("@member0 $negative_nancy ```A bounded local service.``` --rounds 1")
        .await;
    f.finished("negative_nancy", "COMPLETE").await;
    // @member0 selects the author; Nancy still critiques with the whole room.
    // Its two cut-off critique seats must forfeit after repair, while the
    // other four critics finish. A parallel seat is not a single-seat step.
    let failed:i64=f.db.query_row("SELECT COUNT(*) FROM work WHERE kind='negative_nancy.attack' AND target='member0' AND status='failed' AND attempt=2",[],|r|r.get(0)).unwrap();
    assert_eq!(
        failed, 2,
        "both critique rounds must exhaust repair instead of accepting a cut-off nonanswer"
    );
    let invalid_completions:i64=f.db.query_row("SELECT COUNT(*) FROM work WHERE kind='negative_nancy.attack' AND target='member0' AND status='completed'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        invalid_completions, 0,
        "a cut-off critique cannot become an accepted off-task answer"
    );
    let completed: i64 =
        f.db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind='negative_nancy.attack' AND status='completed'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(completed, 8, "the other four critics finish both phases");
    f.room.shutdown().await.unwrap();
}
