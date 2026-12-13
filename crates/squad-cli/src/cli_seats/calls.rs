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
    Cancelled,
    Timeout,
}
impl std::fmt::Display for CallRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cap { used, cap } => write!(f, "{used} calls used today, limit {cap} (SQUAD_CLI_DAILY_MAX_CALLS). Resets at 00:00 local time tomorrow. Nothing was sent."),
            Self::Timeout => f.write_str("Timed out waiting for the CLI call counter. Nothing was sent; try again or Back."),
            Self::Storage => f.write_str("Squad cannot save its daily CLI call record, so it will not start a CLI. Nothing was sent."),
            Self::Cancelled => f.write_str("CLI call cancelled before dispatch. Nothing was sent."),
        }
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
        let _guard = self.spawn_guard(cancel).await?;
        self.count_locked(cap, cancel).await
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
    pub(super) async fn count_locked(
        &self,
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
        let r: Record = serde_json::from_slice(&data).map_err(|_| CallRefusal::Storage)?;
        if chrono::NaiveDate::parse_from_str(&r.day, "%Y-%m-%d").is_err() {
            return Err(CallRefusal::Storage);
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
    #[cfg(test)]
    pub fn available_permits(&self) -> usize {
        let (limit, running) = *self.state.lock().unwrap();
        limit.saturating_sub(running)
    }
    #[cfg(test)]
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
    #[tokio::test]
    async fn concurrent_writers_cannot_pass_the_cap() {
        let t = crate::cli_seats::workspace::test_dir();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..20 {
            let path = t.path().to_owned();
            tasks.spawn(async move {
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
        assert_eq!(counter.today(&c).await, Err(CallRefusal::Storage));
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
