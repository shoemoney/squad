//! All on-ramp provider traffic stays on the loopback fixture.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_cli::wizard::{Picker, save, validate_key};
use squad_core::ping::{FREE_NOTICE, diagnose};
use squad_protocol::config::{LoadOptions, SquadConfig};
use std::{collections::BTreeMap, path::Path};
fn config(root: &Path, server: &offline::OfflineServer) -> SquadConfig {
    let env = server
        .environment()
        .lines()
        .filter_map(|line| line.strip_prefix("export ")?.split_once('='))
        .map(|(k, v)| (k.into(), v.trim_matches('\'').into()))
        .collect::<BTreeMap<String, String>>();
    SquadConfig::load_with_env(
        &LoadOptions {
            env_file: None,
            data_dir: Some(root.into()),
            working_dir: root.into(),
            config_dir: None,
            default_data_dir: root.into(),
        },
        &env,
    )
    .unwrap()
}
#[tokio::test]
async fn ping_is_parallel_cached_across_sessions_forced_and_billed() {
    let server = offline::OfflineServer::start("ping-all-pass", 0, 300)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(&root.path().join("sessions/one"), &server);
    let first = diagnose(&cfg).await.unwrap();
    assert!(!first.failed());
    assert_eq!(server.max_ping_concurrency(), cfg.agents.len() + 1);
    let requests = server.ping_requests();
    assert_eq!(requests.len(), cfg.agents.len() + 1);
    let actual = requests
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    let expected = cfg
        .agents
        .iter()
        .map(|a| a.model.clone())
        .chain(std::iter::once(cfg.judge.model.clone()))
        .collect();
    assert_eq!(actual, expected);
    let db = rusqlite::Connection::open(cfg.data_dir.join("squad.db")).unwrap();
    let paid: i64 = db
        .query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(paid, first.models.len() as i64 * 45);
    cfg.data_dir = root.path().join("sessions/two");
    let second = diagnose(&cfg).await.unwrap();
    assert!(
        second
            .models
            .iter()
            .all(|r| r.cached_age_seconds.is_some() && r.detail.contains("checked 0 min ago"))
    );
    assert_eq!(server.ping_requests().len(), first.models.len());
    cfg.ping.force = true;
    assert!(!diagnose(&cfg).await.unwrap().failed());
    assert_eq!(server.ping_requests().len(), first.models.len() * 2);
    cfg.ping.enabled = false;
    diagnose(&cfg).await.unwrap();
    assert_eq!(server.ping_requests().len(), first.models.len() * 2);
}
#[tokio::test]
async fn failures_are_named_not_cached_and_headless_keeps_available_models() {
    for (scenario, reason) in [
        ("ping-member-failed", "not found"),
        ("ping-rate-limited", "rate limited"),
        ("ping-timeout", "timed out"),
    ] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut cfg = config(root.path(), &server);
        cfg.ping.timeout_seconds = 1;
        let report = diagnose(&cfg).await.unwrap();
        assert!(report.failed());
        assert!(report.can_continue());
        assert!(
            report.models[0].detail.starts_with(reason),
            "{:?}",
            report.models[0]
        );
        let room =
            squad_core::RoomHandle::open(cfg.clone(), "main", squad_protocol::OpenMode::OneShot)
                .await
                .unwrap();
        assert!(room.startup_checks().failed());
        let state = room.try_state().await.unwrap();
        assert_eq!(
            state.models.iter().any(|m| m.nick.to_string() == "member0"),
            scenario == "ping-rate-limited"
        );
        room.shutdown().await.unwrap();
        assert_eq!(
            server
                .ping_requests()
                .iter()
                .filter(|m| *m == "fixture/member0")
                .count(),
            2
        );
        let json: serde_json::Value = serde_json::from_str(&report.error().message).unwrap();
        assert!(
            json["models"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["nick"] == "member0" && m["ok"] == false)
        );
    }
}
#[tokio::test]
async fn free_mixed_and_paid_use_the_same_flag_and_free_zero_cap_is_allowed() {
    for (scenario, count) in [("ping-free", 8), ("ping-mixed", 1), ("happy", 0)] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let root = tempfile::tempdir().unwrap();
        let mut cfg = config(root.path(), &server);
        if count == 8 {
            cfg.budget.daily_max_usd = 0.0;
        }
        let report = diagnose(&cfg).await.unwrap();
        assert_eq!(report.models.iter().filter(|r| r.free).count(), count);
        assert_eq!(report.notice.is_some(), count > 0);
        assert!(!report.failed());
        if count == 8 {
            let db = rusqlite::Connection::open(cfg.data_dir.join("squad.db")).unwrap();
            assert_eq!(
                db.query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }
    }
}
#[tokio::test]
async fn paid_ping_is_refused_at_zero_budget_without_a_request() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    cfg.budget.daily_max_usd = 0.0;
    assert!(diagnose(&cfg).await.unwrap().failed());
    assert!(server.ping_requests().is_empty());
}
#[tokio::test]
async fn key_validation_rejects_bad_and_distinguishes_free_and_paid() {
    for (scenario, free) in [("wizard-free", true), ("wizard-paid", false)] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        assert_eq!(
            validate_key(&server.base_url, "fixture-key").await.unwrap(),
            free
        );
        assert!(
            validate_key(&server.base_url, "bad-fixture-key")
                .await
                .is_err()
        );
    }
}
#[tokio::test]
async fn free_example_opens_without_paid_spend_and_notes_match_roster_data() {
    let server = offline::OfflineServer::start("wizard-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let env = BTreeMap::from([
        ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
        ("OPENROUTER_BASE_URL".into(), server.base_url.clone()),
    ]);
    let options = LoadOptions {
        env_file: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.example.free")),
        data_dir: Some(root.path().into()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    let cfg = SquadConfig::load_with_env(&options, &env).unwrap();
    let room = squad_core::RoomHandle::open(cfg, "main", squad_protocol::OpenMode::OneShot)
        .await
        .unwrap();
    let state = room.try_state().await.unwrap();
    assert!(state.models.iter().all(squad_protocol::Model::free));
    assert!(
        serde_json::to_value(&state.models)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["free"] == true)
    );
    for id in ["openrouter/free", "vendor/example:free"] {
        let mut sample = state.models[0].clone();
        sample.resolved_slug = squad_protocol::Text::new(id).unwrap();
        assert_eq!(serde_json::to_value(&sample).unwrap()["free"], true);
        sample.pricing = serde_json::json!({"prompt":"0.00001","completion":"0"});
        assert_eq!(serde_json::to_value(&sample).unwrap()["free"], false);
    }
    assert_eq!(state.daily_spend.spent_usd, 0.0);
    room.shutdown().await.unwrap();
    let example = std::fs::read_to_string(options.env_file.unwrap()).unwrap();
    for c in squad_protocol::roster::FREE_MODELS {
        assert!(example.contains(c.note.unwrap()));
    }
}
fn text(buffer: &ratatui::buffer::Buffer) -> String {
    buffer.content.iter().map(|c| c.symbol()).collect()
}
#[tokio::test]
async fn picker_limits_failed_toggles_and_screens_at_both_sizes() {
    let server = offline::OfflineServer::start("wizard-all-fail", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    let candidates = squad_protocol::roster::picker_candidates();
    cfg.agents = candidates
        .iter()
        .take(7)
        .map(|c| squad_protocol::config::AgentConfig {
            nick: c.nick.parse().unwrap(),
            model: c.id.clone(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    cfg.judge.model = candidates[0].id.clone();
    let mut picker = Picker::new(candidates, diagnose(&cfg).await.unwrap(), true);
    assert!(!picker.valid());
    picker.toggle();
    assert!(!picker.checked[0]);
    for (width, height) in [(80, 24), (140, 42)] {
        let mut buffer =
            ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
        picker.render(buffer.area, &mut buffer);
        let frame = text(&buffer);
        for needle in ["q Quit", "Retry scan", "FREE", "smartest free one"] {
            assert!(frame.contains(needle), "{needle}: {frame}");
        }
        squad_cli::wizard::render_key(buffer.area, &mut buffer, 12, "Key rejected; try again.");
        let key = text(&buffer);
        assert!(key.contains("Esc Quit") && key.contains("Key rejected"));
        assert!(!key.contains("fixture-key"));
    }
}
#[test]
fn setup_saves_atomically_preserves_settings_and_is_private() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("config");
    std::fs::write(
        &path,
        "SQUAD_ROUNDS=3\nOPENROUTER_API_KEY=old\nSQUAD_MODEL_OLD=old/model\n",
    )
    .unwrap();
    let candidates = squad_protocol::roster::picker_candidates();
    let checked = candidates.iter().map(|c| c.free).collect::<Vec<_>>();
    save(
        &path,
        "offline-synthetic-key",
        &candidates,
        &checked,
        &candidates[0].id,
    )
    .unwrap();
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("SQUAD_ROUNDS=3"));
    assert!(!content.contains("OLD="));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    assert!(FREE_NOTICE.len() <= 80);
}

#[tokio::test]
async fn headless_rate_limit_is_structured_and_doctor_stays_offline() {
    let server = offline::OfflineServer::start("ping-rate-limited", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let env = server
        .environment()
        .lines()
        .filter_map(|l| l.strip_prefix("export ")?.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.trim_matches('\'').to_owned()))
        .collect::<BTreeMap<_, _>>();
    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", root.path())
        .envs(&env)
        .current_dir(root.path())
        .args(["--env-file", "/dev/null", "send", "--json", "@all hello"])
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let values = text
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    let checks = values
        .iter()
        .find(|v| v["type"] == "startup.model_checks")
        .unwrap();
    assert!(
        checks["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["nick"] == "member0" && r["ok"] == false)
    );
    assert_eq!(checks["droppedMembers"], serde_json::json!([]));
    let before = server.ping_requests().len();
    let doctor = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", root.path())
        .envs(env)
        .current_dir(root.path())
        .args(["--env-file", "/dev/null", "doctor"])
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .unwrap();
    assert!(doctor.status.success());
    let text = String::from_utf8(doctor.stdout).unwrap();
    assert!(text.contains("Online checks not run"));
    assert_eq!(server.ping_requests().len(), before);
}

#[tokio::test]
async fn startup_reservation_includes_fixed_search_fees() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    cfg.agents.retain(|a| a.nick.as_str() == "perplexity");
    cfg.judge.model = "perplexity/sonar-pro-search".into();
    cfg.budget.daily_max_usd = 0.04;
    let report = diagnose(&cfg).await.unwrap();
    assert!(report.failed());
    assert!(
        server.ping_requests().is_empty(),
        "fixed search fees must be reserved before dispatch"
    );
}
#[test]
fn ping_cli_flags_are_global_and_mutually_exclusive() {
    use clap::Parser;
    let skip = squad_cli::args::Cli::try_parse_from(["squad", "--no-ping", "doctor"]).unwrap();
    assert!(skip.skip_ping);
    let force =
        squad_cli::args::Cli::try_parse_from(["squad", "send", "--ping", "@all hello"]).unwrap();
    assert!(force.force_ping);
    assert!(squad_cli::args::Cli::try_parse_from(["squad", "--no-ping", "--ping"]).is_err());
}

#[tokio::test]
async fn commit_only_ping_and_headless_picker_are_refused_without_dispatch() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    cfg.ping.enabled = false;
    let room = squad_core::RoomHandle::open(cfg, "main", squad_protocol::OpenMode::OneShot)
        .await
        .unwrap();
    assert!(matches!(
        room.submit_commit_only(squad_protocol::Request::Ping).await,
        squad_protocol::RequestResult::Rejected { .. }
    ));
    assert!(matches!(
        room.submit(squad_protocol::Request::Models).await,
        squad_protocol::RequestResult::Rejected { .. }
    ));
    assert!(server.ping_requests().is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn review_headless_keeps_answering_members_and_rate_limited_models() {
    for scenario in ["ping-member-failed", "ping-rate-limited"] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let root = tempfile::tempdir().unwrap();
        let cfg = config(root.path(), &server);
        let room = squad_core::RoomHandle::open(cfg, "main", squad_protocol::OpenMode::OneShot)
            .await
            .unwrap();
        assert!(room.startup_checks().failed());
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn review_cancelled_paid_scan_releases_inflight_holds() {
    let server = offline::OfflineServer::start("ping-timeout", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    cfg.ping.force = true;
    let task = tokio::spawn(async move { diagnose(&cfg).await });
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while !server
            .ping_requests()
            .iter()
            .any(|m| m == "fixture/member0")
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let store = squad_store::Store::open(root.path().join("squad.db")).unwrap();
    let before = store
        .call(|db| {
            Ok(
                db.query_row("SELECT SUM(reserved_micros) FROM spend_daily", [], |r| {
                    r.get::<_, i64>(0)
                })?,
            )
        })
        .unwrap();
    assert!(before > 0);
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    let after = store
        .call(|db| {
            Ok(db.query_row(
                "SELECT SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
                [],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(after, (0, 0));
}

#[tokio::test]
async fn review_mcp_starts_with_survivors_and_rejects_named_unavailable_member() {
    let server = offline::OfflineServer::start("ping-member-failed", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let backend = squad_cli::mcp::backend::Backend::new(Ok(config(root.path(), &server)), false);
    let roster = backend.roster().await.unwrap();
    assert!(
        roster["models"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["nick"] != "member0")
    );
    let report = backend.startup_checks().await.unwrap();
    assert!(
        report
            .models
            .iter()
            .any(|m| m.nick == "member0" && !m.ok && m.detail.contains("not found"))
    );
    let request = squad_cli::mcp::types::AskArgs {
        prompt: "hello".into(),
        participants: Some(vec!["member0".into()]),
        request_id: None,
        confirm: false,
    };
    assert!(backend.ask(request).await.is_err());
    assert!(backend.list_runs().await.is_ok());
    backend.shutdown().await.unwrap();
}

#[tokio::test]
async fn review_all_failed_headless_checks_return_the_model_report() {
    let server = offline::OfflineServer::start("wizard-all-fail", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &server);
    let error = squad_core::RoomHandle::open(cfg, "main", squad_protocol::OpenMode::OneShot)
        .await
        .err()
        .expect("no available members");
    assert_eq!(error.code, squad_protocol::ErrorCode::MODEL_UNAVAILABLE);
    let report: squad_core::ping::PingReport = serde_json::from_str(&error.message).unwrap();
    assert!(report.models.iter().all(|m| !m.ok));
}
