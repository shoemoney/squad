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
pub struct Guard {
    _file: File,
}
impl Guard {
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
        loop {
            if cancel.is_cancelled() {
                return Err(LockError::Cancelled);
            }
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(std::fs::TryLockError::WouldBlock) => {}
                Err(std::fs::TryLockError::Error(e)) => return Err(LockError::Storage(e)),
            }
            tokio::select! { _=cancel.cancelled()=> return Err(LockError::Cancelled), _=tokio::time::sleep(Duration::from_millis(20))=>{} }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn cancelled_waiter_returns_without_work() {
        let t = tempfile::tempdir().unwrap();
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
    async fn two_processes_serialize() {
        use tokio::process::Command;
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("lock");
        let g = Guard::acquire(&p, &CancellationToken::new())
            .await
            .unwrap_or_else(|_| panic!("lock"));
        // The system flock takes the same OS lock as std::fs::File::try_lock.
        let mut child = Command::new("flock")
            .arg(&p)
            .args(["/bin/echo", "acquired"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(child.try_wait().unwrap().is_none());
        drop(g);
        let out = tokio::time::timeout(Duration::from_secs(2), child.wait_with_output())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(out.stdout, b"acquired\n");
    }
}
