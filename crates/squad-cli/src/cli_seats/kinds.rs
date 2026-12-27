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
    Antigravity,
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
/// Combined (pack + prompt + answer) estimate below the largest real Gemini
/// stdin proof; see docs/cli-seats.md Gemini qualification.
const GEMINI_PROMPT_TOKEN_LIMIT: u64 = 400_000;
/// Conservative: token-plan Credits scale with input, and only short prompts were proven.
const QWEN_PROMPT_TOKEN_LIMIT: u64 = 100_000;
impl CliKind {
    pub const ALL: [Self; 9] = [
        Self::Codex,
        Self::Claude,
        Self::Gemini,
        Self::Antigravity,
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
            Self::Antigravity => "agy",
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
            Self::Antigravity => "AGY",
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
    /// Record-gated kinds also require their qualified OS and exact pin at dispatch.
    pub fn admitted(self) -> bool {
        match self {
            // Adapter inspection remains available on macOS; dispatch separately
            // enforces the record's Linux platform and every pin field.
            Self::Muse => {
                cfg!(any(target_os = "linux", target_os = "macos"))
                    && super::admission::muse_records()
                        .is_ok_and(|all| all.iter().any(|r| r["admitted"] == true))
            }
            Self::Codex => self.record_admitted(super::admission::codex()),
            Self::Claude => self.record_admitted(super::admission::claude()),
            Self::Gemini => self.record_admitted(super::admission::gemini()),
            Self::Antigravity => self.record_admitted(super::admission::agy()),
            Self::Qwen => self.record_admitted(super::admission::qwen()),
            _ => false,
        }
    }
    fn record_admitted(self, record: Result<&serde_json::Value, &str>) -> bool {
        matches!(
            self,
            Self::Codex | Self::Claude | Self::Gemini | Self::Antigravity | Self::Qwen
        ) && cfg!(target_os = "linux")
            && record.is_ok_and(|r| r["admitted"] == true)
    }
    pub fn admitted_versions(self) -> &'static [&'static str] {
        match self {
            // Recommended release first.
            Self::Muse => &[
                "Muse Code 1.5.1 (1.5.1-R11278.1)",
                "Muse Code 1.4.28 (1.4.28-R10562.1)",
            ],
            Self::Codex => &["codex-cli 0.180.0"],
            Self::Claude => &["2.1.346 (Claude Code)"],
            Self::Gemini => &["0.73.0"],
            Self::Antigravity => &["1.5.30"],
            Self::Qwen => &["0.29.10"],
            _ => &[],
        }
    }
    /// The admitted versions as advice: which to install and what still works.
    pub fn version_advice(self) -> String {
        match self.admitted_versions() {
            [first, rest @ ..] if !rest.is_empty() => format!(
                "{first} (recommended version; {} is still accepted)",
                rest.join(", ")
            ),
            versions => versions.join(", "),
        }
    }
    /// OSes with completed admission evidence for the shipped versions above.
    pub fn admission_platforms(self) -> &'static [&'static str] {
        match self {
            Self::Codex
            | Self::Muse
            | Self::Claude
            | Self::Gemini
            | Self::Antigravity
            | Self::Qwen => &["linux"],
            _ => &[],
        }
    }
    pub fn missing_proof(self) -> &'static str {
        match self {
            Self::Muse => {
                "Muse requires the qualified Linux launcher, runtime and interpreter pins. This platform or installation is not admitted."
            }
            Self::Antigravity => {
                "Antigravity (agy) requires the qualified Linux binary and a private personal Google login. This platform or installation is not admitted."
            }
            Self::Gemini => {
                "Gemini requires the qualified Linux package, a stored Code Assist Standard/Enterprise Workspace login and no system policy directory."
            }
            Self::Qwen => {
                "This build does not admit Qwen yet: live qualification is pending. Adding a QWEN_TOKENPLAN_KEY does not enable it."
            }
            Self::Claude => {
                "Claude is unavailable without the qualified Linux native binary, a plan token and a successful managed-settings check."
            }
            Self::Grok => {
                "Grok is deferred: usage --json in a logged-out private home cannot show plan usage; logged-in behaviour and isolation remain unverified."
            }
            Self::Kimi => {
                "Kimi is excluded: paid owned-agent login works, but the 122,935-byte stdin probe under -p did not return the stdin-only marker; transport qualification failed."
            }
            Self::Codex => {
                "Codex requires the qualified Linux 0.180.0 release folder and a ChatGPT plan login. This platform or installation is not admitted."
            }
            Self::Opencode => {
                "OpenCode is deferred: plan login, prompt input, tool denial and isolation remain unverified."
            }
        }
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
            // This release's OAuth file has access_token/api_key and no refresh
            // token. Workspace still locks every copy/write-back transaction.
            Self::Muse => Some(false),
            // Codex refresh tokens rotate; the seat copy carries none.
            Self::Codex => Some(true),
            Self::Claude | Self::Gemini | Self::Antigravity | Self::Opencode => None,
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
        ) || self == Self::Muse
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
        if self == Self::Muse {
            // Bind Meta's launcher layout by content, even when the file is renamed.
            // Unknown delegates cannot establish which external code will execute.
            use std::io::Read;
            let mut content = Vec::new();
            let mut options = std::fs::OpenOptions::new();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
            }
            let known = options
                .open(bin)
                .and_then(|f| {
                    if !f.metadata()?.is_file() {
                        return Err(std::io::Error::other("not a file"));
                    }
                    f.take(128 * 1024).read_to_end(&mut content)
                })
                .is_ok()
                && String::from_utf8_lossy(&content)
                    .contains("https://api.meta.ai/muse-launcher.sh");
            if !known {
                return Vec::new();
            }
            let mut files = vec![parent.join(".muse-version")];
            // The pinned launcher active_binary() reads this selector and execs
            // exactly muse-bin-$version with updates disabled. Old payloads
            // cannot be selected, so they are not part of the loaded manifest.
            let version = std::fs::read_to_string(parent.join(".muse-version")).unwrap_or_default();
            let version = version.trim_end_matches('\n');
            if !version.is_empty()
                && version
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
            {
                files.push(parent.join(format!("muse-bin-{version}")));
            } else {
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
    /// Directory that digest names are relative to: the package root when the
    /// launcher sits in a known package layout, else the launcher's folder.
    pub(super) fn runtime_root(self, bin: &Path) -> &Path {
        // Codex's release folder holds files beside bin/, so names are relative
        // to the folder and the digest does not depend on where it was copied.
        if self == Self::Codex
            && let Some(parent) = bin.parent()
            && parent.file_name().is_some_and(|n| n == "bin")
            && let Some(root) = parent.parent()
            && root.join("codex-package.json").is_file()
        {
            return root;
        }
        self.package_layout_root(bin)
            .or_else(|| bin.parent())
            .unwrap_or(Path::new("/"))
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
                "--effort",
                "--strict-config",
                "--skip-git-repo-check",
                "--no-subagents",
            ],
            Self::Claude => &[
                "--tools",
                "--safe-mode",
                "--permission-prompts",
                "--strict-mcp-config",
                "--setting-sources",
                "--disable-slash-commands",
                "--no-session-persistence",
                "--output-format",
                "--include-partial-messages",
                "--verbose",
            ],
            Self::Antigravity => &[
                "--print",
                "--output-format",
                "--input-format",
                "--model",
                "--settings",
                "--disable-slash-commands",
                "--print-timeout",
                "--mode",
            ],
            Self::Gemini => &[
                "--policy",
                "--extensions",
                "--allowed-mcp-server-names",
                "--approval-mode",
                "--output-format",
                "--prompt",
                "--model",
            ],
            Self::Qwen => &[
                "--safe-mode",
                "--max-tool-calls",
                "--max-wall-time",
                "--approval-mode",
                "--output-format",
                "--include-partial-messages",
                "--chat-recording",
            ],
            Self::Grok => &["--tools", "--leader-socket", "--no-memory"],
            Self::Muse => &["--disable-shell", "--disable-write", "--contributor-mode"],
            Self::Kimi => &["--agent-file", "--skills-dir"],
            Self::Opencode => &[],
        }
    }
    /// Muse uses its admitted deny list; held kinds retain conservative bypass exclusions.
    /// Held kinds must replace their exclusions with a verified matrix before admission.
    pub fn forbidden_flags(self) -> &'static [&'static str] {
        if self == Self::Antigravity {
            return &[
                "--dangerously-skip-permissions",
                "--remote-agent",
                "--remote-control",
                "--add-dir",
                "--continue",
                "--conversation",
                "--project",
                "--agent",
                "--resume",
            ];
        }
        if self == Self::Claude {
            return &[
                "--bare",
                "--dangerously-skip-permissions",
                "--allow-dangerously-skip-permissions",
                "--permission-mode",
                "--allowedTools",
                "--add-dir",
                "--mcp-config",
                "--plugin-dir",
                "--plugin-url",
                "--settings",
                "--agents",
                "--agent",
                "-w",
                "--worktree",
                "-r",
                "--resume",
                "-c",
                "--chrome",
                "--cloud",
                "--bg",
            ];
        }
        if self == Self::Gemini {
            return &[
                "-y",
                "--yolo",
                "--skip-trust",
                "--raw-output",
                "--accept-raw-output-risk",
                "--include-directories",
                "-w",
                "--worktree",
                "-r",
                "--resume",
                "--session-file",
                "--admin-policy",
                "--allowed-tools",
                "--acp",
                "--experimental-acp",
                "-s",
                "--sandbox",
                "-i",
                "--prompt-interactive",
            ];
        }
        if self == Self::Qwen {
            return &[
                "-y",
                "--yolo",
                "--insecure",
                "--openai-api-key",
                "--openai-base-url",
                "--worktree",
                "--mcp-config",
                "--allowed-tools",
                "--add-dir",
                "--include-directories",
                "-c",
                "--continue",
                "-r",
                "--resume",
                "--bare",
                "--system-prompt",
                "--append-system-prompt",
                "--core-tools",
                "--json-fd",
                "--json-file",
                "--input-file",
                "--sandbox",
                "-s",
            ];
        }
        if self == Self::Muse {
            return &[
                "--yolo",
                "--disable-approval",
                "--disable-sandbox",
                "--trust-workspace",
                "--enable-shell-tool",
                "--workspace",
                "--allow-workspace-switch",
                "--user-input-auto-resolve",
                "--api-key-stdin",
                "--base-url",
                "--config",
                "-c",
            ];
        }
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
    /// Conservative combined estimates below each native input/complete-answer
    /// proof: Muse 246,433 bytes and Claude Opus 480,433 bytes / 9,249 words.
    /// Claude retains its historical qualified cap for fixture/requalification work;
    /// independent admission and supervisor guards bar production generation.
    pub fn prompt_token_limit(self) -> u64 {
        match self {
            Self::Muse if self.admitted() => 60_000,
            // Counts the prompt plus a 16,000-token answer allowance.
            Self::Codex if self.admitted() => 160_000,
            Self::Claude => 120_000,
            Self::Antigravity => 32_000,
            Self::Gemini if self.admitted() => GEMINI_PROMPT_TOKEN_LIMIT,
            Self::Qwen if self.admitted() => QWEN_PROMPT_TOKEN_LIMIT,
            _ => 0,
        }
    }
    /// Blow it up attacks have their own proof. Antigravity returned complete,
    /// quote-checked attack answers on real prompts near this size (docs/cli-seats.md);
    /// its writer cap stays at [`Self::prompt_token_limit`].
    pub fn attack_token_limit(self) -> u64 {
        match self {
            Self::Antigravity => 48_000,
            _ => self.prompt_token_limit(),
        }
    }
    pub fn argv(self, call: &CliCall, ws: &Path) -> Result<(Vec<OsString>, PromptPath), String> {
        self.argv_admitted(call, ws, self.admitted())
    }
    pub(super) fn argv_admitted(
        self,
        call: &CliCall,
        ws: &Path,
        admitted: bool,
    ) -> Result<(Vec<OsString>, PromptPath), String> {
        if self == Self::Antigravity && admitted {
            if call.kind != self {
                return Err("Antigravity argv requires an agy call".into());
            }
            return Ok((
                super::antigravity::model_args_within(
                    call.model.as_deref(),
                    call.budget,
                    super::run::account_wall_limit(self, call.effort),
                )?
                .into_iter()
                .map(OsString::from)
                .collect(),
                PromptPath::Stdin,
            ));
        }
        if self == Self::Codex && admitted {
            if call.kind != self {
                return Err("Codex argv requires a Codex call".into());
            }
            return Ok((
                super::codex::model_args_at(
                    call.model.as_deref(),
                    call.effort.unwrap_or(super::Effort::Low),
                )?
                .into_iter()
                .map(OsString::from)
                .collect(),
                PromptPath::Stdin,
            ));
        }
        if self == Self::Claude && admitted {
            if call.kind != Self::Claude {
                return Err("Claude argv requires a Claude call".into());
            }
            let args = super::prove::claude_model_args_at(
                call.model.as_deref(),
                call.effort.unwrap_or(super::Effort::Low),
            )?;
            return Ok((
                args.into_iter().map(OsString::from).collect(),
                PromptPath::Stdin,
            ));
        }
        if self == Self::Gemini && admitted {
            if call.kind != Self::Gemini {
                return Err("Gemini argv requires a Gemini call".into());
            }
            let args =
                super::prove::gemini_model_args(&ws.join("deny-all.toml"), call.model.as_deref())?;
            return Ok((
                args.into_iter().map(OsString::from).collect(),
                PromptPath::Stdin,
            ));
        }
        if self == Self::Qwen && admitted {
            if call.kind != Self::Qwen {
                return Err("Qwen argv requires a Qwen call".into());
            }
            let secs = call.budget.as_secs().clamp(1, 1800);
            let args = super::prove::qwen_model_args(call.model.as_deref(), secs)?;
            return Ok((
                args.into_iter().map(OsString::from).collect(),
                PromptPath::Stdin,
            ));
        }
        if self == Self::Muse && admitted {
            if call.kind != Self::Muse {
                return Err("Muse argv requires a Muse call".into());
            }
            let prompt = ws.join("prompt.md");
            let args = super::prove::muse_model_args(&prompt, call.model.as_deref())?;
            return Ok((
                args.into_iter().map(OsString::from).collect(),
                PromptPath::File(prompt),
            ));
        }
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
        if self == Self::Kimi {
            let root = |env: &BTreeMap<String, String>| {
                env.get("KIMI_CODE_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        PathBuf::from(env.get("HOME").map_or("", String::as_str)).join(".kimi-code")
                    })
            };
            let source = root(real);
            let target = root(private);
            let mut names = vec![PathBuf::from("credentials/kimi-code.json")];
            if let Ok(entries) = std::fs::read_dir(source.join("credentials")) {
                let entries: Vec<_> = entries.take(17).collect();
                if entries.len() > 16 {
                    return vec![];
                }
                for entry in entries.into_iter().flatten() {
                    let name = entry.file_name();
                    let Some(name) = name.to_str() else {
                        continue;
                    };
                    if let Some(suffix) = name
                        .strip_prefix("kimi-code-env-")
                        .and_then(|s| s.strip_suffix(".json"))
                        && !suffix.is_empty()
                        && suffix.len() <= 64
                        && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                        && std::fs::symlink_metadata(entry.path())
                            .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
                    {
                        names.push(Path::new("credentials").join(name));
                    }
                }
            }
            names.sort();
            return names
                .into_iter()
                .map(|p| (source.join(&p), target.join(p)))
                .collect();
        }
        let paths = |env: &BTreeMap<String, String>| {
            let home = PathBuf::from(env.get("HOME").map_or("", String::as_str));
            let (key, default, names): (&str, PathBuf, &[&str]) = match self {
                Self::Codex => ("CODEX_HOME", home.join(".codex"), &["auth.json"]),
                Self::Claude => (
                    "CLAUDE_CONFIG_DIR",
                    home.join(".claude"),
                    &[".credentials.json"],
                ),
                Self::Antigravity => (
                    "SQUAD_AGY_HOME",
                    home,
                    &[
                        ".gemini/antigravity-cli/antigravity-oauth-token-unified",
                        ".gemini/antigravity-cli/antigravity-oauth-token-unified-session",
                    ],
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
            Self::Antigravity => {
                "HOME=\"${SQUAD_AGY_HOME:-$HOME}\" AGY_CLI_DISABLE_AUTO_UPDATE=true AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true AGY_UNIFIED_LOGINS=true agy login"
            }
            Self::Codex => "codex login",
            Self::Claude => "claude setup-token",
            Self::Grok => "grok login",
            Self::Muse => "muse login",
            Self::Kimi => "kimi login",
            Self::Gemini => {
                "gemini (Sign in with Google using a Gemini Code Assist Standard/Enterprise Workspace login; personal accounts require Antigravity CLI (agy))"
            }
            Self::Qwen => {
                "Qwen is not admitted in this build; adding QWEN_TOKENPLAN_KEY does not enable it. See docs/cli-seats.md for developer qualification"
            }
            _ => "Sign in with the CLI yourself, then choose Check again",
        }
    }
    /// Complete sentences for UI guidance, without embedding a second option list.
    pub fn login_guidance(self) -> String {
        match self {
            Self::Gemini => "Run gemini yourself and sign in with Google using a Gemini Code Assist Standard/Enterprise Workspace login. Personal accounts need Antigravity CLI (agy), whose Squad admission is qualified separately.".into(),
            Self::Antigravity => format!("Run {} with your personal paid Google account, then Check again. One SQUAD_AGY_HOME per account; one account per Squad environment. Keep a private pinned 1.5.30 binary from https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.30; see docs/cli-seats.md.", self.login_command()),
            Self::Qwen => "Qwen is not admitted in this build; adding QWEN_TOKENPLAN_KEY does not enable it. See docs/cli-seats.md for developer qualification.".into(),
            _ => format!("Run {} yourself.", self.login_command()),
        }
    }
    pub fn status_args(self) -> &'static [&'static str] {
        match self {
            Self::Antigravity => &["login", "--status"],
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
            Self::Antigravity => &[
                "/etc/antigravity",
                "/Library/Application Support/Antigravity",
            ],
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
                // Refuse whole policy/plugin roots, including future drop-ins.
                // macOS MDM is independent of HOME and the settings-source flag.
                "/etc/claude-code",
                "/Library/Application Support/ClaudeCode",
                "/Library/Managed Preferences/com.anthropic.claudecode.plist",
                "/Library/Application Support/Claude/org-plugins",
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
                // This qualification-gate path covers only that gate file.
                // Muse's enterprise inventory preflight is the real guard
                // for macOS managed preferences and enterprise configuration.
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
    pub fn isolated_runtime_env(self) -> BTreeMap<String, String> {
        let values: &[(&str, &str)] = match self {
            Self::Antigravity => &[
                ("AGY_CLI_DISABLE_AUTO_UPDATE", "true"),
                ("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "true"),
                ("AGY_UNIFIED_LOGINS", "true"),
            ],
            Self::Claude => &[
                ("DISABLE_UPDATES", "1"),
                ("DISABLE_AUTOUPDATER", "1"),
                ("DISABLE_TELEMETRY", "1"),
                ("DISABLE_ERROR_REPORTING", "1"),
                // The pinned CLI gives a newer model it does not know 32000
                // output tokens; known models keep their own limit.
                ("CLAUDE_CODE_MAX_OUTPUT_TOKENS", "128000"),
            ],
            Self::Gemini => &[
                ("GEMINI_TELEMETRY_ENABLED", "false"),
                ("NO_BROWSER", "1"),
                // The private working directory is Squad-owned and empty; ancestor
                // markers are refused before spawn. Without this, headless Gemini
                // downgrades plan mode and exits before any answer.
                ("GEMINI_CLI_TRUST_WORKSPACE", "true"),
            ],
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
            // node-gyp leaves a PATH shim directory (python3 -> /usr/bin/python3) in
            // native add-ons such as Gemini's node-pty. It exists only while compiling
            // and is never executed by the CLI, and pinning the host's python would
            // break the pin on every system update.
            if entry.file_name() == "node_gyp_bins"
                && entry.file_type()?.is_dir()
                && entry.path().strip_prefix(&root).is_ok_and(|p| {
                    let parts: Vec<_> = p.components().collect();
                    parts.len() >= 4
                        && parts[parts.len() - 4].as_os_str() == "node_modules"
                        && parts[parts.len() - 2].as_os_str() == "build"
                })
            {
                continue;
            }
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
    fn qwen_login_advice_cannot_enable_unadmitted_build() {
        let advice = CliKind::Qwen.login_command();
        assert!(advice.contains("adding QWEN_TOKENPLAN_KEY does not enable it"));
        assert!(!advice.contains("restart Squad"));
        for kind in [CliKind::Gemini, CliKind::Qwen] {
            let guidance = kind.login_guidance();
            assert!(!guidance.contains("recommended"));
            assert!(!guidance.contains("1."));
            assert!(guidance.ends_with('.'));
        }
    }
    #[test]
    fn unrelated_node_gyp_bins_is_in_the_runtime_inventory() {
        let t = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(t.path()).unwrap();
        for path in [
            "node_gyp_bins/payload.js",
            "assets/node_gyp_bins/payload.js",
            "addon/build/node_gyp_bins/payload.js",
            "node_modules/addon/build/node_gyp_bins",
        ] {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "runtime").unwrap();
            let mut files = Vec::new();
            inventory(&root, &root, &mut files).unwrap();
            assert!(files.contains(&file), "{path}");
            let before = super::super::detect::hash(&file).unwrap();
            std::fs::write(&file, "changed runtime").unwrap();
            assert_ne!(before, super::super::detect::hash(&file).unwrap());
        }
    }
    #[test]
    fn node_gyp_build_shims_are_not_part_of_the_runtime_inventory() {
        use std::os::unix::fs::symlink;
        let t = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(t.path()).unwrap().join("package");
        let shim = root.join("node_modules/addon/build/node_gyp_bins");
        std::fs::create_dir_all(&shim).unwrap();
        std::fs::write(root.join("index.js"), "x").unwrap();
        symlink("/usr/bin/python3", shim.join("python3")).unwrap();
        let mut files = Vec::new();
        assert!(inventory(&root, &root, &mut files).is_ok());
        assert!(files.iter().all(|f| !f.starts_with(&shim)));
        // The exemption is exactly that directory name: any other escape still fails.
        symlink("/usr/bin/python3", root.join("node_modules/addon/python3")).unwrap();
        assert!(inventory(&root, &root, &mut Vec::new()).is_err());
    }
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
            assert_eq!(kind.rotating(), kind != CliKind::Muse);
        }
        assert_eq!(CliKind::Muse.login_rotates(), Some(false));
        assert_eq!(CliKind::Kimi.login_rotates(), Some(true));
        assert_eq!(CliKind::Codex.login_rotates(), Some(true));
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
            // Kimi is held for want of a proof; Gemini is admitted (Linux, exact pin);
            // Qwen stays held by its shipped record, including in unit tests.
            assert_eq!(
                kind.admitted(),
                matches!(kind, CliKind::Gemini) && cfg!(target_os = "linux")
            );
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
            std::fs::write(
                path,
                if name == ".muse-version" {
                    "1.4.28-R10562.1"
                } else {
                    name
                },
            )
            .unwrap();
        }
        std::fs::write(root.join("muse"), "https://api.meta.ai/muse-launcher.sh").unwrap();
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
        for k in CliKind::ALL.into_iter().filter(|kind| !kind.admitted()) {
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
                flags_ok: true,
                auth: crate::cli_seats::health::Auth::Plan,
                on_failure: crate::cli_seats::FailurePolicy::Ask,
                openrouter_model: "vendor/own".into(),
                kind: k,
                seat: "member:gpt".into(),
                bin: pin.bin.clone(),
                pin,
                model: None,
                effort: None,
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
    fn every_kind_has_conservative_system_paths_and_platform_scoped_admission() {
        for kind in CliKind::ALL {
            assert!(!kind.system_config_paths().is_empty(), "{kind:?}");
            assert!(
                kind.system_config_paths()
                    .iter()
                    .all(|p| Path::new(p).is_absolute())
            );
            assert_eq!(
                kind.admitted(),
                (kind == CliKind::Muse && cfg!(any(target_os = "linux", target_os = "macos")))
                    || (matches!(
                        kind,
                        CliKind::Codex | CliKind::Claude | CliKind::Gemini | CliKind::Antigravity
                    ) && cfg!(target_os = "linux"))
            );
        }
    }
    #[test]
    fn gemini_command_is_fixed_and_model_cannot_add_flags() {
        let policy = Path::new("/private/seat/deny-all.toml");
        let base = super::super::prove::gemini_model_args(policy, None).unwrap();
        for pair in [
            ["--approval-mode", "plan"],
            ["--policy", "/private/seat/deny-all.toml"],
            ["--extensions", "none"],
            ["--allowed-mcp-server-names", "__squad_no_mcp__"],
            ["-o", "stream-json"],
        ] {
            assert!(base.windows(2).any(|w| w == pair), "{pair:?}");
        }
        // The fixed stub is the only prompt text on the command line.
        assert_eq!(
            &base[base.len() - 2..],
            ["-p", "Follow the prompt on stdin. Do not use tools."]
        );
        for forbidden in CliKind::Gemini.forbidden_flags() {
            assert!(!base.iter().any(|arg| arg == forbidden), "{forbidden}");
            assert!(super::super::prove::gemini_model_args(policy, Some(forbidden)).is_err());
        }
        for model in ["", "--yolo", "a b", "x\ny", "x\0y"] {
            assert!(super::super::prove::gemini_model_args(policy, Some(model)).is_err());
        }
        for path in ["/a,b/deny.toml", "/a\nb/deny.toml"] {
            assert!(super::super::prove::gemini_model_args(Path::new(path), None).is_err());
        }
        let flash =
            super::super::prove::gemini_model_args(policy, Some("gemini-3.8-flash")).unwrap();
        let at = flash.iter().position(|a| a == "-m").unwrap();
        assert_eq!(flash[at + 1], "gemini-3.8-flash");
        // Every long flag we pass exists in the captured help, so the contract cannot drift.
        let help = include_str!("../../tests/fixtures/cli/gemini/0.73.0/help.txt");
        for arg in flash.iter().filter(|a| a.starts_with("--")) {
            assert!(help.contains(arg.as_str()), "{arg}");
        }
    }
    #[test]
    fn qwen_command_is_fixed_and_model_cannot_add_flags() {
        let base = super::super::prove::qwen_model_args(None, 90).unwrap();
        for pair in [
            ["--approval-mode", "plan"],
            ["--max-tool-calls", "0"],
            ["-o", "stream-json"],
            ["--max-wall-time", "90"],
        ] {
            assert!(base.windows(2).any(|w| w == pair), "{pair:?}");
        }
        for flag in [
            "--safe-mode",
            "--chat-recording=false",
            "--include-partial-messages",
        ] {
            assert!(base.iter().any(|a| a == flag), "{flag}");
        }
        // Positional stub last; the deprecated -p is never used.
        assert_eq!(
            base.last().unwrap(),
            "Follow the prompt on stdin. Do not use tools."
        );
        assert!(!base.iter().any(|a| a == "-p"));
        for forbidden in CliKind::Qwen.forbidden_flags() {
            assert!(!base.iter().any(|arg| arg == forbidden), "{forbidden}");
            assert!(super::super::prove::qwen_model_args(Some(forbidden), 90).is_err());
        }
        let help = include_str!("../../tests/fixtures/cli/qwen/0.29.10/help.txt");
        for arg in base.iter().filter(|a| a.starts_with("--")) {
            let name = arg.split('=').next().unwrap();
            assert!(help.contains(name), "{arg}");
        }
        // The model is pinned: only the qualified one passes, and it is always sent.
        assert!(base.windows(2).any(|w| w == ["-m", "qwen3.8-max"]));
        assert!(super::super::prove::qwen_model_args(Some("qwen3.8-max"), 90).is_ok());
        assert!(super::super::prove::qwen_model_args(Some("qwen3.8-flash"), 90).is_err());
        assert!(
            !base
                .iter()
                .any(|a| a.starts_with("--openai") || a == "--auth-type")
        );
        assert!(CliKind::Qwen.missing_proof().contains("QWEN_TOKENPLAN_KEY"));
    }
    #[test]
    fn gemini_and_qwen_flag_contracts_hold_against_the_captured_help() {
        for (kind, help) in [
            (
                CliKind::Gemini,
                include_str!("../../tests/fixtures/cli/gemini/0.73.0/help.txt"),
            ),
            (
                CliKind::Qwen,
                include_str!("../../tests/fixtures/cli/qwen/0.29.10/help.txt"),
            ),
        ] {
            assert!(
                super::super::health::flag_contract(kind, help).is_empty(),
                "{kind:?}"
            );
            // And a help screen missing one safety flag is caught.
            for flag in kind.required_flags() {
                let broken = help.replace(flag, "--removed");
                assert!(
                    super::super::health::flag_contract(kind, &broken).contains(&flag.to_string()),
                    "{kind:?} {flag}"
                );
            }
        }
    }
    #[test]
    fn gemini_argv_uses_stdin_and_requires_a_gemini_call() {
        if !CliKind::Gemini.admitted() {
            return;
        }
        let mut call = CliCall {
            flags_ok: true,
            auth: crate::cli_seats::health::Auth::Plan,
            on_failure: crate::cli_seats::FailurePolicy::Ask,
            openrouter_model: String::new(),
            kind: CliKind::Gemini,
            seat: "leader".into(),
            bin: "/x/gemini".into(),
            pin: crate::cli_seats::Pin {
                bin: "/x/gemini".into(),
                sha256: String::new(),
                version: "0.73.0".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
            model: Some("gemini-3.8-flash".into()),
            effort: None,
            budget: std::time::Duration::from_secs(60),
        };
        let (args, prompt) = CliKind::Gemini.argv(&call, Path::new("/ws")).unwrap();
        assert!(matches!(prompt, PromptPath::Stdin));
        assert!(args.iter().any(|a| a == "/ws/deny-all.toml"));
        call.kind = CliKind::Muse;
        assert!(CliKind::Gemini.argv(&call, Path::new("/ws")).is_err());
        assert_eq!(CliKind::Gemini.prompt_token_limit(), 400_000);
        assert_eq!(CliKind::Gemini.admitted_versions(), ["0.73.0"]);
    }
    #[test]
    fn qwen_argv_uses_stdin_pins_the_model_and_requires_a_qwen_call() {
        let settings = super::super::CliSettings {
            fake: true,
            ..Default::default()
        };
        let admitted = super::super::admitted(CliKind::Qwen, &settings);
        assert!(admitted);
        let mut call = CliCall {
            flags_ok: true,
            auth: crate::cli_seats::health::Auth::Plan,
            on_failure: crate::cli_seats::FailurePolicy::Ask,
            openrouter_model: String::new(),
            kind: CliKind::Qwen,
            seat: "leader".into(),
            bin: "/x/qwen".into(),
            pin: crate::cli_seats::Pin {
                bin: "/x/qwen".into(),
                sha256: String::new(),
                version: "0.29.10".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
            model: None,
            effort: None,
            budget: std::time::Duration::from_secs(90),
        };
        let (args, prompt) = CliKind::Qwen
            .argv_admitted(&call, Path::new("/ws"), admitted)
            .unwrap();
        assert!(matches!(prompt, PromptPath::Stdin));
        let args: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(
            args.windows(2).any(|w| w == ["-m", "qwen3.8-max"]),
            "{args:?}"
        );
        assert!(
            args.windows(2).any(|w| w == ["--max-wall-time", "90"]),
            "{args:?}"
        );
        call.model = Some("qwen3.8-flash".into());
        let error = CliKind::Qwen
            .argv_admitted(&call, Path::new("/ws"), admitted)
            .unwrap_err();
        assert!(error.contains("qwen3.8-max"), "{error}");
        call.model = Some("qwen3.8-max".into());
        assert!(
            CliKind::Qwen
                .argv_admitted(&call, Path::new("/ws"), admitted)
                .is_ok()
        );
        call.kind = CliKind::Muse;
        assert!(
            CliKind::Qwen
                .argv_admitted(&call, Path::new("/ws"), admitted)
                .is_err()
        );
        assert_eq!(QWEN_PROMPT_TOKEN_LIMIT, 100_000);
        assert_eq!(CliKind::Qwen.prompt_token_limit(), 0);
        assert_eq!(CliKind::Qwen.admitted_versions(), ["0.29.10"]);
        // The shipped record is the production gate: it stays false until the live
        // token-plan proofs pass.
        let record = super::super::admission::qwen().unwrap();
        assert_eq!(record["version"], "0.29.10");
    }
    #[test]
    fn claude_command_is_fixed_and_model_cannot_add_flags() {
        let base = super::super::prove::claude_model_args(None).unwrap();
        for pair in [
            ["--tools", ""],
            ["--permission-prompts", "none"],
            ["--setting-sources", "user"],
            ["--output-format", "stream-json"],
        ] {
            assert!(base.windows(2).any(|window| window == pair));
        }
        for flag in [
            "--safe-mode",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--no-session-persistence",
            "--include-partial-messages",
            "--verbose",
        ] {
            assert!(base.iter().any(|arg| arg == flag));
        }
        for forbidden in CliKind::Claude.forbidden_flags() {
            assert!(!base.iter().any(|arg| arg == forbidden), "{forbidden}");
            assert!(super::super::prove::claude_model_args(Some(forbidden)).is_err());
        }
        for required in CliKind::Claude.required_flags() {
            assert!(base.iter().any(|arg| arg == required), "{required}");
        }
        for model in ["", "--bare", "opus\n--bare", "two words"] {
            assert!(super::super::prove::claude_model_args(Some(model)).is_err());
        }
        let opus = super::super::prove::claude_model_args(Some("opus")).unwrap();
        assert_eq!(&opus[opus.len() - 2..], &["--model", "opus"]);
    }
    #[test]
    fn admitted_muse_uses_only_the_verified_file_command_and_model() {
        if !CliKind::Muse.admitted() {
            return;
        }
        let mut call = CliCall {
            flags_ok: true,
            auth: crate::cli_seats::health::Auth::Plan,
            on_failure: crate::cli_seats::FailurePolicy::Ask,
            openrouter_model: "vendor/own".into(),
            kind: CliKind::Muse,
            seat: "member:gpt".into(),
            bin: "/absolute/muse".into(),
            pin: super::super::Pin {
                bin: "/absolute/muse".into(),
                sha256: String::new(),
                version: "Muse Code 1.4.28 (1.4.28-R10562.1)".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
            model: Some("muse-wonder-1.0".into()),
            effort: None,
            budget: std::time::Duration::from_secs(60),
        };
        let root = Path::new("/private/squad-proof");
        let (args, transport) = CliKind::Muse.argv(&call, root).unwrap();
        let args: Vec<String> = args
            .into_iter()
            .map(|arg| arg.into_string().unwrap())
            .collect();
        assert_eq!(
            args,
            super::super::prove::muse_model_args(&root.join("prompt.md"), call.model.as_deref())
                .unwrap()
        );
        assert!(matches!(transport,PromptPath::File(path) if path == root.join("prompt.md")));
        for pair in [
            ["--provider", "meta"],
            ["--preset", "empty"],
            ["--contributor-mode", "off"],
            ["--worktree", "off"],
            ["--approval-mode", "untrusted"],
            ["--max-model-steps", "1"],
        ] {
            assert!(args.windows(2).any(|actual| actual == pair));
        }
        for forbidden in CliKind::Muse.forbidden_flags() {
            assert!(!args.iter().any(|arg| arg == forbidden));
        }
        assert_eq!(
            CliKind::Muse.admitted_versions(),
            [
                "Muse Code 1.5.1 (1.5.1-R11278.1)",
                "Muse Code 1.4.28 (1.4.28-R10562.1)"
            ]
        );
        assert_eq!(
            CliKind::Muse.version_advice(),
            "Muse Code 1.5.1 (1.5.1-R11278.1) (recommended version; Muse Code 1.4.28 (1.4.28-R10562.1) is still accepted)"
        );
        assert_eq!(CliKind::Muse.prompt_token_limit(), 60_000);
        assert!(!CliKind::Muse.rotating());
        for model in ["", "--yolo", "two words", "bad\nmodel", "bad\0model"] {
            call.model = Some(model.into());
            assert!(CliKind::Muse.argv(&call, root).is_err());
        }
        for kind in CliKind::ALL.into_iter().filter(|kind| {
            !matches!(
                kind,
                CliKind::Muse
                    | CliKind::Codex
                    | CliKind::Claude
                    | CliKind::Gemini
                    | CliKind::Antigravity
                    | CliKind::Qwen
            )
        }) {
            assert!(!kind.admitted());
            assert!(kind.admitted_versions().is_empty());
        }
    }
}

#[cfg(test)]
mod qwen_refusal_tests {
    #[test]
    fn qwen_pending_live_qualification_cannot_be_enabled_by_adding_a_key() {
        let text = super::CliKind::Qwen.missing_proof();
        assert!(text.contains("This build does not admit Qwen yet"));
        assert!(text.contains("live qualification is pending"));
        assert!(text.contains("Adding a QWEN_TOKENPLAN_KEY does not enable it"));
        assert!(!text.contains("Enter"));
        assert!(!text.contains("Esc"));
    }
}

#[cfg(test)]
mod record_gate_tests {
    use super::*;
    #[test]
    fn all_record_gated_kinds_refuse_false_or_invalid_admission() {
        for kind in [CliKind::Claude, CliKind::Gemini, CliKind::Qwen] {
            for record in [
                serde_json::json!({"admitted":false}),
                serde_json::json!({}),
                serde_json::json!({"admitted":"true"}),
            ] {
                assert!(!kind.record_admitted(Ok(&record)), "{kind:?}");
            }
            assert!(!kind.record_admitted(Err("invalid record")));
            assert_eq!(
                kind.record_admitted(Ok(&serde_json::json!({"admitted":true}))),
                cfg!(target_os = "linux")
            );
        }
    }
    #[test]
    fn argv_admission_argument_gates_every_implemented_kind() {
        for kind in [
            CliKind::Claude,
            CliKind::Gemini,
            CliKind::Muse,
            CliKind::Qwen,
        ] {
            let call = CliCall {
                kind,
                flags_ok: true,
                auth: super::super::health::Auth::Plan,
                on_failure: super::super::FailurePolicy::Fail,
                openrouter_model: String::new(),
                seat: "leader".into(),
                bin: "/x/cli".into(),
                pin: super::super::Pin {
                    bin: "/x/cli".into(),
                    sha256: String::new(),
                    version: String::new(),
                    runtime_sha256: None,
                    interp: None,
                    interp_sha256: None,
                },
                model: None,
                effort: None,
                budget: std::time::Duration::from_secs(60),
            };
            assert!(
                kind.argv_admitted(&call, Path::new("/ws"), false).is_err(),
                "{kind:?}"
            );
            assert!(
                kind.argv_admitted(&call, Path::new("/ws"), true).is_ok(),
                "{kind:?}"
            );
        }
    }
}

#[cfg(test)]
mod phase7_tests {
    use super::*;
    use crate::cli_seats::{CliKind, CliSettings, Pin};
    use serde_json::Value;

    #[test]
    fn kimi_managed_credential_is_in_private_copy_allow_list() {
        let t = tempfile::tempdir().unwrap();
        let source = t.path().join(".kimi-code/credentials");
        std::fs::create_dir_all(&source).unwrap();
        for name in [
            "kimi-code-env-0123456789abcdef.json",
            "kimi-code-env-fedcba9876543210.json",
            "foreign.json",
        ] {
            std::fs::write(source.join(name), "synthetic").unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            source.join("foreign.json"),
            source.join("kimi-code-env-deadbeef.json"),
        )
        .unwrap();
        let real = BTreeMap::from([("HOME".into(), t.path().display().to_string())]);
        let private = BTreeMap::from([("HOME".into(), "/private".into())]);
        let paths = CliKind::Kimi.login_paths(&real, &private);
        assert_eq!(paths.len(), 3); // legacy name plus two bounded managed filenames
        for suffix in ["0123456789abcdef", "fedcba9876543210"] {
            let name = format!("kimi-code-env-{suffix}.json");
            assert!(paths.contains(&(
                source.join(&name),
                Path::new("/private/.kimi-code/credentials").join(name)
            )));
        }
        assert!(!paths.iter().any(
            |(p, _)| p.ends_with("foreign.json") || p.ends_with("kimi-code-env-deadbeef.json")
        ));
    }

    #[test]
    fn every_missing_proof_names_its_cli_without_interactive_keys() {
        for kind in CliKind::ALL {
            let reason = kind.missing_proof().to_ascii_lowercase();
            assert!(reason.contains(kind.bin_name()), "{kind:?}: {reason}");
            assert!(!reason.contains("; enter"));
            assert!(!reason.contains("(esc)"));
            assert!(!reason.contains("recommended"));
        }
    }
    #[test]
    fn phase7_captures_assert_flag_contracts_and_failure_scope() {
        let muse = include_str!("../../tests/fixtures/cli/phase7/muse-exec-help.txt");
        for arg in
            crate::cli_seats::prove::muse_model_args(std::path::Path::new("/private/prompt"), None)
                .unwrap()
                .iter()
                .filter(|a| a.starts_with("--"))
        {
            assert!(muse.contains(arg), "{arg}");
        }
        assert!(muse.contains("this run only; never persisted"));
        for (help, flags) in [
            (
                include_str!("../../tests/fixtures/cli/phase7/grok-help.txt"),
                &["--prompt-file", "--json"] as &[&str],
            ),
            (
                include_str!("../../tests/fixtures/cli/phase7/kimi-help.txt"),
                &["--agent-file", "--skills-dir", "--output-format"],
            ),
            (
                include_str!("../../tests/fixtures/cli/phase7/codex-exec-help.txt"),
                &["--json", "--sandbox"],
            ),
            (
                include_str!("../../tests/fixtures/cli/phase7/opencode-run-help.txt"),
                &["--format", "--model"],
            ),
        ] {
            for flag in flags {
                assert!(help.contains(flag), "{flag}");
            }
        }
        let grok = include_str!("../../tests/fixtures/cli/phase7/grok-usage.txt");
        assert!(grok.contains("can't show your plan's usage here yet"));
        assert!(grok.contains("/usage"));
        let kimi = include_str!("../../tests/fixtures/cli/phase7/kimi-subscription-failure.txt");
        assert!(kimi.contains("Prompt turn ended with reason: failed"));
        assert!(kimi.contains("subscription does not have access"));
        assert!(!kimi.contains("quota_exhausted"));
    }
    #[test]
    fn phase7_exclusions_have_exact_missing_proofs_and_cannot_enable_a_seat() {
        let record: Value =
            serde_json::from_str(include_str!("admission/phase7-exclusions.json")).unwrap();
        assert_eq!(record["schema_version"], 1);
        let guide = include_str!("../../../../docs/cli-seats.md");
        for stale in [
            "Codex 0.177.3",
            "Grok 1.0.106",
            "| Kimi, opencode | Held",
            "Local proof is required for versions outside",
            "1990a080",
            "all adjacent versioned",
        ] {
            assert!(!guide.contains(stale), "stale admission copy: {stale}");
        }
        let records = record["records"].as_array().unwrap();
        assert_eq!(records.len(), 8);
        let mut names = std::collections::BTreeSet::new();
        for entry in records {
            let name = entry["kind"].as_str().unwrap();
            assert!(names.insert(name));
            assert_eq!(entry["admitted"], false);
            let docs = include_str!("../../../../docs/cli-seats.md");
            let row = docs
                .lines()
                .find(|line| line.starts_with(&format!("| `{name}` |")))
                .expect("decision table row");
            assert!(row.contains(entry["verdict"].as_str().unwrap()));
            if let Some(kind) = CliKind::parse(name) {
                assert!(row.contains(kind.missing_proof()));
            }

            assert!(matches!(
                entry["verdict"].as_str(),
                Some("excluded" | "deferred")
            ));
            assert!(!entry["missing_proof"].as_array().unwrap().is_empty());
            assert!(
                entry["missing_proof"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            );
            if let Some(kind) = CliKind::parse(name) {
                assert!(!kind.admitted());
                assert!(kind.admitted_versions().is_empty());
                assert!(kind.admission_platforms().is_empty());
                // An invented local proof must not turn an excluded kind on.
                let mut settings = CliSettings::default();

                assert!(!crate::cli_seats::admitted(kind, &settings));
                let pin = Pin {
                    bin: "/not/run".into(),
                    sha256: String::new(),
                    version: entry["version"].as_str().unwrap().into(),
                    runtime_sha256: None,
                    interp: None,
                    interp_sha256: None,
                };
                settings
                    .proven
                    .insert(kind, crate::cli_seats::prove::binding(&pin));
                assert!(!crate::cli_seats::prove::version_is_proven_on(
                    kind, &pin, &settings, "linux"
                ));
                assert!(!crate::cli_seats::prove::version_is_proven_on(
                    kind, &pin, &settings, "macos"
                ));
                let call = crate::cli_seats::CliCall {
                    kind,
                    seat: "member:gpt".into(),
                    bin: pin.bin.clone(),
                    pin,
                    model: None,
                    effort: None,
                    budget: std::time::Duration::from_secs(60),
                    flags_ok: true,
                    auth: crate::cli_seats::health::Auth::Plan,
                    on_failure: crate::cli_seats::FailurePolicy::Fail,
                    openrouter_model: String::new(),
                };
                assert!(
                    kind.argv(&call, std::path::Path::new("/private/ws"))
                        .is_err()
                );
            }
        }
        assert_eq!(
            names,
            [
                "grok",
                "kimi",
                "opencode",
                "copilot",
                "cursor-agent",
                "droid",
                "vibe",
                "iflow"
            ]
            .into_iter()
            .collect()
        );
    }
}
