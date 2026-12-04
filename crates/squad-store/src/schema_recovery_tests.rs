use super::*;
use std::path::{Path, PathBuf};

fn fixture(version: i64) -> (tempfile::TempDir, PathBuf, Connection) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let mut db = crate::open(&path).unwrap();
    // Build a genuine historical schema, independently of CURRENT_VERSION.
    migrate_with(&mut db, version, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).unwrap();
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA wal_autocheckpoint=0;
        CREATE TABLE recovery_proof(value TEXT,payload BLOB);
        INSERT INTO recovery_proof VALUES ('keep before upgrade',zeroblob(1048576));
        CREATE VIEW recovery_view AS SELECT value FROM recovery_proof;
        INSERT INTO spend_daily VALUES ('2026-12-04',42,900,1);
        INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,outcome,unresolved)
            VALUES ('01900000-0000-7000-8000-000000000002',1,1,'member','member','receipt','test/model','2026-12-04','2026-12-04T00:00:00Z','unknown',1);
        INSERT INTO reservations(reservation_id,epoch,work_id,attempt,amount_usd,unresolved,day,amount_micros)
            VALUES ('hold',1,'01900000-0000-7000-8000-000000000002',1,0.0009,1,'2026-12-04',900);").unwrap();
    assert!(
        std::fs::metadata(path.with_file_name("squad.db-wal"))
            .unwrap()
            .len()
            > 0
    );
    (root, path, db)
}
fn copies(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".recovery-v")
        })
        .collect()
}
fn assert_copy(path: &Path, version: i64, count: i64) {
    let isolated = tempfile::tempdir().unwrap();
    let standalone = isolated.path().join("copy.db");
    std::fs::copy(path, &standalone).unwrap();
    let db = Connection::open(&standalone).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        version
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM recovery_proof", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        count
    );
    assert_eq!(
        db.query_row("SELECT value FROM recovery_view LIMIT 1", [], |row| row
            .get::<_, String>(
            0
        ))
        .unwrap(),
        "keep before upgrade"
    );
    assert_eq!(
        db.query_row("SELECT reserved_micros FROM spend_daily", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        900
    );
    assert_eq!(
        db.query_row("SELECT provider_request_id FROM attempts", [], |row| row
            .get::<_, String>(
            0
        ))
        .unwrap(),
        "receipt"
    );
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
fn future() -> Vec<(i64, &'static str)> {
    let mut catalog = NUMBERED_MIGRATIONS.to_vec();
    // Keep this runner contract test independent of the billing owner's actual
    // 0028 contents; their populated-27 test exercises that migration itself.
    catalog.retain(|(version, _)| *version != 28);
    catalog.push((28,"ALTER TABLE recovery_proof ADD COLUMN upgraded INTEGER; UPDATE recovery_proof SET value='upgraded';"));
    catalog
}

#[test]
fn upgrading_a_populated_store_keeps_a_standalone_pre_migration_copy() {
    let (root, _, mut db) = fixture(26);
    migrate_with(&mut db, 27, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).unwrap();
    let saved = copies(root.path());
    assert_eq!(saved.len(), 1);
    assert!(
        saved[0]
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains(".recovery-v26-before-v27-")
    );
    assert_copy(&saved[0], 26, 1);
}

#[test]
fn v27_copy_is_durable_before_the_first_v28_statement() {
    let (root, _, mut db) = fixture(27);
    let mut observed = false;
    migrate_with(&mut db, 28, &future(), &mut |stage, version| {
        if stage == "before_migration" && version == 28 {
            let saved = copies(root.path());
            assert_eq!(saved.len(), 1);
            assert_copy(&saved[0], 27, 1);
            observed = true;
        }
        Ok(())
    })
    .unwrap();
    assert!(observed);
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        28
    );
    assert_eq!(
        db.query_row("SELECT value FROM recovery_proof", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        "upgraded"
    );
    assert_copy(&copies(root.path())[0], 27, 1);
}

#[test]
fn failure_at_each_copy_and_upgrade_boundary_keeps_old_or_committed_state() {
    for stop in [
        "copy_created",
        "copy_chunk",
        "copy_complete",
        "copy_file_synced",
        "copy_published",
        "copy_directory_synced",
        "before_migration",
        "after_migration",
        "before_commit",
        "committed",
    ] {
        let (root, _, mut db) = fixture(27);
        assert!(
            migrate_with(&mut db, 28, &future(), &mut |stage, _| {
                if stage == stop {
                    Err(rusqlite::Error::InvalidQuery)
                } else {
                    Ok(())
                }
            })
            .is_err(),
            "{stop}"
        );
        let committed = stop == "committed";
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            if committed { 28 } else { 27 },
            "{stop}"
        );
        assert_eq!(
            db.query_row("SELECT value FROM recovery_proof", [], |row| row
                .get::<_, String>(0))
                .unwrap(),
            if committed {
                "upgraded"
            } else {
                "keep before upgrade"
            },
            "{stop}"
        );
        assert_eq!(
            db.query_row("PRAGMA foreign_keys", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            1,
            "{stop}"
        );
        let published = matches!(
            stop,
            "copy_published"
                | "copy_directory_synced"
                | "before_migration"
                | "after_migration"
                | "before_commit"
                | "committed"
        );
        let saved = copies(root.path());
        assert_eq!(saved.len(), usize::from(published), "{stop}");
        for path in saved {
            assert_copy(&path, 27, 1);
        }
    }
}

#[test]
fn failed_upgrade_retry_keeps_both_snapshots_without_overwriting() {
    let (root, _, mut db) = fixture(27);
    assert!(
        migrate_with(&mut db, 28, &future(), &mut |stage, _| {
            if stage == "after_migration" {
                Err(rusqlite::Error::InvalidQuery)
            } else {
                Ok(())
            }
        })
        .is_err()
    );
    let first = copies(root.path()).pop().unwrap();
    let original = std::fs::read(&first).unwrap();
    db.execute(
        "INSERT INTO recovery_proof(value) VALUES ('new committed row')",
        [],
    )
    .unwrap();
    migrate_with(&mut db, 28, &future(), &mut |_, _| Ok(())).unwrap();
    let saved = copies(root.path());
    assert_eq!(saved.len(), 2);
    assert_eq!(std::fs::read(&first).unwrap(), original);
    let second = saved.into_iter().find(|path| path != &first).unwrap();
    assert_copy(&first, 27, 1);
    assert_copy(&second, 27, 2);
}

#[test]
fn writer_uses_the_copy_hook_before_seeding_or_migrating() {
    let (root, path, db) = fixture(26);
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM room_meta", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    drop(db);
    let store = crate::Store::open(&path).unwrap();
    store.close();
    let saved = copies(root.path());
    assert_eq!(saved.len(), 1);
    assert_copy(&saved[0], 26, 1);
    let copy = Connection::open(&saved[0]).unwrap();
    assert_eq!(
        copy.query_row("SELECT COUNT(*) FROM room_meta", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn current_new_and_memory_stores_do_not_get_recovery_files() {
    let (root, _, mut db) = fixture(27);
    migrate_with(&mut db, 27, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).unwrap();
    assert!(copies(root.path()).is_empty());
    let mut memory = Connection::open_in_memory().unwrap();
    migrate_with(&mut memory, 27, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).unwrap();
    migrate_with(
        &mut memory,
        28,
        &[(28, "CREATE TABLE future(value TEXT)")],
        &mut |_, _| Ok(()),
    )
    .unwrap();
    assert!(copies(root.path()).is_empty());
    assert!(migrate_with(&mut memory, 27, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).is_err());
}

#[test]
fn every_numbered_sql_file_is_embedded_without_a_runner_table_edit() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "sql") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let version: i64 = stem.split('_').next().unwrap().parse().unwrap();
        assert_eq!(
            migration_sql(version, NUMBERED_MIGRATIONS).unwrap(),
            std::fs::read_to_string(path).unwrap()
        );
    }
}
