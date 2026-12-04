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
        file: None,
        tournament_entry_tokens: None,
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
            quiet: false,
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
    let initialized: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='room_meta')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    if !initialized {
        return Vec::new();
    }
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
    let resumed = launch(root.path(), &["squad", &format!("-r={}", &first.id[..35])]);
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
    // The prompt describes when the session opened, which can be yesterday
    // after the provider workflow crosses midnight.
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    let opened: i64 = index
        .query_row(
            "SELECT opened FROM sessions WHERE id=?",
            [&first.id],
            |row| row.get(0),
        )
        .unwrap();
    let date = chrono::DateTime::from_timestamp_millis(opened).unwrap();
    assert!(error.message.contains(&date.format("%Y-%m-%d").to_string()));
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
    assert!(!root.path().join("squad.db").exists());
    assert!(root.path().join("squad.db.pre-sessions").exists());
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
        let resume = format!("-r={}", first.id);
        args.push(&resume);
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
            .envs(squad_test_support::isolated_process_environment())
            .env("SQUAD_PING", "off")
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
    assert!(String::from_utf8_lossy(&output.stderr).contains("needs an interactive terminal"));
    let newest = launch(root.path(), &["squad", "-r"]);
    assert_eq!(first.id, newest.id);
    assert_eq!(events(&newest.data_dir), before);
    assert_eq!(events(&first.data_dir), before);
    let output = invoke(&["export", "room", "-r", &first.id[..35]]);
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("Explain the fixture"));
    let output = invoke(&["send", "@a hello", "-r=ffffffff", "--json"]);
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
            quiet: false,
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
    squad_test_support::timeout(
        Duration::from_secs(10),
        "sessions.rs::resume_dispatches_eligible_unfinished_work",
        async {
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
        },
    )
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

