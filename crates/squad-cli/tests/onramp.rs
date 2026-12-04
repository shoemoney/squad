//! All on-ramp provider traffic stays on the loopback fixture.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_cli::wizard::{Picker, save, validate_key};
use squad_core::ping::{FREE_NOTICE, PingReport, PingResult, diagnose};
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
    // One ping and one strict contest ballot are both billed through startup accounting.
    assert_eq!(paid, first.models.len() as i64 * 90);
    assert!(
        first
            .models
            .iter()
            .all(|r| r.contest_readiness() == squad_agents::readiness::Readiness::Ready)
    );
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
async fn duplicate_model_seats_share_one_fresh_check_and_accounting_charge() {
    let server = offline::OfflineServer::start("ping-all-pass", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(&root.path().join("sessions/one"), &server);
    let model = cfg.agents[0].model.clone();
    for agent in &mut cfg.agents {
        agent.model = model.clone();
    }
    cfg.judge.model = model.clone();
    cfg.ping.force = true;
    let completed = std::sync::Mutex::new(std::collections::BTreeSet::new());
    let report = squad_core::ping::diagnose_with_progress(&cfg, &|seat| {
        if seat
            .error
            .as_deref()
            .is_some_and(|detail| detail.starts_with("ok"))
        {
            completed.lock().unwrap().insert(seat.nick.clone());
        }
    })
    .await
    .unwrap();
    assert_eq!(report.models.len(), cfg.agents.len() + 1);
    assert_eq!(
        completed.lock().unwrap().len(),
        report.models.len(),
        "each seat gets its completion update"
    );
    assert!(report.models.iter().all(|result| result.ok
        && result.contest_readiness() == squad_agents::readiness::Readiness::Ready));
    assert_eq!(
        server.ping_requests(),
        vec![model.clone()],
        "one ping per resolved model, even during a forced scan"
    );
    assert_eq!(
        server.probe_requests().len(),
        1,
        "one readiness probe shared by members and judge"
    );
    let db = rusqlite::Connection::open(cfg.data_dir.join("squad.db")).unwrap();
    let spent = || {
        db.query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap()
    };
    assert_eq!(spent(), 90, "one ping and one readiness charge");
    let forced = diagnose(&cfg).await.unwrap();
    assert!(!forced.failed());
    assert_eq!(server.ping_requests(), vec![model.clone(), model]);
    assert_eq!(
        server.probe_requests().len(),
        2,
        "explicit retry checks the model once again"
    );
    assert_eq!(spent(), 180);
    cfg.ping.force = false;
    let cached = diagnose(&cfg).await.unwrap();
    assert!(
        cached
            .models
            .iter()
            .all(|result| result.cached_age_seconds.is_some())
    );
    assert_eq!(server.ping_requests().len(), 2);
    assert_eq!(server.probe_requests().len(), 2);
    assert_eq!(spent(), 180, "cache reuse adds no provider charges");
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
        assert!(report.models[0].cached_age_seconds.is_none());
        assert!(room.startup_checks().models[0].cached_age_seconds.is_none());
        if scenario == "ping-rate-limited" {
            // The shared cooldown cannot fit this one-second probe budget.
            // Report busy without dispatching another request or caching a failure.
            assert!(
                room.startup_checks().models[0]
                    .detail
                    .starts_with("rate limited")
            );
        }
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
            if scenario == "ping-rate-limited" {
                1
            } else {
                2
            }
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
    assert_eq!(cfg.judge.model, "baidu/ernie-5.5-flash-preview:free");
    assert_eq!(
        cfg.agents
            .iter()
            .map(|a| a.nick.as_str())
            .collect::<Vec<_>>(),
        ["super", "ultra", "nano"]
    );
    assert_eq!(
        cfg.judge
            .conflict_fallbacks
            .iter()
            .map(|n| n.as_str())
            .collect::<Vec<_>>(),
        ["super", "ultra", "nano"]
    );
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
        // Nothing answered: the screen says so and offers only what can help.
        for needle in ["No models answered", "q Back", "Retry scan", "Esc Back"] {
            assert!(frame.contains(needle), "{needle}: {frame}");
        }
        assert!(!frame.contains("Save and open") && !frame.contains("All free"));
        squad_cli::wizard::render_key(buffer.area, &mut buffer, 12, "Key rejected; try again.");
        let key = text(&buffer);
        assert!(
            key.contains("Esc Quit setup options")
                && key.contains("F1 Help")
                && key.contains("Key rejected")
        );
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
        .envs(squad_test_support::isolated_process_environment())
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
        .envs(squad_test_support::isolated_process_environment())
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
async fn diagnostic_initializes_config_defaults_once_and_keeps_session_choices() {
    let server = offline::OfflineServer::start("ping-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path(), &server);
    cfg.defaults.rounds = 1;
    cfg.defaults.grill_rounds = 2;
    diagnose(&cfg).await.unwrap();
    let db = rusqlite::Connection::open(cfg.data_dir.join("squad.db")).unwrap();
    let rounds = || {
        db.query_row("SELECT value FROM vars WHERE name='ROUNDS'", [], |r| {
            r.get::<_, u32>(0)
        })
        .unwrap()
    };
    assert_eq!(rounds(), 1);
    db.execute("UPDATE vars SET value=3 WHERE name='ROUNDS'", [])
        .unwrap();
    cfg.defaults.rounds = 2;
    diagnose(&cfg).await.unwrap();
    assert_eq!(rounds(), 3);
    let room = squad_core::RoomHandle::open(cfg, "main", squad_protocol::OpenMode::OneShot)
        .await
        .unwrap();
    assert_eq!(rounds(), 3);
    room.shutdown().await.unwrap();
}

#[test]
fn saved_free_selection_has_resolvable_independent_fallbacks() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings");
    let candidates = squad_protocol::roster::picker_candidates();
    let checked = candidates.iter().map(|c| c.free).collect::<Vec<_>>();
    let judge = &candidates.iter().find(|c| c.free).unwrap().id;
    save(&path, "synthetic-key", &candidates, &checked, judge).unwrap();
    let options = LoadOptions {
        env_file: Some(path),
        data_dir: Some(root.path().into()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    let cfg = SquadConfig::load_with_env(&options, &BTreeMap::new()).unwrap();
    assert!(!cfg.judge.conflict_fallbacks.is_empty());
    for pair in cfg
        .agents
        .iter()
        .enumerate()
        .flat_map(|(i, a)| cfg.agents.iter().skip(i + 1).map(move |b| (a, b)))
    {
        assert!(cfg.judge.conflict_fallbacks.iter().any(|n| {
            cfg.agents
                .iter()
                .any(|a| &a.nick == n && a.model != pair.0.model && a.model != pair.1.model)
        }));
    }
    assert!(
        cfg.agents
            .iter()
            .all(|a| candidates.iter().any(|c| c.free && c.id == a.model))
    );
}

#[test]
fn unresolved_picker_preserves_free_hint_and_reports_unknown_price() {
    use squad_core::ping::{PingReport, PingResult};
    let mut c = squad_protocol::roster::picker_candidates().remove(0);
    c.hidden = false;
    c.free = true;
    let result = PingResult {
        nick: c.nick.clone(),
        model: c.id.clone(),
        free: false,
        price_known: false,
        ok: false,
        detail: "not found; OpenRouter has no model with this name".into(),
        response: None,
        latency_ms: 0,
        cached_age_seconds: None,
        readiness: None,
    };
    // A second, working model keeps the picker itself on screen.
    let mut other = squad_protocol::roster::picker_candidates().remove(1);
    other.hidden = false;
    other.free = true;
    let working = PingResult {
        nick: other.nick.clone(),
        model: other.id.clone(),
        free: true,
        price_known: true,
        ok: true,
        detail: "ok (10 ms)".into(),
        response: Some("ok".into()),
        latency_ms: 10,
        cached_age_seconds: None,
        readiness: None,
    };
    let picker = Picker::new(
        vec![c, other],
        PingReport {
            models: vec![result, working],
            notice: None,
        },
        true,
    );
    // The catalog still calls it free; a failed check never makes it tickable.
    assert!(picker.candidates.iter().all(|c| c.free));
    assert!(picker.checked.iter().filter(|v| **v).count() == 1);
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(buffer.area, &mut buffer);
    let frame = text(&buffer);
    // No "?" prices and no jargon legend: the badge is FREE, the status says what happened.
    assert!(frame.contains("FREE ✗ not found"), "{frame}");
    assert!(!frame.contains("FREE?") && !frame.contains("price unresolved"));
    assert!(!frame.contains("PAID ○ needs credits"));
}

#[test]
fn recovery_and_scan_help_clear_underlying_controls_at_80x24() {
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    for cell in &mut buffer.content {
        cell.set_symbol("X");
    }
    squad_tui::startup::render_ping_help(buffer.area, &mut buffer);
    let frame = text(&buffer);
    assert!(!frame.contains('X'));
    assert!(frame.contains("Esc Close help"));
    assert!(!frame.contains("r Retry check"));
    assert!(!frame.contains("env file"));
    squad_tui::startup::render_scan_help(buffer.area, &mut buffer);
    let frame = text(&buffer);
    assert!(frame.contains("Model scan help"));
    assert!(!frame.contains("Continue explicitly"));
}

#[test]
fn default_picker_caps_answering_models_and_keeps_distinctive_id_suffixes() {
    use squad_core::ping::{PingReport, PingResult};
    let candidates = (0..17)
        .map(|i| squad_protocol::roster::PickerCandidate {
            id: format!("provider/a-very-long-model-name-with-a-distinctive-suffix-{i}:free"),
            nick: format!("model{i}"),
            free: true,
            note: Some("A long catalog note should not hide the model identity".into()),
            order: i,
            hidden: false,
        })
        .collect::<Vec<_>>();
    let models = candidates
        .iter()
        .map(|c| PingResult {
            nick: c.nick.clone(),
            model: c.id.clone(),
            free: true,
            price_known: true,
            ok: true,
            detail: "ok".into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
            readiness: None,
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    assert!(picker.valid());
    assert_eq!(
        picker.count(),
        7,
        "preselect the default roster size, not the room maximum"
    );
    assert!(picker.checked[..7].iter().all(|tick| *tick));
    assert!(picker.checked[7..].iter().all(|tick| !*tick));
    // Explicit All free may fill the room; the maximum-selection checks below stay intact.
    picker.select_free();
    assert_eq!(picker.checked.iter().filter(|v| **v).count(), 12);
    assert!(picker.checked[..12].iter().all(|v| *v));
    assert!(picker.checked[12..].iter().all(|v| !*v));
    let mut b = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(b.area, &mut b);
    let frame = text(&b);
    // The limit and the hidden rows are both stated, and the highlighted row's full ID is
    // always on screen so similar models cannot be mistaken for each other.
    assert!(
        frame.contains("12 ticked. You can tick up to 12."),
        "{frame}"
    );
    for control in ["↑/↓ Move", "e Expert", "f All free", "F1 Help"] {
        assert!(frame.contains(control), "missing {control}: {frame}");
    }
    assert!(frame.contains("3 more models below ↓"), "{frame}");
    assert!(
        frame.contains("model13"),
        "the extra visible row must match the hidden count: {frame}"
    );
    assert!(
        !frame.contains("[ ] model14"),
        "the first hidden row must remain off screen: {frame}"
    );
    assert!(frame.contains("suffix-0:free"), "{frame}");
    assert!(frame.contains("Selected 12 free models"), "{frame}");
    assert!(frame.contains("limited and unreliable"), "{frame}");
    let mut wide = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 120, 36));
    picker.render(wide.area, &mut wide);
    let wide_frame = text(&wide);
    assert!(
        wide_frame.contains("Selected 12 free models"),
        "{wide_frame}"
    );
    assert!(wide_frame.contains("Enter Save and open"), "{wide_frame}");
    picker.selected = 12;
    picker.toggle();
    assert_eq!(picker.checked.iter().filter(|v| **v).count(), 12);
    assert!(!picker.checked[12]);
    assert_eq!(
        picker.message,
        "Maximum 12 models. Untick one before ticking another."
    );
    assert!(picker.valid());
    picker.select_free();
    assert_eq!(picker.checked.iter().filter(|v| **v).count(), 12);
    assert!(picker.message.is_empty());
}

#[tokio::test]
async fn explicit_loopback_catalog_urls_update_cache_and_reject_bad_schema_without_auth() {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    let server = MockServer::start().await;
    let root = tempfile::tempdir().unwrap();
    let models = include_str!("../../squad-agents/src/catalog/builtin-models.json");
    let hints = include_str!("../../squad-agents/src/catalog/builtin-catalog.json");
    let mut env = BTreeMap::from([
        (
            "SQUAD_TEST_CATALOG_MODELS_URL".into(),
            format!("{}/models", server.uri()),
        ),
        (
            "SQUAD_TEST_CATALOG_HINTS_URL".into(),
            format!("{}/hints", server.uri()),
        ),
    ]);
    let options = LoadOptions {
        env_file: Some("/dev/null".into()),
        data_dir: Some(root.path().into()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(models, "application/json"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/hints"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(hints, "application/json"))
        .mount(&server)
        .await;
    let a = squad_cli::catalog::for_setup(&options, &env, "http://127.0.0.1:9").await;
    assert!(matches!(
        a.status,
        squad_agents::catalog::Status::Updated { .. }
    ));
    #[cfg(unix)]
    let previous_inode = {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(root.path().join("catalog/previous.json"))
            .unwrap()
            .ino()
    };
    let mut session_options = options.clone();
    session_options.data_dir = Some(root.path().join("sessions/session-a"));
    let b = squad_cli::catalog::for_setup(&session_options, &env, "http://127.0.0.1:9").await;
    assert!(matches!(
        b.status,
        squad_agents::catalog::Status::Unchanged { .. }
    ));
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(
            previous_inode,
            std::fs::metadata(root.path().join("catalog/previous.json"))
                .unwrap()
                .ino(),
            "unchanged inventory must not rewrite/fsync the baseline"
        );
    }
    for request in server.received_requests().await.unwrap() {
        assert!(!request.headers.contains_key("authorization"));
    }
    let invalid_root = root.path().join("invalid");
    let mut invalid_options = options.clone();
    invalid_options.data_dir = Some(invalid_root);
    server.reset().await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(models, "application/json"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/hints"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"schema_version":999,"models":{}})),
        )
        .mount(&server)
        .await;
    let bad = squad_cli::catalog::for_setup(&invalid_options, &env, "http://127.0.0.1:9").await;
    let said = bad.status.to_string();
    assert!(
        said == "Could not read descriptions. Using included ones. Model list is current.",
        "{said}"
    );
    assert!(
        matches!(&bad.status, squad_agents::catalog::Status::NotesFallback {
        built_in: true, reason, ..
    } if reason == "unsupported schema")
    );
    assert!(!said.contains("hints") && !said.contains("schema"));
    env.insert("SQUAD_CATALOG".into(), "off".into());
    let disabled = squad_cli::catalog::for_setup(&options, &env, "http://127.0.0.1:9").await;
    assert!(
        squad_cli::catalog::status_line(&disabled, "http://127.0.0.1:9")
            .contains("not fetched for a custom provider")
    );
}

#[tokio::test]
async fn offline_fixture_stream_costs_match_its_free_and_paid_metadata() {
    for (scenario, model, free) in [
        ("ping-free", "fixture/member0", true),
        ("wizard-free", "baidu/ernie-5.5-flash-preview:free", true),
        ("ping-mixed", "fixture/member1", false),
    ] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let catalog: serde_json::Value = client
            .get(format!("{}/models", server.base_url.trim_end_matches('/')))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let metadata = catalog["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == model)
            .unwrap();
        assert_eq!(
            metadata["pricing"]["prompt"] == "0" && metadata["pricing"]["completion"] == "0",
            free
        );
        let response=client.post(format!("{}/chat/completions",server.base_url.trim_end_matches('/'))).json(&serde_json::json!({"model":model,"stream":true,"messages":[{"role":"user","content":"A fixture answer"}],"max_tokens":16})).send().await.unwrap().text().await.unwrap();
        let cost = response
            .lines()
            .filter_map(|l| l.strip_prefix("data: "))
            .filter_map(|s| serde_json::from_str::<serde_json::Value>(s).ok())
            .find_map(|v| v["usage"]["cost"].as_f64())
            .unwrap();
        assert_eq!(
            cost == 0.0,
            free,
            "{scenario} {model}: metadata and streamed usage disagree"
        );
    }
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
    // Prepare the database before timing an in-flight provider cancellation.
    // Concurrent cold schema migrations are setup, not evidence of dispatch.
    let store = squad_store::Store::open(root.path().join("squad.db")).unwrap();
    let mut task = tokio::spawn(async move { diagnose(&cfg).await });
    squad_test_support::timeout(
        std::time::Duration::from_secs(5),
        "onramp.rs::review_cancelled_paid_scan_releases_inflight_holds",
        async {
            while !server
                .ping_requests()
                .iter()
                .any(|m| m == "fixture/member0")
            {
                if task.is_finished() {
                    panic!(
                        "diagnose ended before the paid request: {:?}; observed pings: {:?}",
                        (&mut task).await,
                        server.ping_requests()
                    );
                }
                // Let the current-thread runtime poll the fixture's HTTP socket,
                // rather than continuously rescheduling this observation loop.
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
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

#[test]
fn unconfirmed_free_hint_is_never_selected_even_with_pings_off() {
    use squad_core::ping::{PingReport, PingResult};
    let candidate = squad_protocol::roster::PickerCandidate {
        id: "fixture/hint:free".into(),
        nick: "hint".into(),
        free: true,
        note: None,
        order: 0,
        hidden: false,
    };
    let mut picker = Picker::new(
        vec![candidate],
        PingReport {
            notice: None,
            models: vec![PingResult {
                nick: "hint".into(),
                model: "fixture/hint:free".into(),
                free: false,
                price_known: false,
                ok: true,
                detail: "model checks skipped".into(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            }],
        },
        false,
    );
    assert!(!picker.checked[0]);
    picker.toggle();
    assert!(!picker.checked[0]);
    assert!(picker.message.contains("Price is unconfirmed"));
    picker.select_free();
    assert!(!picker.checked[0]);
}

fn answered(nick: &str, id: &str, free: bool, price_known: bool) -> squad_core::ping::PingResult {
    squad_core::ping::PingResult {
        nick: nick.into(),
        model: id.into(),
        free,
        price_known,
        ok: true,
        detail: if price_known {
            "answered".into()
        } else {
            "check skipped".into()
        },
        response: None,
        latency_ms: 40,
        cached_age_seconds: None,
        readiness: None,
    }
}

fn candidate(nick: &str, id: &str, order: u32) -> squad_protocol::roster::PickerCandidate {
    squad_protocol::roster::PickerCandidate {
        id: id.into(),
        nick: nick.into(),
        free: true,
        note: None,
        order,
        hidden: false,
    }
}

#[test]
fn picker_that_can_tick_nothing_never_offers_save() {
    use squad_core::ping::PingReport;
    // Pings off and no price confirmed for any model: every row "answered", none can be
    // ticked. That is the same dead end as "nothing answered", so it gets the same screen.
    let nicks = ["alpha", "bravo", "charlie"];
    let candidates: Vec<_> = nicks
        .iter()
        .enumerate()
        .map(|(i, n)| candidate(n, &format!("fixture/{n}:free"), i as u32))
        .collect();
    let models: Vec<_> = candidates
        .iter()
        .map(|c| answered(&c.nick, &c.id, false, false))
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    assert!(picker.nothing_works());
    assert!(!picker.valid());
    for (width, height) in [(80, 24), (140, 42)] {
        let mut buffer =
            ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
        picker.render(buffer.area, &mut buffer);
        let frame = text(&buffer);
        for needle in ["could not confirm the price", "Retry scan", "Esc Back"] {
            assert!(frame.contains(needle), "{needle}: {frame}");
        }
        assert!(
            !frame.contains("Save and open") && !frame.contains("All free"),
            "{frame}"
        );
    }
}

#[test]
fn a_judge_outside_the_room_is_named_on_the_picker_at_both_sizes() {
    use squad_core::ping::PingReport;
    for nick in ["ernie", "extraordinarilylong"] {
        let candidates: Vec<_> = [nick, "bravo", "charlie"]
            .iter()
            .enumerate()
            .map(|(i, n)| candidate(n, &format!("fixture/{n}:free"), i as u32))
            .collect();
        let models: Vec<_> = candidates
            .iter()
            .map(|c| answered(&c.nick, &c.id, true, true))
            .collect();
        let mut picker = Picker::new(
            candidates,
            PingReport {
                models,
                notice: None,
            },
            true,
        );
        // Two ticked, one left over to judge.
        picker.proven = picker.results.iter().map(|r| r.model.clone()).collect();
        picker.checked = vec![false, true, true];
        let (judge, notice) = squad_cli::wizard::debate_judge(&picker).unwrap();
        assert!(judge.contains(nick));
        let notice = notice.unwrap();
        assert_eq!(
            notice,
            format!("{nick} will judge debates; it is not in the room (FREE)")
        );
        for (width, height) in [(80, 24), (140, 42)] {
            let mut buffer =
                ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
            picker.render_themed_with_judge(
                &squad_tui::wizard::setup_theme(None),
                buffer.area,
                &mut buffer,
                Some(&notice),
            );
            let frame = text(&buffer);
            assert!(frame.contains(&notice), "{width}x{height}: {frame}");
            assert!(frame.contains("Save and open"), "{frame}");
        }
        // A judge inside the room still discloses its price tier.
        picker.checked = vec![true, true, true];
        assert!(
            squad_cli::wizard::debate_judge(&picker)
                .unwrap()
                .1
                .is_some_and(|n| n.contains("(FREE)"))
        );
    }
}

#[test]
fn forced_exit_cleanup_works_while_startup_allocation_is_alive() {
    let root = tempfile::tempdir().unwrap();
    let session = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let allocation = squad_cli::sessions::StartupAllocation::new(root.path(), &session);
    allocation.exit_cleanup()();
    assert!(!session.data_dir.exists());
    assert!(squad_cli::sessions::list(root.path()).unwrap().is_empty());
}

#[tokio::test]
async fn rejected_catalog_reason_reaches_startup_status_line() {
    use squad_agents::catalog::{LoadedCatalog, Status};
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &server);
    // The status line says, in plain words, why a downloaded list was refused, and does not
    // pass a refusal off as "could not reach".
    for (reason, unreadable, said) in [
        (
            "models catalog exceeds 512-entry limit",
            true,
            "Model list is too large",
        ),
        ("models invalid catalog JSON", true, "Could not read models"),
        ("models fetch failed", false, "Could not download models"),
    ] {
        let catalog = LoadedCatalog {
            proven: Default::default(),
            candidates: vec![],
            status: Status::Fallback {
                count: 0,
                built_in: true,
                unreadable,
                reason: reason.into(),
            },
        };
        let mut screen = squad_tui::startup::StartupScreen::new(&cfg);
        screen.set_catalog_status(Some(squad_cli::catalog::status_line(
            &catalog,
            &cfg.openrouter_base_url,
        )));
        let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 140, 42));
        screen.render(buffer.area, &mut buffer, std::time::Duration::ZERO);
        let shown = text(&buffer);
        assert!(shown.contains(said), "{reason}: {shown}");
        assert_eq!(
            shown.contains("Could not download models"),
            said.starts_with("Could not download"),
            "{reason}: {shown}"
        );
    }
}

#[tokio::test]
async fn free_suffix_with_request_fee_is_shown_as_paid() {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    let server = MockServer::start().await;
    let model = "fixture/fee:free";
    Mock::given(method("GET")).and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{
            "id":model,"context_length":100000,"top_provider":{"max_completion_tokens":4096},
            "supported_parameters":["tools"],"pricing":{"prompt":"0","completion":"0","request":"0.001"}
        }]}))).mount(&server).await;
    let root = tempfile::tempdir().unwrap();
    let cfg = squad_protocol::config::SquadConfig::load_with_env(
        &squad_protocol::config::LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            (
                "OPENROUTER_BASE_URL".into(),
                format!("{}/api/v1/", server.uri()),
            ),
            ("SQUAD_MODEL_FEE".into(), model.into()),
            ("SQUAD_JUDGE_MODEL".into(), model.into()),
            ("SQUAD_PING".into(), "off".into()),
        ]),
    )
    .unwrap();
    let report = diagnose(&cfg).await.unwrap();
    assert!(report.models.iter().all(|r| r.price_known && !r.free));
    let picker = Picker::new(
        vec![squad_protocol::roster::PickerCandidate {
            id: model.into(),
            nick: "fee".into(),
            free: true,
            note: None,
            order: 0,
            hidden: false,
        }],
        report,
        false,
    );
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 140, 42));
    picker.render(buffer.area, &mut buffer);
    assert!(text(&buffer).contains("PAID"), "{}", text(&buffer));
}

