//! Offline command and storage lifecycle contracts; no provider calls.
use std::path::Path;
use std::process::{Command, Output};

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", root)
        .env("PATH", "/usr/bin:/bin")
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .args(args)
        .output()
        .unwrap()
}
fn create(root: &Path) -> squad_cli::sessions::Session {
    let session = squad_cli::sessions::select(&root.join("data"), None, true).unwrap();
    let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    session
}

#[test]
fn abandoned_start_cleanup_keeps_a_copied_empty_store_and_saved_files() {
    let root = tempfile::tempdir().unwrap();
    let donor_root = tempfile::tempdir().unwrap();
    // Selection alone leaves only session_meta, exactly the empty-start shape
    // that discovery is allowed to discard for its own matching identity.
    let donor = squad_cli::sessions::select(&donor_root.path().join("data"), None, true).unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let copied = root.path().join("data/sessions").join(&id);
    std::fs::create_dir_all(&copied).unwrap();
    let db = copied.join("squad.db");
    std::fs::copy(donor.data_dir.join("squad.db"), &db).unwrap();
    std::fs::write(copied.join(".startup-pending"), []).unwrap();
    let canary = copied.join("saved-result.md");
    std::fs::write(&canary, "keep this copied saved result").unwrap();
    let before = std::fs::read(&db).unwrap();
    for interactive in [false, true] {
        let error = squad_cli::sessions::select(&root.path().join("data"), Some(&id), interactive)
            .unwrap_err();
        assert!(error.message.contains("persisted session identity"));
        assert_eq!(std::fs::read(&db).unwrap(), before);
        assert_eq!(
            std::fs::read_to_string(&canary).unwrap(),
            "keep this copied saved result"
        );
        assert!(copied.join(".startup-pending").is_file());
        assert!(!copied.join(".startup.lock").exists());
    }
}

