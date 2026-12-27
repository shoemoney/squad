//! Advisory interprocess locks, with cancellation while waiting. Drop releases the lock.
use std::{
    fs::{File, OpenOptions},
    path::Path,
    time::Duration,
};
use tokio_util::sync::CancellationToken;
#[derive(Debug)]
pub enum LockError {
    Cancelled,
    Storage(std::io::Error),
}
type OnWait = Box<dyn Fn(bool) + Send + Sync>;
tokio::task_local! {
    static ON_WAIT: OnWait;
}
/// Says the wait is over on every way out: handed over, cancelled, failed or dropped.
struct Waiting;
impl Drop for Waiting {
    fn drop(&mut self) {
        report(false);
    }
}
/// Run `work`, telling `on_wait` when a lock it needs is held elsewhere (true) and when
/// the wait is over (false), so a screen can say what the wait is for.
pub async fn reporting<T>(
    on_wait: impl Fn(bool) + Send + Sync + 'static,
    work: impl std::future::Future<Output = T>,
) -> T {
    ON_WAIT.scope(Box::new(on_wait), work).await
}
fn report(waiting: bool) {
    let _ = ON_WAIT.try_with(|on_wait| on_wait(waiting));
}
pub struct Guard {
    _file: File,
    contended: bool,
}
impl Guard {
    pub fn contended(&self) -> bool {
        self.contended
    }
    pub async fn acquire(path: &Path, cancel: &CancellationToken) -> Result<Self, LockError> {
        if cancel.is_cancelled() {
            return Err(LockError::Cancelled);
        }
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).read(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        let file = options.open(path).map_err(LockError::Storage)?;
        let mut waiting = None;
        loop {
            if cancel.is_cancelled() {
                return Err(LockError::Cancelled);
            }
            match file.try_lock() {
                Ok(()) => {
                    return Ok(Self {
                        _file: file,
                        contended: waiting.is_some(),
                    });
                }
                Err(std::fs::TryLockError::WouldBlock) => {
                    if waiting.is_none() {
                        report(true);
                        waiting = Some(Waiting);
                    }
                    #[cfg(test)]
                    if path.file_name().is_some_and(|n| n == "cli-calls.lock") {
                        std::fs::write(path.with_extension("waiting"), "waiting")
                            .map_err(LockError::Storage)?;
                    }
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(LockError::Storage(e)),
            }
            tokio::select! {
                _ = cancel.cancelled() => return Err(LockError::Cancelled),
                _ = tokio::time::sleep(Duration::from_millis(20)) => {}
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn cancelled_waiter_returns_without_work() {
        let t = crate::cli_seats::workspace::test_dir();
        let p = t.path().join("lock");
        let g = Guard::acquire(&p, &CancellationToken::new())
            .await
            .unwrap_or_else(|_| panic!("lock"));
        let cancel = CancellationToken::new();
        let c = cancel.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            c.cancel();
        });
        let start = std::time::Instant::now();
        assert!(matches!(
            Guard::acquire(&p, &cancel).await,
            Err(LockError::Cancelled)
        ));
        assert!(start.elapsed() < Duration::from_secs(1));
        drop(g);
    }
    #[tokio::test]
    async fn a_wait_that_is_cancelled_or_dropped_says_it_is_over() {
        let t = crate::cli_seats::workspace::test_dir();
        let p = t.path().join("lock");
        let _held = Guard::acquire(&p, &CancellationToken::new())
            .await
            .unwrap_or_else(|_| panic!("lock"));
        let said = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let listen = || {
            let said = said.clone();
            move |waiting| said.lock().unwrap().push(waiting)
        };
        let cancel = CancellationToken::new();
        let (waited, ()) = tokio::join!(reporting(listen(), Guard::acquire(&p, &cancel)), async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            cancel.cancel();
        });
        assert!(matches!(waited, Err(LockError::Cancelled)));
        assert_eq!(*said.lock().unwrap(), [true, false]);

        said.lock().unwrap().clear();
        let never = CancellationToken::new();
        let work = reporting(listen(), Guard::acquire(&p, &never));
        assert!(
            tokio::time::timeout(Duration::from_millis(30), work)
                .await
                .is_err()
        );
        assert_eq!(*said.lock().unwrap(), [true, false]);
    }
    #[tokio::test]
    async fn process_lock_worker() {
        let Some(p) = std::env::var_os("SQUAD_TEST_LOCK_PATH") else {
            return;
        };
        let p = std::path::PathBuf::from(p);
        let f = File::options().read(true).write(true).open(&p).unwrap();
        assert!(matches!(
            f.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        std::fs::write(p.with_extension("waiting"), "waiting").unwrap();
        let _guard = Guard::acquire(&p, &CancellationToken::new())
            .await
            .unwrap_or_else(|_| panic!("child lock"));
        std::fs::write(p.with_extension("acquired"), "acquired").unwrap();
    }
    #[tokio::test]
    async fn two_processes_serialize() {
        let t = crate::cli_seats::workspace::test_dir();
        let p = t.path().join("lock");
        let guard = Guard::acquire(&p, &CancellationToken::new())
            .await
            .unwrap_or_else(|_| panic!("lock"));
        let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "cli_seats::lock::tests::process_lock_worker"])
            .env_clear()
            .env("SQUAD_TEST_LOCK_PATH", &p)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        tokio::time::timeout(Duration::from_secs(3), async {
            while !p.with_extension("waiting").exists() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert!(child.try_wait().unwrap().is_none());
        assert!(!p.with_extension("acquired").exists());
        drop(guard);
        assert!(
            tokio::time::timeout(Duration::from_secs(2), child.wait())
                .await
                .unwrap()
                .unwrap()
                .success()
        );
        assert_eq!(
            std::fs::read(p.with_extension("acquired")).unwrap(),
            b"acquired"
        );
    }
}