/// Check complete sentences, rather than just an early word that could survive clipping.
#[tokio::test]
async fn every_onramp_state_keeps_warnings_and_controls_at_80_columns() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_core::ping::PingReport;
    use squad_tui::wizard::{Tone, render_key_themed};
    let area = Rect::new(0, 0, 80, 24);
    let flatten = |buf: &Buffer| {
        text(buf)
            .replace(['│', '┃'], " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let check = |buf: &Buffer, phrases: &[&str]| {
        let rendered = flatten(buf);
        let candidates = squad_protocol::roster::picker_candidates();
        for cells in buf.content.chunks(usize::from(buf.area.width)) {
            let row = cells.iter().map(|c| c.symbol()).collect::<String>();
            for candidate in &candidates {
                if row.contains(&candidate.id) {
                    assert!(
                        row.contains("OpenRouter ID:"),
                        "Model ID outside selected detail: {row}"
                    );
                }
            }
            assert!(
                !row.contains("✗ error")
                    && !row.contains("✗ busy")
                    && !row.contains("Enter Tick models first"),
                "Unhelpful status or action: {row}"
            );
            assert!(!row.contains("maker/m"), "Model ID outside detail: {row}");
        }
        for phrase in phrases {
            assert!(
                rendered.contains(phrase),
                "Missing full line: {phrase}\n{rendered}"
            );
        }
    };
    for mode in [
        squad_tui::fx::ThemeMode::Dark,
        squad_tui::fx::ThemeMode::Light,
        squad_tui::fx::ThemeMode::Mono,
    ] {
        let theme = squad_tui::theme::Theme::with_mode(squad_tui::fx::ColorTier::TrueColor, mode);
        for (tone, message) in [
            (Tone::Plain, ""),
            (Tone::Working, "Checking key…"),
            (Tone::Problem, "Key rejected; create or paste another key."),
            (
                Tone::Problem,
                "Could not reach OpenRouter; check connectivity and retry.",
            ),
        ] {
            let mut buf = Buffer::empty(area);
            render_key_themed(&theme, area, &mut buf, 100, message, tone);
            let selected_row = buf
                .content
                .chunks(usize::from(area.width))
                .position(|row| {
                    row.iter().map(|c| c.symbol()).collect::<String>().contains(
                        if tone == Tone::Working {
                            "> Wait (recommended)"
                        } else {
                            "> [Enter] Check this key"
                        },
                    )
                })
                .expect("key setup visibly selects its default action");
            let row = &buf.content[selected_row * usize::from(area.width)
                ..(selected_row + 1) * usize::from(area.width)];
            let selected_columns = row
                .iter()
                .enumerate()
                .filter_map(|(x, c)| {
                    c.modifier
                        .contains(ratatui::style::Modifier::REVERSED)
                        .then_some(x)
                })
                .collect::<Vec<_>>();
            assert!(
                selected_columns.len() >= usize::from(area.width.saturating_sub(4)),
                "default action fills the content row"
            );
            assert_eq!(
                selected_columns,
                (*selected_columns.first().unwrap()..=*selected_columns.last().unwrap())
                    .collect::<Vec<_>>(),
                "selection is one continuous bar"
            );
            for (index, cell) in buf.content.iter().enumerate() {
                if index / usize::from(area.width) != selected_row {
                    assert!(
                        !cell.modifier.contains(ratatui::style::Modifier::REVERSED),
                        "the key field and recovery copy remain unselected"
                    );
                }
            }
            let controls = if tone == Tone::Working {
                vec![
                    message,
                    "Esc Back to key entry",
                    "Ctrl+C Cancel check",
                    "F1 Help",
                    "Wait (recommended)",
                ]
            } else {
                vec![
                    message,
                    "Alt+o Open key page",
                    "Enter Check key",
                    "Esc Quit setup options",
                    "F1 Help",
                ]
            };
            check(&buf, &controls);
            check(
                &buf,
                &["Saved only when you finish setup or choose Save my key and try again later:"],
            );
        }
        for (estimate, displayed) in [
            (
                "Scan: about $0.82 at most for 5 models; 2 could not be priced. Daily budget: $150.00.",
                "Scan: about $0.82 at most for 5 models; 2 could not be priced. Session limit: $150.00.",
            ),
            (
                "Scan price unavailable right now; daily budget limits it to $150.00.",
                "Scan price unavailable right now; session limit limits it to $150.00.",
            ),
        ] {
            let mut buf = Buffer::empty(area);
            squad_tui::wizard::render_scan_consent(&theme, area, &mut buf, estimate);
            check(
                &buf,
                &[
                    displayed,
                    "No paid model is called unless you choose a.",
                    "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.",
                    "Change session limit: quit, then run SQUAD_DAILY_MAX_USD=5 squad.",
                    "Enter/f Free scan: $0.00 (recommended)",
                    "Optional paid scan (billed)",
                    "a Include paid models",
                    "Esc Back to key",
                    "q Back",
                    "? Help",
                ],
            );
        }
        let server = offline::OfflineServer::start("ping-free", 0, 0)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let cfg = config(root.path(), &server);
        for status in [
            None,
            Some(
                "Fetched the free-model list from OpenRouter and the Squad repository: 9 free models.",
            ),
            Some(
                "Could not reach the model list, so using the list that shipped with this version (9 free models). Some newer free models may be missing.",
            ),
        ] {
            for detail in [
                "waiting for ping",
                "ok",
                "not found",
                "rate limited",
                "timed out",
                "provider error referencing private/raw-model:free",
            ] {
                let mut screen = squad_tui::startup::StartupScreen::for_setup(&cfg);
                screen.set_catalog_status(status.map(str::to_owned));
                for agent in &cfg.agents {
                    screen.update(squad_tui::startup::SeatProgress {
                        nick: agent.nick.to_string(),
                        free: false,
                        result: if detail == "ok" || detail.starts_with("waiting") {
                            Ok(detail.into())
                        } else {
                            Err(detail.into())
                        },
                    });
                }
                let mut buf = Buffer::empty(area);
                screen.render(area, &mut buf, std::time::Duration::ZERO);
                check(&buf, &["Esc Back", "? Help"]);
                assert!(!text(&buf).contains("private/raw-model"), "{}", text(&buf));
                if detail.contains("private/raw-model") {
                    assert!(text(&buf).contains("no reason given"), "{}", text(&buf));
                }
                if let Some(status) = status {
                    check(&buf, &[status]);
                }
            }
        }
        // Each result class, at the top and bottom, with zero, default, and paid selections.
        for failure in [
            None,
            Some("not found"),
            Some("no access"),
            Some("timed out"),
            Some("rate limited"),
            Some("provider error"),
            Some("overloaded; wait a minute, then retry"),
            Some("temporarily unavailable; wait a minute, then retry"),
            Some("request rejected; choose another model"),
            Some("bad response; retry"),
            Some("OpenRouter gave no reason (code 502); retry"),
            Some("no access; needs credits"),
            Some("provider error; paid scan not approved"),
        ] {
            for all_failed in [false, true] {
                let candidates = squad_protocol::roster::picker_candidates();
                let mut models = candidates
                    .iter()
                    .map(|c| answered(&c.nick, &c.id, c.free, true))
                    .collect::<Vec<_>>();
                if let Some(reason) = failure {
                    for (i, r) in models.iter_mut().enumerate() {
                        if all_failed || i > 0 {
                            r.ok = false;
                            r.detail = reason.into();
                        }
                    }
                }
                let mut picker = Picker::new(
                    candidates,
                    PingReport {
                        models,
                        notice: None,
                    },
                    false,
                );
                for selection in [0, 1, 2] {
                    if selection == 1 {
                        picker.checked.fill(false);
                        assert!(!picker.valid());
                    }
                    if selection == 2 {
                        for (t, r) in picker.checked.iter_mut().zip(&picker.results) {
                            *t = r.ok && r.price_known;
                        }
                        picker.message.clear();
                    }
                    for row in [0, picker.candidates.len() - 1] {
                        picker.selected = row;
                        let notice = squad_cli::wizard::debate_judge(&picker).and_then(|(_, n)| n);
                        let mut buf = Buffer::empty(area);
                        picker.render_themed_with_judge(&theme, area, &mut buf, notice.as_deref());
                        check(&buf, &["r Retry scan", "q Back", "? Help"]);
                        if !picker.nothing_works() {
                            check(&buf, &["Space Tick", "Esc Back", &picker.message]);
                            if picker.count() >= 2
                                && let Some(notice) = &notice
                            {
                                check(&buf, &[notice]);
                            }
                            let paid = picker
                                .checked
                                .iter()
                                .zip(&picker.candidates)
                                .filter(|(t, c)| **t && !c.free)
                                .count();
                            if paid > 0 {
                                check(
                                    &buf,
                                    &[&format!(
                                        "{paid} paid models ticked: each message costs money."
                                    )],
                                );
                            }
                        } else if failure == Some("not found") {
                            check(
                                &buf,
                                &[&format!(
                                    "{} models were not found: OpenRouter no longer lists them.",
                                    picker.results.len()
                                )],
                            );
                        }
                    }
                }
            }
        }
        for unpriced in [false, true] {
            let candidates = if unpriced {
                vec![candidate("unknown", "maker/unknown", 0)]
            } else {
                vec![]
            };
            let models = candidates
                .iter()
                .map(|c| answered(&c.nick, &c.id, true, false))
                .collect();
            let picker = Picker::new(
                candidates,
                PingReport {
                    models,
                    notice: None,
                },
                true,
            );
            let mut buf = Buffer::empty(area);
            picker.render(area, &mut buf);
            check(
                &buf,
                &[
                    "r Retry scan",
                    "Esc Back to key / saved session",
                    "q Back",
                    "? Help",
                ],
            );
            check(
                &buf,
                &[if unpriced {
                    "Squad could not confirm the price of 1 model, so it cannot tell which are free and ticks none."
                } else {
                    "Press r to fetch the list again. If it keeps happening, press Esc to return (setup: key; saved session: room)."
                }],
            );
        }
        for size in [2, 18] {
            for can_continue in [false, true] {
                let mut models: Vec<_> = (0..size)
                    .map(|i| {
                        let mut r = answered(&format!("m{i}"), &format!("maker/m{i}"), true, true);
                        r.ok = can_continue && i == 0;
                        if !r.ok {
                            r.detail = "not found".into();
                        }
                        r
                    })
                    .collect();
                let mut judge = models[0].clone();
                judge.nick = "judge".into();
                models.push(judge);
                let report = PingReport {
                    models,
                    notice: Some(FREE_NOTICE.into()),
                };
                let mut buf = Buffer::empty(area);
                squad_tui::startup::render_ping_failure_themed(&theme, &report, area, &mut buf);
                check(
                    &buf,
                    &[
                        "Enter/r Retry check",
                        "q Quit",
                        "? Help",
                        "m Choose different models",
                        "not found: OpenRouter has no model by this name any more.",
                        "m1",
                    ],
                );
                if can_continue {
                    check(&buf, &["c Continue without the failed ones"]);
                } else {
                    assert!(!text(&buf).contains(FREE_NOTICE));
                    check(
                        &buf,
                        &[
                            "> Enter/r Retry the check",
                            "m Choose different models",
                            "q Quit",
                        ],
                    );
                }
            }
        }
    }
}

