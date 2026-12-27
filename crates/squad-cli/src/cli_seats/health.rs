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
    UnsupportedAccount,
    Quota,
    Capacity,
    Overflow,
    TooBig,
    CallCap,
    CallsOff,
    Timeout,
    Cancelled,
    Protocol,
    Safety { tool_tripwire: bool },
    ManagedSettings,
    DoctorUnknown,
    NoText,
    OutputLimit,
    LocalFailure,
    Failed(i32),
}
#[cfg(test)]
pub(crate) fn all_test_outcomes() -> Vec<CliOutcome> {
    use CliOutcome::*;
    vec![
        Missing,
        NotAdmitted,
        Unconfirmed,
        Unproven,
        BadFlags,
        LoggedOut,
        UnsafeRoot,
        AuthUnknown,
        ApiBilling,
        UnsupportedAccount,
        Quota,
        Capacity,
        Overflow,
        TooBig,
        CallCap,
        CallsOff,
        Timeout,
        Cancelled,
        Protocol,
        Safety {
            tool_tripwire: false,
        },
        Safety {
            tool_tripwire: true,
        },
        ManagedSettings,
        DoctorUnknown,
        NoText,
        OutputLimit,
        LocalFailure,
        Failed(1),
        Failed(0),
        Failed(-1),
    ]
}
impl CliOutcome {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Missing => "CLI not found",
            Self::NotAdmitted => "not admitted",
            Self::Unconfirmed => "binary needs confirmation",
            Self::Unproven => "version needs proof",
            Self::BadFlags => "required flags changed",
            Self::LoggedOut => "not signed in",
            Self::UnsafeRoot => "private workspace refused",
            Self::AuthUnknown => "login type unknown",
            Self::ApiBilling => "API billing detected",
            Self::UnsupportedAccount => "account tier no longer served",
            Self::Capacity => "provider capacity unavailable",
            Self::Quota => "plan quota unavailable",
            Self::Overflow => "prompt refused as too large",
            Self::TooBig => "prompt exceeds CLI limits",
            Self::CallsOff => "CLI calls turned off",
            Self::CallCap => "daily CLI call cap reached",
            Self::Timeout => "CLI timed out",
            Self::Cancelled => "cancelled",
            Self::Protocol => "answer format not recognized",
            Self::ManagedSettings => "admin-managed settings applied",
            Self::DoctorUnknown => "managed-settings check inconclusive",
            Self::Safety { .. } => "isolation or execution safety refused; answer discarded",
            Self::NoText => "empty answer",
            Self::OutputLimit => "answer hit the model output limit",
            Self::LocalFailure => "local operation failed",
            Self::Failed(_) => "CLI exited unsuccessfully",
        }
    }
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
/// Process-local quota-free health cache. Integrity and workspace checks still
/// run at use time; configuration reload, recheck and call failure clear entries.
/// One entry per kind and model: the answer for one model says nothing about another.
#[derive(Default)]
pub(crate) struct Cache(BTreeMap<(CliKind, Option<String>), (Pin, std::time::Instant, Health)>);
impl Cache {
    pub(crate) fn get(&self, kind: CliKind, pin: &Pin, model: Option<&str>) -> Option<Health> {
        self.get_at(kind, pin, model, std::time::Instant::now())
    }
    fn get_at(
        &self,
        kind: CliKind,
        pin: &Pin,
        model: Option<&str>,
        now: std::time::Instant,
    ) -> Option<Health> {
        self.0
            .get(&(kind, model.map(str::to_owned)))
            .filter(|(p, at, _)| {
                p == pin && now.saturating_duration_since(*at) < Duration::from_secs(300)
            })
            .map(|(_, _, h)| h.clone())
    }
    pub(crate) fn insert(&mut self, kind: CliKind, pin: Pin, model: Option<String>, h: Health) {
        self.0
            .insert((kind, model), (pin, std::time::Instant::now(), h));
    }
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
    pub(crate) fn remove(&mut self, kind: &CliKind) {
        self.0.retain(|(k, _), _| k != kind);
    }
}
pub fn retryable(o: &CliOutcome) -> bool {
    matches!(o, CliOutcome::Timeout | CliOutcome::Failed(_))
}
pub fn retryable_for(kind: CliKind, outcome: &CliOutcome) -> bool {
    // No captured transient agy failure is qualified for an automatic retry.
    kind != CliKind::Antigravity && retryable(outcome)
}
pub fn classify(kind: CliKind, code: Option<i32>, stderr: &str) -> CliOutcome {
    let s = stderr.to_ascii_lowercase();
    if kind == CliKind::Antigravity {
        if code == Some(2) {
            return CliOutcome::Protocol;
        }
        if let Some(outcome) = super::antigravity::diagnostic(stderr) {
            return outcome;
        }
    }
    if kind == CliKind::Codex {
        if s.contains("401 unauthorized") || s.contains("sign in again") {
            return CliOutcome::LoggedOut;
        }
        if s.contains("out of room in the model's context window") {
            return CliOutcome::Overflow;
        }
    }
    if kind == CliKind::Claude
        && (s.contains("rate_limit_error")
            || s.contains("you've hit your limit")
            || stderr.lines().any(|line| {
                serde_json::from_str::<serde_json::Value>(line)
                    .ok()
                    .is_some_and(|v| {
                        v["type"] == "rate_limit_event"
                            && v["rate_limit_info"]["status"] == "rejected"
                    })
            }))
    {
        return CliOutcome::Quota;
    }
    if kind == CliKind::Qwen && code == Some(55) {
        // Wording from the pinned 0.29.10 bundle (FatalBudgetExceededError):
        //   Run aborted: tool-call budget of N exceeded (--max-tool-calls); observed M.
        //   Run aborted: wall-clock budget of Ns exceeded (--max-wall-time).
        // Never quota: a budget abort says nothing about the plan.
        return if s.contains("tool-call budget") && s.contains("(--max-tool-calls)") {
            CliOutcome::Safety {
                tool_tripwire: false,
            }
        } else if s.contains("wall-clock budget") && s.contains("(--max-wall-time)") {
            CliOutcome::Timeout
        } else {
            CliOutcome::Protocol
        };
    }
    if kind == CliKind::Qwen
        && (s.contains("invalidapikey")
            || s.contains("invalid api-key")
            || s.contains("incorrect api key")
            || s.contains("no api-key provided")
            || s.contains("accessdenied.unpurchased"))
    {
        // Token Plan: a rejected key, an expired subscription or a model the plan lacks.
        return CliOutcome::LoggedOut;
    }
    if kind == CliKind::Gemini
        && (s.contains("resource_exhausted")
            || s.contains("exhausted your capacity")
            || s.contains("too many requests"))
    {
        return CliOutcome::Quota;
    }
    if !matches!(kind, CliKind::Qwen | CliKind::Antigravity)
        && (s.contains("quota") || s.contains("rate limit") || s.contains("usage limit"))
    {
        CliOutcome::Quota
    } else if s.contains("not logged in")
        || s.contains("logged out")
        || s.contains("login required")
        || s.contains("manual authorization is required")
        || s.contains("no auth type is selected")
    {
        CliOutcome::LoggedOut
    } else if s.contains("context length") || s.contains("prompt too long") {
        CliOutcome::Overflow
    } else {
        CliOutcome::Failed(code.unwrap_or(-1))
    }
}
fn both_streams(output: &std::process::Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}
pub fn auth_from_status(kind: CliKind, text: &str) -> Auth {
    if kind == CliKind::Codex && text.lines().any(|l| l.trim() == "Logged in using ChatGPT") {
        return Auth::Plan;
    }
    if kind == CliKind::Antigravity {
        return super::antigravity::auth(text);
    }
    if kind == CliKind::Claude {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
            return Auth::Unknown;
        };
        return if v["loggedIn"] == false {
            Auth::LoggedOut
        } else if v["loggedIn"] == true
            && v["authMethod"] == "oauth_token"
            && v["apiProvider"] == "firstParty"
            && v["forcedLoginMethod"] == "claudeai"
        {
            Auth::Plan
        } else {
            Auth::Unknown
        };
    }
    // Gemini's status probe is `--list-models`, which authenticates before it
    // lists. The owned profile enforces oauth-personal and the child env has no
    // API key variable, so a listing can only come from the copied plan login.
    if kind == CliKind::Gemini {
        if text.starts_with("Available Gemini Models:") {
            return Auth::Plan;
        }
        // The logged-out message names GEMINI_API_KEY; it is not API billing.
        if text.contains("Manual authorization is required") {
            return Auth::LoggedOut;
        }
    }
    let s = text.to_ascii_lowercase();
    if s.contains("not logged in") || s.contains("logged out") {
        return Auth::LoggedOut;
    }
    if s.contains("api key") || s.contains("api_key") {
        return Auth::ApiKey;
    }
    // Other kinds have no admitted plan-login status shape.
    let _ = kind;
    Auth::Unknown
}

