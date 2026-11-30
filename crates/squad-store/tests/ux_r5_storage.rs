use squad_store::{Store, StoreError};
#[test]
fn full_store_reports_cause_rolls_back_and_can_reopen() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let store = Store::open(&path).unwrap();
    store.call(|db| {
        db.execute_batch("CREATE TABLE retained(value BLOB); INSERT INTO retained VALUES ('before'); PRAGMA wal_checkpoint(TRUNCATE);")?;
        let pages: i64 = db.query_row("PRAGMA page_count", [], |r| r.get(0))?;
        db.pragma_update(None, "max_page_count", pages)?;
        Ok(())
    }).unwrap();
    let error = store
        .call(|db| {
            let tx = db.transaction()?;
            tx.execute("INSERT INTO retained VALUES (zeroblob(1048576))", [])?;
            tx.commit()?;
            Ok(())
        })
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("disk is full")
            && error.contains("Free space")
            && error.contains(path.to_str().unwrap()),
        "{error}"
    );
    store
        .call(|db| {
            db.pragma_update(None, "max_page_count", 1_000_000)?;
            db.execute("INSERT INTO retained VALUES ('after')", [])?;
            Ok(())
        })
        .unwrap();
    store.close();
    let reopened = Store::open(&path).unwrap();
    let count = reopened
        .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM retained", [], |r| r.get::<_, i64>(0))?))
        .unwrap();
    assert_eq!(count, 2, "failed transaction must not be partially stored");
    reopened.close();
}
#[test]
fn readonly_and_permission_errors_explain_the_repair_without_sql() {
    for (code, phrase) in [
        (rusqlite::ffi::SQLITE_READONLY, "read-only"),
        (rusqlite::ffi::SQLITE_PERM, "permission denied"),
        (rusqlite::ffi::SQLITE_IOERR, "drive could not read or write"),
    ] {
        let error = StoreError::Sql(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some("PRIVATE SQL TEXT".into()),
        ))
        .at_path(std::path::Path::new("/owned/session/squad.db"))
        .to_string();
        assert!(
            error.contains(phrase)
                && error.contains("retry")
                && error.contains("/owned/session/squad.db"),
            "{error}"
        );
        assert!(!error.contains("PRIVATE"));
    }
}

#[test]
fn failed_background_write_publishes_diagnostic_outside_the_failed_transaction() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path().join("squad.db")).unwrap();
    let errors = store.errors();
    store
        .call(|db| {
            db.execute_batch("PRAGMA query_only=ON")?;
            Ok(())
        })
        .unwrap();
    assert!(
        store
            .call(|db| {
                db.execute_batch("CREATE TABLE cannot_write(x)")?;
                Ok(())
            })
            .is_err()
    );
    let diagnostic = errors.lock().unwrap().take().unwrap();
    assert!(
        diagnostic.contains("read-only") && diagnostic.contains("Make the data directory writable")
    );
    store
        .call(|db| {
            db.execute_batch("PRAGMA query_only=OFF; CREATE TABLE recovered(x)")?;
            Ok(())
        })
        .unwrap();
    store.close();
}
