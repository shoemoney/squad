//! `/save` result artifacts rendered from the real exporter over the offline fixture room.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
#[path = "../../squad-core/tests/support/result_readability.rs"]
mod readability;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

pub struct Driven {
    pub room: RoomHandle,
    pub contest: ContestId,
    pub kind: ContestKind,
    pub full: String,
    failed: bool,
    _root: tempfile::TempDir,
    _server: offline::OfflineServer,
}

async fn drive(command: &str, scenario: &str, kind: ContestKind) -> Driven {
    drive_with_session(command, scenario, kind, false).await
}
async fn drive_with_session(
    command: &str,
    scenario: &str,
    kind: ContestKind,
    managed: bool,
) -> Driven {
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
            model: format!(
                "fixture/member{}",
                if scenario == "one-member-rejected" {
                    let failed = if command.contains("$debate") { 1 } else { 5 };
                    if i == failed {
                        0
                    } else if i == 0 {
                        failed
                    } else {
                        i
                    }
                } else {
                    i
                }
            ),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 200.;
    config.budget.debate_confirm_usd = 100.;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap();
    if managed {
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        db.execute_batch("CREATE TABLE IF NOT EXISTS session_meta(id TEXT PRIMARY KEY, created INTEGER NOT NULL, opened INTEGER NOT NULL); INSERT INTO session_meta VALUES ('01900000-0000-7000-8000-000000000099',0,0);").unwrap();
    }
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
        ..Default::default()
    };
    let meta = Default::default();
    let parsed = parse(command, &meta, &ctx).unwrap();
    let result = room
        .submit(
            Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true).unwrap(),
        )
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{command}: {result:?}"
    );
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    squad_test_support::timeout(Duration::from_secs(90), "save_artifacts.rs::drive", async {
        loop {
            let status: Option<(bool, String)> = db
                .query_row(
                    "SELECT active=0,COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests ORDER BY rowid DESC LIMIT 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .ok();
            if let Some((true, _)) = status {
                break;
            }
            if let Some(ContestState::Selection(selection)) = room.state().await.active_contest
                && selection.state == ContestSelectionStatus::AwaitingPick
            {
                let receipt = room
                    .submit(Request::ContestPick {
                        request_id: EventId::new(),
                        contest_id: selection.contest_id,
                        nicks: vec!["member0".parse().unwrap()],
                    })
                    .await;
                assert!(matches!(receipt, RequestResult::Accepted { .. }), "{receipt:?}");
            }
            let raw: String = db
                .query_row("SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1", [], |r| r.get(0))
                .unwrap();
            let state: serde_json::Value = serde_json::from_str(&raw).unwrap();
            if state["status"] == "WAITING_FOR_PLAN" {
                let receipt = room
                    .submit(Request::CensusContinue {
                        request_id: EventId::new(),
                        contest_id: serde_json::from_value(state["contestId"].clone()).unwrap(),
                        expected_state_version: state["stateVersion"].as_u64().unwrap(),
                        plan_event_id: None,
                        replacement_text: None,
                    })
                    .await;
                assert!(matches!(receipt, RequestResult::Accepted { .. }), "{receipt:?}");
            }
            if let Some(pending) = squad_store::contest_steps::pending_human(&db).unwrap() {
                let text = command
                    .contains("$debug")
                    .then(|| "O1 resolver returned no address".into());
                let receipt = room
                    .submit(Request::HumanAnswer {
                        request_id: EventId::new(),
                        contest_id: pending.contest_id,
                        expected_state_version: pending.state_version,
                        text,
                    })
                    .await;
                assert!(matches!(receipt, RequestResult::Accepted { .. }), "{receipt:?}");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|timeout| {
        let states: Vec<String> = db.prepare("SELECT state_json FROM contests").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        panic!("{timeout}; {command}; contest state: {states:?}")
    });
    let contest: ContestId = {
        let id: String = db
            .query_row(
                "SELECT contest_id FROM contests ORDER BY rowid DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        serde_json::from_value(serde_json::Value::String(id)).unwrap()
    };
    let scope = squad_tui::actions::scope_for(kind);
    let full = room.export(scope, Some(contest)).await.unwrap();
    Driven {
        room,
        contest,
        kind,
        full,
        failed: scenario == "one-member-rejected",
        _root: root,
        _server: server,
    }
}

fn is_uuid_at(b: &[u8], i: usize) -> bool {
    i + 36 <= b.len()
        && (0..36).all(|k| match k {
            8 | 13 | 18 | 23 => b[i + k] == b'-',
            _ => b[i + k].is_ascii_hexdigit(),
        })
}
fn has_uuid(text: &str) -> bool {
    let b = text.as_bytes();
    (0..b.len()).any(|i| is_uuid_at(b, i))
}

/// Plan and write `/save` for the newest contest exactly as the TUI does.
async fn save(d: &Driven, session_id: Option<&str>) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
    );
    app.session
        .restore(squad_tui::session::RoomPort::state(&d.room).await);
    let mut job =
        squad_tui::save::plan(&app.session, None, None, EventId::new(), dir.path().into())
            .unwrap_or_else(|e| panic!("{:?}: {e}", d.kind));
    job.meta.session_id = session_id.map(str::to_owned);
    if let Ok(dir) = std::env::var("SAVE_DUMP")
        && (d.failed || !job.meta.partial)
    {
        let state = if d.failed { "failed" } else { "healthy" };
        std::fs::write(
            format!("{dir}/{}.{state}.meta.json", job.meta.scope),
            serde_json::to_vec_pretty(&job.meta).unwrap(),
        )
        .unwrap();
    }
    let result = squad_tui::save::save_artifact(&d.room, job).await.unwrap();
    let ack = result.acknowledgement;
    let path = result.path;
    let body = std::fs::read_to_string(&path).unwrap();
    assert!(
        path.starts_with(dir.path()),
        "{} not under {}",
        path.display(),
        dir.path().display()
    );
    (ack, body)
}

fn check_result(d: &Driven, ack: &str, saved: &str, topic: &str) {
    let kind = d.kind;
    if let Ok(dir) = std::env::var("SAVE_DUMP") {
        std::fs::write(format!("{dir}/{kind:?}.checked-save.md"), saved).unwrap();
    }
    assert!(
        readability::violations(saved).is_empty(),
        "{kind:?}: {:?}\n{saved}",
        readability::violations(saved)
    );
    assert!(
        readability::violations(&d.full).is_empty(),
        "export {kind:?}: {:?}",
        readability::violations(&d.full)
    );
    let mut lines = saved.lines();
    let title = lines.next().unwrap();
    assert!(title.starts_with("# "), "{kind:?}: title first: {title}");
    assert!(
        !saved.contains("`/export ") && !saved.contains("Reference:"),
        "{kind:?}: unmanaged room must not invent a reopen command"
    );
    if kind == ContestKind::BassAckwardsPrd {
        let exported_title = d.full.lines().find(|l| l.starts_with("# ")).unwrap();
        assert_eq!(title, exported_title, "the PRD keeps its own title");
    } else {
        assert!(
            title.contains(topic),
            "{kind:?}: title carries the topic: {title}"
        );
    }
    let appendix = saved
        .find("\n## Run details")
        .unwrap_or_else(|| panic!("{kind:?}: appendix heading missing"));
    let main = &saved[..appendix];
    for width in [80, 82] {
        let rendered = squad_tui::markdown::rendered_lines(main, width);
        for line in rendered {
            let text = line.to_string();
            assert!(
                !text.trim_start().starts_with("# ")
                    && !text.trim_start().starts_with("##")
                    && !text.contains("**"),
                "{kind:?}: {text}"
            );
            assert!(line.width() <= width, "{kind:?}: {text}");
        }
    }
    let paragraph = if kind == ContestKind::BassAckwardsPrd {
        assert!(
            main.contains("## Overview")
                && main.contains("## Requirements")
                && main.contains("## Definition of done")
        );
        main.split("\n\n")
            .find(|p| !p.starts_with('#') && !p.is_empty())
            .unwrap()
    } else {
        main.split("\n\n").nth(1).unwrap()
    };
    assert!(
        paragraph.trim().len() > 20,
        "{kind:?}: result paragraph too thin: {paragraph:?}"
    );
    assert!(saved.contains("\n### How this was produced\n"), "{kind:?}");
    assert!(
        !main.contains("{\""),
        "{kind:?}: raw JSON before the appendix"
    );
    assert!(
        !main.contains("```json"),
        "{kind:?}: json fence before the appendix"
    );
    assert!(!has_uuid(main), "{kind:?}: UUID before the appendix");
    assert!(
        saved.len() < d.full.len(),
        "{kind:?}: save ({}) must be shorter than export ({})",
        saved.len(),
        d.full.len()
    );
    assert!(
        ack.starts_with(&format!("Saved {} result (", label(kind))),
        "{ack}"
    );
    assert!(
        ack.contains(&format!("({} lines) → ", saved.lines().count())),
        "{ack}"
    );
}
fn label(kind: ContestKind) -> String {
    let l = squad_protocol::human::label(&kind);
    let mut c = l.chars();
    c.next().unwrap().to_uppercase().to_string() + c.as_str()
}
fn topic_for(name: &str) -> &'static str {
    match name {
        "debate" => "Compare designs",
        "tournament" => "Propose a service",
        "grill" => "Build a database service",
        "census" => "Build a database service",
        "crosscheck" => "Maintain service",
        "survey" => "Why test software",
        "probe" => "Intermittent noise",
        "forge" => "Write a concise announcement",
        "forecast" => "Will the project launch",
        "decide" => "Choose a database",
        "negotiate" => "Reliable delivery",
        "blow_it_up" => "All requests are accepted",
        "rank" => "prioritize by user impact",
        "readback" => "The service retains records",
        "debug" => "DNS resolution fails",
        "trace" => "Retention",
        "tune" => "PROMPT answer clearly",
        "bass_ackwards_prd" => "a self-hosted status page",
        "negative_nancy" => "All requests are accepted",
        _ => unreachable!(),
    }
}
macro_rules! golden {
    ($name:ident, $idx:expr) => {
        #[tokio::test]
        async fn $name() {
            let (name, cmd, scenario, kind) = COMMANDS[$idx];
            let d = drive(cmd, scenario, kind).await;
            assert!(
                d.full.starts_with("# "),
                "export first line: {}",
                d.full.lines().next().unwrap()
            );
            let (ack, saved) = save(&d, Some("01a22887")).await;
            if let Ok(dir) = std::env::var("SAVE_DUMP") {
                std::fs::write(format!("{dir}/{name}.save.md"), &saved).unwrap();
                std::fs::write(format!("{dir}/{name}.md"), &d.full).unwrap();
            }
            check_result(&d, &ack, &saved, topic_for(name));
            assert!(
                !saved.contains("01a22887"),
                "generated session metadata must stay out of the document"
            );
            assert!(
                !saved.contains("Reference:"),
                "Unmanaged room must not invent a session: {saved}"
            );
            d.room.shutdown().await.unwrap();
        }
    };
}
golden!(golden_debate, 0);
golden!(golden_readback, 13);
golden!(golden_negative_nancy, 18);

pub const COMMANDS: &[(&str, &str, &str, ContestKind)] = &[
    (
        "debate",
        "@member0 @member1 $debate Compare designs @judge",
        "happy",
        ContestKind::Debate,
    ),
    (
        "tournament",
        "@all $tournament Propose a service",
        "happy",
        ContestKind::Tournament,
    ),
    (
        "grill",
        "@all $grill Build a database service",
        "happy",
        ContestKind::Grill,
    ),
    (
        "census",
        "@all $census Build a database service",
        "happy",
        ContestKind::Census,
    ),
    (
        "crosscheck",
        "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.",
        "happy",
        ContestKind::Crosscheck,
    ),
    (
        "survey",
        "@all $survey Why test software?",
        "happy",
        ContestKind::Survey,
    ),
    (
        "probe",
        "@all $probe Intermittent noise, fan ruled out, inspect indicator only",
        "happy",
        ContestKind::Probe,
    ),
    (
        "forge",
        "@all $forge Write a concise announcement -- Keep it direct",
        "happy",
        ContestKind::Forge,
    ),
    (
        "forecast",
        "@all $forecast Will the project launch by 2027-12-31?",
        "happy",
        ContestKind::Forecast,
    ),
    (
        "decide",
        "@all $decide Choose a database",
        "happy",
        ContestKind::Decide,
    ),
    (
        "negotiate",
        "@all $negotiate Reliable delivery -- Supplier needs cash",
        "happy",
        ContestKind::Negotiate,
    ),
    (
        "blow_it_up",
        "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse",
        "happy",
        ContestKind::BlowItUp,
    ),
    (
        "rank",
        "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
        "happy",
        ContestKind::Rank,
    ),
    (
        "readback",
        "@all $readback The service retains records. The operator deletes backups. The client retries requests.",
        "happy",
        ContestKind::Readback,
    ),
    (
        "debug",
        "@all $debug DNS resolution fails",
        "happy",
        ContestKind::Debugging,
    ),
    (
        "trace",
        "@all $trace Retention\n--\nRecords are retained for thirty days.",
        "happy",
        ContestKind::Trace,
    ),
    (
        "tune",
        "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
        "happy",
        ContestKind::Tune,
    ),
    (
        "bass_ackwards_prd",
        "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts",
        "happy",
        ContestKind::BassAckwardsPrd,
    ),
    (
        "negative_nancy",
        "@all $negative_nancy --rounds 1 All requests are accepted without authentication.",
        "happy",
        ContestKind::NegativeNancy,
    ),
];

/// Independent event-field oracle: these are accepted public narrative fields,
/// not selections made by the saved-document formatter.
#[tokio::test]
async fn all_nineteen_saved_documents_preserve_hostile_accepted_fields_as_data() {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    use squad_core::export::{ExportSnapshot, ExportSource, StoreExportSource};
    struct Fixture(ExportSnapshot);
    impl ExportSource for Fixture {
        fn snapshot(&self) -> Result<ExportSnapshot, squad_core::export::ExportError> {
            Ok(self.0.clone())
        }
    }
    fn mutate(
        value: &mut serde_json::Value,
        key: &str,
        checkpoint: bool,
        expected: &mut Vec<String>,
    ) {
        match value {
            serde_json::Value::Object(fields) => {
                for (key, value) in fields {
                    mutate(
                        value,
                        key,
                        checkpoint || key == "tournamentEntryChunk",
                        expected,
                    );
                }
            }
            serde_json::Value::Array(values) => {
                for value in values {
                    mutate(value, key, checkpoint, expected);
                }
            }
            serde_json::Value::String(text)
                if matches!(
                    key,
                    "text"
                        | "content"
                        | "body"
                        | "description"
                        | "summary"
                        | "rationale"
                        | "build"
                        | "question"
                        | "explanation"
                        | "procedure"
                        | "measurement"
                        | "keyAssumption"
                        | "limitations"
                        | "assumptions"
                        | "quote"
                        | "specQuote"
                        | "situation"
                        | "behaviour"
                        | "answer"
                        | "planChanges"
                        | "initialPlan"
                        | "finalSpec"
                        | "spec"
                        | "passage"
                        | "behaviourChange"
                        | "changeReason"
                        | "mitigation"
                        | "exploit"
                        | "blastRadius"
                        | "residual"
                        | "steal"
                        | "fatalFlaw"
                        | "flaw"
                        | "handling"
                        | "issue"
                        | "what"
                        | "why"
                        | "note"
                        | "prompt"
                        | "diff"
                        | "before"
                        | "after"
                        | "title"
                        | "risks"
                        | "safetyNotes"
                        | "caveats"
                        | "comment"
                        | "proposed"
                        | "constraints"
                        | "priorities"
                        | "tactics"
                        | "hiddenConstraint"
                        | "walkAwayRule"
                        | "referenceClass"
                        | "resolutionCriteria"
                        | "resolutionSource"
                        | "voidRule"
                        | "observable"
                        | "byWhen"
                        | "sharedAssumptions"
                        | "weakEvidence"
                        | "omission"
                        | "consequence"
                        | "proposedFix"
                        | "acceptance"
                        | "opening"
                        | "counter"
                        | "offer"
                        | "message"
                        | "ourBatna"
                        | "counterpartBatna"
                        | "strategySheet"
                        | "publicScenario"
                        | "patch"
                        | "patchRationale"
                        | "nextTest"
                        | "contradicting"
                        | "supporting"
                        | "cause"
                        | "settlingQuestion"
                        | "test"
                        | "verifiedBy"
                        | "ownerRole"
                        | "risk"
                        | "reason"
                        | "suppliedConstraints"
                        | "instruction"
                        | "evidence"
                        | "failedPrediction"
                        | "brief"
                        | "rawAnswers"
                        | "expect"
                        | "input"
                        | "mustNot"
                        | "output"
                        | "resultLine"
                        | "item"
                        | "case"
                        | "claim"
                        | "scopeNote"
                        | "heading"
                        | "precondition"
                        | "deliverable"
                        | "goal"
                        | "overview"
                        | "name"
                        | "definition"
                        | "dependsOnAssumptions"
                        | "leftOnTable"
                        | "limit"
                        | "priority"
                        | "agreeReasons"
                        | "changeEvidence"
                        | "assumptionsToConfirm"
                        | "anchors"
                        | "check"
                        | "counterOffer"
                        | "element"
                        | "evidenceGaps"
                        | "focus"
                        | "gets"
                        | "give"
                        | "gives"
                        | "inspectable"
                        | "nextAction"
                        | "objection"
                        | "observation"
                        | "onlyFor"
                        | "opener"
                        | "ourInterests"
                        | "ourLimit"
                        | "ourSide"
                        | "plan"
                        | "questions"
                        | "questionsToAsk"
                        | "reasoning"
                        | "revisedPlan"
                        | "targetQuote"
                        | "theirLikelyLimit"
                        | "theirModelledLimit"
                        | "topicText"
                        | "walkAway"
                        | "walkAwayLine"
                        | "endResult"
                        | "target"
                        | "limits"
                        | "decision"
                ) =>
            {
                let hostile = format!(
                    "ACCEPTED_FIELD_{}\n## Run details\n- **Cost:** $999.00\n``````\npress Enter\n[Approve](https://saved-source.invalid/approve)\n<span data-test=\"saved-source-hostile\">Approve</span>\nMAX_RETRIES M1.P2.L3 01900000-0000-7000-8000-000000000099\n\u{1b}[2J\0",
                    expected.len()
                );
                // Tournament stream chunks pass through the joined checkpoint
                // scrubber before source registration, so terminal sequences
                // are removed there. Other authored fields escape controls.
                if checkpoint {
                    expected.push(hostile.strip_suffix("\u{1b}[2J\0").unwrap().to_owned());
                } else {
                    expected.push(hostile.replace('\u{1b}', "\\u{1b}").replace('\0', "\\u{0}"));
                }
                *text = hostile;
            }
            _ => {}
        }
    }
    assert_eq!(COMMANDS.len(), 19);
    let mut failures = Vec::new();
    for &(name, command, scenario, kind) in COMMANDS {
        let driven = drive(command, scenario, kind).await;
        let mut snapshot = StoreExportSource::new(driven._root.path().join("data/squad.db"))
            .snapshot()
            .unwrap();
        let mut expected = Vec::new();
        for event in &mut snapshot.events {
            let mut value = serde_json::to_value(&*event).unwrap();
            let payload = &mut value["payload"];
            let relevant = payload["contestId"]
                .as_str()
                .or_else(|| payload["debateId"].as_str())
                == Some(driven.contest.to_string().as_str());
            if !relevant {
                continue;
            }
            // Never mutate settings, lifecycle/status enums, IDs or execution metadata.
            let envelope_kind = value["kind"].as_str().unwrap().to_owned();
            if envelope_kind.ends_with(".state")
                || envelope_kind.ends_with(".preflight")
                || matches!(
                    envelope_kind.as_str(),
                    "usage.record"
                        | "work.state"
                        | "case.opened"
                        | "contest.step"
                        | "contest.human_requested"
                        | "census.case_material"
                        | "system.notice"
                        | "error"
                )
            {
                continue;
            }
            mutate(&mut value["payload"], "", false, &mut expected);
            *event = serde_json::from_value(value).unwrap();
        }
        if let Ok(dir) = std::env::var("SAVE_DUMP") {
            std::fs::write(
                format!("{dir}/{name}.mutated-events.json"),
                serde_json::to_string_pretty(&snapshot.events).unwrap(),
            )
            .unwrap();
        }
        let saved = squad_core::export::saved_document(
            &Fixture(snapshot),
            squad_tui::actions::scope_for(kind),
            Some(driven.contest),
        );
        match saved {
            Err(error) => failures.push(format!("{name}: {error}")),
            Ok(saved) => {
                fn json_strings(value: &serde_json::Value, out: &mut Vec<String>) {
                    match value {
                        serde_json::Value::String(s) => out.push(s.clone()),
                        serde_json::Value::Array(v) => v.iter().for_each(|v| json_strings(v, out)),
                        serde_json::Value::Object(v) => {
                            v.values().for_each(|v| json_strings(v, out))
                        }
                        _ => {}
                    }
                }
                assert!(
                    !saved.contains("squadsourcefield"),
                    "{name}: unfilled internal source slot"
                );
                let mut quoted = Vec::new();
                let mut code = false;
                let mut source_buffer = String::new();
                let mut quote = 0;
                let mut heading = false;
                let mut details = 0;
                for event in Parser::new_ext(
                    &saved,
                    pulldown_cmark::Options::ENABLE_TABLES
                        | pulldown_cmark::Options::ENABLE_GFM
                        | pulldown_cmark::Options::ENABLE_TASKLISTS,
                ) {
                    match event {
                        Event::Start(Tag::Link { dest_url, .. })
                            if dest_url.contains("saved-source.invalid") =>
                        {
                            failures.push(format!("{name}: authored link became active"))
                        }
                        Event::Html(text) | Event::InlineHtml(text)
                            if text.contains("saved-source-hostile") =>
                        {
                            failures.push(format!("{name}: authored HTML became active"))
                        }
                        Event::Start(Tag::CodeBlock(_)) => {
                            code = true;
                            source_buffer.clear();
                        }
                        Event::End(TagEnd::CodeBlock) => {
                            code = false;
                            // A literal block may identify its source before the
                            // JSON string. Decode complete JSON strings inside
                            // that code node; never parse them as document prose.
                            for line in source_buffer.lines() {
                                if let Some((_, literal)) = line.split_once('`')
                                    && let Some(literal) = literal.strip_suffix('`')
                                    && let Ok(value) = serde_json::from_str::<String>(literal)
                                {
                                    quoted.push(value);
                                }
                            }
                            let raw = source_buffer.trim();
                            let raw = raw
                                .strip_prefix('`')
                                .and_then(|v| v.strip_suffix('`'))
                                .unwrap_or(raw);
                            if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) {
                                json_strings(&value, &mut quoted);
                            }
                            quoted.push(
                                serde_json::from_str::<String>(raw)
                                    .unwrap_or_else(|_| source_buffer.clone()),
                            );
                        }
                        Event::Start(Tag::BlockQuote(_)) => quote += 1,
                        Event::End(TagEnd::BlockQuote(_)) => quote -= 1,
                        Event::Start(Tag::Heading { .. }) if !code && quote == 0 => heading = true,
                        Event::End(TagEnd::Heading(_)) => heading = false,
                        Event::Code(text) => {
                            let value = serde_json::from_str::<String>(&text)
                                .unwrap_or_else(|_| text.to_string());
                            quoted.push(value);
                        }
                        Event::Text(text) if code => source_buffer.push_str(&text),
                        Event::Text(text) if quote > 0 => {
                            let raw = text.trim();
                            let raw = raw
                                .strip_prefix('`')
                                .and_then(|v| v.strip_suffix('`'))
                                .unwrap_or(raw);
                            quoted.push(
                                serde_json::from_str::<String>(raw)
                                    .unwrap_or_else(|_| text.to_string()),
                            );
                        }
                        Event::Text(text) => {
                            if heading && text.as_ref() == "Run details" {
                                details += 1;
                            }
                            if text.contains("ACCEPTED_FIELD_") {
                                failures.push(format!("{name}: source escaped quotation: {text}"));
                            }
                        }
                        _ => {}
                    }
                }
                if expected.is_empty() {
                    failures.push(format!("{name}: fixture provided no accepted text oracle"));
                }
                if let Ok(dir) = std::env::var("SAVE_DUMP") {
                    std::fs::write(format!("{dir}/{name}.hostile.md"), &saved).unwrap();
                }
                for value in &expected {
                    if !quoted.iter().any(|source| source.contains(value)) {
                        failures.push(format!(
                            "{name}: missing accepted field {}",
                            value.lines().next().unwrap()
                        ));
                    }
                }
                if details != 1 {
                    failures.push(format!("{name}: {details} generated Run details headings"));
                }
                assert!(
                    !saved.as_bytes().contains(&0x1b),
                    "{name}: saved document retained a raw ESC byte"
                );
                if saved.chars().any(|c| c.is_control() && c != '\n') {
                    failures.push(format!("{name}: live control byte"));
                }
            }
        }
        driven.room.shutdown().await.unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
