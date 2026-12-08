use rusqlite::Connection;
use squad_store::schema;

// Exercise the previous writer's actual guard, not a mirror in the new writer.
#[allow(dead_code)]
#[path = "fixtures/schema_v27.rs"]
mod schema_v27;

#[test]
fn saved26_and27_upgrade_create_durable_pending_notice_with_the_verified_copy() {
    for from in [26, 27] {
        let dir = tempfile::tempdir().unwrap();
        // SQLite resolves /var to /private/var on macOS. Start with that
        // physical directory so exact stored path-byte assertions stay exact.
        let root = dir.path().canonicalize().unwrap();
        let path = root.join("squad.db");
        let mut db = Connection::open(&path).unwrap();
        if from == 26 {
            schema_v27::migrate26(&mut db).unwrap();
        } else {
            populate27(&mut db);
        }
        let before = snapshot(&db);
        schema::migrate(&mut db).unwrap();
        assert_empty_financial_tables(&db);
        assert_eq!(db.query_row("SELECT count(*) FROM sqlite_schema WHERE type='table' AND name='upgrade_notice_pending'",[],|r|r.get::<_,i64>(0)).unwrap(),1);
        let notice:(i64,i64,Vec<u8>,Option<String>,String)=db.query_row("SELECT from_version,to_version,recovery_path,copy_error,created_at FROM upgrade_notice_pending WHERE singleton=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap();
        assert_eq!((notice.0, notice.1), (from, 28));
        assert_eq!(notice.3, None);
        assert!(!notice.4.is_empty());
        let copies = recovery_copies_for(&root, from);
        assert_eq!(copies.len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            assert_eq!(notice.2, copies[0].as_os_str().as_bytes());
        }
        let copy = Connection::open(&copies[0]).unwrap();
        assert_eq!(
            copy.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            from
        );
        for (table, columns, rows) in before {
            assert_eq!(
                table_rows(&db, &table, &columns),
                rows,
                "upgrade changed {table}"
            );
        }
        schema::migrate(&mut db).unwrap();
        let replay:(i64,i64,Vec<u8>,Option<String>,String)=db.query_row("SELECT from_version,to_version,recovery_path,copy_error,created_at FROM upgrade_notice_pending WHERE singleton=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap();
        assert_eq!(
            replay, notice,
            "a reopen must not acknowledge or replace the notice"
        );
    }
}

#[test]
fn old_schema27_writer_refuses_new_settled_billing_before_writing() {
    let mut db = Connection::open_in_memory().unwrap();
    schema::migrate(&mut db).unwrap();
    db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',500000,0,0)",[]).unwrap();
    let before: i64 = db
        .query_row("SELECT spent_micros FROM spend_daily", [], |r| r.get(0))
        .unwrap();
    let error = schema_v27::migrate(&mut db)
        .expect_err("old schema27 writer must not reinterpret settled estimates");
    assert!(
        error.to_string().contains("squad-newer-schema"),
        "{error:?}"
    );
    assert_eq!(
        db.query_row("SELECT spent_micros FROM spend_daily", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        before
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        28
    );
}

#[test]
fn schema27_settlements_backfill_only_safe_authority_without_recharging() {
    let mut db = Connection::open_in_memory().unwrap();
    populate27(&mut db);
    let before = snapshot(&db);
    schema::migrate(&mut db).unwrap();
    schema::migrate(&mut db).unwrap();
    assert_empty_financial_tables(&db);
    for (table, columns, rows) in before {
        assert_eq!(
            table_rows(&db, &table, &columns),
            rows,
            "migration changed saved rows in {table}"
        );
    }
    let costs: Vec<(String, Option<i64>)> = db
        .prepare("SELECT work_id,settled_cost_micros FROM attempts ORDER BY work_id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        costs,
        vec![
            ("estimated".into(), Some(500000)),
            ("finite_overflow".into(), None),
            ("infinite".into(), None),
            ("large_receipt".into(), Some(i64::MAX)),
            ("micro_overflow".into(), None),
            ("nan".into(), None),
            ("next_float".into(), None),
            ("precision_lost".into(), None),
            ("reported".into(), Some(125000)),
            ("safe_limit".into(), Some((1_i64 << 50) - 1)),
            ("too_precise".into(), None),
            ("unknown".into(), None),
            ("zero_estimate".into(), Some(0)),
            ("zero_receipt".into(), Some(0))
        ]
    );
    assert_eq!(
        db.query_row(
            "SELECT spent_micros+reserved_micros FROM spend_daily WHERE day='2026-12-04'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        875000
    );
    let original_charge = (1_i64 << 53) + 1;
    let legacy_float: f64 = db
        .query_row(
            "SELECT estimated_cost_usd FROM attempts WHERE work_id='precision_lost'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_ne!(
        (legacy_float * 1_000_000.).round() as i64,
        original_charge,
        "the old float genuinely lost the charged integer; migration cannot reconstruct it"
    );
    assert_eq!(
        db.query_row(
            "SELECT spent_micros FROM spend_daily WHERE day='2026-12-06'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        original_charge
    );
}

type Rows = Vec<Vec<rusqlite::types::Value>>;
const MIGRATION_28_FINANCIAL_TABLES: [&str; 5] = [
    "admission_runs",
    "admission_jobs",
    "admission_approvals",
    "admission_starts",
    "retired_billing_evidence",
];

fn assert_empty_financial_tables(db: &Connection) {
    for table in MIGRATION_28_FINANCIAL_TABLES {
        assert_eq!(
            db.query_row(
                "SELECT strict FROM pragma_table_list WHERE name=? AND type='table'",
                [table],
                |r| r.get::<_, i64>(0),
            )
            .unwrap(),
            1,
            "{table} must be STRICT"
        );
        assert_eq!(
            db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            0,
            "upgrading must not invent financial evidence in {table}"
        );
    }
}

fn assert_no_financial_tables(db: &Connection) {
    for table in MIGRATION_28_FINANCIAL_TABLES {
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name=?",
                [table],
                |r| r.get::<_, i64>(0),
            )
            .unwrap(),
            0,
            "failed0028 must not leave {table}"
        );
    }
}

#[test]
fn genuine_schema26_upgrade_adds_empty_admission_tables_without_changing_old_rows() {
    let mut db = Connection::open_in_memory().unwrap();
    schema_v27::migrate26(&mut db).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        26
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name='session_lifecycle'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap(),
        0,
        "fixture must never have applied0027"
    );
    db.execute(
        "INSERT INTO spend_daily VALUES ('2026-12-04',123,456,0)",
        [],
    )
    .unwrap();
    let before = snapshot(&db);
    schema::migrate(&mut db).unwrap();
    schema::migrate(&mut db).unwrap();
    assert_empty_financial_tables(&db);
    for (table, columns, rows) in before {
        assert_eq!(table_rows(&db, &table, &columns), rows, "changed {table}");
    }
}

#[test]
fn failure_after_admission_creation_rolls_back_all0028_tables_and_old_rows() {
    let mut db = Connection::open_in_memory().unwrap();
    populate27(&mut db);
    // The last CREATE TABLE collides after the preceding admission tables were
    // created, proving transaction rollback rather than just an early failure.
    db.execute_batch("CREATE INDEX admission_starts ON spend_daily(day);")
        .unwrap();
    let before = snapshot(&db);
    let error = schema::migrate(&mut db).unwrap_err();
    assert!(error.to_string().contains("admission_starts"), "{error:?}");
    assert_no_financial_tables(&db);
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        27
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='index' AND name='admission_starts' AND tbl_name='spend_daily'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap(),
        1,
        "the preexisting index survives rollback"
    );
    for (table, columns, rows) in before {
        assert_eq!(table_rows(&db, &table, &columns), rows, "changed {table}");
    }
}

#[test]
fn precision_lost_legacy_charge_never_corrects_from_an_invented_zero() {
    use squad_protocol::*;
    let mut db = Connection::open_in_memory().unwrap();
    populate27(&mut db);
    let work = WorkId::new();
    db.execute(
        "UPDATE attempts SET work_id=? WHERE work_id='precision_lost'",
        [work.to_string()],
    )
    .unwrap();
    schema::migrate(&mut db).unwrap();
    let before = squad_store::accounting::daily(&db, "2026-12-06").unwrap();
    let now = chrono::Utc::now();
    let record = UsageRecord {
        work_id: work,
        attempt: 1,
        target: Target::Member("alice".parse().unwrap()),
        context_id: ContextId("alice".into()),
        model: Text::new("test/model").unwrap(),
        provider_request_id: Some("late".into()),
        started_at: now,
        ended_at: Some(now),
        outcome: UsageOutcome::Failed,
        usage: Some(Usage {
            input_tokens: 1,
            output_tokens: 1,
            cost_usd: Some(0.125),
        }),
        day: "2026-12-06".into(),
        debate_id: None,
        case_id: None,
        contest_id: None,
        response_model: None,
        estimated_cost_usd: None,
        provider_metadata: Default::default(),
    };
    for _ in 0..2 {
        let error = squad_store::accounting::reconcile(&db, &record)
            .expect_err("lost integer baseline must require explicit recovery");
        assert!(error.to_string().contains("baseline"), "{error}");
        assert_eq!(
            squad_store::accounting::daily(&db, "2026-12-06").unwrap(),
            before
        );
    }
}
type TableSnapshot = (String, Vec<String>, Rows);
fn snapshot(db: &Connection) -> Vec<TableSnapshot> {
    let tables:Vec<String>=db.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name").unwrap().query_map([],|r|r.get(0)).unwrap().collect::<Result<_,_>>().unwrap();
    tables
        .into_iter()
        .map(|table| {
            let columns: Vec<String> = db
                .prepare(&format!("PRAGMA table_info(\"{table}\")"))
                .unwrap()
                .query_map([], |r| r.get(1))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            let rows = table_rows(db, &table, &columns);
            (table, columns, rows)
        })
        .collect()
}
fn table_rows(db: &Connection, table: &str, columns: &[String]) -> Rows {
    let cols = columns
        .iter()
        .map(|c| format!("\"{}\"", c.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(",");
    db.prepare(&format!("SELECT {cols} FROM \"{table}\" ORDER BY {cols}"))
        .unwrap()
        .query_map([], |r| {
            (0..columns.len())
                .map(|i| r.get(i))
                .collect::<Result<Vec<_>, _>>()
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn schema28_releases_replaced_tournament_seats_but_never_a_second_live_reply() {
    let mut db = Connection::open_in_memory().unwrap();
    schema_v27::migrate(&mut db).unwrap();
    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'seat-event','main',1,1,'user.message','request','me','[\"me\"]','{}','2026-12-04T00:00:00Z','2026-12-04T00:00:00Z',1,0,1)",[]).unwrap();
    db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES ('seats','tournament',1,1,'{}',0)",[]).unwrap();
    seat_row(&db, "old", "failed").unwrap();
    db.execute(
        "UPDATE work SET scheduling_meta='{\"replacedBy\":\"next\"}' WHERE work_id='old'",
        [],
    )
    .unwrap();
    let before = snapshot(&db);
    schema::migrate(&mut db).unwrap();
    for (table, columns, rows) in before {
        assert_eq!(
            table_rows(&db, &table, &columns),
            rows,
            "migration changed {table}"
        );
    }
    seat_row(&db, "next", "queued").expect("marked old seat must permit its replacement");
    assert!(
        seat_row(&db, "duplicate", "queued").is_err(),
        "two live replies still collide"
    );
    db.execute("UPDATE work SET status='failed' WHERE work_id='next'", [])
        .unwrap();
    db.execute(
        "UPDATE work SET scheduling_meta='{\"replacedBy\":\"third\"}' WHERE work_id='next'",
        [],
    )
    .unwrap();
    seat_row(&db, "third", "queued").expect("a second replacement must also work");
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        3
    );
}
fn seat_row(db: &Connection, id: &str, status: &str) -> rusqlite::Result<usize> {
    db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch,runnable,contest_id,round,replay) VALUES (?,'reply','alice','alice',1,'seat-event',?,'source',?,1,1,'seats',1,0)",rusqlite::params![id,format!("message-{id}"),status])
}

#[test]
fn slot_index_and_reader_treat_nullable_or_malformed_legacy_metadata_as_live() {
    // Stock27 forbids these values. A relaxed legacy shape exercises the belt-and-braces predicate.
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE attempts(reported_cost_micros INTEGER,estimated_cost_usd REAL,unresolved INTEGER,settled_cost_micros INTEGER); CREATE TABLE work(work_id TEXT,kind TEXT,contest_id TEXT,round INTEGER,replay INTEGER,target TEXT,debate_id TEXT,scheduling_meta TEXT); CREATE UNIQUE INDEX tournament_work_slot ON work(contest_id,round,replay,target) WHERE kind='reply' AND round IS NOT NULL AND debate_id IS NULL;").unwrap();
    let contest = squad_protocol::ContestId::new();
    let cases = [
        None,
        Some(""),
        Some("not json"),
        Some("{}"),
        Some("{\"replacedBy\":null}"),
        Some("{\"replacedBy\":\"new\"}"),
    ];
    for (i, meta) in cases.iter().enumerate() {
        db.execute(
            "INSERT INTO work VALUES (?,'reply',?,1,0,?,NULL,?)",
            rusqlite::params![
                format!("old{i}"),
                contest.to_string(),
                format!("member{i}"),
                meta
            ],
        )
        .unwrap();
    }
    db.execute_batch(include_str!("../migrations/0028_settled_cost.sql"))
        .unwrap();
    for (i, _) in cases.iter().enumerate() {
        let target = squad_protocol::Target::Member(format!("member{i}").parse().unwrap());
        assert_eq!(
            squad_store::work::live_tournament_slot(&db, contest, 1, 0, &target).unwrap(),
            i < 4
        );
        let inserted = db.execute(
            "INSERT INTO work VALUES (?,'reply',?,1,0,?,NULL,'{}')",
            rusqlite::params![format!("new{i}"), contest.to_string(), format!("member{i}")],
        );
        assert_eq!(
            inserted.is_err(),
            i < 4,
            "index and reader disagree for {i}"
        );
    }
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE scheduling_meta IS NULL",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
}

fn populate27(db: &mut Connection) {
    schema_v27::migrate(db).unwrap();

    db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'queued-event','main',1,1,'user.message','request','me','[\"me\"]','{}','2026-12-04T00:00:00Z','2026-12-04T00:00:00Z',1,0,1)",[]).unwrap();
    db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch,runnable) VALUES('queued','reply','alice','alice',1,'queued-event','message','source','queued',1,1)",[]).unwrap();
    db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES ('cap-contest','forge',1,1,'{}',0,'plan','{\"settings\":{\"remainingBudgetCapMicros\":1000000}}')",[]).unwrap();
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,attempt,plan_id,contest_id,amount_usd,unresolved,day,amount_micros) VALUES ('open-hold',1,'unknown',1,'plan','cap-contest',0.25,1,'2026-12-04',250000)",[]).unwrap();
    for (id, reported, estimated, unresolved) in [
        ("estimated", None, Some(0.5), 0),
        ("reported", Some(125000), Some(0.5), 0),
        ("unknown", None, Some(0.25), 1),
    ] {
        db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,reported_cost_micros,estimated_cost_usd,unresolved) VALUES (?,1,1,'alice','alice','test/model','2026-12-04','2026-12-04T00:00:00Z','2026-12-04T00:01:00Z','failed',?,?,?)",rusqlite::params![id,reported,estimated,unresolved]).unwrap();
    }
    db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',625000,250000,1)",[]).unwrap();
    // These values are legal in the old STRICT schema. NaN is stored as SQL NULL.
    // The precision-lost row uses the previous finalizer's actual float conversion.
    for (id, reported, estimated, day) in [
        ("finite_overflow", None, Some(1e20), "2026-12-07"),
        ("infinite", None, Some(f64::INFINITY), "2026-12-07"),
        ("micro_overflow", None, Some(f64::MAX), "2026-12-07"),
        ("nan", None, Some(f64::NAN), "2026-12-07"),
        (
            "next_float",
            None,
            Some(f64::from_bits(
                (((1_i64 << 50) - 1) as f64 / 1_000_000.).to_bits() + 1,
            )),
            "2026-12-07",
        ),
        ("zero_estimate", None, Some(0.), "2026-12-07"),
        (
            "precision_lost",
            None,
            Some(((1_i64 << 53) + 1) as f64 / 1_000_000.),
            "2026-12-06",
        ),
        (
            "safe_limit",
            None,
            Some(((1_i64 << 50) - 1) as f64 / 1_000_000.),
            "2026-12-08",
        ),
        (
            "too_precise",
            None,
            Some((1_i64 << 50) as f64 / 1_000_000.),
            "2026-12-07",
        ),
        (
            "large_receipt",
            Some(i64::MAX),
            Some(f64::INFINITY),
            "2026-12-05",
        ),
        ("zero_receipt", Some(0), Some(f64::INFINITY), "2026-12-07"),
    ] {
        db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,reported_cost_micros,estimated_cost_usd,unresolved) VALUES (?,1,1,'alice','alice','test/model',?,'2026-12-04T00:00:00Z','2026-12-04T00:01:00Z','failed',?,?,0)",rusqlite::params![id,day,reported,estimated]).unwrap();
    }
    for (day, spent) in [
        ("2026-12-05", i64::MAX),
        ("2026-12-06", (1_i64 << 53) + 1),
        ("2026-12-07", 0),
        ("2026-12-08", (1_i64 << 50) - 1),
    ] {
        db.execute(
            "INSERT INTO spend_daily VALUES (?, ?,0,0)",
            rusqlite::params![day, spent],
        )
        .unwrap();
    }
}

