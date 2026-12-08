#[path = "../../squad-store/tests/fixtures/v0_9_0_beta_1_schema.rs"]
#[expect(
    dead_code,
    reason = "Frozen beta schema fixture also includes an unrelated contest validator"
)]
mod published_beta;

#[test]
fn rename_upgrades_a_real_published_v26_store() {
    let root = tempfile::tempdir().unwrap();
    let session = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let mut db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    published_beta::migrate(&mut db).unwrap();
    db.execute(
        "INSERT INTO spend_daily VALUES ('2026-12-04', 1234567, 0, 0)",
        [],
    )
    .unwrap();
    drop(db);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .current_dir(root.path())
        .stdin(std::process::Stdio::null())
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.path())
        .args([
            "sessions",
            "rename",
            &session.id.to_uppercase(),
            "  Project notes λ  ",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        output.stderr.is_empty(),
        "machine-readable rename leaked migration progress: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Project notes λ"));
    squad_cli::sessions::rename(
        root.path(),
        &session.id.to_uppercase(),
        "  Project notes λ  ",
    )
    .unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    assert_eq!(
        db.query_row("SELECT name FROM session_lifecycle", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        "Project notes λ"
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        28
    );
    assert_eq!(
        db.query_row("SELECT spent_micros FROM spend_daily", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1234567
    );
}

#[test]
fn rename_recovers_a_relabelled_v26_store_with_existing_admission_tables() {
    let root = tempfile::tempdir().unwrap();
    let session = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let mut db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute_batch(
        "ALTER TABLE attempts DROP COLUMN settled_cost_micros;
        DROP INDEX tournament_work_slot;
        CREATE UNIQUE INDEX tournament_work_slot ON work(contest_id,round,replay,target)
          WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;
        DROP TABLE session_lifecycle; PRAGMA user_version=26;",
    )
    .unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_runs", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    drop(db);
    squad_cli::sessions::rename(
        root.path(),
        &session.id.to_uppercase(),
        "  Project notes λ  ",
    )
    .unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        28
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_runs", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT name FROM session_lifecycle", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        "Project notes λ"
    );
}
