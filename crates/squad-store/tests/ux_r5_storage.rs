use squad_store::{Store, StoreError};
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
