//! The M1 core/debate schema. Later modes add migrations when built.
use rusqlite::{Connection, TransactionBehavior};
pub const INITIAL: &str = include_str!("../../migrations/0001_initial.sql");
/// Newest schema version this build writes.
const CURRENT_VERSION: i64 = 27;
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
    migrate_to_version(connection, CURRENT_VERSION)
}
/// Build the actual v26 shape without applying the v27 lifecycle migration.
pub fn migrate26(connection: &mut Connection) -> rusqlite::Result<()> {
    migrate_to_version(connection, 26)
}
fn migrate_to_version(connection: &mut Connection, current_version: i64) -> rusqlite::Result<()> {
    configure(connection)?;
    connection.pragma_update(None, "foreign_keys", false)?;
    let result = (|| {
        // Take the write lock before the first read. SQLite skips the busy
        // handler when a read transaction upgrades to a write, so a deferred
        // transaction fails at once with SQLITE_BUSY while another connection
        // (the room writer) is mid-commit.
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 21 && !tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='room_questions' AND type='table')",[],|r|r.get::<_,bool>(0))? {
            return Err(rusqlite::Error::InvalidParameterName("squad-development-schema".into()));
        }
        if version > current_version {
            return Err(rusqlite::Error::InvalidParameterName(
                "squad-newer-schema".into(),
            ));
        }
        // Historical SQL rebuilds replace `work`, which also drops local
        // indexes and triggers. Keep their definitions in the same transaction;
        // migrations own any object they recreate under the same name.
        let dependents = if version < current_version {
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
        if version == 0 {
            tx.execute_batch(INITIAL)?;
        }
        if version < 2 {
            tx.execute_batch(include_str!("../../migrations/0002_tournament.sql"))?;
        }
        if version < 3 {
            tx.execute_batch(include_str!("../../migrations/0003_census.sql"))?;
        }
        if version < 4 {
            tx.execute_batch(include_str!("../../migrations/0004_crosscheck.sql"))?;
        }
        if version < 5 {
            tx.execute_batch(include_str!("../../migrations/0005_survey.sql"))?;
        }
        if version < 6 {
            tx.execute_batch(include_str!("../../migrations/0006_grill.sql"))?;
        }
        if version < 7 {
            tx.execute_batch(include_str!("../../migrations/0007_probe.sql"))?;
        }
        if version < 8 {
            tx.execute_batch(include_str!("../../migrations/0008_alias_cache.sql"))?;
        }
        if version < 9 {
            tx.execute_batch(include_str!("../../migrations/0009_new_modes.sql"))?;
        }
        if version < 10 {
            tx.execute_batch(include_str!("../../migrations/0010_forge.sql"))?;
        }
        if version < 11 {
            tx.execute_batch(include_str!("../../migrations/0011_forecast.sql"))?;
        }
        if version < 12 {
            tx.execute_batch(include_str!("../../migrations/0012_decide.sql"))?;
        }
        if version < 13 {
            tx.execute_batch(include_str!("../../migrations/0013_negotiate.sql"))?;
        }
        if version < 14 {
            tx.execute_batch(include_str!("../../migrations/0014_blow_it_up.sql"))?;
        }
        if version < 15 {
            tx.execute_batch(include_str!("../../migrations/0015_readback.sql"))?;
        }
        if version < 16 {
            tx.execute_batch(include_str!("../../migrations/0016_debug.sql"))?;
        }
        if version < 17 {
            tx.execute_batch(include_str!("../../migrations/0017_trace.sql"))?;
        }
        if version < 18 {
            tx.execute_batch(include_str!("../../migrations/0018_rank.sql"))?;
        }
        if version < 19 {
            tx.execute_batch(include_str!("../../migrations/0019_tune.sql"))?;
        }
        if version < 20 {
            tx.execute_batch(include_str!("../../migrations/0020_bass_ackwards_prd.sql"))?;
        }
        if version < 21 {
            tx.execute_batch(include_str!("../../migrations/0021_room_questions.sql"))?;
        }
        if version < 22 {
            tx.execute_batch(include_str!("../../migrations/0022_tournament_peers.sql"))?;
        }
        if version < 23 {
            tx.execute_batch(include_str!("../../migrations/0023_review_constraints.sql"))?;
        }
        if version < 24 {
            migrate_followup_contexts(&tx)?;
        }
        if version < 25 {
            // Both v0.8 feature branches wrote v24: detect the Nancy layout,
            // then preserve the other branch's contexts and local work objects.
            let nancy: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='negative_nancy_runs')", [], |r| r.get(0),
            )?;
            if nancy {
                migrate_followup_contexts(&tx)?;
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
                tx.execute_batch(include_str!("../../migrations/0025_negative_nancy.sql"))?;
                for (kind, name, sql) in dependents {
                    tx.execute_batch(&format!(
                        "DROP {kind} IF EXISTS \"{}\";",
                        name.replace('"', "\"\"")
                    ))?;
                    tx.execute_batch(&sql)?;
                }
            }
        }
        if version < 26 {
            tx.execute_batch(include_str!("../../migrations/0026_judge_replacements.sql"))?;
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
        if version < 27 && current_version >= 27 {
            tx.execute_batch(include_str!("../../migrations/0027_session_lifecycle.sql"))?;
        }
        if version != current_version {
            tx.pragma_update(None, "user_version", current_version)?;
        }
        tx.commit()
    })();
    connection.pragma_update(None, "foreign_keys", true)?;
    result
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
