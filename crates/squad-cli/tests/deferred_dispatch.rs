//! Prove whether the public launcher can hold and selectively resume native work.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::{FakeOpenRouter, MODEL};
use squad_agents::openrouter::OpenRouterClient;
use squad_cli::{deferred::DeferredRoom, room_api::RoomApi};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
fn config(root: &std::path::Path) -> SquadConfig {
    let mut config = SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: Some(root.join("data")),
            working_dir: root.into(),
            config_dir: None,
            default_data_dir: root.join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_MODEL_A".into(), MODEL.into()),
            ("SQUAD_MODEL_B".into(), MODEL.into()),
            ("SQUAD_JUDGE_MODEL".into(), MODEL.into()),
        ]),
    )
    .unwrap();
    config.ping.enabled = false;
    config.ping.force = false;
    config
}
async fn open(config: SquadConfig, recover: bool) -> (DeferredRoom, FakeOpenRouter) {
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    server
        .completions(vec![
            fake_openrouter::streaming("Approved answer", "stop"),
            fake_openrouter::streaming("Other answer", "stop"),
        ])
        .await;
    server
        .generation(
            fake_openrouter::GENERATION,
            serde_json::json!({"total_cost":0.000045}),
        )
        .await;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    let room = DeferredRoom::open_with_client(config, recover, client)
        .await
        .unwrap();
    (room, server)
}
async fn question(room: &RoomHandle, text: &str) -> EventId {
    let id = EventId::new();
    let state = RoomApi::state(room).await;
    let context = RoomHandle::parse_context(&state);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(text, &meta, &context).unwrap();
    let Request::UserMessage { input, parsed, .. } =
        Request::from_parsed_with_context(id, parsed, &meta, &context, true).unwrap()
    else {
        panic!()
    };
    let mut result = room
        .submit(Request::QuestionStart {
            input,
            parsed,
            preconfirmed: true,
        })
        .await;
    if let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    {
        result = room
            .submit(Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: review.run_id,
                confirm: true,
            })
            .await;
    }
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    id
}
#[tokio::test]
async fn auto_admitted_question_is_quoted_without_any_provider_dispatch() {
    let root = tempfile::tempdir().unwrap();
    let (deferred, server) = open(config(root.path()), false).await;
    let gate = deferred.gate.clone();
    let room = &deferred.room;
    let id = question(room, "@a Hold this request for review").await;
    let quote = room.question(id).await.unwrap().unwrap();
    assert!(quote["worstCaseUsd"].as_f64().unwrap() > 0.0, "{quote}");
    assert!(!gate.pending().is_empty());
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(
        server.captured_bodies().await.is_empty(),
        "closed gate dispatched work"
    );
    gate.allow(None);
    tokio::time::timeout(Duration::from_secs(10), async {
        while server.captured_bodies().await.is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn recovered_work_can_be_released_selectively_without_replaying_requests() {
    let root = tempfile::tempdir().unwrap();
    let cfg = config(root.path());
    let (deferred, server) = open(cfg.clone(), false).await;
    let first = deferred.gate.clone();
    let room = &deferred.room;
    let a = question(room, "@a Resume this job").await;
    let a_work = first.pending();
    let b = question(room, "@b Leave the other job queued").await;
    assert_eq!(first.pending().len(), 2);
    room.shutdown().await.unwrap();
    assert!(server.captured_bodies().await.is_empty());
    let (deferred, server) = open(cfg, true).await;
    let next = deferred.gate.clone();
    let room = &deferred.room;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(
        server.captured_bodies().await.is_empty(),
        "recovery dispatched before review"
    );
    next.allow(Some(&a_work));
    tokio::time::timeout(Duration::from_secs(10), async {
        while server.captured_bodies().await.is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "unrelated work resumed"
    );
    assert_eq!(
        room.question(b).await.unwrap().unwrap()["work"]["queued"],
        1
    );
    assert!(room.question(a).await.unwrap().is_some());
    room.shutdown().await.unwrap();
}
