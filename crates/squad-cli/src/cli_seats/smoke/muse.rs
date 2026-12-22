//! Explicit complete proof; source login stays read only.
use super::super::{CliKind, CliSettings, detect, prove};
use std::{collections::BTreeMap, io::Write, path::Path};
use tokio_util::sync::CancellationToken;

fn io_error(e: std::io::Error) -> String {
    format!(
        "Muse smoke could not read or write a private file: {e}. Next:\n1. inspect file permissions (recommended)\n2. keep OpenRouter\n3. Exit."
    )
}
fn refuse_receipt_link(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => Err("Evidence path must be a regular file, not a link. Use a fresh private output directory.".into()),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(e)),
    }
}
fn write_receipt(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    refuse_receipt_link(path)?;
    let parent = path.parent().ok_or("Missing evidence directory")?;
    // Rename onto the chosen leaf without canonicalizing it. Even a link
    // swapped in after validation is replaced, never followed to its target.
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(io_error)?;
    temporary
        .write_all(value.to_string().as_bytes())
        .map_err(io_error)?;
    temporary.as_file().sync_all().map_err(io_error)?;
    temporary.persist(path).map_err(|e| io_error(e.error))?;
    Ok(())
}
fn copy_login(target: &Path, original: &[u8]) -> Result<(), String> {
    let parent = target.parent().ok_or("Missing private login directory")?;
    std::fs::create_dir_all(parent).map_err(io_error)?;
    super::set_mode(parent, 0o700)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(target)
        .and_then(|mut f| f.write_all(original))
        .map_err(io_error)
}
fn read_login(source: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(source)
        .map_err(io_error)?;
    let meta = file.metadata().map_err(io_error)?;
    if !meta.is_file() || meta.len() > 4 * 1024 * 1024 {
        return Err("Muse login source must be a regular file of at most 4 MiB. Next: 1. inspect the login path (recommended); 2. keep OpenRouter; 3. Exit.".into());
    }
    let mut bytes = Vec::new();
    file.take(4 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("Muse login source exceeds 4 MiB".into());
    }
    Ok(bytes)
}
fn unchanged(source: &Path, original: &[u8]) -> Result<(), String> {
    let now = read_login(source).map_err(|_| "Source Muse login is unreadable; qualification stopped. Next:\n1. inspect the source login permissions (recommended)\n2. keep OpenRouter\n3. Exit.".to_owned())?;
    if now != original {
        return Err("Source Muse login changed during smoke, possibly by another session; qualification stopped. Next:\n1. inspect the source login (recommended)\n2. keep OpenRouter\n3. Exit.".into());
    }
    Ok(())
}
fn publish(
    output: &Path,
    source: &Path,
    original: &[u8],
    receipt: &serde_json::Value,
) -> Result<(), String> {
    // Enforce every invariant before a success artifact can exist.
    unchanged(source, original)?;
    if output.join("seats.env").exists() {
        return Err("Smoke output already contains seats.env. Next:\n1. use a fresh output directory (recommended)\n2. inspect the existing file\n3. Exit.".into());
    }
    write_receipt(&output.join("smoke.json"), receipt)?;
    println!(
        "PASS: private plan login, file input, immediate tool denial, customization isolation and group cleanup. Next:\n1. inspect smoke.json (recommended)\n2. keep the configured seat\n3. Exit."
    );
    Ok(())
}

pub(super) async fn run(
    binary: &Path,
    output: &Path,
    confirm_only: bool,
    qualify: bool,
    inherited: &BTreeMap<String, String>,
) -> Result<(), String> {
    // Register synchronously before any credential read or copy. The listener
    // remains installed throughout setup, including before the first await.
    let mut interrupts = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
        .map_err(io_error)?;
    let mut terminates = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(io_error)?;
    let mut hangups =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup()).map_err(io_error)?;
    let cancel = CancellationToken::new();
    let stopped_by = std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0));
    let signal_number = stopped_by.clone();
    let stop = cancel.clone();
    let signal = tokio::spawn(async move {
        let number = tokio::select! {
            _ = interrupts.recv() => libc::SIGINT,
            _ = terminates.recv() => libc::SIGTERM,
            _ = hangups.recv() => libc::SIGHUP,
        };
        signal_number.store(number, std::sync::atomic::Ordering::SeqCst);
        stop.cancel();
    });
    let result = run_inner(binary, output, confirm_only, qualify, inherited, &cancel).await;
    signal.abort();
    if result.is_err() && cancel.is_cancelled() {
        eprintln!(
            "Cancelled by signal after private-home cleanup. Options: 1. Keep OpenRouter (recommended); 2. Inspect smoke output; 3. Exit."
        );
        std::process::exit(128 + stopped_by.load(std::sync::atomic::Ordering::SeqCst));
    }
    result.map_err(|error| {
        if error.contains("Next:") { error } else {
            format!("{error}. Next:\n1. Inspect the smoke output and file permissions (recommended)\n2. Keep OpenRouter\n3. Exit.")
        }
    })
}

