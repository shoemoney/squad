use super::*;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake;
use fake::*;
use squad_agents::{
    openrouter::*,
    registry::{Registry, TaskKind},
    resolver::*,
};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;
use wiremock::ResponseTemplate;

fn catalog() -> serde_json::Value {
    let mut data = fake::catalog();
    for id in ["~fixture/member-latest", "~fixture/judge-latest"] {
        let mut alias = data["data"][0].clone();
        alias["id"] = serde_json::json!(id);
        data["data"].as_array_mut().unwrap().push(alias);
    }
    data
}
fn config(dir: &std::path::Path, provider: &str) -> SquadConfig {
    SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: None,
            working_dir: dir.into(),
            config_dir: Some(dir.join("config")),
            default_data_dir: dir.join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fake-key".into()),
            ("OPENROUTER_BASE_URL".into(), provider.into()),
            ("SQUAD_MODEL_A".into(), "~fixture/member-latest".into()),
            ("SQUAD_JUDGE_MODEL".into(), "~fixture/judge-latest".into()),
        ]),
    )
    .unwrap()
}

#[tokio::test]
async fn durable_aliases_survive_reopen_without_renewing_ttl_and_expire_exactly() {
    let fake = FakeOpenRouter::start().await;
    fake.catalog(catalog()).await;
    fake.completions(vec![alias_probe(MODEL); 4]).await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path(), &fake.base_url());
    let client = OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap();
    let path = dir.path().join("cache.db");
    {
        let mut persistence =
            ResolutionPersistence::new(Store::open(&path).unwrap(), 1_000_000).unwrap();
        let first = resolve_persisted(&client, &cfg, 100, &mut persistence)
            .await
            .unwrap();
        assert_eq!(first.members[0].probes.len(), 1);
        assert_eq!(first.judge.probes.len(), 1);
    }
    // New SQLite connection and adapter, like a second process startup.
    let mut persistence =
        ResolutionPersistence::new(Store::open(&path).unwrap(), 1_000_000).unwrap();
    let second = resolve_persisted(&client, &cfg, 100 + 86399, &mut persistence)
        .await
        .unwrap();
    assert!(second.members[0].probes.is_empty());
    assert!(second.judge.probes.is_empty());
    assert_eq!(fake.captured_bodies().await.len(), 2);
    assert_eq!(
        persistence
            .cached_alias(&cfg.openrouter_base_url, &cfg.judge.model)
            .unwrap()
            .unwrap()
            .resolved_at,
        100
    );
    let expired = resolve_persisted(&client, &cfg, 100 + 86400, &mut persistence)
        .await
        .unwrap();
    assert_eq!(expired.members[0].probes.len(), 1);
    assert_eq!(expired.judge.probes.len(), 1);
    assert_eq!(fake.captured_bodies().await.len(), 4);
    let attempts = persistence
        .store
        .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?))
        .unwrap();
    assert_eq!(attempts, 4);
}

#[tokio::test]
async fn configured_ttl_zero_refreshes_and_provider_endpoints_are_isolated() {
    let fake = FakeOpenRouter::start().await;
    fake.catalog(catalog()).await;
    fake.completions(vec![alias_probe(MODEL); 8]).await;
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = config(dir.path(), &fake.base_url());
    let client = OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap();
    let mut persistence =
        ResolutionPersistence::new(Store::open(dir.path().join("cache.db")).unwrap(), 1_000_000)
            .unwrap();
    resolve_persisted(&client, &cfg, 100, &mut persistence)
        .await
        .unwrap();
    cfg.alias_cache_ttl_seconds = 0;
    resolve_persisted(&client, &cfg, 101, &mut persistence)
        .await
        .unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 4);
    cfg.alias_cache_ttl_seconds = 10;
    resolve_persisted(&client, &cfg, 110, &mut persistence)
        .await
        .unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 4);
    resolve_persisted(&client, &cfg, 111, &mut persistence)
        .await
        .unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 6);
    cfg.openrouter_base_url.push_str("other-provider/");
    resolve_persisted(&client, &cfg, 112, &mut persistence)
        .await
        .unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 8);
}

