//! Paid plan consent regressions; all provider traffic stays on loopback.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_cli::room_api::RoomApi;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::collections::BTreeMap;
struct Fixture {
    _root: tempfile::TempDir,
    db: rusqlite::Connection,
    room: squad_cli::deferred::DeferredRoom,
    server: offline::OfflineServer,
    config: SquadConfig,
}
impl Fixture {
    /// The same data folder and provider, as a fresh process would see them.
    async fn reopen(self) -> Self {
        let Self {
            _root,
            room,
            server,
            config,
            db,
        } = self;
        drop(db);
        room.room.shutdown().await.ok();
        drop(room);
        let room = squad_cli::deferred::DeferredRoom::open_with_client(
            config.clone(),
            true,
            OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
        )
        .await
        .unwrap();
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        Self {
            _root,
            db,
            room,
            server,
            config,
        }
    }
    async fn open(scenario: &str) -> Self {
        let members = 3;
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
        config.budget.daily_max_usd = 1000.;
        config.budget.debate_confirm_usd = 0.;
        let room = squad_cli::deferred::DeferredRoom::open_with_client(
            config.clone(),
            true,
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
            config,
        }
    }
    async fn maximum(&self) -> u64 {
        let state = RoomApi::state(&self.room.room).await;
        let context = RoomHandle::parse_context(&state);
        let meta = parser::SubmissionMeta::default();
        let parsed = parse("@all $tournament Design a bounded queue", &meta, &context).unwrap();
        let Request::UserMessage { input, parsed, .. } =
            Request::from_parsed_with_context(EventId::new(), parsed, &meta, &context, false)
                .unwrap()
        else {
            panic!()
        };
        let quote = self
            .room
            .room
            .quote_contest(
                Request::ContestPreview {
                    input,
                    parsed,
                    material: "Design a bounded queue".into(),
                    focus: None,
                },
                None,
            )
            .await
            .unwrap();
        quote.maximum_micros
    }
    fn has_event(&self, kind: &str, artifact: Option<&str>) -> bool {
        self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE kind=?1 AND (?2 IS NULL OR json_extract(payload,'$.artifactKind')=?2))",
            rusqlite::params![kind, artifact],
            |row| row.get(0),
        ).unwrap()
    }
    fn no_work_or_holds(&self) {
        assert!(self.server.chat_bodies().is_empty());
        assert_eq!(
            self.db
                .query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            self.db
                .query_row(
                    "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
    }
}
fn args(yes: bool, cap: Option<f64>) -> squad_cli::args::Plan {
    squad_cli::args::Plan {
        goal: "Design a bounded queue".into(),
        file: None,
        output: None,
        yes,
        max_usd: cap,
        ..Default::default()
    }
}
async fn run(
    f: &Fixture,
    args: squad_cli::args::Plan,
    interactive: bool,
    answer: bool,
) -> (Result<u8, squad_cli::plan::PlanFailure>, String) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = squad_cli::plan::run_until_with_confirmation(
        &f.room,
        &args,
        &mut squad_cli::output::Output {
            quiet: false,
            json: !interactive,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        None,
        interactive,
        || Some(answer),
        async {
            tokio::time::sleep(std::time::Duration::from_secs(120)).await;
            Ok(())
        },
    )
    .await;
    (result, String::from_utf8(stderr).unwrap())
}
#[tokio::test]
async fn noninteractive_above_threshold_refuses_exact_quote_without_posts_or_holds() {
    let f = Fixture::open("happy").await;
    let maximum = f.maximum().await;
    let (result, _) = run(&f, args(false, None), false, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::COST_EXCEEDED_APPROVAL);
    assert!(
        error.message.contains(&format!(
            "stage worst case ${}.{:06}",
            maximum / 1_000_000,
            maximum % 1_000_000
        )),
        "{error}"
    );
    assert!(
        error
            .message
            .contains("squad run plan 'Design a bounded queue' --yes --max-usd"),
        "{error}"
    );
    f.no_work_or_holds();
}
#[tokio::test]
async fn yes_without_cap_is_refused_before_work() {
    let f = Fixture::open("happy").await;
    let (result, _) = run(&f, args(true, None), false, false).await;
    assert_eq!(result.unwrap_err().code, ErrorCode::COST_EXCEEDED_APPROVAL);
    f.no_work_or_holds();
}
#[tokio::test]
async fn terminal_enter_no_declines_with_exact_worst_case_and_default_no() {
    let f = Fixture::open("happy").await;
    let (result, stderr) = run(&f, args(false, None), true, false).await;
    assert_eq!(result.unwrap_err().code, ErrorCode::WORK_CANCELLED);
    assert!(stderr.contains("Stage worst case: $"), "{stderr}");
    assert!(stderr.contains("[y/N]"), "{stderr}");
    f.no_work_or_holds();
}
#[tokio::test]
async fn sufficient_cap_admits_paid_chain() {
    let f = Fixture::open("happy").await;
    let (result, _) = run(&f, args(true, Some(1000.0)), false, false).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    assert!(!f.server.chat_bodies().is_empty());
    assert_eq!(
        f.db.query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
}
#[tokio::test]
async fn cap_fitting_only_tournament_continues_through_every_stage_that_fits() {
    let f = Fixture::open("happy").await;
    let maximum = f.maximum().await;
    let (result, _) = run(&f, args(true, Some(maximum as f64 / 1e6)), false, false).await;
    // The Tournament's whole approved ceiling used to stay committed after it
    // settled, which stopped the chain before "Blow it up". Its final charges are
    // tiny, so the next stages fit. Negative Nancy's revision now thinks at Low
    // effort, so its worst case no longer exceeds the Tournament's whole cap and
    // the chain runs on through it.
    assert!(matches!(result, Ok(0)), "{result:?}");
    for kind in ["blow_it_up", "negative_nancy"] {
        assert!(
            f.db.query_row("SELECT COUNT(*) FROM contests WHERE kind=?", [kind], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
                > 0,
            "{kind} must have run"
        );
    }
}

#[tokio::test]
async fn free_chain_skips_all_prompts_with_zero_cap() {
    let f = Fixture::open("mcp-free").await;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = squad_cli::plan::run_until_with_confirmation(
        &f.room,
        &args(false, Some(0.0)),
        &mut squad_cli::output::Output {
            quiet: false,
            json: false,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        None,
        true,
        || panic!("free stages must never prompt"),
        async {
            tokio::time::sleep(std::time::Duration::from_secs(120)).await;
            Ok(())
        },
    )
    .await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    assert!(!String::from_utf8(stderr).unwrap().contains("[y/N]"));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn funded_text_terminal_still_prompts_before_any_provider_post() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 3)
        .await
        .unwrap();
    let base = server.base_url.clone();
    let home = root.path().to_owned();
    let server = std::sync::Arc::new(server);
    let observed = server.clone();
    let transcript = tokio::task::spawn_blocking(move || {
        use std::io::{Read, Write};
        use std::time::{Duration, Instant};
        let pair = portable_pty::native_pty_system()
            .openpty(portable_pty::PtySize {
                rows: 32,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = portable_pty::CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
        command.env_clear();
        for (key, value) in squad_test_support::isolated_process_environment() {
            command.env(key, value);
        }
        command.cwd(&home);
        command.env("HOME", &home);
        command.env("TERM", "xterm-256color");
        command.env("OPENROUTER_API_KEY", "fixture-key");
        command.env("OPENROUTER_BASE_URL", base);
        command.env("SQUAD_PING", "off");
        command.env("SQUAD_CATALOG", "off");
        command.env("SQUAD_ROUNDS", "1");
        command.env("SQUAD_DEBATE_CONFIRM_USD", "0");
        command.env("SQUAD_JUDGE_MODEL", "fixture/judge");
        for i in 0..3 {
            command.env(
                format!("SQUAD_MODEL_MEMBER{i}"),
                format!("fixture/member{i}"),
            );
        }
        command.arg("--data-dir");
        command.arg(home.join("data"));
        command.arg("--no-ping");
        command.arg("--no-catalog-update");
        command.arg("run");
        command.arg("plan");
        command.arg("Design a bounded queue");
        command.arg("--yes");
        command.arg("--max-usd");
        command.arg("200");
        command.arg("--quiet");
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let mut writer = pair.master.take_writer().unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(count) = reader.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                if sender.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut transcript = String::new();
        let mut answered = false;
        loop {
            if let Ok(bytes) = receiver.recv_timeout(Duration::from_millis(50)) {
                transcript.push_str(&String::from_utf8_lossy(&bytes));
            }
            if !answered && transcript.contains("[y/N]") {
                let ceiling: f64 = transcript
                    .split_once("Stage worst case: $")
                    .unwrap()
                    .1
                    .split_ascii_whitespace()
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap();
                assert!(ceiling > 0.0 && ceiling <= 200.0, "{transcript}");
                assert!(
                    observed.chat_bodies().is_empty(),
                    "the quote must precede all requests"
                );
                writer.write_all(b"\n").unwrap();
                writer.flush().unwrap();
                answered = true;
            }
            if let Some(status) = child.try_wait().unwrap() {
                while let Ok(bytes) = receiver.recv_timeout(Duration::from_millis(100)) {
                    transcript.push_str(&String::from_utf8_lossy(&bytes));
                }
                assert!(!status.success(), "{transcript}");
                break;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                panic!("terminal consent timed out: {transcript}");
            }
        }
        assert!(
            answered && transcript.contains("Stage worst case: $"),
            "{transcript}"
        );
        transcript
    })
    .await
    .unwrap();
    assert!(transcript.contains("[y/N]"), "{transcript}");
    assert!(
        transcript.contains("Planning stopped during Tournament [WORK_CANCELLED]. You declined this paid stage. Nothing was sent to a provider, so there is no charge.")
            && transcript.contains("1. Recommended — Continue later and approve it then: squad -r ")
            && transcript.contains(" run plan (resumes the saved plan)"),
        "{transcript}"
    );
    assert!(!transcript.contains("Cost unknown"), "{transcript}");
    assert!(!transcript.contains("may remain billable"), "{transcript}");
    assert!(
        server.chat_bodies().is_empty(),
        "Enter must never send a generation"
    );
}

#[tokio::test]
async fn zero_cap_refuses_paid_tournament_without_post_or_hold() {
    let f = Fixture::open("happy").await;
    let (result, _) = run(&f, args(true, Some(0.0)), false, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    assert!(
        error.message.contains("remaining --max-usd allowance"),
        "{error}"
    );
    f.no_work_or_holds();
}

#[tokio::test]
async fn terminal_cannot_override_the_hard_plan_ceiling() {
    let f = Fixture::open("happy").await;
    let (result, stderr) = run(&f, args(true, Some(0.0)), true, true).await;
    assert_eq!(result.unwrap_err().code, ErrorCode::DAILY_MAX_REACHED);
    assert!(!stderr.contains("[y/N]"), "{stderr}");
    f.no_work_or_holds();
}

#[tokio::test]
async fn patch_price_change_during_confirmation_refuses_before_queue_or_post() {
    let f = Fixture::open("happy").await;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut prompts = 0;
    let mut posts_before_patch = None;
    let result = squad_cli::plan::run_until_with_confirmation(
        &f.room, &args(true, Some(1000.0)),
        &mut squad_cli::output::Output { quiet: false, json: false, stdout: &mut stdout, stderr: &mut stderr },
        None, true, || {
            prompts += 1;
            if prompts == 3 {
                posts_before_patch = Some(f.server.chat_bodies().len());
                f.db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.003\",\"completion\":\"0.015\",\"request\":\"0\",\"web_search\":\"0\"}'", []).unwrap();
            }
            Some(true)
        }, async { tokio::time::sleep(std::time::Duration::from_secs(120)).await; Ok(()) },
    ).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::COST_EXCEEDED_APPROVAL, "{error}");
    assert!(
        error.message.contains("Patch worst case changed"),
        "{error}"
    );
    assert_eq!(prompts, 3);
    assert_eq!(Some(f.server.chat_bodies().len()), posts_before_patch);
    assert_eq!(
        f.db.query_row(
            "SELECT COUNT(*) FROM work WHERE context_id LIKE 'followup:%'",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        f.db.query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
}

async fn run_headless_plan(
    fixture: &Fixture,
) -> (Result<u8, squad_cli::plan::PlanFailure>, String) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = squad_cli::plan::run_until_with_confirmation(
        &fixture.room,
        &args(true, Some(1000.0)),
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        None,
        false,
        || None,
        std::future::pending(),
    )
    .await;
    (result, String::from_utf8(stdout).unwrap())
}

#[tokio::test]
async fn headless_plan_continues_after_tournament_entrant_cutoff() {
    let fixture = Fixture::open("tournament-length").await;
    let (result, stdout) = run_headless_plan(&fixture).await;
    let forfeits: u32 = fixture
        .db
        .query_row(
            "SELECT COUNT(*) FROM events e JOIN work w
             ON w.work_id=json_extract(e.payload,'$.workId')
             WHERE e.kind='tournament.entry' AND w.status='failed'
             AND json_extract(e.payload,'$.outcome.status')='forfeit'
             AND json_extract(e.payload,'$.outcome.text') LIKE '%cut off by the output limit%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(forfeits, 1);
    assert!(fixture.has_event("tournament.champion", None));
    assert!(matches!(result, Ok(0)), "{result:?}: {stdout}");
    assert!(fixture.has_event("contest.artifact", Some("blow_it_up.report")));
    assert!(fixture.has_event("contest.artifact", Some("bass_ackwards_prd.report")));
    let saved: serde_json::Value = stdout
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|value| value["type"] == "plan.saved")
        .unwrap();
    assert_eq!(saved["type"], "plan.saved");
    assert!(std::path::Path::new(saved["path"].as_str().unwrap()).is_file());
}

#[tokio::test]
async fn headless_plan_reports_a_tournament_without_usable_entries() {
    let fixture = Fixture::open("tournament-all-length").await;
    let (result, stdout) = run_headless_plan(&fixture).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_STATE_TRANSITION);
    assert_eq!(squad_cli::explain::exit_code(error.code), 1);
    assert!(
        error.message.contains("Planning stopped during Tournament"),
        "{error}"
    );
    assert!(
        error.message.contains("No usable entrant answers"),
        "{error}"
    );
    assert!(
        error.message.contains("squad export room --resume"),
        "{error}"
    );
    assert!(
        stdout.lines().all(
            |line| serde_json::from_str::<serde_json::Value>(line).unwrap()["type"] != "plan.saved"
        ),
        "{stdout}"
    );
}

fn rendered(error: &squad_cli::plan::PlanFailure) -> String {
    squad_cli::failure::render_public(
        error.code,
        error
            .public_cause
            .as_ref()
            .expect("plan failure carries its own text"),
    )
}

#[tokio::test]
async fn declined_paid_stage_says_nothing_was_sent_and_keeps_exit_130() {
    let f = Fixture::open("happy").await;
    let (result, _) = run(&f, args(false, None), true, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::WORK_CANCELLED);
    assert_eq!(squad_cli::explain::exit_code(error.code), 130);
    let text = rendered(&error);
    assert!(text.contains("You declined this paid stage"), "{text}");
    assert!(
        text.contains("1. Recommended — Continue later and approve it then: squad run plan"),
        "{text}"
    );
    assert!(
        text.contains("No new work started for this stage; no new provider charge is possible"),
        "{text}"
    );
    assert!(!text.contains("Cost unknown"), "{text}");
    assert!(!text.contains("may remain billable"), "{text}");
    f.no_work_or_holds();
}

#[tokio::test]
async fn damaged_saved_plan_is_not_called_a_write_failure() {
    let f = Fixture::open("happy").await;
    std::fs::write(f.room.config.data_dir.join("cli-plan.json"), b"{ not json").unwrap();
    let (result, _) = run(&f, args(false, None), false, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::DATA_DIR_NOT_WRITABLE);
    assert_eq!(squad_cli::explain::exit_code(error.code), 4);
    let text = rendered(&error);
    assert!(text.contains("The saved plan file is damaged"), "{text}");
    assert!(
        text.contains("1. Recommended — Keep the saved results: squad export room"),
        "{text}"
    );
    assert!(
        text.contains("2. Start a separate plan: squad run plan --start-over '<goal>'"),
        "{text}"
    );
    assert!(!text.contains("could not write"), "{text}");
    assert!(!text.contains("Cost unknown"), "{text}");
    f.no_work_or_holds();
}

#[tokio::test]
async fn no_saved_plan_and_no_goal_says_there_is_nothing_to_resume() {
    let f = Fixture::open("happy").await;
    let mut empty = args(false, None);
    empty.goal = String::new();
    let (result, _) = run(&f, empty, false, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_COMMAND);
    assert_eq!(squad_cli::explain::exit_code(error.code), 2);
    let text = rendered(&error);
    assert!(text.starts_with("There is no plan to resume."), "{text}");
    assert!(text.contains("squad run plan '<goal>'"), "{text}");
    assert!(!text.contains("Cost unknown"), "{text}");
}

#[tokio::test]
async fn allowance_refusal_offers_a_start_over_with_a_higher_cap() {
    let f = Fixture::open("happy").await;
    let (result, _) = run(&f, args(true, Some(0.0)), false, false).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    let text = rendered(&error);
    assert!(
        text.contains("squad run plan --start-over '<goal>' --yes --max-usd <cap>"),
        "{text}"
    );
    assert!(
        text.contains("re-run and charged again") && !text.contains("No work started"),
        "{text}"
    );
    assert!(!text.contains("squad --resume"), "{text}");
    assert!(!text.contains("Cost unknown"), "{text}");
}

// ---- The closing "Final PRD" stage ------------------------------------------

/// A headless chain with `-o`, returning the result, stdout records and stderr.
async fn run_to_file(
    f: &Fixture,
    goal: &str,
    output: &std::path::Path,
    yes: bool,
    cap: Option<f64>,
) -> (
    Result<u8, squad_cli::plan::PlanFailure>,
    Vec<serde_json::Value>,
    String,
) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let plan = squad_cli::args::Plan {
        goal: goal.into(),
        output: Some(output.to_path_buf()),
        yes,
        max_usd: cap,
        ..Default::default()
    };
    let result = squad_cli::plan::run_until_with_confirmation(
        &f.room,
        &plan,
        &mut squad_cli::output::Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        },
        None,
        false,
        || None,
        async {
            tokio::time::sleep(std::time::Duration::from_secs(120)).await;
            Ok(())
        },
    )
    .await;
    let records = String::from_utf8(stdout)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    (result, records, String::from_utf8(stderr).unwrap())
}
fn final_write_calls(f: &Fixture) -> Vec<serde_json::Value> {
    f.server
        .chat_bodies()
        .into_iter()
        .filter(|body| {
            body["messages"]
                .to_string()
                .contains("=== REVIEW FINDINGS ===")
        })
        .collect()
}

#[tokio::test]
async fn the_final_prd_goes_to_the_output_file_and_the_evidence_beside_it() {
    let f = Fixture::open("happy").await;
    let out = f._root.path().join("service-prd.md");
    let (result, records, _) =
        run_to_file(&f, "Design a bounded queue", &out, true, Some(1000.0)).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.starts_with("# FINAL_PRD_DOCUMENT"), "{written}");
    assert!(!written.contains("Source excerpt"), "{written}");
    let evidence = f._root.path().join("service-prd.evidence.md");
    let template = std::fs::read_to_string(&evidence).unwrap();
    assert!(!template.contains("FINAL_PRD_DOCUMENT"), "{template}");
    assert!(template.len() > 200, "{template}");
    let saved = records.iter().find(|r| r["type"] == "plan.saved").unwrap();
    assert_eq!(saved["path"].as_str().unwrap(), out.to_str().unwrap());
    assert_eq!(
        saved["evidencePath"].as_str().unwrap(),
        evidence.to_str().unwrap()
    );
    assert_eq!(saved["finalWrite"], true);
    assert!(
        records
            .iter()
            .any(|r| r["type"] == "plan.stage" && r["key"] == "final_write")
    );
    // One closing call, on the judge, carrying the plan and the findings, no markup.
    let calls = final_write_calls(&f);
    assert_eq!(calls.len(), 1, "{calls:?}");
    let text = calls[0]["messages"].to_string();
    assert_eq!(calls[0]["model"], "fixture/judge");
    assert!(text.contains("=== PLAN ===") && text.contains("Design a bounded queue"));
    assert!(!text.contains("Source excerpt"), "{text}");
    // Quote, saved work and wire agree on the funded allowance.
    let visible: u32 = f.db.query_row(
        "SELECT max_output_tokens FROM work WHERE json_extract(scheduling_meta,'$.finalWrite')=1",
        [],
        |r| r.get(0),
    ).unwrap();
    assert_eq!(visible, constants::FINAL_WRITE_MIN_VISIBLE_TOKENS);
    assert_eq!(
        calls[0]["max_tokens"].as_u64().unwrap(),
        // The 64,000 allowance plus reasoning is held to the judge model's 65,536 output limit.
        (u64::from(visible) + u64::from(constants::reasoning_budget(ReasoningEffort::Medium)))
            .min(65_536)
    );
    let quoted = records
        .iter()
        .filter(|r| r["type"] == "cost.quote" || r["type"] == "cost.stage")
        .count();
    assert!(quoted > 0, "{records:?}");
}

#[tokio::test]
async fn a_failed_or_cut_off_final_write_keeps_the_template_prd() {
    // A provider error with no receipt is an unknown outcome, not a failed write: that
    // stops the plan (see the unknown-outcome test). These are finished, settled calls.
    for (marker, why) in [
        ("[final-write: cut]", "cut"),
        ("[final-write: filtered]", "content filter"),
    ] {
        let f = Fixture::open("happy").await;
        let out = f._root.path().join("prd.md");
        let goal = format!("Design a bounded queue {marker}");
        let (result, records, _) = run_to_file(&f, &goal, &out, true, Some(1000.0)).await;
        assert!(matches!(result, Ok(0)), "{why}: {result:?}");
        let written = std::fs::read_to_string(&out).unwrap();
        assert!(!written.contains("FINAL_PRD_DOCUMENT"), "{why}: {written}");
        assert!(written.len() > 200, "{why}: {written}");
        assert!(
            !f._root.path().join("prd.evidence.md").exists(),
            "{why}: the template is the result, so there is no separate evidence file"
        );
        let skipped = records
            .iter()
            .find(|r| r["type"] == "plan.final_write_skipped");
        assert!(skipped.is_some(), "{why}: {records:?}");
        let saved = records.iter().find(|r| r["type"] == "plan.saved").unwrap();
        assert_eq!(saved["finalWrite"], false);
        assert_eq!(saved["path"].as_str().unwrap(), out.to_str().unwrap());
    }
}

#[tokio::test]
async fn a_finished_final_write_is_never_bought_again_and_consent_rules_hold() {
    let f = Fixture::open("happy").await;
    let out = f._root.path().join("prd.md");
    let (result, _, _) = run_to_file(&f, "Design a bounded queue", &out, true, Some(1000.0)).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    let f = f.reopen().await;
    let calls = f.server.chat_bodies().len();
    // Resume: nothing is sent again, and the same PRD is written.
    let again = f._root.path().join("again.md");
    let (result, records, _) = run_to_file(&f, "", &again, false, None).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    assert_eq!(f.server.chat_bodies().len(), calls, "resume re-bought work");
    assert!(
        std::fs::read_to_string(&again)
            .unwrap()
            .starts_with("# FINAL_PRD_DOCUMENT")
    );
    assert!(records.iter().any(|r| r["type"] == "plan.saved"));
    // Forget the closing step, as a run that stopped before it would have.
    let job = f.room.config.data_dir.join("cli-plan.json");
    let mut saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&job).unwrap()).unwrap();
    saved["steps"].as_array_mut().unwrap().pop();
    std::fs::write(&job, serde_json::to_vec(&saved).unwrap()).unwrap();
    let f = f.reopen().await;
    let before = final_write_calls(&f).len();
    // Headless without consent: exit 8, nothing sent, the template still reaches -o.
    let held = f._root.path().join("held.md");
    let (result, _, _) = run_to_file(&f, "", &held, false, None).await;
    let error = result.unwrap_err();
    assert_eq!(squad_cli::explain::exit_code(error.code), 8, "{error}");
    assert_eq!(final_write_calls(&f).len(), before);
    let f = f.reopen().await;
    let template = std::fs::read_to_string(&held).unwrap();
    assert!(!template.contains("FINAL_PRD_DOCUMENT") && template.len() > 200);
    // A cap too low for the closing stage cannot be fixed by resuming, so it must not
    // strand a finished plan: nothing sent, the template saved, exit 0, the way to buy it said.
    let low = f._root.path().join("low.md");
    let (result, records, _) = run_to_file(&f, "", &low, true, Some(0.0001)).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    assert_eq!(final_write_calls(&f).len(), before);
    assert!(low.is_file());
    let skipped = records
        .iter()
        .find(|r| r["type"] == "plan.final_write_skipped")
        .expect("the skipped final write is reported");
    let reason = skipped["reason"].as_str().unwrap();
    assert!(
        reason.contains("squad run plan --start-over '<goal>' --yes --max-usd <cap>")
            && reason.contains("Nothing was sent"),
        "{reason}"
    );
}

