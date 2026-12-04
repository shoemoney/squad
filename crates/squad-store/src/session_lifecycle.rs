//! Session presentation metadata and irreversible retirement. The caller holds
//! the room lease. Daily accounting survives retirement in the same database.
use rusqlite::Connection;

// Lifecycle/store owner: session_lifecycle and upgrade_notice_pending.
// Billing owner: every other entry;
// these contain only totals, holds, receipt evidence and spending admission facts.
const RETAINED_TABLES: &[&str] = &[
    "session_lifecycle",
    "upgrade_notice_pending",
    "spend_daily",
    "attempts",
    "reservations",
    "retired_billing_evidence",
    "billing_receipt_evidence",
    "billing_receipt_conflicts",
    "admission_runs",
    "admission_jobs",
    "admission_approvals",
    "admission_starts",
];

pub const PENDING_DELETE_RECEIPT: &str = "squad-delete-pending-v1:";

/// Recognize only a bounded, regular, unaliased reservation created by this
/// version. Unrecognized receipts retain their historical final-marker meaning.
pub fn pending_delete_receipt(dir: &std::path::Path) -> bool {
    let Some(bytes) = receipt_bytes(dir) else {
        return false;
    };
    let Some(id) = bytes
        .strip_prefix(PENDING_DELETE_RECEIPT.as_bytes())
        .and_then(|id| id.strip_suffix(b"\n"))
    else {
        return false;
    };
    id.len() == 36
        && id.iter().enumerate().all(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}
fn receipt_bytes(dir: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let path = dir.join(".deleted");
    let regular = |metadata: &std::fs::Metadata| {
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.nlink() != 1 {
                return false;
            }
        }
        true
    };
    let Ok(before) = std::fs::symlink_metadata(&path) else {
        return None;
    };
    if !regular(&before) {
        return None;
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let Ok(file) = options.open(&path) else {
        return None;
    };
    let Ok(opened) = file.metadata() else {
        return None;
    };
    if !regular(&opened) {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.dev() != opened.dev() || before.ino() != opened.ino() {
            return None;
        }
    }
    let mut bytes = Vec::new();
    if file.take(128).read_to_end(&mut bytes).is_err() {
        return None;
    }
    let Ok(after) = std::fs::symlink_metadata(&path) else {
        return None;
    };
    if !regular(&after) {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if after.dev() != opened.dev() || after.ino() != opened.ino() {
            return None;
        }
    }
    Some(bytes)
}

/// A short write (including an empty reservation) is ambiguous. Only a readable
/// current-version transactional decision allows recovery; arbitrary legacy
/// markers, unsafe leaves and damaged stores keep their final-marker meaning.
pub fn interrupted_deletion(dir: &std::path::Path) -> bool {
    if crate::format_guard::check(&dir.join("squad.db")).is_err() {
        return false;
    }
    let Some(bytes) = receipt_bytes(dir) else {
        return false;
    };
    let prefix = PENDING_DELETE_RECEIPT.as_bytes();
    let plausible = prefix.starts_with(&bytes) || bytes.starts_with(prefix);
    if !plausible {
        return false;
    }
    Connection::open_with_flags(
        dir.join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .and_then(|db| {
        db.query_row(
            "SELECT deleted FROM session_lifecycle WHERE singleton=1",
            [],
            |row| row.get::<_, bool>(0),
        )
    })
    .is_ok_and(|deleted| !deleted)
}

pub fn recovery_message(dir: &std::path::Path) -> String {
    let id = dir.file_name().unwrap_or_default().to_string_lossy();
    let root = dir.parent().and_then(|p| p.parent()).unwrap_or(dir);
    let quoted = format!("'{}'", root.to_string_lossy().replace('\'', "'\\''"));
    format!(
        "Interrupted session deletion.\n1. Finish deleting: remove active conversation data; retain billing evidence. Saved files follow the durable deletion choice, otherwise they are kept. Run: squad --data-dir {quoted} sessions recover {id} --action finish\n2. Restore session (recommended): keep the conversation and cancel deletion. Run: squad --data-dir {quoted} sessions recover {id} --action restore\n3. Decide later: leave the session unchanged and choose another session or exit. Run: squad --data-dir {quoted} sessions recover {id} --action later"
    )
}
pub fn ensure_resumable(dir: &std::path::Path) -> crate::Result<()> {
    crate::format_guard::check(&dir.join("squad.db"))
        .map_err(|error| crate::StoreError::from(error).at_path(&dir.join("squad.db")))?;
    if interrupted_deletion(dir) {
        return Err(crate::StoreError::DomainOwned(
            squad_protocol::ErrorCode::NOT_READY,
            recovery_message(dir),
        ));
    }
    if is_deleted(dir) {
        return Err(crate::StoreError::Domain(
            squad_protocol::ErrorCode::SESSION_NOT_FOUND,
            "This session was deleted. Run squad sessions to finish pending file cleanup, or start a new session.",
        ));
    }
    Ok(())
}

pub const DELETION_RECOVERY_CHOICES: &str = "Interrupted session deletion.\n1. Finish deleting: remove conversation data; keep billing evidence.\n2. Restore session (recommended): keep the conversation and cancel deletion.\n3. Decide later: leave everything unchanged and choose another session or exit.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeletionRecoveryChoice {
    FinishDeleting,
    RestoreSession,
    DecideLater,
}

/// Explicit recovery only. The room lease excludes a still-running deletion.
/// Finish keeps the ledger in place; the presentation owner may archive it after
/// checkpointing, using the same no-replace retirement path as ordinary deletion.
pub fn recover_deletion(
    dir: &std::path::Path,
    choice: DeletionRecoveryChoice,
) -> std::io::Result<()> {
    recover_deletion_with_intent(dir, choice, || Ok(()))
}
/// Reserve the room, recheck the pending decision, durably record cleanup
/// intent, then commit retirement. The intent callback never runs on a busy room.
pub fn recover_deletion_with_intent(
    dir: &std::path::Path,
    choice: DeletionRecoveryChoice,
    before_finish: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<()> {
    if choice == DeletionRecoveryChoice::DecideLater {
        return Ok(());
    }
    let _lock = crate::room_lock::RoomLock::acquire(&dir.join("main.lock"))?;
    if !interrupted_deletion(dir) {
        return Err(std::io::Error::other(
            "Deletion recovery state changed; rescan before choosing.",
        ));
    }
    match choice {
        DeletionRecoveryChoice::RestoreSession => {
            std::fs::remove_file(dir.join(".deleted"))?;
            crate::document::sync_parent(&dir.join(".deleted"))
        }
        DeletionRecoveryChoice::FinishDeleting => {
            before_finish()?;
            let mut db = crate::open(dir.join("squad.db")).map_err(std::io::Error::other)?;
            delete(&mut db).map_err(std::io::Error::other)
        }
        DeletionRecoveryChoice::DecideLater => Ok(()),
    }
}

/// Read the transactional decision independently of any receipt reservation.
pub fn delete_committed(dir: &std::path::Path) -> rusqlite::Result<bool> {
    crate::format_guard::check(&dir.join("squad.db"))?;
    let db = Connection::open_with_flags(
        dir.join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='session_lifecycle')", [], |row| row.get(0))?;
    if !exists {
        return Ok(false);
    }
    db.query_row(
        "SELECT deleted FROM session_lifecycle WHERE singleton=1",
        [],
        |row| row.get(0),
    )
}

/// Called after acquiring the room lease, before opening a writable store.
/// Receipts cover interrupted cleanup; the retained ledger covers --with-files
/// even when a stale selector recreates the removed directory.
pub fn is_deleted(dir: &std::path::Path) -> bool {
    if crate::format_guard::check(&dir.join("squad.db")).is_err() {
        return dir.join(".deleted").exists();
    }
    let receipt = match std::fs::symlink_metadata(dir.join(".deleted")) {
        Ok(_) => true,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    };
    if receipt && !pending_delete_receipt(dir) && !interrupted_deletion(dir) {
        return true;
    }
    if let Some(parent) = dir.parent()
        && parent.file_name() == Some(std::ffi::OsStr::new("sessions"))
        && let Some(root) = parent.parent()
        && let Some(id) = dir.file_name()
        && root
            .join("deleted-sessions")
            .join(id)
            .join("ledger.db")
            .exists()
    {
        return true;
    }
    let path = dir.join("squad.db");
    if !path.exists() {
        return receipt;
    }
    delete_committed(dir)
        // The exclusive receipt is reserved before scrubbing. While the store
        // exists its committed tombstone distinguishes a reservation from a
        // completed deletion. An unreadable store with a receipt stays closed.
        .unwrap_or(receipt)
}

pub fn rename(db: &Connection, name: &str) -> rusqlite::Result<()> {
    if name.trim().is_empty()
        || name.chars().any(char::is_control)
        || name.trim().chars().count() > 256
    {
        return Err(rusqlite::Error::InvalidParameterName(
            "Session name must contain 1 to 256 characters and no control characters".into(),
        ));
    }
    if db.execute(
        "UPDATE session_lifecycle SET name=? WHERE singleton=1 AND deleted=0",
        [name.trim()],
    )? != 1
    {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

/// Scrub conversation rows atomically, retaining billing identities, holds,
/// provider receipts, daily totals and the tombstone. These tables contain no
/// prompt or response text; the conversation/work tables are still scrubbed.
pub fn delete(db: &mut Connection) -> rusqlite::Result<()> {
    delete_with(db, |_| Ok(()))
}
fn delete_with(
    db: &mut Connection,
    mut checkpoint: impl FnMut(&str) -> rusqlite::Result<()>,
) -> rusqlite::Result<()> {
    let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version != crate::schema::CURRENT_VERSION {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "Deletion requires saved-data version {} (found {version}).\n1. Upgrade this session with this build and retry (recommended).\n2. Cancel and keep the session unchanged.",
            crate::schema::CURRENT_VERSION
        )));
    }
    db.pragma_update(None, "foreign_keys", false)?;
    let result = (|| {
        checkpoint("foreign_keys_disabled")?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        checkpoint("transaction_started")?;
        // Snapshot only billing facts from work before conversation scheduling
        // state is scrubbed. No prompt, validation input or arbitrary metadata
        // belongs in the retired ledger.
        tx.execute("INSERT OR IGNORE INTO retired_billing_evidence
            SELECT a.work_id,a.attempt,
                CASE WHEN json_extract(w.scheduling_meta,'$.selectedPriceClass') IN ('free','paid','unknown')
                    THEN json_extract(w.scheduling_meta,'$.selectedPriceClass') END,
                CASE WHEN json_type(w.scheduling_meta,'$.selectedPriceModel')='text'
                    THEN json_extract(w.scheduling_meta,'$.selectedPriceModel') END
            FROM attempts a JOIN work w ON w.work_id=a.work_id
            WHERE json_extract(w.scheduling_meta,'$.selectedPriceClass') IN ('free','paid','unknown')
                OR json_type(w.scheduling_meta,'$.selectedPriceModel')='text'", [])?;
        checkpoint("billing_evidence_saved")?;
        let work_ids = tx
            .prepare("SELECT work_id FROM work")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for work in work_ids {
            let work = work.parse::<squad_protocol::WorkId>().map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, error)),
                )
            })?;
            crate::accounting::release_prepaid_work_in(&tx, work)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }
        checkpoint("prepaid_released")?;
        let tables = tx
            .prepare(
                "SELECT name FROM sqlite_schema WHERE type='table' AND name NOT GLOB 'sqlite_*'",
            )?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let tables = tables
            .into_iter()
            .filter(|table| !RETAINED_TABLES.contains(&table.as_str()));
        for table in tables {
            tx.execute(
                &format!("DELETE FROM \"{}\"", table.replace('"', "\"\"")),
                [],
            )?;
            checkpoint(&table)?;
        }
        tx.execute(
            "UPDATE session_lifecycle SET name=NULL, deleted=1 WHERE singleton=1",
            [],
        )?;
        checkpoint("tombstone_written")?;
        tx.commit()?;
        checkpoint("committed")
    })();
    db.pragma_update(None, "foreign_keys", true)?;
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn retired_evidence_is_migrated_empty_and_reopen_creates_no_tables() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::recovery_tests::published_beta::migrate(&mut db).unwrap();
        db.execute_batch(include_str!("../migrations/0027_session_lifecycle.sql"))
            .unwrap();
        db.pragma_update(None, "user_version", 27).unwrap();
        crate::schema::migrate(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM retired_billing_evidence", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            0
        );
        let creations = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let observed = creations.clone();
        db.authorizer(Some(move |context: rusqlite::hooks::AuthContext<'_>| {
            if let rusqlite::hooks::AuthAction::CreateTable { table_name } = context.action {
                observed.lock().unwrap().push(table_name.to_owned());
            }
            rusqlite::hooks::Authorization::Allow
        }))
        .unwrap();
        crate::schema::migrate(&mut db).unwrap();
        assert!(creations.lock().unwrap().is_empty());
    }

    #[test]
    fn deletion_of_unopened_v27_refuses_without_side_table_creation() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::recovery_tests::published_beta::migrate(&mut db).unwrap();
        db.execute_batch(include_str!("../migrations/0027_session_lifecycle.sql"))
            .unwrap();
        db.pragma_update(None, "user_version", 27).unwrap();
        let error = super::delete(&mut db).unwrap_err().to_string();
        assert!(
            error.contains("Upgrade this session with this build and retry (recommended)"),
            "{error}"
        );
        assert!(error.contains("Cancel"));
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE name='retired_billing_evidence'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            27
        );
        assert_eq!(
            db.query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn deletion_retains_receipt_evidence_and_conflicts_when_present_or_absent() {
        for present in [false, true] {
            let mut db = Connection::open_in_memory().unwrap();
            crate::schema::migrate(&mut db).unwrap();
            // Stay valid after the billing migration lands on this branch too.
            db.execute_batch("DROP TABLE IF EXISTS billing_receipt_conflicts; DROP TABLE IF EXISTS billing_receipt_evidence;").unwrap();
            // The billing owner supplies these tables in its migration. This
            // deletion contract must not depend on their column layout.
            if present {
                db.execute_batch("CREATE TABLE billing_receipt_evidence(fingerprint TEXT PRIMARY KEY,cost_micros INTEGER NOT NULL) STRICT;
                    CREATE TABLE billing_receipt_conflicts(fingerprint TEXT NOT NULL,previous_cost_micros INTEGER NOT NULL,received_cost_micros INTEGER NOT NULL) STRICT;
                    INSERT INTO billing_receipt_evidence VALUES('receipt-fingerprint',12345);
                    INSERT INTO billing_receipt_conflicts VALUES('receipt-fingerprint',12345,12000);").unwrap();
            }
            db.execute_batch("CREATE TABLE conversation_probe(body TEXT); INSERT INTO conversation_probe VALUES('private conversation');
                INSERT INTO spend_daily VALUES('2026-12-04',12345,0,0);").unwrap();
            super::delete(&mut db).unwrap();
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM conversation_probe", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
            assert_eq!(
                db.query_row("SELECT spent_micros FROM spend_daily", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                12345
            );
            super::delete(&mut db).unwrap();
            if present {
                assert_eq!(
                    db.query_row(
                        "SELECT fingerprint,cost_micros FROM billing_receipt_evidence",
                        [],
                        |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    )
                    .unwrap(),
                    ("receipt-fingerprint".into(), 12345)
                );
                assert_eq!(db.query_row("SELECT fingerprint,previous_cost_micros,received_cost_micros FROM billing_receipt_conflicts",[],|row|Ok((row.get::<_,String>(0)?,row.get::<_,i64>(1)?,row.get::<_,i64>(2)?))).unwrap(),("receipt-fingerprint".into(),12345,12000));
            } else {
                assert_eq!(db.query_row("SELECT COUNT(*) FROM sqlite_schema WHERE name IN ('billing_receipt_evidence','billing_receipt_conflicts')",[],|row|row.get::<_,i64>(0)).unwrap(),0);
            }
            assert_eq!(
                db.query_row("SELECT deleted FROM session_lifecycle", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                1
            );
        }
    }
    #[test]
    fn deletion_retains_all_six_billing_tables_present_or_absent() {
        let names = [
            "billing_receipt_evidence",
            "billing_receipt_conflicts",
            "admission_runs",
            "admission_jobs",
            "admission_approvals",
            "admission_starts",
        ];
        for present in [false, true] {
            let mut db = Connection::open_in_memory().unwrap();
            crate::schema::migrate(&mut db).unwrap();
            db.pragma_update(None, "foreign_keys", false).unwrap();
            for name in names.iter().rev() {
                db.execute_batch(&format!("DROP TABLE IF EXISTS {name}"))
                    .unwrap();
            }
            if present {
                for name in names {
                    db.execute_batch(&format!("CREATE TABLE {name}(fact TEXT PRIMARY KEY, amount INTEGER) STRICT; INSERT INTO {name} VALUES('billing-only',12345)")).unwrap();
                }
            }
            for _ in 0..2 {
                super::delete(&mut db).unwrap();
            }
            for name in names {
                if present {
                    assert_eq!(
                        db.query_row(&format!("SELECT fact,amount FROM {name}"), [], |r| Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, i64>(1)?
                        )))
                        .unwrap(),
                        ("billing-only".into(), 12345)
                    );
                } else {
                    assert_eq!(
                        db.query_row(
                            "SELECT COUNT(*) FROM sqlite_schema WHERE name=?1",
                            [name],
                            |r| r.get::<_, i64>(0)
                        )
                        .unwrap(),
                        0
                    );
                }
            }
        }
    }

    // New 0028 tables intended for conversation scrubbing must be listed here
    // explicitly. Billing owns the migration; lifecycle owns this policy audit.
    const MIGRATION_28_DELETED_TABLES: &[&str] = &[];

    fn unclassified_28_tables(extra_sql: &str) -> Vec<String> {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::recovery_tests::published_beta::migrate(&mut db).unwrap();
        db.execute_batch(include_str!("../migrations/0027_session_lifecycle.sql"))
            .unwrap();
        let tables = |db: &Connection| {
            db.prepare(
                "SELECT name FROM sqlite_schema WHERE type='table' AND name NOT GLOB 'sqlite_*'
                 UNION SELECT name FROM sqlite_temp_schema WHERE type='table' AND name NOT GLOB 'sqlite_*'",
            )
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<std::collections::BTreeSet<_>>>()
            .unwrap()
        };
        let before = tables(&db);
        // Observe SQLite itself, not CREATE spellings. This also catches
        // virtual/shadow and temporary tables dropped before the final catalog.
        let created = std::sync::Arc::new(std::sync::Mutex::new(std::collections::BTreeSet::new()));
        let observed = created.clone();
        db.authorizer(Some(move |context: rusqlite::hooks::AuthContext<'_>| {
            use rusqlite::hooks::{AuthAction, Authorization};
            match context.action {
                AuthAction::CreateTable { table_name }
                | AuthAction::CreateTempTable { table_name }
                | AuthAction::CreateVtable { table_name, .. }
                    if !table_name.to_ascii_lowercase().starts_with("sqlite_") =>
                {
                    observed.lock().unwrap().insert(table_name.to_owned());
                }
                _ => {}
            }
            Authorization::Allow
        }))
        .unwrap();
        // The schema runner installs this compatibility column before applying 0028.
        db.execute_batch("ALTER TABLE attempts ADD COLUMN settled_cost_micros INTEGER CHECK (settled_cost_micros >= 0);")
            .unwrap();
        db.execute_batch(include_str!("../migrations/0028_settled_cost.sql"))
            .unwrap();
        db.execute_batch(extra_sql).unwrap();
        let mut discovered = created.lock().unwrap().clone();
        // Renames are not CREATE events. Include final names from both schemas.
        discovered.extend(tables(&db).difference(&before).cloned());
        discovered
            .into_iter()
            .filter(|name| {
                !super::RETAINED_TABLES.contains(&name.as_str())
                    && !MIGRATION_28_DELETED_TABLES.contains(&name.as_str())
            })
            .collect()
    }

    #[test]
    fn migration_28_tables_have_explicit_deletion_policy() {
        assert_eq!(
            unclassified_28_tables(""),
            Vec::<String>::new(),
            "classify each new 0028 table as retained or explicitly deleted"
        );
        // Prove that a future unclassified table trips the same audit.
        assert_eq!(
            unclassified_28_tables("CREATE TABLE forgotten_billing_fact(id INTEGER)"),
            vec!["forgotten_billing_fact"]
        );
    }

    #[test]
    fn migration_policy_discovers_every_table_form_and_literal_sqlite_prefix() {
        for (sql, name) in [
            (
                "CREATE TABLE IF NOT EXISTS sqliteXforgotten_fact(id INTEGER)",
                "sqliteXforgotten_fact",
            ),
            (
                "CREATE TABLE no_rowid_fact(id INTEGER PRIMARY KEY) WITHOUT ROWID",
                "no_rowid_fact",
            ),
            (
                "CREATE VIRTUAL TABLE virtual_fact USING fts5(body)",
                "virtual_fact",
            ),
            (
                "CREATE TEMP TABLE temp_fact(id INTEGER); ALTER TABLE temp_fact RENAME TO renamed_temp_fact",
                "renamed_temp_fact",
            ),
            (
                "CREATE TABLE staging_fact(id INTEGER); ALTER TABLE staging_fact RENAME TO renamed_fact",
                "renamed_fact",
            ),
            (
                "CREATE TEMP TABLE transient_fact(id INTEGER); DROP TABLE transient_fact",
                "transient_fact",
            ),
        ] {
            assert!(
                unclassified_28_tables(sql).contains(&name.to_owned()),
                "missed {name}"
            );
        }
    }

    #[test]
    fn deletion_scrubs_user_tables_with_sqlite_lookalike_names() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::migrate(&mut db).unwrap();
        db.execute_batch("CREATE TABLE sqliteXprivate_fact(body TEXT); INSERT INTO sqliteXprivate_fact VALUES('private conversation')").unwrap();
        super::delete(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM sqliteXprivate_fact", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn pending_receipt_defers_to_commit_and_unknown_receipts_remain_final() {
        let root = tempfile::tempdir().unwrap();
        let mut db = crate::open(root.path().join("squad.db")).unwrap();
        crate::schema::migrate(&mut db).unwrap();
        let path = root.path().join(".deleted");
        std::fs::write(
            &path,
            format!(
                "{}00000000-0000-4000-8000-000000000000\n",
                super::PENDING_DELETE_RECEIPT
            ),
        )
        .unwrap();
        assert!(super::pending_delete_receipt(root.path()));
        assert!(!super::is_deleted(root.path()));
        for marker in [b"DO_NOT_REPLACE".as_slice(), &[b'x'; 256]] {
            std::fs::write(&path, marker).unwrap();
            assert!(!super::pending_delete_receipt(root.path()));
            assert!(super::is_deleted(root.path()));
        }
        std::fs::write(
            &path,
            format!(
                "{}00000000-0000-4000-8000-000000000000\n",
                super::PENDING_DELETE_RECEIPT
            ),
        )
        .unwrap();
        super::delete(&mut db).unwrap();
        assert!(super::is_deleted(root.path()));
    }

    #[cfg(unix)]
    #[test]
    fn unsafe_pending_receipt_paths_are_not_read_or_followed() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(".deleted");
        let outside = root.path().join("outside");
        std::fs::write(
            &outside,
            format!(
                "{}00000000-0000-4000-8000-000000000000\n",
                super::PENDING_DELETE_RECEIPT
            ),
        )
        .unwrap();
        symlink(&outside, &path).unwrap();
        assert!(!super::pending_delete_receipt(root.path()));
        assert!(super::is_deleted(root.path()));
        std::fs::remove_file(&path).unwrap();
        std::fs::hard_link(&outside, &path).unwrap();
        assert!(!super::pending_delete_receipt(root.path()));
        assert!(super::is_deleted(root.path()));
        std::fs::remove_file(&path).unwrap();
        // No writer opens this FIFO: attempting to read it would hang the test.
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        assert!(!super::pending_delete_receipt(root.path()));
        assert!(super::is_deleted(root.path()));
    }

    #[test]
    fn migration_from_26_and_delete_preserve_spend() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::recovery_tests::published_beta::migrate(&mut db).unwrap();
        crate::schema::migrate(&mut db).unwrap();
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            28
        );
        assert!(
            db.prepare("SELECT settled_cost_micros FROM attempts")
                .is_ok()
        );
        super::rename(&db, "Renamed room").unwrap();
        assert!(super::rename(&db, "  ").is_err());
        assert!(super::rename(&db, &"界".repeat(257)).is_err());
        assert!(super::rename(&db, "invalid\nname").is_err());
        db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',42,0,0)", []).unwrap();
        super::delete(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        assert!(super::rename(&db, "Gone").is_err());
        assert_eq!(
            db.query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
    }
    #[test]
    fn every_interrupted_receipt_prefix_keeps_session_discoverable() {
        let root = tempfile::tempdir().unwrap();
        let mut db = crate::open(root.path().join("squad.db")).unwrap();
        crate::schema::migrate(&mut db).unwrap();
        let token = format!(
            "{}00000000-0000-4000-8000-000000000000\n",
            super::PENDING_DELETE_RECEIPT
        );
        for end in 0..=token.len() {
            // Simulate termination immediately after exclusive creation or any short write.
            std::fs::write(root.path().join(".deleted"), &token.as_bytes()[..end]).unwrap();
            assert!(
                !super::is_deleted(root.path()),
                "receipt prefix {end} silently hid the session"
            );
        }
    }

    #[test]
    fn explicit_recovery_restores_finishes_or_leaves_the_decision_pending() {
        use super::DeletionRecoveryChoice::*;
        for choice in [RestoreSession, FinishDeleting, DecideLater] {
            let root = tempfile::tempdir().unwrap();
            let mut db = crate::open(root.path().join("squad.db")).unwrap();
            crate::schema::migrate(&mut db).unwrap();
            db.execute_batch("CREATE TABLE private_conversation(text TEXT); INSERT INTO private_conversation VALUES ('keep until explicit decision');").unwrap();
            std::fs::write(root.path().join(".deleted"), b"squad-delete-pend").unwrap();
            assert!(super::interrupted_deletion(root.path()));
            // A living process must not have its reservation reclaimed.
            let lock = crate::room_lock::RoomLock::acquire(&root.path().join("main.lock")).unwrap();
            if choice != DecideLater {
                assert!(super::recover_deletion(root.path(), choice).is_err());
            }
            drop(lock);
            super::recover_deletion(root.path(), choice).unwrap();
            let count: i64 = db
                .query_row("SELECT COUNT(*) FROM private_conversation", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(count, if choice == FinishDeleting { 0 } else { 1 });
            assert_eq!(super::is_deleted(root.path()), choice == FinishDeleting);
            assert_eq!(
                super::interrupted_deletion(root.path()),
                choice == DecideLater
            );
            assert_eq!(
                root.path().join(".deleted").exists(),
                choice != RestoreSession
            );
        }
    }

    #[test]
    fn legacy_empty_marker_without_transactional_decision_remains_final() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(".deleted"), []).unwrap();
        assert!(super::is_deleted(root.path()));
        assert!(!super::interrupted_deletion(root.path()));
        assert!(!root.path().join("squad.db").exists());
    }

    #[test]
    fn each_deletion_step_is_old_or_wholly_committed() {
        fn fixture() -> Connection {
            let mut db = Connection::open_in_memory().unwrap();
            crate::schema::migrate(&mut db).unwrap();
            db.execute_batch("CREATE TABLE private_text(value TEXT); INSERT INTO private_text VALUES ('sentinel'); INSERT INTO spend_daily VALUES ('2026-12-04',42,0,0);").unwrap();
            db
        }
        let mut steps = Vec::new();
        super::delete_with(&mut fixture(), |step| {
            steps.push(step.to_owned());
            Ok(())
        })
        .unwrap();
        for stop in steps {
            let mut db = fixture();
            let result = super::delete_with(&mut db, |step| {
                if step == stop {
                    Err(rusqlite::Error::InvalidQuery)
                } else {
                    Ok(())
                }
            });
            assert!(result.is_err(), "{stop}");
            let committed = stop == "committed";
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM private_text", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                i64::from(!committed),
                "{stop}"
            );
            assert_eq!(
                db.query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                    .get::<_, bool>(0))
                    .unwrap(),
                committed,
                "{stop}"
            );
            assert_eq!(
                db.query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                42,
                "{stop}"
            );
            assert_eq!(
                db.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                1,
                "{stop}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn deletion_releases_prepaid_jobs_once_across_process_death() {
        use std::os::unix::process::ExitStatusExt;

        const DATABASE: &str = "SQUAD_TEST_DELETE_PREPAID_DB";
        const CHECKPOINT: &str = "SQUAD_TEST_DELETE_PREPAID_CHECKPOINT";
        const DAY: &str = "2026-12-04";
        if let Some(path) = std::env::var_os(DATABASE) {
            let stop = std::env::var(CHECKPOINT).unwrap();
            let mut db = Connection::open(path).unwrap();
            super::delete_with(&mut db, |at| {
                if at == stop {
                    // Crash the real transaction without running any Rust destructors.
                    let status = std::process::Command::new("/bin/kill")
                        .args(["-KILL", &std::process::id().to_string()])
                        .status()
                        .unwrap();
                    assert!(status.success());
                    unreachable!("SIGKILL must terminate the child");
                }
                Ok(())
            })
            .unwrap();
            panic!("deletion did not reach {stop}");
        }

        fn assert_holds(db: &Connection, reserved: i64, charged: i64, held: [i64; 3]) {
            let spend = crate::accounting::daily(db, DAY).unwrap();
            assert_eq!(spend.reserved_micros, reserved);
            assert_eq!(spend.spent_micros, 42);
            assert_eq!(spend.unknown_calls, 2);
            let debited = db
                .query_row("SELECT debited_micros FROM admission_runs", [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap();
            assert_eq!(debited, charged);
            let actual = db
                .prepare("SELECT held_micros FROM admission_jobs ORDER BY job_id")
                .unwrap()
                .query_map([], |r| r.get::<_, i64>(0))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(actual, held);
        }

        for (stop, committed) in [("work", false), ("committed", true)] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("squad.db");
            let mut db = Connection::open(&path).unwrap();
            crate::schema::migrate(&mut db).unwrap();
            // The 17 micros and one unknown call already existed before these
            // jobs. The 220-micro sending hold must also survive retirement.
            db.execute_batch(
                r#"
                INSERT INTO spend_daily VALUES ('2026-12-04',42,757,2);
                INSERT INTO admission_runs(run_id,ceiling_micros,debited_micros)
                    VALUES ('retirement-test',1000,757);
                INSERT INTO admission_jobs
                    (run_id,job_id,fingerprint,contracts_json,original_fingerprint,
                     original_amount_micros,original_choice,amount_micros,remaining_micros,
                     held_micros,choice,day,approved)
                    VALUES ('retirement-test','terminal','terminal-fingerprint','{"terminal-retry":"terminal-retry-fingerprint","prepared-scope":"prepared-fingerprint"}',
                        'terminal-fingerprint',320,'paid',320,100,100,'paid','2026-12-04',1),
                           ('retirement-test','unstarted','unstarted-fingerprint','{"unstarted-reply":"unstarted-reply-fingerprint"}',
                        'unstarted-fingerprint',200,'paid',200,200,200,'paid','2026-12-04',1),
                           ('retirement-test','sending','sending-fingerprint','{"sending-scope":"sending-fingerprint"}',
                        'sending-fingerprint',220,'paid',220,0,0,'paid','2026-12-04',1);
                INSERT INTO admission_starts
                    (start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at)
                    VALUES ('unknown-start','retirement-test','terminal','unknown-scope',
                        'terminal-fingerprint',17,'2026-12-04','unknown','2026-12-04T00:00:00Z');
                INSERT INTO admission_starts
                    (start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at,
                     sent_at,provider_request_id,generation_work_id,generation_attempt)
                    VALUES ('prepared-start','retirement-test','terminal','prepared-scope',
                        'prepared-fingerprint',220,'2026-12-04','prepared','2026-12-04T00:00:00Z',
                        NULL,NULL,'01900000-0000-7000-8000-000000000001',1),
                           ('sending-start','retirement-test','sending','sending-scope',
                        'sending-fingerprint',220,'2026-12-04','sending','2026-12-04T00:00:00Z',
                        '2026-12-04T00:00:01Z','fixture-request','01900000-0000-7000-8000-000000000003',1);
            "#,
            )
            .unwrap();
            db.pragma_update(None, "foreign_keys", false).unwrap();
            db.execute_batch(r#"
                INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,
                    message_id,in_reply_to_message_id,status,epoch,attempt,
                    history_through,lease_owner,lease_until,scheduling_meta)
                    VALUES ('01900000-0000-7000-8000-000000000001','reply','member','member',1,
                        'trigger','message-1','parent','failed',1,1,NULL,NULL,NULL,
                        '{"nativeJob":{"runId":"retirement-test","jobId":"terminal","scopes":{"1":{"scope":"prepared-scope","fingerprint":"prepared-fingerprint","amountMicros":220,"consumed":true},"2":{"scope":"terminal-retry","fingerprint":"terminal-retry-fingerprint","amountMicros":100}}}}'),
                           ('01900000-0000-7000-8000-000000000002','reply','member','member',1,
                        'trigger','message-2','parent','queued',1,1,NULL,NULL,NULL,
                        '{"nativeJob":{"runId":"retirement-test","jobId":"unstarted","scopes":{"1":{"scope":"unstarted-reply","fingerprint":"unstarted-reply-fingerprint","amountMicros":200}}}}'),
                           ('01900000-0000-7000-8000-000000000003','reply','member','member',1,
                        'trigger','message-3','parent','running',1,1,1,'fixture-executor','2026-12-04T00:01:00Z',
                        '{"nativeJob":{"runId":"retirement-test","jobId":"sending","scopes":{"1":{"scope":"sending-scope","fingerprint":"sending-fingerprint","amountMicros":220,"consumed":true}}}}');
            "#).unwrap();
            db.pragma_update(None, "foreign_keys", true).unwrap();
            assert_holds(&db, 757, 757, [0, 100, 200]);
            drop(db);

            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "session_lifecycle::tests::deletion_releases_prepaid_jobs_once_across_process_death"])
                .env(DATABASE, &path)
                .env(CHECKPOINT, stop)
                .status()
                .unwrap();
            assert_eq!(status.signal(), Some(libc::SIGKILL), "{stop}: {status}");

            let mut db = Connection::open(&path).unwrap();
            if committed {
                assert_holds(&db, 237, 237, [0, 0, 0]);
            } else {
                assert_holds(&db, 757, 757, [0, 100, 200]);
            }
            for _ in 0..2 {
                super::delete(&mut db).unwrap();
                assert_holds(&db, 237, 237, [0, 0, 0]);
                let starts = db
                    .prepare("SELECT state,amount_micros FROM admission_starts ORDER BY start_id")
                    .unwrap()
                    .query_map([], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })
                    .unwrap()
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .unwrap();
                assert_eq!(
                    starts,
                    [
                        ("abandoned".to_owned(), 220),
                        ("sending".to_owned(), 220),
                        ("unknown".to_owned(), 17)
                    ]
                );
            }
        }
    }

    #[test]
    fn deletion_keeps_reconcilable_billing_evidence() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO spend_daily VALUES ('2026-12-04',42,900,1);
            INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,outcome,unresolved,reported_cost_micros)
            VALUES ('01900000-0000-7000-8000-000000000001',1,1,'member','member','receipt-known','test/model','2026-12-04','2026-12-04T00:00:00Z','completed',0,42),
                   ('01900000-0000-7000-8000-000000000002',1,1,'member','member','receipt-pending','test/model','2026-12-04','2026-12-04T00:00:00Z','unknown',1,NULL);
            INSERT INTO reservations(reservation_id,epoch,work_id,attempt,amount_usd,unresolved,day,amount_micros) VALUES ('hold',1,'01900000-0000-7000-8000-000000000002',1,0.0009,1,'2026-12-04',900);").unwrap();
        // Simulate the billing owner's selected price facts without changing
        // its work/accounting implementation. Other scheduling data is private.
        db.pragma_update(None, "foreign_keys", false).unwrap();
        db.execute_batch("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch,attempt,scheduling_meta)
            VALUES ('01900000-0000-7000-8000-000000000002','reply','member','member',1,'trigger','message','parent','failed',1,1,
            '{\"selectedPriceClass\":\"paid\",\"selectedPriceModel\":\"test/selected\",\"privateInput\":\"must scrub\"}');").unwrap();
        db.pragma_update(None, "foreign_keys", true).unwrap();
        super::delete(&mut db).unwrap();
        assert_eq!(
            db.query_row(
                "SELECT provider_request_id FROM attempts WHERE unresolved=1",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "receipt-pending"
        );
        assert_eq!(
            db.query_row(
                "SELECT amount_micros FROM reservations WHERE work_id='01900000-0000-7000-8000-000000000002'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            900
        );
        assert_eq!(
            db.query_row(
                "SELECT reported_cost_micros FROM attempts WHERE work_id='01900000-0000-7000-8000-000000000001'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            42
        );
        assert_eq!(
            db.query_row("SELECT reserved_micros FROM spend_daily", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            900
        );
        let selected: (String, String) = db.query_row("SELECT selected_price_class,selected_price_model FROM retired_billing_evidence WHERE work_id='01900000-0000-7000-8000-000000000002' AND attempt=1", [], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        assert_eq!(selected, ("paid".into(), "test/selected".into()));
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
        // A late authoritative receipt still corrects the retired ledger, and
        // repeating it cannot charge twice or leave an orphaned hold.
        let record: squad_protocol::UsageRecord = serde_json::from_value(serde_json::json!({
            "workId":"01900000-0000-7000-8000-000000000002", "attempt":1,
            "target":"member", "contextId":"member", "providerRequestId":"receipt-pending",
            "model":"test/model", "day":"2026-12-04", "startedAt":"2026-12-04T00:00:00Z",
            "endedAt":"2026-12-04T00:00:01Z", "outcome":"completed",
            "usage":{"inputTokens":1,"outputTokens":1,"costUsd":0.0005}
        }))
        .unwrap();
        for _ in 0..2 {
            let tx = db.transaction().unwrap();
            crate::accounting::reconcile(&tx, &record).unwrap();
            tx.commit().unwrap();
        }
        let daily = crate::accounting::daily(&db, "2026-12-04").unwrap();
        assert_eq!(
            (
                daily.spent_micros,
                daily.reserved_micros,
                daily.unknown_calls
            ),
            (542, 0, 0)
        );
        assert!(
            db.prepare("PRAGMA foreign_key_check")
                .unwrap()
                .query([])
                .unwrap()
                .next()
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn failed_delete_rolls_back_rows_and_tombstone() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::migrate(&mut db).unwrap();
        super::rename(&db, "Keep name").unwrap();
        db.execute_batch("CREATE TABLE scratch(value TEXT); INSERT INTO scratch VALUES ('keep'); CREATE TRIGGER refuse_delete BEFORE DELETE ON scratch BEGIN SELECT RAISE(ABORT,'fixture failure'); END;").unwrap();
        assert!(super::delete(&mut db).is_err());
        assert_eq!(
            db.query_row("SELECT deleted FROM session_lifecycle", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            db.query_row("SELECT name FROM session_lifecycle", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "Keep name"
        );
        assert_eq!(
            db.query_row("SELECT value FROM scratch", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "keep"
        );
        assert_eq!(
            db.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
    }
    use rusqlite::Connection;
}
