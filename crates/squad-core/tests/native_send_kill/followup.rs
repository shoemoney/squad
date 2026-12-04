//! Additional writer cuts and exact ledger-owner recovery checks.
use super::*;
use serde::{Deserialize, Serialize};
use squad_agents::openrouter::{EventStream, StreamEvent};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

const CUT_DB: &str = "SQUAD_NATIVE_FOLLOWUP_CUT_DB";
const CUT_OPERATION: &str = "SQUAD_NATIVE_FOLLOWUP_CUT_OP";
const NEW_PROVIDER_ID: &str = "native-followup-new-provider-id";
const LATE_COST: i64 = 7;

#[derive(Deserialize, Serialize)]
struct CutFacts {
    work: WorkId,
    start: String,
    day: String,
    wire: i64,
    legacy: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Balances {
    legacy: i64,
    jobs: i64,
    wires: i64,
    reserved: Option<i64>,
    spent: Option<i64>,
    unknown: Option<i64>,
}

fn ledger(db: &Connection) -> BTreeLedger {
    let sql = "WITH days AS (
         SELECT day FROM spend_daily UNION SELECT day FROM reservations
         UNION SELECT day FROM admission_jobs WHERE held_micros>0
         UNION SELECT day FROM admission_starts WHERE state IN ('prepared','sending','unknown')
     )
     SELECT days.day,
            COALESCE((SELECT SUM(amount_micros) FROM reservations r WHERE r.day=days.day),0),
            COALESCE((SELECT SUM(held_micros) FROM admission_jobs j WHERE j.day=days.day),0),
            COALESCE((SELECT SUM(amount_micros) FROM admission_starts s
                      WHERE s.day=days.day AND s.state IN ('prepared','sending','unknown')),0),
            d.reserved_micros,d.spent_micros,d.unknown_calls
     FROM days LEFT JOIN spend_daily d ON days.day=d.day ORDER BY days.day";
    db.prepare(sql)
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                Balances {
                    legacy: row.get(1)?,
                    jobs: row.get(2)?,
                    wires: row.get(3)?,
                    reserved: row.get(4)?,
                    spent: row.get(5)?,
                    unknown: row.get(6)?,
                },
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}
pub(super) fn assert_reservations_match(db: &Connection) {
    for (day, entry) in ledger(db) {
        assert_eq!(
            entry.reserved,
            Some(entry.legacy + entry.jobs + entry.wires),
            "{day}: every reserved microdollar has one owner and a daily row",
        );
    }
}

type BTreeLedger = std::collections::BTreeMap<String, Balances>;

fn balance(legacy: i64, jobs: i64, wires: i64, spent: i64, unknown: i64) -> Balances {
    Balances {
        legacy,
        jobs,
        wires,
        reserved: Some(legacy + jobs + wires),
        spent: Some(spent),
        unknown: Some(unknown),
    }
}

