//! Session presentation metadata and irreversible retirement. The caller holds
//! the room lease. Daily accounting survives retirement in the same database.
use rusqlite::Connection;

/// Called after acquiring the room lease, before opening a writable store.
/// Receipts cover interrupted cleanup; the retained ledger covers --with-files
/// even when a stale selector recreates the removed directory.
pub fn is_deleted(dir: &std::path::Path) -> bool {
    if dir.join(".deleted").exists() {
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
        return false;
    }
    Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|db| {
            db.query_row(
                "SELECT deleted FROM session_lifecycle WHERE singleton=1",
                [],
                |r| r.get(0),
            )
        })
        .unwrap_or(false)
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

/// Scrub conversation rows atomically, retaining the daily ledger and tombstone.
pub fn delete(db: &mut Connection) -> rusqlite::Result<()> {
    db.pragma_update(None, "foreign_keys", false)?;
    let result = (|| {
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let tables = tx.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT IN ('session_lifecycle','spend_daily')")?
            .query_map([], |row| row.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        for table in tables {
            tx.execute(
                &format!("DELETE FROM \"{}\"", table.replace('"', "\"\"")),
                [],
            )?;
        }
        tx.execute(
            "UPDATE session_lifecycle SET name=NULL, deleted=1 WHERE singleton=1",
            [],
        )?;
        tx.commit()
    })();
    db.pragma_update(None, "foreign_keys", true)?;
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn migration_from_26_and_delete_preserve_spend() {
        let mut db = Connection::open_in_memory().unwrap();
        crate::schema::migrate(&mut db).unwrap();
        db.execute_batch("DROP TABLE session_lifecycle; PRAGMA user_version=26;")
            .unwrap();
        crate::schema::migrate(&mut db).unwrap();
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
