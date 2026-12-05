#[path = "support/ledger.rs"]
mod ledger;

#[path = "support/unknown_exposure.rs"]
mod unknown_exposure;
use rusqlite::Connection;

fn balanced_transferred_hold() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE spend_daily(spent_micros INTEGER, reserved_micros INTEGER, unknown_calls INTEGER);
         CREATE TABLE attempts(reported_cost_micros INTEGER, unresolved INTEGER);
         CREATE TABLE reservations(amount_micros INTEGER);
         CREATE TABLE admission_starts(amount_micros INTEGER, state TEXT);
         CREATE TABLE admission_jobs(held_micros INTEGER);
         INSERT INTO spend_daily VALUES (7, 100, 1);
         INSERT INTO attempts VALUES (5, 1);
         INSERT INTO reservations VALUES (40);
         INSERT INTO admission_starts VALUES (10,'prepared'), (20,'sending'), (30,'unknown'),
                                             (1000,'settled'), (2000,'abandoned');",
    )
    .unwrap();
    ledger::assert_ledger(&db, 2);
    db
}

#[test]
fn ledger_rejects_cash_counted_in_reservation_and_physical_send() {
    let db = balanced_transferred_hold();
    db.execute("INSERT INTO reservations VALUES (30)", [])
        .unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ledger::assert_ledger(&db, 2)
    }));
    assert!(
        result.is_err(),
        "duplicate hold passed the ledger assertion"
    );
}

#[test]
fn ledger_rejects_cash_absent_from_reservation_and_physical_send() {
    let db = balanced_transferred_hold();
    db.execute("DELETE FROM admission_starts WHERE state='unknown'", [])
        .unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ledger::assert_ledger(&db, 2)
    }));
    assert!(result.is_err(), "missing hold passed the ledger assertion");
}

#[test]
fn ledger_counts_prepaid_and_sending_holds_and_detects_missing_or_duplicate_cash() {
    let db = balanced_transferred_hold();
    db.execute_batch(
        "INSERT INTO admission_jobs VALUES (125);
         UPDATE spend_daily SET reserved_micros=225;",
    )
    .unwrap();
    ledger::assert_ledger(&db, 2);
    db.execute("DELETE FROM admission_jobs", []).unwrap();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ledger::assert_ledger(&db, 2);
        }))
        .is_err(),
        "missing prepaid hold passed the ledger assertion"
    );
    db.execute_batch(
        "INSERT INTO admission_jobs VALUES (125);
         INSERT INTO reservations VALUES (125);",
    )
    .unwrap();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ledger::assert_ledger(&db, 2);
        }))
        .is_err(),
        "duplicate prepaid hold passed the ledger assertion"
    );
}

#[test]
fn scoped_unknown_exposure_keeps_exact_attempt_day_and_wire_identity() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE attempts(work_id TEXT,attempt INTEGER,unresolved INTEGER,
             reported_cost_micros INTEGER,settled_cost_micros INTEGER);
         CREATE TABLE reservations(reservation_id TEXT,work_id TEXT,attempt INTEGER,
             unresolved INTEGER,day TEXT,amount_micros INTEGER);
         CREATE TABLE admission_starts(start_id TEXT,generation_work_id TEXT,
             generation_attempt INTEGER,state TEXT,day TEXT,amount_micros INTEGER,sent_at TEXT);
         INSERT INTO attempts VALUES ('target',1,1,NULL,NULL),('target',2,0,7,7),
                                    ('peer',1,1,NULL,NULL);
         INSERT INTO reservations VALUES ('legacy','target',1,1,'2026-12-04',12),
             ('future','target',NULL,0,'2026-12-04',999),('peer','peer',1,1,'2026-12-04',999);
         INSERT INTO admission_starts VALUES ('original','target',1,'unknown','2026-12-03',37,'2026-12-03T19:00:00Z'),
             ('settled','target',2,'settled','2026-12-04',999,'2026-12-04T19:00:00Z'),
             ('prepared','target',1,'prepared','2026-12-03',999,NULL),
             ('abandoned','target',1,'abandoned','2026-12-03',999,NULL),
             ('peer','peer',1,'sending','2026-12-04',999,'2026-12-04T19:00:00Z');",
    )
    .unwrap();
    assert_eq!(
        unknown_exposure::unresolved_holds(&db, "target"),
        vec![
            ("wire:original".into(), 1, "2026-12-03".into(), 37),
            ("reservation:legacy".into(), 1, "2026-12-04".into(), 12),
        ],
    );
}
