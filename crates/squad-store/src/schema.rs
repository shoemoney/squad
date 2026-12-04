//! The M1 core/debate schema. Later modes add migrations when built.
use rusqlite::{Connection, TransactionBehavior};
pub const INITIAL: &str = include_str!("../migrations/0001_initial.sql");
/// Newest schema version this build writes.
pub const CURRENT_VERSION: i64 = 28;
include!(concat!(env!("OUT_DIR"), "/migrations.rs"));
/// How long a statement waits for another connection's write lock.
const BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
/// Apply the shared durability and integrity settings to one connection.
pub fn configure(connection: &Connection) -> rusqlite::Result<()> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection
        .execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;")
}
/// Apply the initial schema atomically, once. Foreign keys remain enabled.
pub fn migrate(connection: &mut Connection) -> rusqlite::Result<()> {
    migrate_with_notice(connection)?;
    if let Some(notice) = crate::upgrade_notice::pending_upgrade_notice(connection)? {
        show_upgrade_notice(&notice.text);
    }
    Ok(())
}
/// Completed upgrade disclosure for callers that present their own first screen.
#[derive(Clone, Debug)]
pub struct UpgradeNotice {
    pub recovery_copy: std::path::PathBuf,
    pub text: String,
}
pub fn migrate_with_notice(connection: &mut Connection) -> rusqlite::Result<Option<UpgradeNotice>> {
    let fresh = migrate_with(
        connection,
        CURRENT_VERSION,
        NUMBERED_MIGRATIONS,
        &mut |_, _| Ok(()),
    )?;
    // Legacy callers receive replay too. New callers use the pending reader,
    // whose optional path also represents a missing/unavailable recovery image.
    if let Some(pending) = crate::upgrade_notice::pending_upgrade_notice(connection)? {
        return Ok(pending.recovery_copy.map(|recovery_copy| UpgradeNotice {
            recovery_copy,
            text: pending.text,
        }));
    }
    Ok(fresh)
}
pub fn show_upgrade_notice(notice: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "{notice}");
}
/// Keep these numbered instructions identical in the release documentation.
pub const ROLLBACK_STEPS: &str = "1. Close every Squad process, including MCP servers.\n2. Keep the full upgraded data directory unchanged for later results and billing reconciliation; copy it to a separate data directory for rollback.\n3. In that separate copy, move this session's squad.db and any squad.db-wal, squad.db-shm and squad.db-journal files into a safety folder.\n4. Copy the recovery file named above to that session's squad.db, preserving mode 0600 and keeping the original recovery file. Never lower user_version.\n5. Reopen the separate data root with a compatible older build: squad --data-dir /absolute/path/to/rollback-data -r <session-id>. Version 26 copies support the beta; version 27 copies require a version-27-compatible build. Changes after the snapshot are absent from the restored session.";

