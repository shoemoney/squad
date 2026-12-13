//! Private scratch homes. Real credential copying is barred until kind admission.
use super::{CliKind, CliSettings, health::CliOutcome, lock::Guard};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
#[derive(Debug)]
pub struct Error {
    pub outcome: CliOutcome,
    pub message: String,
}
impl Error {
    pub fn new(outcome: CliOutcome, message: impl Into<String>) -> Self {
        Self {
            outcome,
            message: message.into(),
        }
    }
    pub fn io(_: std::io::Error) -> Self {
        Self::new(
            CliOutcome::Failed(-1),
            "Squad could not create a private workspace. Nothing was sent.",
        )
    }
}
pub(crate) fn combine_finish<T>(
    probe: Result<T, Error>,
    finish: Result<(), Error>,
) -> Result<T, Error> {
    match (probe, finish) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(e), Ok(())) => Err(e),
        (Ok(_), Err(e)) => Err(e),
        (Err(probe), Err(mut finish)) => {
            finish.message = format!("{}; cleanup: {}", probe.message, finish.message);
            Err(finish)
        }
    }
}
fn login_error() -> Error {
    Error::new(
        CliOutcome::Unconfirmed,
        "CLI login copy could not be read, refreshed or removed; sign in again",
    )
}
fn unsafe_root(p: &Path) -> Error {
    Error::new(
        CliOutcome::UnsafeRoot,
        format!(
            "Unsafe CLI workspace root: {}. Inspect and repair this path (recommended), use OpenRouter, or Back to exit.",
            p.display()
        ),
    )
}
// Resolve existing ancestors before appending a new suffix (e.g. macOS /var -> /private/var).
fn resolved_path(path: &Path) -> Result<PathBuf, Error> {
    if !path.is_absolute() {
        return Err(unsafe_root(path));
    }
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                let base = fs::canonicalize(ancestor).map_err(|_| unsafe_root(ancestor))?;
                return Ok(base.join(path.strip_prefix(ancestor).map_err(|_| unsafe_root(path))?));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(unsafe_root(ancestor)),
        }
    }
    Err(unsafe_root(path))
}
pub fn check_ancestors(root: &Path, real_home: &Path) -> Result<(), Error> {
    if !root.is_absolute() {
        return Err(unsafe_root(root));
    }
    let home = resolved_path(real_home)?;
    if root.starts_with(&home) {
        return Err(unsafe_root(root));
    }
    const MARKERS: [&str; 20] = [
        ".env",
        ".git",
        ".mcp.json",
        ".agents",
        ".claude",
        ".codex",
        ".cursor",
        ".gemini",
        ".grok",
        ".kimi",
        ".kimi-code",
        ".muse",
        ".qwen",
        "agents.md",
        "claude.md",
        "gemini.md",
        "qwen.md",
        ".opencode",
        ".cursorrules",
        ".clinerules",
    ];
    for ancestor in root.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(m) => {
                if m.file_type().is_symlink() || !m.is_dir() {
                    return Err(unsafe_root(ancestor));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err(unsafe_root(ancestor)),
        }
        for e in fs::read_dir(ancestor).map_err(|_| unsafe_root(ancestor))? {
            let e = e.map_err(|_| unsafe_root(ancestor))?;
            if MARKERS.contains(
                &e.file_name()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .as_str(),
            ) {
                return Err(unsafe_root(&e.path()));
            }
        }
    }
    Ok(())
}
pub fn check_system(paths: &[PathBuf]) -> Result<(), Error> {
    for path in paths {
        match fs::symlink_metadata(path) {
            Ok(_) => return Err(unsafe_root(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(unsafe_root(path)),
        }
    }
    Ok(())
}
fn private_dir(p: &Path) -> Result<(), Error> {
    if !p.exists() {
        let mut b = fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(p).map_err(Error::io)?;
    }
    check_private(p)
}
pub fn check_private(p: &Path) -> Result<(), Error> {
    let m = fs::symlink_metadata(p).map_err(|_| unsafe_root(p))?;
    if !m.is_dir() || m.file_type().is_symlink() {
        return Err(unsafe_root(p));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        if m.uid() != rustix::process::getuid().as_raw() || m.permissions().mode() & 0o777 != 0o700
        {
            return Err(Error::new(
                CliOutcome::UnsafeRoot,
                format!(
                    "Unsafe CLI workspace root: {}: owner must be uid {} and permissions must be 0700 (found uid {}, mode {:o}). Repair ownership/permissions (recommended), use OpenRouter, or Back to exit.",
                    p.display(),
                    rustix::process::getuid().as_raw(),
                    m.uid(),
                    m.permissions().mode() & 0o777
                ),
            ));
        }
    }
    Ok(())
}
fn write(p: &Path, text: &str) -> Result<(), Error> {
    if let Some(parent) = p.parent() {
        private_dir(parent)?;
    }
    crate::config::write_private(p, text).map_err(Error::io)
}
pub struct Workspace {
    temp: Option<tempfile::TempDir>,
    pub dir: PathBuf,
    pub prompt: PathBuf,
    pub home: PathBuf,
    pub kind: CliKind,
    root: PathBuf,
    system_paths: Vec<PathBuf>,
    real_home: PathBuf,
    credentials: Vec<Credential>,
    guard: Option<Guard>,
    keep: bool,
}
struct Credential {
    real: PathBuf,
    private: PathBuf,
    before: Vec<u8>,
}
impl Workspace {
    pub async fn create(
        kind: CliKind,
        seat: &str,
        env: &BTreeMap<String, String>,
        settings: &CliSettings,
        login: bool,
        cancel: &CancellationToken,
    ) -> Result<Self, Error> {
        if settings.off {
            return Err(Error::new(CliOutcome::NotAdmitted, "CLI seats are off"));
        }
        if login && !kind.admitted() {
            return Err(Error::new(CliOutcome::NotAdmitted, kind.missing_proof()));
        }
        let home = env
            .get("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| unsafe_root(Path::new("HOME")))?;
        #[cfg(unix)]
        let uid = rustix::process::getuid().as_raw();
        #[cfg(not(unix))]
        let uid = 0;
        let root = if cfg!(target_os = "macos") {
            env.get("TMPDIR")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("squad-cli")
        } else {
            env.get("XDG_RUNTIME_DIR")
                .map(|p| PathBuf::from(p).join("squad-cli"))
                .unwrap_or_else(|| PathBuf::from(format!("/tmp/squad-cli-{uid}")))
        };
        let mut ws = Self::scratch(kind, seat, &root, &home, settings.keep_workspace)?;
        for key in kind.system_path_env() {
            if let Some(path) = env.get(*key) {
                ws.system_paths.push(PathBuf::from(path));
            }
        }
        check_system(&ws.system_paths)?;
        if cancel.is_cancelled() {
            return Err(Error::new(CliOutcome::Cancelled, "CLI probe cancelled"));
        }
        if login {
            ws.copy_login(
                env,
                &crate::config::data_dir(env)
                    .ok_or_else(|| unsafe_root(Path::new("data directory")))?,
                cancel,
            )
            .await?;
        }
        Ok(ws)
    }
    pub fn scratch(
        kind: CliKind,
        seat: &str,
        root: &Path,
        real_home: &Path,
        keep: bool,
    ) -> Result<Self, Error> {
        if fs::symlink_metadata(root).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(unsafe_root(root));
        }
        let resolved = resolved_path(root)?;
        let root = resolved.as_path();
        check_ancestors(root, real_home)?;
        check_system(
            &kind
                .system_config_paths()
                .iter()
                .map(PathBuf::from)
                .collect::<Vec<_>>(),
        )?;
        private_dir(root)?;
        let safe: String = seat
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .take(24)
            .collect();
        let temp = tempfile::Builder::new()
            .prefix(&format!("cli-{safe}-"))
            .tempdir_in(root)
            .map_err(Error::io)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700))
                .map_err(Error::io)?;
        }
        let dir = temp.path().to_owned();
        let home = dir.join("home");
        private_dir(&home)?;
        let ws = Self {
            temp: Some(temp),
            prompt: dir.join("prompt.md"),
            dir,
            home,
            kind,
            root: root.into(),
            system_paths: kind
                .system_config_paths()
                .iter()
                .map(PathBuf::from)
                .collect(),
            real_home: real_home.into(),
            credentials: Vec::new(),
            guard: None,
            keep,
        };
        for p in ["tmp", "config", "data", "cache", "state"] {
            private_dir(&ws.dir.join(p))?;
        }
        ws.owned_profiles()?;
        Ok(ws)
    }
    #[cfg(test)]
    pub(crate) async fn synthetic(
        kind: CliKind,
        env: &BTreeMap<String, String>,
        cancel: &CancellationToken,
    ) -> Result<Self, Error> {
        let root = PathBuf::from(
            env.get("XDG_RUNTIME_DIR")
                .ok_or_else(|| unsafe_root(Path::new("synthetic root")))?,
        )
        .join("squad-cli");
        let home = PathBuf::from(
            env.get("HOME")
                .ok_or_else(|| unsafe_root(Path::new("synthetic home")))?,
        );
        let mut ws = Self::scratch(kind, "synthetic", &root, &home, false)?;
        ws.copy_login(
            env,
            &crate::config::data_dir(env)
                .ok_or_else(|| unsafe_root(Path::new("synthetic data")))?,
            cancel,
        )
        .await?;
        Ok(ws)
    }
    pub fn recheck(&self) -> Result<(), Error> {
        check_ancestors(&self.root, &self.real_home)?;
        check_private(&self.root)?;
        check_private(&self.dir)?;
        check_system(&self.system_paths)?;
        Ok(())
    }
    async fn copy_login(
        &mut self,
        env: &BTreeMap<String, String>,
        data: &Path,
        cancel: &CancellationToken,
    ) -> Result<(), Error> {
        use sha2::{Digest, Sha256};
        let paths = self.kind.login_paths(env, &child_env(self, None));
        if paths.is_empty() {
            return Err(Error::new(CliOutcome::LoggedOut, self.kind.login_command()));
        }
        // Resolve once, under a per-login-path guard before reading bytes.
        let first = paths
            .iter()
            .map(|(real, _)| real)
            .find(|p| p.exists())
            .ok_or_else(|| Error::new(CliOutcome::LoggedOut, self.kind.login_command()))?;
        let canonical = fs::canonicalize(first)
            .map_err(|_| Error::new(CliOutcome::LoggedOut, self.kind.login_command()))?;
        let hash = format!(
            "{:x}",
            Sha256::digest(canonical.as_os_str().as_encoded_bytes())
        );
        let locks = data.join("locks");
        private_dir(&locks)?;
        self.guard = Some(
            Guard::acquire(
                &locks.join(format!("cli-{}-{}.lock", self.kind.bin_name(), &hash[..16])),
                cancel,
            )
            .await
            .map_err(|e| match e {
                super::lock::LockError::Cancelled => Error::new(
                    CliOutcome::Cancelled,
                    "Waiting for another Squad using the CLI was cancelled; nothing was sent",
                ),
                _ => Error::io(std::io::Error::other("credential lock")),
            })?,
        );
        for (real, private) in paths {
            let m = match fs::symlink_metadata(&real) {
                Ok(m) => m,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return Err(login_error()),
            };
            if m.file_type().is_symlink() || !m.is_file() {
                return Err(Error::new(
                    CliOutcome::Unconfirmed,
                    "Credential file changed; sign in again",
                ));
            }
            let before = fs::read(&real).map_err(|_| login_error())?;
            if let Some(p) = private.parent() {
                private_dir(p)?;
            }
            write_bytes(&private, &before).map_err(|_| login_error())?;
            self.credentials.push(Credential {
                real,
                private,
                before,
            });
        }
        if self.credentials.is_empty() {
            return Err(Error::new(CliOutcome::LoggedOut, self.kind.login_command()));
        }
        Ok(())
    }
    pub fn finish_shared(ws: std::sync::Arc<Self>) -> Result<(), Error> {
        match std::sync::Arc::try_unwrap(ws) {
            Ok(mut ws) => ws.finish(),
            Err(_) => Err(Error::new(
                CliOutcome::Failed(-1),
                "CLI workspace is still in use",
            )),
        }
    }
    pub fn finish(&mut self) -> Result<(), Error> {
        let mut result = Ok(());
        let mut scrub_failed = false;
        for c in &self.credentials {
            let after = fs::read(&c.private).map_err(|_| login_error());
            match after {
                Ok(after) if after != c.before => {
                    if fs::read(&c.real).ok().as_deref() != Some(c.before.as_slice()) {
                        result = Err(Error::new(
                            CliOutcome::Unconfirmed,
                            "CLI login changed elsewhere; sign in again",
                        ));
                    } else if write_bytes(&c.real, &after).is_err() {
                        result = Err(login_error());
                    }
                }
                Err(e) => result = Err(e),
                _ => {}
            }
            if fs::remove_file(&c.private).is_err() && c.private.exists() {
                scrub_failed = true;
                result = Err(login_error());
                // Restore directory access solely to destroy the private copy.
                #[cfg(unix)]
                if let Some(parent) = c.private.parent() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
                }
            }
        }
        self.credentials.clear();
        if let Some(t) = self.temp.take() {
            if self.keep && !scrub_failed {
                let _ = t.keep();
            } else {
                if t.close().is_err() {
                    result = Err(login_error());
                }
            }
        }
        self.guard.take();
        result
    }
    fn owned_profiles(&self) -> Result<(), Error> {
        use serde_json::json;
        match self.kind {
            CliKind::Codex=>write(&self.home.join(".codex/config.toml"),"check_for_update_on_startup=false\nforced_login_method=\"chatgpt\"\n")?,
            CliKind::Claude=>write(&self.home.join(".claude/settings.json"),r#"{"forceLoginMethod":"claudeai"}"#)?,
            CliKind::Gemini=>write(&self.home.join(".gemini/settings.json"),&json!({"general":{"enableAutoUpdate":false,"enableAutoUpdateNotification":false},"advanced":{"ignoreLocalEnv":true,"autoConfigureMemory":false},"security":{"auth":{"selectedType":"oauth-personal","enforcedType":"oauth-personal"}},"billing":{"overageStrategy":"never"},"tools":{"core":[],"useRipgrep":false},"hooksConfig":{"enabled":false},"skills":{"enabled":false},"experimental":{"enableAgents":false,"autoMemory":false},"ide":{"enabled":false},"privacy":{"usageStatisticsEnabled":false},"telemetry":{"enabled":false},"context":{"includeDirectoryTree":false,"includeDirectories":[],"memoryBoundaryMarkers":[],"loadMemoryFromIncludeDirectories":false}}).to_string())?,
            CliKind::Qwen=>write(&self.home.join(".qwen/settings.json"),r#"{"general":{"enableAutoUpdate":false}}"#)?,
            CliKind::Grok=>write(&self.home.join(".grok/config.toml"),"[cli]\nauto_update=false\nplugin_auto_update=false\nuse_leader=false\n[features]\nmanaged_config=false\nremote_fetch=false\n[session]\nload_envrc=false\n")?,
            CliKind::Muse=>write(&self.dir.join("config/muse/settings.json"),"{}")?,
            CliKind::Kimi=>{write(&self.home.join(".kimi-code/config.toml"),"telemetry=false\n")?;write(&self.dir.join("agent.yaml"),"---\nname: squad-plan\ndescription: Tool-less Squad planner\ntools: []\nsubagents: []\n---\nPlan using only the supplied evidence. Never use tools.\n")?;private_dir(&self.dir.join("empty"))?;},
            CliKind::Opencode=>{},
        }
        if matches!(self.kind, CliKind::Gemini | CliKind::Qwen) {
            write(&self.home.join("system-settings.json"), "{}")?;
            write(&self.home.join("system-defaults.json"), "{}")?;
        }
        Ok(())
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

fn write_bytes(p: &Path, bytes: &[u8]) -> Result<(), Error> {
    use std::io::Write;
    let dir = p
        .parent()
        .ok_or_else(|| Error::io(std::io::Error::other("parent")))?;
    let mut f = tempfile::NamedTempFile::new_in(dir).map_err(Error::io)?;
    f.write_all(bytes).map_err(Error::io)?;
    f.as_file().sync_all().map_err(Error::io)?;
    f.persist(p).map_err(|e| Error::io(e.error))?;
    Ok(())
}
pub fn child_env(ws: &Workspace, pin: Option<&super::Pin>) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    for (k, p) in [
        ("HOME", ws.home.clone()),
        ("XDG_CONFIG_HOME", ws.dir.join("config")),
        ("XDG_DATA_HOME", ws.dir.join("data")),
        ("XDG_CACHE_HOME", ws.dir.join("cache")),
        ("XDG_STATE_HOME", ws.dir.join("state")),
        ("TMPDIR", ws.dir.join("tmp")),
        ("CODEX_HOME", ws.home.join(".codex")),
        ("GEMINI_CLI_HOME", ws.home.clone()),
        ("CLAUDE_CONFIG_DIR", ws.home.join(".claude")),
        ("QWEN_HOME", ws.home.join(".qwen")),
        ("GROK_HOME", ws.home.join(".grok")),
        ("KIMI_CODE_HOME", ws.home.join(".kimi-code")),
    ] {
        env.insert(k.into(), p.to_string_lossy().into_owned());
    }
    let mut path = String::from("/usr/bin:/bin");
    if let Some(dir) = pin.and_then(|p| p.interp.as_ref()).and_then(|p| p.parent()) {
        path = format!("{}:/usr/bin:/bin", dir.display());
    }
    env.extend([
        ("PATH".into(), path),
        ("LANG".into(), "C.UTF-8".into()),
        ("NO_COLOR".into(), "1".into()),
        ("TERM".into(), "dumb".into()),
    ]);
    env.extend(ws.kind.update_off_env());
    if matches!(ws.kind, CliKind::Gemini | CliKind::Qwen) {
        let prefix = if ws.kind == CliKind::Gemini {
            "GEMINI_CLI"
        } else {
            "QWEN_CODE"
        };
        for (key, file) in [
            ("SYSTEM_SETTINGS_PATH", "system-settings.json"),
            ("SYSTEM_DEFAULTS_PATH", "system-defaults.json"),
        ] {
            env.insert(
                format!("{prefix}_{key}"),
                ws.home.join(file).to_string_lossy().into_owned(),
            );
        }
    }
    env
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    fn fixture(kind: CliKind) -> (tempfile::TempDir, Workspace) {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("root");
        let home = t.path().join("fake-home");
        fs::create_dir(&home).unwrap();
        let w = Workspace::scratch(kind, "test", &root, &home, false).unwrap();
        (t, w)
    }
    #[test]
    fn root_and_every_ancestor_marker_refuse() {
        let t = tempfile::tempdir().unwrap();
        let home = t.path().join("home");
        for name in [
            ".env",
            ".git",
            ".mcp.json",
            ".agents",
            ".claude",
            ".codex",
            ".cursor",
            ".gemini",
            ".grok",
            ".kimi",
            ".kimi-code",
            ".muse",
            ".qwen",
            "AGENTS.md",
            "agents.md",
            "CLAUDE.md",
            "GEMINI.md",
            "QWEN.md",
        ] {
            let marker = t.path().join(name);
            fs::write(&marker, "").unwrap();
            let e = check_ancestors(&t.path().join("deep/root"), &home).unwrap_err();
            assert_eq!(e.outcome, CliOutcome::UnsafeRoot);
            assert!(e.message.contains(name));
            fs::remove_file(marker).unwrap();
        }
        assert!(check_ancestors(&home.join("root"), &home).is_err());
        let (_t, w) = fixture(CliKind::Codex);
        fs::set_permissions(&w.root, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(w.recheck().unwrap_err().outcome, CliOutcome::UnsafeRoot);
    }
    #[test]
    fn system_paths_refuse_and_relocated_layers_are_owned() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("managed");
        fs::write(&p, "").unwrap();
        assert_eq!(
            check_system(std::slice::from_ref(&p)).unwrap_err().outcome,
            CliOutcome::UnsafeRoot
        );
        fs::remove_file(p).unwrap();
        for kind in [CliKind::Gemini, CliKind::Qwen] {
            let (_t, w) = fixture(kind);
            let e = child_env(&w, None);
            let prefix = if kind == CliKind::Gemini {
                "GEMINI_CLI"
            } else {
                "QWEN_CODE"
            };
            for key in ["SYSTEM_SETTINGS_PATH", "SYSTEM_DEFAULTS_PATH"] {
                let p = PathBuf::from(&e[&format!("{prefix}_{key}")]);
                assert!(p.starts_with(&w.home));
                assert_eq!(fs::read_to_string(p).unwrap(), "{}");
            }
        }
    }
    #[test]
    fn owned_profiles_match_the_matrix() {
        for kind in CliKind::ALL {
            let (_t, w) = fixture(kind);
            assert_eq!(
                fs::metadata(&w.home).unwrap().permissions().mode() & 0o777,
                0o700
            );
            let e = child_env(&w, None);
            match kind {
                CliKind::Codex => {
                    let text = fs::read_to_string(w.home.join(".codex/config.toml")).unwrap();
                    assert!(text.contains("forced_login_method=\"chatgpt\""));
                    assert!(text.contains("check_for_update_on_startup=false"));
                }
                CliKind::Claude => assert!(
                    fs::read_to_string(w.home.join(".claude/settings.json"))
                        .unwrap()
                        .contains("claudeai")
                ),
                CliKind::Gemini => {
                    let v: serde_json::Value = serde_json::from_str(
                        &fs::read_to_string(w.home.join(".gemini/settings.json")).unwrap(),
                    )
                    .unwrap();
                    for p in [
                        "/general/enableAutoUpdate",
                        "/general/enableAutoUpdateNotification",
                        "/advanced/autoConfigureMemory",
                        "/hooksConfig/enabled",
                        "/skills/enabled",
                        "/experimental/enableAgents",
                        "/experimental/autoMemory",
                        "/ide/enabled",
                        "/privacy/usageStatisticsEnabled",
                        "/telemetry/enabled",
                        "/context/includeDirectoryTree",
                        "/context/loadMemoryFromIncludeDirectories",
                        "/tools/useRipgrep",
                    ] {
                        assert_eq!(v.pointer(p), Some(&serde_json::json!(false)), "{p}");
                    }
                    assert_eq!(v["advanced"]["ignoreLocalEnv"], true);
                    assert_eq!(v["tools"]["core"], serde_json::json!([]));
                    assert_eq!(v["billing"]["overageStrategy"], "never");
                    assert_eq!(v["security"]["auth"]["enforcedType"], "oauth-personal");
                }
                CliKind::Qwen => assert_eq!(e["QWEN_CODE_SKIP_UPDATE_CHECK_ONCE"], "true"),
                CliKind::Grok => assert_eq!(e["GROK_SHARED_DAEMON"], "0"),
                CliKind::Muse => assert_eq!(e["MUSE_NO_AUTO_UPDATE"], "1"),
                CliKind::Kimi => {
                    let a = fs::read_to_string(w.dir.join("agent.yaml")).unwrap();
                    assert!(a.contains("tools: []\nsubagents: []"));
                }
                _ => {}
            }
        }
    }
    #[test]
    fn child_env_has_no_keys() {
        let (_t, w) = fixture(CliKind::Codex);
        let e = child_env(&w, None);
        for name in [
            "OPENROUTER_API_KEY",
            "SQUAD_MODEL_GPT",
            "NODE_OPTIONS",
            "LD_PRELOAD",
            "PYTHONPATH",
            "ANTHROPIC_API_KEY",
            "USER",
            "LC_ALL",
        ] {
            assert!(!e.contains_key(name));
        }
        assert_eq!(e["HOME"], w.home.to_str().unwrap());
        assert_eq!(e["PATH"], "/usr/bin:/bin");
    }
    #[tokio::test]
    async fn missing_login_is_logged_out() {
        let (t, mut w) = fixture(CliKind::Codex);
        let e = w
            .copy_login(
                &[(
                    "HOME".into(),
                    t.path().join("missing-home").display().to_string(),
                )]
                .into(),
                &t.path().join("data"),
                &CancellationToken::new(),
            )
            .await
            .unwrap_err();
        assert_eq!(e.outcome, CliOutcome::LoggedOut);
        assert!(!e.message.contains("workspace"));
    }
    #[tokio::test]
    async fn rotating_credentials_serialize_copy_through_writeback() {
        let (t, mut first) = fixture(CliKind::Kimi);
        let real = t.path().join("fake-home");
        let credential = real.join(".kimi-code/credentials/kimi-code.json");
        fs::create_dir_all(credential.parent().unwrap()).unwrap();
        fs::write(&credential, "token-1").unwrap();
        let data = t.path().join("data");
        let cancel = CancellationToken::new();
        first
            .copy_login(
                &[("HOME".into(), real.display().to_string())].into(),
                &data,
                &cancel,
            )
            .await
            .unwrap();
        let mut second =
            Workspace::scratch(CliKind::Kimi, "second", &first.root, &real, false).unwrap();
        let cancel2 = CancellationToken::new();
        let c = cancel2.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            c.cancel();
        });
        assert_eq!(
            second
                .copy_login(
                    &[("HOME".into(), real.display().to_string())].into(),
                    &data,
                    &cancel2
                )
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::Cancelled
        );
        fs::write(&first.credentials[0].private, "token-2").unwrap();
        first.finish().unwrap();
        second
            .copy_login(
                &[("HOME".into(), real.display().to_string())].into(),
                &data,
                &cancel,
            )
            .await
            .unwrap();
        assert_eq!(
            fs::read(&second.credentials[0].private).unwrap(),
            b"token-2"
        );
        fs::write(&second.credentials[0].private, "token-3").unwrap();
        second.finish().unwrap();
        assert_eq!(fs::read(&credential).unwrap(), b"token-3");
    }
    #[tokio::test]
    async fn writeback_conflict_preserves_real_login() {
        let (t, mut w) = fixture(CliKind::Codex);
        let real = t.path().join("fake-home");
        fs::create_dir_all(real.join(".codex")).unwrap();
        fs::write(real.join(".codex/auth.json"), "old").unwrap();
        w.copy_login(
            &[("HOME".into(), real.display().to_string())].into(),
            &t.path().join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        fs::write(&w.credentials[0].private, "new").unwrap();
        fs::write(real.join(".codex/auth.json"), "other").unwrap();
        assert_eq!(w.finish().unwrap_err().outcome, CliOutcome::Unconfirmed);
        assert_eq!(fs::read(real.join(".codex/auth.json")).unwrap(), b"other");
    }
}

#[cfg(all(test, unix))]
mod process_tests {
    use super::*;
    use std::io::Write;
    #[tokio::test]
    async fn credential_process_worker() {
        let Some(root) = std::env::var_os("SQUAD_TEST_CREDENTIAL_ROOT") else {
            return;
        };
        let root = PathBuf::from(root);
        let home = root.join("fake-home");
        let mut w =
            Workspace::scratch(CliKind::Kimi, "process", &root.join("root"), &home, false).unwrap();
        let role = std::env::var("SQUAD_TEST_CREDENTIAL_ROLE").unwrap();
        if role == "second" {
            let lock = fs::read_dir(root.join("data/locks"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let f = fs::File::options()
                .read(true)
                .write(true)
                .open(lock)
                .unwrap();
            assert!(matches!(
                f.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            fs::write(root.join("second-waiting"), "ready").unwrap();
        }
        w.copy_login(
            &[("HOME".into(), home.display().to_string())].into(),
            &root.join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        let before = fs::read_to_string(&w.credentials[0].private).unwrap();
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join("sequence"))
            .unwrap();
        writeln!(log, "{before}").unwrap();
        if role == "first" {
            fs::write(root.join("first-acquired"), "ready").unwrap();
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !root.join("release").exists() {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        let n = before.parse::<u32>().unwrap();
        fs::write(&w.credentials[0].private, (n + 1).to_string()).unwrap();
        w.finish().unwrap();
    }
    #[tokio::test]
    async fn two_credential_processes_refresh_in_sequence() {
        let t = tempfile::tempdir().unwrap();
        let cred = t
            .path()
            .join("fake-home/.kimi-code/credentials/kimi-code.json");
        fs::create_dir_all(cred.parent().unwrap()).unwrap();
        fs::write(&cred, "0").unwrap();
        let launch = |role: &str| {
            let mut c = tokio::process::Command::new(std::env::current_exe().unwrap());
            c.args([
                "--exact",
                "cli_seats::workspace::process_tests::credential_process_worker",
                "--nocapture",
            ])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("SQUAD_TEST_CREDENTIAL_ROOT", t.path())
            .env("SQUAD_TEST_CREDENTIAL_ROLE", role)
            .kill_on_drop(true);
            c.spawn().unwrap()
        };
        async fn wait(path: PathBuf) {
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !path.exists() {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        let mut a = launch("first");
        wait(t.path().join("first-acquired")).await;
        let mut b = launch("second");
        wait(t.path().join("second-waiting")).await;
        fs::write(t.path().join("release"), "go").unwrap();
        assert!(a.wait().await.unwrap().success());
        assert!(b.wait().await.unwrap().success());
        assert_eq!(
            fs::read_to_string(t.path().join("sequence")).unwrap(),
            "0\n1\n"
        );
        assert_eq!(fs::read(cred).unwrap(), b"2");
        assert_eq!(fs::read_dir(t.path().join("root")).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn qwen_legacy_login_and_overridden_homes_are_copied() {
        for kind in [
            CliKind::Codex,
            CliKind::Claude,
            CliKind::Gemini,
            CliKind::Qwen,
            CliKind::Grok,
            CliKind::Muse,
            CliKind::Kimi,
        ] {
            let t = tempfile::tempdir().unwrap();
            let home = t.path().join("fake-home");
            fs::create_dir(&home).unwrap();
            let mut w =
                Workspace::scratch(kind, "paths", &t.path().join("root"), &home, false).unwrap();
            let mut env: BTreeMap<String, String> =
                [("HOME".into(), home.display().to_string())].into();
            let key = match kind {
                CliKind::Codex => "CODEX_HOME",
                CliKind::Claude => "CLAUDE_CONFIG_DIR",
                CliKind::Gemini => "GEMINI_CLI_HOME",
                CliKind::Qwen => "QWEN_HOME",
                CliKind::Grok => "GROK_HOME",
                CliKind::Muse => "MUSE_AUTH_PATH",
                _ => "KIMI_CODE_HOME",
            };
            env.insert(key.into(), t.path().join("override").display().to_string());
            let paths = kind.login_paths(&env, &child_env(&w, None));
            let (real, private) = paths.last().unwrap();
            fs::create_dir_all(real.parent().unwrap()).unwrap();
            fs::write(real, "legacy-login").unwrap();
            w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                .await
                .unwrap();
            assert_eq!(fs::read(private).unwrap(), b"legacy-login");
            if kind == CliKind::Muse {
                assert_eq!(private, &w.dir.join("config/muse/auth.json"));
            }
            fs::write(private, "refreshed").unwrap();
            w.finish().unwrap();
            assert_eq!(fs::read(real).unwrap(), b"refreshed");
        }
    }
    #[tokio::test]
    async fn kept_workspace_scrub_failure_deletes_directory() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let home = t.path().join("fake-home");
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::write(home.join(".codex/auth.json"), "login").unwrap();
        let mut w =
            Workspace::scratch(CliKind::Codex, "scrub", &t.path().join("root"), &home, true)
                .unwrap();
        w.copy_login(
            &[("HOME".into(), home.display().to_string())].into(),
            &t.path().join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        let dir = w.dir.clone();
        fs::set_permissions(
            w.credentials[0].private.parent().unwrap(),
            fs::Permissions::from_mode(0o500),
        )
        .unwrap();
        let e = w.finish().unwrap_err();
        assert_eq!(e.outcome, CliOutcome::Unconfirmed);
        assert!(e.message.contains("sign in again"));
        assert!(!dir.exists());
    }
    #[tokio::test]
    async fn login_read_and_writeback_failures_are_unconfirmed() {
        for failure in ["read", "write"] {
            let t = tempfile::tempdir().unwrap();
            let home = t.path().join("fake-home");
            fs::create_dir_all(home.join(".codex")).unwrap();
            let real = home.join(".codex/auth.json");
            fs::write(&real, "login").unwrap();
            let mut w = Workspace::scratch(
                CliKind::Codex,
                "error",
                &t.path().join("root"),
                &home,
                false,
            )
            .unwrap();
            w.copy_login(
                &[("HOME".into(), home.display().to_string())].into(),
                &t.path().join("data"),
                &CancellationToken::new(),
            )
            .await
            .unwrap();
            if failure == "read" {
                fs::remove_file(&w.credentials[0].private).unwrap();
            } else {
                use std::os::unix::fs::PermissionsExt;
                fs::write(&w.credentials[0].private, "refresh").unwrap();
                fs::set_permissions(real.parent().unwrap(), fs::Permissions::from_mode(0o500))
                    .unwrap();
            }
            let e = w.finish().unwrap_err();
            assert_eq!(e.outcome, CliOutcome::Unconfirmed);
            assert!(e.message.contains("sign in again"));
            assert!(!super::super::health::retryable(&e.outcome));
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(real.parent().unwrap(), fs::Permissions::from_mode(0o700))
                    .unwrap();
            }
        }
    }
    #[tokio::test]
    async fn parent_system_override_is_refused_and_never_inherited() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("system-settings.json");
        fs::write(&path, "{}").unwrap();
        let env = [
            (
                "HOME".into(),
                t.path().join("fake-home").display().to_string(),
            ),
            ("XDG_RUNTIME_DIR".into(), t.path().display().to_string()),
            (
                "QWEN_CODE_SYSTEM_SETTINGS_PATH".into(),
                path.display().to_string(),
            ),
        ]
        .into();
        let result = Workspace::create(
            CliKind::Qwen,
            "system",
            &env,
            &CliSettings::default(),
            false,
            &CancellationToken::new(),
        )
        .await;
        let e = result.err().unwrap();
        assert_eq!(e.outcome, CliOutcome::UnsafeRoot);
        assert!(e.message.contains(path.to_str().unwrap()));
    }
    #[test]
    fn permission_error_names_owner_mode_and_recovery() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        fs::set_permissions(t.path(), fs::Permissions::from_mode(0o755)).unwrap();
        let e = check_private(t.path()).unwrap_err();
        assert!(
            e.message.contains("owner must be uid")
                && e.message.contains("permissions must be 0700")
                && e.message.contains("mode 755")
        );
        assert!(!e.message.contains("Remove the file"));
        assert!(e.message.contains("recommended") && e.message.contains("Back"));
    }
}
