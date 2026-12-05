//! Private document publication shared by all front ends.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub fn is_terminal_control(ch: char) -> bool {
    ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Normalize Markdown line endings and escape terminal controls while preserving tabs.
pub fn escape_markdown(markdown: &str) -> String {
    let mut output = String::with_capacity(markdown.len());
    let mut chars = markdown.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                chars.next_if_eq(&'\n');
                output.push('\n');
            }
            '\n' | '\t' => output.push(ch),
            ch if is_terminal_control(ch) => output.extend(ch.escape_unicode()),
            ch => output.push(ch),
        }
    }
    output
}

pub fn write_markdown(path: &Path, markdown: &str, replace: bool) -> io::Result<()> {
    write_private(path, escape_markdown(markdown).as_bytes(), replace)
}

pub fn export_markdown(
    path: &Path,
    markdown: &str,
    choice: ExportChoice,
) -> io::Result<std::path::PathBuf> {
    write_export(path, escape_markdown(markdown).as_bytes(), choice)
}

pub fn write_private(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    write_with(path, bytes, replace, |_| Ok(()))
}

/// Replacement is allowed only for an explicit caller choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportChoice {
    KeepBoth,
    Replace,
    Cancel,
}
pub const EXPORT_CHOICES: &str = "An export already exists.\n1. Keep both with a numbered name (recommended).\n2. Replace the existing file.\n3. Cancel and keep the existing file.";
pub fn write_export(
    path: &Path,
    bytes: &[u8],
    choice: ExportChoice,
) -> io::Result<std::path::PathBuf> {
    if choice == ExportChoice::Cancel {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Export canceled; existing file kept.",
        ));
    }
    if fs::symlink_metadata(path).is_ok_and(|m| !m.is_file() || m.file_type().is_symlink()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Export destination must be a regular file, not a symbolic link.",
        ));
    }
    if choice == ExportChoice::Replace {
        write_private(path, bytes, true)?;
        return Ok(path.to_owned());
    }
    // No check-then-replace: every candidate is published without replacement.
    for number in 0..10000 {
        let candidate = if number == 0 {
            path.to_owned()
        } else {
            let mut name = path.file_stem().unwrap_or_default().to_os_string();
            name.push(format!(" ({number})"));
            if let Some(extension) = path.extension() {
                name.push(".");
                name.push(extension);
            }
            path.with_file_name(name)
        };
        if fs::symlink_metadata(&candidate).is_ok() {
            continue;
        }
        match write_private(&candidate, bytes, false) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, EXPORT_CHOICES))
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
fn owns_scratch(file: &fs::File, path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let (Ok(owned), Ok(current)) = (file.metadata(), fs::symlink_metadata(path)) else {
            return false;
        };
        current.is_file()
            && !current.file_type().is_symlink()
            && current.dev() == owned.dev()
            && current.ino() == owned.ino()
    }
    #[cfg(not(unix))]
    {
        // Conservatively leave scratch files when identity cannot be checked.
        let _ = (file, path);
        false
    }
}
fn verify_scratch(file: &fs::File, path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    if !owns_scratch(file, path) {
        return Err(io::Error::other(
            "Temporary document path changed; the replacement was left untouched.",
        ));
    }
    #[cfg(not(unix))]
    let _ = (file, path);
    Ok(())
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
    let mut scratch_owned = true;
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
        verify_scratch(&file, &scratch)?;
        check_destination(path)?;
        if replace {
            fs::rename(&scratch, path)?;
            scratch_owned = false;
        } else {
            // link is an atomic no-replace publication on Linux and macOS.
            fs::hard_link(&scratch, path)?;
            checkpoint("linked")?;
            verify_scratch(&file, &scratch)?;
            fs::remove_file(&scratch)?;
            scratch_owned = false;
        }
        checkpoint("published")?;
        sync_parent(path)?;
        checkpoint("directory_synced")
    })();
    // Publication relinquishes the scratch name. On failure, remove it only
    // while it still identifies the descriptor we exclusively created.
    if scratch_owned && owns_scratch(&file, &scratch) {
        let _ = fs::remove_file(&scratch);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_writer_normalizes_line_endings_and_escapes_bare_escape() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        write_markdown(&path, "line1\r\nline2\rline3", false).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "line1\nline2\nline3");

        write_markdown(&path, "line1\r\nline2\rline3\t\x1b", true).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "line1\nline2\nline3\t\\u{1b}"
        );
    }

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
    #[cfg(unix)]
    #[test]
    fn scratch_replacement_cannot_publish_or_remove_an_unowned_file() {
        for (replace, stop) in [(true, "created"), (false, "linked"), (true, "published")] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("report.md");
            if replace {
                fs::write(&path, b"old sentinel").unwrap();
            }
            let mut scratch = std::path::PathBuf::new();
            let result = write_with(&path, b"complete replacement", replace, |step| {
                if step == "created" {
                    scratch = fs::read_dir(root.path())?
                        .map(|entry| entry.unwrap().path())
                        .find(|path| {
                            path.file_name()
                                .unwrap()
                                .to_string_lossy()
                                .starts_with(".squad-write-")
                        })
                        .unwrap();
                }
                if step == stop {
                    if scratch.exists() {
                        fs::remove_file(&scratch)?;
                    }
                    fs::write(&scratch, b"unowned sentinel")?;
                    if step == "published" {
                        return Err(io::Error::other("injected post-publication failure"));
                    }
                }
                Ok(())
            });
            assert!(result.is_err(), "changed scratch path must fail at {stop}");
            assert_eq!(fs::read(&scratch).unwrap(), b"unowned sentinel", "{stop}");
            assert_eq!(
                fs::read(&path).unwrap(),
                if stop == "created" {
                    b"old sentinel".as_slice()
                } else {
                    b"complete replacement".as_slice()
                },
                "{stop}"
            );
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

#[cfg(test)]
mod export_choice_tests {
    #[test]
    fn keep_both_replace_and_cancel_require_distinct_explicit_choices() {
        use super::*;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        fs::write(&path, b"annotated original").unwrap();
        let numbered = write_export(&path, b"new report", ExportChoice::KeepBoth).unwrap();
        assert_eq!(numbered.file_name().unwrap(), "report (1).md");
        assert_eq!(fs::read(&path).unwrap(), b"annotated original");
        assert!(write_export(&path, b"canceled", ExportChoice::Cancel).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"annotated original");
        write_export(&path, b"approved replacement", ExportChoice::Replace).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"approved replacement");
        assert_eq!(fs::read(numbered).unwrap(), b"new report");
    }
}
