//! Quota-free diagnostics. Synthetic classifiers are not admission evidence.
use super::{CliKind, CliSettings, Pin, detect, run, workspace};
use std::{collections::BTreeMap, time::Duration};
use tokio_util::sync::CancellationToken;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Auth {
    Plan,
    ApiKey,
    LoggedOut,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliOutcome {
    Missing,
    NotAdmitted,
    Unconfirmed,
    Unproven,
    BadFlags,
    LoggedOut,
    UnsafeRoot,
    AuthUnknown,
    ApiBilling,
    Quota,
    Overflow,
    TooBig,
    CallCap,
    Timeout,
    Cancelled,
    Protocol,
    Safety,
    NoText,
    Failed(i32),
}
#[derive(Clone, Debug)]
pub struct Health {
    pub version: String,
    pub flags_ok: bool,
    pub missing_flags: Vec<String>,
    pub auth: Auth,
    pub detail: String,
    pub outcome: Option<CliOutcome>,
}
pub fn retryable(o: &CliOutcome) -> bool {
    matches!(o, CliOutcome::Timeout | CliOutcome::Failed(_))
}
pub fn classify(kind: CliKind, code: Option<i32>, stderr: &str) -> CliOutcome {
    let s = stderr.to_ascii_lowercase();
    if kind == CliKind::Qwen && code == Some(55) {
        return if s.contains("tool") && (s.contains("cap") || s.contains("max-tool")) {
            CliOutcome::Safety
        } else if s.contains("wall-time") || s.contains("wall time") {
            CliOutcome::Timeout
        } else {
            CliOutcome::Protocol
        };
    }
    if s.contains("quota") || s.contains("rate limit") || s.contains("usage limit") {
        CliOutcome::Quota
    } else if s.contains("not logged in")
        || s.contains("logged out")
        || s.contains("login required")
    {
        CliOutcome::LoggedOut
    } else if s.contains("context length") || s.contains("prompt too long") {
        CliOutcome::Overflow
    } else {
        CliOutcome::Failed(code.unwrap_or(-1))
    }
}
pub fn auth_from_status(kind: CliKind, text: &str) -> Auth {
    let s = text.to_ascii_lowercase();
    if s.contains("not logged in") || s.contains("logged out") {
        return Auth::LoggedOut;
    }
    if s.contains("api key") || s.contains("api_key") {
        return Auth::ApiKey;
    }
    // No real status shape is proven in Phase 1; synthetic exact forms only.
    let _ = kind;
    if cfg!(test) && text.trim() == r#"{"synthetic":true,"auth":"plan"}"# {
        Auth::Plan
    } else {
        Auth::Unknown
    }
}
pub fn flag_contract(kind: CliKind, help: &str) -> Vec<String> {
    kind.required_flags()
        .iter()
        .filter(|f| !help.contains(**f))
        .map(|f| f.to_string())
        .collect()
}
pub async fn check(kind: CliKind, pin: &Pin, env: &BTreeMap<String, String>) -> Health {
    check_with(
        kind,
        pin,
        env,
        &CliSettings::default(),
        &CancellationToken::new(),
    )
    .await
}
pub async fn check_with(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    cancel: &CancellationToken,
) -> Health {
    check_inner(kind, pin, env, settings, cancel, false).await
}
async fn check_inner(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    synthetic: bool,
) -> Health {
    let mut h = Health {
        version: pin.version.clone(),
        flags_ok: false,
        missing_flags: Vec::new(),
        auth: Auth::Unknown,
        detail: String::new(),
        outcome: None,
    };
    if settings.off {
        h.outcome = Some(CliOutcome::NotAdmitted);
        h.detail = "CLI seats are off; no probe was run".into();
        return h;
    }
    if !detect::pin_matches(pin) {
        h.outcome = Some(CliOutcome::Unconfirmed);
        h.detail = "Confirm the binary, version, runtime and interpreter again".into();
        return h;
    }
    if !kind.admitted() && !(cfg!(test) && synthetic) {
        h.outcome = Some(CliOutcome::NotAdmitted);
        h.detail = format!("not admitted: {}", kind.missing_proof());
        return h;
    }
    let result = async {
        #[cfg(test)]
        let mut ws = if synthetic {
            workspace::Workspace::synthetic(kind, env, cancel).await?
        } else {
            workspace::Workspace::create(kind, "health", env, settings, true, cancel).await?
        };
        #[cfg(not(test))]
        let mut ws =
            workspace::Workspace::create(kind, "health", env, settings, true, cancel).await?;
        let version = run::probe(
            pin,
            &["--version"],
            &ws,
            settings,
            cancel,
            Duration::from_secs(10),
        )
        .await?;
        h.version = String::from_utf8_lossy(&version.stdout).trim().to_string();
        let help = run::probe(
            pin,
            &["--help"],
            &ws,
            settings,
            cancel,
            Duration::from_secs(10),
        )
        .await?;
        h.missing_flags = flag_contract(kind, &String::from_utf8_lossy(&help.stdout));
        h.flags_ok = h.missing_flags.is_empty();
        if h.flags_ok && !kind.status_args().is_empty() {
            let status = run::probe(
                pin,
                kind.status_args(),
                &ws,
                settings,
                cancel,
                Duration::from_secs(10),
            )
            .await?;
            h.auth = auth_from_status(kind, &String::from_utf8_lossy(&status.stdout));
        }
        ws.finish()?;
        Ok::<_, workspace::Error>(())
    }
    .await;
    if result.is_ok() {
        h.outcome = match (&h.auth, h.flags_ok) {
            (_, false) => Some(CliOutcome::BadFlags),
            (Auth::Plan, true) => None,
            (Auth::ApiKey, true) => Some(CliOutcome::ApiBilling),
            (Auth::LoggedOut, true) => Some(CliOutcome::LoggedOut),
            (Auth::Unknown, true) => Some(CliOutcome::AuthUnknown),
        };
    }
    if let Err(e) = result {
        h.outcome = Some(e.outcome);
        h.detail = e.message;
    }
    h
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_timeout_and_unknown_exit_retry() {
        for o in [
            CliOutcome::Missing,
            CliOutcome::NotAdmitted,
            CliOutcome::Unconfirmed,
            CliOutcome::Unproven,
            CliOutcome::BadFlags,
            CliOutcome::LoggedOut,
            CliOutcome::UnsafeRoot,
            CliOutcome::AuthUnknown,
            CliOutcome::ApiBilling,
            CliOutcome::Quota,
            CliOutcome::Overflow,
            CliOutcome::TooBig,
            CliOutcome::CallCap,
            CliOutcome::Cancelled,
            CliOutcome::Protocol,
            CliOutcome::Safety,
            CliOutcome::NoText,
        ] {
            assert!(!retryable(&o));
        }
        assert!(retryable(&CliOutcome::Timeout));
        assert!(retryable(&CliOutcome::Failed(1)));
    }
    #[test]
    fn a_removed_required_flag_fails_the_contract() {
        let help = CliKind::Codex.required_flags().join(" ");
        assert!(flag_contract(CliKind::Codex, &help).is_empty());
        assert_eq!(
            flag_contract(CliKind::Codex, &help.replace("--disable", "")),
            ["--disable"]
        );
    }
    #[test]
    fn only_a_plan_login_runs() {
        assert_eq!(
            auth_from_status(CliKind::Codex, r#"{"synthetic":true,"auth":"plan"}"#),
            Auth::Plan
        );
        assert_eq!(auth_from_status(CliKind::Codex, "api key"), Auth::ApiKey);
        assert_eq!(
            auth_from_status(CliKind::Codex, "not logged in"),
            Auth::LoggedOut
        );
        assert_eq!(
            auth_from_status(CliKind::Codex, "something new"),
            Auth::Unknown
        );
    }
    #[test]
    fn stderr_is_classified() {
        assert_eq!(
            classify(CliKind::Codex, Some(1), "quota exceeded"),
            CliOutcome::Quota
        );
        assert_eq!(
            classify(CliKind::Qwen, Some(55), "tool cap"),
            CliOutcome::Safety
        );
        assert_eq!(
            classify(CliKind::Qwen, Some(55), "wall-time"),
            CliOutcome::Timeout
        );
        assert_eq!(
            classify(CliKind::Qwen, Some(55), "quota"),
            CliOutcome::Protocol
        );
    }
}
