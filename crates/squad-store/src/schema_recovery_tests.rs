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
        "copy_verified",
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
    assert!(
        store
            .upgrade_notice()
            .unwrap()
            .contains(crate::schema::ROLLBACK_STEPS)
    );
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

#[test]
fn closed_beta_database_recovery_is_byte_for_byte_and_writer_preserves_rows() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let mut db = crate::open(&path).unwrap();
    published_beta::migrate(&mut db).unwrap();
    db.execute_batch("CREATE TABLE recovery_proof(value TEXT,payload BLOB); INSERT INTO recovery_proof VALUES('keep before upgrade',NULL); CREATE VIEW recovery_view AS SELECT value FROM recovery_proof;
        INSERT INTO spend_daily VALUES('2026-12-04',42,900,1);
        INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,outcome,unresolved) VALUES ('01900000-0000-7000-8000-000000000002',1,1,'member','member','receipt','test/model','2026-12-04','2026-12-04T00:00:00Z','unknown',1);
        INSERT INTO reservations(reservation_id,epoch,work_id,attempt,amount_usd,unresolved,day,amount_micros) VALUES ('hold',1,'01900000-0000-7000-8000-000000000002',1,0.0009,1,'2026-12-04',900);
        INSERT INTO room_meta VALUES('main',2,1,2,2,NULL);
        INSERT INTO vars(name,value) VALUES('ROUNDS',10),('GRILL_ROUNDS',2),('CENSUS_PASSES',2);
        INSERT INTO events VALUES(1,'old-message','main',1,1,'user.message','request',NULL,'user','[\"member\"]','{\"text\":\"retain conversation\"}','2026-12-04','2026-12-04',1,0,1);
        INSERT INTO history VALUES(1,'member',1,'old-message','message','user',NULL,'retain conversation','{}',0);").unwrap();
    let names: Vec<String> = db
        .prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let tables: Vec<(String, Vec<String>)> = names
        .into_iter()
        .map(|name| {
            let columns = db
                .prepare(&format!(
                    "PRAGMA table_info(\"{}\")",
                    name.replace('"', "\"\"")
                ))
                .unwrap()
                .query_map([], |row| row.get(1))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap();
            (name, columns)
        })
        .collect();
    let before = table_rows(&db, &tables);
    drop(db);
    let old = std::fs::read(&path).unwrap();
    let store = crate::Store::open(&path).unwrap();
    store.close();
    let saved = copies(root.path());
    assert_eq!(saved.len(), 1);
    assert!(
        std::fs::read(&saved[0]).unwrap() == old,
        "closed beta image must preserve exact old bytes"
    );
    assert_copy(&saved[0], 26, 1);
    let mut restored = Connection::open(&saved[0]).unwrap();
    published_beta::migrate(&mut restored).unwrap();
    assert_eq!(table_rows(&restored, &tables), before);
    let mut db = Connection::open(&path).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        CURRENT_VERSION
    );
    assert_eq!(
        table_rows(&db, &tables),
        before,
        "every existing application row survives writer open"
    );
    let error = published_beta::migrate(&mut db).unwrap_err();
    let message = published_beta_error::StoreError::from(error)
        .at_path(&path)
        .to_string();
    assert_eq!(
        message,
        format!(
            "Storage operation failed: the database could not complete the operation. Keep your draft, check the data directory and reopen the session to retry. [store: {}]",
            path.display()
        )
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        CURRENT_VERSION
    );
    assert_eq!(
        table_rows(&db, &tables),
        before,
        "published beta refuses without damaging application rows"
    );
}

fn table_rows(
    db: &Connection,
    tables: &[(String, Vec<String>)],
) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
    tables
        .iter()
        .map(|(table, columns)| {
            let projection = columns
                .iter()
                .map(|name| format!("\"{}\"", name.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join(",");
            let mut query = db
                .prepare(&format!(
                    "SELECT {projection} FROM \"{}\" ORDER BY rowid",
                    table.replace('"', "\"\"")
                ))
                .unwrap();
            query
                .query_map([], |row| {
                    (0..columns.len()).map(|column| row.get(column)).collect()
                })
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        })
        .collect()
}

#[test]
fn writer_notice_child() {
    let Some(path) = std::env::var_os("SQUAD_UPGRADE_NOTICE_TEST_DB") else {
        return;
    };
    for index in 0..2 {
        let store = crate::Store::open(&path).unwrap();
        if index == 1 {
            store.acknowledge_upgrade_notice().unwrap();
        }
        store.close();
    }
    crate::Store::open(&path).unwrap().close();
}

#[test]
fn writer_replays_upgrade_until_acknowledged_with_recovery_path() {
    let (root, path, db) = fixture(26);
    drop(db);
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "schema::recovery_tests::writer_notice_child",
            "--nocapture",
        ])
        .env("SQUAD_UPGRADE_NOTICE_TEST_DB", &path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let notice = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        notice
            .lines()
            .filter(|line| line.starts_with("Session upgraded "))
            .count(),
        2,
        "{notice}"
    );
    assert!(
        notice.contains(&format!("from saved-data version 26 to {CURRENT_VERSION}")),
        "{notice}"
    );
    assert!(
        notice.contains(copies(root.path())[0].to_str().unwrap()),
        "{notice}"
    );
}