#[test]
fn paid_answers_require_a_tick_and_unknown_notes_show_only_the_maker() {
    use squad_core::ping::PingReport;
    let mut candidates = vec![
        candidate("free", "maker/plain:free", 0),
        candidate("paid", "maker/raw-id-should-not-be-a-note", 1),
    ];
    candidates[1].free = false;
    let models = candidates
        .iter()
        .map(|c| answered(&c.nick, &c.id, c.free, true))
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    assert_eq!(picker.checked, [true, false]);
    picker.selected = 0;
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(buf.area, &mut buf);
    let frame = text(&buf);
    assert!(!frame.contains("raw-id-should-not-be-a-note"), "{frame}");
    picker.selected = 1;
    picker.toggle();
    assert_eq!(picker.checked, [true, true]);
}

#[test]
fn judge_defaults_never_enable_an_unticked_paid_model() {
    use squad_core::ping::PingReport;
    let mut candidates = vec![
        candidate("free", "fixture/free", 0),
        candidate("paid", "fixture/paid", 1),
    ];
    candidates[1].free = false;
    let mut models: Vec<_> = candidates
        .iter()
        .map(|c| answered(&c.nick, &c.id, c.free, true))
        .collect();
    let mut recommended = models[1].clone();
    recommended.nick = "judge".into();
    models.push(recommended);
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    assert_eq!(
        squad_cli::wizard::debate_judge(&picker).unwrap().0,
        "fixture/free"
    );
    picker.results[0].ok = false;
    picker.checked.fill(false);
    assert!(squad_cli::wizard::debate_judge(&picker).is_none());
    picker.selected = 1;
    picker.toggle();
    assert_eq!(
        squad_cli::wizard::debate_judge(&picker).unwrap().0,
        "fixture/paid"
    );
}