fn identity_copy_refusal(copy_directory: bool) {
    let root = tempfile::tempdir().unwrap();
    let donor_root = tempfile::tempdir().unwrap();
    let donor = create(donor_root.path());
    let db = squad_store::open(donor.data_dir.join("squad.db")).unwrap();
    db.execute_batch("CREATE TABLE protected_payload(value TEXT); INSERT INTO protected_payload VALUES ('keep copied conversation'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',12345,0,0);").unwrap();
    drop(db);
    let selected = if copy_directory {
        let id = uuid::Uuid::new_v4().to_string();
        std::fs::create_dir_all(root.path().join("data/sessions").join(&id)).unwrap();
        squad_cli::sessions::Session {
            data_dir: root.path().join("data/sessions").join(&id),
            id,
            notices: Vec::new(),
        }
    } else {
        create(root.path())
    };
    let path = selected.data_dir.join("squad.db");
    std::fs::copy(donor.data_dir.join("squad.db"), &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    for interactive in [false, true] {
        let error =
            squad_cli::sessions::select(&root.path().join("data"), Some(&selected.id), interactive)
                .unwrap_err();
        assert!(error.message.contains("persisted session identity"));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    assert!(
        squad_cli::sessions::rename(&root.path().join("data"), &selected.id, "Must not change")
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    for with_files in [false, true] {
        assert!(
            squad_cli::sessions::delete(&root.path().join("data"), &selected.id, with_files)
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!selected.data_dir.join(".deleted").exists());
        assert!(
            !root
                .path()
                .join("data/deleted-sessions")
                .join(&selected.id)
                .exists()
        );
    }
    let db = squad_cli::export::open_readonly(&selected.data_dir).unwrap();
    assert_eq!(
        db.query_row("SELECT id FROM session_meta", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        donor.id
    );
    assert_eq!(
        db.query_row("SELECT value FROM protected_payload", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        "keep copied conversation"
    );
    assert_eq!(
        db.query_row("SELECT spent_micros FROM spend_daily", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        12345
    );
}

#[test]
fn copied_directory_identity_is_refused_before_metadata_or_retirement() {
    identity_copy_refusal(true);
}

#[test]
fn copied_database_identity_is_refused_before_metadata_or_retirement() {
    identity_copy_refusal(false);
}

#[test]
fn failed_scrub_releases_only_its_uncommitted_receipt() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    db.execute_batch("CREATE TABLE protected_payload(value TEXT); INSERT INTO protected_payload VALUES ('keep'); CREATE TRIGGER refuse_retirement BEFORE DELETE ON protected_payload BEGIN SELECT RAISE(ABORT,'fixture scrub failure'); END; INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',12345,0,0);").unwrap();
    drop(db);
    assert!(squad_cli::sessions::delete(&root.path().join("data"), &session.id, true).is_err());
    assert!(!session.data_dir.join(".deleted").exists());
    let db = squad_cli::export::open_readonly(&session.data_dir).unwrap();
    assert_eq!(
        db.query_row("SELECT value FROM protected_payload", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        "keep"
    );
    assert_eq!(
        db.query_row("SELECT spent_micros FROM spend_daily", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        12345
    );
    assert!(!squad_store::session_lifecycle::is_deleted(
        &session.data_dir
    ));
    drop(db);
    assert_eq!(
        squad_cli::sessions::list(&root.path().join("data"))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn preexisting_precommit_receipt_stays_live_and_is_never_reclaimed() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let receipt = session.data_dir.join(".deleted");
    let pending = format!(
        "{}{}\n",
        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
        uuid::Uuid::new_v4()
    );
    std::fs::write(&receipt, &pending).unwrap();
    assert!(!squad_store::session_lifecycle::is_deleted(
        &session.data_dir
    ));
    assert_eq!(
        squad_cli::sessions::list(&root.path().join("data"))
            .unwrap()
            .len(),
        1
    );
    let lease =
        squad_store::room_lock::RoomLock::acquire(&session.data_dir.join("main.lock")).unwrap();
    assert!(squad_cli::sessions::delete(&root.path().join("data"), &session.id, false).is_err());
    assert_eq!(std::fs::read_to_string(&receipt).unwrap(), pending);
    drop(lease);
    let error =
        squad_cli::sessions::delete(&root.path().join("data"), &session.id, false).unwrap_err();
    assert_eq!(error.code, squad_protocol::ErrorCode::UNAVAILABLE);
    assert_eq!(std::fs::read_to_string(&receipt).unwrap(), pending);
    assert!(session.data_dir.join("squad.db").is_file());
    assert!(!squad_store::session_lifecycle::is_deleted(
        &session.data_dir
    ));
    assert!(error.message.contains("Keep data (recommended):"));
    assert!(error.message.contains("Recover:"));
}
#[test]
fn headless_rename_delete_keep_files_and_spend_without_touching_other_sessions() {
    let root = tempfile::tempdir().unwrap();
    let first = create(root.path());
    let second = create(root.path());
    let db = squad_store::open(first.data_dir.join("squad.db")).unwrap();
    db.execute_batch("ALTER TABLE attempts DROP COLUMN settled_cost_micros; DROP TABLE session_lifecycle; PRAGMA user_version=26;")
        .unwrap();
    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'original','main',1,1,'user.message','request','me','[\"me\"]','{\"text\":\"Original question\"}','2026-12-03T00:00:00Z','2026-12-03T00:00:00Z',1,0,1)", []).unwrap();
    db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',12345,0,0)", []).unwrap();
    drop(db);
    std::fs::write(first.data_dir.join("result.md"), "saved result").unwrap();
    std::fs::write(
        second.data_dir.join("owned-result.md"),
        "remove only with --with-files",
    )
    .unwrap();
    std::fs::write(root.path().join("export.md"), "external result").unwrap();
    let prefix = squad_cli::sessions::short_id(&first.id, &[first.id.clone(), second.id.clone()]);
    let renamed = cli(
        root.path(),
        &["sessions", "rename", &prefix, "New name λ", "--json"],
    );
    assert!(
        renamed.status.success(),
        "{}",
        String::from_utf8_lossy(&renamed.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&renamed.stdout).unwrap()["type"],
        "session.updated"
    );
    let quiet = cli(
        root.path(),
        &["sessions", "rename", &first.id, "New name λ", "--quiet"],
    );
    assert!(quiet.status.success());
    assert!(quiet.stdout.is_empty());
    let unchanged = rusqlite::Connection::open(first.data_dir.join("squad.db")).unwrap();
    assert_eq!(
        unchanged
            .query_row("SELECT payload FROM events WHERE id='original'", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
        "{\"text\":\"Original question\"}"
    );
    drop(unchanged);
    for args in [
        vec!["sessions", "--json"],
        vec!["sessions", "list", "--json"],
    ] {
        let listed = cli(root.path(), &args);
        assert!(listed.status.success());
        let json: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
        assert!(
            json["sessions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == first.id && s["name"] == "New name λ")
        );
    }
    assert_eq!(
        cli(root.path(), &["sessions", "rename", &first.id, "  "])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        cli(root.path(), &["sessions", "delete", &first.id])
            .status
            .code(),
        Some(2)
    );
    let deleted = cli(
        root.path(),
        &["sessions", "delete", &first.id, "--yes", "--json"],
    );
    assert!(
        deleted.status.success(),
        "{}",
        String::from_utf8_lossy(&deleted.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(first.data_dir.join("result.md")).unwrap(),
        "saved result"
    );
    assert!(!first.data_dir.join("squad.db").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let receipt = std::fs::metadata(first.data_dir.join(".deleted")).unwrap();
        assert_eq!(receipt.permissions().mode() & 0o777, 0o600);
        let retained = std::fs::metadata(
            root.path()
                .join("data/deleted-sessions")
                .join(&first.id)
                .join("ledger.db"),
        )
        .unwrap();
        assert_eq!(retained.permissions().mode() & 0o777, 0o600);
        assert_eq!(
            retained.nlink(),
            1,
            "retirement must finish unlinking the original ledger"
        );
    }
    let ledger = rusqlite::Connection::open(
        root.path()
            .join("data/deleted-sessions")
            .join(&first.id)
            .join("ledger.db"),
    )
    .unwrap();
    assert_eq!(
        ledger
            .query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        12345
    );
    assert_eq!(
        ledger
            .query_row("SELECT COUNT(*) FROM session_meta", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    std::fs::remove_file(root.path().join("data/sessions.db")).unwrap();
    let rows = squad_cli::sessions::list(&root.path().join("data")).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, second.id);
    assert_eq!(
        cli(root.path(), &["-r", &first.id, "export", "room"])
            .status
            .code(),
        Some(4)
    );
    assert_eq!(
        cli(root.path(), &["sessions", "rename", &first.id, "Gone"])
            .status
            .code(),
        Some(4)
    );
    assert_eq!(
        cli(root.path(), &["sessions", "delete", &first.id, "--yes"])
            .status
            .code(),
        Some(4)
    );
    assert_eq!(
        cli(root.path(), &["-r", &first.id, "mcp"]).status.code(),
        Some(4)
    );
    assert!(
        cli(
            root.path(),
            &["sessions", "delete", &second.id, "--yes", "--with-files"]
        )
        .status
        .success()
    );
    assert!(!second.data_dir.exists());
    assert_eq!(
        std::fs::read_to_string(root.path().join("export.md")).unwrap(),
        "external result"
    );
    assert!(
        squad_cli::sessions::list(&root.path().join("data"))
            .unwrap()
            .is_empty()
    );
    assert_ne!(create(root.path()).id, first.id);
}
#[test]
fn unknown_ambiguous_short_prefix_and_busy_room_are_refused() {
    let root = tempfile::tempdir().unwrap();
    let first = create(root.path());
    let second = create(root.path());
    // UUID v7's eight-character timestamp prefix changes every 65 seconds.
    // Build an explicit collision so this contract never depends on the clock.
    let mut second_id = first.id.clone();
    second_id.pop();
    second_id.push(if first.id.ends_with('0') { '1' } else { '0' });
    let second_dir = root.path().join("data/sessions").join(&second_id);
    std::fs::rename(&second.data_dir, &second_dir).unwrap();
    let db = rusqlite::Connection::open(second_dir.join("squad.db")).unwrap();
    db.execute("UPDATE session_meta SET id=?", [&second_id])
        .unwrap();
    drop(db);
    for (id, reason) in [
        ("", "No session id supplied"),
        ("missing-session", "No such session"),
        (&first.id[..8], "Ambiguous session"),
        (&first.id[..3], "at least 8"),
    ] {
        let out = cli(root.path(), &["sessions", "rename", id, "Oops", "--json"]);
        assert_eq!(
            out.status.code(),
            Some(4),
            "id={id:?}, expected={reason}, stdout={}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(String::from_utf8_lossy(&out.stdout).contains(reason));
    }
    assert_eq!(
        cli(root.path(), &["sessions", "delete", "", "--yes"])
            .status
            .code(),
        Some(4)
    );
    let _lock =
        squad_store::room_lock::RoomLock::acquire(&first.data_dir.join("main.lock")).unwrap();
    let out = cli(root.path(), &["sessions", "delete", &first.id, "--yes"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Close it before deleting"));
    assert!(first.data_dir.join("squad.db").exists());
}
#[test]
fn committed_tombstone_stays_hidden_after_interrupted_cleanup() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    squad_store::session_lifecycle::delete(&mut db).unwrap();
    drop(db);
    assert!(
        squad_cli::sessions::list(&root.path().join("data"))
            .unwrap()
            .is_empty()
    );
    assert!(
        squad_cli::sessions::select(&root.path().join("data"), Some(&session.id), false).is_err()
    );
}

#[test]
fn picker_mode_comes_from_contest_kind_and_returns_to_chat() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'mode','main',1,1,'contest.setup','request','system','[\"me\"]','{\"kind\":\"forge\"}','2026-12-03T00:00:00Z','2026-12-03T00:00:00Z',1,0,1)", []).unwrap();
    assert_eq!(
        squad_cli::sessions::list(&root.path().join("data")).unwrap()[0].mode,
        "forge"
    );
    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(2,'chat','main',1,1,'user.message','request','me','[\"me\"]','{\"text\":\"Back to chat\"}','2026-12-03T00:00:00Z','2026-12-03T00:00:00Z',2,0,1)", []).unwrap();
    assert_eq!(
        squad_cli::sessions::list(&root.path().join("data")).unwrap()[0].mode,
        "chat"
    );
}

#[tokio::test]
async fn stale_selection_cannot_recreate_a_deleted_room() {
    for with_files in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let session = create(root.path());
        let config = squad_protocol::SquadConfig::load_with_env(
            &squad_protocol::config::LoadOptions {
                env_file: Some("/dev/null".into()),
                data_dir: Some(session.data_dir.clone()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: session.data_dir.clone(),
            },
            &std::collections::BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                ("SQUAD_MODEL_A".into(), "fixture/member0".into()),
                ("SQUAD_JUDGE_MODEL".into(), "fixture/judge".into()),
            ]),
        )
        .unwrap();
        squad_cli::sessions::delete(&root.path().join("data"), &session.id, with_files).unwrap();
        // Reproduce the selection/open gap deterministically. Any request to
        // this closed local port would fail; retirement must precede resolution.
        let client = squad_agents::openrouter::OpenRouterClient::new(
            "http://127.0.0.1:9/api/v1/",
            "fixture-key",
        )
        .unwrap();
        let result = squad_core::room::RoomHandle::open_with_client(
            config,
            "main",
            squad_protocol::OpenMode::OneShot,
            client,
        )
        .await;
        let error = match result {
            Err(error) => error,
            Ok(room) => {
                room.shutdown().await.unwrap();
                panic!("retired session reopened");
            }
        };
        assert_eq!(error.code, squad_protocol::ErrorCode::SESSION_NOT_FOUND);
        assert!(!session.data_dir.join("squad.db").exists());
    }
}

#[test]
fn held_export_reader_cannot_make_retirement_discard_uncheckpointed_ledger() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',56789,0,0)",[]).unwrap();
    let reader = rusqlite::Connection::open_with_flags(
        session.data_dir.join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    reader.execute_batch("BEGIN").unwrap();
    assert_eq!(
        reader
            .query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        56789
    );
    let error =
        squad_cli::sessions::delete(&root.path().join("data"), &session.id, true).unwrap_err();
    assert!(
        error
            .message
            .contains("ledger cleanup is waiting for readers")
    );
    assert!(session.data_dir.join("squad.db").exists());
    assert!(
        !root
            .path()
            .join("data/deleted-sessions")
            .join(&session.id)
            .join("ledger.db")
            .exists()
    );
    let current = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    assert_eq!(
        current
            .query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        current
            .query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        56789
    );
    reader.execute_batch("COMMIT").unwrap();
    assert!(
        squad_cli::sessions::list(&root.path().join("data"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn mutators_preserve_session_data_when_writer_metadata_is_invalid() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let marker = root.path().join("data/writer-version.json");
    std::fs::write(&marker, "invalid marker").unwrap();
    for args in [
        vec!["sessions", "rename", &session.id, "Changed"],
        vec!["sessions", "delete", &session.id, "--yes"],
    ] {
        let out = cli(root.path(), &args);
        assert_eq!(out.status.code(), Some(4));
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("Could not save data directory writer version")
        );
        assert!(session.data_dir.join("squad.db").exists());
    }
    assert_eq!(std::fs::read_to_string(marker).unwrap(), "invalid marker");
    let rows = squad_cli::sessions::list(&root.path().join("data")).unwrap();
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].name, "Changed");
}

#[test]
fn session_command_help_and_versions_are_offline_without_allocating_data() {
    let root = tempfile::tempdir().unwrap();
    for command in ["list", "rename", "delete"] {
        for flag in ["--help", "--version"] {
            let out = cli(root.path(), &["sessions", command, flag]);
            assert!(
                out.status.success(),
                "{command} {flag}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(!out.stdout.is_empty());
            assert!(!root.path().join("data").exists());
        }
    }
}
#[test]
fn json_delete_never_prompts_on_a_terminal() {
    use portable_pty::{CommandBuilder, PtySize, native_pty_system};
    use std::io::Read;
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
    command.env_clear();
    command.env("HOME", root.path());
    command.env("PATH", "/usr/bin:/bin");
    command.env("TERM", "xterm-256color");
    command.cwd(root.path());
    command.args(["--env-file", "/dev/null", "--data-dir"]);
    command.arg(root.path().join("data"));
    command.args(["sessions", "delete", &session.id, "--json"]);
    let mut child = pair.slave.spawn_command(command).unwrap();
    let mut reader = pair.master.try_clone_reader().unwrap();
    let capture = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = reader.read_to_end(&mut bytes);
        bytes
    });
    drop(pair.slave);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("JSON deletion waited for terminal confirmation");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    assert_eq!(status.exit_code(), 2);
    let bytes = capture.join().unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("--yes"), "{text:?}");
    assert!(!text.contains("Type delete to confirm"));
    assert!(session.data_dir.join("squad.db").exists());
}

#[cfg(unix)]
mod containment {
    use super::*;
    use std::os::unix::fs::symlink;

    fn seed(session: &squad_cli::sessions::Session) {
        let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'kept','main',1,1,'user.message','request','me','[\"me\"]','{\"text\":\"Keep this conversation\"}','2026-12-03T00:00:00Z','2026-12-03T00:00:00Z',1,0,1)", []).unwrap();
        db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',12345,0,0)", []).unwrap();
    }

    fn intact(session: &squad_cli::sessions::Session) {
        let db = rusqlite::Connection::open_with_flags(
            session.data_dir.join("squad.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the original session database must remain in place");
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM events WHERE id='kept'", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            db.query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            12345
        );
        assert_eq!(
            db.query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            db.query_row("SELECT name FROM session_lifecycle", [], |r| r
                .get::<_, Option<String>>(0))
                .unwrap(),
            None
        );
    }

    #[test]
    fn deletion_refuses_session_directory_alias() {
        let root = tempfile::tempdir().unwrap();
        let victim = create(root.path());
        seed(&victim);
        let alias = uuid::Uuid::new_v4().to_string();
        symlink(
            &victim.data_dir,
            root.path().join("data/sessions").join(&alias),
        )
        .unwrap();
        let result = squad_cli::sessions::delete(&root.path().join("data"), &alias, true);
        intact(&victim);
        assert!(
            result.is_err(),
            "a directory alias must not authorize deletion"
        );
    }

    #[test]
    fn rename_refuses_session_directory_alias() {
        let root = tempfile::tempdir().unwrap();
        let victim = create(root.path());
        seed(&victim);
        let alias = uuid::Uuid::new_v4().to_string();
        symlink(
            &victim.data_dir,
            root.path().join("data/sessions").join(&alias),
        )
        .unwrap();
        let result =
            squad_cli::sessions::rename(&root.path().join("data"), &alias, "Changed through alias");
        intact(&victim);
        assert!(
            result.is_err(),
            "a directory alias must not authorize rename"
        );
    }

    fn database_alias(hard_link: bool) {
        let root = tempfile::tempdir().unwrap();
        let victim = create(root.path());
        seed(&victim);
        let alias = create(root.path());
        let path = alias.data_dir.join("squad.db");
        std::fs::remove_file(&path).unwrap();
        if hard_link {
            std::fs::hard_link(victim.data_dir.join("squad.db"), &path).unwrap();
        } else {
            symlink(victim.data_dir.join("squad.db"), &path).unwrap();
        }
        let result = squad_cli::sessions::delete(&root.path().join("data"), &alias.id, false);
        intact(&victim);
        assert!(
            result.is_err(),
            "a database alias must not authorize deletion"
        );
    }

    #[test]
    fn deletion_refuses_database_symlink() {
        database_alias(false);
    }

    #[test]
    fn deletion_refuses_database_hard_link() {
        database_alias(true);
    }

    #[test]
    fn deletion_refuses_dangling_receipt_alias_before_scrubbing() {
        let root = tempfile::tempdir().unwrap();
        let session = create(root.path());
        seed(&session);
        let outside = root.path().join("outside-receipt");
        symlink(&outside, session.data_dir.join(".deleted")).unwrap();
        let result = squad_cli::sessions::delete(&root.path().join("data"), &session.id, false);
        assert!(
            !outside.exists(),
            "the receipt alias created an outside file"
        );
        intact(&session);
        assert!(result.is_err());
    }

    #[test]
    fn deletion_refuses_archive_directory_alias() {
        let root = tempfile::tempdir().unwrap();
        let session = create(root.path());
        seed(&session);
        let outside = root.path().join("outside-archive");
        std::fs::create_dir(&outside).unwrap();
        symlink(&outside, root.path().join("data/deleted-sessions")).unwrap();
        let result = squad_cli::sessions::delete(&root.path().join("data"), &session.id, false);
        intact(&session);
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
        assert!(result.is_err());
    }

    #[test]
    fn destructive_confirmation_sanitizes_filesystem_text() {
        use portable_pty::{CommandBuilder, PtySize, native_pty_system};
        use std::io::{Read, Write};
        let root = tempfile::Builder::new()
            .prefix("confirm-\u{1b}[2J-\u{202e}path-")
            .tempdir()
            .unwrap();
        let session = create(root.path());
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
        command.env_clear();
        command.env("HOME", root.path());
        command.env("PATH", "/usr/bin:/bin");
        command.env("TERM", "xterm-256color");
        command.env("NO_COLOR", "1");
        command.cwd(root.path());
        command.args(["--env-file", "/dev/null", "--data-dir"]);
        command.arg(root.path().join("data"));
        command.args(["sessions", "delete", &session.id]);
        let mut child = pair.slave.spawn_command(command).unwrap();
        let mut reader = pair.master.try_clone_reader().unwrap();
        let capture = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = reader.read_to_end(&mut bytes);
            bytes
        });
        drop(pair.slave);
        pair.master.take_writer().unwrap().write_all(b"\n").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if std::time::Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("session confirmation did not accept its keep default");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        assert_eq!(status.exit_code(), 0);
        let bytes = capture.join().unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("1. Keep (recommended)")
                && text.contains("2. Delete conversation")
                && text.contains("Enter keeps it"),
            "{text:?}"
        );
        assert!(
            !text.contains('\u{1b}'),
            "terminal escape from filesystem path: {text:?}"
        );
        assert!(
            !text.contains('\u{202e}'),
            "bidi control from filesystem path: {text:?}"
        );
        assert!(session.data_dir.join("squad.db").exists());
    }
}

#[test]
fn interrupted_deletion_commands_restore_or_finish_real_rows_and_files() {
    let token = format!(
        "{}00000000-0000-4000-8000-000000000000\n",
        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT
    );
    for end in [
        0,
        1,
        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT.len(),
        token.len(),
    ] {
        for finish in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let session = create(root.path());
            let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
            db.execute_batch("CREATE TABLE recovery_witness(value TEXT); INSERT INTO recovery_witness VALUES ('original'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2099-01-01',17,0,0);").unwrap();
            drop(db);
            std::fs::write(session.data_dir.join("result.md"), "saved").unwrap();
            std::fs::write(session.data_dir.join(".deleted"), &token.as_bytes()[..end]).unwrap();
            assert_eq!(
                squad_cli::sessions::recovery_entries(&root.path().join("data"))
                    .unwrap()
                    .len(),
                1,
                "prefix {end}"
            );
            let listing = cli(root.path(), &["sessions", "recover-list"]);
            assert!(listing.status.success());
            assert!(
                String::from_utf8_lossy(&listing.stdout).contains(&session.id),
                "prefix {end}: stdout={} stderr={}",
                String::from_utf8_lossy(&listing.stdout),
                String::from_utf8_lossy(&listing.stderr)
            );
            let refused = cli(root.path(), &["sessions", "delete", &session.id, "--yes"]);
            assert!(!refused.status.success());
            let error = String::from_utf8_lossy(&refused.stderr);
            assert_eq!(error.matches("(recommended)").count(), 1, "{error}");
            assert!(!error.contains("Esc:") && !error.contains("then /sessions"));
            assert!(session.data_dir.join("result.md").exists());
            let result = cli(
                root.path(),
                &[
                    "sessions",
                    "recover",
                    &session.id,
                    "--action",
                    if finish { "finish" } else { "restore" },
                ],
            );
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(!String::from_utf8_lossy(&result.stdout).contains("/sessions"));
            if finish {
                assert!(!session.data_dir.exists());
                let ledger = squad_store::open(
                    root.path()
                        .join("data/deleted-sessions")
                        .join(&session.id)
                        .join("ledger.db"),
                )
                .unwrap();
                assert_eq!(
                    ledger
                        .query_row("SELECT count(*) FROM recovery_witness", [], |r| r
                            .get::<_, i64>(0))
                        .unwrap(),
                    0
                );
                assert_eq!(
                    squad_store::accounting::daily(&ledger, "2099-01-01")
                        .unwrap()
                        .spent_micros,
                    17
                );
            } else {
                assert_eq!(
                    std::fs::read_to_string(session.data_dir.join("result.md")).unwrap(),
                    "saved"
                );
                let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                assert_eq!(
                    db.query_row("SELECT count(*) FROM recovery_witness", [], |r| r
                        .get::<_, i64>(0))
                        .unwrap(),
                    1
                );
                assert!(!session.data_dir.join(".deleted").exists());
            }
        }
    }
}

#[test]
fn retired_cleanup_is_visible_in_normal_management_and_both_commands_work() {
    for finish in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let session = create(root.path());
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        std::fs::write(session.data_dir.join("result.md"), "retired saved file").unwrap();
        squad_store::session_lifecycle::delete(&mut db).unwrap();
        drop(db);
        let shown = cli(root.path(), &["sessions"]);
        assert!(shown.status.success());
        let text = String::from_utf8_lossy(&shown.stdout);
        assert!(text.contains("Recovery:") && text.contains(&session.id));
        let warning = "Deleted conversation text cannot be recovered.";
        assert!(text.find(warning).unwrap() < text.find("Restore (recommended)").unwrap());
        let recovery_list = cli(root.path(), &["sessions", "recover-list"]);
        let recovery_text = String::from_utf8_lossy(&recovery_list.stdout);
        assert!(
            recovery_text.find(warning).unwrap() < recovery_text.find("--action restore").unwrap()
        );
        let help = cli(root.path(), &["sessions", "recover", "--help"]);
        assert!(String::from_utf8_lossy(&help.stdout).contains(warning.trim_end_matches('.')));

        let json = cli(root.path(), &["sessions", "--json"]);
        let rows: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
        assert_eq!(rows["recovery"][0]["id"], session.id);
        let result = cli(
            root.path(),
            &[
                "sessions",
                "recover",
                &session.id,
                "--action",
                if finish { "finish" } else { "restore" },
            ],
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("Done (recommended)"));
        if finish {
            assert!(!session.data_dir.exists());
        } else {
            let rows = squad_cli::sessions::list(&root.path().join("data")).unwrap();
            let restored = rows.iter().find(|r| r.id != session.id).unwrap();
            assert_eq!(
                std::fs::read_to_string(
                    root.path()
                        .join("data/sessions")
                        .join(&restored.id)
                        .join("result.md")
                )
                .unwrap(),
                "retired saved file"
            );
        }
    }
}

#[test]
fn restore_new_command_replaces_a_retired_partial_destination_without_moving_into_it() {
    let root = tempfile::tempdir().unwrap();
    let old = create(root.path());
    let data = root.path().join("data");
    let partial = squad_cli::sessions::select(&data, None, true).unwrap();
    squad_cli::sessions::rename(
        &data,
        &partial.id,
        "Recovery destination (files may be incomplete)",
    )
    .unwrap();
    std::fs::write(partial.data_dir.join(".restore-origin"), &old.id).unwrap();
    std::fs::write(partial.data_dir.join("already-moved.md"), "first file").unwrap();
    std::fs::write(old.data_dir.join("remaining.md"), "second file").unwrap();
    std::fs::write(old.data_dir.join(".restore-destination"), &partial.id).unwrap();
    let mut db = squad_store::open(old.data_dir.join("squad.db")).unwrap();
    squad_store::session_lifecycle::delete(&mut db).unwrap();
    drop(db);
    squad_cli::sessions::delete(&data, &partial.id, false).unwrap();
    let refused = cli(
        root.path(),
        &["sessions", "recover", &old.id, "--action", "restore"],
    );
    assert!(!refused.status.success());
    let error = String::from_utf8_lossy(&refused.stderr);
    assert!(error.contains("--action restore-new") && error.contains("(recommended)"));
    assert!(old.data_dir.join("remaining.md").exists());
    assert!(!partial.data_dir.join("remaining.md").exists());
    let result = cli(
        root.path(),
        &["sessions", "recover", &old.id, "--action", "restore-new"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let fresh = std::fs::read_to_string(old.data_dir.join(".restore-destination")).unwrap();
    assert_ne!(fresh, partial.id);
    assert_eq!(
        std::fs::read_to_string(data.join("sessions").join(fresh).join("remaining.md")).unwrap(),
        "second file"
    );
    assert_eq!(
        std::fs::read_to_string(partial.data_dir.join("already-moved.md")).unwrap(),
        "first file"
    );
    assert!(!partial.data_dir.join("remaining.md").exists());
    assert!(
        !squad_cli::sessions::recovery_entries(&data)
            .unwrap()
            .iter()
            .any(|r| r.id == old.id)
    );
}

#[test]
fn interrupted_session_is_displayed_once() {
    let root = tempfile::tempdir().unwrap();
    let session = create(root.path());
    std::fs::write(
        session.data_dir.join(".deleted"),
        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
    )
    .unwrap();
    let output = cli(root.path(), &["sessions", "--json"]);
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        !value["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == session.id)
    );
    assert_eq!(
        value["recovery"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["id"] == session.id)
            .count(),
        1
    );
    let human = cli(root.path(), &["sessions"]);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&human.stdout),
        String::from_utf8_lossy(&human.stderr)
    );
    assert_eq!(text.matches(&session.id).count(), 1, "{text}");
}
