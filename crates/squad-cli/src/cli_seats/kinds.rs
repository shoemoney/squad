use super::CliCall;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CliKind {
    Codex,
    Claude,
    Gemini,
    Qwen,
    Grok,
    Muse,
    Kimi,
    Opencode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isolation {
    Flags,
    PrivateHome,
}
#[derive(Clone, Debug)]
pub enum PromptPath {
    Stdin,
    File(PathBuf),
}
impl CliKind {
    pub const ALL: [Self; 8] = [
        Self::Codex,
        Self::Claude,
        Self::Gemini,
        Self::Qwen,
        Self::Grok,
        Self::Muse,
        Self::Kimi,
        Self::Opencode,
    ];
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.bin_name() == s)
    }
    pub fn bin_name(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Gemini => "gemini",
            Self::Qwen => "qwen",
            Self::Grok => "grok",
            Self::Muse => "muse",
            Self::Kimi => "kimi",
            Self::Opencode => "opencode",
        }
    }
    pub fn env_name(self) -> &'static str {
        match self {
            Self::Codex => "CODEX",
            Self::Claude => "CLAUDE",
            Self::Gemini => "GEMINI",
            Self::Qwen => "QWEN",
            Self::Grok => "GROK",
            Self::Muse => "MUSE",
            Self::Kimi => "KIMI",
            Self::Opencode => "OPENCODE",
        }
    }
    pub fn plan_label(self) -> &'static str {
        self.bin_name()
    }
    pub fn admitted(self) -> bool {
        false
    }
    pub fn admitted_versions(self) -> &'static [&'static str] {
        &[]
    }
    pub fn missing_proof(self) -> &'static str {
        "tool denial, config isolation, plan login, credential refresh and process cleanup not proven"
    }
    pub fn isolation(self) -> Isolation {
        Isolation::PrivateHome
    }
    /// Kimi is rotating per §4.6; Qwen/Grok refresh in the surface evidence.
    /// All other kinds remain VERIFY and conservatively serialized until proof.
    pub fn rotating(self) -> bool {
        self.login_rotates().unwrap_or(true)
    }
    fn login_rotates(self) -> Option<bool> {
        match self {
            Self::Kimi | Self::Qwen | Self::Grok => Some(true),
            Self::Codex | Self::Claude | Self::Gemini | Self::Muse | Self::Opencode => None,
        }
    }
    pub(crate) fn resolved_concurrency(requested: u8, rotating: bool) -> u8 {
        if rotating { 1 } else { requested }
    }
    /// Syntax-only completeness check; parsing must never inspect program files.
    pub fn requires_runtime_pin(self, bin: &Path) -> bool {
        matches!(
            bin.extension().and_then(|s| s.to_str()),
            Some("js" | "mjs" | "cjs")
        ) || (self == Self::Muse && bin.file_name().is_some_and(|n| n == "muse"))
    }
    /// Inventories known package layouts from the offline surface evidence.
    /// Unknown layouts remain unadmitted; a launcher digest is not bundle proof.
    pub fn runtime_files(self, bin: &Path) -> Vec<PathBuf> {
        let parent = bin.parent().unwrap_or(Path::new("/"));
        let package = self.package_root(bin);
        if self.package_layout_root(bin).is_some() && package.is_none() {
            // Recognizable launcher, incomplete/unidentified package: fail closed
            // without traversing its parent (which might be the filesystem root).
            return vec![bin.to_owned(), parent.to_owned()];
        }
        if let Some(root) = package {
            let mut files = vec![root.join("package.json")];
            if self == Self::Qwen {
                files.push(root.join("cli.js"));
            }
            if files.iter().any(|p| !p.is_file()) {
                files.push(root.to_owned());
            }
            // Inventory only this package. Internal links are recorded and their
            // targets hashed; links escaping this root cannot be confirmed.
            if inventory(root, root, &mut files).is_err() {
                files.push(root.to_owned());
            }
            files.sort();
            files.dedup();
            return files;
        }
        if self == Self::Muse && bin.file_name().is_some_and(|n| n == "muse") {
            let mut files = vec![parent.join(".muse-version")];
            // Inventory all adjacent versioned payloads rather than trusting the
            // mutable selector. Missing/linked/unreadable files fail pin checks.
            match std::fs::read_dir(parent) {
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Ok(entry)
                                if entry.file_name().to_string_lossy().starts_with("muse-bin-") =>
                            {
                                files.push(entry.path())
                            }
                            Ok(_) => {}
                            Err(_) => files.push(parent.to_owned()),
                        }
                    }
                }
                Err(_) => files.push(parent.to_owned()),
            }
            if files.len() == 1 {
                files.push(parent.to_owned());
            }
            validate_required_files(parent, &mut files);
            files.sort();
            return files;
        }
        if self == Self::Codex
            && bin.file_name().is_some_and(|n| n == "codex")
            && parent.file_name().is_some_and(|n| n == "bin")
            && let Some(root) = parent.parent()
            && root.join("codex-package.json").is_file()
        {
            let mut files = vec![
                root.join("codex-package.json"),
                parent.join("codex-exec-server"),
                parent.join("codex-code-mode-host"),
            ];
            validate_required_files(root, &mut files);
            for dir in ["codex-resources", "codex-path"] {
                if inventory(&root.join(dir), root, &mut files).is_err() {
                    files.push(root.to_owned());
                }
            }
            files.sort();
            files.dedup();
            return files;
        }
        if matches!(
            bin.extension().and_then(|s| s.to_str()),
            Some("js" | "mjs" | "cjs")
        ) {
            vec![bin.to_owned()]
        } else {
            Vec::new()
        }
    }
    fn package_root(self, bin: &Path) -> Option<&Path> {
        let root = self.package_layout_root(bin)?;
        package_manifest(root, self).then_some(root)
    }
    fn package_layout_root(self, bin: &Path) -> Option<&Path> {
        let parent = bin.parent()?;
        match self {
            Self::Qwen if bin.file_name()? == "cli-entry.js" => Some(parent),
            Self::Gemini if bin.file_name()? == "gemini.js" && parent.file_name()? == "bundle" => {
                parent.parent()
            }
            Self::Kimi if bin.file_name()? == "main.mjs" && parent.file_name()? == "dist" => {
                parent.parent()
            }
            _ => None,
        }
    }
    pub fn required_flags(self) -> &'static [&'static str] {
        match self {
            Self::Codex => &[
                "--disable",
                "--sandbox",
                "--ephemeral",
                "--ignore-rules",
                "--json",
            ],
            Self::Claude => &[
                "--tools",
                "--safe-mode",
                "--permission-prompts",
                "--strict-mcp-config",
            ],
            Self::Gemini => &["--policy", "--extensions", "--allowed-mcp-server-names"],
            Self::Qwen => &["--safe-mode", "--max-tool-calls"],
            Self::Grok => &["--tools", "--leader-socket", "--no-memory"],
            Self::Muse => &["--disable-shell", "--disable-write", "--contributor-mode"],
            Self::Kimi => &["--agent-file", "--skills-dir"],
            Self::Opencode => &[],
        }
    }
    /// Phase 2 placeholder: conservative shared examples, not a complete per-kind contract.
    /// Admission must replace this with the verified matrix before generation is enabled.
    pub fn forbidden_flags(self) -> &'static [&'static str] {
        &[
            "--dangerously-bypass-approvals-and-sandbox",
            "--yolo",
            "--bare",
            "--auto",
            "--add-dir",
            "--config",
            "--resume",
            "--worktree",
        ]
    }
    /// Phase 2 placeholder. Zero bars generation; no verified kind limit exists yet.
    pub fn prompt_token_limit(self) -> u64 {
        0
    }
    pub fn argv(self, _call: &CliCall, _ws: &Path) -> Result<(Vec<OsString>, PromptPath), String> {
        Err(format!(
            "{} is not admitted: {}",
            self.bin_name(),
            self.missing_proof()
        ))
    }
    /// Resolve parent login locations independently from the owned child homes.
    pub fn login_paths(
        self,
        real: &BTreeMap<String, String>,
        private: &BTreeMap<String, String>,
    ) -> Vec<(PathBuf, PathBuf)> {
        let paths = |env: &BTreeMap<String, String>| {
            let home = PathBuf::from(env.get("HOME").map_or("", String::as_str));
            let (key, default, names): (&str, PathBuf, &[&str]) = match self {
                Self::Codex => ("CODEX_HOME", home.join(".codex"), &["auth.json"]),
                Self::Claude => (
                    "CLAUDE_CONFIG_DIR",
                    home.join(".claude"),
                    &[".credentials.json"],
                ),
                Self::Gemini => (
                    "GEMINI_CLI_HOME",
                    home,
                    &[".gemini/oauth_creds.json", ".gemini/google_accounts.json"],
                ),
                Self::Qwen => (
                    "QWEN_HOME",
                    home.join(".qwen"),
                    &["subscription_credentials.json", "oauth_creds.json"],
                ),
                Self::Grok => ("GROK_HOME", home.join(".grok"), &["auth.json"]),
                Self::Kimi => (
                    "KIMI_CODE_HOME",
                    home.join(".kimi-code"),
                    &["credentials/kimi-code.json"],
                ),
                Self::Muse => {
                    let config = env
                        .get("XDG_CONFIG_HOME")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| home.join(".config"));
                    return vec![
                        env.get("MUSE_AUTH_PATH")
                            .map(PathBuf::from)
                            .unwrap_or_else(|| config.join("muse/auth.json")),
                    ];
                }
                Self::Opencode => return vec![],
            };
            let root = env.get(key).map(PathBuf::from).unwrap_or(default);
            names.iter().map(|name| root.join(name)).collect::<Vec<_>>()
        };
        paths(real).into_iter().zip(paths(private)).collect()
    }
    pub fn login_command(self) -> &'static str {
        match self {
            Self::Codex => "codex login",
            Self::Claude => "claude auth login",
            Self::Grok => "grok login",
            Self::Muse => "muse login",
            Self::Kimi => "kimi login",
            _ => "Sign in with the CLI yourself, then choose Check again",
        }
    }
    pub fn status_args(self) -> &'static [&'static str] {
        match self {
            Self::Codex => &["login", "status"],
            Self::Claude => &["auth", "status"],
            Self::Grok | Self::Muse => &["usage", "--json"],
            Self::Gemini => &["--list-models"],
            Self::Kimi => &["doctor"],
            _ => &[],
        }
    }
    pub fn system_path_env(self) -> &'static [&'static str] {
        match self {
            Self::Qwen => &[
                "QWEN_CODE_SYSTEM_SETTINGS_PATH",
                "QWEN_CODE_SYSTEM_DEFAULTS_PATH",
            ],
            Self::Gemini => &[
                "GEMINI_CLI_SYSTEM_SETTINGS_PATH",
                "GEMINI_CLI_SYSTEM_DEFAULTS_PATH",
            ],
            Self::Opencode => &["OPENCODE_CONFIG"],
            _ => &[],
        }
    }
    pub fn system_config_paths(self) -> &'static [&'static str] {
        match self {
            Self::Codex => &[
                "/etc/codex/hooks.json",
                "/etc/codex/config.toml",
                "/etc/codex/requirements.toml",
                "/etc/codex/skills",
            ],
            Self::Gemini => &[
                "/etc/gemini-cli/policies",
                "/Library/Application Support/GeminiCli/policies",
            ],
            Self::Claude => &[
                "/etc/claude-code/managed-settings.json",
                "/etc/claude-code/managed-settings.d",
                "/Library/Application Support/ClaudeCode/managed-settings.json",
                "/Library/Application Support/ClaudeCode/managed-settings.d",
            ],
            Self::Qwen => &[
                "/etc/qwen-code/settings.json",
                "/etc/qwen-code/system-defaults.json",
                "/Library/Application Support/QwenCode/settings.json",
                "/Library/Application Support/QwenCode/system-defaults.json",
            ],
            Self::Muse => &[
                "/etc/muse",
                "/Library/Application Support/Muse",
                // Observed in both 1.4.28-R10562.1 payloads. This is a
                // qualification gate, not proof of a complete managed inventory.
                "/Library/Application Support/com.meta.musecode.qualification/gates.json",
            ],
            Self::Opencode => &["/etc/opencode", "/Library/Application Support/opencode"],
            Self::Grok => &[
                "/etc/grok/managed_config.toml",
                "/etc/grok/requirements.toml",
            ],
            Self::Kimi => &["/etc/kimi/code", "/Library/Application Support/Kimi/Code"],
        }
    }
    pub fn update_off_env(self) -> BTreeMap<String, String> {
        let values: &[(&str, &str)] = match self {
            Self::Claude => &[
                ("DISABLE_UPDATES", "1"),
                ("DISABLE_AUTOUPDATER", "1"),
                ("DISABLE_TELEMETRY", "1"),
                ("DISABLE_ERROR_REPORTING", "1"),
            ],
            Self::Gemini => &[("GEMINI_TELEMETRY_ENABLED", "false"), ("NO_BROWSER", "1")],
            Self::Qwen => &[
                ("QWEN_CODE_SKIP_UPDATE_CHECK_ONCE", "true"),
                ("QWEN_TELEMETRY_ENABLED", "false"),
                ("QWEN_USAGE_STATISTICS_ENABLED", "false"),
            ],
            Self::Grok => &[
                ("GROK_DISABLE_AUTOUPDATER", "1"),
                ("GROK_DISABLE_API_KEY_AUTH", "1"),
                ("GROK_SHARED_DAEMON", "0"),
                ("GROK_SHARED_DAEMON_KEEP_ALIVE", "0"),
                ("GROK_TELEMETRY_ENABLED", "0"),
            ],
            Self::Muse => &[("MUSE_NO_AUTO_UPDATE", "1"), ("MUSE_LOGIN", "0")],
            Self::Kimi => &[
                ("KIMI_CODE_NO_AUTO_UPDATE", "1"),
                ("KIMI_DISABLE_TELEMETRY", "1"),
            ],
            _ => &[],
        };
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
}
// Required companion files must remain files, and every link must stay in
// the package boundary even when it was listed explicitly rather than walked.
fn validate_required_files(root: &Path, files: &mut Vec<PathBuf>) {
    let mut targets = Vec::new();
    let boundary = root;
    let valid = std::fs::canonicalize(root).ok().is_some_and(|root| {
        files.iter().all(|path| {
            path.is_file()
                && std::fs::canonicalize(path).is_ok_and(|target| {
                    if !target.starts_with(&root) {
                        return false;
                    }
                    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
                        if !literal_link_stays_inside(path, &root, boundary) {
                            return false;
                        }
                        targets.push(target);
                    }
                    true
                })
        })
    });
    if valid {
        files.extend(targets);
    } else {
        files.push(root.to_owned());
    }
}
// Reject literal excursions even if a later `..` or an external link resolves
// back inside. Canonical-target checks independently cover link indirection.
fn literal_link_stays_inside(path: &Path, root: &Path, boundary: &Path) -> bool {
    use std::path::Component;
    let Ok(target) = std::fs::read_link(path) else {
        return false;
    };
    let (mut resolved, suffix) = if target.is_absolute() {
        // Preserve the caller's package spelling too (macOS /var -> /private/var).
        let Ok(suffix) = target
            .strip_prefix(root)
            .or_else(|_| target.strip_prefix(boundary))
        else {
            return false;
        };
        (root.to_owned(), suffix)
    } else {
        let Some(parent) = path.parent() else {
            return false;
        };
        let Ok(parent) = std::fs::canonicalize(parent) else {
            return false;
        };
        (parent, target.as_path())
    };
    if !resolved.starts_with(root) {
        return false;
    }
    let mut walk = resolved.clone();
    for component in suffix.components() {
        match component {
            Component::Normal(name) => resolved.push(name),
            Component::CurDir => {}
            Component::ParentDir if resolved != root => {
                resolved.pop();
            }
            _ => return false,
        }
        // Preserve intermediate components too: an internal directory alias
        // followed by `..` can leave the root and later re-enter it.
        walk.push(component.as_os_str());
        if !std::fs::canonicalize(&walk).is_ok_and(|p| p.starts_with(root)) {
            return false;
        }
    }
    true
}
#[cfg(test)]
pub(crate) fn test_manifest(kind: CliKind) -> &'static str {
    match kind {
        CliKind::Qwen => r#"{"name":"@qwen-code/qwen-code","bin":{"qwen":"cli-entry.js"}}"#,
        CliKind::Gemini => r#"{"name":"@google/gemini-cli","bin":{"gemini":"bundle/gemini.js"}}"#,
        CliKind::Kimi => r#"{"name":"@moonshot-ai/kimi-code","bin":{"kimi":"dist/main.mjs"}}"#,
        _ => panic!("no JS package fixture for {kind:?}"),
    }
}
// Inspect only the package's own bounded regular manifest; never block on a FIFO.
fn package_manifest(root: &Path, kind: CliKind) -> bool {
    use std::io::Read;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let Ok(file) = options.open(root.join("package.json")) else {
        return false;
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
    {
        return false;
    }
    let Ok(manifest) = serde_json::from_reader::<_, serde_json::Value>(file.take(1024 * 1024))
    else {
        return false;
    };
    let (name, launcher) = match kind {
        CliKind::Qwen => ("@qwen-code/qwen-code", "cli-entry.js"),
        CliKind::Gemini => ("@google/gemini-cli", "bundle/gemini.js"),
        CliKind::Kimi => ("@moonshot-ai/kimi-code", "dist/main.mjs"),
        _ => return false,
    };
    manifest["name"] == name && manifest["bin"][kind.bin_name()] == launcher
}
// Bounded traversal: unreadable, oversized or linked inventories cannot be confirmed.
fn inventory(start: &Path, boundary: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut dirs = vec![start.to_owned()];
    let root = std::fs::canonicalize(boundary)?;
    let mut seen = std::collections::BTreeSet::new();
    let mut visited = 0;
    while let Some(dir) = dirs.pop() {
        let canonical = std::fs::canonicalize(&dir)?;
        if !canonical.starts_with(&root) {
            return Err(std::io::Error::other("runtime directory leaves package"));
        }
        if !seen.insert(canonical) {
            continue;
        }
        if std::fs::symlink_metadata(&dir)?.file_type().is_symlink() {
            files.push(dir.clone());
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            visited += 1;
            if visited > 100_000 {
                return Err(std::io::Error::other("runtime inventory exceeds limit"));
            }
            if entry.file_type()?.is_symlink() {
                let target = std::fs::canonicalize(entry.path())?;
                if !literal_link_stays_inside(&entry.path(), &root, boundary)
                    || !target.starts_with(&root)
                {
                    return Err(std::io::Error::other("runtime link leaves package"));
                }
                if target.is_dir() {
                    dirs.push(target);
                } else if target.is_file() {
                    files.push(target);
                } else {
                    return Err(std::io::Error::other("runtime link target is not regular"));
                }
                files.push(entry.path());
            } else if entry.file_type()?.is_dir() {
                dirs.push(entry.path());
            } else {
                files.push(entry.path());
            }
        }
    }
    Ok(())
}
pub fn valid_model(model: &str) -> bool {
    !model.is_empty()
        && !model.starts_with('-')
        && !model.chars().any(|c| c.is_whitespace() || c.is_control())
}
#[cfg(test)]
fn argv_draft(model: Option<&str>) -> Result<Vec<String>, String> {
    if model.is_some_and(|m| !valid_model(m)) {
        return Err("Invalid CLI model".into());
    }
    let mut args: Vec<String> = [
        "exec",
        "--disable",
        "shell_tool",
        "--sandbox",
        "read-only",
        "--skip-git-repo-check",
        "--ephemeral",
        "--ignore-rules",
        "--json",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Some(m) = model {
        args.extend(["--model".into(), m.into()]);
    }
    args.push("-".into());
    Ok(args)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_links_cannot_leave_then_reenter_package() {
        use std::os::unix::fs::symlink;
        let t = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(t.path()).unwrap().join("package");
        std::fs::create_dir_all(root.join("nested")).unwrap();
        let payload = root.join("payload");
        std::fs::write(&payload, "payload").unwrap();
        symlink(&root, t.path().join("return")).unwrap();
        symlink("..", root.join("nested/root-alias")).unwrap();
        for target in [
            t.path().join("return/payload"),
            PathBuf::from("../../return/payload"),
            PathBuf::from("../../package/payload"),
            PathBuf::from("root-alias/../package/payload"),
            t.path().join("return"),
        ] {
            let link = root.join("nested/link");
            symlink(&target, &link).unwrap();
            assert!(std::fs::canonicalize(&link).unwrap().starts_with(&root));
            assert!(
                inventory(&root, &root, &mut Vec::new()).is_err(),
                "{target:?}"
            );
            let mut required = vec![link.clone()];
            validate_required_files(&root, &mut required);
            assert!(required.contains(&root), "{target:?}");
            std::fs::remove_file(link).unwrap();
        }
        // Internal parent references and absolute internal targets remain valid.
        for target in [PathBuf::from("../payload"), payload] {
            let link = root.join("nested/link");
            symlink(&target, &link).unwrap();
            assert!(inventory(&root, &root, &mut Vec::new()).is_ok());
            let mut required = vec![link.clone()];
            validate_required_files(&root, &mut required);
            assert!(!required.contains(&root));
            std::fs::remove_file(link).unwrap();
        }
    }
    #[test]
    fn rotating_and_verify_kinds_serialize_but_nonrotating_preserves_range() {
        for n in 1..=4 {
            assert_eq!(CliKind::resolved_concurrency(n, true), 1);
            assert_eq!(CliKind::resolved_concurrency(n, false), n);
        }
        for kind in CliKind::ALL {
            assert!(kind.rotating());
        }
        assert_eq!(CliKind::Kimi.login_rotates(), Some(true));
        assert_eq!(CliKind::Codex.login_rotates(), None);
    }
    #[test]
    fn known_package_runtime_inventories_include_chunks_dependencies_and_native_assets() {
        for (kind, launcher) in [
            (CliKind::Qwen, "cli-entry.js"),
            (CliKind::Gemini, "bundle/gemini.js"),
            (CliKind::Kimi, "dist/main.mjs"),
        ] {
            let t = tempfile::tempdir().unwrap();
            let root = t.path();
            for name in [
                launcher,
                "package.json",
                "cli.js",
                "chunks/runtime.js",
                "node_modules/dependency/index.js",
                "native/addon.node",
            ] {
                let path = root.join(name);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(
                    path,
                    if name == "package.json" {
                        test_manifest(kind)
                    } else {
                        name
                    },
                )
                .unwrap();
            }
            let files = kind.runtime_files(&root.join(launcher));
            for name in [
                launcher,
                "package.json",
                "cli.js",
                "chunks/runtime.js",
                "node_modules/dependency/index.js",
                "native/addon.node",
            ] {
                assert!(files.contains(&root.join(name)), "{kind:?}: {name}");
            }
            assert!(files.windows(2).all(|w| w[0] < w[1]));
            assert!(!kind.admitted());
        }
    }
    #[test]
    fn muse_and_codex_known_native_payloads_are_inventoried() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        for name in [
            ".muse-version",
            "muse-bin-1.4.28-R10562.1",
            "codex-package.json",
            "bin/codex",
            "bin/codex-exec-server",
            "bin/codex-code-mode-host",
            "codex-resources/bwrap",
            "codex-path/rg",
        ] {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, name).unwrap();
        }
        assert_eq!(
            CliKind::Muse.runtime_files(&root.join("muse")),
            [
                root.join(".muse-version"),
                root.join("muse-bin-1.4.28-R10562.1")
            ]
        );
        let files = CliKind::Codex.runtime_files(&root.join("bin/codex"));
        for name in [
            "codex-package.json",
            "bin/codex-exec-server",
            "bin/codex-code-mode-host",
            "codex-resources/bwrap",
            "codex-path/rg",
        ] {
            assert!(files.contains(&root.join(name)));
        }
    }
    #[test]
    fn an_unadmitted_kind_has_no_argv() {
        for k in CliKind::ALL {
            assert!(!k.admitted());
            let pin = super::super::Pin {
                bin: "/bin/echo".into(),
                sha256: String::new(),
                version: String::new(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            };
            let call = CliCall {
                kind: k,
                seat: "member:gpt".into(),
                bin: pin.bin.clone(),
                pin,
                model: None,
                budget: std::time::Duration::from_secs(1),
            };
            assert!(k.argv(&call, Path::new("/tmp/ws")).is_err());
        }
    }
    #[test]
    fn a_model_starting_with_a_dash_is_refused() {
        for m in ["--yolo", "two words", "bad\nmodel"] {
            assert!(argv_draft(Some(m)).is_err());
        }
    }
    #[test]
    fn codex_argv_draft_is_allow_listed_by_captured_help() {
        let args = argv_draft(Some("gpt-sol")).unwrap();
        let help = include_str!("../../tests/fixtures/cli/codex/help-0.177.3.txt");
        let documented: std::collections::BTreeSet<_> = help
            .split(|c: char| c.is_whitespace() || matches!(c, ',' | '[' | ']' | '=' | '<'))
            .filter(|s| s.starts_with("--"))
            .collect();
        for flag in args.iter().filter(|s| s.starts_with("--")) {
            assert!(
                documented.contains(flag.as_str()),
                "{flag} must exist in captured help"
            );
        }
        assert_eq!(
            args,
            [
                "exec",
                "--disable",
                "shell_tool",
                "--sandbox",
                "read-only",
                "--skip-git-repo-check",
                "--ephemeral",
                "--ignore-rules",
                "--json",
                "--model",
                "gpt-sol",
                "-"
            ]
        );
        for f in CliKind::Codex.forbidden_flags() {
            assert!(!args.iter().any(|a| a == f));
        }
    }
    #[test]
    fn every_kind_has_conservative_system_paths_and_stays_unadmitted() {
        for kind in CliKind::ALL {
            assert!(!kind.system_config_paths().is_empty(), "{kind:?}");
            assert!(
                kind.system_config_paths()
                    .iter()
                    .all(|p| Path::new(p).is_absolute())
            );
            assert!(!kind.admitted());
        }
    }
}