#[test]
fn paid_judge_is_disclosed_and_included_once_in_the_cost_count() {
    use squad_core::ping::PingReport;
    let candidates: Vec<_> = (0..3)
        .map(|i| {
            let mut c = candidate(&format!("paid{i}"), &format!("maker/paid{i}"), i);
            c.free = false;
            c
        })
        .collect();
    let models = candidates
        .iter()
        .map(|c| answered(&c.nick, &c.id, false, true))
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    assert_eq!(picker.count(), 0);
    picker.toggle();
    let (_, notice) = squad_cli::wizard::debate_judge(&picker).unwrap();
    assert!(notice.is_none(), "One selected member cannot debate");
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render_themed_with_judge(
        &squad_tui::wizard::setup_theme(None),
        buf.area,
        &mut buf,
        notice.as_deref(),
    );
    let frame = text(&buf);
    assert!(
        frame.contains("1 paid model ticked: each message costs money."),
        "{frame}"
    );
    assert!(!frame.contains("2 paid models"), "{frame}");
}

#[test]
fn two_model_warning_counts_concrete_models_instead_of_alias_rows() {
    use squad_core::ping::PingReport;
    let candidates: Vec<_> = (0..3)
        .map(|i| candidate(&format!("m{i}"), &format!("~maker/m{i}"), i))
        .collect();
    let models = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| {
            answered(
                &c.nick,
                if i < 2 { "maker/same" } else { "maker/other" },
                true,
                true,
            )
        })
        .collect();
    let picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        true,
    );
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(buf.area, &mut buf);
    assert!(text(&buf).contains("Chat works with two. Tournaments need three entrants;"));
}

