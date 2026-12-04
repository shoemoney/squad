//! Exercise the real backend and saved-room hooks; every provider is loopback.
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use squad_cli::{retirement_backend::Backend, sessions};
use squad_protocol::{SquadConfig, config::LoadOptions};
use squad_tui::{
    retired_chooser::{Action, Decision, RetirementBackend, RetirementChooser},
    session_picker::SessionNavigation,
};
use std::collections::BTreeMap;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_partial_json, method},
};
fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
fn config(root: &std::path::Path, server: &MockServer) -> SquadConfig {
    let mut config = SquadConfig::load_with_env(
        &LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.into()),
            working_dir: root.into(),
            config_dir: None,
            default_data_dir: root.into(),
        },
        &BTreeMap::from([
            (
                "OPENROUTER_API_KEY".into(),
                "offline-receipt-fixture".into(),
            ),
            ("OPENROUTER_BASE_URL".into(), format!("{}/", server.uri())),
            ("SQUAD_PING".into(), "off".into()),
        ]),
    )
    .unwrap();
    config.agents.truncate(1);
    config.agents[0].model = "openrouter/free".into();
    config.judge.model = "fixture/free".into();
    config.budget.daily_max_usd = 0.;
    config
}
fn roster(config: &SquadConfig) -> serde_json::Value {
    serde_json::json!({"members":config.agents.iter().map(|a|serde_json::json!({"nick":a.nick,"model":a.model,"effort":a.reasoning_effort})).collect::<Vec<_>>(),"judge":config.judge.model,"judge_effort":config.judge.reasoning_effort,"paid":false})
}
fn models(paid: bool) -> serde_json::Value {
    serde_json::json!({"data":[
        {"id":"openrouter/free","context_length":131072,"pricing":{"prompt":if paid {"0.000001"}else{"0"},"completion":if paid {"0.000001"}else{"0"}}},
        {"id":"fixture/free","context_length":131072,"pricing":{"prompt":"0","completion":"0"}},
        {"id":"aaa/paid","context_length":131072,"pricing":{"prompt":"0.000001","completion":"0.000001"}}
    ]})
}
struct Strict;
impl wiremock::Respond for Strict {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["model"], "openrouter/free");
        let text = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["content"].as_str())
            .collect::<String>();
        let prompt = squad_agents::readiness::Probe::ALL
            .into_iter()
            .find(|p| text.contains(p.prompt()))
            .unwrap()
            .prompt();
        let content = &prompt[prompt.find('{').unwrap()..=prompt.rfind('}').unwrap()];
        ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":uuid::Uuid::new_v4().to_string(),"model":"openrouter/free","usage":{"cost":0},"choices":[{"message":{"content":content}}]}))
    }
}
#[tokio::test]
async fn production_saved_room_hooks_inspect_prove_commit_restore_and_open_each_exact_binding() {
    for alias in [false, true] {
        for choice in ["replace", "keep", "cancel"] {
            let root = tempfile::tempdir().unwrap();
            let server = MockServer::start().await;
            let session = sessions::select(root.path(), None, true).unwrap();
            let mut config = config(&session.data_dir, &server);
            if alias {
                config.agents[0].model = "~fixture/alias".into();
                let store = squad_store::Store::open(session.data_dir.join("squad.db")).unwrap();
                let model = squad_agents::resolver::normalize_catalog(models(false))
                    .unwrap()
                    .remove("openrouter/free")
                    .unwrap();
                let provider = config.openrouter_base_url.clone();
                store
                    .call(move |db| {
                        db.execute(
                            "INSERT INTO alias_cache VALUES (?,?,?,?)",
                            rusqlite::params![
                                provider,
                                "~fixture/alias",
                                serde_json::to_string(&model).unwrap(),
                                chrono::Utc::now().timestamp()
                            ],
                        )?;
                        Ok(())
                    })
                    .unwrap();
            }
            std::fs::write(
                session.data_dir.join("session-roster.json"),
                serde_json::to_vec(&roster(&config)).unwrap(),
            )
            .unwrap();
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(200).set_body_json(models(false)))
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(body_partial_json(serde_json::json!({"stream":false})))
                .respond_with(Strict)
                .expect(if choice == "keep" { 4 } else { 0 })
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(body_partial_json(serde_json::json!({"stream":true})))
                .respond_with(ResponseTemplate::new(500))
                .expect(0)
                .mount(&server)
                .await;
            let navigation = sessions::Navigation {
                config: config.clone(),
                root: root.path().into(),
            };
            let prepared = navigation
                .retirement_review(&session.id)
                .await
                .unwrap()
                .unwrap();
            let inventory = prepared.backend.inspect(&prepared.config).await.unwrap();
            assert!(
                server
                    .received_requests()
                    .await
                    .unwrap()
                    .iter()
                    .all(|r| r.method == "GET")
            );
            let mut chooser = RetirementChooser::new(&prepared.config, inventory, 1);
            assert_eq!(chooser.current_model(), Some("openrouter/free"));
            if choice == "cancel" {
                assert_eq!(chooser.key(key(KeyCode::Esc)), Action::Cancel);
                assert!(
                    squad_core::retirement::saved_roster(&config.data_dir)
                        .unwrap()
                        .is_none()
                );
                continue;
            }
            if choice == "keep" {
                chooser.key(key(KeyCode::Char('4')));
                chooser.key(key(KeyCode::Enter));
                // Back is preselected: Enter here never sends a proof.
                chooser.key(key(KeyCode::Down));
                assert_eq!(
                    chooser.key(key(KeyCode::Enter)),
                    Action::Confirm(Decision::Keep)
                );
                chooser
                    .confirm(Decision::Keep, prepared.backend.as_ref())
                    .await
                    .unwrap();
                assert!(
                    prepared
                        .backend
                        .inspect(chooser.config())
                        .await
                        .unwrap()
                        .approved_keeps
                        .contains("openrouter/free")
                );
                // Editing JSON cannot erase the authoritative roster/receipt.
                std::fs::write(
                    config.data_dir.join("session-roster.json"),
                    b"{\"retired_keeps\":{\"openrouter/free\":\"forged\"}}",
                )
                .unwrap();
            } else {
                chooser
                    .confirm(
                        Decision::Replace("fixture/free".into()),
                        prepared.backend.as_ref(),
                    )
                    .await
                    .unwrap();
            }
            assert!(chooser.complete());
            let mut restored = config.clone();
            sessions::restore_config(&mut restored).unwrap();
            assert_eq!(restored.agents[0].model, chooser.config().agents[0].model);
            let (_, room) = navigation
                .open_reviewed(&session.id, restored)
                .await
                .unwrap();
            room.shutdown().await.unwrap();
            assert_eq!(
                server
                    .received_requests()
                    .await
                    .unwrap()
                    .iter()
                    .filter(|r| r.method == "POST")
                    .count(),
                if choice == "keep" { 4 } else { 0 }
            );
        }
    }
}
#[tokio::test]
async fn a_saved_free_seat_that_became_paid_never_recommends_a_paid_replacement_or_proves_on_inspection()
 {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let config = config(root.path(), &server);
    std::fs::write(
        root.path().join("session-roster.json"),
        serde_json::to_vec(&roster(&config)).unwrap(),
    )
    .unwrap();
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(models(true)))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let backend = Backend::prepare(&config).await.unwrap();
    let inventory = backend.inspect(&config).await.unwrap();
    assert!(
        !root.path().join("squad.db").exists(),
        "inspection initialized defaults before configured startup"
    );
    assert!(!inventory.models.iter().any(|m| m.id == "aaa/paid"));
    let mut chooser = RetirementChooser::new(&config, inventory, 1);
    chooser.key(key(KeyCode::Enter));
    assert_eq!(
        chooser.key(key(KeyCode::Enter)),
        Action::Confirm(Decision::Replace("fixture/free".into()))
    );
    assert!(backend.prove(&config, "openrouter/free", 0.).await.is_err());
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.method == "GET")
    );
}

