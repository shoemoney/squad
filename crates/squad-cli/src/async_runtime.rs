//! The frontend is I/O-bound; model concurrency is independent of worker count.
use std::io;
use tokio::runtime::{Builder, Runtime};

/// Bound the default pool so a many-core desktop does not create an allocator
/// arena per core for mostly waiting provider tasks. Keep Tokio's explicit
/// worker-count override for operators who need a different CPU budget.
#[derive(Clone, Debug)]
pub struct InvalidWorkerOverride {
    value: Option<String>,
}
impl InvalidWorkerOverride {
    pub fn report(&self) -> String {
        // Numeric text is safe to disclose; opaque values may be misplaced credentials.
        let value = self.value.as_deref().unwrap_or("[opaque value withheld]");
        format!(
            "TOKIO_WORKER_THREADS must be a positive integer; supplied value: {value}. Remove the invalid override (recommended): unset TOKIO_WORKER_THREADS. Or set TOKIO_WORKER_THREADS=4. Cancel: exit before starting work."
        )
    }
}
pub enum BuildError {
    InvalidWorkers(InvalidWorkerOverride),
    Builder(io::Error),
}
impl std::fmt::Debug for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWorkers(_) => f.write_str("InvalidWorkers"),
            Self::Builder(_) => f.write_str("Builder { private details withheld }"),
        }
    }
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWorkers(v) => f.write_str(&v.report()),
            Self::Builder(_) => f.write_str("Async runtime construction failed"),
        }
    }
}
impl std::error::Error for BuildError {}
pub fn build() -> Result<Runtime, BuildError> {
    let mut builder = Builder::new_multi_thread();
    let workers = match std::env::var_os("TOKIO_WORKER_THREADS") {
        Some(value) => value
            .to_str()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|workers| *workers > 0)
            .ok_or_else(|| {
                let value = value.into_string().ok().filter(|v| {
                    !v.is_empty()
                        && v.chars()
                            .all(|c| c.is_ascii_digit() || c == '-' || c == '+')
                });
                BuildError::InvalidWorkers(InvalidWorkerOverride { value })
            })?,
        None => std::thread::available_parallelism().map_or(1, |n| n.get().min(4)),
    };
    builder.worker_threads(workers);
    builder.enable_all().build().map_err(BuildError::Builder)
}
