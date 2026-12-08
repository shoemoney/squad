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
