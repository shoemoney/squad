//! Advisory application-version compatibility, independent of SQLite schema.
use std::io::{self, Write};
use std::path::Path;

const MARKER: &str = "writer-version.json";

fn read(root: &Path) -> io::Result<Option<semver::Version>> {
    match std::fs::read(root.join(MARKER)) {
        Ok(bytes) => {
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
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let lock = options.open(root.join("writer-version.lock"))?;
    lock.lock()?;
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
            std::fs::rename(&temporary, root.join(MARKER))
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