#[test]
fn actual0028_first_pending_step_has_a_private_standalone_v27_recovery_copy() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let mut db = Connection::open(&path).unwrap();
    populate27(&mut db);
    db.execute_batch("PRAGMA wal_autocheckpoint=0;").unwrap();
    let before = snapshot(&db);
    let copy_before_first_sql = observe_first0028(&mut db, root.path());
    schema::migrate(&mut db).unwrap();
    assert!(
        copy_before_first_sql.load(std::sync::atomic::Ordering::SeqCst),
        "copy must be published before the first actual0028 SQL statement"
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        28
    );
    let copies = recovery_copies(root.path());
    assert_eq!(copies.len(), 1);
    assert_standalone_copy(&copies[0], &before);
    schema::migrate(&mut db).unwrap();
    assert_eq!(
        recovery_copies(root.path()).len(),
        1,
        "already-upgraded reopen does not make another copy"
    );
}

#[test]
fn failing_actual0028_backfill_preserves_original_and_complete_recovery_copy() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let mut db = Connection::open(&path).unwrap();
    populate27(&mut db);
    db.execute_batch("CREATE TRIGGER fail_actual0028 BEFORE UPDATE ON attempts BEGIN SELECT RAISE(ABORT,'injected0028backfill'); END;").unwrap();
    let before = snapshot(&db);
    let copy_before_first_sql = observe_first0028(&mut db, root.path());
    let error = schema::migrate(&mut db).unwrap_err();
    assert_no_financial_tables(&db);
    assert!(copy_before_first_sql.load(std::sync::atomic::Ordering::SeqCst));
    assert!(
        error.to_string().contains("injected0028backfill"),
        "{error:?}"
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        27
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('attempts') WHERE name='settled_cost_micros'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    for (table, columns, rows) in &before {
        assert_eq!(
            table_rows(&db, table, columns),
            *rows,
            "failed0028 changed {table}"
        );
    }
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    let copies = recovery_copies(root.path());
    assert_eq!(copies.len(), 1);
    assert_standalone_copy(&copies[0], &before);
}
fn recovery_copies(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    recovery_copies_for(root, 27)
}
fn recovery_copies_for(root: &std::path::Path, from: i64) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(&format!(".recovery-v{from}-before-v28-"))
        })
        .collect()
}
fn assert_standalone_copy(path: &std::path::Path, before: &[TableSnapshot]) {
    let isolated = tempfile::tempdir().unwrap();
    let target = isolated.path().join("copy.db");
    std::fs::copy(path, &target).unwrap();
    let mut copy = Connection::open(&target).unwrap();
    assert_eq!(
        copy.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        27
    );
    assert_eq!(
        copy.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert_no_financial_tables(&copy);
    for (table, columns, rows) in before {
        assert_eq!(
            table_rows(&copy, table, columns),
            *rows,
            "recovery copy lost {table}"
        );
    }
    schema_v27::migrate(&mut copy).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

fn observe_first0028(
    db: &mut Connection,
    root: &std::path::Path,
) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    let seen = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observed = seen.clone();
    let root = root.to_owned();
    db.trace_v2(
        rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
        Some(move |event: rusqlite::trace::TraceEvent<'_>| {
            if let rusqlite::trace::TraceEvent::Stmt(_, sql) = event
                && sql.contains("ALTER TABLE attempts ADD COLUMN settled_cost_micros")
            {
                let copies = recovery_copies(&root);
                let ready = copies.len() == 1
                    && copies
                        .first()
                        .and_then(|path| Connection::open(path).ok())
                        .and_then(|copy| {
                            copy.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                                .ok()
                        })
                        == Some(27);
                observed.store(ready, std::sync::atomic::Ordering::SeqCst);
            }
        }),
    )
    .unwrap();
    seen
}

