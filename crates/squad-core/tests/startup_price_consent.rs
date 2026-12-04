#[path = "room_support.rs"]
mod support;
use squad_core::room::RoomHandle;
use squad_protocol::OpenMode;
use support::*;
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn reopened_free_choice_does_not_ping_a_now_paid_model() {
    let root = tempfile::tempdir().unwrap();
    let server = server().await;
    Mock::given(method("GET")).and(path("/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"test/model","context_length":1000000,"pricing":{"prompt":"0","completion":"0"}}]}))).with_priority(1).mount(&server).await;
    let cfg = config(root.path());
    let room = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::Interactive,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    room.shutdown().await.unwrap();
    server.reset().await;
    Mock::given(method("GET")).and(path("/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"test/model","context_length":1000000,"pricing":{"prompt":"0.000001","completion":"0.000002"}}]}))).mount(&server).await;
    let mut cfg = cfg;
    cfg.ping.enabled = true;
    cfg.ping.force = true;
    for _ in 0..2 {
        let error = match RoomHandle::open_with_launcher(
            cfg.clone(),
            "main",
            OpenMode::Interactive,
            client(&server),
            &Launcher::default(),
        )
        .await
        {
            Ok(room) => {
                room.shutdown().await.unwrap();
                panic!("paid startup required consent")
            }
            Err(error) => error,
        };
        assert_eq!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .filter(|r| r.method == "POST")
                .count(),
            0
        );
        assert!(
            error.message.contains("paid scan not approved"),
            "{}",
            error.message
        );
    }
}

#[tokio::test]
async fn uncached_alias_reopen_checks_old_class_before_identity_probe() {
    let root = tempfile::tempdir().unwrap();
    let server = server().await;
    let cfg = config(root.path());
    let room = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::Interactive,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    room.shutdown().await.unwrap();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    store
        .call(|db| {
            let raw: String =
                db.query_row("SELECT snapshot_json FROM startup_resolution", [], |r| {
                    r.get(0)
                })?;
            let mut snapshot: serde_json::Value = serde_json::from_str(&raw)?;
            // Legacy room saved the alias as free; no new consent metadata exists.
            snapshot.as_object_mut().unwrap().remove("roomProbeChoices");
            snapshot["catalog"]["models"]["test/model"]["pricing"] =
                serde_json::json!({"prompt":"0","completion":"0"});
            snapshot["judge"]["model"]["pricing"] =
                serde_json::json!({"prompt":"0","completion":"0"});
            for seat in snapshot["members"].as_array_mut().unwrap() {
                seat["configured"] = serde_json::json!("~test/latest");
            }
            let mut alias = snapshot["catalog"]["models"]["test/model"].clone();
            alias["id"] = serde_json::json!("~test/latest");
            alias["pricing"] = serde_json::json!({"prompt":"0","completion":"0"});
            snapshot["catalog"]["models"]["~test/latest"] = alias;
            db.execute(
                "UPDATE startup_resolution SET snapshot_json=?",
                [snapshot.to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    drop(store);
    server.reset().await;
    Mock::given(method("GET")).and(path("/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"test/model","context_length":1000000,"pricing":{"prompt":"0.000001","completion":"0.000002"}},{"id":"~test/latest","context_length":1000000,"pricing":{"prompt":"0.000001","completion":"0.000002"}}]}))).mount(&server).await;
    let mut cfg = cfg;
    for member in &mut cfg.agents {
        member.model = "~test/latest".into();
    }
    cfg.ping.enabled = true;
    cfg.ping.force = true;
    let error = match RoomHandle::open_with_launcher(
        cfg,
        "main",
        OpenMode::Interactive,
        client(&server),
        &Launcher::default(),
    )
    .await
    {
        Ok(room) => {
            room.shutdown().await.unwrap();
            panic!("paid alias required consent")
        }
        Err(error) => error,
    };
    assert!(
        error.message.contains("paid scan not approved"),
        "{}",
        error.message
    );
    assert_eq!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method == "POST")
            .count(),
        0
    );
}

#[tokio::test]
async fn first_open_paid_choice_and_explicit_paid_scan_still_send_checks() {
    let root = tempfile::tempdir().unwrap();
    let server = server().await;
    Mock::given(method("POST")).and(path("/chat/completions")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"paid-probe","model":"test/model","choices":[{"message":{"content":"hello"}}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0.000001}}))).mount(&server).await;
    let mut cfg = config(root.path());
    cfg.ping.enabled = true;
    cfg.ping.force = true;
    cfg.openrouter_base_url = format!("{}/", server.uri());
    let room = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::Interactive,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    room.shutdown().await.unwrap();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    let snapshot: squad_agents::resolver::ResolutionSnapshot = store.call(|db| {
        let raw: String = db.query_row("SELECT snapshot_json FROM startup_resolution", [], |r| r.get(0))?;
        // Replace the saved authorization with free to require the explicit scan below.
        db.execute("UPDATE startup_resolution SET snapshot_json=json_set(snapshot_json,'$.roomProbeChoices',json(?))", [r#"{"a":{"test/model":false},"b":{"test/model":false},"judge":{"test/model":false}}"#])?;
        Ok(serde_json::from_str(&raw)?)
    }).unwrap();
    drop(store);
    let before = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method == "POST")
        .count();
    assert!(
        before > 0,
        "first configured paid choice permits startup ping"
    );
    let report = squad_core::ping::diagnose_snapshot_with_progress(&cfg, &snapshot, &|_| {})
        .await
        .unwrap();
    assert!(report.models.iter().all(|m| m.ok));
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method == "POST")
            .count()
            > before
    );
    // Explicit approval is durable; reopening does not fabricate or forget it.
    let room = RoomHandle::open_with_launcher(
        cfg,
        "main",
        OpenMode::Interactive,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    room.shutdown().await.unwrap();
}
