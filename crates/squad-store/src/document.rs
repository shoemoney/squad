//! Private document publication shared by all front ends.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub fn write_private(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    write_with(path, bytes, replace, |stage| {
        #[cfg(feature = "crash-tests")]
        crate::crash_checkpoint(&format!(
            "document:{}:{stage}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        #[cfg(not(feature = "crash-tests"))]
        let _ = stage;
        Ok(())
    })
}

/// Persist the namespace change before acknowledging publication (Linux/macOS).
pub fn sync_parent(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        // Callers may just have created a directory chain. Persist each child
        // entry in its parent too, so a durable file cannot lose its directory.
        let directory = fs::canonicalize(parent(path))?;
        for ancestor in directory.ancestors() {
            fs::File::open(ancestor)?.sync_all()?;
        }
    }
    Ok(())
}
fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn check_destination(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() || meta.file_type().is_symlink() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination must be a regular file, never a symbolic link",
        )),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}
fn write_with(
    path: &Path,
    bytes: &[u8],
    replace: bool,
    mut checkpoint: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    check_destination(path)?;
    let (scratch, mut file) = loop {
        let scratch = parent(path).join(format!(
            ".squad-write-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        match options.open(&scratch) {
            Ok(file) => break (scratch, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = (|| {
        checkpoint("created")?;
        let split = bytes.len() / 2;
        file.write_all(&bytes[..split])?;
        checkpoint("partial")?;
        file.write_all(&bytes[split..])?;
        checkpoint("written")?;
        file.flush()?;
        checkpoint("flushed")?;
        file.sync_all()?;
        checkpoint("file_synced")?;
        check_destination(path)?;
        if replace {
            fs::rename(&scratch, path)?;
        } else {
            // link is an atomic no-replace publication on Linux and macOS.
            fs::hard_link(&scratch, path)?;
            checkpoint("linked")?;
            fs::remove_file(&scratch)?;
        }
        checkpoint("published")?;
        sync_parent(path)?;
        checkpoint("directory_synced")
    })();
    // The scratch name is ours only after the exclusive open above succeeds.
    let _ = fs::remove_file(&scratch);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_publication_never_exposes_partial_document() {
        for replace in [false, true] {
            for stop in [
                "created",
                "partial",
                "written",
                "flushed",
                "file_synced",
                "linked",
                "published",
                "directory_synced",
            ] {
                if replace && stop == "linked" {
                    continue;
                }
                let root = tempfile::tempdir().unwrap();
                let path = root.path().join("report.md");
                if replace {
                    fs::write(&path, b"old sentinel").unwrap();
                }
                let result = write_with(&path, b"complete replacement", replace, |step| {
                    if step == stop {
                        Err(io::Error::other("injected interruption"))
                    } else {
                        Ok(())
                    }
                });
                assert!(result.is_err(), "checkpoint {stop} must be reached");
                #[cfg(unix)]
                if path.exists() && matches!(stop, "linked" | "published" | "directory_synced") {
                    use std::os::unix::fs::PermissionsExt;
                    assert_eq!(
                        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                        0o600
                    );
                }
                let published = matches!(stop, "linked" | "published" | "directory_synced");
                if published {
                    assert_eq!(fs::read(&path).unwrap(), b"complete replacement");
                } else if replace {
                    assert_eq!(fs::read(&path).unwrap(), b"old sentinel", "{stop}");
                } else {
                    assert!(!path.exists(), "{stop}");
                }
            }
        }
    }
    #[test]
    fn publication_orders_syncs_and_refuses_existing_no_replace() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        let mut steps = Vec::new();
        write_with(&path, b"complete", false, |step| {
            steps.push(step.to_owned());
            Ok(())
        })
        .unwrap();
        assert_eq!(
            steps,
            [
                "created",
                "partial",
                "written",
                "flushed",
                "file_synced",
                "linked",
                "published",
                "directory_synced"
            ]
        );
        assert_eq!(
            write_private(&path, b"other", false).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&path).unwrap(), b"complete");
    }
}

/// Publish a caller-owned, completely written settings scratch file.
pub fn replace_synced(temporary: &Path, destination: &Path) -> io::Result<()> {
    replace_with(temporary, destination, |_| Ok(()))
}
fn replace_with(
    temporary: &Path,
    destination: &Path,
    mut checkpoint: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    fs::File::open(temporary)?.sync_all()?;
    checkpoint("file_synced")?;
    fs::rename(temporary, destination)?;
    checkpoint("renamed")?;
    sync_parent(destination)?;
    checkpoint("directory_synced")
}
#[cfg(test)]
mod replacement_tests {
    use super::*;
    #[test]
    fn settings_acknowledgement_requires_directory_sync() {
        for stop in ["file_synced", "renamed", "directory_synced", "success"] {
            let root = tempfile::tempdir().unwrap();
            let temp = root.path().join("scratch");
            let dest = root.path().join("settings");
            fs::write(&temp, "new").unwrap();
            fs::write(&dest, "old").unwrap();
            let mut steps = Vec::new();
            let result = replace_with(&temp, &dest, |step| {
                steps.push(step.to_owned());
                if step == stop {
                    Err(io::Error::other("injected failure"))
                } else {
                    Ok(())
                }
            });
            if stop == "success" {
                result.unwrap();
                assert_eq!(steps, ["file_synced", "renamed", "directory_synced"]);
            } else {
                assert!(result.is_err(), "missing {stop}");
            }
            assert_eq!(
                fs::read_to_string(&dest).unwrap(),
                if stop == "file_synced" { "old" } else { "new" }
            );
        }
    }
}
