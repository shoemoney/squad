//! Bound runtime integration against a loopback provider.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::{FakeOpenRouter, MODEL};
use squad_agents::openrouter::OpenRouterClient;
use squad_cli::{output::Output, room_api::RoomApi};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, path::Path, time::Duration};

fn config(root: &Path) -> SquadConfig {
    SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: Some(root.join("data")),
            working_dir: root.to_owned(),
            config_dir: None,
            default_data_dir: root.join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fake-room-key".into()),
            ("SQUAD_MODEL_A".into(), MODEL.into()),
            ("SQUAD_MODEL_B".into(), MODEL.into()),
            ("SQUAD_JUDGE_MODEL".into(), MODEL.into()),
        ]),
    )
    .unwrap()
}
async fn open(config: SquadConfig, mode: OpenMode) -> (RoomHandle, FakeOpenRouter) {
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    server
        .completions(vec![
            fake_openrouter::streaming("Fixture answer", "stop"),
            fake_openrouter::streaming("Second answer", "stop"),
        ])
        .await;
    server
        .generation(
            fake_openrouter::GENERATION,
            serde_json::json!({"total_cost":0.000045}),
        )
        .await;
    let client = OpenRouterClient::new(&server.base_url(), "fake-room-key").unwrap();
    let room = RoomHandle::open_with_client(config, "main", mode, client)
        .await
        .unwrap();
    (room, server)
}
fn send(no_wait: bool) -> squad_cli::args::Send {
    squad_cli::args::Send {
        message: "@a Explain the fixture".into(),
        json: true,
        no_wait,
        ..Default::default()
    }
}
#[tokio::test]
async fn send_history_live_and_offline_export() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path());
    let (room, server) = open(config.clone(), OpenMode::OneShot).await;
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let code = squad_test_support::timeout(
        Duration::from_secs(10),
        "real_room.rs::send_history_live_and_offline_export",
        squad_cli::send::run_until(
            &room,
            &send(false),
            &mut Output {
                quiet: false,
                json: true,
                stdout: &mut stdout,
                stderr: &mut stderr,
            },
            || None,
            std::future::pending::<std::io::Result<()>>(),
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(code, 0);
    assert!(
        String::from_utf8(stdout)
            .unwrap()
            .contains("Fixture answer")
    );
    assert_eq!(server.captured_bodies().await.len(), 1);
    let (room, _server) = open(config.clone(), OpenMode::OneShot).await;
    let events = RoomApi::page_events(&room, None, 500).await.unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e.content, EnvelopePayload::UserMessage(_)))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
    );
    let live = room.export(ExportScope::Room, None).await.unwrap();
    let offline =
        squad_core::room::export_offline(&config.data_dir, "main", ExportScope::Room, None)
            .unwrap();
    assert_eq!(live, offline);
    assert!(live.contains("Fixture answer"));
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn no_wait_does_not_dispatch_and_interactive_restart_resumes() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path());
    let (room, server) = open(config.clone(), OpenMode::OneShot).await;
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    assert_eq!(
        squad_cli::send::run_until(
            &room,
            &send(true),
            &mut Output {
                quiet: false,
                json: true,
                stdout: &mut stdout,
                stderr: &mut stderr
            },
            || None,
            std::future::pending::<std::io::Result<()>>()
        )
        .await
        .unwrap(),
        0
    );
    assert!(server.captured_bodies().await.is_empty());
    let (room, server) = open(config, OpenMode::Interactive).await;
    squad_test_support::timeout(
        Duration::from_secs(10),
        "real_room.rs::no_wait_does_not_dispatch_and_interactive_restart_resumes",
        async {
            loop {
                if squad_tui::room_adapter::history(&room)
                    .await
                    .unwrap()
                    .iter()
                    .any(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(server.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn interrupted_send_cancels_work_durably_before_reopening() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path());
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    server
        .completions(vec![fake_openrouter::delayed(Duration::from_secs(30))])
        .await;
    let client = OpenRouterClient::new(&server.base_url(), "fake-room-key").unwrap();
    let room = RoomHandle::open_with_client(config.clone(), "main", OpenMode::OneShot, client)
        .await
        .unwrap();
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let signal = async {
        while server.captured_bodies().await.is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Ok(())
    };
    let result = tokio::time::timeout(
        Duration::from_secs(15),
        squad_cli::send::run_until(
            &room,
            &send(false),
            &mut Output {
                quiet: false,
                json: true,
                stdout: &mut stdout,
                stderr: &mut stderr,
            },
            || None,
            signal,
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(result, 130);
    assert!(stderr.is_empty());
    let text = String::from_utf8(stdout).unwrap();
    let summary: serde_json::Value = text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|r| r["type"] == "usage.total")
        .unwrap();
    assert_eq!(summary["stopped"], true);
    assert_eq!(summary["chargesFinal"], false);
    assert!(
        summary["unknownCostCalls"].as_u64().unwrap() >= 1,
        "{summary}: {text}"
    );
    let (reopened, later_server) = open(config, OpenMode::Interactive).await;
    let events = RoomApi::page_events(&reopened, None, 500).await.unwrap();
    assert!(events.iter().any(
        |e| matches!(&e.content,EnvelopePayload::WorkState(w) if w.status==WorkStatus::Cancelled)
    ));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        later_server.captured_bodies().await.is_empty(),
        "stopped work must not resume"
    );
    reopened.shutdown().await.unwrap();
}
