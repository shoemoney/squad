//! Additional writer cuts and exact ledger-owner recovery checks.
use super::*;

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
