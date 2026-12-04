//! Compare the room ledger with its durable sources in a single SQLite snapshot.
use rusqlite::Connection;

#[track_caller]
pub fn assert_ledger(db: &Connection, seeded_spend_micros: i64) {
    // Cash lives in one place: an untransferred job hold, a reservation, or
    // a live physical start. The daily total covers all three.
    let (spent, reserved, unknown, actual, held, pending, rows): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
        String,
    ) = db
        .prepare_cached(
            "WITH daily AS (
               SELECT COALESCE(SUM(spent_micros),0) spent,
                      COALESCE(SUM(reserved_micros),0) reserved,
                      COALESCE(SUM(unknown_calls),0) unknown FROM spend_daily
             ), ledger AS (
               SELECT COALESCE(SUM(reported_cost_micros),0) actual,
                      COUNT(*) FILTER (WHERE unresolved=1) pending FROM attempts
             ), live_holds AS (
               SELECT amount_micros, 'reservation' state FROM reservations
               UNION ALL
               SELECT amount_micros, state FROM admission_starts
               WHERE state IN ('prepared','sending','unknown')
               UNION ALL
               SELECT held_micros, 'prepaid-job' FROM admission_jobs WHERE held_micros>0
             ), total AS (
               SELECT COALESCE(SUM(amount_micros),0) held FROM live_holds
             )
             SELECT spent,reserved,unknown,actual,held,pending,
               CASE WHEN reserved<>held THEN
                 (SELECT json_group_array(json_array(state,amount_micros)) FROM live_holds)
               ELSE '[]' END
             FROM daily CROSS JOIN ledger CROSS JOIN total",
        )
        .unwrap()
        .query_row([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })
        .unwrap();
    assert_eq!(
        (spent, reserved, unknown),
        (actual + seeded_spend_micros, held, pending),
        "durable reservation, wire, and prepaid amounts by state: {rows}"
    );
    assert!(spent >= 0 && reserved >= 0);
}
