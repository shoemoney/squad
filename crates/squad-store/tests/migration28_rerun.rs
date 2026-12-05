//! Replay 0028 through the real runner on populated disposable version-28 data.
#[allow(dead_code)]
#[path = "fixtures/schema_v27.rs"]
mod schema_v27;

use rusqlite::{
    Connection,
    trace::{TraceEvent, TraceEventCodes},
};
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

const SQL28: &str = include_str!("../migrations/0028_settled_cost.sql");
const CHILD_DB: &str = "SQUAD_MIGRATION28_RERUN_DB";

fn normalized(sql: &str) -> String {
    sql.lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .trim_end_matches(';')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn migration_statements() -> Vec<String> {
    // Numbered 0028 has only ordinary SQL statements; comments are stripped
    // before splitting so punctuation in prose cannot invent checkpoints.
    SQL28
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n")
        .split(';')
        .map(normalized)
        .filter(|sql| !sql.is_empty())
        .collect()
}

fn populated27(path: &Path) -> Value {
    let mut db = Connection::open(path).unwrap();
    schema_v27::migrate(&mut db).unwrap();
    db.execute_batch("INSERT INTO spend_daily VALUES('2026-12-04',26,41,1);
        INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,outcome,reported_cost_micros,estimated_cost_usd,unresolved)
        VALUES('receipt',1,1,'native','native','real-seven','fixture/model','2026-12-04','2026-12-04T00:00:00Z','completed',7,NULL,0),
              ('estimate',1,1,'native','native',NULL,'fixture/model','2026-12-04','2026-12-04T00:00:00Z','failed',NULL,0.000013,0),
              ('unknown',1,1,'native','native',NULL,'fixture/model','2026-12-04','2026-12-04T00:00:00Z','unknown',NULL,NULL,1);").unwrap();
    let snapshot = facts(&db);
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    snapshot
}

fn populated(path: &Path) -> Value {
    populated27(path);
    let mut db = Connection::open(path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    let backfill: (i64, i64) = db.query_row("SELECT (SELECT settled_cost_micros FROM attempts WHERE work_id='receipt'),(SELECT settled_cost_micros FROM attempts WHERE work_id='estimate')", [], |r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(
        backfill,
        (7, 13),
        "genuine v27 facts backfill on their first upgrade"
    );
    // Integer authority can subsequently be corrected independently of the
    // retained legacy REAL estimate. Replaying an upgrade must not undo it.
    db.execute_batch("UPDATE attempts SET settled_cost_micros=19 WHERE work_id='estimate';
        INSERT INTO admission_runs VALUES('retained-run',1000,48);
        INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,original_fingerprint,original_amount_micros,original_choice,amount_micros,remaining_micros,held_micros,choice,approved,day)
        VALUES('retained-run','retained-job','accepted-contract','{}','original-contract',67,'paid',67,0,0,'paid',1,'2026-12-04');
        INSERT INTO admission_approvals VALUES('retained-approval','retained-run','retained-job','accepted-contract',67,'paid',1,1);
        INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at,provider_request_id,work_id,attempt,settled_cost_micros,estimated,receipt_fingerprint)
        VALUES('received-start','retained-run','retained-job','receipt:1','accepted-contract',26,'2026-12-04','settled','2026-12-04T00:00:00Z','real-seven','receipt',1,7,0,'receipt-seven'),
              ('unknown-start','retained-run','retained-job','unknown:1','accepted-contract',41,'2026-12-04','unknown','2026-12-04T00:00:00Z',NULL,'unknown',1,NULL,0,NULL);
        INSERT INTO retired_billing_evidence VALUES('receipt',1,'paid','fixture/model');
        CREATE TABLE rerun_settled_touches(work_id TEXT NOT NULL);
        CREATE TRIGGER rerun_preserve_settled_authority AFTER UPDATE OF settled_cost_micros ON attempts
        BEGIN INSERT INTO rerun_settled_touches VALUES(NEW.work_id); END;").unwrap();
    let snapshot = facts(&db);
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    snapshot
}

fn facts(db: &Connection) -> Value {
    let mut result = serde_json::Map::new();
    for table in [
        "attempts",
        "spend_daily",
        "reservations",
        "admission_runs",
        "admission_jobs",
        "admission_approvals",
        "admission_starts",
        "retired_billing_evidence",
        "rerun_settled_touches",
        "upgrade_notice_pending",
    ] {
        let exists: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?)",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        if !exists {
            result.insert(table.into(), Value::Null);
            continue;
        }
        let mut query = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = query.column_count();
        let rows = query
            .query_map([], |row| {
                Ok((0..columns)
                    .map(|column| format!("{:?}", row.get_ref(column).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        result.insert(table.into(), json!(rows));
    }
    Value::Object(result)
}
fn version(db: &Connection) -> i64 {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}
fn assert_valid(db: &Connection) {
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        0
    );
    for name in [
        "tournament_work_slot",
        "admission_live_scope",
        "admission_work_attempt",
        "admission_generation_send",
    ] {
        assert!(
            db.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='index' AND name=?)",
                [name],
                |r| r.get::<_, bool>(0)
            )
            .unwrap(),
            "{name}"
        );
    }
}

#[test]
fn populated_28_replays_0028_without_touching_settled_authority() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("replay.sqlite");
    let expected = populated(&path);
    for _ in 0..2 {
        let mut db = Connection::open(&path).unwrap();
        assert_eq!(version(&db), 28);
        // This is a disposable test image. Marking it 27 forces the actual
        // runner to reapply 0028; merely opening version28 would skip the SQL.
        db.pragma_update(None, "user_version", 27).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        assert_eq!(version(&db), 28);
        assert_eq!(
            facts(&db),
            expected,
            "rerun must preserve receipts, estimates, unknown holds, approvals and lineage"
        );
        assert_valid(&db);
    }
}

#[test]
fn migration28_rerun_writer_child() {
    let Some(path) = std::env::var_os(CHILD_DB) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let kill = std::env::var("SQUAD_MIGRATION28_KILL_AFTER")
        .ok()
        .map(|n| n.parse::<usize>().unwrap());
    let statements = migration_statements();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = seen.clone();
    let inventory = path.with_extension("statements.json");
    let mut db = Connection::open(&path).unwrap();
    db.trace_v2(
        TraceEventCodes::SQLITE_TRACE_PROFILE,
        Some(move |event: TraceEvent<'_>| {
            let TraceEvent::Profile(statement, _) = event else {
                return;
            };
            let sql = normalized(&statement.sql());
            // The runner owns SQLite's conditional ADD COLUMN because SQLite
            // cannot spell ALTER TABLE ADD COLUMN IF NOT EXISTS in numbered SQL.
            let guarded_column = sql
                .to_ascii_uppercase()
                .starts_with("ALTER TABLE ATTEMPTS ADD COLUMN SETTLED_COST_MICROS");
            if !statements.contains(&sql) && !guarded_column {
                return;
            }
            let mut seen = captured.lock().unwrap();
            seen.push(sql);
            std::fs::write(&inventory, serde_json::to_vec(&*seen).unwrap()).unwrap();
            if kill == Some(seen.len()) {
                std::process::exit(73);
            }
        }),
    )
    .unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    assert!(
        kill.is_none(),
        "requested migration SQL checkpoint was not reached"
    );
    assert_eq!(version(&db), 28);
    assert!(
        !seen.lock().unwrap().is_empty(),
        "the real runner must execute numbered 0028 statements"
    );
}

