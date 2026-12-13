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
    // Rotation is unproven for every kind: conservatively serialize every credential copy.
    pub fn rotating(self) -> bool {
        true
    }
    pub fn runtime_files(self, bin: &Path) -> Vec<PathBuf> {
        if bin.extension().is_some_and(|e| e == "js") {
            vec![bin.to_owned()]
        } else {
            Vec::new()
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
    pub fn login_files(self) -> &'static [&'static str] {
        match self {
            Self::Codex => &[".codex/auth.json"],
            Self::Claude => &[".claude/.credentials.json"],
            Self::Gemini => &[".gemini/oauth_creds.json", ".gemini/google_accounts.json"],
            Self::Qwen => &[
                ".qwen/subscription_credentials.json",
                ".qwen/oauth_creds.json",
            ],
            Self::Grok => &[".grok/auth.json"],
            Self::Muse => &[".config/muse/auth.json"],
            Self::Kimi => &[".kimi-code/credentials/kimi-code.json"],
            Self::Opencode => &[],
        }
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
            Self::Muse => &["/etc/muse", "/Library/Application Support/Muse"],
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
    fn argv_is_allow_listed_for_every_admitted_kind() {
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
