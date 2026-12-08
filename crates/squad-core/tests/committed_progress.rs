#[path = "support/committed_progress.rs"]
mod committed_progress;
use rusqlite::Connection;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

fn connections(root: &std::path::Path) -> (Connection, Connection) {
    let path = root.join("progress.sqlite");
    let reader = Connection::open(&path).unwrap();
    reader.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE events(seq INTEGER PRIMARY KEY); CREATE TABLE leases(pulses INTEGER); INSERT INTO leases VALUES (0);").unwrap();
    let writer = Connection::open(path).unwrap();
    (reader, writer)
}

#[tokio::test]
async fn lease_heartbeats_cannot_keep_a_stalled_wait_alive() {
    let root = tempfile::tempdir().unwrap();
    let (reader, writer) = connections(root.path());
    let budget = Duration::from_millis(20);
    let effective_budget = budget * squad_test_support::multiplier();
    let started = Instant::now();
    let result = squad_test_support::timeout(
        Duration::from_secs(1),
        "stalled guard self-check",
        committed_progress::wait(
            &reader,
            budget,
            "no durable progress",
            || false,
            || {
                writer
                    .execute("UPDATE leases SET pulses=pulses+1", [])
                    .unwrap();
            },
            Duration::from_millis(2) * squad_test_support::multiplier(),
        ),
    )
    .await
    .expect("heartbeat writes must not postpone the inactivity guard");
    assert!(result.is_err());
    assert!(started.elapsed() >= effective_budget);
    assert!(
        writer
            .query_row("SELECT pulses FROM leases", [], |r| r.get::<_, i64>(0))
            .unwrap()
            >= 1
    );
}

#[tokio::test]
async fn real_commits_cannot_extend_the_total_completion_budget() {
    let root = tempfile::tempdir().unwrap();
    let (reader, writer) = connections(root.path());
    let completed = Cell::new(0_i64);
    let budget = Duration::from_millis(10);
    let effective_budget = budget * squad_test_support::multiplier();
    let started = Instant::now();
    let result = committed_progress::wait(
        &reader,
        budget,
        "four committed checkpoints",
        || completed.get() == 4,
        || {
            let next = completed.get() + 1;
            writer
                .execute("INSERT INTO events VALUES (?)", [next])
                .unwrap();
            completed.set(next);
        },
        Duration::from_millis(5) * squad_test_support::multiplier(),
    )
    .await;
    assert!(
        result.is_err(),
        "committed progress must not extend the outer budget"
    );
    assert!(completed.get() > 0 && completed.get() < 4);
    assert!(started.elapsed() >= effective_budget);
}
