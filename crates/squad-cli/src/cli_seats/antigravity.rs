//! Antigravity personal-account seats. OAuth network use stays inside the agy runtime;
//! this module deliberately has no HTTP client or token parser.
use super::{
    CliSettings, Pin,
    health::{Auth, CliOutcome},
    run,
    workspace::{Error, Workspace},
};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc, time::Duration};
use tokio_util::sync::CancellationToken;

pub(super) const CREDIT_PHRASES: &[&str] = &[
    "ai credits required",
    "ai credits charged",
    "credits required",
    "credits charged",
    "overage required",
    "overage disabled",
];
pub const DEFAULT_MODEL: &str = "gemini-4-neon-medium";
pub const PROFILE: &str = include_str!("profiles/agy.json");
pub const STAGE_POLICY: &str = super::ANTIGRAVITY_STAGE_POLICY;

pub fn reinstall_guidance() -> String {
    let digest = super::admission::agy()
        .ok()
        .and_then(|r| r["binary_sha256"].as_str())
        .unwrap_or("unavailable (keep OpenRouter and reinstall Squad)");
    format!(
        "Install the Linux agy 1.5.30 binary from https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.30 in a private directory. Verify SHA-256 {} with sha256sum, then choose Confirm another binary and enter its absolute path. See docs/cli-seats.md. Keep OpenRouter (recommended), confirm the binary, or Back. No local prove path exists.",
        digest
    )
}
pub fn model_args(model: Option<&str>, budget: Duration) -> Result<Vec<String>, String> {
    model_args_within(model, budget, run::CLI_ACCOUNT_WALL_LIMIT)
}
/// `limit` is the supervisor's wall bound, so agy's own timer agrees with it.
pub fn model_args_within(
    model: Option<&str>,
    budget: Duration,
    limit: Duration,
) -> Result<Vec<String>, String> {
    let model = model.unwrap_or(DEFAULT_MODEL);
    if !super::kinds::valid_model(model)
        || !(model.starts_with("gemini-4-") || model.starts_with("claude-"))
    {
        return Err("Invalid SQUAD_CLI_AGY_MODEL. Choose a listed agy Gemini 4 model (recommended), an explicitly selected Claude model, or Back".into());
    }
    Ok(vec![
        "--input-format".into(),
        "stream-json".into(),
        "--output-format".into(),
        "stream-json".into(),
        "--disable-slash-commands".into(),
        "--mode".into(),
        "plan".into(),
        "--settings".into(),
        PROFILE.into(),
        "--model".into(),
        model.into(),
        "--print-timeout".into(),
        format!("{}s", budget.as_secs().clamp(1, limit.as_secs())),
    ])
}
/// Session-mode stdin bypasses slash expansion and keeps prompt bytes out of argv.
pub(super) fn input(text: &str) -> String {
    format!(
        "{}\n",
        serde_json::json!({"event":"user","message":{"content":text}})
    )
}
pub(super) fn source_home(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    env.get("SQUAD_AGY_HOME")
        .or_else(|| env.get("HOME"))
        .map(PathBuf::from)
}
/// Refuse BYO API billing even though only OAuth files would be copied.
pub(super) fn check_source_settings(env: &BTreeMap<String, String>) -> Result<(), Error> {
    let home = source_home(env).ok_or_else(|| {
        Error::new(
            CliOutcome::LoggedOut,
            super::CliKind::Antigravity.login_guidance(),
        )
    })?;
    let path = home.join(".gemini/antigravity-cli/settings.json");
    use std::io::Read;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = match options.open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => {
            return Err(Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "Cannot inspect agy billing settings; keep OpenRouter (recommended), repair settings.json then Check again, or Back",
            ));
        }
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
    {
        return Err(Error::new(
            CliOutcome::Safety {
                tool_tripwire: false,
            },
            "agy billing settings must be a bounded regular file; keep OpenRouter (recommended), repair settings.json then Check again, or Back",
        ));
    }
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "Cannot read agy billing settings",
            )
        })?;
    if bytes.len() > 1024 * 1024 {
        return Err(Error::new(
            CliOutcome::Safety {
                tool_tripwire: false,
            },
            "agy billing settings exceeded their size cap",
        ));
    }
    let v: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
        Error::new(
            CliOutcome::Safety {
                tool_tripwire: false,
            },
            "Invalid agy settings.json; keep OpenRouter (recommended), repair it, or Back",
        )
    })?;
    // The captured 1.5.30 settings schema exposes modelProvider, not API-key fields.
    // GEMINI_API_KEY is an environment input and is never inherited by the child.
    if v.get("modelProvider")
        .is_some_and(|p| !p.is_null() && p.as_str() != Some(""))
    {
        return Err(Error::new(
            CliOutcome::ApiBilling,
            format!(
                "Antigravity settings select BYO API-key billing. 1. Remove modelProvider and any API-key fields from {} and check again (recommended); 2. Keep OpenRouter; 3. Back",
                path.display()
            ),
        ));
    }
    Ok(())
}
/// Only structured error fields and anchored, known diagnostic phrases are actionable.
/// Ordinary model prose or descriptive quota metadata must not stop a writer.
pub(super) fn diagnostic(text: &str) -> Option<CliOutcome> {
    diagnostic_detail(text).map(|(outcome, _)| outcome)
}
/// The flag distinguishes money stops from held quota-window diagnostics.
pub(super) fn diagnostic_detail(text: &str) -> Option<(CliOutcome, bool)> {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) {
        return ["error", "response", "message", "code"]
            .iter()
            .filter_map(|key| v.get(key))
            .find_map(|v| match v {
                serde_json::Value::String(s) => diagnostic_detail(s),
                serde_json::Value::Object(_) => diagnostic_detail(&v.to_string()),
                _ => None,
            });
    }
    for line in text.lines() {
        let line = line.trim();
        let line = if line.as_bytes().first().is_some_and(|b| b"IEWF".contains(b))
            && line
                .get(1..5)
                .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
            && line.contains("] ")
        {
            line.split_once("] ").map_or(line, |(_, message)| message)
        } else {
            line
        };
        let lower = line.to_ascii_lowercase();
        let s = ["error: ", "warning: ", "warn: ", "info: "]
            .iter()
            .find_map(|prefix| lower.strip_prefix(prefix))
            .unwrap_or(&lower);
        if [
            "overage disabled",
            "no ai credits charged",
            "credits required: 0",
            "credits: not required",
        ]
        .contains(&s)
        {
            continue;
        }
        if s.starts_with("signed in as ")
            && (s.ends_with("(antigravity starter quota).")
                || s.contains("(workspace account;")
                || s.contains("(business account;"))
        {
            return Some((CliOutcome::UnsupportedAccount, false));
        }
        for (phrases, outcome, money) in [
            (
                &[
                    "antigravity starter quota",
                    "starter quota",
                    "workspace account",
                    "business account",
                    "enterprise account",
                ][..],
                CliOutcome::UnsupportedAccount,
                false,
            ),
            (
                &[
                    "capacity_exhausted",
                    "capacity exhausted",
                    "prefill_queue_overloaded",
                ][..],
                CliOutcome::Capacity,
                false,
            ),
            (CREDIT_PHRASES, CliOutcome::Quota, true),
            (
                &[
                    "resource_exhausted",
                    "quota exhausted",
                    "rate limit exceeded",
                    "usage limit exceeded",
                    "too many requests",
                ][..],
                CliOutcome::Quota,
                false,
            ),
            (
                &[
                    "not signed in",
                    "please sign in",
                    "auth expired",
                    "token expired",
                    "credentials expired",
                    "invalid_grant",
                    "unauthenticated",
                    "login required",
                    "authentication expired",
                ][..],
                CliOutcome::LoggedOut,
                false,
            ),
        ] {
            if phrases.iter().any(|p| {
                s.strip_prefix(p).is_some_and(|tail| {
                    tail.is_empty() || tail.starts_with([':', ' ', '.', ';', ','])
                })
            }) {
                return Some((outcome, money));
            }
        }
    }
    None
}
pub(super) fn auth(text: &str) -> Auth {
    if text.trim().starts_with("Signed in as ") && text.trim().ends_with("(Google OAuth).") {
        Auth::Plan
    } else if diagnostic(text) == Some(CliOutcome::LoggedOut) {
        Auth::LoggedOut
    } else {
        Auth::Unknown
    }
}
pub(super) fn check_status(text: &str) -> Result<(), Error> {
    if let Some(o) = diagnostic(text) {
        return Err(Error::new(
            o,
            format!(
                "Antigravity login is unavailable for this seat. Keep OpenRouter (recommended), sign in with a personal Google account using {}, or Back",
                super::CliKind::Antigravity.login_command()
            ),
        ));
    }
    if auth(text) != Auth::Plan {
        return Err(Error::new(
            CliOutcome::AuthUnknown,
            format!(
                "agy did not confirm personal Google OAuth. Keep OpenRouter (recommended), sign in once with {}, or Back",
                super::CliKind::Antigravity.login_command()
            ),
        ));
    }
    Ok(())
}
pub(super) fn check_usage(text: &str, model: Option<&str>) -> Result<(), Error> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| {
        Error::new(CliOutcome::AuthUnknown,
            "agy usage returned an unknown account shape; keep OpenRouter (recommended), check agy usage, or Back")
    })?;
    if v["status"] != "SUCCESS" {
        return Err(Error::new(
            diagnostic(text).unwrap_or(CliOutcome::AuthUnknown),
            "agy could not confirm plan quota. Keep OpenRouter (recommended), check agy usage, or Back",
        ));
    }
    if diagnostic(v["response"].as_str().unwrap_or_default())
        == Some(CliOutcome::UnsupportedAccount)
    {
        return Err(Error::new(
            CliOutcome::UnsupportedAccount,
            format!(
                "Antigravity starter/Workspace quota is unsupported. Keep OpenRouter (recommended), use a personal Google account with {}, or Back",
                super::CliKind::Antigravity.login_command()
            ),
        ));
    }
    if let Some(outcome) = diagnostic(v["error"].as_str().unwrap_or_default())
        .or_else(|| diagnostic(v["response"].as_str().unwrap_or_default()))
    {
        return Err(Error::new(
            outcome,
            "agy usage refused this account or quota. 1. Keep OpenRouter (recommended); 2. Check agy usage and wait for reset; 3. Back",
        ));
    }
    let group = if model.unwrap_or(DEFAULT_MODEL).starts_with("claude-") {
        "Claude and GPT models"
    } else {
        "Gemini Models"
    };
    let buckets = v["command"]["data"]["groups"]
        .as_array()
        .and_then(|g| g.iter().find(|g| g["name"] == group))
        .and_then(|g| g["buckets"].as_array());
    let Some(buckets) = buckets else {
        return Err(Error::new(
            CliOutcome::UnsupportedAccount,
            format!(
                "agy did not confirm {group} quota for this plan. Keep OpenRouter (recommended), check agy usage, or Back"
            ),
        ));
    };
    // Real Ultra usage has BOTH windows. Weekly-only starter and unknown shapes refuse.
    for window in ["weekly", "5h"] {
        let matching: Vec<_> = buckets.iter().filter(|b| b["window"] == window).collect();
        if matching.len() != 1
            || matching[0]["remaining_fraction"]
                .as_f64()
                .is_none_or(|f| !(0.0..=1.0).contains(&f))
        {
            return Err(Error::new(
                CliOutcome::UnsupportedAccount,
                "agy did not confirm paid-plan weekly and five-hour quota. Keep OpenRouter (recommended), use a personal paid account, or Back",
            ));
        }
        if matching[0]["remaining_fraction"].as_f64() == Some(0.0) {
            return Err(Error::new(
                CliOutcome::Quota,
                "Antigravity plan quota is exhausted; AI credits remain disabled. Keep OpenRouter (recommended), wait for reset, or Back",
            ));
        }
    }
    Ok(())
}
/// All status/plan requests execute the pinned CLI in its locked private home.
pub(super) async fn check_account(
    pin: &Pin,
    ws: &Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    deadline: tokio::time::Instant,
    model: Option<&str>,
) -> Result<(), Error> {
    let status = run::probe(
        pin,
        &["login", "--status"],
        ws,
        settings,
        cancel,
        deadline.saturating_duration_since(tokio::time::Instant::now()),
    )
    .await?;
    if !status.status.success() {
        return Err(Error::new(
            diagnostic(&String::from_utf8_lossy(&status.stderr)).unwrap_or(CliOutcome::LoggedOut),
            format!(
                "agy login status failed. Keep OpenRouter (recommended), sign in once with {}, or Back",
                super::CliKind::Antigravity.login_command()
            ),
        ));
    }
    check_status(&String::from_utf8_lossy(&status.stdout))?;
    check_quota(pin, ws, settings, cancel, deadline, model).await
}
pub(super) async fn check_model(
    pin: &Pin,
    ws: &Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    deadline: tokio::time::Instant,
    model: Option<&str>,
) -> Result<(), Error> {
    model_args(model, Duration::from_secs(30)).map_err(|e| Error::new(CliOutcome::BadFlags, e))?;
    let left = deadline
        .saturating_duration_since(tokio::time::Instant::now())
        .min(Duration::from_secs(30));
    if left.is_zero() {
        return Err(Error::new(
            CliOutcome::Timeout,
            "No time was left to check the agy model; nothing was sent",
        ));
    }
    let output = run::probe(pin, &["models"], ws, settings, cancel, left).await?;
    let model = model.unwrap_or(DEFAULT_MODEL);
    let text = String::from_utf8_lossy(&output.stdout);
    if !output.status.success()
        || !text
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.')
            .any(|s| s == model)
    {
        return Err(Error::new(
            CliOutcome::BadFlags,
            "SQUAD_CLI_AGY_MODEL is not listed by agy models. Choose a listed model (recommended), keep OpenRouter, or Back",
        ));
    }
    Ok(())
}
pub(super) async fn check_quota(
    pin: &Pin,
    ws: &Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    deadline: tokio::time::Instant,
    model: Option<&str>,
) -> Result<(), Error> {
    let usage = run::probe(
        pin,
        &["usage", "--json"],
        ws,
        settings,
        cancel,
        deadline.saturating_duration_since(tokio::time::Instant::now()),
    )
    .await?;
    if !usage.status.success() {
        return Err(Error::new(
            diagnostic(&String::from_utf8_lossy(&usage.stderr)).unwrap_or(CliOutcome::AuthUnknown),
            "agy usage failed. Keep OpenRouter (recommended), check agy usage, or Back",
        ));
    }
    check_usage(&String::from_utf8_lossy(&usage.stdout), model)
}

