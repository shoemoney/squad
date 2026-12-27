//! Daily CLI spawn accounting, serialized across Squad processes.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
#[derive(Debug, PartialEq, Eq)]
pub enum CallRefusal {
    Cap { used: u64, cap: u64 },
    Storage,
    Corrupt,
    Cancelled,
    Timeout,
}
impl std::fmt::Display for CallRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cap { cap: 0, .. } => f.write_str("CLI calls are turned off (SQUAD_CLI_DAILY_MAX_CALLS=0). Nothing was sent."),
            Self::Cap { used, cap } => write!(f, "Used {used} of {cap} CLI calls today (SQUAD_CLI_DAILY_MAX_CALLS). Resets at 00:00 local time tomorrow. Nothing was sent."),
            Self::Timeout => f.write_str("Timed out waiting for the CLI call counter. Nothing was sent; try again or Back."),
            Self::Storage => f.write_str("Squad cannot save its daily CLI call record, so it will not start a CLI. Nothing was sent."),
            Self::Corrupt => f.write_str("Squad cannot read its daily CLI call count (cli-calls.json in its data folder), so it will not start a CLI. Run squad doctor --seats for the fix. Nothing was sent."),
            Self::Cancelled => f.write_str("CLI call cancelled before dispatch. Nothing was sent."),
        }
    }
}
/// Optional caller-authorized model-spawn budget, shared across engine retries.
/// Quota-free probes do not claim it. Unlisted kinds are refused.
#[derive(Debug)]
pub struct RunBudget(std::sync::Mutex<std::collections::BTreeMap<super::CliKind, u64>>);
impl RunBudget {
    pub fn new(limits: std::collections::BTreeMap<super::CliKind, u64>) -> Self {
        Self(std::sync::Mutex::new(limits))
    }
    pub(super) fn claim(&self, kind: super::CliKind) -> bool {
        let Ok(mut limits) = self.0.lock() else {
            return false;
        };
        let Some(left) = limits.get_mut(&kind) else {
            return false;
        };
        if *left == 0 {
            return false;
        }
        *left -= 1;
        true
    }
}
pub struct CallCounter {
    path: PathBuf,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    day: String,
    calls: u64,
}
impl CallCounter {
    pub fn open(data: &Path) -> Self {
        Self {
            path: data.join("cli-calls.json"),
        }
    }
    #[cfg(test)]
    pub async fn count_spawn(
        &self,
        cap: u64,
        cancel: &CancellationToken,
    ) -> Result<u64, CallRefusal> {
        let guard = self.spawn_guard(cancel).await?;
        self.count_locked(&guard, cap, cancel).await
    }
    /// Queue local dispatches before inventory and the bounded interprocess wait.
    pub(super) async fn local_guard(
        &self,
        cancel: &CancellationToken,
    ) -> Result<tokio::sync::OwnedMutexGuard<()>, CallRefusal> {
        use std::sync::{Arc, Mutex, OnceLock, Weak};
        static QUEUES: OnceLock<
            Mutex<std::collections::BTreeMap<PathBuf, Weak<tokio::sync::Mutex<()>>>>,
        > = OnceLock::new();
        let queue = {
            let mut queues = QUEUES.get_or_init(Mutex::default).lock().unwrap();
            queues.retain(|_, v| v.strong_count() > 0);
            let slot = queues.entry(self.path.clone()).or_default();
            match slot.upgrade() {
                Some(queue) => queue,
                None => {
                    let queue = Arc::new(tokio::sync::Mutex::new(()));
                    *slot = Arc::downgrade(&queue);
                    queue
                }
            }
        };
        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(CallRefusal::Cancelled),
            guard = queue.lock_owned() => Ok(guard),
        }
    }
    pub(super) async fn spawn_guard(
        &self,
        cancel: &CancellationToken,
    ) -> Result<super::lock::Guard, CallRefusal> {
        let parent = self.path.parent().ok_or(CallRefusal::Storage)?;
        let mut directories = std::fs::DirBuilder::new();
        directories.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directories.mode(0o700);
        }
        directories
            .create(parent)
            .map_err(|_| CallRefusal::Storage)?;
        tokio::time::timeout(
            std::time::Duration::from_secs(2),
            super::lock::Guard::acquire(&parent.join("cli-calls.lock"), cancel),
        )
        .await
        .map_err(|_| CallRefusal::Timeout)?
        .map_err(|e| match e {
            super::lock::LockError::Cancelled => CallRefusal::Cancelled,
            super::lock::LockError::Storage(_) => CallRefusal::Storage,
        })
    }
    /// Asking for the lock makes an unlocked count a compile error.
    pub(super) async fn count_locked(
        &self,
        _held: &super::lock::Guard,
        cap: u64,
        cancel: &CancellationToken,
    ) -> Result<u64, CallRefusal> {
        let parent = self.path.parent().ok_or(CallRefusal::Storage)?;
        let used = self.today(cancel).await?;
        if used >= cap {
            return Err(CallRefusal::Cap { used, cap });
        }
        let calls = used.checked_add(1).ok_or(CallRefusal::Storage)?;
        let record = Record {
            day: chrono::Local::now().format("%Y-%m-%d").to_string(),
            calls,
        };
        let text = serde_json::to_string(&record).map_err(|_| CallRefusal::Storage)?;
        if cancel.is_cancelled() {
            return Err(CallRefusal::Cancelled);
        }
        use std::io::Write;
        let mut temporary =
            tempfile::NamedTempFile::new_in(parent).map_err(|_| CallRefusal::Storage)?;
        temporary
            .write_all(text.as_bytes())
            .map_err(|_| CallRefusal::Storage)?;
        temporary
            .as_file()
            .sync_all()
            .map_err(|_| CallRefusal::Storage)?;
        temporary
            .persist(&self.path)
            .map_err(|_| CallRefusal::Storage)?;
        // The swap itself is only safe once the folder is on disk too.
        #[cfg(unix)]
        fs::File::open(parent)
            .and_then(|folder| folder.sync_all())
            .map_err(|_| CallRefusal::Storage)?;
        Ok(calls)
    }
    pub async fn today(&self, cancel: &CancellationToken) -> Result<u64, CallRefusal> {
        // Absence is read-only: doctor must not create the data folder or a lock file.
        match fs::symlink_metadata(&self.path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(_) => return Err(CallRefusal::Storage),
            Ok(m) if !m.is_file() || m.file_type().is_symlink() => {
                return Err(CallRefusal::Storage);
            }
            _ => {}
        }
        if cancel.is_cancelled() {
            return Err(CallRefusal::Cancelled);
        }
        // Writers replace the complete record atomically. Reading that snapshot
        // needs no lock and works in a read-only directory.
        let data = fs::read(&self.path).map_err(|_| CallRefusal::Storage)?;
        let r: Record = serde_json::from_slice(&data).map_err(|_| CallRefusal::Corrupt)?;
        if chrono::NaiveDate::parse_from_str(&r.day, "%Y-%m-%d").is_err() {
            return Err(CallRefusal::Corrupt);
        }
        Ok(
            if r.day == chrono::Local::now().format("%Y-%m-%d").to_string() {
                r.calls
            } else {
                0
            },
        )
    }
}
/// A reloadable per-kind limit. Existing calls keep their permits; lowering
/// the limit blocks new calls until the running count is below the new limit.
pub struct Limiter {
    state: std::sync::Mutex<(usize, usize)>, // limit, running
    changed: tokio::sync::Notify,
}
pub struct Permit(std::sync::Arc<Limiter>);
impl Limiter {
    pub fn new(limit: usize) -> Self {
        Self {
            state: std::sync::Mutex::new((limit, 0)),
            changed: tokio::sync::Notify::new(),
        }
    }
    pub fn resize(&self, limit: usize) {
        self.state.lock().unwrap().0 = limit;
        self.changed.notify_waiters();
    }
    #[cfg(test)]
    pub fn available_permits(&self) -> usize {
        let (limit, running) = *self.state.lock().unwrap();
        limit.saturating_sub(running)
    }
    #[cfg(test)]
    pub fn add_permits(&self, n: usize) {
        self.state.lock().unwrap().0 += n;
        self.changed.notify_waiters();
    }
    pub async fn acquire_owned(self: std::sync::Arc<Self>) -> Permit {
        loop {
            // Register before observing state, so a release cannot be missed.
            let changed = self.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            {
                let mut state = self.state.lock().unwrap();
                if state.1 < state.0 {
                    state.1 += 1;
                    return Permit(self.clone());
                }
            }
            changed.await;
        }
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().1 -= 1;
        self.0.changed.notify_waiters();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn local_dispatch_queue_waits_without_touching_the_process_lock_and_cancels() {
        use std::{future::Future, task::Poll};
        for cancel_wait in [false, true] {
            let t = crate::cli_seats::workspace::test_dir();
            let counter = CallCounter::open(t.path());
            let first = counter
                .local_guard(&CancellationToken::new())
                .await
                .unwrap();
            let other = CallCounter::open(t.path());
            let cancel = CancellationToken::new();
            let second = other.local_guard(&cancel);
            tokio::pin!(second);
            std::future::poll_fn(|cx| {
                assert!(second.as_mut().poll(cx).is_pending());
                Poll::Ready(())
            })
            .await;
            assert!(!t.path().join("cli-calls.lock").exists());
            if cancel_wait {
                cancel.cancel();
                assert!(matches!(second.await, Err(CallRefusal::Cancelled)));
                drop(first);
            } else {
                drop(first);
                assert!(second.await.is_ok());
            }
        }
    }
    #[test]
    fn a_run_budget_refuses_unlisted_kinds_and_keeps_kinds_apart() {
        use crate::cli_seats::CliKind;
        let budget = RunBudget::new([(CliKind::Claude, 2), (CliKind::Codex, 1)].into());
        assert!(!budget.claim(CliKind::Muse));
        assert!(budget.claim(CliKind::Claude));
        assert!(budget.claim(CliKind::Claude));
        assert!(!budget.claim(CliKind::Claude));
        assert!(budget.claim(CliKind::Codex));
        assert!(!budget.claim(CliKind::Codex));
    }
    #[tokio::test]
    async fn raising_the_limit_wakes_a_waiter_and_a_dropped_wait_uses_no_slot() {
        use std::time::Duration;
        let limit = std::sync::Arc::new(Limiter::new(0));
        let gave_up =
            tokio::time::timeout(Duration::from_millis(30), limit.clone().acquire_owned());
        assert!(gave_up.await.is_err());

        let waiter = tokio::spawn(limit.clone().acquire_owned());
        tokio::task::yield_now().await;
        limit.resize(1);
        let permit = tokio::time::timeout(Duration::from_secs(5), waiter)
            .await
            .unwrap()
            .unwrap();
        drop(permit);
        assert_eq!(limit.available_permits(), 1);
    }
    #[test]
    fn cap_messages_distinguish_disabled_and_reached() {
        let off = CallRefusal::Cap { used: 0, cap: 0 }.to_string();
        assert!(off.contains("CLI calls are turned off (SQUAD_CLI_DAILY_MAX_CALLS=0)"));
        assert!(!off.contains("cap reached"));
        let reached = CallRefusal::Cap { used: 7, cap: 7 }.to_string();
        assert!(reached.contains("Used 7 of 7") && reached.contains("00:00 local time tomorrow"));
    }
    #[tokio::test(start_paused = true)]
    async fn a_held_lock_times_out_without_counting() {
        let t = crate::cli_seats::workspace::test_dir();
        let stop = CancellationToken::new();
        let counter = CallCounter::open(t.path());
        let _held = counter
            .spawn_guard(&stop)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            counter.count_spawn(200, &stop).await,
            Err(CallRefusal::Timeout)
        );
        assert!(!t.path().join("cli-calls.json").exists());
    }
    #[tokio::test]
    async fn cancelling_a_counter_lock_wait_never_counts() {
        let t = crate::cli_seats::workspace::test_dir();
        let guard = super::super::lock::Guard::acquire(
            &t.path().join("cli-calls.lock"),
            &CancellationToken::new(),
        )
        .await
        .unwrap_or_else(|_| panic!("lock"));
        let stop = CancellationToken::new();
        let child = stop.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(30)).await;
            child.cancel();
        });
        assert_eq!(
            CallCounter::open(t.path()).count_spawn(200, &stop).await,
            Err(CallRefusal::Cancelled)
        );
        assert!(!t.path().join("cli-calls.json").exists());
        drop(guard);
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn a_symlinked_record_cannot_overwrite_another_file() {
        let t = crate::cli_seats::workspace::test_dir();
        let victim = t.path().join("unrelated");
        fs::write(&victim, "untouched").unwrap();
        std::os::unix::fs::symlink(&victim, t.path().join("cli-calls.json")).unwrap();
        assert_eq!(
            CallCounter::open(t.path())
                .count_spawn(200, &CancellationToken::new())
                .await,
            Err(CallRefusal::Storage)
        );
        assert_eq!(fs::read_to_string(&victim).unwrap(), "untouched");
    }
    #[tokio::test]
    async fn every_spawn_counts_and_none_is_refunded() {
        let t = crate::cli_seats::workspace::test_dir();
        let c = CallCounter::open(t.path());
        let stop = CancellationToken::new();
        for n in 1..=200 {
            assert_eq!(c.count_spawn(200, &stop).await, Ok(n));
        }
        assert_eq!(
            c.count_spawn(200, &stop).await,
            Err(CallRefusal::Cap {
                used: 200,
                cap: 200
            })
        );
        assert_eq!(c.today(&stop).await, Ok(200));
        fs::write(
            t.path().join("cli-calls.json"),
            r#"{"day":"2000-01-01","calls":200}"#,
        )
        .unwrap();
        assert_eq!(c.count_spawn(200, &stop).await, Ok(1));
        stop.cancel();
        assert_eq!(c.count_spawn(200, &stop).await, Err(CallRefusal::Cancelled));
        assert_eq!(c.today(&CancellationToken::new()).await, Ok(1));
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_writers_cannot_pass_the_cap() {
        let t = crate::cli_seats::workspace::test_dir();
        let mut tasks = tokio::task::JoinSet::new();
        // Everyone waits here, then all 20 go at once.
        let gate = std::sync::Arc::new(tokio::sync::Barrier::new(20));
        for _ in 0..20 {
            let (path, gate) = (t.path().to_owned(), gate.clone());
            tasks.spawn(async move {
                gate.wait().await;
                CallCounter::open(&path)
                    .count_spawn(7, &CancellationToken::new())
                    .await
            });
        }
        let mut successes = Vec::new();
        while let Some(r) = tasks.join_next().await {
            match r.unwrap() {
                Ok(n) => successes.push(n),
                Err(CallRefusal::Cap { used: 7, cap: 7 }) => (),
                other => panic!("{other:?}"),
            }
        }
        successes.sort();
        assert_eq!(successes, (1..=7).collect::<Vec<_>>());
        assert_eq!(
            CallCounter::open(t.path())
                .today(&CancellationToken::new())
                .await,
            Ok(7)
        );
    }
    #[tokio::test]
    async fn today_is_read_only_and_corruption_refuses() {
        let t = crate::cli_seats::workspace::test_dir();
        let counter = CallCounter::open(t.path());
        let c = CancellationToken::new();
        assert_eq!(counter.today(&c).await, Ok(0));
        assert_eq!(fs::read_dir(t.path()).unwrap().count(), 0);
        fs::write(t.path().join("cli-calls.json"), "bad").unwrap();
        assert_eq!(counter.today(&c).await, Err(CallRefusal::Corrupt));
        fs::write(
            t.path().join("cli-calls.json"),
            r#"{"day":"soon","calls":1}"#,
        )
        .unwrap();
        assert_eq!(counter.today(&c).await, Err(CallRefusal::Corrupt));
        let message = CallRefusal::Corrupt.to_string();
        assert!(message.contains("cli-calls.json") && message.contains("squad doctor --seats"));
        fs::write(
            t.path().join("cli-calls.json"),
            format!(
                r#"{{"day":"{}","calls":17}}"#,
                chrono::Local::now().format("%Y-%m-%d")
            ),
        )
        .unwrap();
        assert_eq!(counter.today(&c).await, Ok(17));
        assert_eq!(fs::read_dir(t.path()).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(t.path(), fs::Permissions::from_mode(0o500)).unwrap();
            assert_eq!(counter.today(&c).await, Ok(17));
            assert_eq!(fs::read_dir(t.path()).unwrap().count(), 1);
            assert!(!t.path().join("cli-calls.lock").exists());
            fs::set_permissions(t.path(), fs::Permissions::from_mode(0o700)).unwrap();
        }
        c.cancel();
        assert_eq!(counter.today(&c).await, Err(CallRefusal::Cancelled));
    }
}
