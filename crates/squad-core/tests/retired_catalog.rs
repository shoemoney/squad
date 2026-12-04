#[path = "room_support.rs"]
mod support;
#[tokio::test]
async fn setup_snapshot_cannot_ping_a_retired_saved_judge_or_member() {
    use squad_agents::resolver::{
        CatalogSnapshot, PinnedModel, ResolutionSnapshot, normalize_catalog,
    };
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    for (judge_only, ping_enabled) in [(false, true), (true, true), (false, false), (true, false)] {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"choices":[{"message":{"content":"ping"}}]})),
            )
            .expect(0)
            .mount(&server)
            .await;
        let mut cfg = support::config(root.path());
        cfg.ping.enabled = ping_enabled;
        cfg.openrouter_base_url = format!("{}/", server.uri());
        let models = normalize_catalog(serde_json::json!({"data":[{"id":"openrouter/free","context_length":1024,"pricing":{"prompt":"0","completion":"0"}}]})).unwrap();
        let seat = |nick: &str| PinnedModel {
            nick: nick.into(),
            configured: "openrouter/free".into(),
            model: models.get("openrouter/free").cloned(),
            free: true,
            error: None,
            probes: vec![],
        };
        let snapshot = ResolutionSnapshot {
            catalog: CatalogSnapshot {
                fetched_at: 1,
                models: models.clone(),
            },
            cached: false,
            members: if judge_only {
                vec![]
            } else {
                vec![seat("saved")]
            },
            judge: if judge_only {
                seat("judge")
            } else {
                PinnedModel {
                    configured: "test/judge".into(),
                    model: None,
                    ..seat("judge")
                }
            },
            diagnostics: vec![],
        };
        let result =
            squad_core::ping::diagnose_snapshot_with_progress(&cfg, &snapshot, &|_| {}).await;
        assert!(result.is_err(), "a retired setup snapshot was admitted");
        assert!(server.received_requests().await.unwrap().is_empty());
        assert!(result.unwrap_err().message.contains("MODEL_RETIRED"));
    }
}
use squad_core::room::RoomHandle;
use squad_protocol::{ErrorCode, OpenMode};
use support::*;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

async fn retired_route(ping: bool, resumed: bool) {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[
            {"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}},
            {"id":"test/model","context_length":1000000,"pricing":{"prompt":"0.000001","completion":"0.000002"}}
        ]}))).mount(&server).await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let mut saved = config(root.path());
    saved.agents[0].model = "openrouter/free".into();
    saved.ping.enabled = ping;
    // Resume restores the same saved selection before core opens the room.
    let restored = if resumed { saved.clone() } else { saved };
    let error = match RoomHandle::open_with_launcher(
        restored,
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await
    {
        Ok(_) => panic!("retired selection silently admitted"),
        Err(error) => error,
    };
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method != "POST")
    );
    assert_eq!(error.code, ErrorCode::MODEL_UNAVAILABLE);
    for expected in [
        "MODEL_RETIRED",
        "retired from the built-in list",
        "no provider endpoints",
        "Pick a replacement (recommended",
        "Keep using it for this run",
        "Cancel",
    ] {
        assert!(
            error.message.contains(expected),
            "missing {expected}: {}",
            error.message
        );
    }
}

#[tokio::test]
async fn saved_setting_retirement_is_disclosed_before_checks() {
    retired_route(true, false).await;
}
#[tokio::test]
async fn resumed_selection_retirement_is_disclosed() {
    retired_route(true, true).await;
}
#[tokio::test]
async fn skipped_health_checks_cannot_bypass_retirement() {
    retired_route(false, false).await;
}

async fn retired_alias(cached: bool) {
    use squad_agents::resolver;
    use wiremock::matchers::body_partial_json;
    const ALIAS: &str = "~fixture/retired-route";
    const RETIRED: &str = "openrouter/free";
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let entries = [ALIAS, RETIRED, "test/model"].map(|id| {
        serde_json::json!({"id":id,"context_length":1000000,
            "pricing":{"prompt":"0","completion":"0"}})
    });
    let catalog = serde_json::json!({"data": entries});
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(catalog.clone()))
        .mount(&server)
        .await;
    // The discovery request names the non-retired alias. Once its concrete
    // result is known, neither that target nor another seat may be pinged/run.
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(body_partial_json(serde_json::json!({"model": ALIAS})))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id":"gen-retired-alias", "model":RETIRED,
            "choices":[{"message":{"role":"assistant","content":"ok"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":1,"completion_tokens":1,"cost":0}
        })))
        .expect(if cached { 0 } else { 1 })
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .with_priority(10)
        .expect(0)
        .mount(&server)
        .await;
    let mut selected = config(root.path());
    selected.agents[0].model = ALIAS.into();
    selected.ping.enabled = true;
    selected.alias_cache_ttl_seconds = 3600;
    if cached {
        std::fs::create_dir_all(&selected.data_dir).unwrap();
        let store = squad_store::Store::open(selected.data_dir.join("squad.db")).unwrap();
        let model = resolver::normalize_catalog(catalog)
            .unwrap()
            .remove(RETIRED)
            .unwrap();
        let provider = selected.openrouter_base_url.clone();
        let encoded = serde_json::to_string(&model).unwrap();
        let resolved_at = chrono::Utc::now().timestamp();
        store.call(move |db| {
            db.execute("INSERT INTO alias_cache (provider,alias,model_json,resolved_at) VALUES (?,?,?,?)",
                rusqlite::params![provider, ALIAS, encoded, resolved_at])?;
            Ok(())
        }).unwrap();
    }
    let launcher = Launcher::default();
    let error = match RoomHandle::open_with_launcher(
        selected,
        "main",
        OpenMode::OneShot,
        client(&server),
        &launcher,
    )
    .await
    {
        Ok(_) => panic!("retired alias target reached runtime"),
        Err(error) => error,
    };
    assert_eq!(error.code, ErrorCode::MODEL_UNAVAILABLE);
    for text in [
        "MODEL_RETIRED",
        RETIRED,
        "squad setup",
        "No model or price class has been changed",
    ] {
        assert!(error.message.contains(text), "{text}: {}", error.message);
    }
    assert!(launcher.modes.lock().unwrap().is_empty());
    server.verify().await;
}

