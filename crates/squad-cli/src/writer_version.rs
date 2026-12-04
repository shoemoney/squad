//! Advisory application-version compatibility, independent of SQLite schema.
use std::io::{self, Read, Write};
use std::path::Path;

const MARKER: &str = "writer-version.json";

// Open the leaf without following links or waiting on a pipe; validate the
// descriptor itself before reading or locking it.
fn open_regular(path: &Path, writing: bool) -> io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options
        .read(true)
        .write(writing)
        .create(writing)
        .truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Writer metadata must be a regular file",
        ));
    }
    Ok(file)
}

fn acquire(lock: &std::fs::File) -> io::Result<()> {
    let started = std::time::Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(()),
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
            Err(std::fs::TryLockError::WouldBlock) => {
                if started.elapsed() >= std::time::Duration::from_secs(1) {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Writer metadata is busy; retry or use a separate data directory",
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }
}

fn read(root: &Path) -> io::Result<Option<semver::Version>> {
    match open_regular(&root.join(MARKER), false) {
        Ok(file) => {
            const LIMIT: u64 = 16 * 1024;
            let mut bytes = Vec::new();
            file.take(LIMIT + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > LIMIT {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Writer metadata is too large",
                ));
            }
            let value: serde_json::Value = serde_json::from_slice(&bytes)?;
            value["version"]
                .as_str()
                .and_then(|text| semver::Version::parse(text).ok())
                .map(Some)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid writer version"))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn warning(previous: Option<&semver::Version>, current: &semver::Version) -> Option<String> {
    previous.filter(|previous| previous.cmp_precedence(current).is_gt()).map(|previous| {
        format!("This data directory was written by Squad {previous}; newer sessions may not display fully in {current}. Use --data-dir /path/to/separate-folder for separate data; read access remains available.")
    })
}

/// Readers never create a marker or require write access. Writers preserve the
/// highest semantic version, including across concurrent opens and downgrades.
/// This is advisory: an application version is not a schema migration number.
pub fn observe(root: &Path, current: &str, writing: bool) -> io::Result<Option<String>> {
    let current = semver::Version::parse(current)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if !writing {
        return Ok(match read(root) {
            Ok(previous) => warning(previous.as_ref(), &current),
            Err(_) => Some("Data directory writer version could not be read; read access remains available. Use --data-dir /path/to/separate-folder for separate data.".into()),
        });
    }
    std::fs::create_dir_all(root)?;
    let lock = open_regular(&root.join("writer-version.lock"), true)?;
    acquire(&lock)?;
    struct Unlock(std::fs::File);
    impl Drop for Unlock {
        fn drop(&mut self) {
            let _ = self.0.unlock();
        }
    }
    let _lock = Unlock(lock);
    let previous = read(root)?;
    let notice = warning(previous.as_ref(), &current);
    if previous
        .as_ref()
        .is_none_or(|previous| current.cmp_precedence(previous).is_gt())
    {
        let temporary = root.join(format!(".writer-version-{}", uuid::Uuid::new_v4()));
        let result = (|| {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary)?;
            file.write_all(
                serde_json::to_string(&serde_json::json!({"version":current.to_string()}))?
                    .as_bytes(),
            )?;
            file.sync_all()?;
            squad_store::document::replace_synced(&temporary, &root.join(MARKER))
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result?;
    }
    Ok(notice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_and_downgrade_preserve_highest_writer_and_keep_reads_available() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        assert_eq!(observe(root, "0.8.0", true).unwrap(), None);
        assert_eq!(observe(root, "0.9.0-beta.1", true).unwrap(), None);
        let before = std::fs::read(root.join(MARKER)).unwrap();
        for writing in [false, true] {
            let notice = observe(root, "0.8.0", writing).unwrap().unwrap();
            assert!(notice.contains("written by Squad 0.9.0-beta.1"));
            assert!(notice.contains("newer sessions may not display fully"));
            assert!(notice.contains("--data-dir /path/to/separate-folder"));
            assert!(!notice.contains('\n'));
            assert_eq!(std::fs::read(root.join(MARKER)).unwrap(), before);
        }
        assert_eq!(observe(root, "0.9.0", true).unwrap(), None);
        assert!(observe(root, "0.9.0-beta.1", false).unwrap().is_some());
    }

    #[test]
    fn old_unmarked_data_and_equal_version_reads_do_not_mutate_metadata() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        assert_eq!(observe(root, "0.8.0", false).unwrap(), None);
        assert_eq!(std::fs::read_dir(root).unwrap().count(), 0);
        observe(root, "1.0.0", true).unwrap();
        let before = std::fs::read(root.join(MARKER)).unwrap();
        assert_eq!(observe(root, "1.0.0", false).unwrap(), None);
        assert_eq!(std::fs::read(root.join(MARKER)).unwrap(), before);
    }
}

#[cfg(all(test, unix))]
mod leaf_safety_tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::time::Duration;

    fn bounded_observe(root: &Path, writing: bool) -> io::Result<Option<String>> {
        let root = root.to_owned();
        let (send, receive) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            send.send(observe(&root, "1.0.0", writing)).unwrap();
        });
        let result = receive
            .recv_timeout(Duration::from_secs(3))
            .expect("writer metadata must not hang a command");
        thread.join().unwrap();
        result
    }

    #[test]
    fn symlink_markers_and_locks_are_refused_without_touching_the_target() {
        for leaf in [MARKER, "writer-version.lock"] {
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path();
            let target = root.join("target");
            let bytes = br#"{"version":"2.0.0"}"#;
            std::fs::write(&target, bytes).unwrap();
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();
            symlink(&target, root.join(leaf)).unwrap();
            if leaf == MARKER {
                assert!(
                    bounded_observe(root, false)
                        .unwrap()
                        .unwrap()
                        .contains("could not be read")
                );
            }
            assert!(bounded_observe(root, true).is_err());
            assert!(
                std::fs::symlink_metadata(root.join(leaf))
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            assert_eq!(std::fs::read(&target).unwrap(), bytes);
            assert_eq!(
                std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o640
            );
        }
    }

    #[test]
    fn fifo_markers_and_locks_refuse_promptly_and_reads_stay_advisory() {
        for leaf in [MARKER, "writer-version.lock"] {
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path();
            assert!(
                std::process::Command::new("mkfifo")
                    .arg(root.join(leaf))
                    .status()
                    .unwrap()
                    .success()
            );
            let read_notice = bounded_observe(root, false).unwrap();
            if leaf == MARKER {
                assert!(
                    read_notice
                        .unwrap()
                        .contains("read access remains available")
                );
            } else {
                assert!(read_notice.is_none());
            }
            assert!(bounded_observe(root, true).is_err());
        }
    }

    #[test]
    fn contended_marker_lock_has_a_deadline_and_does_not_advance_the_version() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        observe(root, "0.9.0-beta.1", true).unwrap();
        let before = std::fs::read(root.join(MARKER)).unwrap();
        let lock = open_regular(&root.join("writer-version.lock"), true).unwrap();
        lock.lock().unwrap();
        assert_eq!(
            bounded_observe(root, true).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        assert_eq!(std::fs::read(root.join(MARKER)).unwrap(), before);
        lock.unlock().unwrap();
        observe(root, "1.0.0", true).unwrap();
    }

    #[test]
    fn oversized_marker_reads_are_bounded_and_never_replace_the_source() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let bytes = vec![b'x'; 32 * 1024];
        std::fs::write(root.join(MARKER), &bytes).unwrap();
        assert!(
            bounded_observe(root, false)
                .unwrap()
                .unwrap()
                .contains("could not be read")
        );
        assert!(bounded_observe(root, true).is_err());
        assert_eq!(std::fs::read(root.join(MARKER)).unwrap(), bytes);
    }
}
