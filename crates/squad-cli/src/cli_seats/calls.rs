//! Read-only daily count for Phase 1 diagnostics. No spawn counter writer yet.
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
#[derive(Debug, PartialEq, Eq)]
pub enum CallRefusal {
    Storage,
    Cancelled,
}
pub struct CallCounter {
    path: PathBuf,
}
#[derive(Deserialize)]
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
#[cfg(test)]
mod tests {
    use super::*;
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
