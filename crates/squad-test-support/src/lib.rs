//! Bounded test waits. Product deadlines and simulated time must not use this crate.
use std::{
    fmt,
    future::Future,
    time::{Duration, Instant},
};

pub const MULTIPLIER_ENV: &str = "SQUAD_TEST_TIMEOUT_MULTIPLIER";

pub fn multiplier() -> u32 {
    match std::env::var(MULTIPLIER_ENV) {
        Err(std::env::VarError::NotPresent) => 1,
        value => value
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|v| *v > 0)
            .unwrap_or_else(|| panic!("{MULTIPLIER_ENV} must be a positive integer")),
    }
}

#[derive(Clone)]
pub struct TimedOut {
    pub waiting_for: String,
    pub multiplier: u32,
    pub budget: Duration,
}
impl fmt::Display for TimedOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "timed out waiting for {} after {:?} ({MULTIPLIER_ENV}={}); state: completion still pending",
            self.waiting_for, self.budget, self.multiplier
        )
    }
}
impl fmt::Debug for TimedOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl std::error::Error for TimedOut {}

pub struct Deadline {
    at: Instant,
    error: TimedOut,
}
impl Deadline {
    pub fn new(base: Duration, waiting_for: impl Into<String>) -> Self {
        let multiplier = multiplier();
        let budget = base
            .checked_mul(multiplier)
            .expect("test deadline overflow");
        Self {
            at: Instant::now()
                .checked_add(budget)
                .expect("test deadline overflow"),
            error: TimedOut {
                waiting_for: waiting_for.into(),
                multiplier,
                budget,
            },
        }
    }
    pub fn expired(&self) -> bool {
        Instant::now() >= self.at
    }
    pub fn check(&self, state: impl fmt::Debug) {
        assert!(
            !self.expired(),
            "{}; last observed state: {state:?}",
            self.error
        );
    }
    pub fn error(&self) -> &TimedOut {
        &self.error
    }
}

pub async fn timeout<F: Future>(
    base: Duration,
    waiting_for: &str,
    future: F,
) -> Result<F::Output, TimedOut> {
    let deadline = Deadline::new(base, waiting_for);
    tokio::time::timeout(deadline.error.budget, future)
        .await
        .map_err(|_| deadline.error)
}

/// Evaluate the condition immediately; sleep only while it is false.
pub async fn wait_until<S: fmt::Debug>(
    base: Duration,
    waiting_for: &str,
    mut observe: impl FnMut() -> (bool, S),
) {
    let deadline = Deadline::new(base, waiting_for);
    loop {
        let (done, state) = observe();
        if done {
            return;
        }
        deadline.check(state);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

pub mod property;