#[tokio::test]
async fn forged_roster_receipts_and_headless_keep_never_form_a_request() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let mut config = config(root.path(), &server);
    let mut saved = roster(&config);
    saved["retired_keeps"] = serde_json::json!({"openrouter/free":"forged"});
    let bytes = serde_json::to_vec(&saved).unwrap();
    std::fs::write(root.path().join("session-roster.json"), &bytes).unwrap();
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(models(false)))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    sessions::restore_config(&mut config).unwrap();
    let backend = Backend::prepare(&config).await.unwrap();
    let inventory = backend.inspect(&config).await.unwrap();
    assert!(inventory.approved_keeps.is_empty());
    let fake = squad_tui::retired_chooser::KeepProof {
        model: "openrouter/free".into(),
        receipt: "forged".into(),
    };
    assert!(backend.commit(&config, Some(&fake)).await.is_err());
    assert_eq!(
        std::fs::read(root.path().join("session-roster.json")).unwrap(),
        bytes
    );
    let error =
        match squad_cli::saved_retirement::open(config, squad_protocol::OpenMode::OneShot, false)
            .await
        {
            Err(error) => error,
            Ok(room) => {
                room.shutdown().await.unwrap();
                panic!("headless selected Keep");
            }
        };
    assert_eq!(error.code, squad_protocol::ErrorCode::MODEL_UNAVAILABLE);
    for text in [
        "MODEL_RETIRED",
        "Pick a replacement",
        "Keep using it",
        "Cancel",
        "squad setup",
    ] {
        assert!(error.message.contains(text), "{text}: {}", error.message);
    }
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.method == "GET")
    );
}