/// In-memory qualification tripwire, fed before parsing and redaction on both pipes.
/// Debug and receipts expose only the verdict, never raw output or credentials.
#[derive(Default)]
pub(crate) struct RawAudit {
    secrets: Vec<Vec<u8>>,
    tails: std::sync::Mutex<[Vec<u8>; 2]>,
    stderr: std::sync::Mutex<Vec<u8>>,
    leaked: std::sync::atomic::AtomicBool,
}
impl std::fmt::Debug for RawAudit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawAudit")
            .field("leaked", &self.leaked())
            .finish()
    }
}
impl RawAudit {
    pub(crate) fn new(secrets: impl IntoIterator<Item = String>) -> Self {
        Self {
            secrets: secrets
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(String::into_bytes)
                .collect(),
            ..Self::default()
        }
    }
    pub(crate) fn feed(&self, stderr: bool, bytes: &[u8]) {
        if stderr {
            let mut captured = self.stderr.lock().unwrap();
            let room = (64 * 1024usize).saturating_sub(captured.len());
            captured.extend_from_slice(&bytes[..bytes.len().min(room)]);
        }
        let mut tails = self.tails.lock().unwrap();
        let tail = &mut tails[usize::from(stderr)];
        tail.extend_from_slice(bytes);
        if self
            .secrets
            .iter()
            .any(|s| tail.windows(s.len()).any(|w| w == s))
        {
            self.leaked.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        let keep = self
            .secrets
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(1)
            .saturating_sub(1);
        let drain = tail.len().saturating_sub(keep);
        tail.drain(..drain);
    }
    pub(crate) fn take_redacted_stderr(&self) -> String {
        let bytes = std::mem::take(&mut *self.stderr.lock().unwrap());
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        for secret in &self.secrets {
            text = text.replace(String::from_utf8_lossy(secret).as_ref(), "[redacted]");
        }
        text
    }
    pub(crate) fn leaked(&self) -> bool {
        self.leaked.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agy_benign_negated_money_lines_do_not_classify() {
        for line in [
            "overage disabled",
            "no AI credits charged",
            "credits required: 0",
            "credits: not required",
        ] {
            for prefix in [
                "",
                "error: ",
                "warning: ",
                "E1214 12:00:00.123 1 caller.go:2] ",
            ] {
                assert_eq!(diagnostic(&format!("{prefix}{line}")), None);
            }
        }
        assert_eq!(diagnostic("Documentation: AI credits required"), None);
        assert_eq!(
            diagnostic("AI credits required: 1"),
            Some(CliOutcome::Quota)
        );
    }

    #[test]
    fn agy_real_benign_stderr_has_no_diagnostic() {
        // Captured from the qualified native benign call and retained in smoke-result.json.
        let captured = include_str!("../../tests/fixtures/cli/agy/1.5.30/benign-stderr.txt");
        assert!(!captured.is_empty());
        assert!(captured.lines().all(|line| diagnostic(line).is_none()));
    }

    #[test]
    fn agy_real_account_captures_and_bucket_windows() {
        let paid = include_str!("../../tests/fixtures/cli/agy/1.5.30/login-status.txt");
        let starter = include_str!("../../tests/fixtures/cli/agy/1.5.30/login-starter.txt");
        let logged_out = include_str!("../../tests/fixtures/cli/agy/1.5.30/login-logged-out.txt");
        assert!(check_status(paid).is_ok());
        assert_eq!(
            check_status(starter).unwrap_err().outcome,
            CliOutcome::UnsupportedAccount
        );
        assert_eq!(
            super::super::health::classify(super::super::CliKind::Antigravity, Some(1), logged_out),
            CliOutcome::LoggedOut
        );
        let real: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/cli/agy/1.5.30/usage.json"
        ))
        .unwrap();
        assert!(check_usage(&real.to_string(), None).is_ok());
        assert_eq!(DEFAULT_MODEL, "gemini-4-neon-medium");
        assert!(check_usage(&real.to_string(), Some("gemini-4-neon-medium")).is_ok());
        let mut weekly = real.clone();
        weekly["command"]["data"]["groups"][0]["buckets"]
            .as_array_mut()
            .unwrap()
            .retain(|b| b["window"] == "weekly");
        assert_eq!(
            check_usage(&weekly.to_string(), None).unwrap_err().outcome,
            CliOutcome::UnsupportedAccount
        );
        let mut unrelated = real.clone();
        unrelated["command"]["data"]["groups"][0]["buckets"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"window":"unknown", "remaining_fraction":0}));
        assert!(check_usage(&unrelated.to_string(), None).is_ok());
        for i in [0, 1] {
            let mut exhausted = real.clone();
            exhausted["command"]["data"]["groups"][0]["buckets"][i]["remaining_fraction"] =
                serde_json::json!(0);
            assert_eq!(
                check_usage(&exhausted.to_string(), None)
                    .unwrap_err()
                    .outcome,
                CliOutcome::Quota
            );
        }
    }
    #[test]
    fn agy_terminal_diagnostics_never_retry_billing_or_auth() {
        for (s, o) in [
            ("AI credits required", CliOutcome::Quota),
            ("AI credits charged", CliOutcome::Quota),
            ("overage required", CliOutcome::Quota),
            ("resource_exhausted", CliOutcome::Quota),
            ("token expired", CliOutcome::LoggedOut),
            ("credentials expired", CliOutcome::LoggedOut),
            ("Antigravity Starter Quota", CliOutcome::UnsupportedAccount),
            ("Workspace account", CliOutcome::UnsupportedAccount),
        ] {
            assert_eq!(diagnostic(s), Some(o.clone()));
            assert!(!super::super::health::retryable(&o));
        }
    }
    #[test]
    fn agy_byo_key_refused_without_copying_settings() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("settings.json"), r#"{"modelProvider":"gemini"}"#).unwrap();
        let e = BTreeMap::from([("SQUAD_AGY_HOME".into(), t.path().display().to_string())]);
        assert_eq!(
            check_source_settings(&e).unwrap_err().outcome,
            CliOutcome::ApiBilling
        );
        std::fs::write(p.join("settings.json"), r#"{"modelProvider":null}"#).unwrap();
        assert!(check_source_settings(&e).is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn agy_symlink_settings_refusal_is_recheckable() {
        let t = tempfile::tempdir().unwrap();
        let cfg = t.path().join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&cfg).unwrap();
        let target = t.path().join("settings");
        std::fs::write(&target, "{}").unwrap();
        std::os::unix::fs::symlink(target, cfg.join("settings.json")).unwrap();
        let env = BTreeMap::from([("HOME".into(), t.path().display().to_string())]);
        let error = check_source_settings(&env).unwrap_err();
        assert_eq!(
            error.outcome,
            CliOutcome::Safety {
                tool_tripwire: false
            }
        );
        assert!(error.message.contains("Check again"));
    }
    #[test]
    fn agy_requires_cli_account_and_quota_evidence() {
        assert!(check_status("Signed in as test@example.com (Google OAuth).").is_ok());
        assert_eq!(
            check_status("Signed in as test@example.com (Antigravity Starter Quota).")
                .unwrap_err()
                .outcome,
            CliOutcome::UnsupportedAccount
        );
        assert!(
            check_usage(
                include_str!("../../tests/fixtures/cli/agy/1.5.30/usage.json"),
                None
            )
            .is_ok()
        );
        assert!(check_usage(r#"{"status":"SUCCESS"}"#, None).is_err());
    }
    #[test]
    fn agy_diagnostics_ignore_descriptions_and_classify_capacity() {
        for text in [
            "Documentation about credits and quota",
            "Quota guide",
            r#"{"status":"ERROR","description":"Quota usage","error":"unavailable"}"#,
        ] {
            assert_eq!(diagnostic(text), None);
        }
        assert_eq!(
            diagnostic(r#"{"error":{"code":"CAPACITY_EXHAUSTED"}}"#),
            Some(CliOutcome::Capacity)
        );
        assert!(!super::super::health::retryable(&CliOutcome::Capacity));
    }
    #[test]
    fn agy_default_and_owned_policy_cannot_enable_credits_or_api_billing() {
        let a = model_args(None, Duration::from_secs(999)).unwrap();
        assert!(a.windows(2).any(|p| p == ["--model", DEFAULT_MODEL]));
        assert!(a.windows(2).any(|p| p == ["--print-timeout", "240s"]));
        let p: serde_json::Value = serde_json::from_str(PROFILE).unwrap();
        assert_eq!(p["useG1Credits"], false);
        assert_eq!(p["modelProvider"], "");
        assert_eq!(p["permissions"]["allow"], serde_json::json!([]));
        let text = "/command\nquoted \" prompt";
        let v: serde_json::Value = serde_json::from_str(input(text).trim()).unwrap();
        assert_eq!(v["message"]["content"], text);
    }
}