#[tokio::test]
async fn missing_cached_paid_slug_refuses_probe_and_preserves_frozen_work() {
    for failure in [
        ResponseTemplate::new(404),
        provider_error(404),
        ResponseTemplate::new(400).set_body_json(
            serde_json::json!({"error":{"message":"model fixture/model not found"}}),
        ),
    ] {
        let fake = FakeOpenRouter::start().await;
        let mut data = catalog();
        let mut replacement = data["data"][0].clone();
        replacement["id"] = serde_json::json!("fixture/replacement");
        data["data"].as_array_mut().unwrap().push(replacement);
        fake.catalog(data).await;
        fake.completions(vec![alias_probe(MODEL), failure.clone(), failure])
            .await;
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = config(dir.path(), &fake.base_url());
        cfg.judge.model = MODEL.into();
        let store = Store::open(dir.path().join("cache.db")).unwrap();
        let mut persistence = ResolutionPersistence::new(store.clone(), 1_000_000).unwrap();
        let client = OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap();
        let initial = resolve_persisted(&client, &cfg, 100, &mut persistence)
            .await
            .unwrap();
        let request = Registry::new(&cfg)
            .unwrap()
            .request(
                Some(&cfg.agents[0]),
                initial.members[0].model.as_ref().unwrap(),
                TaskKind::Reply,
            )
            .unwrap();
        let client = client.with_model_recovery(Arc::new(AliasRecovery {
            store: store.clone(),
            config: cfg.clone(),
            max: 1_000_000,
            refreshed: tokio::sync::Mutex::new(Default::default()),
        }));
        for _ in 0..2 {
            let mut stream = client.stream(request.clone(), CancellationToken::new());
            let mut failed = false;
            while let Some(event) = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
                failed |= matches!(event, StreamEvent::AttemptFailed { .. });
            }
            assert!(failed);
        }
        let retained = persistence
            .cached_alias(&cfg.openrouter_base_url, &cfg.agents[0].model)
            .unwrap()
            .unwrap();
        assert_eq!(retained.model.id, MODEL);
        assert_eq!(retained.resolved_at, 100);
        let bodies = fake.captured_bodies().await;
        assert_eq!(bodies.len(), 3);
        assert_eq!(bodies[1]["model"], MODEL);
        assert_eq!(bodies[2]["model"], MODEL);
        assert_eq!(request.model, MODEL);
    }
}

#[test]
fn ttl_uses_normal_configuration_loader_and_rejects_invalid_values() {
    let dir = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: None,
        working_dir: dir.path().into(),
        config_dir: Some(dir.path().join("config")),
        default_data_dir: dir.path().join("data"),
    };
    for (value, expected) in [
        ("0", Some(0)),
        ("60", Some(60)),
        ("-1", None),
        ("invalid", None),
    ] {
        let result = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture".into()),
                ("SQUAD_ALIAS_CACHE_TTL_SECONDS".into(), value.into()),
            ]),
        );
        if let Some(expected) = expected {
            assert_eq!(result.unwrap().alias_cache_ttl_seconds, expected);
        } else {
            assert_eq!(result.unwrap_err(), config::ConfigError::AliasCacheTtl);
        }
    }
}

#[tokio::test]
async fn concurrent_member_and_judge_share_a_successful_alias_probe() {
    let fake = FakeOpenRouter::start().await;
    fake.catalog(catalog()).await;
    fake.completions(vec![alias_probe(MODEL)]).await;
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = config(dir.path(), &fake.base_url());
    cfg.judge.model = cfg.agents[0].model.clone();
    let mut persistence =
        ResolutionPersistence::new(Store::open(dir.path().join("cache.db")).unwrap(), 1_000_000)
            .unwrap();
    let client = OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap();
    let result = resolve_persisted(&client, &cfg, 100, &mut persistence)
        .await
        .unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 1);
    assert_eq!(result.members[0].model, result.judge.model);
    assert_eq!(result.members[0].probes.len(), 1);
    assert!(result.judge.probes.is_empty());
    let (attempts, cost) = persistence
        .store
        .call(|db| {
            Ok((
                db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                db.query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| {
                    r.get::<_, i64>(0)
                })?,
            ))
        })
        .unwrap();
    assert_eq!((attempts, cost), (1, 45));
}

