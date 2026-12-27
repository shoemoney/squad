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
    pub bin: PathBuf,
    #[cfg(test)]
    source: Source,
}
pub fn check_path(bin: &Path, launch: &Path) -> Result<PathBuf, String> {
    if !bin.is_absolute() {
        return Err(
            "CLI path must be absolute; next: enter an absolute path outside the project".into(),
        );
    }
    let path = fs::canonicalize(bin)
        .map_err(|_| "CLI path cannot be resolved; next: check the path or reinstall the CLI")?;
    let m = fs::metadata(&path)
        .map_err(|_| "CLI path cannot be inspected; next: check file permissions")?;
    if !m.is_file() {
        return Err(
            "CLI path must be a regular executable file; next: select the installed CLI executable"
                .into(),
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if m.permissions().mode() & 0o111 == 0 {
            return Err(
                "CLI path is not executable; next: select an executable installed CLI".into(),
            );
        }
    }
    let launch = fs::canonicalize(launch).map_err(
        |_| "Launch directory cannot be resolved; next: run Squad from an existing directory",
    )?;
    let repo = launch
        .ancestors()
        .find(|p| {
            let git = p.join(".git");
            git.exists() && !workspace::empty_sandbox_folder(&git)
        })
        .unwrap_or(&launch);
    if path.starts_with(&launch) || path.starts_with(repo) {
        return Err(
            "CLI binaries and interpreters must be outside the launch folder and its git root; next: select a CLI installed outside the project"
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
        .filter_map(|(p, _source)| {
            check_path(&p, launch)
                .ok()
                .filter(|p| seen.insert(p.clone()))
                .map(|bin| Candidate {
                    bin,
                    #[cfg(test)]
                    source: _source,
                })
        })
        .collect()
}
/// Streaming synchronous helper; async callers use the blocking pool.
pub fn hash(path: &Path) -> Option<String> {
    let mut h = Sha256::new();
    stream_hash(path, &mut h)?;
    Some(format!("{:x}", h.finalize()))
}
fn stream_hash(path: &Path, h: &mut Sha256) -> Option<()> {
    use std::io::Read;
    #[cfg(test)]
    {
        *HASH_READS
            .lock()
            .unwrap()
            .entry(fs::canonicalize(path).unwrap_or_else(|_| path.to_owned()))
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
    }
}
type CachedHashes = BTreeMap<PathBuf, (FileStamp, String)>;
#[derive(Clone, Default)]
pub(crate) struct HashCache(std::sync::Arc<std::sync::Mutex<CachedHashes>>);
impl HashCache {
    fn hash(&self, path: &Path) -> Option<String> {
        let target = fs::canonicalize(path).ok()?;
        let before = stamp(&target)?;
        let mut cache = self.0.lock().ok()?;
        if let Some((previous, hash)) = cache.get(&target)
            && previous == &before
        {
            return Some(hash.clone());
        }
        let digest = hash(&target)?;
        if stamp(&target)? != before {
            return None;
        }
        cache.insert(target, (before, digest.clone()));
        Some(digest)
    }
}
fn runtime_digest(
    kind: CliKind,
    bin: &Path,
    files: &[PathBuf],
    cache: &HashCache,
) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let mut h = Sha256::new();
    h.update(b"squad-runtime-v2");
    for file in files {
        hash_runtime_name(&mut h, kind.runtime_root(bin), file);
        if fs::symlink_metadata(file).ok()?.file_type().is_symlink() {
            h.update(b"link");
            let link = fs::read_link(file).ok()?;
            h.update((link.as_os_str().as_encoded_bytes().len() as u64).to_le_bytes());
            h.update(link.as_os_str().as_encoded_bytes());
            if fs::metadata(file).ok()?.is_dir() {
                h.update(b"directory");
                continue;
            }
        }
        h.update(cache.hash(file)?);
    }
    Some(format!("{:x}", h.finalize()))
}
pub(crate) fn runtime_hash(kind: CliKind, bin: &Path) -> Option<String> {
    runtime_digest(kind, bin, &kind.runtime_files(bin), &HashCache::default())
}
/// Names are relative to the package root, so the digest does not depend on
/// where the package is installed.
fn hash_runtime_name(digest: &mut Sha256, root: &Path, file: &Path) {
    let name = file.strip_prefix(root).unwrap_or(file);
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
    muse_release_info: Option<PathBuf>,
}
#[derive(Clone, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    link: Option<PathBuf>,
}
fn stamp(path: &Path) -> Option<FileStamp> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() && !m.file_type().is_symlink() {
        return None;
    }
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Some(FileStamp {
        link: if m.file_type().is_symlink() {
            Some(fs::read_link(path).ok()?)
        } else {
            None
        },
        len: m.len(),
        modified: m.modified().ok()?,
        #[cfg(unix)]
        identity: (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
    })
}
impl Integrity {
    pub(crate) async fn check(kind: CliKind, pin: &Pin) -> Option<Self> {
        Self::check_cached(kind, pin, &HashCache::default()).await
    }
    pub(crate) async fn check_cached(kind: CliKind, pin: &Pin, cache: &HashCache) -> Option<Self> {
        let cache = cache.clone();
        let pin = pin.clone();
        tokio::task::spawn_blocking(move || {
            // Confirm canonicalizes executables. Only inventoried package links
            // may be followed; arbitrary executable/interpreter links are refused.
            for path in std::iter::once(&pin.bin).chain(pin.interp.iter()) {
                if !fs::symlink_metadata(path).ok()?.is_file() {
                    return None;
                }
            }
            let mut paths = kind.runtime_files(&pin.bin);
            paths.push(pin.bin.clone());
            paths.extend(pin.interp.iter().cloned());
            // Release metadata is stamped within a call; a change fails that call,
            // fail-closed. Its hash is not compared with a qualified record value.
            let muse_release_info = (kind == CliKind::Muse).then(|| {
                pin.bin
                    .parent()
                    .unwrap_or(Path::new("/"))
                    .join(".muse-release-info.json")
            });
            if let Some(path) = &muse_release_info
                && fs::symlink_metadata(path).is_ok()
            {
                if !fs::symlink_metadata(path).ok()?.is_file() {
                    return None;
                }
                paths.push(path.clone());
            }
            let before: BTreeMap<_, _> = paths
                .iter()
                .map(|p| Some((p.clone(), stamp(p)?)))
                .collect::<Option<_>>()?;
            let runtime_files = kind.runtime_files(&pin.bin);
            let runtime_hash = runtime_digest(kind, &pin.bin, &runtime_files, &cache);
            // A known but incomplete inventory must fail, never become a native pin.
            if (kind == CliKind::Muse || !runtime_files.is_empty()) && runtime_hash.is_none() {
                return None;
            }
            let mut hashes = BTreeMap::new();
            for path in before.keys() {
                if fs::symlink_metadata(path).ok()?.file_type().is_symlink()
                    && fs::metadata(path).ok()?.is_dir()
                {
                    continue;
                }
                hashes.insert(path.clone(), cache.hash(path)?);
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
                muse_release_info,
            };
            result.unchanged().then_some(result)
        })
        .await
        .ok()
        .flatten()
    }
    pub(crate) async fn unchanged_async(&self) -> bool {
        let this = self.clone();
        tokio::task::spawn_blocking(move || this.unchanged())
            .await
            .unwrap_or(false)
    }
    pub(crate) fn unchanged(&self) -> bool {
        self.kind.runtime_files(&self.bin) == self.runtime_files
            && self
                .muse_release_info
                .as_ref()
                .is_none_or(|p| fs::symlink_metadata(p).is_ok() == self.files.contains_key(p))
            && self
                .files
                .iter()
                .all(|(p, before)| stamp(p).as_ref() == Some(before))
    }
}
#[cfg(test)]
async fn pin_matches_async(kind: CliKind, pin: &Pin) -> bool {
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
        return Err("Empty shebang; next: enter an explicit interpreter path".into());
    }
    if Path::new(parts[0]).file_name().is_some_and(|n| n == "env") {
        if parts.len() != 2 || parts[1].starts_with('-') || parts[1].contains('/') {
            return Err("Use an explicit interpreter path for this shebang".into());
        }
        let mut refused = Vec::new();
        for dir in std::env::split_paths(env.get("PATH").map_or("", String::as_str)) {
            if !dir.is_absolute() {
                refused.push(format!("{}: PATH entry is not absolute", dir.display()));
                continue;
            }
            let p = dir.join(parts[1]);
            match check_path(&p, launch) {
                Ok(path) => return Ok(Some(path)),
                Err(reason) => refused.push(format!("{}: {reason}", p.display())),
            }
        }
        Err(format!(
            "Interpreter {} was not accepted. Refused candidates: {}. Next: enter its absolute path outside the project, keep OpenRouter, or exit.",
            parts[1],
            if refused.is_empty() {
                "no PATH entries".into()
            } else {
                refused.join("; ")
            }
        ))
    } else {
        if parts.len() != 1 {
            return Err("Shebang interpreter arguments are not supported; next: select a launcher without interpreter arguments".into());
        }
        check_path(Path::new(parts[0]), launch).map(Some)
    }
}
fn confirmation_error(message: String) -> String {
    if message.to_ascii_lowercase().contains("next:") {
        message
    } else {
        format!(
            "{message}. Next: check the installation and path, then confirm again (recommended); keep OpenRouter, or return to exit."
        )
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
        return Err("CLI seats are off; no probe was run; next: keep OpenRouter or unset SQUAD_SEATS_OFF before confirming".into());
    }
    let bin = check_path(bin, launch)?;
    let interp = interpreter(&bin, launch, env, replacement)?;
    let hash_bin = bin.clone();
    let hash_interp = interp.clone();
    let (sha256, interp_sha256, runtime_sha256, cache) = tokio::task::spawn_blocking(move || {
        let cache = HashCache::default();
        let files = kind.runtime_files(&hash_bin);
        let runtime = runtime_digest(kind, &hash_bin, &files, &cache);
        if (kind == CliKind::Muse || !files.is_empty()) && runtime.is_none() {
            return (None, None, None, cache);
        }
        (
            cache.hash(&hash_bin),
            hash_interp.as_deref().and_then(|p| cache.hash(p)),
            runtime,
            cache,
        )
    })
    .await
    .map_err(|_| "CLI hashing task failed; next: retry confirmation")?;
    let sha256 = sha256.ok_or("Cannot hash CLI binary or its complete package/runtime inventory; Muse requires a recognized Meta launcher and adjacent payloads. Next: repair the installation and confirm again")?;
    if interp.is_some() && interp_sha256.is_none() {
        return Err(
            "Cannot hash interpreter; next: check its permissions and confirm again".into(),
        );
    }
    let mut pin = Pin {
        runtime_sha256,
        bin,
        sha256,
        version: "pending".into(),
        interp,
        interp_sha256,
    };
    let mut ws = workspace::Workspace::create(kind, "confirm", env, settings, false, cancel)
        .await
        .map_err(|e| confirmation_error(e.message))?;
    ws.confirmation = true;
    let ws = std::sync::Arc::new(ws);
    let integrity = Integrity::check_cached(kind, &pin, &cache).await;
    let result = match integrity {
        Some(integrity) => {
            run::probe_checked(
                &pin,
                &["--version"],
                &ws,
                settings,
                cancel,
                budget,
                integrity,
            )
            .await
        }
        None => Err(workspace::Error::new(
            super::health::CliOutcome::Unconfirmed,
            "CLI pin changed; next: repair the installation and confirm again",
        )),
    };
    let clean = workspace::Workspace::finish_shared(ws);
    let out =
        workspace::combine_finish(result, clean).map_err(|e| confirmation_error(e.message))?;
    if !out.status.success() {
        return Err("CLI --version failed; nothing was pinned; next: repair the installation and confirm again".into());
    }
    pin.version = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if pin.version.is_empty() || pin.version.len() > 1024 || pin.version.contains(['\n', '\r']) {
        return Err(
            "CLI --version did not return one version line; next: select a supported CLI version"
                .into(),
        );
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

#[cfg(test)]
pub(crate) static HASH_READS: std::sync::Mutex<BTreeMap<PathBuf, usize>> =
    std::sync::Mutex::new(BTreeMap::new());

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
    fn an_empty_git_folder_above_the_launch_folder_is_not_a_git_root() {
        let t = workspace::test_dir();
        let bin = binary(&t, "#!/bin/sh\n");
        let launch = t.path().join("launch");
        fs::create_dir(&launch).unwrap();
        let git = t.path().join(".git");
        fs::create_dir(&git).unwrap();
        assert!(check_path(&bin, &launch).is_ok());
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        assert!(check_path(&bin, &launch).is_err());
    }
    #[tokio::test]
    async fn unsafe_confirmation_root_has_one_recommended_option() {
        let t = workspace::test_dir();
        let bin = binary(&t, "#!/bin/sh\necho fake-1\n");
        let launch = t.path().join("launch");
        fs::create_dir(&launch).unwrap();
        let mut env = env(&t);
        for unsafe_path in ["relative-root".to_owned(), t.path().display().to_string()] {
            if Path::new(&unsafe_path).is_absolute() {
                let root = t.path().join("squad-cli");
                fs::create_dir(&root).unwrap();
                fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
            }
            env.insert("TMPDIR".into(), unsafe_path.clone());
            env.insert("XDG_RUNTIME_DIR".into(), unsafe_path);
            let error = confirm(CliKind::Codex, &bin, &launch, &CliSettings::default(), &env)
                .await
                .unwrap_err();
            assert!(error.contains("Unsafe CLI workspace root"), "{error}");
            assert_eq!(error.matches("(recommended)").count(), 1, "{error}");
            assert_eq!(error.matches("Next:").count(), 1, "{error}");
            assert!(error.contains("OpenRouter") && error.contains("exit"));
        }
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
                fs::write(
                    path,
                    if kind == CliKind::Muse && name == launcher {
                        "https://api.meta.ai/muse-launcher.sh"
                    } else if name == ".muse-version" {
                        "1.4.28-R10562.1"
                    } else if name == "package.json" {
                        super::super::kinds::test_manifest(kind)
                    } else {
                        name
                    },
                )
                .unwrap();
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
                assert!(
                    runtime_hash(kind, &pin.bin).is_none(),
                    "{kind:?}: external links cannot be confirmed initially either"
                );
                assert!(Integrity::check(kind, &pin).await.is_none());
                fs::remove_file(&path).unwrap();
                fs::remove_file(target).unwrap();
                fs::write(&path, &before).unwrap();
            }
        }
    }
    #[tokio::test]
    async fn native_package_internal_companion_links_pin_target_writes() {
        for (kind, launcher, linked, required) in [
            (
                CliKind::Muse,
                "muse",
                "muse-bin-1.4.28-R10562.1",
                vec![".muse-version"],
            ),
            (
                CliKind::Codex,
                "bin/codex",
                "bin/codex-exec-server",
                vec![
                    "codex-package.json",
                    "bin/codex-code-mode-host",
                    "codex-resources/bwrap",
                    "codex-path/rg",
                ],
            ),
        ] {
            let t = workspace::test_dir();
            for name in std::iter::once(launcher).chain(required.into_iter()) {
                let path = t.path().join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(
                    path,
                    if kind == CliKind::Muse && name == launcher {
                        "https://api.meta.ai/muse-launcher.sh"
                    } else if name == ".muse-version" {
                        "1.4.28-R10562.1"
                    } else {
                        name
                    },
                )
                .unwrap();
            }
            let target = t.path().join("internal-payload");
            fs::write(&target, "original").unwrap();
            std::os::unix::fs::symlink(&target, t.path().join(linked)).unwrap();
            let bin = t.path().join(launcher);
            let pin = Pin {
                bin: bin.clone(),
                sha256: hash(&bin).unwrap(),
                version: "1".into(),
                runtime_sha256: runtime_hash(kind, &bin),
                interp: None,
                interp_sha256: None,
            };
            assert!(pin.runtime_sha256.is_some());
            let integrity = Integrity::check(kind, &pin).await.unwrap();
            fs::write(&target, "rewritten").unwrap();
            assert!(!integrity.unchanged_async().await, "{kind:?}");
            assert!(Integrity::check(kind, &pin).await.is_none());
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
            HASH_READS
                .lock()
                .unwrap()
                .insert(fs::canonicalize(path).unwrap(), 0);
        }
        let integrity = Integrity::check(CliKind::Codex, &pin).await.unwrap();
        for _ in 0..7 {
            assert!(integrity.unchanged());
        }
        for path in [&bin, &interp] {
            assert_eq!(
                HASH_READS.lock().unwrap()[&fs::canonicalize(path).unwrap()],
                1
            );
        }
        assert!(Integrity::check(CliKind::Codex, &pin).await.is_some());
        for path in [&bin, &interp] {
            assert_eq!(
                HASH_READS.lock().unwrap()[&fs::canonicalize(path).unwrap()],
                2
            );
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
    #[tokio::test]
    async fn qwen_internal_links_confirm_and_bind_link_and_target() {
        let t = workspace::test_dir();
        let root = t.path().join("lib/node_modules/@qwen-code/qwen-code");
        fs::create_dir_all(root.join("node_modules/.bin")).unwrap();
        fs::create_dir_all(root.join("node_modules/semver/bin")).unwrap();
        fs::write(
            root.join("package.json"),
            super::super::kinds::test_manifest(CliKind::Qwen),
        )
        .unwrap();
        let bin = root.join("cli-entry.js");
        fs::write(&bin, "#!/bin/sh\necho fake-1\n").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(root.join("cli.js"), "runtime").unwrap();
        let target = root.join("node_modules/semver/bin/semver.js");
        fs::write(&target, "semver").unwrap();
        let link = root.join("node_modules/.bin/semver");
        std::os::unix::fs::symlink("../semver/bin/semver.js", &link).unwrap();
        std::os::unix::fs::symlink("semver", root.join("node_modules/semver-alias")).unwrap();
        std::os::unix::fs::symlink("..", root.join("node_modules/semver/cycle")).unwrap();
        let launch = t.path().join("project");
        fs::create_dir(&launch).unwrap();
        let hashed = [&bin, &target];
        for path in hashed {
            HASH_READS
                .lock()
                .unwrap()
                .insert(fs::canonicalize(path).unwrap(), 0);
        }
        let pin = confirm(
            CliKind::Qwen,
            &bin,
            &launch,
            &CliSettings::default(),
            &env(&t),
        )
        .await
        .unwrap();
        for path in hashed {
            assert_eq!(
                HASH_READS.lock().unwrap()[&fs::canonicalize(path).unwrap()],
                1
            );
        }
        assert!(pin_matches_async(CliKind::Qwen, &pin).await);
        let integrity = Integrity::check(CliKind::Qwen, &pin).await.unwrap();
        fs::write(&target, "rewritten").unwrap();
        assert!(!integrity.unchanged_async().await);
        assert!(!pin_matches_async(CliKind::Qwen, &pin).await);
        fs::write(&target, "semver").unwrap();
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(
            !pin_matches_async(CliKind::Qwen, &pin).await,
            "link text is pinned too"
        );
        fs::remove_file(&link).unwrap();
        let outside = t.path().join("outside");
        fs::write(&outside, "semver").unwrap();
        std::os::unix::fs::symlink(outside, &link).unwrap();
        assert!(runtime_hash(CliKind::Qwen, &bin).is_none());
        assert!(
            confirm(
                CliKind::Qwen,
                &bin,
                &launch,
                &CliSettings::default(),
                &env(&t)
            )
            .await
            .is_err()
        );
        fs::remove_file(&link).unwrap();
        let external_dir = t.path().join("external-dependency");
        fs::create_dir(&external_dir).unwrap();
        std::os::unix::fs::symlink(external_dir, root.join("node_modules/external")).unwrap();
        assert!(
            runtime_hash(CliKind::Qwen, &bin).is_none(),
            "directory links cannot escape either"
        );
    }
    #[tokio::test]
    async fn muse_renamed_launcher_binds_runtime_and_unknown_delegate_never_runs() {
        let t = workspace::test_dir();
        let bin = t.path().join("muse-wrapper.sh");
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        fs::write(
            &bin,
            "#!/bin/sh\n# https://api.meta.ai/muse-launcher.sh\necho synthetic-1\n",
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(t.path().join(".muse-version"), "synthetic-1").unwrap();
        let payload = t.path().join("muse-bin-synthetic-1");
        fs::write(&payload, "payload").unwrap();
        let pin = confirm(
            CliKind::Muse,
            &bin,
            &launch,
            &CliSettings::default(),
            &env(&t),
        )
        .await
        .unwrap();
        assert!(pin.runtime_sha256.is_some());
        let absent = Integrity::check(CliKind::Muse, &pin).await.unwrap();
        let metadata = t.path().join(".muse-release-info.json");
        fs::write(&metadata, "{}").unwrap();
        assert!(
            !absent.unchanged(),
            "new release metadata must invalidate an in-flight check"
        );
        let present = Integrity::check(CliKind::Muse, &pin).await.unwrap();
        fs::write(&metadata, "{\"channel\":\"changed\"}").unwrap();
        assert!(
            !present.unchanged(),
            "metadata modification must invalidate integrity"
        );
        let present = Integrity::check(CliKind::Muse, &pin).await.unwrap();
        fs::remove_file(&metadata).unwrap();
        assert!(
            !present.unchanged(),
            "metadata removal must invalidate integrity"
        );
        assert!(Integrity::check(CliKind::Muse, &pin).await.is_some());
        let mut missing = pin.clone();
        missing.runtime_sha256 = None;
        assert!(Integrity::check(CliKind::Muse, &missing).await.is_none());
        fs::write(&payload, "changed external code").unwrap();
        assert!(Integrity::check(CliKind::Muse, &pin).await.is_none());
        // Even a correctly named unknown shell delegate must never be probed.
        for name in ["muse", "unknown-wrapper.sh"] {
            let delegate = t.path().join(name);
            let marker = t.path().join("spawned");
            fs::write(
                &delegate,
                format!(
                    "#!/bin/sh\necho ran > '{}'\nexec /external/muse-payload \"$@\"\n",
                    marker.display()
                ),
            )
            .unwrap();
            fs::set_permissions(&delegate, fs::Permissions::from_mode(0o700)).unwrap();
            let error = confirm(
                CliKind::Muse,
                &delegate,
                &launch,
                &CliSettings::default(),
                &env(&t),
            )
            .await
            .unwrap_err();
            assert!(error.contains("recognized Meta launcher"), "{error}");
            assert!(!marker.exists());
            let unbound = Pin {
                bin: delegate.clone(),
                sha256: hash(&delegate).unwrap(),
                runtime_sha256: None,
                ..pin.clone()
            };
            assert!(Integrity::check(CliKind::Muse, &unbound).await.is_none());
        }
    }
    #[tokio::test]
    async fn incomplete_package_cannot_confirm_or_spawn() {
        for (kind, launcher) in [
            (CliKind::Qwen, "cli-entry.js"),
            (CliKind::Gemini, "bundle/gemini.js"),
        ] {
            let t = workspace::test_dir();
            let marker = t.path().join("ran");
            let bin = t.path().join(launcher);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            fs::write(
                &bin,
                format!("#!/bin/sh\ntouch '{}'\necho fake\n", marker.display()),
            )
            .unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
            let launch = t.path().join("repo");
            fs::create_dir(&launch).unwrap();
            for manifest in [false, true] {
                if manifest {
                    fs::write(t.path().join("package.json"), "{}").unwrap();
                }
                let error = confirm(kind, &bin, &launch, &CliSettings::default(), &env(&t))
                    .await
                    .unwrap_err();
                assert!(error.contains("complete package"), "{kind:?}: {error}");
                assert!(!marker.exists());
            }
        }
    }
    #[tokio::test]
    async fn codex_native_bin_layouts_do_not_require_standalone_marker() {
        for layout in [
            "cargo/bin/codex",
            "homebrew/Cellar/codex/1/bin/codex",
            "nix/store/codex/bin/codex",
        ] {
            let t = workspace::test_dir();
            let bin = t.path().join(layout);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            fs::write(&bin, "native").unwrap();
            assert!(CliKind::Codex.runtime_files(&bin).is_empty());
            assert!(!CliKind::Codex.requires_runtime_pin(&bin));
            let pin = Pin {
                bin: bin.clone(),
                sha256: hash(&bin).unwrap(),
                version: "1".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            };
            assert!(pin_matches_async(CliKind::Codex, &pin).await);
            fs::write(
                bin.parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("codex-package.json"),
                "{}",
            )
            .unwrap();
            assert!(
                !pin_matches_async(CliKind::Codex, &pin).await,
                "incomplete standalone package"
            );
        }
    }
    #[tokio::test]
    async fn js_inventories_stay_inside_identified_package_roots() {
        for (kind, launcher) in [
            (CliKind::Qwen, "cli-entry.js"),
            (CliKind::Gemini, "bundle/gemini.js"),
            (CliKind::Kimi, "dist/main.mjs"),
        ] {
            let t = workspace::test_dir();
            let root = t.path().join("package");
            let bin = root.join(launcher);
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            if kind == CliKind::Qwen {
                fs::write(root.join("cli.js"), "runtime").unwrap();
            }
            fs::write(&bin, "launcher").unwrap();
            let outside = t.path().join("unrelated");
            fs::write(&outside, "outside").unwrap();
            for manifest in [
                None,
                Some(r#"{"name":"unrelated","bin":{"gemini":"bundle/gemini.js"}}"#),
                Some(super::super::kinds::test_manifest(kind)),
            ] {
                if let Some(text) = manifest {
                    fs::write(root.join("package.json"), text).unwrap();
                }
                let files = kind.runtime_files(&bin);
                assert!(files.iter().all(|p| p.starts_with(&root)));
                if manifest.is_some_and(|m| m == super::super::kinds::test_manifest(kind)) {
                    assert!(files.contains(&root.join("package.json")));
                    let digest = runtime_hash(kind, &bin).unwrap();
                    fs::write(&outside, format!("outside {manifest:?}")).unwrap();
                    assert_eq!(runtime_hash(kind, &bin).as_ref(), Some(&digest));
                } else {
                    assert_eq!(files, vec![bin.clone(), bin.parent().unwrap().to_owned()]);
                    assert!(runtime_hash(kind, &bin).is_none());
                }
            }
            fs::remove_file(root.join("package.json")).unwrap();
            assert!(
                std::process::Command::new("mkfifo")
                    .arg(root.join("package.json"))
                    .status()
                    .unwrap()
                    .success()
            );
            let started = std::time::Instant::now();
            assert_eq!(
                kind.runtime_files(&bin),
                vec![bin.clone(), bin.parent().unwrap().to_owned()]
            );
            assert!(started.elapsed() < Duration::from_millis(500));
            let unrelated = root.join("other.js");
            fs::write(&unrelated, "other").unwrap();
            assert_eq!(kind.runtime_files(&unrelated), vec![unrelated]);
        }
    }
    #[test]
    fn env_interpreter_skips_refused_candidates_and_uses_later_absolute_entry() {
        let t = workspace::test_dir();
        let launch = t.path().join("repo");
        fs::create_dir(&launch).unwrap();
        fs::write(launch.join("node"), "repo-local").unwrap();
        fs::set_permissions(launch.join("node"), fs::Permissions::from_mode(0o700)).unwrap();
        let safe = t.path().join("safe");
        fs::create_dir(&safe).unwrap();
        fs::copy("/bin/sh", safe.join("node")).unwrap();
        let bin = binary(&t, "#!/usr/bin/env node\n");
        let env = [(
            "PATH".into(),
            std::env::join_paths([launch.clone(), safe.clone()])
                .unwrap()
                .into_string()
                .unwrap(),
        )]
        .into();
        assert_eq!(
            interpreter(&bin, &launch, &env, None).unwrap(),
            Some(fs::canonicalize(safe.join("node")).unwrap())
        );
    }
    #[tokio::test]
    async fn shared_cache_hashes_overlapping_pins_once_per_run() {
        let t = workspace::test_dir();
        let bin = binary(&t, "native");
        let pin = Pin {
            bin: bin.clone(),
            sha256: hash(&bin).unwrap(),
            version: "1".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
        };
        let cache = HashCache::default();
        HASH_READS
            .lock()
            .unwrap()
            .insert(fs::canonicalize(&bin).unwrap(), 0);
        for _ in 0..3 {
            assert!(
                Integrity::check_cached(CliKind::Codex, &pin, &cache)
                    .await
                    .is_some()
            );
        }
        assert_eq!(
            HASH_READS.lock().unwrap()[&fs::canonicalize(&bin).unwrap()],
            1
        );
        assert!(Integrity::check(CliKind::Codex, &pin).await.is_some());
        assert_eq!(
            HASH_READS.lock().unwrap()[&fs::canonicalize(&bin).unwrap()],
            2
        );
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
        let error = interpreter(&b, t.path(), &e, None).unwrap_err();
        assert!(error.contains("Refused candidates:"));
        assert!(error.contains("outside the launch folder and its git root"));
        assert!(error.contains(&t.path().join("node").display().to_string()));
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
        assert!(e.contains("Next:") && e.contains("keep OpenRouter") && e.contains("exit"));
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
mod muse_manifest_tests {
    use super::*;
    #[tokio::test]
    async fn muse_loaded_manifest_ignores_leftovers_and_refuses_loaded_changes() {
        let t = super::super::workspace::test_dir();
        let bin = t.path().join("muse");
        fs::write(&bin, "https://api.meta.ai/muse-launcher.sh").unwrap();
        fs::write(t.path().join(".muse-version"), "1.4.28-R10562.1\n").unwrap();
        let payload = t.path().join("muse-bin-1.4.28-R10562.1");
        fs::write(&payload, "active").unwrap();
        let pin = Pin {
            bin: bin.clone(),
            sha256: hash(&bin).unwrap(),
            version: "fixture".into(),
            runtime_sha256: runtime_hash(CliKind::Muse, &bin),
            interp: None,
            interp_sha256: None,
        };
        let integrity = Integrity::check(CliKind::Muse, &pin).await.unwrap();
        fs::write(t.path().join("muse-bin-1.4.23-R8977.1"), "leftover").unwrap();
        assert_eq!(runtime_hash(CliKind::Muse, &bin), pin.runtime_sha256);
        assert!(integrity.unchanged_async().await);
        assert!(Integrity::check(CliKind::Muse, &pin).await.is_some());
        fs::write(payload, "tampered active payload").unwrap();
        assert!(!integrity.unchanged_async().await);
        assert!(Integrity::check(CliKind::Muse, &pin).await.is_none());
    }
}