async fn park(
    store: &Store,
    send: NativeSendGrant,
    prepare_retry: bool,
) -> (String, AdmissionOwner, EventStream, MockServer) {
    let first_id = send.start_id().to_owned();
    let server = MockServer::start().await;
    let response = if prepare_retry {
        ResponseTemplate::new(429)
            .insert_header("retry-after", "1")
            .set_body_json(json!({"error":{"code":429,"message":"rate limited"}}))
    } else {
        ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string(
                "data: {\"choices\":[{\"delta\":{\"content\":\"partial without an ID\"}}]}\n\n",
            )
    };
    Mock::given(method("POST"))
        .respond_with(response)
        .mount(&server)
        .await;
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client = OpenRouterClient::new(
        &format!("{}/native-followup-cut/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let mut stream = send.start_provider(&owner, &client, CancellationToken::new());
    let start = tokio::time::timeout(Duration::from_secs(8), async {
        while let Some(event) = stream.next().await {
            match event {
                StreamEvent::ResponseMetadata { fields }
                    if prepare_retry
                        && fields
                            .get(billing::NATIVE_SEND_ORDINAL_KEY)
                            .and_then(Value::as_u64)
                            == Some(2) =>
                {
                    return fields[billing::NATIVE_SEND_START_ID_KEY]
                        .as_str()
                        .unwrap()
                        .to_owned();
                }
                StreamEvent::Delta { .. } if !prepare_retry => return first_id,
                StreamEvent::AttemptFailed { error, .. } => panic!("premature failure: {error:?}"),
                _ => (),
            }
        }
        panic!("ended before reaching the required native send boundary")
    })
    .await
    .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    (start, owner, stream, server)
}

fn terminal(tx: &rusqlite::Transaction<'_>, work: WorkId) -> squad_store::Result<()> {
    let seq = tx.query_row("SELECT MAX(seq) FROM events", [], |row| row.get(0))?;
    squad_store::work::finish(tx, work, WorkStatus::Cancelled, Cursor::new(seq).unwrap())
}

#[tokio::test]
async fn followup_writer_child() {
    let Some(path) = std::env::var_os(CUT_DB).map(std::path::PathBuf::from) else {
        return;
    };
    let operation = std::env::var(CUT_OPERATION).unwrap();
    if operation == "cross_day_account" {
        cross_day_account_child(&path).await;
        return;
    }
    let (store, grant) = fixture(&path);
    let grant = prepare(&store, grant);
    let send = admit(&store, grant.clone());
    let first = send.start_id().to_owned();
    let cancellation = operation != "mark_new_id";
    let (start, owner, stream, _server) = park(&store, send, cancellation).await;
    if cancellation {
        store
            .call(move |db| {
                let receipt = ProviderReceipt::from_usage(
                    Some("native-followup-late-bill"),
                    &squad_agents::openrouter::Usage {
                        cost: Some(LATE_COST as f64 / 1e6),
                        ..Default::default()
                    },
                )
                .unwrap()
                .unwrap();
                assert!(settle(db, &first, &receipt).unwrap().changed);
                Ok(())
            })
            .unwrap();
        if operation == "cancel_terminal" {
            let abandoned = start.clone();
            store
                .call(move |db| {
                    assert!(abandon_prepared(db, &abandoned).unwrap());
                    Ok(())
                })
                .unwrap();
        }
    }
    let db = Connection::open(&path).unwrap();
    let (day, wire): (String, i64) = db
        .query_row(
            "SELECT day,amount_micros FROM admission_starts WHERE start_id=?",
            [&start],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let facts = CutFacts {
        work: grant.work.work_id,
        start: start.clone(),
        legacy: ledger(&db)[&day].legacy,
        day,
        wire,
    };
    drop(db);
    std::fs::write(
        path.with_extension("facts.json"),
        serde_json::to_vec(&facts).unwrap(),
    )
    .unwrap();

    install_trace(&store, &path);
    store
        .call(move |db| {
            match operation.as_str() {
                "cancel_abandon" => assert!(abandon_prepared(db, &start).unwrap()),
                "cancel_terminal" => {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    terminal(&tx, grant.work.work_id)?;
                    tx.commit()?;
                }
                "mark_new_id" => mark_unknown(db, &start, Some(NEW_PROVIDER_ID)).unwrap(),
                _ => panic!("unknown follow-up operation {operation}"),
            }
            db.trace_v2(TraceEventCodes::empty(), None::<fn(TraceEvent<'_>)>)?;
            Ok(())
        })
        .unwrap();
    drop(stream);
    owner.flush_cleanup().unwrap();
    store.close();
    assert!(
        std::env::var("SQUAD_NATIVE_KILL_TX").is_err(),
        "cut was not reached"
    );
}

async fn cross_day_account_child(path: &Path) {
    let (store, grant) = fixture(path);
    let grant = prepare(&store, grant);
    let send = admit(&store, grant.clone());
    let older = send.start_id().to_owned();
    let (latest, owner, stream, _server) = park(&store, send, true).await;
    apply_older_receipt(&store, older.clone());
    let copy = older.clone();
    store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let day: String = tx.query_row(
                "SELECT day FROM admission_starts WHERE start_id=?",
                [&copy],
                |r| r.get(0),
            )?;
            let older_day = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
                .unwrap()
                .pred_opt()
                .unwrap()
                .to_string();
            tx.execute(
                "UPDATE admission_starts SET day=? WHERE start_id=?",
                rusqlite::params![older_day, copy],
            )?;
            tx.execute(
                "UPDATE spend_daily SET spent_micros=spent_micros-? WHERE day=?",
                rusqlite::params![OLDER_COST_MICROS, day],
            )?;
            tx.execute(
                "INSERT INTO spend_daily VALUES (?,?,0,0)",
                rusqlite::params![older_day, OLDER_COST_MICROS],
            )?;
            tx.commit()?;
            Ok(())
        })
        .unwrap();
    std::fs::write(
        path.with_extension("wires.json"),
        serde_json::to_vec(&[older.clone(), latest]).unwrap(),
    )
    .unwrap();
    install_trace(&store, path);
    let corrected = OLDER_COST_MICROS + 4;
    squad_core::router::executor::account(
        &store,
        grant.owner.clone(),
        grant.epoch,
        captured_native_receipt(&grant, OLDER_PROVIDER_ID, Some(&older), corrected),
        1_000_000,
    )
    .unwrap();
    store
        .call(|db| {
            db.trace_v2(TraceEventCodes::empty(), None::<fn(TraceEvent<'_>)>)?;
            Ok(())
        })
        .unwrap();
    drop(stream);
    owner.flush_cleanup().unwrap();
    assert!(std::env::var("SQUAD_NATIVE_KILL_TX").is_err());
}

#[test]
fn cross_day_account_writer_cuts_preserve_the_newer_hold_and_old_billing_day() {
    let base = tempfile::tempdir().unwrap();
    let path = base.path().join("account.sqlite");
    let operation = "cross_day_account";
    let result = launch_followup(&path, operation, None);
    assert!(result.status.success(), "{result:?}");
    let trace: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let target = trace
        .iter()
        .position(|writes| {
            writes
                .iter()
                .any(|sql| sql.contains("receipt_fingerprint=COALESCE"))
        })
        .unwrap();
    for cut in (1..=trace[target].len())
        .map(|n| format!("write:{n}"))
        .chain(["before_commit".into(), "after_commit".into()])
    {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("account.sqlite");
        let result = launch_followup(&path, operation, Some((target, &cut)));
        assert_eq!(result.status.code(), Some(73), "{cut}: {result:?}");
        let [older, latest]: [String; 2] =
            serde_json::from_slice(&std::fs::read(path.with_extension("wires.json")).unwrap())
                .unwrap();
        let mut db = Connection::open(&path).unwrap();
        let (older_day, actual): (String, i64) = db
            .query_row(
                "SELECT day,settled_cost_micros FROM admission_starts WHERE start_id=?",
                [&older],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        let (latest_day, state, amount): (String, String, i64) = db
            .query_row(
                "SELECT day,state,amount_micros FROM admission_starts WHERE start_id=?",
                [&latest],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_ne!(older_day, latest_day);
        assert_eq!(
            actual,
            OLDER_COST_MICROS + if cut == "after_commit" { 4 } else { 0 }
        );
        assert_eq!(ledger(&db)[&older_day], balance(0, 0, 0, actual, 0));
        assert_eq!(
            (state.as_str(), ledger(&db)[&latest_day].wires),
            ("prepared", amount)
        );
        assert_hold_invariant(&db);
        for _ in 0..2 {
            assert!(restore_admission(&mut db).unwrap().is_empty());
            assert_eq!(ledger(&db)[&older_day].spent, Some(actual));
            assert_eq!(ledger(&db)[&latest_day].wires, 0);
            assert_hold_invariant(&db);
        }
    }
}

fn launch_followup(
    path: &Path,
    operation: &str,
    cut: Option<(usize, &str)>,
) -> std::process::Output {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "followup::followup_writer_child", "--nocapture"])
        .env(CUT_DB, path)
        .env(CUT_OPERATION, operation);
    if let Some((index, boundary)) = cut {
        cmd.env("SQUAD_NATIVE_KILL_TX", index.to_string())
            .env("SQUAD_NATIVE_KILL_BOUNDARY", boundary);
    }
    cmd.output().unwrap()
}

fn open_cut(path: &Path, operation: &str, committed: bool) {
    let facts: CutFacts =
        serde_json::from_slice(&std::fs::read(path.with_extension("facts.json")).unwrap()).unwrap();
    let mut db = Connection::open(path).unwrap();
    let (state, physical_id): (String, Option<String>) = db
        .query_row(
            "SELECT state,provider_request_id FROM admission_starts WHERE start_id=?",
            [&facts.start],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let work_status: String = db
        .query_row(
            "SELECT status FROM work WHERE work_id=?",
            [facts.work.to_string()],
            |row| row.get(0),
        )
        .unwrap();
    let ledger_before = ledger(&db);
    if operation == "mark_new_id" {
        assert_eq!(state, if committed { "unknown" } else { "sending" });
        assert_eq!(physical_id.as_deref(), committed.then_some(NEW_PROVIDER_ID));
        assert_eq!(
            ledger_before[&facts.day],
            balance(facts.legacy, 0, facts.wire, 0, 1)
        );
        let logical_id: Option<String> = db
            .query_row(
                "SELECT provider_request_id FROM attempts WHERE work_id=?",
                [facts.work.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(logical_id.as_deref(), committed.then_some(NEW_PROVIDER_ID));
    } else if operation == "cancel_abandon" {
        assert_eq!(state, if committed { "abandoned" } else { "prepared" });
        assert_eq!(physical_id, None);
        assert_eq!(work_status, "running");
        let expected = if committed {
            balance(facts.legacy + facts.wire, 0, 0, LATE_COST, 0)
        } else {
            balance(facts.legacy, 0, facts.wire, LATE_COST, 0)
        };
        assert_eq!(ledger_before[&facts.day], expected);
    } else {
        assert_eq!(state, "abandoned");
        assert_eq!(work_status, if committed { "cancelled" } else { "running" });
        assert!(facts.legacy > 0);
        assert_eq!(
            ledger_before[&facts.day],
            balance(if committed { 0 } else { facts.legacy }, 0, 0, LATE_COST, 0)
        );
    }

    // If cancellation was interrupted, finish it explicitly after recovery.
    // A precommit cut must not pretend the terminal command was accepted.
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let unknown = restore_admission_in(&tx).unwrap();
    if operation == "mark_new_id" {
        assert_eq!(unknown.len(), 1);
        assert_eq!(unknown[0].start_id, facts.start);
        assert_eq!(
            unknown[0].provider_request_id.as_deref(),
            committed.then_some(NEW_PROVIDER_ID)
        );
        assert_eq!(unknown[0].reserved_micros, facts.wire as u64);
    } else {
        assert!(unknown.is_empty());
        if work_status != "cancelled" {
            terminal(&tx, facts.work).unwrap();
        }
        assert_eq!(ledger(&tx)[&facts.day], balance(0, 0, 0, LATE_COST, 0));
    }
    tx.commit().unwrap();
    let first_recovery = snapshot(&db);
    drop(db);
    let mut db = Connection::open(path).unwrap();
    let unknown = restore_admission(&mut db).unwrap();
    if operation == "mark_new_id" {
        assert_eq!(unknown.len(), 1);
        assert_eq!(
            unknown[0].provider_request_id.as_deref(),
            committed.then_some(NEW_PROVIDER_ID)
        );
    } else {
        assert!(unknown.is_empty());
    }
    assert_eq!(
        snapshot(&db),
        first_recovery,
        "second recovery must be a no-op"
    );
}

#[test]
fn cancellation_and_public_mark_with_new_id_survive_all_writer_cuts() {
    for (operation, needle) in [
        (
            "cancel_abandon",
            "UPDATE admission_starts SET state='abandoned'",
        ),
        ("cancel_terminal", "UPDATE work SET status=?1,runnable=0"),
        ("mark_new_id", "UPDATE admission_starts SET state='unknown'"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("baseline.sqlite");
        let baseline = launch_followup(&path, operation, None);
        assert!(
            baseline.status.success(),
            "{operation}: {}",
            String::from_utf8_lossy(&baseline.stderr)
        );
        let traced: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let index = traced
            .iter()
            .position(|sql| sql.iter().any(|stmt| stmt.contains(needle)))
            .expect("expected writer transaction");
        let mut cuts: Vec<String> = (1..=traced[index].len())
            .map(|i| format!("write:{i}"))
            .collect();
        cuts.extend(["before_commit".into(), "after_commit".into()]);
        for cut in cuts {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("followup.sqlite");
            let result = launch_followup(&path, operation, Some((index, &cut)));
            assert_eq!(
                result.status.code(),
                Some(73),
                "{operation}/{cut}: {} {}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            open_cut(&path, operation, cut == "after_commit");
        }
    }
}

#[test]
fn two_days_three_cash_owners_are_counted_exactly_on_each_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("ledger-owner-union.sqlite");
    let store = Store::open(&path).unwrap();
    store.close();

    let db = Connection::open(&path).unwrap();
    let day_one = "2026-12-03";
    let day_two = "2026-12-04";
    db.execute_batch(
        "BEGIN IMMEDIATE;
         INSERT INTO spend_daily VALUES ('2026-12-03',5,71,1),('2026-12-04',7,85,0);
         INSERT INTO admission_runs(run_id,ceiling_micros,debited_micros) VALUES ('combined',1000,132);
         INSERT INTO reservations(reservation_id,epoch,day,amount_micros,amount_usd) VALUES
           ('legacy-first',1,'2026-12-03',17,0.000017),
           ('legacy-second',1,'2026-12-04',19,0.000019);
         INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day) VALUES
           ('combined','first','v1','{}',54,23,23,'paid',1,'2026-12-03'),
           ('combined','second','v2','{}',66,29,29,'paid',1,'2026-12-04');
         INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at) VALUES
           ('first-wire','combined','first','s1','w1',31,'2026-12-03','unknown','2026-12-03T10:00:00Z'),
           ('second-wire','combined','second','s2','w2',37,'2026-12-04','prepared','2026-12-04T10:00:00Z');
         COMMIT;",
    ).unwrap();
    // Include twelve micros of previously settled spend in the same run's debit.
    assert_eq!(
        ledger(&db),
        BTreeLedger::from([
            (day_one.into(), balance(17, 23, 31, 5, 1)),
            (day_two.into(), balance(19, 29, 37, 7, 0)),
        ])
    );
    drop(db);
    let mut db = Connection::open(&path).unwrap();
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(recovery[0].start_id, "first-wire");
    assert_eq!(
        ledger(&db),
        BTreeLedger::from([
            (day_one.into(), balance(17, 0, 31, 5, 1)),
            (day_two.into(), balance(19, 0, 0, 7, 0)),
        ])
    );
    assert_eq!(
        db.query_row("SELECT debited_micros FROM admission_runs", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        43
    );
    let recovered = snapshot(&db);
    drop(db);
    let mut db = Connection::open(&path).unwrap();
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(snapshot(&db), recovered);
    db.execute("DELETE FROM spend_daily WHERE day=?", [day_two])
        .unwrap();
    let missing = ledger(&db)[day_two];
    assert_eq!(
        missing.reserved, None,
        "a funded date without a daily row must be visible"
    );
    assert_eq!(missing.legacy, 19);
    db.execute("INSERT INTO spend_daily VALUES (?,7,19,0)", [day_two])
        .unwrap();

    let estimate = finalize_unknown(
        &mut db,
        "first-wire",
        chrono::Utc::now().timestamp(),
        EstimateDecision::CountReservedEstimate,
    )
    .unwrap();
    assert_eq!(estimate.counted_micros, 31);
    let tx = db.transaction().unwrap();
    accounting::release_daily(&tx, day_one, 17).unwrap();
    accounting::release_daily(&tx, day_two, 19).unwrap();
    tx.execute("DELETE FROM reservations", []).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        ledger(&db),
        BTreeLedger::from([
            (day_one.into(), balance(0, 0, 0, 36, 0)),
            (day_two.into(), balance(0, 0, 0, 7, 0)),
        ])
    );
    drop(db);
    let mut db = Connection::open(&path).unwrap();
    assert!(restore_admission(&mut db).unwrap().is_empty());
    assert_eq!(
        ledger(&db),
        BTreeLedger::from([
            (day_one.into(), balance(0, 0, 0, 36, 0)),
            (day_two.into(), balance(0, 0, 0, 7, 0)),
        ])
    );
}
