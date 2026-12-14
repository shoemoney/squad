//! Antigravity personal-account seats. OAuth bytes only enter the agy runtime;
//! this module deliberately has no HTTP client or token parser.
use super::{
    CliSettings, Pin,
    health::{Auth, CliOutcome},
    run,
    workspace::{Error, Workspace},
};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc, time::Duration};
use tokio_util::sync::CancellationToken;

pub const DEFAULT_MODEL: &str = "gemini-4-hydrogen-medium";
pub const PROFILE: &str = include_str!("profiles/agy.json");
pub const STAGE_POLICY: &str = "Antigravity CLI is offered for writers only. Attacks, combine and ruling use the configured OpenRouter models, with explicit price approval even in YOLO. AI-credit overages stay disabled.";

pub fn model_args(model: Option<&str>, budget: Duration) -> Result<Vec<String>, String> {
    let model = model.unwrap_or(DEFAULT_MODEL);
    if !super::kinds::valid_model(model)
        || !(model.starts_with("gemini-4-") || model.starts_with("claude-"))
    {
        return Err("Choose an agy Gemini 4 model (recommended), an explicitly selected Claude model, or Back".into());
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
        format!("{}s", budget.as_secs().clamp(1, 240)),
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
    let home = source_home(env)
        .ok_or_else(|| Error::new(CliOutcome::LoggedOut, "Sign in once with agy login"))?;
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
                CliOutcome::Safety,
                "Cannot inspect agy billing settings; keep OpenRouter (recommended), repair settings.json, or Back",
            ));
        }
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
    {
        return Err(Error::new(
            CliOutcome::Safety,
            "agy billing settings must be a bounded regular file; keep OpenRouter (recommended), repair settings.json, or Back",
        ));
    }
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::new(CliOutcome::Safety, "Cannot read agy billing settings"))?;
    if bytes.len() > 1024 * 1024 {
        return Err(Error::new(
            CliOutcome::Safety,
            "agy billing settings exceeded their size cap",
        ));
    }
    let v: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
        Error::new(
            CliOutcome::Safety,
            "Invalid agy settings.json; keep OpenRouter (recommended), repair it, or Back",
        )
    })?;
    if v.get("modelProvider")
        .is_some_and(|p| p.as_str() != Some(""))
    {
        return Err(Error::new(
            CliOutcome::ApiBilling,
            "Antigravity modelProvider selects BYO API-key billing. Sign in with agy login (recommended), keep OpenRouter, or Back",
        ));
    }
    Ok(())
}
pub(super) fn diagnostic(text: &str) -> Option<CliOutcome> {
    let s = text.to_ascii_lowercase();
    if [
        "starter quota",
        "workspace account",
        "business account",
        "enterprise account",
    ]
    .iter()
    .any(|p| s.contains(p))
    {
        return Some(CliOutcome::UnsupportedAccount);
    }
    if [
        "overage",
        "ai credits",
        "ai-credit",
        "credits",
        "credits required",
        "credits charged",
        "useg1credits",
        "resource_exhausted",
        "capacity_exhausted",
        "capacity exhausted",
        "prefill_queue_overloaded",
        "too many requests",
        "quota",
        "rate limit",
        "usage limit",
    ]
    .iter()
    .any(|p| s.contains(p))
    {
        return Some(CliOutcome::Quota);
    }
    if [
        "not signed in",
        "please sign in",
        "auth expired",
        "token expired",
        "credentials expired",
        "invalid_grant",
        "unauthenticated",
        "login required",
        "authentication expired",
    ]
    .iter()
    .any(|p| s.contains(p))
    {
        return Some(CliOutcome::LoggedOut);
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
            "Antigravity login is unavailable for this seat. Keep OpenRouter (recommended), sign in with a personal Google account using agy login, or Back",
        ));
    }
    if auth(text) != Auth::Plan {
        return Err(Error::new(
            CliOutcome::AuthUnknown,
            "agy did not confirm personal Google OAuth. Keep OpenRouter (recommended), sign in once with agy login, or Back",
        ));
    }
    Ok(())
}
pub(super) fn check_usage(text: &str) -> Result<(), Error> {
    let v:serde_json::Value=serde_json::from_str(text).map_err(|_|Error::new(CliOutcome::AuthUnknown,"agy usage returned an unknown account shape; keep OpenRouter (recommended), check agy usage, or Back"))?;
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
            "Antigravity starter/Workspace quota is unsupported. Keep OpenRouter (recommended), use a personal Google account with agy login, or Back",
        ));
    }
    let buckets = v["command"]["data"]["groups"]
        .as_array()
        .and_then(|g| g.iter().find(|g| g["name"] == "Gemini Models"))
        .and_then(|g| g["buckets"].as_array());
    if !buckets.is_some_and(|b| {
        b.iter().any(|b| {
            b["window"] == "weekly"
                && b["remaining_fraction"]
                    .as_f64()
                    .is_some_and(|f| (0.0..=1.0).contains(&f))
        })
    }) {
        return Err(Error::new(
            CliOutcome::UnsupportedAccount,
            "agy did not confirm personal weekly plan quota. Keep OpenRouter (recommended), use a personal Google account with agy login, or Back",
        ));
    }
    if buckets.is_some_and(|b| {
        b.iter()
            .any(|b| b["remaining_fraction"].as_f64().is_some_and(|f| f <= 0.0))
    }) {
        return Err(Error::new(
            CliOutcome::Quota,
            "Antigravity plan quota is exhausted; AI credits remain disabled. Keep OpenRouter (recommended), wait for reset, or Back",
        ));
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
            "agy login status failed. Keep OpenRouter (recommended), sign in once with agy login, or Back",
        ));
    }
    check_status(&String::from_utf8_lossy(&status.stdout))?;
    check_quota(pin, ws, settings, cancel, deadline).await
}
pub(super) async fn check_quota(
    pin: &Pin,
    ws: &Arc<Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    deadline: tokio::time::Instant,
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
    check_usage(&String::from_utf8_lossy(&usage.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(check_usage(r#"{"status":"SUCCESS","command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"window":"weekly","remaining_fraction":1}]}]}}}"#).is_ok());
        assert!(check_usage(r#"{"status":"SUCCESS"}"#).is_err());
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
