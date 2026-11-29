//! Bound runtime integration against a loopback provider.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::{FakeOpenRouter, MODEL};
use squad_agents::openrouter::OpenRouterClient;
use squad_cli::output::Output;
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
        quote: vec![],
        yes: false,
        json: true,
        no_wait,
        verbose: false,
    }
}

use clap::Parser;
use squad_cli::sessions::select;

fn launch(root: &Path, args: &[&str]) -> squad_cli::sessions::Session {
    let cli = squad_cli::args::Cli::try_parse_from(args).unwrap();
    select(root, cli.resume.as_deref(), cli.command.is_none()).unwrap()
}
async fn transcript(root: &Path, dir: &Path) -> Vec<CommittedEnvelope> {
    let mut cfg = config(root);
    cfg.data_dir = dir.to_owned();
    let (room, _server) = open(cfg, OpenMode::OneShot).await;
    let code = squad_cli::send::run_until(
        &room,
        &send(false),
        &mut Output {
            json: true,
            stdout: &mut Vec::new(),
            stderr: &mut Vec::new(),
        },
        || None,
        std::future::pending::<std::io::Result<()>>(),
    )
    .await
    .unwrap();
    assert_eq!(code, 0);
    events(dir)
}
fn events(dir: &Path) -> Vec<CommittedEnvelope> {
    if !dir.join("squad.db").exists() {
        return Vec::new();
    }
    let db = squad_store::open(dir.join("squad.db")).unwrap();
    squad_store::events::page(&db, None, 500).unwrap()
}

#[tokio::test]
async fn bare_launch_creates_second_session_and_preserves_first() {
    let root = tempfile::tempdir().unwrap();
    let first = launch(root.path(), &["squad"]);
    let before = transcript(root.path(), &first.data_dir).await;
    let second = launch(root.path(), &["squad"]);
    assert_ne!(first.id, second.id);
    assert_eq!(events(&first.data_dir), before);
    assert!(events(&second.data_dir).is_empty());
}

