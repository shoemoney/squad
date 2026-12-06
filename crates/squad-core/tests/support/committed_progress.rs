//! Durable progress observations retain the original total completion budget.
use rusqlite::Connection;
use squad_test_support::{Deadline, TimedOut};
use std::time::Duration;

#[allow(dead_code)]
pub async fn wait(
    db: &Connection,
    budget: Duration,
    label: &str,
    complete: impl Fn() -> bool,
    assert_invariants: impl Fn(),
    poll: Duration,
) -> Result<(), TimedOut> {
    squad_test_support::timeout(budget, label, async {
        // A database data-version counter also advances for lease renewals. Only
        // durable events prove workflow progress; heartbeat writes cannot renew it.
        let mut query = db
            .prepare("SELECT COALESCE(MAX(seq),0) FROM events")
            .unwrap();
        let mut checkpoint: i64 = query.query_row([], |row| row.get(0)).unwrap();
        let mut deadline = Deadline::new(budget, label);
        while !complete() {
            assert_invariants();
            let observed = query.query_row([], |row| row.get(0)).unwrap();
            if observed != checkpoint {
                checkpoint = observed;
                deadline = Deadline::new(budget, label);
            } else if deadline.expired() {
                return Err(deadline.error().clone());
            }
            tokio::time::sleep(poll).await;
        }
        Ok(())
    })
    .await?
}