async fn run_inner(
    binary: &Path,
    output: &Path,
    confirm_only: bool,
    qualify: bool,
    inherited: &BTreeMap<String, String>,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let created = !output.exists();
    std::fs::create_dir_all(output).map_err(io_error)?;
    if std::fs::symlink_metadata(output)
        .map_err(io_error)?
        .file_type()
        .is_symlink()
    {
        return Err("Evidence directory must not be a symlink. Choose a private directory outside the project.".into());
    }
    if created {
        super::set_mode(output, 0o700)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(output)
            .map_err(io_error)?
            .permissions()
            .mode()
            & 0o077
            != 0
        {
            return Err("Existing output directory must be private (0700); its permissions were preserved. Choose a fresh output directory.".into());
        }
    }
    for name in ["confirm.json", "smoke.json"] {
        refuse_receipt_link(&output.join(name))?;
    }
    // A rerun must never leave an earlier success artifact behind on failure.
    match std::fs::remove_file(output.join("smoke.json")) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(e)),
    }
    let root = super::super::workspace::runtime_root(inherited);
    super::super::workspace::private_dir(&root).map_err(|e| e.message)?;
    let outer = tempfile::tempdir_in(root).map_err(io_error)?;
    let mut env = inherited.clone();
    super::private_home(&mut env, outer.path(), output)?;
    let (source, target) = CliKind::Muse
        .login_paths(inherited, &env)
        .into_iter()
        .next()
        .ok_or("No Muse login source. Choose the configured Muse login or keep OpenRouter.")?;
    let original = read_login(&source)?;
    if cancel.is_cancelled() {
        return Err("Smoke cancelled before login copy".into());
    }
    copy_login(&target, &original)?;
    let settings = CliSettings::default();
    let result = async {
        let launch=std::env::current_dir().map_err(io_error)?;
        let pin = detect::confirm_with(CliKind::Muse, binary, &launch, &settings, &env, None,
            detect::ProbeControl { cancel, budget: std::time::Duration::from_secs(10) }).await?;
        if !confirm_only && !qualify && !prove::version_is_proven(CliKind::Muse, &pin, &settings) {
            return Err(CliKind::Muse.missing_proof().into());
        }
        let commit = option_env!("SQUAD_BUILD_COMMIT").filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or("Smoke build has no commit stamp. Next:\n1. rebuild with SQUAD_BUILD_COMMIT set to the checked-out commit (recommended)\n2. keep OpenRouter\n3. Exit.")?;
        let exe = std::env::current_exe().map_err(io_error)?;
        let squad_hash = detect::hash(&exe).ok_or("Cannot hash Squad binary. Next:\n1. rebuild Squad (recommended)\n2. keep OpenRouter\n3. Exit.")?;
        let provenance = serde_json::json!({"squad_commit":commit,"squad_binary_sha256":squad_hash,"host":std::env::var("HOSTNAME").unwrap_or_else(|_| "unknown".into()),"muse_binary_path":pin.bin,"muse_version":pin.version,"muse_binary_sha256":pin.sha256,"muse_runtime_sha256":pin.runtime_sha256,"muse_interpreter":pin.interp,"muse_interpreter_sha256":pin.interp_sha256,"qualification_run":qualify});
        println!("{} Complete Muse smoke spends about four plan turns. It copies login metadata into private homes and may write it back to the disposable source. It checks tool denial, customization isolation and cancellation cleanup. This smoke records the full binding without saving PROVEN or seats.env.", prove::MUSE_CONSENT);
        if qualify { println!("QUALIFICATION RUN: this Muse pin needs no shipped record here. Its receipt is evidence for a record; it admits nothing."); }
        write_receipt(&output.join("confirm.json"), &provenance)?;
        if confirm_only { return Ok(None); }
        let counter=super::super::calls::CallCounter::open(&output.join("data"));
        let before=counter.today(cancel).await.map_err(|e| e.to_string())?;
        let proof = if qualify {
                prove::qualify(&pin, &env, &settings, cancel).await
            } else {
                prove::complete(CliKind::Muse, &pin, &env, &settings, cancel).await
            }.map_err(|e| e.message)?;
        let model_spawns=counter.today(cancel).await.map_err(|e| e.to_string())?.checked_sub(before).ok_or("Smoke call counter moved backwards")?;
        if model_spawns != 4 { return Err("Muse smoke did not count exactly four model calls. Next:\n1. inspect the isolated counter (recommended)\n2. keep OpenRouter\n3. Exit.".into()); }
        let login_after=super::super::health::check_with(CliKind::Muse, &pin, &env, &settings, cancel).await;
        if login_after.outcome.is_some() || login_after.auth != super::super::health::Auth::Plan {
            return Err("Disposable Muse login failed its post-write-back plan check. Next:\n1. inspect the login copy receipt (recommended)\n2. keep OpenRouter\n3. Exit.".into());
        }
        let after = std::fs::read(&target).map_err(io_error)?;
        use sha2::{Digest, Sha256};
        let hash = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
        let receipt = serde_json::json!({"qualified_on":chrono::Utc::now().date_naive().to_string(),"provenance":provenance,"qualification_run":qualify,"checks":proof.checks,"model_spawns":model_spawns,"binding":proof.binding(),"invoker_login_untouched":hash(&read_login(&source)?) == hash(&original),"invoker_login_before_sha256":hash(&original),"invoker_login_after_sha256":hash(&read_login(&source)?),"post_writeback_plan_login_valid":true,"disposable_source_before_sha256":hash(&original),"disposable_source_after_sha256":hash(&after),"login_writeback_observed":after != original,"saved_seats_file_exists":output.join("seats.env").exists()});
        Ok(Some(receipt))
    }.await;
    match result {
        Ok(Some(_)) if cancel.is_cancelled() => {
            Err("Smoke cancelled before publishing receipt".into())
        }
        Ok(Some(receipt)) => publish(output, &source, &original, &receipt),
        Ok(None) => unchanged(&source, &original),
        Err(error) => {
            unchanged(&source, &original)?;
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn special_login_sources_are_refused_without_waiting_for_a_writer() {
        let t = tempfile::tempdir().unwrap();
        let fifo = t.path().join("login.fifo");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let start = std::time::Instant::now();
        assert!(read_login(&fifo).unwrap_err().contains("regular file"));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        assert!(unchanged(&fifo, b"synthetic").is_err());
        let file = t.path().join("login.json");
        std::fs::write(&file, b"synthetic").unwrap();
        let link = t.path().join("link.json");
        std::os::unix::fs::symlink(file, &link).unwrap();
        assert!(read_login(&link).is_err());
    }
    #[tokio::test]
    async fn early_interrupt_before_copy_keeps_credentials_out_of_private_home() {
        let t = tempfile::tempdir().unwrap();
        let source = t.path().join("auth.json");
        std::fs::write(&source, b"synthetic-login").unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("MUSE_AUTH_PATH".into(), source.display().to_string()),
            (
                "TMPDIR".into(),
                t.path().join("runtime").display().to_string(),
            ),
            (
                "XDG_RUNTIME_DIR".into(),
                t.path().join("runtime").display().to_string(),
            ),
        ]);
        let cancel = CancellationToken::new();
        cancel.cancel();
        let error = run_inner(
            Path::new("/missing"),
            &t.path().join("out"),
            true,
            false,
            &env,
            &cancel,
        )
        .await
        .unwrap_err();
        assert!(error.contains("cancelled before login copy"));
        assert_eq!(std::fs::read(&source).unwrap(), b"synthetic-login");
        assert_eq!(
            std::fs::read_dir(t.path().join("runtime/squad-cli"))
                .unwrap()
                .count(),
            0
        );
    }
    #[tokio::test]
    async fn existing_output_permissions_are_preserved() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let out = t.path().join("output");
        std::fs::create_dir(&out).unwrap();
        std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755)).unwrap();
        let error = run_inner(
            Path::new("/missing"),
            &out,
            true,
            false,
            &BTreeMap::new(),
            &CancellationToken::new(),
        )
        .await
        .unwrap_err();
        assert!(error.contains("permissions were preserved"));
        assert_eq!(
            std::fs::metadata(out).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    #[test]
    fn muse_smoke_uses_custom_login_source_and_refuses_receipt_links() {
        let t = tempfile::tempdir().unwrap();
        let actual = t.path().join("custom-auth.json");
        std::fs::write(&actual, b"synthetic-login").unwrap();
        let real = BTreeMap::from([
            (
                "HOME".into(),
                t.path().join("source-home").display().to_string(),
            ),
            ("MUSE_AUTH_PATH".into(), actual.display().to_string()),
        ]);
        let private = tempfile::tempdir().unwrap();
        let mut env = real.clone();
        super::super::private_home(&mut env, private.path(), t.path()).unwrap();
        let (source, target) = CliKind::Muse.login_paths(&real, &env).remove(0);
        assert_eq!(source, actual);
        assert_ne!(target, actual);
        assert!(!env.contains_key("MUSE_AUTH_PATH"));
        copy_login(&target, &std::fs::read(&source).unwrap()).unwrap();
        assert_eq!(std::fs::read(&actual).unwrap(), b"synthetic-login");
        let victim = t.path().join("untouched");
        std::fs::write(&victim, b"unchanged").unwrap();
        let receipt = t.path().join("confirm.json");
        std::os::unix::fs::symlink(&victim, &receipt).unwrap();
        assert!(write_receipt(&receipt, &serde_json::json!({"confirmed":true})).is_err());
        assert_eq!(std::fs::read(&victim).unwrap(), b"unchanged");
        std::fs::remove_file(&receipt).unwrap();
        write_receipt(&receipt, &serde_json::json!({"confirmed":true})).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&receipt).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    #[test]
    fn muse_smoke_publishes_only_after_source_checks_and_private_copy() {
        let t = tempfile::tempdir().unwrap();
        let source = t.path().join("source");
        let target = t.path().join("private/auth.json");
        std::fs::write(&source, b"synthetic-login").unwrap();
        copy_login(&target, b"synthetic-login").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                std::fs::metadata(target.parent().unwrap())
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
        }
        assert!(copy_login(&target, b"overwrite").is_err());
        let receipt = serde_json::json!({"checks":["all passed"]});
        assert!(publish(t.path(), &source, b"wrong", &receipt).is_err());
        assert!(!t.path().join("smoke.json").exists());
        std::fs::remove_file(&source).unwrap();
        assert!(
            publish(t.path(), &source, b"synthetic-login", &receipt)
                .unwrap_err()
                .contains("unreadable")
        );
        assert!(!t.path().join("smoke.json").exists());
        std::fs::write(&source, b"synthetic-login").unwrap();
        publish(t.path(), &source, b"synthetic-login", &receipt).unwrap();
        assert_eq!(
            std::fs::read_to_string(t.path().join("smoke.json")).unwrap(),
            receipt.to_string()
        );
    }
    #[tokio::test]
    async fn muse_smoke_missing_login_and_failed_probe_never_publish_pass() {
        let t = tempfile::tempdir().unwrap();
        let out = t.path().join("output");
        let mut env = BTreeMap::from([
            ("SQUAD_CLI_SMOKE".into(), "muse".into()),
            ("HOME".into(), t.path().display().to_string()),
        ]);
        assert!(
            super::super::run(Path::new("/missing/muse"), &out, false, false, &env)
                .await
                .unwrap_err()
                .contains("Next:")
        );
        copy_login(&t.path().join(".config/muse/auth.json"), b"synthetic-login").unwrap();
        env.insert("PATH".into(), "/usr/bin:/bin".into());
        assert!(
            super::super::run(Path::new("/missing/muse"), &out, false, false, &env)
                .await
                .is_err()
        );
        assert!(!out.join("smoke.json").exists());
    }
}
