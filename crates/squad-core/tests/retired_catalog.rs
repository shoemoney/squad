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