fn totals(store: &Store) -> (i64, i64, i64) {
    store.call(|db| Ok(db.query_row("SELECT COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0),COALESCE(SUM(spent_micros),0) FROM spend_daily", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?)).unwrap()
}

#[test]
fn paid_probe_without_receipt_settles_conservatively() {
    for error in [
        Some("Deadline"),
        Some("HTTP 503"),
        Some("transport error"),
        None,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("probe.db")).unwrap();
        let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
        ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
        assert_eq!(totals(&store), (10_000, 1, 0));
        ledger
            .after_probe(
                "ping:a",
                "paid/model",
                1,
                &ProbeAttempt {
                    max_tokens: 16,
                    generation_id: None,
                    response_model: None,
                    usage: None,
                    error: error.map(str::to_owned),
                },
            )
            .unwrap();
        assert_eq!(totals(&store), (0, 0, 10_000), "{error:?}");
        ledger
            .after_probe(
                "ping:a",
                "paid/model",
                1,
                &ProbeAttempt {
                    max_tokens: 16,
                    generation_id: None,
                    response_model: None,
                    usage: None,
                    error: error.map(str::to_owned),
                },
            )
            .unwrap();
        drop(ledger);
        assert_eq!(totals(&store), (0, 0, 10_000));
    }
}

#[test]
fn dropped_probe_settles_hold() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("probe.db")).unwrap();
    let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    assert_eq!(totals(&store), (10_000, 1, 0));
    drop(ledger);
    assert_eq!(totals(&store), (0, 0, 10_000));
}

#[test]
fn killed_scan_orphan_is_settled_on_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("probe.db");
    let store = Store::open(&path).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "resolution::tests::orphan_scan_child",
            "--nocapture",
        ])
        .env("SQUAD_TEST_ORPHAN_PATH", &path)
        .env(
            "SQUAD_TEST_ORPHAN_ENDPOINT",
            format!("http://{}/api/v1/", listener.local_addr().unwrap()),
        )
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while totals(&store) != (10_000, 1, 0) {
        if std::time::Instant::now() > deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("child did not reserve");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mut received = loop {
        if let Ok((stream, _)) = listener.accept() {
            break stream;
        }
        if std::time::Instant::now() > deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("scan did not send");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    // Darwin inherits O_NONBLOCK from the listener on accepted sockets. The
    // request may not have arrived yet under concurrent fixtures, so explicitly
    // restore blocking reads before applying the existing bounded read timeout.
    received.set_nonblocking(false).unwrap();
    received
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .unwrap();
    let mut request = [0u8; 4096];
    assert!(std::io::Read::read(&mut received, &mut request).unwrap() > 0);
    child.kill().unwrap();
    child.wait().unwrap();
    drop(received);
    store
        .call(|db| {
            db.execute("UPDATE attempts SET started_at='2000-01-01T00:00:00Z'", [])?;
            Ok(())
        })
        .unwrap();
    let reopened = Store::open(&path).unwrap();
    let _ledger = ResolutionPersistence::new(reopened.clone(), 10_000).unwrap();
    assert_eq!(totals(&reopened), (0, 0, 10_000));
    let _again = ResolutionPersistence::new(reopened.clone(), 10_000).unwrap();
    assert_eq!(totals(&reopened), (0, 0, 10_000));
}

#[tokio::test]
async fn probe_receipt_recovery_releases_once_and_preserves_unknown_hold() {
    let fake = FakeOpenRouter::start().await;
    fake.generation("gen-probe", serde_json::json!({"total_cost":0.002}))
        .await;
    let client = OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("probe.db")).unwrap();
    let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    ledger
        .after_probe(
            "ping:a",
            "paid/model",
            1,
            &ProbeAttempt {
                max_tokens: 16,
                generation_id: Some("gen-probe".into()),
                response_model: None,
                usage: None,
                error: None,
            },
        )
        .unwrap();
    drop(ledger);
    assert_eq!(totals(&store), (10_000, 1, 0));
    for _ in 0..2 {
        reconcile_probes(&store, &client).await.unwrap();
        assert_eq!(totals(&store), (0, 0, 2_000));
    }
}