#[test]
fn paid_scan_picker_refuses_a_thirteenth_tick_with_an_explanation() {
    let candidates = (0..13)
        .map(|i| squad_protocol::roster::PickerCandidate {
            id: format!("fixture/limit-{i}"),
            nick: format!("member{i}"),
            free: i < 4,
            note: None,
            order: i,
            hidden: false,
        })
        .collect::<Vec<_>>();
    let models = candidates
        .iter()
        .map(|c| PingResult {
            nick: c.nick.clone(),
            model: c.id.clone(),
            free: c.free,
            price_known: true,
            ok: true,
            detail: "answered".into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
            readiness: None,
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    picker.checked.fill(false);
    for i in 0..12 {
        picker.selected = i;
        picker.toggle();
    }
    assert_eq!(picker.count(), 12);
    picker.selected = 12;
    picker.toggle();
    assert_eq!(picker.count(), 12);
    assert!(!picker.checked[12]);
    assert_eq!(
        picker.message,
        "Maximum 12 models. Untick one before ticking another."
    );
    for (width, height) in [(80, 24), (140, 42)] {
        let mut buffer =
            ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
        picker.render(buffer.area, &mut buffer);
        assert!(text(&buffer).contains(&picker.message));
    }
    picker.selected = 0;
    picker.toggle();
    picker.selected = 12;
    picker.toggle();
    assert_eq!(picker.count(), 12);
    assert!(picker.checked[12]);
    assert!(picker.message.is_empty());
}

#[test]
fn crowded_later_check_keeps_each_reason_names_and_all_available_actions() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_core::ping::PingReport;
    let reasons = [
        "not found",
        "no access",
        "provider error",
        "rate limited",
        "timed out",
        "no access; needs credits",
        "provider error; paid scan not approved",
    ];
    let mut models: Vec<_> = reasons
        .iter()
        .enumerate()
        .map(|(i, reason)| {
            let mut result = answered(&format!("m{i}"), &format!("private/slug{i}"), false, true);
            result.ok = false;
            result.detail = (*reason).into();
            result
        })
        .collect();
    let mut judge = answered("judge", "private/judge", true, true);
    models.push(answered("working", "private/working", true, true));
    models.push(judge.clone());
    for can_continue in [true, false] {
        judge.ok = can_continue;
        *models.last_mut().unwrap() = judge.clone();
        let report = PingReport {
            models: models.clone(),
            notice: None,
        };
        for mode in [
            squad_tui::fx::ThemeMode::Dark,
            squad_tui::fx::ThemeMode::Light,
            squad_tui::fx::ThemeMode::Mono,
        ] {
            let theme =
                squad_tui::theme::Theme::with_mode(squad_tui::fx::ColorTier::TrueColor, mode);
            let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
            squad_tui::startup::render_ping_failure_themed(
                &theme,
                &report,
                buffer.area,
                &mut buffer,
            );
            let frame = text(&buffer);
            for (i, reason) in reasons.iter().enumerate() {
                assert!(frame.contains(&format!("m{i}")), "{frame}");
                assert!(
                    frame.contains(
                        if squad_core::ping::FailureKind::from_detail(reason)
                            == squad_core::ping::FailureKind::Other
                        {
                            "OpenRouter gave no reason"
                        } else {
                            squad_core::ping::FailureKind::from_detail(reason).short()
                        }
                    ),
                    "{frame}"
                );
            }
            for action in [
                "> Enter/r  Retry the check",
                "m        Choose different models",
                "a        Add credits",
                "q        Quit",
            ] {
                assert!(frame.contains(action), "{action}: {frame}");
            }
            assert_eq!(
                frame.contains("Continue without the failed ones"),
                can_continue
            );
            assert!(!frame.contains("private/"), "{frame}");
        }
    }
}

#[test]
fn picker_explains_one_member_and_uses_one_payment_summary_and_fixed_columns() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_core::ping::PingReport;
    let candidates = squad_protocol::roster::picker_candidates();
    let models = candidates
        .iter()
        .map(|c| {
            let mut result = answered(&c.nick, &c.id, c.free, true);
            if !c.free {
                result.ok = false;
                result.detail = "no access; needs credits".into();
            }
            result
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    picker.checked.fill(false);
    picker.checked[0] = true;
    for mode in [
        squad_tui::fx::ThemeMode::Dark,
        squad_tui::fx::ThemeMode::Light,
        squad_tui::fx::ThemeMode::Mono,
    ] {
        let theme = squad_tui::theme::Theme::with_mode(squad_tui::fx::ColorTier::TrueColor, mode);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
        picker.render_themed(&theme, buffer.area, &mut buffer);
        let frame = text(&buffer);
        for phrase in [
            "One model can chat.",
            "Tournaments need three entrants.",
            "Debates need two speakers and a separate judge.",
            "or press Enter to continue with one.",
        ] {
            assert!(frame.contains(phrase), "{frame}");
        }
        assert!(!frame.contains("will judge debates"));
        let mut columns = Vec::new();
        for row in buffer.content.chunks(80) {
            let row = row.iter().map(|c| c.symbol()).collect::<String>();
            for c in &picker.candidates {
                if row.contains(&format!("] {}", c.nick))
                    && let Some(note) = &c.note
                    && let Some(at) = row.find(note.split_whitespace().next().unwrap())
                {
                    columns.push(row[..at].chars().count());
                }
            }
        }
        assert!(columns.len() >= 2);
        assert!(
            columns.iter().all(|c| *c == columns[0]),
            "{columns:?}: {frame}"
        );
    }
}

#[test]
fn paths_wrap_at_separators_and_unknown_codes_stay_distinct() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_core::ping::PingReport;
    let path = "~/.config/squad/a-long-directory/settings.conf";
    let wrapped = squad_tui::startup::wrap_path(path, 24);
    assert_eq!(wrapped.replace('\n', ""), path);
    assert!(wrapped.lines().all(|line| line.len() <= 24));
    assert!(
        wrapped
            .lines()
            .take(wrapped.lines().count() - 1)
            .all(|line| line.ends_with('/'))
    );
    let models = [502, 500]
        .map(|code| {
            let mut r = answered(&format!("model{code}"), "private/model", true, true);
            r.ok = false;
            r.detail = squad_core::ping::failure_detail(Some(code), "");
            r
        })
        .to_vec();
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
    squad_tui::startup::render_ping_failure(
        &PingReport {
            models,
            notice: None,
        },
        buf.area,
        &mut buf,
    );
    for code in [500, 502] {
        assert!(text(&buf).contains(&format!("OpenRouter gave no reason (code {code})")));
    }
}

#[test]
fn an_untried_paid_row_does_not_claim_that_free_requests_need_credits() {
    let mut row = answered("paid", "maker/paid", false, false);
    row.ok = false;
    row.detail = "no access; needs credits".into();
    assert_eq!(
        row.explanation(),
        "This paid model needs account credits. Add them at openrouter.ai/credits."
    );
    row.price_known = true;
    row.detail = squad_core::ping::failure_detail(Some(402), "Insufficient credits");
    assert!(!row.explanation().contains("free models"));
    row.free = true;
    assert!(row.explanation().contains("even for free models"));
    row.free = false;
    row.price_known = false;
    row.detail = squad_core::ping::failure_detail(Some(402), "Negative account balance");
    assert!(row.explanation().contains("free ones included"));
    let picker = Picker::new(
        vec![candidate("paid", "maker/paid", 0)],
        squad_core::ping::PingReport {
            models: vec![row],
            notice: None,
        },
        true,
    );
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(buf.area, &mut buf);
    let frame = text(&buf);
    assert!(
        frame.contains("None of the 1 model") && !frame.contains("None of the 0"),
        "{frame}"
    );
    assert!(frame.contains("balance is negative"), "{frame}");
}

#[test]
fn tiny_paid_prices_never_look_like_a_zero_charge() {
    let mut c = candidate("paid", "maker/paid", 0);
    c.free = false;
    let models = vec![answered("paid", "maker/paid", false, true)];
    let mut picker = Picker::new(
        vec![c],
        squad_core::ping::PingReport {
            models,
            notice: None,
        },
        false,
    );
    picker.reply_prices.insert("paid".into(), 0.00001);
    picker.toggle();
    let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    picker.render(buf.area, &mut buf);
    let frame = text(&buf);
    assert!(frame.contains("about $0.000010 per reply"), "{frame}");
    assert!(
        frame.contains("Ticked replies: about $0.000010;"),
        "{frame}"
    );
    assert_eq!(picker.reply_prices["paid"], 0.00001);
    let amounts: Vec<_> = frame
        .split('$')
        .skip(1)
        .map(|tail| {
            tail.chars()
                .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
                .collect::<String>()
        })
        .collect();
    assert!(!amounts.is_empty(), "{frame}");
    for amount in amounts {
        assert!(
            amount.chars().any(|ch| matches!(ch, '1'..='9')),
            "a paid model must never display a zero-valued money token ${amount}: {frame}"
        );
    }
}

#[test]
fn wrapped_failure_reasons_keep_every_recovery_choice_visible() {
    let reasons = [
        "bad response",
        "no access; needs credits: negative account balance",
        "OpenRouter gave no reason (code 502); retry",
        "budget/accounting refused",
        "overloaded",
        "connection failed",
    ];
    let mut models: Vec<_> = reasons
        .iter()
        .enumerate()
        .map(|(i, reason)| {
            let mut r = answered(&format!("m{i}"), "private/model", true, true);
            r.ok = false;
            r.detail = (*reason).into();
            r
        })
        .collect();
    models.extend([
        answered("working", "private/working", true, true),
        answered("judge", "private/judge", true, true),
    ]);
    for mode in [
        squad_tui::fx::ThemeMode::Dark,
        squad_tui::fx::ThemeMode::Light,
        squad_tui::fx::ThemeMode::Mono,
    ] {
        let theme = squad_tui::theme::Theme::with_mode(squad_tui::fx::ColorTier::TrueColor, mode);
        let mut buf = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
        squad_tui::startup::render_ping_failure_themed(
            &theme,
            &squad_core::ping::PingReport {
                models: models.clone(),
                notice: None,
            },
            buf.area,
            &mut buf,
        );
        let frame = text(&buf);
        for choice in [
            "> Enter/r  Retry the check",
            "m        Choose different models",
            "c        Continue without the failed ones",
            "a        Add credits",
            "q        Quit",
        ] {
            assert!(frame.contains(choice), "{choice}: {frame}");
        }
        for i in 0..reasons.len() {
            assert!(frame.contains(&format!("m{i}")), "{frame}");
        }
    }
}

#[tokio::test]
async fn readiness_repairs_extracts_expires_and_invalidates_forced_results() {
    use squad_agents::readiness::{Readiness, TTL_SECONDS};
    for (scenario, expected, calls) in [
        ("ping-all-pass", Readiness::Ready, 1),
        ("ready-shaky", Readiness::Shaky, 1),
        ("ready-repair", Readiness::Shaky, 2),
        ("ready-unusable", Readiness::NotReady, 2),
    ] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let root = tempfile::tempdir().unwrap();
        let cfg = config(&root.path().join("sessions/one"), &server);
        let first = diagnose(&cfg).await.unwrap();
        assert!(
            first
                .models
                .iter()
                .all(|r| r.contest_readiness() == expected)
        );
        assert_eq!(server.probe_requests().len(), calls * first.models.len());
        let cached = squad_core::ping::cached_readiness(&cfg);
        assert!(!cached.is_empty());
        assert!(
            cached
                .values()
                .all(|c| c.status == expected && !c.catalog_version.is_empty())
        );
        diagnose(&cfg).await.unwrap();
        assert_eq!(
            server.probe_requests().len(),
            calls * first.models.len(),
            "7-day readiness result reused"
        );
        let db = rusqlite::Connection::open(root.path().join("model-ping.db")).unwrap();
        db.execute(
            "UPDATE model_ping SET checked_at=checked_at-? WHERE provider LIKE '%ballot-1'",
            [TTL_SECONDS + 1],
        )
        .unwrap();
        assert!(squad_core::ping::cached_readiness(&cfg).is_empty());
        diagnose(&cfg).await.unwrap();
        assert_eq!(
            server.probe_requests().len(),
            2 * calls * first.models.len(),
            "expired readiness reprobed while ping remains cached"
        );
        let mut forced = cfg.clone();
        forced.ping.force = true;
        diagnose(&forced).await.unwrap();
        assert_eq!(
            server.probe_requests().len(),
            3 * calls * first.models.len()
        );
    }
}
#[tokio::test]
async fn catalog_proof_uses_four_real_contracts_and_requires_a_paid_budget() {
    let server = offline::OfflineServer::start("ping-free", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &server);
    let output = squad_cli::catalog::prove(&cfg, true, false, &[], None)
        .await
        .unwrap();
    assert!(output.contains("RFC 7396 JSON merge patch"));
    let json = output
        .split("RFC 7396 JSON merge patch for catalog.json:\n")
        .nth(1)
        .unwrap()
        .split("\nNext:")
        .next()
        .unwrap();
    let patch: serde_json::Value = serde_json::from_str(json).unwrap();
    let models = patch["models"].as_object().unwrap();
    assert!(!models.is_empty());
    for value in models.values() {
        for key in ["ballot", "attack", "ruling", "revise"] {
            assert_eq!(value["proven"][key], true);
        }
    }
    assert_eq!(server.probe_requests().len(), models.len() * 4);
    let paid = offline::OfflineServer::start("proof-cheap", 0, 0)
        .await
        .unwrap();
    let cfg = config(root.path(), &paid);
    assert!(
        squad_cli::catalog::prove(&cfg, false, true, &[], None)
            .await
            .unwrap_err()
            .contains("requires --max-usd")
    );
    assert!(paid.probe_requests().is_empty());
    let output = squad_cli::catalog::prove(&cfg, false, true, &[], Some(0.0))
        .await
        .unwrap();
    assert!(output.contains("skipped (remaining budget insufficient)"));
    assert!(paid.probe_requests().is_empty());
    let output =
        squad_cli::catalog::prove(&cfg, false, false, &["fixture/member0".into()], Some(0.1))
            .await
            .unwrap();
    assert!(output.contains("fixture/member0  true  true  true  true"));
    assert_eq!(paid.probe_requests().len(), 4);
    let db = rusqlite::Connection::open(root.path().join("squad.db")).unwrap();
    let totals: (i64, i64, i64) = db
        .query_row(
            "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        totals,
        (180, 0, 0),
        "four paid proof calls retain receipts and release every reservation"
    );
}