#[test]
fn copy_failure_has_labelled_retry_and_cancel_without_offering_unavailable_read_only_launch() {
    let message = crate::StoreError::from(crate::migration_recovery::failure()).to_string();
    assert!(
        message.contains("Free space and retry (recommended)"),
        "{message}"
    );
    assert!(message.contains("Cancel:"), "{message}");
    assert!(
        message.contains("read-only launch is unavailable"),
        "{message}"
    );
}

#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../tests/fixtures/v0_9_0_beta_1_schema.rs"]
pub(crate) mod published_beta;

#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../tests/fixtures/v0_9_0_beta_1_error.rs"]
mod published_beta_error;

#[test]
fn every_beta_upgrade_checkpoint_failure_preserves_original_bytes() {
    let (_root, path, db) = fixture(26);
    drop(db);
    let mut db = crate::open(&path).unwrap();
    let mut stages = Vec::new();
    migrate_with(&mut db, 27, NUMBERED_MIGRATIONS, &mut |stage, _| {
        stages.push(stage.to_owned());
        Ok(())
    })
    .unwrap();
    for (stop, label) in stages.iter().enumerate() {
        // Once COMMIT succeeds the upgraded state is intentional and the copy
        // is the way back; no implementation can undo a terminated commit.
        if label == "committed" {
            continue;
        }
        let (root, path, db) = fixture(26);
        drop(db);
        let original = std::fs::read(&path).unwrap();
        let mut db = crate::open(&path).unwrap();
        let mut step = 0;
        let result = migrate_with(&mut db, 27, NUMBERED_MIGRATIONS, &mut |_, _| {
            let fail = step == stop;
            step += 1;
            if fail {
                Err(rusqlite::Error::InvalidQuery)
            } else {
                Ok(())
            }
        });
        assert!(result.is_err(), "checkpoint {stop}: {label}");
        drop(db);
        assert!(
            std::fs::read(&path).unwrap() == original,
            "original bytes changed at {stop}: {label}"
        );
        for saved in copies(root.path()) {
            assert!(
                std::fs::read(&saved).unwrap() == original,
                "copy bytes changed at {stop}: {label}"
            );
            assert_copy(&saved, 26, 1);
        }
    }
}

#[cfg(unix)]
#[test]
fn unwritable_beta_folder_refuses_with_recovery_choices_and_unchanged_bytes() {
    use std::os::unix::fs::PermissionsExt;
    let (root, path, db) = fixture(26);
    drop(db);
    let original = std::fs::read(&path).unwrap();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let result = crate::Store::open(&path);
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let message = result
        .err()
        .expect("read-only folder must not upgrade")
        .to_string();
    assert!(
        message.contains("Free space and retry (recommended)"),
        "{message}"
    );
    assert!(message.contains("Cancel:"), "{message}");
    assert!(std::fs::read(&path).unwrap() == original);
}