/// Usage alone does not prove billing: bind it to the private OAuth copy.
pub(super) fn muse_auth(stdout: &[u8], oauth: bool) -> Auth {
    let plan=oauth && serde_json::from_slice::<serde_json::Value>(stdout).ok().is_some_and(|v| {
        v.pointer("/allowance/tier").and_then(serde_json::Value::as_str)==Some("Muse Code Power Usage")
        // The authenticated subscription endpoint reports an empty allowance
        // before first use in a fresh window. This exact recorded response is
        // distinct from an absent/failed/unknown subscription response.
        || (v["schemaVersion"]==1 && v.get("allowance").is_some_and(serde_json::Value::is_null) && v["reason"]=="server_sent_no_usage")
    });
    if plan { Auth::Plan } else { Auth::Unknown }
}

#[cfg(test)]
mod admitted_outcome_fixtures {
    use super::*;
    #[test]
    fn muse_logged_out_and_quota_fixtures_are_terminal() {
        for (text, outcome) in [
            (
                include_str!("../../tests/fixtures/cli/muse/1.4.28-R10562.1/logged-out.txt"),
                CliOutcome::LoggedOut,
            ),
            (
                include_str!("../../tests/fixtures/cli/muse/1.4.28-R10562.1/quota-synthetic.txt"),
                CliOutcome::Quota,
            ),
        ] {
            let got = classify(CliKind::Muse, Some(1), text);
            assert_eq!(got, outcome);
            assert!(!retryable(&got));
        }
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
pub async fn check(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
) -> Health {
    check_with(kind, pin, env, settings, &CancellationToken::new()).await
}
pub async fn check_with(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    cancel: &CancellationToken,
) -> Health {
    check_cached(
        kind,
        pin,
        env,
        settings,
        cancel,
        &detect::HashCache::default(),
    )
    .await
}
pub(crate) async fn check_cached(
    kind: CliKind,
    pin: &Pin,
    env: &BTreeMap<String, String>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    cache: &detect::HashCache,
) -> Health {
    check_inner(
        kind,
        pin,
        settings,
        cancel,
        || workspace::Workspace::create(kind, "health", env, settings, true, cancel),
        auth_from_status,
        super::admitted(kind, settings),
        cache,
    )
    .await
}
#[allow(clippy::too_many_arguments)]
async fn check_inner<F, Fut>(
    kind: CliKind,
    pin: &Pin,
    settings: &CliSettings,
    cancel: &CancellationToken,
    make_workspace: F,
    classify_auth: fn(CliKind, &str) -> Auth,
    admitted: bool,
    cache: &detect::HashCache,
) -> Health
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<workspace::Workspace, workspace::Error>>,
{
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
    let Some(integrity) = detect::Integrity::check_cached(kind, pin, cache).await else {
        h.outcome = Some(
            if matches!(
                kind,
                CliKind::Claude
                    | CliKind::Codex
                    | CliKind::Gemini
                    | CliKind::Antigravity
                    | CliKind::Qwen
            ) && !pin.bin.exists()
            {
                CliOutcome::Missing
            } else {
                CliOutcome::Unconfirmed
            },
        );
        h.detail = "Unconfirmed: a binary, version, runtime or interpreter pin is missing, changed or unreadable. Next: repair the installation if needed and confirm again".into();
        if h.outcome == Some(CliOutcome::Missing) {
            h.detail = if kind == CliKind::Claude {
                super::recovery::detail(&CliOutcome::Missing, cfg!(target_os = "linux")).into()
            } else {
                format!(
                    "The {} binary is missing at {}. Keep OpenRouter (recommended), install it and enter its path, or Back.",
                    kind.bin_name(),
                    pin.bin.display()
                )
            };
        }
        return h;
    };
    if !admitted {
        h.outcome = Some(CliOutcome::NotAdmitted);
        h.detail = format!("not admitted: {}", kind.missing_proof());
        return h;
    }
    if (kind == CliKind::Antigravity || (kind == CliKind::Codex && settings.codex_rules()))
        && !super::prove::version_is_proven(kind, pin, settings)
    {
        h.outcome = Some(CliOutcome::Unproven);
        h.detail = if kind == CliKind::Codex {
            super::codex::reinstall_guidance()
        } else {
            super::antigravity::reinstall_guidance()
        };
        return h;
    }
    let result = async {
        let mut ws = make_workspace().await?;
        ws.reuse_doctor = true;
        let ws = std::sync::Arc::new(ws);
        let probes = async {
            let deadline = tokio::time::Instant::now()
                + Duration::from_secs(if kind == CliKind::Claude { 45 } else if kind == CliKind::Antigravity { 30 } else { 10 });
            let version = run::probe_checked(
                pin,
                &["--version"],
                &ws,
                settings,
                cancel,
                deadline.saturating_duration_since(tokio::time::Instant::now()),
                integrity.clone(),
            )
            .await?;
            h.version = String::from_utf8_lossy(&version.stdout).trim().to_string();
            if !version.status.success() || h.version != pin.version {
                return Err(workspace::Error::new(
                    CliOutcome::Unconfirmed,
                    "CLI version changed; confirm again",
                ));
            }
            let help = run::probe_checked(
                pin,
                // Codex's model flags belong to exec, not the top-level command.
                if kind == CliKind::Codex && settings.codex_rules() {
                    &["exec", "--help"]
                } else {
                    &["--help"]
                },
                &ws,
                settings,
                cancel,
                deadline.saturating_duration_since(tokio::time::Instant::now()),
                integrity.clone(),
            )
            .await?;
            if !help.status.success() {
                return Err(workspace::Error::new(
                    classify(
                        kind,
                        help.status.code(),
                        &String::from_utf8_lossy(&help.stderr),
                    ),
                    "CLI --help failed",
                ));
            }
            let help_text = if kind == CliKind::Antigravity {
                format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&help.stdout),
                    String::from_utf8_lossy(&help.stderr),
                )
            } else {
                String::from_utf8_lossy(&help.stdout).into_owned()
            };
            h.missing_flags = flag_contract(kind, &help_text);
            h.flags_ok = h.missing_flags.is_empty();
            if h.flags_ok && !kind.status_args().is_empty() {
                // --list-models loads account-controlled MCP configuration too. Check
                // the private login before starting that authenticated process.
                // With no copied login, retain the probe's logged-out classification.
                if kind == CliKind::Gemini && ws.home.join(".gemini/oauth_creds.json").is_file() {
                    let account = super::gemini_account::check(&ws.home, pin, settings, cancel,
                        tokio::time::Instant::now() + Duration::from_secs(30)).await?;
                    h.detail = format!("Google tier: {}; paid tier: {}; workspace: {}; restrictive admin controls: {}",
                        account.tier, account.paid_tier.as_deref().unwrap_or("none"), yes_no(account.workspace), present_absent(account.restrict_only_controls));
                }
                let status = run::probe_checked(
                    pin,
                    kind.status_args(),
                    &ws,
                    settings,
                    cancel,
                    if kind == CliKind::Gemini {
                        Duration::from_secs(10)
                    } else {
                        deadline.saturating_duration_since(tokio::time::Instant::now())
                    },
                    integrity.clone(),
                )
                .await?;
                if !status.status.success() {
                    return Err(workspace::Error::new(
                        classify(
                            kind,
                            status.status.code(),
                            &if kind == CliKind::Codex {
                                both_streams(&status)
                            } else {
                                String::from_utf8_lossy(&status.stderr).into_owned()
                            },
                        ),
                        "CLI login-status probe failed",
                    ));
                }
                if kind == CliKind::Antigravity {
                    super::antigravity::check_status(&String::from_utf8_lossy(&status.stdout))?;
                    super::antigravity::check_quota(
                        pin, &ws, settings, cancel,
                        tokio::time::Instant::now() + Duration::from_secs(30),
                        settings.models.get(&kind).map(String::as_str),
                    ).await?;
                    super::antigravity::check_model(pin, &ws, settings, cancel,
                        tokio::time::Instant::now() + Duration::from_secs(30),
                        settings.models.get(&kind).map(String::as_str)).await?;
                    h.detail = "Signed in with Google; weekly and five-hour paid quota available; AI credits off; writers and Blow it up attacks. Tested with a personal Ultra account; other account types have not been tested.".into();
                }
                h.auth = if kind == CliKind::Muse && ws.muse_api_key() {
                    Auth::ApiKey
                } else if kind == CliKind::Muse {
                    muse_auth(&status.stdout, ws.muse_oauth())
                } else if kind == CliKind::Codex {
                    // `codex login status` reports on stderr, warnings on either stream.
                    classify_auth(kind, &both_streams(&status))
                } else {
                    classify_auth(kind, &String::from_utf8_lossy(&status.stdout))
                };
                if kind == CliKind::Codex && settings.codex_rules() && h.auth == Auth::Plan {
                    super::codex::prepare(
                        pin, &ws, settings, cancel,
                        deadline.saturating_duration_since(tokio::time::Instant::now()),
                        integrity.clone(),
                        settings.models.get(&kind).map(String::as_str),
                    ).await?;
                    h.detail = "Signed in with a ChatGPT plan; tools removed from the model catalog; member seat only (PRDs and Blow it up attacks).".into();
                }
            } else if h.flags_ok && kind == CliKind::Qwen {
                // Qwen has no login-status command. Its one admitted route is the
                // inherited Token Plan key (a stored login is never copied), which the
                // workspace already refused to run without; the key itself is judged by
                // the first model call (401, quota and rate-limit wording below).
                h.auth = Auth::Plan;
            }
            Ok::<_, workspace::Error>(())
        }
        .await;
        workspace::combine_finish(probes, workspace::Workspace::finish_shared(ws))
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
    if h.outcome == Some(CliOutcome::ApiBilling) {
        h.detail = "The CLI login uses API-key billing rather than your plan subscription. Squad refuses per-token CLI billing; sign in with your plan or choose OpenRouter.".into();
    }
    if let Err(e) = result {
        h.outcome = Some(e.outcome);
        h.detail = e.message;
    }
    h
}
#[cfg(test)]
mod tests {
    #[test]
    fn claude_limits_are_terminal_even_when_only_stdout_reports_them() {
        for text in [
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected"}}"#,
            "You've hit your limit; resets later",
            "rate_limit_error",
        ] {
            let diagnostic = if text.starts_with('{') {
                run::claude_diagnostic("", text)
            } else {
                run::claude_diagnostic(text, "")
            };
            let outcome = classify(CliKind::Claude, Some(1), &diagnostic);
            assert_eq!(outcome, CliOutcome::Quota);
            assert!(!retryable(&outcome));
        }
        assert_ne!(
            classify(
                CliKind::Claude,
                Some(1),
                r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed"}}"#
            ),
            CliOutcome::Quota
        );
    }
    #[test]
    fn claude_plan_status_requires_inherited_first_party_forced_plan_shape() {
        let fixture = include_str!("../../tests/fixtures/cli/claude/2.1.346/plan-status.json");
        assert_eq!(auth_from_status(CliKind::Claude, fixture), Auth::Plan);
        let value: serde_json::Value = serde_json::from_str(fixture).unwrap();
        for field in ["loggedIn", "authMethod", "apiProvider", "forcedLoginMethod"] {
            let mut changed = value.clone();
            changed.as_object_mut().unwrap().remove(field);
            assert_ne!(
                auth_from_status(CliKind::Claude, &changed.to_string()),
                Auth::Plan,
                "{field}"
            );
        }
        assert_eq!(auth_from_status(CliKind::Claude, "not JSON"), Auth::Unknown);
    }
    #[test]
    fn muse_recorded_fresh_window_requires_oauth_and_exact_subscription_response() {
        let fixture =
            include_bytes!("../../tests/fixtures/cli/muse/1.4.28-R10562.1/fresh-window.json");
        assert_eq!(muse_auth(fixture, true), Auth::Plan);
        assert_eq!(muse_auth(fixture, false), Auth::Unknown);
        let mut value: serde_json::Value = serde_json::from_slice(fixture).unwrap();
        value["reason"] = serde_json::json!("unknown_subscription");
        assert_eq!(muse_auth(value.to_string().as_bytes(), true), Auth::Unknown);
        value["reason"] = serde_json::json!("server_sent_no_usage");
        value["schemaVersion"] = serde_json::json!(2);
        assert_eq!(muse_auth(value.to_string().as_bytes(), true), Auth::Unknown);
        assert_eq!(muse_auth(b"{}", true), Auth::Unknown);
    }
    #[test]
    fn health_cache_expires_at_five_minutes_and_binds_all_pin_fields() {
        let pin = Pin {
            bin: "/synthetic/cli".into(),
            sha256: "bin".into(),
            version: "v1".into(),
            runtime_sha256: Some("runtime".into()),
            interp: Some("/synthetic/interp".into()),
            interp_sha256: Some("interp".into()),
        };
        let h = Health {
            version: "v1".into(),
            flags_ok: true,
            missing_flags: vec![],
            auth: Auth::Plan,
            detail: "cached".into(),
            outcome: None,
        };
        let mut cache = Cache::default();
        cache.insert(CliKind::Muse, pin.clone(), None, h);
        let at = cache.0[&(CliKind::Muse, None)].1;
        assert!(
            cache
                .get_at(CliKind::Muse, &pin, None, at + Duration::from_secs(299))
                .is_some()
        );
        assert!(
            cache
                .get_at(CliKind::Muse, &pin, None, at + Duration::from_secs(300))
                .is_none()
        );
        for field in 0..4 {
            let mut changed = pin.clone();
            match field {
                0 => changed.version = "v2".into(),
                1 => changed.sha256 = "changed".into(),
                2 => changed.runtime_sha256 = Some("changed".into()),
                _ => changed.interp_sha256 = Some("changed".into()),
            };
            assert!(cache.get(CliKind::Muse, &changed, None).is_none());
        }
        // What was learned about one model says nothing about another.
        let h = cache.get(CliKind::Muse, &pin, None).unwrap();
        cache.insert(CliKind::Muse, pin.clone(), Some("a".into()), h);
        assert!(cache.get(CliKind::Muse, &pin, Some("a")).is_some());
        assert!(cache.get(CliKind::Muse, &pin, Some("b")).is_none());
        cache.remove(&CliKind::Muse);
        assert!(cache.get(CliKind::Muse, &pin, None).is_none());
        assert!(cache.get(CliKind::Muse, &pin, Some("a")).is_none());
        cache.clear();
        assert!(cache.get(CliKind::Muse, &pin, None).is_none());
    }
    #[test]
    fn codex_recorded_wording_classifies_auth_and_synthetic_quota() {
        let logged_out = include_str!("../../tests/fixtures/cli/codex/0.177.3/logged-out.txt");
        assert_eq!(
            super::auth_from_status(super::CliKind::Codex, logged_out),
            super::Auth::LoggedOut
        );
        assert_eq!(
            super::classify(super::CliKind::Codex, Some(1), logged_out),
            super::CliOutcome::LoggedOut
        );
        let text = include_str!("../../tests/fixtures/cli/codex/0.177.3/quota.synthetic.txt");
        assert_eq!(
            super::classify(super::CliKind::Codex, Some(1), text),
            super::CliOutcome::Quota
        );
    }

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
            CliOutcome::Capacity,
            CliOutcome::Overflow,
            CliOutcome::TooBig,
            CliOutcome::CallCap,
            CliOutcome::CallsOff,
            CliOutcome::Cancelled,
            CliOutcome::Protocol,
            CliOutcome::Safety {
                tool_tripwire: false,
            },
            CliOutcome::NoText,
            CliOutcome::LocalFailure,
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
            Auth::Unknown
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
        // Exact stderr captured from Qwen 0.29.10 exit 55 runs, plus lookalikes
        // that must not be trusted: a budget abort is never quota.
        let tool = include_str!("../../tests/fixtures/cli/qwen/0.29.10/exit55-tool-cap.txt");
        let wall = include_str!("../../tests/fixtures/cli/qwen/0.29.10/exit55-wall-time.txt");
        for (stderr, outcome) in [
            (
                tool,
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
            ),
            (wall, CliOutcome::Timeout),
            ("quota", CliOutcome::Protocol),
            ("tool cap", CliOutcome::Protocol),
            ("wall-time", CliOutcome::Protocol),
            (
                "Run aborted: wall-clock budget exceeded; your quota is gone",
                CliOutcome::Protocol,
            ),
        ] {
            assert_eq!(
                classify(CliKind::Qwen, Some(55), stderr),
                outcome,
                "{stderr}"
            );
        }
        assert!(retryable(&CliOutcome::Timeout));
        assert!(
            !retryable(&CliOutcome::Safety {
                tool_tripwire: false
            }) && !retryable(&CliOutcome::Protocol)
        );
    }
    #[tokio::test]
    async fn a_missing_gemini_or_qwen_binary_is_reported_as_missing_with_its_path() {
        for kind in [CliKind::Gemini, CliKind::Qwen] {
            let pin = Pin {
                bin: "/hidden/never-installed".into(),
                sha256: "0".into(),
                version: "1".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            };
            let h = check(kind, &pin, &BTreeMap::new(), &CliSettings::default()).await;
            assert_eq!(h.outcome, Some(CliOutcome::Missing), "{kind:?}");
            assert!(h.detail.contains("/hidden/never-installed"), "{}", h.detail);
            assert!(h.detail.contains("Keep OpenRouter (recommended)"));
            assert!(
                super::super::recovery::options(&CliOutcome::Missing, true, false)[0]
                    .contains("OpenRouter")
            );
        }
    }
    #[test]
    fn gemini_recorded_wording_classifies_auth_quota_and_plan() {
        let logged_out = include_str!("../../tests/fixtures/cli/gemini/0.73.0/logged-out.txt");
        assert_eq!(
            classify(CliKind::Gemini, Some(42), logged_out),
            CliOutcome::LoggedOut
        );
        assert_eq!(
            auth_from_status(CliKind::Gemini, logged_out),
            Auth::LoggedOut
        );
        let listing = include_str!("../../tests/fixtures/cli/gemini/0.73.0/list-models.txt");
        assert_eq!(auth_from_status(CliKind::Gemini, listing), Auth::Plan);
        assert_eq!(
            auth_from_status(CliKind::Gemini, "Available models"),
            Auth::Unknown
        );
        for text in [
            "[API Error: You have exhausted your capacity on this model. Your quota will reset after 2h.]",
            "RESOURCE_EXHAUSTED: Quota exceeded for quota metric",
        ] {
            let outcome = classify(CliKind::Gemini, Some(1), text);
            assert_eq!(outcome, CliOutcome::Quota);
            assert!(!retryable(&outcome));
        }
    }
}

