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
/// Streaming synchronous helper; async callers use the blocking pool.
pub fn hash(path: &Path) -> Option<String> {
    let mut h = Sha256::new();
    stream_hash(path, &mut h, None)?;
    Some(format!("{:x}", h.finalize()))
}
fn stream_hash(path: &Path, h: &mut Sha256, mut runtime: Option<&mut Sha256>) -> Option<()> {
    use std::io::Read;
    #[cfg(test)]
    {
        *HASH_READS
            .lock()
            .unwrap()
            .entry(path.to_owned())
            .or_default() += 1;
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let mut file = options.open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut block = [0; 64 * 1024];
    loop {
        let n = file.read(&mut block).ok()?;
        if n == 0 {
            return Some(());
        }
        h.update(&block[..n]);
        if let Some(r) = runtime.as_mut() {
            r.update(&block[..n]);
        }
    }
}
pub(crate) fn runtime_hash(kind: CliKind, bin: &Path) -> Option<String> {
    let files = kind.runtime_files(bin);
    if files.is_empty() {
        return None;
    }
    let mut h = Sha256::new();
    for file in files {
        hash_runtime_name(&mut h, bin, &file);
        h.update(fs::metadata(&file).ok()?.len().to_le_bytes());
        stream_hash(&file, &mut h, None)?;
    }
    Some(format!("{:x}", h.finalize()))
}
fn hash_runtime_name(digest: &mut Sha256, bin: &Path, file: &Path) {
    let name = file
        .strip_prefix(bin.parent().unwrap_or(Path::new("/")))
        .unwrap_or(file);
    let bytes = name.as_os_str().as_encoded_bytes();
    digest.update((bytes.len() as u64).to_le_bytes());
    digest.update(bytes);
}
/// A check hashes each unique path once, then detects replacements or writes from
/// identity/size/mtime/ctime before and after every probe. No cache crosses checks.
#[derive(Clone)]
pub(crate) struct Integrity {
    kind: CliKind,
    bin: PathBuf,
    runtime_files: Vec<PathBuf>,
    files: BTreeMap<PathBuf, FileStamp>,
}
#[derive(Clone, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}
fn stamp(path: &Path) -> Option<FileStamp> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() {
        return None;
    }
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Some(FileStamp {
        len: m.len(),
        modified: m.modified().ok()?,
        #[cfg(unix)]
        identity: (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
    })
}
impl Integrity {
    pub(crate) async fn check(kind: CliKind, pin: &Pin) -> Option<Self> {
        let pin = pin.clone();
        tokio::task::spawn_blocking(move || {
            let mut paths = kind.runtime_files(&pin.bin);
            paths.push(pin.bin.clone());
            paths.extend(pin.interp.iter().cloned());
            let before: BTreeMap<_, _> = paths
                .iter()
                .map(|p| Some((p.clone(), stamp(p)?)))
                .collect::<Option<_>>()?;
            let runtime_files = kind.runtime_files(&pin.bin);
            let mut runtime = Sha256::new();
            let mut hashes = BTreeMap::new();
            for path in &runtime_files {
                hash_runtime_name(&mut runtime, &pin.bin, path);
                runtime.update(before.get(path)?.len.to_le_bytes());
                let mut digest = Sha256::new();
                stream_hash(path, &mut digest, Some(&mut runtime))?;
                hashes.insert(path.clone(), format!("{:x}", digest.finalize()));
            }
            let runtime_hash =
                (!runtime_files.is_empty()).then(|| format!("{:x}", runtime.finalize()));
            for path in before.keys() {
                if !hashes.contains_key(path) {
                    hashes.insert(path.clone(), hash(path)?);
                }
            }
            if pin.version.is_empty()
                || hashes.get(&pin.bin) != Some(&pin.sha256)
                || (shebang(&pin.bin).is_some() && pin.interp.is_none())
            {
                return None;
            }
            match (&pin.interp, &pin.interp_sha256) {
                (Some(p), Some(h)) if p.is_absolute() && hashes.get(p) == Some(h) => {}
                (None, None) => {}
                _ => return None,
            }
            if runtime_hash != pin.runtime_sha256 {
                return None;
            }
            let result = Self {
                kind,
                bin: pin.bin.clone(),
                runtime_files,
                files: before,
            };
            result.unchanged().then_some(result)
        })
        .await
        .ok()
        .flatten()
    }
    pub(crate) fn unchanged(&self) -> bool {
        self.kind.runtime_files(&self.bin) == self.runtime_files
            && self
                .files
                .iter()
                .all(|(p, before)| stamp(p).as_ref() == Some(before))
    }
}
pub async fn pin_matches_async(kind: CliKind, pin: &Pin) -> bool {
    Integrity::check(kind, pin).await.is_some()
}
pub(crate) fn shebang(bin: &Path) -> Option<String> {
    use std::io::{BufRead, BufReader, Read};
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    if !fs::symlink_metadata(bin).ok()?.is_file() {
        return None;
    }
    let file = options.open(bin).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut line = Vec::new();
    BufReader::new(file.take(512))
        .read_until(b'\n', &mut line)
        .ok()?;
    if !line.starts_with(b"#!") {
        return None;
    }
    if line.len() == 512 && !line.ends_with(b"\n") {
        return Some("overlong shebang requires an explicit interpreter".into());
    }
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
        settings,
        env,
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
    settings: &CliSettings,
    env: &BTreeMap<String, String>,
    replacement: Option<&Path>,
    control: ProbeControl<'_>,
) -> Result<Pin, String> {
    let ProbeControl { cancel, budget } = control;
    if settings.off {
        return Err("CLI seats are off; no probe was run".into());
    }
    let bin = check_path(bin, launch)?;
    let interp = interpreter(&bin, launch, env, replacement)?;
    let hash_bin = bin.clone();
    let hash_interp = interp.clone();
    let (sha256, interp_sha256, runtime_sha256) = tokio::task::spawn_blocking(move || {
        (
            hash(&hash_bin),
            hash_interp.as_deref().and_then(hash),
            runtime_hash(kind, &hash_bin),
        )
    })
    .await
    .map_err(|_| "CLI hashing task failed")?;
    let sha256 = sha256.ok_or("Cannot hash CLI binary")?;
    if interp.is_some() && interp_sha256.is_none() {
        return Err("Cannot hash interpreter".into());
    }
    let mut pin = Pin {
        runtime_sha256,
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
            ("TMPDIR".into(), t.path().display().to_string()),
            ("PATH".into(), "/usr/bin:/bin".into()),
        ]
        .into()
    }
    #[test]
    fn shebang_fifo_and_large_unterminated_file_are_bounded() {
        use std::io::{Seek, SeekFrom, Write};
        let t = crate::cli_seats::workspace::test_dir();
        let fifo = t.path().join("fifo");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let start = std::time::Instant::now();
        assert_eq!(shebang(&fifo), None);
        assert!(start.elapsed() < Duration::from_millis(500));
        let large = t.path().join("large");
        let mut file = fs::File::create(&large).unwrap();
        file.write_all(b"#!/bin/sh ").unwrap();
        file.seek(SeekFrom::Start(64 * 1024 * 1024)).unwrap();
        file.write_all(b"x").unwrap();
        assert!(shebang(&large).unwrap().contains("overlong"));
        assert!(start.elapsed() < Duration::from_secs(1));
        let device_link = t.path().join("device");
        std::os::unix::fs::symlink("/dev/zero", &device_link).unwrap();
        assert_eq!(shebang(&device_link), None);
    }
    #[tokio::test]
    async fn every_known_runtime_inventory_rejects_payload_changes_and_links() {
        for (kind, launcher, names) in [
            (
                CliKind::Qwen,
                "cli-entry.js",
                vec![
                    "package.json",
                    "cli.js",
                    "chunks/runtime.js",
                    "node_modules/dependency/index.js",
                ],
            ),
            (
                CliKind::Gemini,
                "bundle/gemini.js",
                vec![
                    "package.json",
                    "bundle/chunk.js",
                    "node_modules/dependency/index.js",
                ],
            ),
            (
                CliKind::Kimi,
                "dist/main.mjs",
                vec![
                    "package.json",
                    "dist/addon.node",
                    "node_modules/dependency/index.js",
                ],
            ),
            (
                CliKind::Muse,
                "muse",
                vec![".muse-version", "muse-bin-1.4.28-R10562.1"],
            ),
            (
                CliKind::Codex,
                "bin/codex",
                vec![
                    "codex-package.json",
                    "bin/codex-exec-server",
                    "bin/codex-code-mode-host",
                    "codex-resources/bwrap",
                    "codex-path/rg",
                ],
            ),
        ] {
            let t = workspace::test_dir();
            let bin = t.path().join(launcher);
            for name in std::iter::once(launcher).chain(names.iter().copied()) {
                let path = t.path().join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, name).unwrap();
            }
            let pin = Pin {
                sha256: hash(&bin).unwrap(),
                runtime_sha256: runtime_hash(kind, &bin),
                bin,
                version: "1".into(),
                interp: None,
                interp_sha256: None,
            };
            assert!(pin.runtime_sha256.is_some());
            for name in names {
                let path = t.path().join(name);
                let before = fs::read(&path).unwrap();
                let integrity = Integrity::check(kind, &pin).await.unwrap();
                fs::write(&path, "changed").unwrap();
                assert!(!integrity.unchanged(), "{kind:?}: {name}");
                assert!(
                    Integrity::check(kind, &pin).await.is_none(),
                    "{kind:?}: {name}"
                );
                fs::write(&path, &before).unwrap();
                let renamed = path.with_extension("renamed");
                fs::rename(&path, &renamed).unwrap();
                assert!(Integrity::check(kind, &pin).await.is_none());
                fs::rename(&renamed, &path).unwrap();
                let outside = tempfile::tempdir().unwrap();
                let target = outside.path().join("outside-payload");
                fs::write(&target, &before).unwrap();
                fs::remove_file(&path).unwrap();
                std::os::unix::fs::symlink(&target, &path).unwrap();
                assert!(Integrity::check(kind, &pin).await.is_none());
                fs::remove_file(&path).unwrap();
                fs::remove_file(target).unwrap();
                fs::write(&path, &before).unwrap();
            }
        }
    }
    #[tokio::test]
    async fn integrity_hashes_binary_interpreter_and_runtime_once_per_check() {
        let t = crate::cli_seats::workspace::test_dir();
        let bin = t.path().join("launcher.js");
        fs::write(&bin, "#!/bin/sh\necho fake\n").unwrap();
        let interp = t.path().join("interpreter");
        fs::copy(fs::canonicalize("/bin/sh").unwrap(), &interp).unwrap();
        let pin = Pin {
            bin: bin.clone(),
            sha256: hash(&bin).unwrap(),
            version: "1".into(),
            runtime_sha256: runtime_hash(CliKind::Codex, &bin),
            interp_sha256: hash(&interp),
            interp: Some(interp.clone()),
        };
        for path in [&bin, &interp] {
            HASH_READS.lock().unwrap().insert(path.clone(), 0);
        }
        let integrity = Integrity::check(CliKind::Codex, &pin).await.unwrap();
        for _ in 0..7 {
            assert!(integrity.unchanged());
        }
        for path in [&bin, &interp] {
            assert_eq!(HASH_READS.lock().unwrap()[path], 1);
        }
        assert!(Integrity::check(CliKind::Codex, &pin).await.is_some());
        for path in [&bin, &interp] {
            assert_eq!(HASH_READS.lock().unwrap()[path], 2);
        }
    }
    #[tokio::test]
    async fn integrity_session_detects_rewrite_and_replacement() {
        let t = crate::cli_seats::workspace::test_dir();
        let bin = t.path().join("native");
        fs::write(&bin, b"native one").unwrap();
        let pin = Pin {
            bin: bin.clone(),
            sha256: hash(&bin).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        let integrity = Integrity::check(CliKind::Codex, &pin).await.unwrap();
        assert!(integrity.unchanged());
        fs::write(&bin, b"native two").unwrap();
        assert!(!integrity.unchanged());
        assert!(!pin_matches_async(CliKind::Codex, &pin).await);
        fs::remove_file(&bin).unwrap();
        fs::write(&bin, b"native one").unwrap();
        assert!(!integrity.unchanged());
    }
    #[test]
    fn listing_executes_nothing() {
        let t = crate::cli_seats::workspace::test_dir();
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let marker = t.path().join("ran");
        let b = binary(&t, &format!("#!/bin/sh\ntouch {}\n", marker.display()));
        let mut e = env(&t);
        e.insert("SQUAD_CLI_CODEX_BIN".into(), b.display().to_string());
        assert_eq!(
            candidates(CliKind::Codex, &e, &launch).first().unwrap().bin,
            fs::canonicalize(&b).unwrap()
        );
        assert!(!marker.exists());
    }
    #[test]
    fn relative_path_entries_and_repo_binaries_are_refused() {
        let t = crate::cli_seats::workspace::test_dir();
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
        let t = crate::cli_seats::workspace::test_dir();
        let b = binary(&t, "#!/bin/sh\necho fake-1\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        assert!(
            confirm_with(
                CliKind::Codex,
                &b,
                t.path(),
                &CliSettings::default(),
                &env(&t),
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
        let t = crate::cli_seats::workspace::test_dir();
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
            &CliSettings::default(),
            &e,
            None,
            ProbeControl {
                cancel: &CancellationToken::new(),
                budget: Duration::from_secs(1),
            },
        )
        .await
        .unwrap();
        assert_eq!(p.interp.as_ref(), Some(&fs::canonicalize(&node).unwrap()));
        assert!(pin_matches_async(CliKind::Codex, &p).await);
        assert_eq!(p.version, "fake-1");
        let lines = pin_lines(CliKind::Codex, &p);
        let save = t.path().join("seats.env");
        crate::config::save_seat_lines(&save, &lines).unwrap();
        let entries = crate::config::parse_env(&fs::read_to_string(&save).unwrap(), &save).unwrap();
        let values = entries.into_iter().collect();
        let (_, s) = super::super::configure::parse(&values, &[], Default::default()).unwrap();
        assert_eq!(s.pins[&CliKind::Codex], p);
        fs::write(node, "changed").unwrap();
        assert!(!pin_matches_async(CliKind::Codex, &p).await);
    }
    #[test]
    fn repo_interpreters_fail() {
        let t = crate::cli_seats::workspace::test_dir();
        let b = binary(&t, "#!/usr/bin/env node\n");
        let mut e = env(&t);
        e.insert("PATH".into(), t.path().display().to_string());
        fs::copy("/bin/sh", t.path().join("node")).unwrap();
        assert!(interpreter(&b, t.path(), &e, None).is_err());
    }
    #[tokio::test]
    async fn a_changed_file_breaks_the_pin() {
        let t = crate::cli_seats::workspace::test_dir();
        let b = binary(&t, "native");
        let p = Pin {
            bin: b.clone(),
            sha256: hash(&b).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        assert!(pin_matches_async(CliKind::Codex, &p).await);
        fs::write(b, "changed").unwrap();
        assert!(!pin_matches_async(CliKind::Codex, &p).await);
    }
    #[tokio::test]
    async fn hanging_version_times_out_and_reaps_group() {
        let t = crate::cli_seats::workspace::test_dir();
        let b = binary(&t, "#!/bin/sh\nsleep 60 &\nwait\n");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        let start = std::time::Instant::now();
        let e = confirm_with(
            CliKind::Codex,
            &b,
            &launch,
            &CliSettings::default(),
            &env(&t),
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
        let t = crate::cli_seats::workspace::test_dir();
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
            assert_eq!(
                interpreter(&b, &launch, &e, None).unwrap(),
                Some(fs::canonicalize(node).unwrap())
            );
        }
    }
    #[tokio::test]
    async fn off_settings_prevent_confirmation_and_typed_interpreter_works() {
        let t = crate::cli_seats::workspace::test_dir();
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
            &settings,
            &env(&t),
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
    #[tokio::test]
    async fn pin_fields_fail_independently_and_kind_is_explicit() {
        let t = crate::cli_seats::workspace::test_dir();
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
        assert!(pin_matches_async(CliKind::Codex, &pin).await);
        for n in 0..4 {
            let mut p = pin.clone();
            match n {
                0 => p.version.clear(),
                1 => p.runtime_sha256 = None,
                2 => p.interp_sha256 = None,
                _ => {
                    p.interp = None;
                    p.interp_sha256 = None;
                }
            }
            assert!(!pin_matches_async(CliKind::Codex, &p).await);
        }
    }
}

#[cfg(test)]
pub(crate) static HASH_READS: std::sync::Mutex<BTreeMap<PathBuf, usize>> =
    std::sync::Mutex::new(BTreeMap::new());