#[test]
fn failure_after_retired_evidence_creation_rolls_back_the_entire_28_upgrade() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("squad.db");
    let mut db = Connection::open(&path).unwrap();
    populate27(&mut db);
    let before = snapshot(&db);
    let created = Arc::new(AtomicBool::new(false));
    let observed = created.clone();
    db.authorizer(Some(move |context: AuthContext<'_>| match context.action {
        AuthAction::CreateTable {
            table_name: "retired_billing_evidence",
        } => {
            observed.store(true, Ordering::SeqCst);
            Authorization::Allow
        }
        AuthAction::Insert {
            table_name: "upgrade_notice_pending",
        } => Authorization::Deny,
        _ => Authorization::Allow,
    }))
    .unwrap();
    assert!(schema::migrate(&mut db).is_err());
    assert!(
        created.load(Ordering::SeqCst),
        "fault must follow the actual final numbered DDL"
    );
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        27
    );
    assert_no_financial_tables(&db);
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name='upgrade_notice_pending'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    for (table, columns, rows) in &before {
        assert_eq!(
            table_rows(&db, table, columns),
            *rows,
            "rolled-back upgrade changed {table}"
        );
    }
    let copies = recovery_copies(root.path());
    assert_eq!(copies.len(), 1);
    assert_standalone_copy(&copies[0], &before);
}
