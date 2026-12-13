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
        .filter(|f| {
            !help
                .split(|c: char| c.is_whitespace() || matches!(c, ',' | '[' | ']' | '=' | '<'))
                .any(|word| word == **f)
        })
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
        let ws = if synthetic {
            workspace::Workspace::synthetic(kind, env, cancel).await?
        } else {
            workspace::Workspace::create(kind, "health", env, settings, true, cancel).await?
        };
        #[cfg(not(test))]
        let ws = workspace::Workspace::create(kind, "health", env, settings, true, cancel).await?;
        let ws = std::sync::Arc::new(ws);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        let version = run::probe(
            pin,
            &["--version"],
            &ws,
            settings,
            cancel,
            deadline.saturating_duration_since(tokio::time::Instant::now()),
        )
        .await?;
        h.version = String::from_utf8_lossy(&version.stdout).trim().to_string();
        if !version.status.success() || h.version != pin.version {
            return Err(workspace::Error::new(
                CliOutcome::Unconfirmed,
                "CLI version changed; confirm again",
            ));
        }
        let help = run::probe(
            pin,
            &["--help"],
            &ws,
            settings,
            cancel,
            deadline.saturating_duration_since(tokio::time::Instant::now()),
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
                deadline.saturating_duration_since(tokio::time::Instant::now()),
            )
            .await?;
            h.auth = auth_from_status(kind, &String::from_utf8_lossy(&status.stdout));
        }
        workspace::Workspace::finish_shared(ws)?;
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
        h.outcome = Some(if e.outcome == CliOutcome::Timeout {
            CliOutcome::AuthUnknown
        } else {
            e.outcome
        });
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

#[cfg(all(test, unix))]
mod synthetic_tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};
    fn fixture(status: &str) -> (tempfile::TempDir, Pin, BTreeMap<String, String>) {
        let t = tempfile::tempdir().unwrap();
        let bin = t.path().join("fake-cli");
        let trace = t.path().join("trace");
        let help = CliKind::Codex.required_flags().join(" ");
        fs::write(&bin,format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$1\" in\n--version) echo fake-1;;\n--help) echo '{}';;\nlogin) {};;\nesac\n",trace.display(),help,status)).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        let interp = fs::canonicalize("/bin/sh").unwrap();
        let p = Pin {
            sha256: detect::hash(&bin).unwrap(),
            bin,
            version: "fake-1".into(),
            runtime_sha256: None,
            interp_sha256: detect::hash(&interp),
            interp: Some(interp),
        };
        let home = t.path().join("home");
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::write(home.join(".codex/auth.json"), "synthetic-login").unwrap();
        let e = [
            ("HOME".into(), home.display().to_string()),
            ("XDG_RUNTIME_DIR".into(), t.path().display().to_string()),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
        ]
        .into();
        (t, p, e)
    }
    #[tokio::test]
    async fn synthetic_health_checks_flags_auth_and_probe_argv() {
        for (status, want) in [
            ("echo 'not logged in'", Some(CliOutcome::LoggedOut)),
            ("echo 'api key'", Some(CliOutcome::ApiBilling)),
            ("echo 'unknown account'", Some(CliOutcome::AuthUnknown)),
            ("echo '{\"synthetic\":true,\"auth\":\"plan\"}'", None),
        ] {
            let (t, p, e) = fixture(status);
            let h = check_inner(
                CliKind::Codex,
                &p,
                &e,
                &CliSettings::default(),
                &CancellationToken::new(),
                true,
            )
            .await;
            assert_eq!(h.outcome, want, "{h:?}");
            assert!(h.flags_ok);
            let trace = fs::read_to_string(t.path().join("trace")).unwrap();
            assert_eq!(trace, "--version\n--help\nlogin status\n");
            assert_eq!(
                fs::read(t.path().join("home/.codex/auth.json")).unwrap(),
                b"synthetic-login"
            );
        }
    }
    #[tokio::test]
    async fn missing_login_and_unsafe_root_have_distinct_outcomes() {
        let (t, p, e) = fixture("echo unknown");
        fs::remove_file(t.path().join("home/.codex/auth.json")).unwrap();
        let h = check_inner(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
            true,
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::LoggedOut));
        assert!(h.detail.contains("codex login"));
        assert!(!h.detail.contains("workspace"));
        assert!(!t.path().join("trace").exists());
        fs::write(t.path().join("AGENTS.md"), "marker").unwrap();
        let h = check_inner(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
            true,
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::UnsafeRoot));
        assert!(h.detail.contains("AGENTS.md"));
    }
    #[tokio::test]
    async fn a_hanging_probe_times_out() {
        let (t, p, e) = fixture("sleep 60");
        let start = std::time::Instant::now();
        let h = check_inner(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
            true,
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::AuthUnknown));
        assert!(start.elapsed() < Duration::from_secs(11));
        assert_eq!(fs::read_dir(t.path().join("squad-cli")).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn missing_pin_fields_are_unconfirmed() {
        let (_t, p, e) = fixture("echo unknown");
        for which in 0..3 {
            let mut p = p.clone();
            match which {
                0 => p.version.clear(),
                1 => p.interp = None,
                _ => p.interp_sha256 = None,
            }
            let h = check(CliKind::Codex, &p, &e).await;
            assert_eq!(h.outcome, Some(CliOutcome::Unconfirmed));
        }
    }
    #[test]
    fn io_error_has_workspace_message_only() {
        let e = workspace::Error::io(std::io::Error::other("synthetic"));
        assert!(e.message.contains("could not create a private workspace"));
        assert_ne!(e.outcome, CliOutcome::UnsafeRoot);
        let _: PathBuf = "/tmp".into();
    }
}