#[test]
fn actual_schema28_upgrade_takes_one_original_version_copy_before_all_steps() {
    for from in [26, 27] {
        let (root, path, db) = fixture(from);
        drop(db);
        let original = std::fs::read(&path).unwrap();
        let mut db = crate::open(&path).unwrap();
        let mut applied = Vec::new();
        migrate_with(&mut db,28,NUMBERED_MIGRATIONS,&mut |stage,version| {
            if stage=="before_migration" {
                let saved=copies(root.path());
                assert_eq!(saved.len(),1,"one copy before every pending step from {from}");
                assert!(saved[0].file_name().unwrap().to_string_lossy().contains(&format!(".recovery-v{from}-before-v28-")));
                assert!(std::fs::read(&saved[0]).unwrap()==original);
                assert_copy(&saved[0],from,1);
                applied.push(version);
            }
            if stage=="after_migration" {
                // A separate reader must still see the old complete schema,
                // including while step 27 is finished and step 28 is pending.
                let reader=Connection::open(&path).unwrap();
                assert_eq!(reader.query_row("PRAGMA user_version",[],|row|row.get::<_,i64>(0)).unwrap(),from);
                assert_eq!(reader.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='session_lifecycle')",[],|row|row.get::<_,bool>(0)).unwrap(),from>=27);
            }
            Ok(())
        }).unwrap();
        assert_eq!(applied, if from == 26 { vec![27, 28] } else { vec![28] });
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            28
        );
        assert_eq!(db.query_row("SELECT COUNT(*) FROM pragma_table_info('attempts') WHERE name='settled_cost_micros'",[],|row|row.get::<_,i64>(0)).unwrap(),1);
        assert_eq!(copies(root.path()).len(), 1);
        // An ordinary reopen cannot create a second per-step/reopen image.
        migrate_with(&mut db, 28, NUMBERED_MIGRATIONS, &mut |_, _| Ok(())).unwrap();
        assert_eq!(copies(root.path()).len(), 1);
    }
}

#[test]
fn failure_in_either_actual_pending_step_rolls_back_the_entire_upgrade_run() {
    for from in [26, 27] {
        for (stop, version) in [
            ("before_migration", 27),
            ("after_migration", 27),
            ("before_migration", 28),
            ("after_migration", 28),
            ("before_commit", 28),
        ] {
            if version <= from {
                continue;
            }
            let (root, path, db) = fixture(from);
            drop(db);
            let original = std::fs::read(&path).unwrap();
            let mut db = crate::open(&path).unwrap();
            assert!(
                migrate_with(&mut db, 28, NUMBERED_MIGRATIONS, &mut |stage, next| {
                    if stage == stop && next == version {
                        Err(rusqlite::Error::InvalidQuery)
                    } else {
                        Ok(())
                    }
                })
                .is_err(),
                "{from}: {stop} {version}"
            );
            assert_eq!(
                db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                    .unwrap(),
                from
            );
            assert_eq!(
                db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='session_lifecycle')",
                    [],
                    |row| row.get::<_, bool>(0)
                )
                .unwrap(),
                from >= 27
            );
            assert_eq!(db.query_row("SELECT COUNT(*) FROM pragma_table_info('attempts') WHERE name='settled_cost_micros'",[],|row|row.get::<_,i64>(0)).unwrap(),0);
            drop(db);
            assert!(
                std::fs::read(&path).unwrap() == original,
                "{from}: {stop} {version}"
            );
            let saved = copies(root.path());
            assert_eq!(saved.len(), 1);
            assert!(std::fs::read(&saved[0]).unwrap() == original);
            assert_copy(&saved[0], from, 1);
        }
    }
}

#[test]
fn injected_disk_full_during_recovery_prevents_upgrade() {
    let (_root, path, db) = fixture(26);
    drop(db);
    let original = std::fs::read(&path).unwrap();
    let mut db = crate::open(&path).unwrap();
    let error = migrate_with(&mut db, 28, NUMBERED_MIGRATIONS, &mut |stage, _| {
        if stage == "copy_chunk" {
            Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                std::io::Error::from_raw_os_error(28),
            )))
        } else {
            Ok(())
        }
    })
    .unwrap_err();
    assert!(
        crate::StoreError::from(error)
            .to_string()
            .contains("Free space and retry (recommended)")
    );
    drop(db);
    assert!(std::fs::read(path).unwrap() == original);
}

#[test]
fn documented_rollback_words_match_the_upgrade_notice() {
    assert!(
        include_str!("../../../docs/data-compatibility.md").contains(crate::schema::ROLLBACK_STEPS)
    );
}