#[tokio::test]
async fn ordinary_startup_reuses_paid_readiness_without_introducing_paid_probes() {
    let server = offline::OfflineServer::start("ping-all-pass", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &server);
    let room = squad_core::RoomHandle::open(cfg.clone(), "main", squad_protocol::OpenMode::OneShot)
        .await
        .unwrap();
    assert!(
        server.probe_requests().is_empty(),
        "paid startup needs prior scan approval"
    );
    room.shutdown().await.unwrap();
    diagnose(&cfg).await.unwrap();
    let before = server.probe_requests().len();
    assert!(before > 0);
    let room = squad_core::RoomHandle::open(cfg.clone(), "main", squad_protocol::OpenMode::OneShot)
        .await
        .unwrap();
    assert_eq!(server.probe_requests().len(), before);
    assert!(
        room.startup_checks()
            .models
            .iter()
            .all(|r| r.contest_readiness() == squad_agents::readiness::Readiness::Ready)
    );
    room.shutdown().await.unwrap();
}

fn released_paid_roster_fixture(prove_mid: bool) -> Picker {
    use squad_protocol::roster::PickerCandidate;
    let mut candidates = vec![];
    let mut results = vec![];
    let mut prices = BTreeMap::new();
    let mut proven = std::collections::BTreeSet::new();
    // The released scan put premium models first among paid defaults.
    for (tier, combined_per_million) in [("premium", 40.), ("mid", 8.), ("cheap", 1.), ("free", 0.)]
    {
        for i in 0..3 {
            let nick = format!("{tier}{i}");
            let id = format!("fixture/{nick}");
            candidates.push(PickerCandidate {
                id: id.clone(),
                nick: nick.clone(),
                free: tier == "free",
                note: None,
                order: candidates.len() as u32,
                hidden: false,
            });
            results.push(PingResult {
                nick: nick.clone(),
                model: id.clone(),
                free: tier == "free",
                price_known: true,
                ok: true,
                detail: "offline model check passed".into(),
                response: None,
                latency_ms: 1,
                cached_age_seconds: None,
                readiness: Some(squad_core::ping::readiness::Check {
                    status: squad_core::ping::readiness::Readiness::Ready,
                    reason: "offline fixture".into(),
                    catalog_version: "fixture".into(),
                    checked_at: 0,
                }),
            });
            prices.insert(nick, combined_per_million / 2000.);
            if prove_mid || (tier == "cheap" && i < 2) {
                proven.insert(id);
            }
        }
    }
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models: results,
            notice: None,
        },
        false,
    );
    picker.reply_prices = prices;
    picker.apply_proven(proven);
    picker
}