fn migration_sql<'a>(version: i64, catalog: &[(i64, &'a str)]) -> rusqlite::Result<&'a str> {
    catalog
        .iter()
        .find(|(number, _)| *number == version)
        .map(|(_, sql)| *sql)
        .ok_or_else(|| {
            rusqlite::Error::InvalidParameterName(format!("squad-missing-migration-{version}"))
        })
}
fn migrate_with(
    connection: &mut Connection,
    target: i64,
    catalog: &[(i64, &str)],
    checkpoint: &mut impl FnMut(&str, i64) -> rusqlite::Result<()>,
) -> rusqlite::Result<Option<UpgradeNotice>> {
    let existing: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if existing > target {
        return Err(rusqlite::Error::InvalidParameterName(
            "squad-newer-schema".into(),
        ));
    }
    configure(connection)?;
    connection.pragma_update(None, "foreign_keys", false)?;
    let result = (|| {
        // Reserve the writer before reading the version or making a recovery
        // image. No DDL, view removal, seed or version update precedes the copy.
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 21 && !tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='room_questions' AND type='table')",[],|r|r.get::<_,bool>(0))? {
            return Err(rusqlite::Error::InvalidParameterName("squad-development-schema".into()));
        }
        if version > target {
            return Err(rusqlite::Error::InvalidParameterName(
                "squad-newer-schema".into(),
            ));
        }
        if version < 0 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let recovery = if version > 0 && version < target {
            crate::migration_recovery::create(&tx, version, target, &mut |stage| {
                checkpoint(stage, target)
            })
            .map_err(|_| crate::migration_recovery::failure())?
        } else {
            None
        };
        // Historical SQL rebuilds replace `work`, which also drops local
        // indexes and triggers. Keep their definitions in the same transaction;
        // migrations own any object they recreate under the same name.
        let dependents = if version < target {
            let mut statement = tx.prepare("SELECT type,name,sql FROM sqlite_schema WHERE (tbl_name='work' AND type IN ('index','trigger') OR type='view' OR type='trigger' AND tbl_name IN (SELECT name FROM sqlite_schema WHERE type='view')) AND sql IS NOT NULL ORDER BY CASE WHEN type='view' THEN 0 ELSE 1 END,type,name")?;
            statement
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            Vec::new()
        };
        for (kind, name, _) in &dependents {
            if kind == "view" {
                tx.execute_batch(&format!("DROP VIEW \"{}\";", name.replace('"', "\"\"")))?;
            }
        }
        // SQL files are discovered and embedded at build time. Historical
        // Rust migrations retain their adapters; future numbered SQL is generic.
        for next in version + 1..=target {
            checkpoint("before_migration", next)?;
            match next {
                24 => migrate_followup_contexts(&tx)?,
                25 => migrate_negative_nancy(&tx, catalog)?,
                28 => {
                    // SQLite cannot conditionally ADD COLUMN. Keep this narrow
                    // replay adapter inside the versioned upgrade transaction.
                    let settled: bool = tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('attempts') WHERE name='settled_cost_micros')",
                        [],
                        |row| row.get(0),
                    )?;
                    if !settled {
                        tx.execute_batch("ALTER TABLE attempts ADD COLUMN settled_cost_micros INTEGER CHECK (settled_cost_micros >= 0);")?;
                    }
                    tx.execute_batch(migration_sql(next, catalog)?)?;
                }
                _ => tx.execute_batch(migration_sql(next, catalog)?)?,
            }
            checkpoint("after_migration", next)?;
        }
        for (_, name, sql) in dependents {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?)",
                [&name],
                |row| row.get(0),
            )?;
            if !exists {
                tx.execute_batch(&sql)?;
            }
        }
        let invalid: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
            [],
            |r| r.get(0),
        )?;
        if invalid {
            return Err(rusqlite::Error::InvalidQuery);
        }
        if version != target {
            tx.pragma_update(None, "user_version", target)?;
        }
        // The numbered migration owns the table. Missing DDL fails closed:
        // never commit an upgrade whose disclosure cannot be replayed.
        if target >= 28
            && let Some(path) = &recovery
        {
            crate::upgrade_notice::record(&tx, version, target, path)?;
            checkpoint("notice_recorded", target)?;
        }
        checkpoint("before_commit", target)?;
        tx.commit()?;
        checkpoint("committed", target)?;
        Ok(recovery.map(|path| UpgradeNotice { text: format!(
            "Session upgraded from saved-data version {version} to {target}. Recovery copy: {:?}.\n{ROLLBACK_STEPS}", path.as_os_str()
        ), recovery_copy: path }))
    })();
    connection.pragma_update(None, "foreign_keys", true)?;
    result
}
fn migrate_negative_nancy(
    tx: &rusqlite::Transaction<'_>,
    catalog: &[(i64, &str)],
) -> rusqlite::Result<()> {
    // Both v0.8 feature branches wrote v24: detect the Nancy layout,
    // then preserve the other branch's contexts and local work objects.
    let nancy: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='negative_nancy_runs')", [], |r| r.get(0),
            )?;
    if nancy {
        migrate_followup_contexts(tx)?;
    } else {
        let mut statement = tx.prepare("SELECT type,name,sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL ORDER BY type,name")?;
        let dependents = statement
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(statement);
        tx.execute_batch(migration_sql(25, catalog)?)?;
        for (kind, name, sql) in dependents {
            tx.execute_batch(&format!(
                "DROP {kind} IF EXISTS \"{}\";",
                name.replace('"', "\"\"")
            ))?;
            tx.execute_batch(&sql)?;
        }
    }
    Ok(())
}

/// Validate a mode-specific reference against the shared contest table.
/// Generic carriers do not confer admission or permission to execute that mode.
pub fn validate_contest_kind(
    connection: &Connection,
    id: squad_protocol::ContestId,
    kind: squad_protocol::ContestKind,
) -> rusqlite::Result<bool> {
    connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=?1 AND kind=?2)",
        rusqlite::params![id.to_string(), kind.as_str()],
        |row| row.get(0),
    )
}

/// Extend only ordinary/contest reply contexts while preserving the complete
/// current work schema, indexes and hold/uniqueness triggers.
fn migrate_followup_contexts(tx: &rusqlite::Transaction<'_>) -> rusqlite::Result<()> {
    let sql: String = tx.query_row(
        "SELECT sql FROM sqlite_schema WHERE type='table' AND name='work'",
        [],
        |r| r.get(0),
    )?;
    let suffix = sql.find('(').ok_or(rusqlite::Error::InvalidQuery)?;
    if sql.contains("context_id='followup:'") {
        return Ok(());
    }
    if sql.matches("context_id = target").count() != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let definition = sql[suffix..].replace(
        "context_id = target",
        "context_id = target
                OR (kind='reply' AND contest_id IS NULL AND step_id IS NULL
                    AND context_id='followup:' || trigger_event_id || ':' || target)
                OR (kind IN ('reply','debate.turn') AND contest_id IS NOT NULL AND step_id IS NULL
                    AND context_id='contest:' || contest_id || ':followup:' || target)",
    );
    let mut statement=tx.prepare("SELECT sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL ORDER BY type,name")?;
    let dependents = statement
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(statement);
    tx.execute_batch("PRAGMA legacy_alter_table=ON;")?;
    tx.execute_batch(&format!("CREATE TABLE work_followup {definition}; INSERT INTO work_followup SELECT * FROM work; DROP TABLE work; ALTER TABLE work_followup RENAME TO work;"))?;
    for sql in dependents {
        tx.execute_batch(&sql)?;
    }
    tx.execute_batch("PRAGMA legacy_alter_table=OFF;")
}

#[cfg(test)]
#[path = "schema_recovery_tests.rs"]
pub(crate) mod recovery_tests;
