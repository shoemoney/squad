//! Explicit discovery and full integrity pins. Listing never executes anything.
use super::{CliKind, CliSettings, Pin, run, workspace};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;
#[derive(Clone, Debug)]
pub enum Source {
    Env,
    Path,
    UsualFolder,
}
#[derive(Clone, Debug)]
pub struct Candidate {
    pub kind: CliKind,
    pub bin: PathBuf,
    pub source: Source,
}
pub fn check_path(bin: &Path, launch: &Path) -> Result<PathBuf, String> {
    if !bin.is_absolute() {
        return Err("CLI path must be absolute".into());
    }
    let path = fs::canonicalize(bin).map_err(|_| "CLI path cannot be resolved")?;
    let m = fs::metadata(&path).map_err(|_| "CLI path cannot be inspected")?;
    if !m.is_file() {
        return Err("CLI path must be a regular executable file".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if m.permissions().mode() & 0o111 == 0 {
            return Err("CLI path is not executable".into());
        }
    }
    let launch = fs::canonicalize(launch).map_err(|_| "Launch directory cannot be resolved")?;
    let repo = launch
        .ancestors()
        .find(|p| p.join(".git").exists())
        .unwrap_or(&launch);
    if path.starts_with(&launch) || path.starts_with(repo) {
        return Err(
            "CLI binaries and interpreters must be outside the launch folder and its git root"
                .into(),
        );
    }
    Ok(path)
}
pub fn candidates(kind: CliKind, env: &BTreeMap<String, String>, launch: &Path) -> Vec<Candidate> {
    let mut inputs = Vec::new();
    if let Some(p) = env.get(&format!("SQUAD_CLI_{}_BIN", kind.env_name())) {
        inputs.push((PathBuf::from(p), Source::Env));
    }
    if let Some(path) = env.get("PATH") {
        for dir in std::env::split_paths(path).filter(|p| p.is_absolute()) {
            inputs.push((dir.join(kind.bin_name()), Source::Path));
        }
    }
    if let Some(home) = env.get("HOME") {
        for dir in [".local/bin", ".opencode/bin"] {
            inputs.push((
                PathBuf::from(home).join(dir).join(kind.bin_name()),
                Source::UsualFolder,
            ));
        }
    }
    for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        inputs.push((
            PathBuf::from(dir).join(kind.bin_name()),
            Source::UsualFolder,
        ));
    }
    let mut seen = BTreeSet::new();
    inputs
        .into_iter()
        .filter_map(|(p, source)| {
            check_path(&p, launch)
                .ok()
                .filter(|p| seen.insert(p.clone()))
                .map(|bin| Candidate { kind, bin, source })
        })
        .collect()
}
pub fn hash(path: &Path) -> Option<String> {
    fs::read(path)
        .ok()
        .map(|b| format!("{:x}", Sha256::digest(b)))
}
fn runtime_hash(kind: CliKind, bin: &Path) -> Option<String> {
    let files = kind.runtime_files(bin);
    if files.is_empty() {
        return None;
    }
    let mut h = Sha256::new();
    for f in files {
        let b = fs::read(f).ok()?;
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    }
    Some(format!("{:x}", h.finalize()))
}
pub(crate) fn shebang(bin: &Path) -> Option<String> {
    use std::io::{BufRead, BufReader};
    let mut line = Vec::new();
    let mut reader = BufReader::new(fs::File::open(bin).ok()?);
    if !reader.fill_buf().ok()?.starts_with(b"#!") {
        return None;
    }
    reader.read_until(b'\n', &mut line).ok()?;
    std::str::from_utf8(&line)
        .ok()?
        .strip_prefix("#!")
        .map(|s| s.trim().to_owned())
}
pub fn interpreter(
    bin: &Path,
    launch: &Path,
    env: &BTreeMap<String, String>,
    replacement: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    let Some(line) = shebang(bin) else {
        return Ok(None);
    };
    if let Some(p) = replacement {
        return check_path(p, launch).map(Some);
    }
    let parts: Vec<_> = line.split_whitespace().collect();
    if parts.is_empty() {
        return Err("Empty shebang".into());
    }
    if Path::new(parts[0]).file_name().is_some_and(|n| n == "env") {
        if parts.len() != 2 || parts[1].starts_with('-') || parts[1].contains('/') {
            return Err("Use an explicit interpreter path for this shebang".into());
        }
        for dir in std::env::split_paths(env.get("PATH").map_or("", String::as_str))
            .filter(|p| p.is_absolute())
        {
            let p = dir.join(parts[1]);
            if p.exists() {
                return check_path(&p, launch).map(Some);
            }
        }
        Err("Interpreter not found in absolute PATH entries; enter its absolute path".into())
    } else {
        if parts.len() != 1 {
            return Err("Shebang interpreter arguments are not supported".into());
        }
        check_path(Path::new(parts[0]), launch).map(Some)
    }
}
pub fn pin_matches(kind: CliKind, pin: &Pin) -> bool {
    if pin.version.is_empty() || hash(&pin.bin).as_deref() != Some(&pin.sha256) {
        return false;
    }
    if shebang(&pin.bin).is_some() && pin.interp.is_none() {
        return false;
    }
    match (&pin.interp, &pin.interp_sha256) {
        (Some(p), Some(h)) if p.is_absolute() && hash(p).as_ref() == Some(h) => {}
        (None, None) => {}
        _ => return false,
    }
    runtime_hash(kind, &pin.bin) == pin.runtime_sha256
}
pub struct ProbeControl<'a> {
    pub cancel: &'a CancellationToken,
    pub budget: Duration,
}
pub async fn confirm(
    kind: CliKind,
    bin: &Path,
    launch: &Path,
    settings: &CliSettings,
    env: &BTreeMap<String, String>,
) -> Result<Pin, String> {
    confirm_with(
        kind,
        bin,
        launch,
        env,
        settings,
        None,
        ProbeControl {
            cancel: &CancellationToken::new(),
            budget: Duration::from_secs(10),
        },
    )
    .await
}
pub async fn confirm_with(
    kind: CliKind,
    bin: &Path,
    launch: &Path,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    replacement: Option<&Path>,
    control: ProbeControl<'_>,
) -> Result<Pin, String> {
    let ProbeControl { cancel, budget } = control;
    if settings.off {
        return Err("CLI seats are off; no probe was run".into());
    }
    let bin = check_path(bin, launch)?;
    let interp = interpreter(&bin, launch, env, replacement)?;
    let sha256 = hash(&bin).ok_or("Cannot hash CLI binary")?;
    let interp_sha256 = match &interp {
        Some(p) => Some(hash(p).ok_or("Cannot hash interpreter")?),
        None => None,
    };
    let mut pin = Pin {
        runtime_sha256: runtime_hash(kind, &bin),
        bin,
        sha256,
        version: "pending".into(),
        interp,
        interp_sha256,
    };
    let ws = workspace::Workspace::create(kind, "confirm", env, settings, false, cancel)
        .await
        .map_err(|e| e.message)?;
    let ws = std::sync::Arc::new(ws);
    let result = run::probe(&pin, &["--version"], &ws, settings, cancel, budget).await;
    let clean = workspace::Workspace::finish_shared(ws);
    let out = workspace::combine_finish(result, clean).map_err(|e| e.message)?;
    if !out.status.success() {
        return Err("CLI --version failed; nothing was pinned".into());
    }
    pin.version = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if pin.version.is_empty() || pin.version.len() > 1024 || pin.version.contains(['\n', '\r']) {
        return Err("CLI --version did not return one version line".into());
    }
    Ok(pin)
}
pub fn pin_lines(kind: CliKind, pin: &Pin) -> Vec<(String, String)> {
    let prefix = format!("SQUAD_CLI_{}_", kind.env_name());
    let mut lines = vec![
        (
            format!("{prefix}BIN"),
            pin.bin.to_string_lossy().into_owned(),
        ),
        (format!("{prefix}SHA256"), pin.sha256.clone()),
        (format!("{prefix}VERSION"), pin.version.clone()),
    ];
    for (key, val) in [
        ("RUNTIME_SHA256", pin.runtime_sha256.clone()),
        (
            "INTERP",
            pin.interp
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
        ),
        ("INTERP_SHA256", pin.interp_sha256.clone()),
    ] {
        if let Some(v) = val {
            lines.push((format!("{prefix}{key}"), v));
        }
    }
    lines
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    fn binary(t: &tempfile::TempDir, text: &str) -> PathBuf {
        let p = t.path().join("fake-cli");
        fs::write(&p, text).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
        p
    }
    fn env(t: &tempfile::TempDir) -> BTreeMap<String, String> {
        [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("XDG_RUNTIME_DIR".into(), t.path().display().to_string()),
            ("PATH".into(), "/usr/bin:/bin".into()),
        ]
        .into()
    }
    #[test]
    fn listing_executes_nothing() {
        let t = tempfile::tempdir().unwrap();
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let marker = t.path().join("ran");
        let b = binary(&t, &format!("#!/bin/sh\ntouch {}\n", marker.display()));
        let mut e = env(&t);
        e.insert("SQUAD_CLI_CODEX_BIN".into(), b.display().to_string());
        assert_eq!(
            candidates(CliKind::Codex, &e, &launch).first().unwrap().bin,
            b
        );
        assert!(!marker.exists());
    }
    #[test]
    fn relative_path_entries_and_repo_binaries_are_refused() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/bin/sh\n");
        assert!(check_path(&b, t.path()).is_err());
        assert!(check_path(Path::new("relative"), t.path()).is_err());
        let e: BTreeMap<_, _> = [("PATH".into(), ".:relative:".into())].into();
        assert!(
            !candidates(CliKind::Codex, &e, t.path())
                .iter()
                .any(|c| matches!(c.source, Source::Path))
        );
    }
    #[tokio::test]
    async fn confirm_applies_the_path_rules() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/bin/sh\necho fake-1\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        assert!(
            confirm_with(
                CliKind::Codex,
                &b,
                t.path(),
                &env(&t),
                &CliSettings::default(),
                None,
                ProbeControl {
                    cancel: &CancellationToken::new(),
                    budget: Duration::from_secs(1)
                },
            )
            .await
            .is_err()
        );
        fs::set_permissions(&b, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(check_path(&b, &launch).is_err());
        assert!(check_path(t.path(), &launch).is_err());
    }
    #[tokio::test]
    async fn confirm_pin_roundtrip_and_interpreter_change() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/usr/bin/env node\necho fake-1\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let node = t.path().join("node");
        fs::copy("/bin/sh", &node).unwrap();
        let mut e = env(&t);
        e.insert(
            "PATH".into(),
            format!(".:{}:/usr/bin:/bin", t.path().display()),
        );
        let p = confirm_with(
            CliKind::Codex,
            &b,
            &launch,
            &e,
            &CliSettings::default(),
            None,
            ProbeControl {
                cancel: &CancellationToken::new(),
                budget: Duration::from_secs(1),
            },
        )
        .await
        .unwrap();
        assert_eq!(p.interp.as_ref(), Some(&node));
        assert!(pin_matches(CliKind::Codex, &p));
        assert_eq!(p.version, "fake-1");
        let lines = pin_lines(CliKind::Codex, &p);
        let save = t.path().join("seats.env");
        crate::config::save_seat_lines(&save, &lines).unwrap();
        let entries = crate::config::parse_env(&fs::read_to_string(&save).unwrap(), &save).unwrap();
        let values = entries.into_iter().collect();
        let (_, s) = super::super::configure::parse(&values, &[], Default::default()).unwrap();
        assert_eq!(s.pins[&CliKind::Codex], p);
        fs::write(node, "changed").unwrap();
        assert!(!pin_matches(CliKind::Codex, &p));
    }
    #[test]
    fn repo_interpreters_fail() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/usr/bin/env node\n");
        let mut e = env(&t);
        e.insert("PATH".into(), t.path().display().to_string());
        fs::copy("/bin/sh", t.path().join("node")).unwrap();
        assert!(interpreter(&b, t.path(), &e, None).is_err());
    }
    #[test]
    fn a_changed_file_breaks_the_pin() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "native");
        let p = Pin {
            bin: b.clone(),
            sha256: hash(&b).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        assert!(pin_matches(CliKind::Codex, &p));
        fs::write(b, "changed").unwrap();
        assert!(!pin_matches(CliKind::Codex, &p));
    }
    #[tokio::test]
    async fn hanging_version_times_out_and_reaps_group() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/bin/sh\nsleep 60 &\nwait\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let start = std::time::Instant::now();
        let e = confirm_with(
            CliKind::Codex,
            &b,
            &launch,
            &env(&t),
            &CliSettings::default(),
            None,
            ProbeControl {
                cancel: &CancellationToken::new(),
                budget: Duration::from_millis(70),
            },
        )
        .await
        .unwrap_err();
        assert!(e.contains("timed out"));
        assert!(start.elapsed() < Duration::from_secs(2));
        assert_eq!(fs::read_dir(t.path().join("squad-cli")).unwrap().count(), 0);
    }
    #[test]
    fn shebang_ignores_non_utf8_body_and_split_multibyte() {
        let t = tempfile::tempdir().unwrap();
        for body in [vec![0xff; 5000], {
            let mut b = vec![b'x'; 4096 - b"#!/usr/bin/env node\n".len() - 1];
            b.extend_from_slice("é".as_bytes());
            b
        }] {
            let b = binary(&t, "");
            let mut bytes = b"#!/usr/bin/env node\n".to_vec();
            bytes.extend(body);
            fs::write(&b, bytes).unwrap();
            assert_eq!(shebang(&b).as_deref(), Some("/usr/bin/env node"));
            let launch = t.path().join("repo");
            fs::create_dir_all(&launch).unwrap();
            let node = t.path().join("node");
            fs::copy("/bin/sh", &node).unwrap();
            let mut e = env(&t);
            e.insert("PATH".into(), t.path().display().to_string());
            assert_eq!(interpreter(&b, &launch, &e, None).unwrap(), Some(node));
        }
    }
    #[tokio::test]
    async fn off_settings_prevent_confirmation_and_typed_interpreter_works() {
        let t = tempfile::tempdir().unwrap();
        let b = binary(&t, "#!/usr/bin/env absent-runtime\necho fake-1\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let mut settings = CliSettings {
            off: true,
            ..Default::default()
        };
        let cancel = CancellationToken::new();
        assert!(
            confirm(CliKind::Codex, &b, &launch, &settings, &env(&t))
                .await
                .unwrap_err()
                .contains("off")
        );
        settings.off = false;
        let p = confirm_with(
            CliKind::Codex,
            &b,
            &launch,
            &env(&t),
            &settings,
            Some(Path::new("/bin/sh")),
            ProbeControl {
                cancel: &cancel,
                budget: Duration::from_secs(1),
            },
        )
        .await
        .unwrap();
        assert_eq!(p.version, "fake-1");
        assert_eq!(p.interp, Some(fs::canonicalize("/bin/sh").unwrap()));
    }
    #[test]
    fn pin_fields_fail_independently_and_kind_is_explicit() {
        let t = tempfile::tempdir().unwrap();
        let bin = t.path().join("arbitrary.js");
        fs::write(&bin, "#!/bin/sh\n").unwrap();
        let interp = fs::canonicalize("/bin/sh").unwrap();
        let pin = Pin {
            bin: bin.clone(),
            sha256: hash(&bin).unwrap(),
            version: "1".into(),
            runtime_sha256: runtime_hash(CliKind::Codex, &bin),
            interp_sha256: hash(&interp),
            interp: Some(interp),
        };
        assert!(pin_matches(CliKind::Codex, &pin));
        for n in 0..3 {
            let mut p = pin.clone();
            match n {
                0 => p.version.clear(),
                1 => p.runtime_sha256 = None,
                _ => {
                    p.interp = None;
                    p.interp_sha256 = None;
                }
            }
            assert!(!pin_matches(CliKind::Codex, &p));
        }
    }
}