#[test]
fn released_paid_scan_defaults_to_proven_mid_price_instead_of_premium_mix() {
    let picker = released_paid_roster_fixture(true);
    let selected: Vec<_> = picker
        .candidates
        .iter()
        .zip(&picker.checked)
        .filter_map(|(candidate, checked)| checked.then_some(candidate.nick.as_str()))
        .collect();
    assert_eq!(
        selected.len(),
        3,
        "mid-price preset needs three distinct proven members"
    );
    assert!(
        selected.iter().all(|nick| nick.starts_with("mid")),
        "paid Enter default must not silently mix premium or free seats: {selected:?}"
    );
    let help = picker.help().notice.unwrap_or_default().to_lowercase();
    assert!(
        help.contains("cheap") && help.contains("mid") && help.contains("premium"),
        "paid setup must disclose explicit price-class choices"
    );
}

#[test]
fn paid_mid_price_default_never_promotes_ready_but_unproven_models() {
    let picker = released_paid_roster_fixture(false);
    assert_eq!(
        picker.count(),
        0,
        "no proven mid-price preset: offer cheaper/free or expert selection, without substituting premium or unproven models"
    );
}

#[test]
fn paid_partial_chat_keeps_its_only_proven_model_without_selecting_unproven_rows() {
    let mut picker = released_paid_roster_fixture(false);
    for result in &mut picker.results {
        if result.model != "fixture/cheap0" {
            result.ok = false;
        }
    }
    picker.apply_proven(["fixture/cheap0".to_owned()].into());
    let selected = picker
        .results
        .iter()
        .zip(&picker.checked)
        .filter_map(|(result, checked)| checked.then_some(result.model.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(selected, ["fixture/cheap0"]);
}

#[test]
fn paid_price_presets_discover_catalog_proven_models_beyond_premium_defaults() {
    let catalog = squad_agents::catalog::LoadedCatalog {
        proven: [
            "fixture/proven-mid-a",
            "fixture/proven-mid-b",
            "fixture/proven-mid-c",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        candidates: vec![],
        status: squad_agents::catalog::Status::Disabled { count: 0 },
    };
    let candidates = squad_cli::catalog::picker_candidates(&catalog);
    for id in &catalog.proven {
        assert_eq!(
            candidates
                .iter()
                .filter(|candidate| &candidate.id == id)
                .count(),
            1,
            "paid proof-qualified model must be offered exactly once: {id}"
        );
    }
}

#[test]
fn packaged_paid_proof_prices_supply_a_real_three_member_mid_preset() {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog.json")).unwrap();
    let models: serde_json::Value = serde_json::from_str(include_str!(
        "../../squad-agents/src/catalog/builtin-models.json"
    ))
    .unwrap();
    let mut candidates = vec![];
    let mut results = vec![];
    let mut prices = BTreeMap::new();
    let mut proof = std::collections::BTreeSet::new();
    for model in models["data"].as_array().unwrap() {
        let id = model["id"].as_str().unwrap();
        if !["ballot", "attack", "ruling", "revise"]
            .iter()
            .all(|role| catalog["models"][id]["proven"][role] == true)
        {
            continue;
        }
        let supported: Vec<String> =
            serde_json::from_value(model["supported_parameters"].clone()).unwrap();
        let price =
            squad_store::accounting::CatalogPrices::for_model(id, &model["pricing"], &supported)
                .unwrap()
                .cost(500, 500);
        if price == 0. {
            continue;
        }
        let nick = format!("paid{}", candidates.len());
        candidates.push(squad_protocol::roster::PickerCandidate {
            id: id.into(),
            nick: nick.clone(),
            free: false,
            note: None,
            order: candidates.len() as u32,
            hidden: false,
        });
        results.push(PingResult {
            nick: nick.clone(),
            model: id.into(),
            free: false,
            price_known: true,
            ok: true,
            detail: "offline current check".into(),
            response: None,
            latency_ms: 1,
            cached_age_seconds: None,
            readiness: Some(squad_core::ping::readiness::Check {
                status: squad_core::ping::readiness::Readiness::Ready,
                reason: "synthetic transport; proof comes from packaged catalog".into(),
                catalog_version: "fixture".into(),
                checked_at: 0,
            }),
        });
        prices.insert(nick, price);
        proof.insert(id.to_owned());
    }
    assert!(
        proof.len() >= 5,
        "fixture must retain the real five-model qualified paid pool"
    );
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models: results,
            notice: None,
        },
        false,
    );
    picker.reply_prices = prices;
    picker.apply_proven(proof.clone());
    let selected: Vec<_> = picker
        .results
        .iter()
        .zip(&picker.checked)
        .filter_map(|(result, checked)| checked.then_some(result.model.as_str()))
        .collect();
    assert_eq!(
        selected.len(),
        3,
        "real packaged prices must produce a usable Mid preset, not a synthetic-only band"
    );
    assert!(selected.iter().all(|model| proof.contains(*model)));
    assert!(
        selected.contains(&"anthropic/claude-haiku-5.5")
            && selected.contains(&"openai/gpt-6.1-sol"),
        "the actual centered roster should include the middle-priced proven bindings: {selected:?}"
    );
}

#[test]
fn relative_paid_mid_preset_excludes_ready_unproven_rows_and_discloses_overlap() {
    let mut picker = released_paid_roster_fixture(true);
    let proven = picker
        .proven
        .iter()
        .filter(|model| !model.contains("/mid"))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    picker.apply_proven(proven.clone());
    assert_eq!(picker.count(), 3);
    assert!(
        picker
            .results
            .iter()
            .zip(&picker.checked)
            .all(|(result, checked)| !*checked || proven.contains(&result.model))
    );
    assert!(picker.help().notice.unwrap_or_default().contains("overlap"));
}
