//! Read-only store adapter: never calls Store::open (which configures a writer).
use crate::args::Export;
use rusqlite::{Connection, OpenFlags};
use std::{io::Write, path::Path};

pub fn open_readonly(data_dir: &Path) -> rusqlite::Result<Connection> {
    squad_store::format_guard::check(&data_dir.join("squad.db"))?;
    let db = Connection::open_with_flags(
        data_dir.join("squad.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(db)
}
pub fn run(
    data_dir: &Path,
    args: &Export,
    stdout: &mut dyn Write,
) -> Result<(), squad_core::room::RoomError> {
    run_with_prompt(data_dir, args, stdout, false)
}
pub fn run_with_prompt(
    data_dir: &Path,
    args: &Export,
    stdout: &mut dyn Write,
    prompt: bool,
) -> Result<(), squad_core::room::RoomError> {
    if let Some(path) = &args.output {
        let markdown =
            squad_core::room::saved_document_offline(data_dir, args.scope.clone(), args.id)?;
        match write_private_with_prompt(path, &markdown, prompt).map_err(|error| {
            squad_core::room::RoomError::new(
                squad_protocol::ErrorCode::DATA_DIR_NOT_WRITABLE,
                format!("Could not write export: {}. {error}", path.display()),
            )
        })? {
            Some(saved) => writeln!(stdout, "{}", saved.display()),
            None => writeln!(stdout, "Export cancelled."),
        }
    } else {
        let markdown =
            squad_core::room::export_offline(data_dir, "main", args.scope.clone(), args.id)?;
        write!(stdout, "{}", squad_tui::markdown::sanitize(&markdown))
    }
    .map_err(|_| {
        squad_core::room::RoomError::new(
            squad_protocol::ErrorCode::UNAVAILABLE,
            "Could not write export output.",
        )
    })
}

pub(crate) fn write_private_with_prompt(
    path: &Path,
    markdown: &str,
    prompt: bool,
) -> std::io::Result<Option<std::path::PathBuf>> {
    write_private_choosing(path, markdown, prompt, true)
}

/// `write_private_with_prompt`, with the export-choices block on stderr only when
/// `announce` is set: `--json` and `--quiet` runs keep stderr clean.
pub(crate) fn write_private_choosing(
    path: &Path,
    markdown: &str,
    prompt: bool,
    announce: bool,
) -> std::io::Result<Option<std::path::PathBuf>> {
    use squad_store::document::{EXPORT_CHOICES, ExportChoice};
    use std::io::IsTerminal;
    let mut choice = ExportChoice::KeepBoth;
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !m.file_type().is_symlink()) {
        if announce {
            eprintln!("{}\nDestination: {}", EXPORT_CHOICES, path.display());
        }
        if prompt && std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
            eprintln!("Choose 1, 2 or 3; Enter keeps both:");
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer)?;
            choice = match answer.trim() {
                "" | "1" => ExportChoice::KeepBoth,
                "2" => ExportChoice::Replace,
                "3" => return Ok(None),
                _ => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Choose keep both (recommended), replace, or cancel.",
                    ));
                }
            };
        } else if announce {
            eprintln!(
                "Noninteractive export: keeping both (recommended). To choose replace or cancel, run this export in a terminal."
            );
        }
    }
    squad_store::document::export_markdown(path, markdown, choice).map(Some)
}

/// JSON paths must preserve the original filesystem name. json!(Path) panics
/// when serde rejects a non-Unicode path, so validate before writing an export.
pub(crate) fn json_path(path: &Path) -> Result<&str, crate::room_api::RoomError> {
    path.to_str().ok_or_else(|| crate::room_api::RoomError {
        code: squad_protocol::ErrorCode::INVALID_REFERENCE,
        message: "Could not export report. The report path is not valid UTF-8.".into(),
        retryable: false,
    })
}

#[cfg(all(test, unix))]
mod path_tests {
    #[test]
    fn private_export_preserves_original_and_secures_numbered_copy() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        std::fs::write(&path, "old longer content").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let saved = super::write_private_with_prompt(&path, "private", false)
            .unwrap()
            .unwrap();
        assert_ne!(saved, path);
        assert_eq!(std::fs::read(&path).unwrap(), b"old longer content");
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o644
        );
        assert_eq!(std::fs::read(&saved).unwrap(), b"private");
        assert_eq!(
            std::fs::metadata(&saved).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let link = root.path().join("link.md");
        symlink(&path, &link).unwrap();
        assert!(super::write_private_with_prompt(&link, "replaced", false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old longer content");
        assert_eq!(std::fs::read(&saved).unwrap(), b"private");
    }

    #[test]
    fn explicit_replace_export_tightens_permissions_and_refuses_symlinks() {
        use squad_store::document::{ExportChoice, write_export};
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        std::fs::write(&path, b"old longer content").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            write_export(&path, b"private", ExportChoice::Replace).unwrap(),
            path
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"private");
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let link = root.path().join("link.md");
        symlink(&path, &link).unwrap();
        assert!(write_export(&link, b"replacement", ExportChoice::Replace).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"private");
    }

    #[test]
    fn json_paths_return_a_clear_error_for_non_unicode_names() {
        use std::os::unix::ffi::OsStringExt;
        let path =
            std::path::PathBuf::from(std::ffi::OsString::from_vec(b"report-\xff.md".to_vec()));
        assert!(
            super::json_path(&path)
                .unwrap_err()
                .message
                .contains("path is not valid UTF-8")
        );
        assert_eq!(
            super::json_path(std::path::Path::new("résumé.md")).unwrap(),
            "résumé.md"
        );
    }
}