#[test]
fn orphan_scan_child() {
    let Some(path) = std::env::var_os("SQUAD_TEST_ORPHAN_PATH") else {
        return;
    };
    let store = Store::open(path).unwrap();
    let mut ledger = ResolutionPersistence::new(store, 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    let endpoint = std::env::var("SQUAD_TEST_ORPHAN_ENDPOINT").unwrap();
    let client = OpenRouterClient::new(&endpoint, "synthetic")
        .unwrap()
        .with_price_limits(BTreeMap::from([(
            "paid/model".into(),
            serde_json::json!({"prompt":1,"completion":1,"request":0}),
        )]));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let _ =
        runtime.block_on(client.ping("paid/model", 16, None, std::time::Duration::from_secs(60)));
    panic!("parent should kill the in-flight scan");
}

#[tokio::test]
async fn refused_connection_is_proven_unsent_and_releases_hold() {
    // Reserve the port without listening. Dropping a listener before the probe
    // lets a parallel fixture reuse its port and answer the request instead.
    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    // Darwin can leave a connection to a bound, non-listening port pending.
    // Port zero is never assigned to a listener and fails before any request
    // bytes can be sent, without a released-port race with parallel fixtures.
    let address = if cfg!(target_os = "macos") {
        "127.0.0.1:0".parse().unwrap()
    } else {
        socket.local_addr().unwrap()
    };
    let client = OpenRouterClient::new(&format!("http://{address}/api/v1/"), "fixture")
        .unwrap()
        .with_price_limits(BTreeMap::from([(
            "paid/model".into(),
            serde_json::json!({"prompt":1,"completion":1,"request":0}),
        )]));
    let response = client
        .ping("paid/model", 16, None, std::time::Duration::from_secs(1))
        .await;
    assert_eq!(response, Err(TransportError::RequestNotSent));
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("probe.db")).unwrap();
    let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    assert_eq!(totals(&store), (10_000, 1, 0));
    ledger
        .after_probe(
            "ping:a",
            "paid/model",
            1,
            &ProbeAttempt::capture(16, &response),
        )
        .unwrap();
    assert_eq!(totals(&store), (0, 0, 0));
}

#[tokio::test]
async fn cancelling_before_scan_is_polled_creates_no_paid_hold() {
    let fake = FakeOpenRouter::start().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path(), &fake.base_url());
    let pending = crate::ping::diagnose(&cfg);
    drop(pending);
    assert!(!cfg.data_dir.join("squad.db").exists());
    assert!(fake.captured_bodies().await.is_empty());
}

#[test]
fn successful_probe_without_cost_or_id_closes_reservation() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("probe.db")).unwrap();
    let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    assert_eq!(totals(&store), (10_000, 1, 0));
    ledger
        .after_probe(
            "ping:a",
            "paid/model",
            1,
            &ProbeAttempt {
                max_tokens: 16,
                generation_id: None,
                response_model: None,
                usage: None,
                error: None,
            },
        )
        .unwrap();
    assert_eq!(totals(&store), (0, 0, 10_000));
}

#[test]
fn corrupted_catalog_timestamps_do_not_wrap_into_valid_dates() {
    assert_eq!(catalog_timestamp(0).unwrap(), "1970-01-01T00:00:00+00:00");
    for seconds in [i64::MAX as u64, i64::MAX as u64 + 1, u64::MAX] {
        assert!(catalog_timestamp(seconds).is_err());
    }
}

