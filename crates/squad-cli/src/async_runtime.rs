//! The frontend is I/O-bound; model concurrency is independent of worker count.
use std::io;
use tokio::runtime::{Builder, Runtime};

/// Bound the default pool so a many-core desktop does not create an allocator
/// arena per core for mostly waiting provider tasks. Keep Tokio's explicit
/// worker-count override for operators who need a different CPU budget.
pub fn build() -> io::Result<Runtime> {
    let mut builder = Builder::new_multi_thread();
    let workers = match std::env::var_os("TOKIO_WORKER_THREADS") {
        Some(value) => value
            .to_str()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|workers| *workers > 0)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "TOKIO_WORKER_THREADS must be a positive integer",
                )
            })?,
        None => std::thread::available_parallelism().map_or(1, |n| n.get().min(4)),
    };
    builder.worker_threads(workers);
    builder.enable_all().build()
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_pool_is_bounded_and_explicit_override_is_preserved() {
        // Separate children avoid changing process-wide environment while other
        // test harness threads may be creating runtimes.
        if let Some(expected) = std::env::var_os("SQUAD_RUNTIME_TEST_CHILD") {
            let runtime = super::build().unwrap();
            let workers = runtime.metrics().num_workers();
            if expected == "default" {
                assert!((1..=4).contains(&workers), "default workers={workers}");
            } else {
                assert_eq!(workers, 3);
            }
            return;
        }
        for mode in ["default", "override"] {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child.args([
                "--exact",
                "async_runtime::tests::default_pool_is_bounded_and_explicit_override_is_preserved",
            ]).env("SQUAD_RUNTIME_TEST_CHILD", mode);
            if mode == "default" {
                child.env_remove("TOKIO_WORKER_THREADS");
            } else {
                child.env("TOKIO_WORKER_THREADS", "3");
            }
            let result = child.output().unwrap();
            assert!(
                result.status.success(),
                "{mode}: {}\n{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
        }
    }
}
