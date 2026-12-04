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
async fn missing_cached_slug_repairs_once_and_preserves_frozen_work() {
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
        fake.completions(vec![
            alias_probe(MODEL),
            failure.clone(),
            alias_probe("fixture/replacement"),
            failure,
        ])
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
        let next = resolve_persisted(
            &client,
            &cfg,
            chrono::Utc::now().timestamp() as u64,
            &mut persistence,
        )
        .await
        .unwrap();
        assert_eq!(
            next.members[0].model.as_ref().unwrap().id,
            "fixture/replacement"
        );
        assert!(next.members[0].probes.is_empty());
        let bodies = fake.captured_bodies().await;
        assert_eq!(bodies.len(), 4);
        assert_eq!(bodies[1]["model"], MODEL);
        assert_eq!(bodies[2]["model"], "~fixture/member-latest");
        assert_eq!(bodies[3]["model"], MODEL);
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