#[tokio::test]
async fn quick_reopen_rechecks_probe_orphan_after_grace_without_another_open() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("probe.db");
    let store = Store::open(&path).unwrap();
    let mut original = ResolutionPersistence::new(store.clone(), 1_000_000).unwrap();
    original
        .before_probe("alice", "fixture/model", 1, 16)
        .unwrap();
    assert_eq!(totals(&store), (10_000, 1, 0));
    // Simulate losing the process's ownership map; its destructor must not settle
    // the call. The existing killed-child regression covers actual process death.
    original.probes.clear();
    drop(original);
    store
        .call(|db| {
            db.execute(
                "UPDATE attempts SET started_at=?",
                [(chrono::Utc::now() - chrono::Duration::seconds(60)).to_rfc3339()],
            )?;
            Ok(())
        })
        .unwrap();
    drop(store);
    let reopened = Store::open(&path).unwrap();
    let _quick_open = ResolutionPersistence::new(reopened.clone(), 1_000_000).unwrap();
    assert_eq!(
        totals(&reopened),
        (10_000, 1, 0),
        "the live-scan grace must be retained"
    );
    // Advance only the persisted fixture age, never the host clock or real sleep.
    reopened
        .call(|db| {
            db.execute(
                "UPDATE attempts SET started_at=?",
                [(chrono::Utc::now() - chrono::Duration::seconds(121)).to_rfc3339()],
            )?;
            Ok(())
        })
        .unwrap();
    let fake = FakeOpenRouter::start().await;
    let client = OpenRouterClient::new(&fake.base_url(), "fixture-key").unwrap();
    reconcile_probes(&reopened, &client).await.unwrap();
    assert_eq!(
        totals(&reopened),
        (0, 0, 10_000),
        "normal receipt recovery must revisit an orphan missed by the quick open"
    );
    reconcile_probes(&reopened, &client).await.unwrap();
    assert_eq!(
        totals(&reopened),
        (0, 0, 10_000),
        "settlement must be idempotent"
    );
    assert!(
        fake.server.received_requests().await.unwrap().is_empty(),
        "a missing ID must not trigger a provider query"
    );
}

#[test]
fn probe_estimates_remain_distinct_from_receipts_in_every_terminal_path() {
    for terminal in ["normal", "drop", "orphan"] {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("probe.db")).unwrap();
        let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
        ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
        match terminal {
            "normal" => ledger
                .after_probe(
                    "ping:a",
                    "paid/model",
                    1,
                    &ProbeAttempt {
                        max_tokens: 16,
                        generation_id: None,
                        response_model: None,
                        usage: None,
                        error: None,
                    },
                )
                .unwrap(),
            "orphan" => {
                ledger.probes.clear();
                store
                    .call(|db| {
                        db.execute("UPDATE attempts SET started_at='2000-01-01T00:00:00Z'", [])?;
                        Ok(())
                    })
                    .unwrap();
                settle_orphaned_probes(&store).unwrap();
            }
            _ => {}
        }
        drop(ledger);
        assert_eq!(totals(&store), (0, 0, 10_000), "{terminal}");
        let (reported,settled,estimate):(Option<i64>,Option<i64>,Option<f64>)=store.call(|db| Ok(db.query_row("SELECT reported_cost_micros,settled_cost_micros,estimated_cost_usd FROM attempts",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?)).unwrap();
        assert_eq!(
            (reported, settled, estimate),
            (None, Some(10_000), Some(0.01)),
            "{terminal}: an estimate is not a receipt"
        );
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(
            store
                .call(move |db| squad_store::accounting::budget(db, &day, 10_000))
                .unwrap()
                .estimated_usd,
            0.01
        );
        let events = store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        assert_eq!(events.iter().filter(|event| matches!(&event.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()==billing::ESTIMATE_NOTICE_CODE)).count(),1,"{terminal}: one durable estimate explanation");
    }
}

