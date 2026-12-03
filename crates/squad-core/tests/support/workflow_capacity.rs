//! Bound complete room fixtures, rather than only their mock HTTP listeners.
use std::sync::{Arc, OnceLock};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub async fn acquire() -> OwnedSemaphorePermit {
    // Cargo runs many async tests inside one process. The mock-server budget
    // allows twelve listeners, but twelve six-seat rooms also create concurrent
    // SQLite writers and executors that compete for the same CPU/fsync queue.
    // Keep two complete workflow fixtures active, acquiring before any handles
    // open and holding through teardown. Original 15s completion caps stay fixed.
    // Nextest already gives each test a process; this bounds Cargo's in-process
    // fixtures without changing product concurrency or a fixture's own workers.
    static CAPACITY: OnceLock<Arc<Semaphore>> = OnceLock::new();
    CAPACITY
        .get_or_init(|| Arc::new(Semaphore::new(2)))
        .clone()
        .acquire_owned()
        .await
        .expect("workflow fixture capacity")
}