#[cfg(all(test, unix))]
mod synthetic_tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};
    async fn synthetic_check(
        kind: CliKind,
        pin: &Pin,
        env: &BTreeMap<String, String>,
        settings: &CliSettings,
        cancel: &CancellationToken,
    ) -> Health {
        check_inner(
            kind,
            pin,
            settings,
            cancel,
            || workspace::Workspace::synthetic(kind, env, cancel),
            |kind, text| {
                if text.trim() == r#"{"synthetic":true,"auth":"plan"}"# {
                    Auth::Plan
                } else {
                    auth_from_status(kind, text)
                }
            },
            true,
            &detect::HashCache::default(),
        )
        .await
    }
    fn fixture(status: &str) -> (tempfile::TempDir, Pin, BTreeMap<String, String>) {
        let t = crate::cli_seats::workspace::test_dir();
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
    async fn health_hashes_each_file_once_and_honors_loaded_gates() {
        let (t, p, e) = fixture("echo unknown");
        for surface in [super::super::Surface::RemoteWeb] {
            let mut settings = CliSettings::default();
            super::super::gate(&mut settings, surface);
            let h = check(CliKind::Codex, &p, &e, &settings).await;
            assert_eq!(h.outcome, Some(CliOutcome::NotAdmitted));
            assert!(!t.path().join("trace").exists());
        }
        let h = check(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings {
                off: true,
                ..Default::default()
            },
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::NotAdmitted));
        detect::HASH_READS
            .lock()
            .unwrap()
            .insert(fs::canonicalize(&p.bin).unwrap(), 0);
        synthetic_check(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(
            detect::HASH_READS.lock().unwrap()[&fs::canonicalize(&p.bin).unwrap()],
            1
        );
        assert_eq!(
            fs::read_to_string(t.path().join("trace")).unwrap(),
            "--version\n--help\nlogin status\n"
        );
    }
    #[tokio::test]
    async fn production_unadmitted_health_never_spawns_for_any_held_kind() {
        for kind in CliKind::ALL.into_iter().filter(|kind| !kind.admitted()) {
            let (t, pin, env) = fixture("echo unexpected");
            let health = check(kind, &pin, &env, &CliSettings::default()).await;
            assert_eq!(
                health.outcome,
                Some(CliOutcome::NotAdmitted),
                "{kind:?}: {health:?}"
            );
            assert!(health.detail.contains("not admitted"));
            assert!(!t.path().join("trace").exists());
            assert!(
                !t.path().join("squad-cli").exists(),
                "no workspace or credential access"
            );
        }
    }
    #[tokio::test]
    async fn production_auth_classifier_runs_through_probe_pipeline() {
        // Synthetic status responses test production classification, without
        // asserting these are captured vendor status formats or admission proof.
        for (status, expected) in [
            ("echo 'not logged in'", CliOutcome::LoggedOut),
            ("echo 'API key'", CliOutcome::ApiBilling),
            ("echo 'unknown account'", CliOutcome::AuthUnknown),
            (
                "echo '{\"synthetic\":true,\"auth\":\"plan\"}'",
                CliOutcome::AuthUnknown,
            ),
        ] {
            let (t, pin, env) = fixture(status);
            let cancel = CancellationToken::new();
            let health = check_inner(
                CliKind::Codex,
                &pin,
                &CliSettings::default(),
                &cancel,
                || workspace::Workspace::synthetic(CliKind::Codex, &env, &cancel),
                auth_from_status,
                true,
                &detect::HashCache::default(),
            )
            .await;
            if expected == CliOutcome::ApiBilling {
                assert!(
                    health
                        .detail
                        .contains("API-key billing rather than your plan subscription")
                );
            }
            assert_eq!(health.outcome, Some(expected));
            assert!(health.flags_ok);
            assert_ne!(health.auth, Auth::Plan);
            assert_eq!(
                fs::read_to_string(t.path().join("trace")).unwrap(),
                "--version\n--help\nlogin status\n"
            );
        }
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
            let h = synthetic_check(
                CliKind::Codex,
                &p,
                &e,
                &CliSettings::default(),
                &CancellationToken::new(),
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
        let h = synthetic_check(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::LoggedOut));
        assert!(h.detail.contains("codex login"));
        assert!(!h.detail.contains("workspace"));
        assert!(!t.path().join("trace").exists());
        fs::write(t.path().join("AGENTS.md"), "marker").unwrap();
        let h = synthetic_check(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::UnsafeRoot));
        assert!(h.detail.contains("AGENTS.md"));
    }
    #[tokio::test]
    async fn a_hanging_probe_times_out() {
        let (t, p, e) = fixture("sleep 60");
        let start = std::time::Instant::now();
        let h = synthetic_check(
            CliKind::Codex,
            &p,
            &e,
            &CliSettings::default(),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::Timeout));
        assert!(start.elapsed() < Duration::from_secs(11));
        assert_eq!(fs::read_dir(t.path().join("squad-cli")).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn missing_pin_fields_are_unconfirmed() {
        let (_t, mut p, e) = fixture("echo unknown");
        let bin = p.bin.with_extension("js");
        fs::rename(&p.bin, &bin).unwrap();
        p.bin = bin;
        p.runtime_sha256 = detect::runtime_hash(CliKind::Codex, &p.bin);
        assert!(detect::Integrity::check(CliKind::Codex, &p).await.is_some());
        for which in 0..4 {
            let mut p = p.clone();
            match which {
                0 => p.version.clear(),
                1 => p.interp = None,
                2 => p.interp_sha256 = None,
                _ => p.runtime_sha256 = None,
            }
            let h = check(CliKind::Codex, &p, &e, &CliSettings::default()).await;
            assert_eq!(h.outcome, Some(CliOutcome::Unconfirmed));
        }
    }
    #[tokio::test]
    async fn rewritten_binary_interpreter_and_bundle_are_unconfirmed_without_spawning() {
        let t = workspace::test_dir();
        let root = t.path().join("package");
        fs::create_dir_all(root.join("chunks")).unwrap();
        let bin = root.join("cli-entry.js");
        let runtime = root.join("cli.js");
        let interp = t.path().join("node");
        fs::write(
            root.join("package.json"),
            super::super::kinds::test_manifest(CliKind::Qwen),
        )
        .unwrap();
        fs::write(&bin, "#!/usr/bin/env node\nlauncher").unwrap();
        fs::write(&runtime, "runtime one").unwrap();
        fs::write(&interp, "interpreter one").unwrap();
        let p = Pin {
            sha256: detect::hash(&bin).unwrap(),
            version: "1".into(),
            runtime_sha256: detect::runtime_hash(CliKind::Qwen, &bin),
            interp_sha256: detect::hash(&interp),
            interp: Some(interp.clone()),
            bin: bin.clone(),
        };
        let settings = CliSettings::default();
        let env = BTreeMap::new();
        // Qwen is admitted in unit tests (production reads its shipped record); this
        // scratch tree is no registered test root, so the check refuses before any spawn.
        assert!(
            check(CliKind::Qwen, &p, &env, &settings)
                .await
                .outcome
                .is_some()
        );
        for file in [&bin, &interp, &runtime] {
            let before = fs::read(file).unwrap();
            let integrity = detect::Integrity::check(CliKind::Qwen, &p).await.unwrap();
            fs::write(file, "changed").unwrap();
            assert!(!integrity.unchanged());
            assert!(detect::Integrity::check(CliKind::Qwen, &p).await.is_none());
            assert_eq!(
                check(CliKind::Qwen, &p, &env, &settings).await.outcome,
                Some(CliOutcome::Unconfirmed)
            );
            fs::write(file, before).unwrap();
        }
        let integrity = detect::Integrity::check(CliKind::Qwen, &p).await.unwrap();
        let added = root.join("chunks/new.js");
        fs::write(&added, "new runtime").unwrap();
        assert!(!integrity.unchanged());
        assert!(detect::Integrity::check(CliKind::Qwen, &p).await.is_none());
        fs::remove_file(added).unwrap();
        fs::rename(&runtime, root.join("renamed.js")).unwrap();
        assert!(detect::Integrity::check(CliKind::Qwen, &p).await.is_none());
    }
    #[tokio::test]
    async fn io_error_has_workspace_message_only() {
        let (t, p, _) = fixture("echo unknown");
        let h = check_inner(
            CliKind::Codex,
            &p,
            &CliSettings::default(),
            &CancellationToken::new(),
            || async {
                let ws = workspace::Workspace::scratch(
                    CliKind::Codex,
                    "io",
                    &t.path().join("root"),
                    &t.path().join("home"),
                    false,
                )?;
                // A directory at the output filename makes atomic persistence fail,
                // even when the suite runs as root.
                fs::create_dir(&ws.prompt).unwrap();
                crate::config::write_private(&ws.prompt, "fixture")
                    .map_err(|e| workspace::Error::io_at(&ws.prompt, e))?;
                Ok(ws)
            },
            auth_from_status,
            true,
            &detect::HashCache::default(),
        )
        .await;
        assert_eq!(h.outcome, Some(CliOutcome::LocalFailure));
        assert!(h.detail.contains("could not create a private workspace"));
        assert!(h.detail.contains("prompt.md"));
        assert!(
            h.detail.contains("Nothing was sent.") && h.detail.contains("Next: check the path")
        );
        assert!(
            h.detail.to_ascii_lowercase().contains("directory"),
            "{}",
            h.detail
        );
        assert!(!t.path().join("trace").exists());
    }
    #[tokio::test]
    async fn nonzero_help_and_status_never_pass() {
        for (help_exit, status) in [
            (true, "echo unknown"),
            (
                false,
                "echo '{\"synthetic\":true,\"auth\":\"plan\"}'; exit 1",
            ),
        ] {
            let (_t, mut p, e) = fixture(status);
            if help_exit {
                let s = fs::read_to_string(&p.bin)
                    .unwrap()
                    .replace(";;\nlogin)", "; exit 1;;\nlogin)");
                fs::write(&p.bin, s).unwrap();
                p.sha256 = detect::hash(&p.bin).unwrap();
            }
            let h = synthetic_check(
                CliKind::Codex,
                &p,
                &e,
                &CliSettings::default(),
                &CancellationToken::new(),
            )
            .await;
            assert_eq!(h.outcome, Some(CliOutcome::Failed(1)), "{h:?}");
            assert_ne!(h.auth, Auth::Plan);
            if help_exit {
                assert!(!h.flags_ok);
            }
        }
    }
    #[tokio::test]
    async fn cancellation_and_timeout_surface_writeback_conflict_and_scrub() {
        for timeout in [false, true] {
            let (t, p, e) = fixture(
                "printf new > \"$CODEX_HOME/auth.json\"; echo other > 'REAL'; touch 'READY'; sleep 60",
            );
            let ready = t.path().join("ready");
            let s = fs::read_to_string(&p.bin)
                .unwrap()
                .replace(
                    "REAL",
                    t.path().join("home/.codex/auth.json").to_str().unwrap(),
                )
                .replace("READY", ready.to_str().unwrap());
            fs::write(&p.bin, s).unwrap();
            let mut p = p;
            p.sha256 = detect::hash(&p.bin).unwrap();
            let cancel = CancellationToken::new();
            let c = cancel.clone();
            let worker = tokio::spawn(async move {
                synthetic_check(CliKind::Codex, &p, &e, &CliSettings::default(), &c).await
            });
            tokio::time::timeout(Duration::from_secs(3), async {
                while !ready.exists() {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
            if !timeout {
                cancel.cancel();
            }
            let h = worker.await.unwrap();
            assert_eq!(h.outcome, Some(CliOutcome::Unconfirmed), "{h:?}");
            assert!(
                h.detail
                    .contains(if timeout { "timed out" } else { "cancelled" })
                    && h.detail.contains("sign in again"),
                "{}",
                h.detail
            );
            assert_eq!(fs::read_dir(t.path().join("squad-cli")).unwrap().count(), 0);
        }
    }
    #[test]
    fn login_required_and_context_overflow_are_specific() {
        assert_eq!(
            classify(CliKind::Codex, Some(1), "login required"),
            CliOutcome::LoggedOut
        );
        assert_eq!(
            classify(
                CliKind::Codex,
                Some(1),
                "context length exceeded; prompt too long"
            ),
            CliOutcome::Overflow
        );
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}
fn present_absent(value: bool) -> &'static str {
    if value { "present" } else { "absent" }
}
#[cfg(test)]
mod human_account_tests {
    #[test]
    fn account_status_uses_human_words() {
        assert_eq!(super::yes_no(true), "yes");
        assert_eq!(super::yes_no(false), "no");
        assert_eq!(super::present_absent(true), "present");
        assert_eq!(super::present_absent(false), "absent");
    }
}