#[tokio::test]
async fn cancelling_final_index_wait_closes_destination_before_returning() {
    use squad_cli::sessions::Navigation;
    use squad_store::room_lock::RoomLock;
    use squad_tui::session_picker::{SessionNavigation, SessionOpenRequest};
    use std::future::Future;
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let source = select(&data, None, true).unwrap();
    let destination = select(&data, None, true).unwrap();
    let _source_owner = RoomLock::acquire(&source.data_dir.join("main.lock")).unwrap();
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    let mut cfg = config(root.path());
    cfg.data_dir = source.data_dir.clone();
    cfg.openrouter_base_url = server.base_url();
    let navigation = Navigation {
        config: cfg,
        root: data.clone(),
    };
    let request = SessionOpenRequest::default();
    let mut status = request.status();
    let opening = navigation.open_cancellable(&destination.id, request.clone());
    tokio::pin!(opening);
    // On this current-thread runtime the first HTTP/readiness await is an
    // explicit boundary: initial index selection has completed, and the
    // destination lease is held before its room can finish opening.
    std::future::poll_fn(|cx| {
        assert!(opening.as_mut().poll(cx).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    assert_eq!(*status.borrow(), "Opening destination room");
    assert!(
        matches!(RoomLock::acquire(&destination.data_dir.join("main.lock")),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
    );
    let held_index = RoomLock::acquire(&data.join("sessions.lock")).unwrap();
    let final_wait = async {
        loop {
            if *status.borrow_and_update() == "Waiting for session index" {
                return;
            }
            status.changed().await.unwrap();
        }
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        tokio::select! {
            result = &mut opening => panic!("must reach the second index wait: {:?}", result.err()),
            _ = final_wait => {}
        }
    })
    .await
    .unwrap();
    request.cancel();
    let result = tokio::time::timeout(Duration::from_secs(2), &mut opening)
        .await
        .unwrap();
    assert!(result.err().unwrap().contains("Session switch cancelled"));
    let destination_lease = RoomLock::acquire(&destination.data_dir.join("main.lock"));
    assert!(
        destination_lease.is_ok(),
        "destination runtime must close before returning"
    );
    assert!(
        matches!(RoomLock::acquire(&source.data_dir.join("main.lock")),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
    );
    drop(held_index);
    assert!(RoomLock::acquire(&data.join("sessions.lock")).is_ok());
}

#[tokio::test]
async fn deleted_and_corrupt_index_preserve_migration_and_order() {
    for corrupt in [false, true] {
        let root = tempfile::tempdir().unwrap();
        transcript(root.path(), root.path()).await;
        let migrated = launch(root.path(), &["squad", "-r"]);
        assert!(
            migrated
                .notices
                .iter()
                .any(|n| n.contains("Your previous room is now session"))
        );
        assert!(!root.path().join("squad.db").exists());
        let before = transcript(root.path(), &migrated.data_dir).await;
        let second = launch(root.path(), &["squad"]);
        let index_path = root.path().join("sessions.db");
        if corrupt {
            std::fs::write(&index_path, b"corrupt index").unwrap();
        } else {
            std::fs::remove_file(&index_path).unwrap();
        }
        let recovered = select(root.path(), None, false).unwrap();
        assert_eq!(recovered.id, second.id);
        assert_eq!(events(&migrated.data_dir), before);
        assert_eq!(
            std::fs::read_dir(root.path().join("sessions"))
                .unwrap()
                .count(),
            2
        );
        let db = squad_store::open(migrated.data_dir.join("squad.db")).unwrap();
        let (created, opened): (i64, i64) = db
            .query_row("SELECT created, opened FROM session_meta", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        let index = rusqlite::Connection::open(&index_path).unwrap();
        assert_eq!(
            index
                .query_row(
                    "SELECT opened FROM sessions WHERE id=?",
                    [&migrated.id],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            opened
        );
        assert!(created <= opened);
        select(root.path(), Some(&migrated.id), false).unwrap();
        assert_eq!(select(root.path(), None, false).unwrap().id, second.id);
        drop(index);
        // Even a later old binary creating a new legacy path must never be imported.
        drop(squad_store::open(root.path().join("squad.db")).unwrap());
        std::fs::remove_file(&index_path).unwrap();
        assert_eq!(select(root.path(), None, false).unwrap().id, second.id);
        assert_eq!(
            std::fs::read_dir(root.path().join("sessions"))
                .unwrap()
                .count(),
            2
        );
    }
}
#[test]
fn missing_session_folder_is_not_recreated() {
    let root = tempfile::tempdir().unwrap();
    let session = launch(root.path(), &["squad"]);
    std::fs::remove_dir_all(&session.data_dir).unwrap();
    assert_eq!(
        select(root.path(), Some(&session.id), false)
            .unwrap_err()
            .code,
        ErrorCode::SESSION_NOT_FOUND
    );
    assert!(!session.data_dir.exists());
}
#[test]
fn binary_send_without_sessions_creates_nothing() {
    let root = tempfile::tempdir().unwrap();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment());
    command.env("SQUAD_PING", "off");
    command.env("OPENROUTER_API_KEY", "fake-room-key");
    let output = command
        .env("HOME", root.path())
        .current_dir(root.path())
        .args([
            "--env-file",
            "/dev/null",
            "--data-dir",
            root.path().to_str().unwrap(),
            "send",
            "-r",
            "@a hi",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let record: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(record["error"]["code"], "SESSION_NOT_FOUND");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}
#[cfg(unix)]
#[test]
fn doctor_reports_corrupt_index_and_root_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    launch(root.path(), &["squad"]);
    std::fs::write(root.path().join("sessions.db"), b"broken").unwrap();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root.path())
        .current_dir(root.path())
        .args([
            "--env-file",
            "/dev/null",
            "--data-dir",
            root.path().to_str().unwrap(),
            "-r",
            "doctor",
        ])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Session index: corrupt"), "{text}");
    assert!(text.contains("Root data directory: WARN"), "{text}");
    assert!(text.contains("Terminal capabilities:"), "{text}");
}

#[test]
fn removed_session_is_pruned_from_index() {
    let root = tempfile::tempdir().unwrap();
    let first = select(root.path(), None, true).unwrap();
    let second = select(root.path(), None, true).unwrap();
    std::fs::remove_dir_all(&first.data_dir).unwrap();
    assert_eq!(select(root.path(), Some(""), false).unwrap().id, second.id);
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    let count: i64 = index
        .query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn temporarily_unreadable_store_keeps_its_recency_when_index_rebuilds() {
    let root = tempfile::tempdir().unwrap();
    let first = select(root.path(), None, true).unwrap();
    let old = std::fs::read(first.data_dir.join("squad.db")).unwrap();
    std::fs::write(first.data_dir.join("squad.db"), b"bad sqlite").unwrap();
    let second_id = uuid::Uuid::now_v7().to_string();
    let added = root.path().join("sessions").join(second_id);
    std::fs::create_dir(&added).unwrap();
    drop(squad_store::open(added.join("squad.db")).unwrap());
    let _ = select(root.path(), Some(&first.id), false);
    let index = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    let opened: i64 = index
        .query_row("SELECT opened FROM sessions WHERE id=?", [&first.id], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(opened > 0);
    std::fs::write(first.data_dir.join("squad.db"), old).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn selecting_large_session_does_not_scan_its_contents() {
    fn reads() -> u64 {
        std::fs::read_to_string("/proc/thread-self/io")
            .unwrap()
            .lines()
            .find_map(|line| {
                line.strip_prefix("rchar: ")
                    .map(|n| n.trim().parse().unwrap())
            })
            .unwrap()
    }
    let root = tempfile::tempdir().unwrap();
    let session = select(root.path(), None, true).unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    db.execute_batch("CREATE TABLE scan_probe(data BLOB); INSERT INTO scan_probe VALUES(randomblob(8388608)); PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
    drop(db);
    let before = reads();
    select(root.path(), Some(&session.id), false).unwrap();
    let read = reads() - before;
    assert!(
        read < 1_048_576,
        "selection read {read} bytes for an 8 MiB session"
    );
}

#[test]
fn healed_store_recovers_recency_after_an_unreadable_index_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let session = select(root.path(), None, true).unwrap();
    let path = session.data_dir.join("squad.db");
    let healthy = std::fs::read(&path).unwrap();
    std::fs::write(&path, b"temporarily unreadable sqlite").unwrap();
    std::fs::remove_file(root.path().join("sessions.db")).unwrap();
    assert!(select(root.path(), Some(&session.id), false).is_err());
    std::fs::write(&path, healthy).unwrap();
    select(root.path(), Some(&session.id), false).unwrap();
    let db = rusqlite::Connection::open(root.path().join("sessions.db")).unwrap();
    let opened: i64 = db
        .query_row(
            "SELECT opened FROM sessions WHERE id=?",
            [&session.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        opened > 0,
        "a recovered session must regain its stored recency"
    );
}

#[test]
fn wal_without_shared_memory_remains_readable_and_selectable() {
    let root = tempfile::tempdir().unwrap();
    let session = select(root.path(), None, true).unwrap();
    let path = session.data_dir.join("squad.db");
    let wal = session.data_dir.join("squad.db-wal");
    let shm = session.data_dir.join("squad.db-shm");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE wal_probe(value INTEGER); INSERT INTO wal_probe VALUES(42);").unwrap();
    let base = std::fs::read(&path).unwrap();
    let pending = std::fs::read(&wal).unwrap();
    assert!(!pending.is_empty());
    drop(db);
    std::fs::write(&path, base).unwrap();
    std::fs::write(&wal, pending).unwrap();
    if shm.exists() {
        std::fs::remove_file(&shm).unwrap();
    }
    // Exercise the review's original read-only path on this bundled SQLite.
    let readonly = squad_cli::export::open_readonly(&session.data_dir).unwrap();
    assert_eq!(
        readonly
            .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert_eq!(
        readonly
            .query_row("SELECT value FROM wal_probe", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        42
    );
    drop(readonly);
    if shm.exists() {
        std::fs::remove_file(&shm).unwrap();
    }
    select(root.path(), Some(&session.id), false).unwrap();
    let readonly = squad_cli::export::open_readonly(&session.data_dir).unwrap();
    assert_eq!(
        readonly
            .query_row("SELECT value FROM wal_probe", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        42
    );
}
