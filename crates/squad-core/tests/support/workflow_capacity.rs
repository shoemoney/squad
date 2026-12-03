//! Bound complete room fixtures, rather than only their mock HTTP listeners.
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

type Budgets = Mutex<BTreeMap<usize, Arc<Semaphore>>>;

pub async fn acquire(limit: usize) -> OwnedSemaphorePermit {
    // Cargo runs many async tests in one process. Twelve allowed listeners can
    // also mean twelve complete six-seat rooms competing for CPU/fsync queues.
    // Acquire before opening handles and hold through teardown. Tune permits two
    // full fixtures; exhaustive Tournament fallback/replay needs exclusive I/O
    // to preserve its original 15s TOTAL completion waits. Product workers within
    // each room remain concurrent. Nextest uses a named group across processes.
    assert!(limit > 0);
    static CAPACITY: OnceLock<Budgets> = OnceLock::new();
    let budget = {
        let mut budgets = CAPACITY
            .get_or_init(Mutex::default)
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        budgets
            .entry(limit)
            .or_insert_with(|| Arc::new(Semaphore::new(limit)))
            .clone()
    };
    budget
        .acquire_owned()
        .await
        .expect("workflow fixture capacity")
}