#[tokio::test]
async fn cached_alias_retirement_stops_before_health_or_runtime_calls() {
    retired_alias(true).await;
}

#[tokio::test]
async fn newly_probed_alias_retirement_stops_before_health_or_runtime_calls() {
    retired_alias(false).await;
}

#[tokio::test]
async fn explicitly_kept_retirement_opens_without_health_or_readiness_requests() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
    Mock::given(method("POST"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"stream":true}),
        ))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let mut cfg = config(root.path());
    cfg.ping.enabled = true;
    cfg.openrouter_base_url = format!("{}/", server.uri());
    for member in &mut cfg.agents {
        member.model = "openrouter/free".into();
    }
    cfg.judge.model = "openrouter/free".into();
    authorize_retirement(&cfg, &server).await;
    let permitted = client(&server)
        .with_retired_model_for_run("openrouter/free")
        .await
        .unwrap();
    let room = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::OneShot,
        permitted,
        &Launcher::default(),
    )
    .await
    .unwrap();
    assert!(
        room.startup_checks()
            .models
            .iter()
            .all(|seat| seat.ok && seat.readiness.is_none() && seat.detail.contains("kept"))
    );
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| request.method == "POST").all(|request| serde_json::from_slice::<serde_json::Value>(&request.body).unwrap()["stream"]==false)
    );
    room.shutdown().await.unwrap();
    let reopened = RoomHandle::open_with_launcher(
        cfg,
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    reopened.shutdown().await.unwrap();
}

#[tokio::test]
async fn verified_keep_allows_only_explicit_work_after_open() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
    let sse = concat!(
        "data: {\"id\":\"fixture\",\"model\":\"openrouter/free\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"OK\"},\"finish_reason\":null}]}\n\n",
        "data: {\"id\":\"fixture\",\"model\":\"openrouter/free\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1,\"total_tokens\":2,\"cost\":0}}\n\n",
        "data: [DONE]\n\n"
    );
    Mock::given(method("POST"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"stream":true}),
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(sse),
        )
        .expect(1)
        .mount(&server)
        .await;
    let mut cfg = config(root.path());
    cfg.openrouter_base_url = format!("{}/", server.uri());
    cfg.ping.enabled = false;
    cfg.budget.daily_max_usd = 0.;
    for member in &mut cfg.agents {
        member.model = "openrouter/free".into();
    }
    cfg.judge.model = "openrouter/free".into();
    authorize_retirement(&cfg, &server).await;
    let permitted = client(&server)
        .with_retired_model_for_run("openrouter/free")
        .await
        .unwrap();
    let database = cfg.data_dir.join("squad.db");
    let room = RoomHandle::open_with_client(cfg, "main", OpenMode::OneShot, permitted)
        .await
        .unwrap();
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| request.method == "POST").all(|request| serde_json::from_slice::<serde_json::Value>(&request.body).unwrap()["stream"]==false)
    );
    let _ = room
        .submit(message(
            "@a explicitly kept work",
            squad_protocol::EventId::new(),
        ))
        .await;
    tokio::time::timeout(std::time::Duration::from_secs(10),async {
        loop {
            let db = rusqlite::Connection::open(&database).unwrap();
            let completed:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE outcome='completed' AND context_id NOT LIKE 'probe:%')",[],|row| row.get(0)).unwrap();
            if completed { break; }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }).await.expect("explicitly kept work never reached a completed provider attempt");
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn arbitrary_removed_saved_member_and_judge_have_choices_without_requests() {
    for (judge, ping) in [(false, false), (false, true), (true, false), (true, true)] {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"test/model","context_length":1000000,"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let mut cfg = config(root.path());
        cfg.ping.enabled = ping;
        if judge {
            cfg.judge.model = "fixture/arbitrary-gone".into();
        } else {
            cfg.agents[0].model = "fixture/arbitrary-gone".into();
        }
        for _ in 0..2 {
            let error = RoomHandle::open_with_launcher(
                cfg.clone(),
                "main",
                OpenMode::OneShot,
                client(&server),
                &Launcher::default(),
            )
            .await
            .err()
            .expect("removed model admitted");
            for label in [
                "fixture/arbitrary-gone",
                "1. Pick a replacement (recommended)",
                "squad setup",
                "2. Retry",
                "3. Cancel",
            ] {
                assert!(error.message.contains(label), "{}", error.message);
            }
        }
        assert!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .all(|r| r.method != "POST")
        );
    }
}
