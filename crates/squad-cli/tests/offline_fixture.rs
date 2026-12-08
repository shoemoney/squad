//! Same provider as the launchable example, exercised through the real room.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

async fn run(command: &str) {
    run_scenario(command, "happy").await;
}
async fn run_scenario(command: &str, scenario: &str) {
    run_expected(command, scenario, false).await;
}
async fn run_expected(command: &str, scenario: &str, malformed: bool) {
    run_roster(command, scenario, malformed, false, None).await;
}
async fn run_roster(
    command: &str,
    scenario: &str,
    malformed: bool,
    full_roster: bool,
    expect_pending: Option<bool>,
) {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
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
    config.agents = (0..6)
        .map(|i| config::AgentConfig {
            nick: format!("member{i}").parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    if full_roster || command.contains("perplexity") {
        config.agents.push(config::AgentConfig {
            nick: "perplexity".parse().unwrap(),
            model: "perplexity/sonar-pro-search".into(),
            persona: String::new(),
            reasoning_effort: None,
        });
    }
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 200.;
    let allowance = match expect_pending {
        Some(true) => 1.,
        Some(false) => 20.,
        None => 100.,
    };
    config.budget.debate_confirm_usd = allowance;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap();
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
        ..Default::default()
    };
    let meta = Default::default();
    let parsed = parse(command, &meta, &ctx).unwrap();
    let result = room
        .submit(
            Request::from_parsed_with_context(
                EventId::new(),
                parsed,
                &meta,
                &ctx,
                expect_pending.is_none(),
            )
            .unwrap(),
        )
        .await;
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    let result =
        if let Some(must_review) = expect_pending {
            let quote_json: String = db.query_row(
            "SELECT payload FROM events WHERE kind='tournament.preflight' ORDER BY seq LIMIT 1",
            [], |row| row.get(0),
        ).unwrap();
            let quote: tournament::TournamentPreflight = serde_json::from_str(&quote_json).unwrap();
            let price = &quote.base.estimate;
            let ceiling = quote.base.settings["worstCaseUsd"].as_f64().unwrap();
            let micros = |usd: f64| (usd * 1_000_000.).round() as u64;
            assert_eq!(
                (
                    micros(price.estimated_usd),
                    micros(price.reserved_usd),
                    micros(ceiling),
                    price.model_calls
                ),
                (585_364, 878_046, 8_862_894, 21)
            );
            assert_eq!(quote.base.participants.len(), 4);
            assert!(price.estimated_usd < allowance);
            assert_eq!(ceiling > allowance, must_review);
            assert_eq!(quote.base.confirmation_required, must_review);
            if must_review {
                let RequestResult::PendingConfirmation {
                    preflight: PendingPreflight::Contest(plan),
                    ..
                } = result
                else {
                    panic!("{command}: expected pending confirmation, got {result:?}");
                };
                assert_eq!(plan, quote.base);
                assert!(
                    server.chat_bodies().is_empty(),
                    "review cannot send generation requests"
                );
                room.submit(Request::ContestConfirm {
                    request_id: EventId::new(),
                    contest_id: plan.contest_id,
                    plan_id: plan.plan_id,
                })
                .await
            } else {
                result
            }
        } else {
            result
        };
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{command}: {result:?}"
    );
    if expect_pending == Some(false) {
        // This separate control ends after proving direct admission. The
        // reviewed fixture still exercises the complete help-example workflow.
        room.shutdown().await.unwrap();
        return;
    }
    let mut human_steps = 0;
    let done=squad_test_support::timeout(Duration::from_secs(90), "offline_fixture.rs::run_expected",async {
        loop {
            let status: Option<(bool,String)>=db.query_row("SELECT active=0,COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests ORDER BY rowid DESC LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).ok();
            if let Some((true,status))=status { let expected=if malformed {"FAILED"} else if command.contains("$debate") {"COMPLETED"} else {"COMPLETE"};
                if status!=expected {
                    let errors:Vec<String>=db.prepare("SELECT COALESCE(error_json,'') FROM work").unwrap().query_map([],|r|r.get(0)).unwrap().map(Result::unwrap).collect();
                    panic!("{command}: {status}: {errors:?}");
                } break; }
            if let Some(ContestState::Selection(selection)) = room.state().await.active_contest
                && selection.state == ContestSelectionStatus::AwaitingPick {
                let receipt=room.submit(Request::ContestPick {request_id:EventId::new(),contest_id:selection.contest_id,nicks:(0..selection.required_picks).map(|i|format!("member{i}").parse().unwrap()).collect()}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            let raw: String=db.query_row("SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",[],|r|r.get(0)).unwrap();
            let state:serde_json::Value=serde_json::from_str(&raw).unwrap();
            if state["status"]=="WAITING_FOR_PLAN" {
                let receipt=room.submit(Request::CensusContinue { request_id:EventId::new(),contest_id:serde_json::from_value(state["contestId"].clone()).unwrap(),expected_state_version:state["stateVersion"].as_u64().unwrap(),plan_event_id:None,replacement_text:None}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            if let Some(pending) = squad_store::contest_steps::pending_human(&db).unwrap() {
                human_steps += 1;
                let text = if command.contains("$debug") {Some("O1 resolver returned no address".into())} else {None};
                let receipt=room.submit(Request::HumanAnswer {request_id:EventId::new(),contest_id:pending.contest_id,expected_state_version:pending.state_version,text}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await;
    if let Err(timeout) = done {
        let state: String = db
            .query_row(
                "SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let errors: Vec<String> = db
            .prepare("SELECT COALESCE(error_json,'') FROM work")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        panic!("{timeout}; {command}: {state}; {errors:?}");
    }
    let failures: Vec<(String, String)> = db
        .prepare("SELECT kind,error_json FROM work WHERE error_json IS NOT NULL")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    if malformed {
        assert!(
            failures
                .iter()
                .any(|(_, error)| error.contains("MODE_INVALID_OUTPUT")),
            "{failures:?}"
        );
    } else {
        assert!(
            failures.is_empty(),
            "happy fixture must not hide failed work: {failures:?}"
        );
    }
    if scenario == "human-steps" {
        assert!(human_steps > 0);
    }
    squad_test_support::timeout(
        Duration::from_secs(3),
        "offline_fixture.rs::run_expected",
        async {
            loop {
                let state = room.state().await;
                let mut events = Vec::new();
                let mut cursor = None;
                loop {
                    let page = room.events_after(cursor, 500).await.unwrap();
                    if page.is_empty() {
                        break;
                    }
                    cursor = page.last().map(|e| e.commit.seq);
                    events.extend(page);
                }
                let budget = events
                    .iter()
                    .rev()
                    .find_map(|event| match &event.content {
                        EnvelopePayload::BudgetState(b) => Some(b),
                        _ => None,
                    })
                    .expect("published accounting");
                // A midnight boundary may give these two observations distinct
                // local days. Each must converge to its own durable balance.
                let ledger = |day: &str| -> (f64, f64) {
                    let (spent, held): (i64, i64) = db.query_row(
                        "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily WHERE day=?",
                        [day], |r| Ok((r.get(0)?,r.get(1)?))
                    ).unwrap();
                    (spent as f64 / 1e6, held as f64 / 1e6)
                };
                if (budget.spent_usd, budget.reserved_usd) == ledger(&budget.day)
                    && (state.daily_spend.spent_usd, state.daily_spend.reserved_usd)
                        == ledger(&state.daily_spend.day)
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .expect("live balance must converge to the durable reservation release");
    assert_fixture_transcript_is_human(&room, command).await;
    room.shutdown().await.unwrap();
}
macro_rules! mode {
    ($name:ident,$command:expr) => {
        #[tokio::test]
        async fn $name() {
            run($command).await;
        }
    };
}
mode!(
    happy_debate,
    "@member0 @member1 $debate Compare designs @judge"
);
mode!(
    happy_rank,
    "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons"
);

mode!(
    happy_readback,
    "@all $readback The service retains records. The operator deletes backups. The client retries requests."
);

#[tokio::test]
async fn human_steps_reaches_real_answer_gate() {
    run_scenario("@all $debug DNS resolution fails", "human-steps").await;
}

#[tokio::test]
async fn malformed_members_report_mode_invalid_output() {
    run_expected(
        "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
        "malformed",
        true,
    )
    .await;
}

#[tokio::test]
async fn seven_member_room_completes_rank_without_response_format_and_debate_with_perplexity() {
    run("@all $rank prioritize by user impact for the perplexity fixture\n--\nRepair data loss\nImprove search\nRefresh icons").await;
    run("@member0 @perplexity $debate Compare release approaches @judge").await;
}

#[tokio::test]
async fn seven_member_all_and_perplexity_replies_preserve_sources_and_actual_cost() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let env = server
        .environment()
        .lines()
        .map(|line| {
            let (k, v) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            (k.to_owned(), v.trim_matches('\'').to_owned())
        })
        .collect::<BTreeMap<_, _>>();
    let root = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let config = SquadConfig::load_with_env(&options, &env).unwrap();
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap();
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    let (startup_spent, startup_reserved, startup_unknown): (i64, i64, i64) = db
        .query_row(
            "SELECT COALESCE(SUM(spent_micros),0), COALESCE(SUM(reserved_micros),0),
                    COALESCE(SUM(unknown_calls),0) FROM spend_daily",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((startup_reserved, startup_unknown), (0, 0));
    for (command, count) in [
        ("@all Give a release tip", 7_i64),
        ("@perplexity Give a source", 8),
    ] {
        let ctx = parser::ParseContext {
            roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        let meta = Default::default();
        let parsed = parse(command, &meta, &ctx).unwrap();
        assert!(matches!(
            room.submit(
                Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true)
                    .unwrap()
            )
            .await,
            RequestResult::Accepted { .. }
        ));
        squad_test_support::timeout(Duration::from_secs(30), "offline_fixture.rs::seven_member_all_and_perplexity_replies_preserve_sources_and_actual_cost", async {
            loop {
                let n: i64 = db
                    .query_row(
                        "SELECT COUNT(*) FROM work WHERE status='completed'",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                if n == count {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
    }
    let events = squad_store::events::page(&db, None, usize::MAX).unwrap();
    let sources=events.iter().filter(|e| matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.content.contains("Sources\n- https://example.com/fixture-source"))).count();
    assert_eq!(sources, 2);
    let accounts = events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::UsageRecord(_)))
        .count();
    let budgets = events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::BudgetState(_)))
        .count();
    eprintln!(
        "eight replies: {accounts} UsageRecord events, {budgets} BudgetState events, {} total events",
        events.len()
    );
    assert!(accounts <= 8 * 6, "per-chunk accounting: {accounts}");
    let mut per_work = BTreeMap::new();
    for event in &events {
        if let EnvelopePayload::UsageRecord(record) = &event.content {
            *per_work.entry(record.work_id).or_insert(0usize) += 1;
        }
    }
    assert_eq!(per_work.len(), 8);
    assert!(per_work.values().all(|count| *count == 3), "{per_work:?}");

    room.shutdown().await.unwrap();
    let (physical, jobs, actual, estimated): (i64, i64, i64, i64) = db.query_row(
        "SELECT COUNT(*), COUNT(DISTINCT generation_work_id), COALESCE(SUM(settled_cost_micros),0), COALESCE(SUM(estimated),0)
         FROM admission_starts WHERE state='settled' AND generation_work_id IS NOT NULL",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    ).unwrap();
    assert_eq!((physical, jobs, estimated), (8, 8, 0));
    let (spent, reserved, unknown): (i64, i64, i64) = db
        .query_row(
            "SELECT SUM(spent_micros), SUM(reserved_micros), SUM(unknown_calls) FROM spend_daily",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert!(actual > 0);
    assert_eq!((spent, reserved, unknown), (startup_spent + actual, 0, 0));

    assert!(events.iter().any(|e| matches!(&e.content,EnvelopePayload::UsageRecord(u) if u.provider_metadata.contains_key("citations") && u.provider_metadata.contains_key("search_results"))));
}

async fn tournament_help_case(must_review: bool) {
    let example = squad_tui::help::topic(squad_tui::help::HelpContext::Tournament)
        .commands
        .iter()
        .find(|(command, _)| command.starts_with("$tournament "))
        .unwrap()
        .0;
    run_roster(example, "happy", false, true, Some(must_review)).await;
}

#[tokio::test]
async fn help_example_tournament() {
    tournament_help_case(true).await;
}

#[tokio::test]
async fn help_example_tournament_admits_directly_when_under_allowance() {
    tournament_help_case(false).await;
}
#[tokio::test]
async fn session_navigation_uses_real_index_and_failed_destination_keeps_current_room_usable() {
    use squad_tui::session_picker::SessionNavigation;
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let first = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let second = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let env = server
        .environment()
        .lines()
        .map(|line| {
            let (k, v) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            (k.to_owned(), v.trim_matches('\'').to_owned())
        })
        .collect();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(first.data_dir.clone()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    let config = SquadConfig::load_with_env(&options, &env).unwrap();
    let current = RoomHandle::open(config.clone(), "main", OpenMode::Interactive)
        .await
        .unwrap();
    let navigation = squad_cli::sessions::Navigation {
        config,
        root: root.path().into(),
    };
    assert_eq!(navigation.list().unwrap().len(), 2);
    // Another open of the locked current room fails; the original remains usable.
    assert!(navigation.open(&first.id).await.is_err());
    assert!(current.try_state().await.is_ok());
    let (_, next) = navigation.open(&second.id).await.unwrap();
    assert_eq!(navigation.list().unwrap()[0].id, second.id);
    next.shutdown().await.unwrap();
    current.shutdown().await.unwrap();
}

mode!(
    happy_negative_nancy_1,
    "@all $negative_nancy --rounds 1 All requests are accepted without authentication."
);
// Exercise every mode's production transcript after every event and in
// saved history. Raw artifacts remain available through F7.
async fn assert_fixture_transcript_is_human(room: &RoomHandle, command: &str) {
    use squad_tui::{
        composed::Composed,
        fx::{FeedOrigin, FxQueue},
        session::Session,
    };
    let mut session = Session::default();
    let mut composed = Composed::default();
    let mut queue = FxQueue::new();
    let mut cursor = None;
    let mut human_context = squad_cli::output::HumanContext::default();
    loop {
        let page = room.events_after(cursor, 500).await.unwrap();
        if page.is_empty() {
            break;
        }
        cursor = page.last().map(|e| e.commit.seq);
        for event in page {
            assert_default_headless_result(&event, command, &mut human_context);
            session.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut queue,
            );
            assert_rendered_transcript(&session, &mut composed, command);
        }
    }
    assert_rendered_transcript(&session, &mut composed, command);
}

fn assert_default_headless_result(
    event: &CommittedEnvelope,
    command: &str,
    context: &mut squad_cli::output::HumanContext,
) {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    squad_cli::output::Output {
        quiet: false,
        json: false,
        stdout: &mut stdout,
        stderr: &mut stderr,
    }
    .human_event_with_context(event, None, context)
    .unwrap();
    let output = String::from_utf8(stdout).unwrap();
    let normalized = output.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        !output.contains(&event.base.id.to_string()),
        "internal event identity in {command}: {output}"
    );
    if matches!(
        &event.content,
        EnvelopePayload::CensusReport(_)
            | EnvelopePayload::CrosscheckReport(_)
            | EnvelopePayload::SurveyReport(_)
            | EnvelopePayload::ProbeReport(_)
    ) || matches!(&event.content, EnvelopePayload::ContestArtifact(artifact) if artifact.audience == Some(ArtifactAudience::Human) && artifact.artifact_kind.as_str().ends_with(".report"))
    {
        assert!(
            !normalized.is_empty(),
            "a completed human report was omitted for {command}: {}",
            serde_json::to_value(&event.content).unwrap()["kind"]
        );
    }
    match &event.content {
        EnvelopePayload::ContestArtifact(artifact) => {
            let value = artifact.body.as_ref().unwrap_or(&artifact.data);
            match artifact.artifact_kind.as_str() {
                "forecast.report" => {
                    let report: forecast::ForecastReport =
                        serde_json::from_value(value.clone()).unwrap();
                    assert!(normalized.contains("Pooled probability:"), "{output}");
                    assert!(
                        normalized.contains(
                            &report
                                .frame
                                .question
                                .as_str()
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                        ),
                        "{output}"
                    );
                }
                "decide.report" => {
                    let report: decide::DecideReport =
                        serde_json::from_value(value.clone()).unwrap();
                    for option in report.options {
                        assert!(
                            normalized.contains(option.name.as_str()),
                            "missing option {}: {output}",
                            option.name
                        );
                    }
                }
                "forge.report" => {
                    let report: forge::ForgeReport = serde_json::from_value(value.clone()).unwrap();
                    let body = report.body.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert_eq!(
                        normalized.matches(&body).count(),
                        1,
                        "mirrored artifact repeated or missing in {output}"
                    );
                }
                _ => {}
            }
        }
        EnvelopePayload::GrillQuestion(questions) => {
            for text in &questions.questions {
                assert!(
                    normalized.contains(&text.split_whitespace().collect::<Vec<_>>().join(" ")),
                    "{output}"
                );
            }
        }
        EnvelopePayload::GrillAnswer(answers) => {
            for answer in &answers.answers {
                assert!(
                    normalized.contains(
                        &answer
                            .answer
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    "{output}"
                );
            }
        }
        _ => {}
    }
}
fn assert_rendered_transcript(
    session: &squad_tui::session::Session,
    composed: &mut squad_tui::composed::Composed,
    command: &str,
) {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::fx::{ColorTier, Palette};
    let palette = Palette::new(ColorTier::NoColor);
    composed.prepare(session, 80, &palette);
    let area = Rect::new(0, 0, 80, 24);
    for top in (0..composed.transcript.total_rows()).step_by(24) {
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            top,
            area,
            &mut buffer,
            &palette,
        );
        for y in 0..24 {
            let line = (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>();
            assert_human_line(command, &line);
        }
    }
    if let Some(notice) = &session.last_error {
        assert_human_line(command, notice);
    }
}
fn assert_human_line(command: &str, line: &str) {
    assert!(
        !line.contains("{\"") && !line.contains("\":"),
        "serialized object in {command}: {line}"
    );
    let uuid = line.as_bytes().windows(36).any(|value| {
        value.iter().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                *b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    });
    assert!(!uuid, "internal identifier in {command}: {line}");
    for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
        let camel = word.as_bytes().windows(3).any(|b| {
            b[0].is_ascii_lowercase() && b[1].is_ascii_uppercase() && b[2].is_ascii_lowercase()
        });
        assert!(
            !camel
                || [
                    "OpenRouter",
                    "PgUp",
                    "PgDn",
                    "Chao1",
                    "EnvGuard",
                    "ContainerCop",
                    "DevMood"
                ]
                .contains(&word),
            "internal camelCase key in {command}: {line}"
        );
    }
}
