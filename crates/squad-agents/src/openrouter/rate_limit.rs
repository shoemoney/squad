//! Process-wide model pacing. Tokio time supports paused-clock tests.
use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, OnceLock},
    time::Duration,
};
use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

type Key = (String, String);
#[derive(Default)]
struct State {
    cooldowns: HashMap<Key, Instant>,
    blocked: HashSet<Key>,
    waiters: HashMap<u64, (Key, u32)>,
    next: u64,
}
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(Mutex::default)
}
pub(super) fn delay(header: Option<Duration>, attempt: u32) -> Duration {
    header
        .map(|d| d.max(Duration::from_secs(1)))
        .unwrap_or_else(|| {
            let base = match attempt {
                0 | 1 => 5_000,
                2 => 15_000,
                _ => 45_000,
            };
            Duration::from_millis(rand::random_range(base * 9 / 10..=base * 11 / 10))
        })
}
pub(super) fn cool_down(key: Key, delay: Duration) {
    let mut state = state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let now = Instant::now();
    // Clean this provider's entries only. Independent loopback providers in
    // parallel tests may have separately paused Tokio clocks.
    state
        .cooldowns
        .retain(|(endpoint, _), until| endpoint != &key.0 || *until > now);
    if let Some(target) = now.checked_add(delay) {
        let until = state.cooldowns.entry(key).or_insert(now);
        *until = (*until).max(target);
    } else {
        // An unrepresentable server wait cannot safely be retried in this process.
        state.blocked.insert(key);
    }
}
struct Waiter(u64);
impl Drop for Waiter {
    fn drop(&mut self) {
        state()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .waiters
            .remove(&self.0);
    }
}
pub(super) async fn wait(
    key: &Key,
    cancel: &CancellationToken,
    attempt: u32,
    deadline: Instant,
) -> Result<(), super::TransportError> {
    wait_inner(key, cancel, attempt, deadline, true).await
}
pub(super) async fn wait_probe(
    key: &Key,
    cancel: &CancellationToken,
    deadline: Instant,
) -> Result<(), super::TransportError> {
    wait_inner(key, cancel, 1, deadline, false).await
}
async fn wait_inner(
    key: &Key,
    cancel: &CancellationToken,
    attempt: u32,
    deadline: Instant,
    show_notice: bool,
) -> Result<(), super::TransportError> {
    let mut waiter: Option<Waiter> = None;
    loop {
        if cancel.is_cancelled() {
            return Err(super::TransportError::Cancelled);
        }
        let until = {
            let mut state = state()
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.blocked.contains(key) {
                return Err(super::TransportError::Failure { kind: super::ProviderFailureKind::RateLimited, status: Some(429), raw: String::new(),
                    message: "The provider cooldown exceeds the supported clock range; this call cannot retry".into() });
            }
            let Some(until) = state
                .cooldowns
                .get(key)
                .copied()
                .filter(|t| *t > Instant::now())
            else {
                return Ok(());
            };
            if until >= deadline {
                let seconds = until
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .div_ceil(1000);
                return Err(super::TransportError::Failure {
                    kind: super::ProviderFailureKind::RateLimited,
                    status: Some(429),
                    raw: String::new(),
                    message: format!(
                        "busy (rate limited): provider asked for {seconds} s; retry exceeds this call's deadline"
                    ),
                });
            }
            if show_notice {
                let id = if let Some(waiter) = waiter.as_ref() {
                    waiter.0
                } else {
                    state.next = state
                        .next
                        .checked_add(1)
                        .ok_or(super::TransportError::Deadline)?;
                    waiter.insert(Waiter(state.next)).0
                };
                state.waiters.insert(id, (key.clone(), attempt.clamp(1, 3)));
            }
            until
        };
        tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(super::TransportError::Cancelled),
            _ = sleep_until(deadline) => return Err(super::TransportError::Deadline),
            _ = sleep_until(until) => {},
        }
        // Another caller may have extended this model's cooldown.
    }
}
#[cfg(test)]
pub(super) fn has_waiter(key: &Key) -> bool {
    state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .waiters
        .values()
        .any(|(waiting, _)| waiting == key)
}
/// Notices exist only while a live caller waits; dropping or cancelling clears them.
pub fn waiting_notices() -> Vec<String> {
    let now = Instant::now();
    let state = state()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut models = HashMap::new();
    for (key, _) in state.waiters.values() {
        if let Some(until) = state.cooldowns.get(key).filter(|until| **until > now) {
            models.insert(key, *until);
        }
    }
    let Some(next) = models.values().min() else {
        return Vec::new();
    };
    vec![summary(models.len(), next.saturating_duration_since(now))]
}
fn summary(count: usize, remaining: Duration) -> String {
    let seconds = remaining.as_millis().div_ceil(1000);
    let subject = if count == 1 {
        "1 model is".to_owned()
    } else {
        format!("{count} models are")
    };
    format!("{subject} rate limited. Next retry in {seconds} s. Esc twice to cancel.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summaries_fit_80_columns_and_round_up_the_next_retry() {
        for count in [1, 2, 3] {
            let text = summary(count, Duration::from_millis(11_001));
            assert!(text.len() <= 80);
            assert!(text.contains("Next retry in 12 s."));
            assert!(text.starts_with(if count == 1 {
                "1 model is"
            } else if count == 2 {
                "2 models are"
            } else {
                "3 models are"
            }));
        }
    }
    #[test]
    fn fallback_grows_with_bounded_jitter_and_server_delay_is_never_shortened() {
        for (attempt, seconds) in [(1, 5.0), (2, 15.0), (3, 45.0)] {
            for _ in 0..100 {
                let wait = delay(None, attempt).as_secs_f64();
                assert!((seconds * 0.9..=seconds * 1.1).contains(&wait));
            }
        }
        assert_eq!(delay(Some(Duration::ZERO), 1), Duration::from_secs(1));
        assert_eq!(
            delay(Some(Duration::from_millis(500)), 1),
            Duration::from_secs(1)
        );
        assert_eq!(
            delay(Some(Duration::from_secs(u64::MAX)), 1),
            Duration::from_secs(u64::MAX)
        );
        assert_eq!(
            delay(Some(Duration::from_secs(12)), 3),
            Duration::from_secs(12)
        );
        assert_eq!(
            delay(Some(Duration::from_secs(600)), 1),
            Duration::from_secs(600)
        );
    }
    #[tokio::test(start_paused = true)]
    async fn cooldown_is_shared_by_callers_but_not_models_and_cancel_clears_notice() {
        let key: Key = ("unit-test".into(), "shared-model".into());
        let other = (key.0.clone(), "other-model".into());
        cool_down(key.clone(), Duration::from_secs(15));
        let deadline = Instant::now() + Duration::from_secs(300);
        wait(&other, &CancellationToken::new(), 1, deadline)
            .await
            .unwrap();
        tokio::time::advance(Duration::from_secs(5)).await;
        let start = Instant::now();
        let first = CancellationToken::new();
        let second = CancellationToken::new();
        let (a, b) = tokio::join!(
            wait(&key, &first, 1, deadline),
            wait(&key, &second, 1, deadline)
        );
        assert!(a.is_ok() && b.is_ok());
        assert_eq!(start.elapsed(), Duration::from_secs(10));
        cool_down(key.clone(), Duration::from_secs(60));
        let cancel = CancellationToken::new();
        let task_cancel = cancel.clone();
        let task = tokio::spawn(async move { wait(&key, &task_cancel, 2, deadline).await });
        tokio::task::yield_now().await;
        assert!(waiting_notices().iter().any(|s| s.contains("rate limited")));
        let start = Instant::now();
        cancel.cancel();
        assert_eq!(
            task.await.unwrap(),
            Err(super::super::TransportError::Cancelled)
        );
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert!(waiting_notices().is_empty());
    }
}