#[test]
fn future_writer_refusal_leaves_namespace_bytes_and_modes_untouched() {
    use std::os::unix::fs::PermissionsExt;
    let (root, path, db) = fixture(28);
    drop(db);
    let db = Connection::open(&path).unwrap();
    db.pragma_update(None, "user_version", 29).unwrap();
    drop(db);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    fn snap(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>, u32)> {
        let mut result = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name(),
                    std::fs::read(e.path()).unwrap(),
                    e.metadata().unwrap().permissions().mode(),
                )
            })
            .collect::<Vec<_>>();
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }
    let before = snap(root.path());
    assert!(crate::Store::open(&path).is_err());
    assert!(
        snap(root.path()) == before,
        "directory changed after refusal"
    );
    assert!(crate::Store::open_room(root.path()).is_err());
    assert!(
        snap(root.path()) == before,
        "directory changed after refusal"
    );
}
#[test]
fn pending_deletion_blocks_writer_before_any_jobs() {
    let (root, path, db) = fixture(28);
    drop(db);
    std::fs::write(root.path().join(".deleted"), b"squad-delete-pen").unwrap();
    assert!(crate::Store::open(path).is_err());
}

#[test]
fn future_wal_with_missing_shm_refuses_without_creating_or_chmodding_files() {
    use std::os::unix::fs::PermissionsExt;
    let (root, path, db) = fixture(28);
    db.pragma_update(None, "user_version", 29).unwrap();
    std::fs::remove_file(root.path().join("squad.db-shm")).unwrap();
    std::fs::write(root.path().join("main.lock"), b"existing lock contents").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let snapshot = || {
        let mut rows = std::fs::read_dir(root.path())
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name(),
                    std::fs::read(e.path()).unwrap(),
                    e.metadata().unwrap().permissions().mode(),
                )
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    let before = snapshot();
    assert!(crate::Store::open(&path).is_err());
    assert!(snapshot() == before);
    assert!(crate::Store::open_room(root.path()).is_err());
    assert!(snapshot() == before);
    drop(db);
}

#[test]
fn future_refusal_offers_the_available_compatible_recovery_copy_and_steps() {
    let (root, path, db) = fixture(28);
    drop(db);
    let copy = root
        .path()
        .join("squad.db.recovery-v28-before-v29-saved.db");
    std::fs::copy(&path, &copy).unwrap();
    let db = Connection::open(&path).unwrap();
    db.pragma_update(None, "user_version", 29).unwrap();
    drop(db);
    let error = crate::Store::open(&path).err().unwrap().to_string();
    let room_error = crate::Store::open_room(root.path())
        .err()
        .unwrap()
        .to_string();
    assert!(room_error.contains(copy.to_str().unwrap()));
    assert!(error.contains(copy.to_str().unwrap()));
    assert!(error.contains(crate::schema::ROLLBACK_STEPS));
    assert!(error.contains("recommended"));
    assert!(error.contains("Cancel"));
}

#[test]
fn recovery_intent_callback_does_not_run_when_the_room_is_busy() {
    let (root, _, db) = fixture(28);
    drop(db);
    let marker = root.path().join(".deleted");
    std::fs::write(&marker, b"squad-delete-p").unwrap();
    let _lease = crate::room_lock::RoomLock::acquire(&root.path().join("main.lock")).unwrap();
    let called = std::cell::Cell::new(false);
    assert!(
        crate::session_lifecycle::recover_deletion_with_intent(
            root.path(),
            crate::session_lifecycle::DeletionRecoveryChoice::FinishDeleting,
            || {
                called.set(true);
                Ok(())
            }
        )
        .is_err()
    );
    assert!(!called.get());
    assert_eq!(std::fs::read(marker).unwrap(), b"squad-delete-p");
}

#[test]
fn committed_upgrade_persists_pending_notice_without_a_writer_or_display() {
    let (_root, path, mut db) = fixture(26);
    let notice = migrate_with_notice(&mut db).unwrap().unwrap();
    let (from, to, bytes): (i64, i64, Vec<u8>) = db.query_row(
        "SELECT from_version,to_version,recovery_path FROM upgrade_notice_pending WHERE singleton=1", [],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    assert_eq!((from, to), (26, 28));
    assert_eq!(bytes, notice.recovery_copy.as_os_str().as_encoded_bytes());
    drop(db);
    let db = crate::open(&path).unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM upgrade_notice_pending", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
}

// Provisional integration catalog: the billing owner alone edits numbered 0028.
const NOTICE_DDL: &str = "CREATE TABLE IF NOT EXISTS upgrade_notice_pending (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1), from_version INTEGER NOT NULL,
 to_version INTEGER NOT NULL, recovery_path BLOB, copy_error TEXT, created_at TEXT NOT NULL,
 CHECK ((recovery_path IS NOT NULL) != (copy_error IS NOT NULL))) STRICT;";
