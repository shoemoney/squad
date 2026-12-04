//! Persist only a validated credential; model selection is a separate decision.
use super::*;

pub(super) fn save(path: &Path, key: &str) -> Result<(), String> {
    if key.is_empty()
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(
            "The validated key cannot be saved safely. Choose session-only or use another key."
                .into(),
        );
    }
    // Recheck the destination after validation: permissions or file identity
    // may have changed while the provider check was in flight.
    setup_destination::prepare_destination(path)?;
    let old = match std::fs::read_to_string(path) {
        Ok(old) => old,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => return Err("Cannot read the existing settings to preserve them. Choose another file or session-only.".into()),
    };
    let newline = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let mut body = String::new();
    let mut replaced = false;
    for line in old.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        if setting_name(content) == "OPENROUTER_API_KEY" {
            if !replaced {
                body.push_str("OPENROUTER_API_KEY=");
                body.push_str(key);
                body.push_str(if line.ends_with('\n') { newline } else { "" });
                replaced = true;
            }
        } else if !content.trim_start().starts_with(&["sk-", "or-"].concat()) {
            body.push_str(line);
        }
    }
    if !replaced {
        if !body.is_empty() && !body.ends_with('\n') {
            body.push_str(newline);
        }
        body.push_str("OPENROUTER_API_KEY=");
        body.push_str(key);
        body.push_str(newline);
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = parent.join(format!(".squad-key-{}", uuid::Uuid::new_v4()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    // A failed exclusive open never grants ownership of the scratch path.
    let mut file = options
        .open(&temporary)
        .map_err(|_| "Cannot create a private key file. Choose another file or session-only.")?;
    let result = (|| {
        file.write_all(body.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|_| "Cannot save the validated key. Choose another file or session-only.")?;
        drop(file);
        squad_store::document::replace_synced(&temporary, path).map_err(
            |_| "Cannot atomically save the validated key. Choose another file or session-only.",
        )?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credential_save_keeps_every_model_and_setting_byte() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.conf");
        let old = "# retained\r\nOPENROUTER_API_KEY=previous\r\nSQUAD_MODEL_CLAUDE=paid/model\r\nSQUAD_JUDGE_MODEL=judge/model\r\nSQUAD_MEMBER_CLAUDE_EFFORT=high\r\nSQUAD_DAILY_MAX_USD=5\r\nCUSTOM_VALUE=untouched";
        std::fs::write(&path, old).unwrap();
        save(&path, "new-fixture-key").unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            old.replace("previous", "new-fixture-key")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
    #[test]
    fn credential_only_file_does_not_invent_a_roster() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.conf");
        save(&path, "fixture-key").unwrap();
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "OPENROUTER_API_KEY=fixture-key\n"
        );
    }
    #[test]
    fn invalid_credential_cannot_change_existing_settings() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.conf");
        std::fs::write(&path, "CUSTOM=unchanged\n").unwrap();
        assert!(save(&path, "fixture\nSQUAD_MODEL_FAKE=paid").is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "CUSTOM=unchanged\n");
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