#[tokio::test]
async fn an_unknown_final_write_reports_the_possible_charge_and_is_never_resent() {
    let f = Fixture::open("happy").await;
    let out = f._root.path().join("prd.md");
    let goal = "Design a bounded queue [final-write: unknown]";
    let (result, records, _) = run_to_file(&f, goal, &out, true, Some(1000.0)).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::COST_EXCEEDED_APPROVAL, "{error}");
    let text = rendered(&error);
    assert!(text.contains("Possible charge up to $"), "{text}");
    assert!(!text.contains("nothing could have been charged"), "{text}");
    assert!(!text.contains("bass_ackwards_prd"), "{text}");
    assert_eq!(final_write_calls(&f).len(), 1);
    assert!(
        records
            .iter()
            .any(|r| r["type"] == "plan.possible_charge" && r["stage"] == "final PRD"),
        "{records:?}"
    );
    // The template PRD still reaches -o.
    assert!(std::fs::read_to_string(&out).unwrap().len() > 200);
    // Resume: same code, the charge is reported again, and nothing is resent.
    let f = f.reopen().await;
    let again = f._root.path().join("again.md");
    let (result, records, _) = run_to_file(&f, "", &again, true, Some(1000.0)).await;
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::COST_EXCEEDED_APPROVAL, "{error}");
    let text = rendered(&error);
    assert!(text.contains("Possible charge up to $"), "{text}");
    assert!(!text.contains("nothing could have been charged"), "{text}");
    assert!(
        records
            .iter()
            .any(|r| r["type"] == "plan.possible_charge" && r["stage"] == "final PRD"),
        "{records:?}"
    );
    assert_eq!(
        final_write_calls(&f).len(),
        1,
        "an unknown write was resent"
    );
    assert!(again.is_file());
}

#[tokio::test]
async fn a_judge_too_small_for_the_final_write_keeps_the_template_without_a_paid_call() {
    let f = Fixture::open("happy").await;
    // Its published output limit minus its reasoning leaves less than the PRD floor.
    f.db.execute(
        "UPDATE catalog SET max_output=12000 WHERE slug='fixture/judge'",
        [],
    )
    .unwrap();
    let out = f._root.path().join("prd.md");
    let (result, records, _) =
        run_to_file(&f, "Design a bounded queue", &out, true, Some(1000.0)).await;
    assert!(matches!(result, Ok(0)), "{result:?}");
    assert!(final_write_calls(&f).is_empty());
    let skipped = records
        .iter()
        .find(|r| r["type"] == "plan.final_write_skipped")
        .expect("the skipped final write is reported");
    assert!(
        skipped["reason"]
            .as_str()
            .unwrap()
            .contains("can write at most"),
        "{skipped}"
    );
    let saved = records.iter().find(|r| r["type"] == "plan.saved").unwrap();
    assert_eq!(saved["finalWrite"], false);
}