fn migrate_with_pending_contract(
    db: &mut Connection,
    checkpoint: &mut impl FnMut(&str, i64) -> rusqlite::Result<()>,
) -> rusqlite::Result<Option<UpgradeNotice>> {
    let sql = format!("{}\n{NOTICE_DDL}", migration_sql(28, NUMBERED_MIGRATIONS)?);
    let catalog: Vec<_> = NUMBERED_MIGRATIONS
        .iter()
        .map(|(v, original)| (*v, if *v == 28 { sql.as_str() } else { *original }))
        .collect();
    migrate_with(db, 28, &catalog, checkpoint)
}

#[test]
fn pending_notice_contract_replays_schema_only_upgrade_and_acknowledges_explicitly() {
    let (_root, path, mut db) = fixture(26);
    let fresh = migrate_with_pending_contract(&mut db, &mut |_, _| Ok(()))
        .unwrap()
        .unwrap();
    let read = crate::upgrade_notice::pending_upgrade_notice(&db)
        .unwrap()
        .unwrap();
    assert_eq!((read.from_version, read.to_version), (26, 28));
    assert_eq!(read.recovery_copy.as_ref(), Some(&fresh.recovery_copy));
    assert!(!read.created_at.is_empty());
    drop(db); // No first frame, callback, stderr or writer acknowledged anything.
    for _ in 0..2 {
        let store = crate::Store::open(&path).unwrap();
        let notice = store.pending_upgrade_notice().unwrap().unwrap();
        assert_eq!(notice.recovery_copy.as_ref(), Some(&fresh.recovery_copy));
        assert!(store.upgrade_notice().is_some());
        store.close();
    }
    let store = crate::Store::open(&path).unwrap();
    store.call(|db| { db.execute_batch("CREATE TRIGGER fail_notice_ack BEFORE DELETE ON upgrade_notice_pending BEGIN SELECT RAISE(ABORT,'injected ack write failure'); END;")?; Ok(()) }).unwrap();
    assert!(store.acknowledge_upgrade_notice().is_err());
    assert!(store.pending_upgrade_notice().unwrap().is_some());
    store
        .call(|db| {
            db.execute_batch("DROP TRIGGER fail_notice_ack")?;
            Ok(())
        })
        .unwrap();
    store.acknowledge_upgrade_notice().unwrap();
    store.acknowledge_upgrade_notice().unwrap();
    assert!(store.pending_upgrade_notice().unwrap().is_none());
    store.close();
    let store = crate::Store::open(&path).unwrap();
    assert!(store.pending_upgrade_notice().unwrap().is_none());
    store.close();
}

#[test]
fn pending_notice_contract_reports_missing_copy_and_survives_deletion() {
    let (_root, _path, mut db) = fixture(27);
    let fresh = migrate_with_pending_contract(&mut db, &mut |_, _| Ok(()))
        .unwrap()
        .unwrap();
    crate::session_lifecycle::delete(&mut db).unwrap();
    assert!(
        crate::upgrade_notice::pending_upgrade_notice(&db)
            .unwrap()
            .unwrap()
            .recovery_copy
            .is_some()
    );
    std::fs::remove_file(fresh.recovery_copy).unwrap();
    let pending = crate::upgrade_notice::pending_upgrade_notice(&db)
        .unwrap()
        .unwrap();
    assert!(pending.recovery_copy.is_none());
    assert!(pending.recovery_problem.unwrap().contains("unavailable"));
    assert!(!pending.text.contains("Recovery copy:"));
    assert!(
        crate::upgrade_notice::pending_upgrade_notice(&db)
            .unwrap()
            .is_some()
    );
    crate::upgrade_notice::acknowledge_upgrade_notice(&db).unwrap();
    assert!(
        crate::upgrade_notice::pending_upgrade_notice(&db)
            .unwrap()
            .is_none()
    );
}

#[test]
fn pending_notice_contract_commit_boundary_is_atomic() {
    for fail in ["notice_recorded", "before_commit", "committed"] {
        let (_root, path, mut db) = fixture(26);
        assert!(
            migrate_with_pending_contract(&mut db, &mut |stage, _| if stage == fail {
                Err(rusqlite::Error::InvalidQuery)
            } else {
                Ok(())
            })
            .is_err()
        );
        drop(db);
        let db = crate::open(path).unwrap();
        let version: i64 = db
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, if fail == "committed" { 28 } else { 26 });
        assert_eq!(
            crate::upgrade_notice::pending_upgrade_notice(&db)
                .unwrap()
                .is_some(),
            fail == "committed"
        );
    }
}