#[tokio::test]
async fn resume_reopens_newest_with_transcript_without_repeating_accepted_turns() {
    let root = tempfile::tempdir().unwrap();
    launch(root.path(), &["squad"]);
    let newest = launch(root.path(), &["squad"]);
    let before = transcript(root.path(), &newest.data_dir).await;
    let resumed = launch(root.path(), &["squad", "-r"]);
    assert_eq!(resumed.id, newest.id);
    let mut cfg = config(root.path());
    cfg.data_dir = resumed.data_dir;
    let (room, server) = open(cfg, OpenMode::Interactive).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(room.page_events(None, 500).await.unwrap(), before);
    assert!(server.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn resume_prefix_reopens_older_and_makes_it_newest() {
    let root = tempfile::tempdir().unwrap();
    let first = launch(root.path(), &["squad"]);
    let before = transcript(root.path(), &first.data_dir).await;
    launch(root.path(), &["squad"]);
    let resumed = launch(root.path(), &["squad", "-r", &first.id[..35]]);
    assert_eq!(resumed.id, first.id);
    assert_eq!(events(&resumed.data_dir), before);
    assert_eq!(launch(root.path(), &["squad", "--resume"]).id, first.id);
}

#[tokio::test]
async fn unknown_id_returns_stable_code_and_recent_prompt() {
    let root = tempfile::tempdir().unwrap();
    let first = launch(root.path(), &["squad"]);
    transcript(root.path(), &first.data_dir).await;
    let error = select(root.path(), Some("ffffffff"), true).unwrap_err();
    assert_eq!(error.code, ErrorCode::SESSION_NOT_FOUND);
    assert!(error.message.contains(&first.id));
    assert!(
        error.message.contains("Explain the fixture"),
        "{}",
        error.message
    );
    assert!(
        error
            .message
            .contains(&chrono::Utc::now().format("%Y-%m-%d").to_string())
    );
}

#[test]
fn ambiguous_id_returns_stable_code() {
    let root = tempfile::tempdir().unwrap();
    let first = launch(root.path(), &["squad"]);
    let second = launch(root.path(), &["squad"]);
    // Deterministic index fixture: two valid UUIDs sharing an eight-character prefix.
    let db = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    db.execute(
        "UPDATE sessions SET id='11111111-0000-7000-8000-000000000001' WHERE id=?",
        [&first.id],
    )
    .unwrap();
    db.execute(
        "UPDATE sessions SET id='11111111-0000-7000-8000-000000000002' WHERE id=?",
        [&second.id],
    )
    .unwrap();
    for (session, suffix) in [(&first, "1"), (&second, "2")] {
        std::fs::rename(
            &session.data_dir,
            root.path()
                .join("sessions")
                .join(format!("11111111-0000-7000-8000-00000000000{suffix}")),
        )
        .unwrap();
    }
    assert_eq!(
        select(root.path(), Some("11111111"), true)
            .unwrap_err()
            .code,
        ErrorCode::SESSION_NOT_FOUND
    );
}

#[tokio::test]
async fn legacy_room_migrates_every_event_including_committed_wal() {
    let root = tempfile::tempdir().unwrap();
    let before = transcript(root.path(), root.path()).await;
    let legacy = squad_store::open(root.path().join("squad.db")).unwrap();
    legacy
        .execute("UPDATE vars SET value=7 WHERE name='ROUNDS'", [])
        .unwrap();
    let resumed = launch(root.path(), &["squad", "-r"]);
    assert_eq!(events(&resumed.data_dir), before);
    let db = squad_store::open(resumed.data_dir.join("squad.db")).unwrap();
    assert_eq!(
        db.query_row("SELECT value FROM vars WHERE name='ROUNDS'", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        7
    );
    assert_eq!(launch(root.path(), &["squad", "-r"]).id, resumed.id);
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    assert_eq!(
        index
            .query_row("SELECT count(*) FROM sessions", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(events(root.path()), before);
}

#[test]
fn one_shot_never_creates_a_session_and_can_select_specific_id() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        select(root.path(), None, false).unwrap_err().code,
        ErrorCode::SESSION_NOT_FOUND
    );
    let first = launch(root.path(), &["squad"]);
    let second = launch(root.path(), &["squad"]);
    assert_eq!(select(root.path(), None, false).unwrap().id, second.id);
    for command in ["send", "export", "models", "doctor", "mcp"] {
        let mut args = vec!["squad", command];
        if command == "send" {
            args.push("hello");
        }
        if command == "export" {
            args.push("room");
        }
        args.extend(["-r", &first.id]);
        assert_eq!(launch(root.path(), &args).id, first.id);
    }
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    assert_eq!(
        index
            .query_row("SELECT count(*) FROM sessions", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn cli_bare_launch_creates_fresh_and_prefix_export_selects_transcript() {
    let root = tempfile::tempdir().unwrap();
    let first = launch(root.path(), &["squad"]);
    let before = transcript(root.path(), &first.data_dir).await;
    let invoke = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
            .env_clear()
            .env("HOME", root.path())
            .env("OPENROUTER_API_KEY", "fake-room-key")
            .current_dir(root.path())
            .args(["--data-dir", root.path().to_str().unwrap()])
            .args(args)
            .output()
            .unwrap()
    };
    let output = invoke(&[]);
    assert!(!output.status.success()); // piped stdin cannot initialize a terminal
    assert!(String::from_utf8_lossy(&output.stderr).contains("Terminal application failed"));
    let newest = launch(root.path(), &["squad", "-r"]);
    assert_ne!(first.id, newest.id);
    assert!(events(&newest.data_dir).is_empty());
    assert_eq!(events(&first.data_dir), before);
    let output = invoke(&["export", "room", "-r", &first.id[..35]]);
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("Explain the fixture"));
    let output = invoke(&["send", "@a hello", "-r", "ffffffff", "--json"]);
    assert!(!output.status.success());
    let record: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(record["error"]["code"], "SESSION_NOT_FOUND");
}

#[tokio::test]
async fn resume_dispatches_eligible_unfinished_work() {
    let root = tempfile::tempdir().unwrap();
    let selected = launch(root.path(), &["squad"]);
    let mut cfg = config(root.path());
    cfg.data_dir = selected.data_dir.clone();
    let (room, server) = open(cfg.clone(), OpenMode::OneShot).await;
    let code = squad_cli::send::run_until(
        &room,
        &send(true),
        &mut Output {
            json: true,
            stdout: &mut Vec::new(),
            stderr: &mut Vec::new(),
        },
        || None,
        std::future::pending::<std::io::Result<()>>(),
    )
    .await
    .unwrap();
    assert_eq!(code, 0);
    assert!(server.captured_bodies().await.is_empty());
    assert_eq!(launch(root.path(), &["squad", "-r"]).id, selected.id);
    let (room, server) = open(cfg, OpenMode::Interactive).await;
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if room
                .page_events(None, 500)
                .await
                .unwrap()
                .iter()
                .any(|e| matches!(e.content, EnvelopePayload::MessageFinal(_)))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "{:?}",
        server.captured_bodies().await
    );
    room.shutdown().await.unwrap();
}

#[test]
fn concurrent_launches_serialize_session_index() {
    let root = tempfile::tempdir().unwrap();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let ids = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let barrier = barrier.clone();
                let root = root.path();
                scope.spawn(move || {
                    barrier.wait();
                    select(root, None, true).unwrap().id
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<std::collections::BTreeSet<_>>()
    });
    assert_eq!(ids.len(), 8);
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    assert_eq!(
        index
            .query_row("SELECT count(*) FROM sessions", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        8
    );
}