fn child(path: &Path, after: Option<usize>) -> std::process::Output {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "migration28_rerun_writer_child", "--nocapture"])
        .env(CHILD_DB, path);
    if let Some(after) = after {
        command.env("SQUAD_MIGRATION28_KILL_AFTER", after.to_string());
    }
    command.output().unwrap()
}

fn assert_28_objects_absent(db: &Connection) {
    let added: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('attempts') WHERE name='settled_cost_micros'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(added, 0, "uncommitted column creation must roll back");
    for table in [
        "admission_runs",
        "admission_jobs",
        "admission_approvals",
        "admission_starts",
        "retired_billing_evidence",
        "upgrade_notice_pending",
    ] {
        let exists: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=? AND type='table')",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        assert!(
            !exists,
            "fresh v27 must not retain interrupted table {table}"
        );
    }
}

fn assert_fresh_upgrade(db: &Connection, expected: &Value) {
    let after = facts(db);
    assert_eq!(after["upgrade_notice_pending"].as_array().unwrap().len(), 1);
    let mut attempts = after["attempts"].clone();
    let before_rows = expected["attempts"].as_array().unwrap();
    let after_rows = attempts.as_array_mut().unwrap();
    assert_eq!(after_rows.len(), before_rows.len());
    for (row, old) in after_rows.iter_mut().zip(before_rows) {
        let row = row.as_array_mut().unwrap();
        assert_eq!(row.len(), old.as_array().unwrap().len() + 1);
        row.pop(); // The guarded ALTER appends the sole new attempts column.
    }
    assert_eq!(
        attempts, expected["attempts"],
        "all original attempt facts survive first upgrade"
    );
    assert_eq!(after["spend_daily"], expected["spend_daily"]);
    assert_eq!(after["reservations"], expected["reservations"]);
    let costs: (i64,i64,Option<i64>) = db.query_row(
        "SELECT (SELECT settled_cost_micros FROM attempts WHERE work_id='receipt'),(SELECT settled_cost_micros FROM attempts WHERE work_id='estimate'),(SELECT settled_cost_micros FROM attempts WHERE work_id='unknown')", [], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert_eq!(costs, (7, 13, None));
    for table in [
        "admission_runs",
        "admission_jobs",
        "admission_approvals",
        "admission_starts",
        "retired_billing_evidence",
    ] {
        assert_eq!(
            after[table],
            json!([]),
            "new financial tables start empty: {table}"
        );
    }
}

fn interrupted_profile(replay: bool) {
    let baseline = tempfile::tempdir().unwrap();
    let baseline_path = baseline.path().join("baseline.sqlite");
    if replay {
        populated(&baseline_path);
    } else {
        populated27(&baseline_path);
    }
    Connection::open(&baseline_path)
        .unwrap()
        .pragma_update(None, "user_version", 27)
        .unwrap();
    let output = child(&baseline_path, None);
    assert!(
        output.status.success(),
        "rerun baseline: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let statements: Vec<String> = serde_json::from_slice(
        &std::fs::read(baseline_path.with_extension("statements.json")).unwrap(),
    )
    .unwrap();
    assert!(!statements.is_empty());
    let alters = statements
        .iter()
        .filter(|sql| {
            sql.to_ascii_uppercase()
                .starts_with("ALTER TABLE ATTEMPTS ADD COLUMN SETTLED_COST_MICROS")
        })
        .count();
    assert_eq!(
        alters,
        usize::from(!replay),
        "fresh upgrade must trace the guarded ALTER exactly once; populated replay skips it"
    );
    for after in 1..=statements.len() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("interrupted.sqlite");
        let expected = if replay {
            populated(&path)
        } else {
            populated27(&path)
        };
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", 27)
            .unwrap();
        let output = child(&path, Some(after));
        assert_eq!(
            output.status.code(),
            Some(73),
            "after statement {after} {:?}: {} {}",
            statements[after - 1],
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let mut db = Connection::open(&path).unwrap();
        assert_eq!(
            version(&db),
            27,
            "an interrupted runner must not publish version28"
        );
        assert_eq!(
            facts(&db),
            expected,
            "statement {after}: entire migration transaction rolls back"
        );
        if replay {
            assert_valid(&db);
        } else {
            assert_28_objects_absent(&db);
        }
        squad_store::schema::migrate(&mut db).unwrap();
        assert_eq!(version(&db), 28);
        if replay {
            assert_eq!(
                facts(&db),
                expected,
                "statement {after}: resumed migration must not rewrite settled receipts"
            );
        } else {
            assert_fresh_upgrade(&db, &expected);
        }
        assert_valid(&db);
    }
    println!(
        "MIGRATION28_SQL_KILL_PROFILE replay={replay} checkpoints={}",
        statements.len()
    );
}

#[test]
fn every_0028_statement_rolls_back_on_process_exit_and_replays_on_reopen() {
    interrupted_profile(false);
    interrupted_profile(true);
}