#[tokio::test]
async fn probe_estimate_accepts_direct_and_id_only_then_cost_only_receipts_once() {
    for id_only in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("probe.db")).unwrap();
        let mut original = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
        original
            .before_probe("ping:a", "paid/model", 1, 16)
            .unwrap();
        let id = original.probes["ping:a"];
        original.probes.clear();
        drop(original);
        store
            .call(|db| {
                db.execute("UPDATE attempts SET started_at='2000-01-01T00:00:00Z'", [])?;
                Ok(())
            })
            .unwrap();
        let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
        ledger.probes.insert("ping:a".into(), id);
        assert_eq!(totals(&store), (0, 0, 10_000));
        if id_only {
            ledger
                .after_probe(
                    "ping:a",
                    "paid/model",
                    1,
                    &ProbeAttempt {
                        max_tokens: 16,
                        generation_id: Some("gen-late-probe".into()),
                        response_model: None,
                        usage: None,
                        error: None,
                    },
                )
                .unwrap();
            let unresolved: bool = store
                .call(|db| Ok(db.query_row("SELECT unresolved FROM attempts", [], |r| r.get(0))?))
                .unwrap();
            assert!(
                !unresolved,
                "an ID-only update cannot reopen settled unknown bookkeeping"
            );
            assert_eq!(totals(&store), (0, 0, 10_000));
            let fake = FakeOpenRouter::start().await;
            fake.generation("gen-late-probe", serde_json::json!({"total_cost":0.002}))
                .await;
            let client = OpenRouterClient::new(&fake.base_url(), "fixture-key").unwrap();
            reconcile_probes(&store, &client).await.unwrap();
        }
        for _ in 0..2 {
            ledger
                .after_probe(
                    "ping:a",
                    "paid/model",
                    1,
                    &ProbeAttempt {
                        max_tokens: 16,
                        generation_id: Some("gen-late-probe".into()),
                        response_model: None,
                        usage: Some(squad_agents::openrouter::Usage {
                            cost: Some(0.002),
                            ..Default::default()
                        }),
                        error: None,
                    },
                )
                .unwrap();
            assert_eq!(
                totals(&store),
                (0, 0, 2_000),
                "actual replaces the estimate exactly once, id_only={id_only}"
            );
        }
        let evidence: (Option<i64>, bool) = store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT reported_cost_micros,usage_json IS NULL FROM attempts",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?)
            })
            .unwrap();
        assert_eq!(
            evidence,
            (Some(2_000), true),
            "cost-only lookup must not invent zero counters"
        );
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(
            store
                .call(move |db| squad_store::accounting::budget(db, &day, 10_000))
                .unwrap()
                .estimated_usd,
            0.0
        );
        let events = store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        assert_eq!(events.iter().filter(|event| matches!(&event.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()==billing::COST_CORRECTION_NOTICE_CODE)).count(),1,"one correction explanation despite repeated actual receipts");
    }
}

