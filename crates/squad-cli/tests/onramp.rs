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
        said.starts_with(
            "Could not read descriptions. Using included ones. Model list is current."
        ) && said.contains("Recommended:")
            && said.contains("no new provider charge"),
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
fn forced_exit_cleanup_works_while_startup_allocation_is_alive() {
    let root = tempfile::tempdir().unwrap();
    let session = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let allocation = squad_cli::sessions::StartupAllocation::new(root.path(), &session);
    allocation.exit_cleanup()();
    assert!(!session.data_dir.exists());
    assert!(squad_cli::sessions::list(root.path()).unwrap().is_empty());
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
