//! Capture each retained wire or reservation for one unresolved work item.
use rusqlite::Connection;

type Hold = (String, u32, String, i64);

pub fn unresolved_holds(db: &Connection, work_id: &str) -> Vec<Hold> {
    db.prepare_cached(
        "WITH unknown AS (
             SELECT work_id,attempt FROM attempts WHERE work_id=? AND unresolved=1
               AND reported_cost_micros IS NULL AND settled_cost_micros IS NULL
         ), retained AS (
             SELECT 'reservation:'||r.reservation_id id,a.attempt,r.day,r.amount_micros
               FROM unknown a JOIN reservations r
                 ON r.work_id=a.work_id AND r.attempt=a.attempt AND r.unresolved=1
             UNION ALL
             SELECT 'wire:'||s.start_id id,a.attempt,s.day,s.amount_micros
               FROM unknown a JOIN admission_starts s
                 ON s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt
                AND s.state IN ('sending','unknown') AND s.sent_at IS NOT NULL
         )
         SELECT id,attempt,day,amount_micros FROM retained
         WHERE amount_micros>0 ORDER BY attempt,day,id",
    )
    .unwrap()
    .query_map([work_id], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}