#[tokio::test]
async fn known_id_probe_without_receipt_finalizes_after_grace_and_recovers_actual() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("probe.db")).unwrap();
    let mut ledger = ResolutionPersistence::new(store.clone(), 10_000).unwrap();
    ledger.before_probe("ping:a", "paid/model", 1, 16).unwrap();
    let pending = ProbeAttempt {
        max_tokens: 16,
        generation_id: Some("gen-unavailable".into()),
        response_model: None,
        usage: None,
        error: None,
    };
    ledger
        .after_probe("ping:a", "paid/model", 1, &pending)
        .unwrap();
    let fake = FakeOpenRouter::start().await;
    fake.generation("gen-unavailable", serde_json::json!({"total_cost":null}))
        .await;
    let client = OpenRouterClient::new(&fake.base_url(), "fixture-key").unwrap();
    store
        .call(|db| {
            db.execute(
                "UPDATE attempts SET started_at=?,ended_at=?",
                params![
                    (chrono::Utc::now() - chrono::Duration::seconds(240)).to_rfc3339(),
                    (chrono::Utc::now() - chrono::Duration::seconds(240)).to_rfc3339()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    reconcile_probes(&store, &client).await.unwrap();
    assert_eq!(
        totals(&store),
        (10_000, 1, 0),
        "five-minute receipt grace remains intact"
    );
    store
        .call(|db| {
            db.execute(
                "UPDATE attempts SET started_at=?1,ended_at=?1",
                [(chrono::Utc::now() - chrono::Duration::seconds(301)).to_rfc3339()],
            )?;
            Ok(())
        })
        .unwrap();
    reconcile_probes(&store, &client).await.unwrap();
    assert_eq!(
        totals(&store),
        (0, 0, 10_000),
        "a permanently unavailable known-ID receipt cannot strand a probe hold"
    );
    ledger
        .after_probe("ping:a", "paid/model", 1, &pending)
        .unwrap();
    assert_eq!(
        totals(&store),
        (0, 0, 10_000),
        "late ID-only updates leave settled unknown count at zero"
    );
    fake.server.reset().await;
    fake.generation("gen-unavailable", serde_json::json!({"total_cost":0.002}))
        .await;
    reconcile_probes(&store, &client).await.unwrap();
    reconcile_probes(&store, &client).await.unwrap();
    assert_eq!(totals(&store), (0, 0, 2_000));
    assert_eq!(
        fake.server.received_requests().await.unwrap().len(),
        1,
        "the actual receipt resolves lookup once"
    );
}

#[tokio::test]
async fn automatic_alias_repair_without_a_price_bound_forms_no_request() {
    let fake = FakeOpenRouter::start().await;
    fake.catalog(catalog()).await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .respond_with(alias_probe(MODEL))
        .expect(0)
        .mount(&fake.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &fake.base_url());
    let store = Store::open(root.path().join("repair.db")).unwrap();
    let mut persistence = ResolutionPersistence::new(store.clone(), 1_000_000).unwrap();
    let model = normalize_catalog(catalog()).unwrap().remove(MODEL).unwrap();
    persistence
        .save_alias(
            &cfg.openrouter_base_url,
            &cfg.agents[0].model,
            &AliasCacheEntry {
                model,
                resolved_at: 0,
            },
        )
        .unwrap();
    let recovery = AliasRecovery {
        store: store.clone(),
        config: cfg.clone(),
        max: 1_000_000,
        refreshed: Default::default(),
    };
    recovery
        .recover(
            OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap(),
            MODEL.into(),
        )
        .await;
    assert!(fake.captured_bodies().await.is_empty());
    assert!(
        persistence
            .cached_alias(&cfg.openrouter_base_url, &cfg.agents[0].model)
            .unwrap()
            .is_some()
    );
    let runs = store
        .call(|db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM admission_runs WHERE ceiling_micros=0",
                [],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(
        runs, 1,
        "the refusal must reach native admission, not fail fixture normalization"
    );
}

#[tokio::test]
async fn priced_free_alias_repair_uses_one_native_start_and_matching_receipt() {
    let fake = FakeOpenRouter::start().await;
    let mut raw = fake::catalog();
    let old = normalize_catalog(raw.clone())
        .unwrap()
        .remove(MODEL)
        .unwrap();
    for id in ["~fixture/member-latest", "fixture/repaired-free"] {
        let mut row = raw["data"][0].clone();
        row["id"] = serde_json::json!(id);
        row["pricing"] = serde_json::json!({"prompt":"0","completion":"0"});
        raw["data"].as_array_mut().unwrap().push(row);
    }
    fake.catalog(raw).await;
    fake.completions(vec![ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"gen-free-repair","model":"fixture/repaired-free","usage":{"cost":0},"choices":[{"message":{"content":"OK"}}]}))]).await;
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path(), &fake.base_url());
    let store = Store::open(root.path().join("repair.db")).unwrap();
    let mut persistence = ResolutionPersistence::new(store.clone(), 1_000_000).unwrap();
    persistence
        .save_alias(
            &cfg.openrouter_base_url,
            &cfg.agents[0].model,
            &AliasCacheEntry {
                model: old,
                resolved_at: 0,
            },
        )
        .unwrap();
    let recovery = AliasRecovery {
        store: store.clone(),
        config: cfg.clone(),
        max: 1_000_000,
        refreshed: Default::default(),
    };
    for _ in 0..2 {
        recovery
            .recover(
                OpenRouterClient::new(&fake.base_url(), "fixture-key").unwrap(),
                MODEL.into(),
            )
            .await;
    }
    assert_eq!(fake.captured_bodies().await.len(), 1);
    assert_eq!(
        persistence
            .cached_alias(&cfg.openrouter_base_url, &cfg.agents[0].model)
            .unwrap()
            .unwrap()
            .model
            .id,
        "fixture/repaired-free"
    );
    let state=store.call(|db|Ok(db.query_row("SELECT COUNT(*),SUM(settled_cost_micros) FROM admission_starts WHERE state='settled' AND provider_request_id='gen-free-repair'",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?)))?)).unwrap();
    assert_eq!(state, (1, 0));
}
