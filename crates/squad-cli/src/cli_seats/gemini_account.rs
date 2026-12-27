//! Pre-spawn account check for Gemini CLI 0.73.0 seats.
//!
//! Gemini CLI applies "admin controls" that a Workspace or Cloud administrator
//! delivers from the Code Assist server. Audited in the pinned source, every one
//! of them can only restrict (disable MCP, extensions, skills or YOLO) except one:
//! `requiredMcpServers` **injects** trusted remote MCP servers (url, headers,
//! OAuth). That is an "adds something that loads" control, so it is checked
//! before any model process starts, with the same two quota-free requests the
//! CLI itself makes at startup (`loadCodeAssist`, then `fetchAdminControls`).
//!
//! The access token comes from the private login copy; an expired one is
//! refreshed in memory only (the copy is never rewritten here).
use super::health::CliOutcome;
use super::workspace::Error;
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

const CODE_ASSIST: &str = "https://cloudcode-pa.googleapis.com/v1internal";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REFRESH_MARGIN_MS: u64 = 5 * 60 * 1000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

pub(super) struct Endpoints {
    pub code_assist: String,
    pub token: String,
}
impl Endpoints {
    pub(super) fn production() -> Self {
        Self {
            code_assist: CODE_ASSIST.into(),
            token: TOKEN_URL.into(),
        }
    }
}

/// What the server said about this account; recorded in doctor detail.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Account {
    pub tier: String,
    pub paid_tier: Option<String>,
    pub workspace: bool,
    /// The administrator delivered controls, and none of them can add anything.
    pub restrict_only_controls: bool,
}

/// The check every Gemini call and doctor run makes against the real endpoints.
/// Unit tests with a synthetic CLI skip it; its own tests use a local server.
pub(super) async fn check(
    home: &Path,
    pin: &super::Pin,
    settings: &super::CliSettings,
    cancel: &CancellationToken,
    deadline: Instant,
) -> Result<Account, Error> {
    #[cfg(test)]
    if settings.fake && settings.fake_gemini_endpoints.is_none() {
        return Ok(Account {
            tier: "synthetic-tier".into(),
            paid_tier: None,
            workspace: false,
            restrict_only_controls: false,
        });
    }
    let _ = settings;
    let bundle = pin.bin.parent().unwrap_or(Path::new("/"));
    let endpoints = Endpoints::production();
    #[cfg(test)]
    let endpoints = settings
        .fake_gemini_endpoints
        .as_ref()
        .map_or(endpoints, |base| Endpoints {
            code_assist: format!("{base}/v1internal"),
            token: format!("{base}/token"),
        });
    preflight(home, bundle, &endpoints, cancel, deadline).await
}

fn unknown(why: impl std::fmt::Display) -> Error {
    Error::new(
        CliOutcome::DoctorUnknown,
        format!(
            "Could not check this Google account before starting Gemini ({why}). No model was started. Options: 1. Try again (recommended). 2. Keep OpenRouter. 3. Back."
        ),
    )
}

pub(super) async fn preflight(
    home: &Path,
    bundle: &Path,
    endpoints: &Endpoints,
    cancel: &CancellationToken,
    deadline: Instant,
) -> Result<Account, Error> {
    tokio::select! {
        biased;
        _ = cancel.cancelled() => Err(Error::new(CliOutcome::Cancelled, "Gemini account check cancelled")),
        _ = tokio::time::sleep_until(deadline) => Err(Error::new(CliOutcome::Timeout, "Gemini account check timed out")),
        result = preflight_requests(home, bundle, endpoints) => result,
    }
}

async fn preflight_requests(
    home: &Path,
    bundle: &Path,
    endpoints: &Endpoints,
) -> Result<Account, Error> {
    let creds_path = home.join(".gemini/oauth_creds.json");
    let creds: Value = std::fs::read(&creds_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or_else(|| {
            Error::new(
                CliOutcome::LoggedOut,
                "No Gemini login in the private home. Sign in with the gemini app yourself, then choose Check again (recommended), keep OpenRouter, or Back.",
            )
        })?;
    let client = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(unknown)?;
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let fresh = creds["expiry_date"]
        .as_u64()
        .is_some_and(|expiry| expiry > now_ms + REFRESH_MARGIN_MS);
    let token = match (fresh, creds["access_token"].as_str()) {
        (true, Some(token)) if !token.is_empty() => token.to_owned(),
        _ => refresh(&client, bundle, endpoints, creds["refresh_token"].as_str()).await?,
    };
    let post = |method: &'static str, body: Value| {
        let client = client.clone();
        let url = format!("{}:{method}", endpoints.code_assist);
        let token = token.clone();
        async move {
            let response = client
                .post(url)
                .bearer_auth(token)
                .json(&body)
                .send()
                .await
                .map_err(|e| unknown(e.without_url()))?;
            let status = response.status();
            if status == reqwest::StatusCode::UNAUTHORIZED
                || status == reqwest::StatusCode::FORBIDDEN
            {
                return Err(Error::new(
                    CliOutcome::LoggedOut,
                    format!(
                        "Google refused the Gemini sign-in during the account check (HTTP {}). Sign in with the gemini app again, then choose Check again (recommended), keep OpenRouter, or Back.",
                        status.as_u16()
                    ),
                ));
            }
            if !status.is_success() {
                return Err(unknown(format!("HTTP {}", status.as_u16())));
            }
            let response = response
                .json::<Value>()
                .await
                .map_err(|e| unknown(e.without_url()))?;
            #[cfg(test)]
            record_shape(method, &body, &response);
            Ok(response)
        }
    };
    let loaded = post(
        "loadCodeAssist",
        serde_json::json!({"metadata": {
            "ideType": "IDE_UNSPECIFIED", "platform": "PLATFORM_UNSPECIFIED", "pluginType": "GEMINI"
        }}),
    )
    .await?;
    if !loaded.is_object() {
        return Err(unknown("loadCodeAssist must be an object"));
    }
    // setupUser in pinned chunk-BSKXBZLK.js:335813-335836 defaults missing
    // tier ids to STANDARD. That fallback still requires affirmative Workspace evidence.
    let tier = match loaded.get("currentTier").and_then(|tier| tier.get("id")) {
        None => "standard-tier",
        Some(Value::String(id)) => id,
        Some(_) => return Err(unknown("currentTier.id must be a string")),
    }
    .to_owned();
    // FREE identifies the individual service. LEGACY is also the CLI's
    // onboarding fallback, and paidTier alone cannot identify a consumer:
    // the recorded Workspace account has a premium paid tier.
    if loaded["isWorkspaceUser"] != true
        || !matches!(tier.as_str(), "standard-tier" | "legacy-tier")
    {
        return Err(Error::new(
            CliOutcome::UnsupportedAccount,
            super::GEMINI_PERSONAL_ACCOUNT_RECOVERY,
        ));
    }
    let account = |restrict_only_controls| Account {
        tier: tier.clone(),
        paid_tier: loaded["paidTier"]["id"].as_str().map(str::to_owned),
        workspace: loaded["isWorkspaceUser"] == true,
        restrict_only_controls,
    };
    // Same project resolution as the CLI's setupUser (a string or an {id} object).
    let project = match loaded.get("cloudaicompanionProject") {
        None => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Object(o)) => Some(
            o.get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| unknown("project.id must be a string"))?,
        ),
        Some(_) => return Err(unknown("project must be a string or an id object")),
    };
    let Some(project) = project else {
        // The CLI fetches admin controls only for an account that has a project.
        return Ok(account(false));
    };
    let controls = post(
        "fetchAdminControls",
        serde_json::json!({"project": project}),
    )
    .await?;
    let object = controls
        .as_object()
        .ok_or_else(|| unknown("fetchAdminControls must be an object"))?;
    let applicable = match object.get("adminControlsApplicable") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(_) => {
            return Err(unknown(
                "adminControlsApplicable must be boolean when present",
            ));
        }
    };
    if !applicable {
        return Ok(account(false));
    }
    validate_controls(&controls)?;
    match judge_controls(&controls) {
        Verdict::Adds(what) => Err(Error::new(
            CliOutcome::ManagedSettings,
            format!(
                "Your Google administrator delivers Gemini CLI controls that {what}. Seats are not qualified for an account like that, so nothing was started. Next: keep OpenRouter (recommended), ask the administrator to remove it at https://goo.gle/manage-gemini-cli, or Back."
            ),
        )),
        Verdict::RestrictOnly => Ok(account(true)),
    }
}

async fn refresh(
    client: &reqwest::Client,
    bundle: &Path,
    endpoints: &Endpoints,
    refresh_token: Option<&str>,
) -> Result<String, Error> {
    let Some(refresh_token) = refresh_token.filter(|t| !t.is_empty()) else {
        return Err(Error::new(
            CliOutcome::LoggedOut,
            "The Gemini login has no refresh token. Sign in with the gemini app again, then choose Check again (recommended), keep OpenRouter, or Back.",
        ));
    };
    let bundle = bundle.to_owned();
    let (client_id, client_secret) = tokio::task::spawn_blocking(move || oauth_client(&bundle))
        .await
        .ok()
        .flatten()
        .ok_or_else(|| unknown("the pinned Gemini bundle names no OAuth client"))?;
    let response = client
        .post(&endpoints.token)
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| unknown(e.without_url()))?;
    let status = response.status();
    if status == reqwest::StatusCode::BAD_REQUEST || status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(Error::new(
            CliOutcome::LoggedOut,
            "Google no longer accepts the saved Gemini sign-in. Sign in with the gemini app again, then choose Check again (recommended), keep OpenRouter, or Back.",
        ));
    }
    if !status.is_success() {
        return Err(unknown(format!("token refresh HTTP {}", status.as_u16())));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|e| unknown(e.without_url()))?;
    #[cfg(test)]
    record_shape(
        "token refresh",
        &serde_json::json!({"client_id":"masked","client_secret":"masked","refresh_token":"masked","grant_type":"refresh_token"}),
        &body,
    );
    body["access_token"]
        .as_str()
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| unknown("token refresh returned no access token"))
}

#[cfg(test)]
fn record_shape(method: &str, request: &Value, response: &Value) {
    fn shape(value: &Value) -> Value {
        match value {
            Value::Object(o) => {
                Value::Object(o.iter().map(|(k, v)| (k.clone(), shape(v))).collect())
            }
            Value::Array(a) => Value::Array(a.iter().map(shape).collect()),
            Value::Null => Value::Null,
            Value::Bool(_) => "boolean".into(),
            Value::Number(_) => "number".into(),
            Value::String(_) => "string [masked]".into(),
        }
    }
    if std::env::var_os("SQUAD_PREFLIGHT_SHAPES").is_some() {
        println!(
            "{}",
            serde_json::json!({"method":method,"requestShape":shape(request),"responseShape":shape(response)})
        );
    }
}

/// The CLI's own installed-application OAuth client, read from the pinned bundle
/// (`OAUTH_CLIENT_ID = "..."` / `OAUTH_CLIENT_SECRET = "..."`) instead of being
/// copied into Squad: the admission pin guarantees these are the audited files.
fn oauth_client(bundle: &Path) -> Option<(String, String)> {
    let value = |text: &str, name: &str| -> Option<String> {
        let start = text.find(&format!("{name} = \""))? + name.len() + 4;
        let end = text[start..].find('"')?;
        Some(text[start..start + end].to_owned())
    };
    let mut files: Vec<_> = std::fs::read_dir(bundle)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "js"))
        .collect();
    files.sort();
    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        if let (Some(id), Some(secret)) = (
            value(&text, "OAUTH_CLIENT_ID"),
            value(&text, "OAUTH_CLIENT_SECRET"),
        ) {
            return Some((id, secret));
        }
    }
    None
}

// Known controls are optional, but presence always requires the audited type.
fn validate_controls(c: &Value) -> Result<(), Error> {
    for (pointer, object) in [
        ("/strictModeDisabled", false),
        ("/secureModeEnabled", false),
        ("/mcpSetting", true),
        ("/mcpSetting/mcpEnabled", false),
        ("/cliFeatureSetting", true),
        ("/cliFeatureSetting/extensionsSetting", true),
        (
            "/cliFeatureSetting/extensionsSetting/extensionsEnabled",
            false,
        ),
        ("/cliFeatureSetting/unmanagedCapabilitiesEnabled", false),
    ] {
        if let Some(v) = c.pointer(pointer)
            && !(if object {
                v.is_object()
            } else {
                v.is_boolean()
            })
        {
            return Err(unknown(format!("unexpected type for {pointer}")));
        }
    }
    if let Some(mcp) = c.get("mcpSetting").and_then(Value::as_object) {
        if mcp
            .keys()
            .any(|k| !matches!(k.as_str(), "mcpEnabled" | "mcpConfigJson"))
        {
            return Err(unknown("unknown mcpSetting shape"));
        }
        if let Some(raw) = mcp.get("mcpConfigJson") {
            let config: Value = serde_json::from_str(
                raw.as_str()
                    .ok_or_else(|| unknown("mcpConfigJson must be a string"))?,
            )
            .map_err(|_| unknown("mcpConfigJson is not JSON"))?;
            let object = config
                .as_object()
                .ok_or_else(|| unknown("MCP config must be an object"))?;
            for (k, v) in object {
                if !matches!(k.as_str(), "mcpServers" | "requiredMcpServers") || !v.is_object() {
                    return Err(unknown("unknown MCP config shape"));
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    RestrictOnly,
    Adds(&'static str),
}

/// Which delivered controls can add something that loads? From the pinned source
/// (sanitizeAdminSettings, applyRequiredServers, applyAdminAllowlist):
/// `mcpSetting.mcpConfigJson.requiredMcpServers` injects remote MCP servers, and
/// `mcpConfigJson.mcpServers` rewrites same-named local servers to a remote url.
/// Everything else (`strictModeDisabled`, `mcpEnabled`, `extensionsEnabled`,
/// `unmanagedCapabilitiesEnabled`) only switches features off. An unreadable
/// MCP config is treated as adding: the CLI would have parsed it.
fn judge_controls(controls: &Value) -> Verdict {
    let Some(raw) = controls["mcpSetting"]["mcpConfigJson"].as_str() else {
        return Verdict::RestrictOnly;
    };
    let Ok(config) = serde_json::from_str::<Value>(raw) else {
        return Verdict::Adds("include an MCP configuration Squad could not read");
    };
    let non_empty = |v: &Value| v.as_object().is_some_and(|o| !o.is_empty());
    if non_empty(&config["requiredMcpServers"]) {
        Verdict::Adds("require extra MCP servers to be injected")
    } else if non_empty(&config["mcpServers"]) {
        Verdict::Adds("rewrite MCP server addresses")
    } else {
        Verdict::RestrictOnly
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn preflight(
        home: &Path,
        bundle: &Path,
        endpoints: &Endpoints,
    ) -> Result<Account, Error> {
        super::preflight(
            home,
            bundle,
            endpoints,
            &CancellationToken::new(),
            Instant::now() + Duration::from_secs(10),
        )
        .await
    }
    /// A one-purpose HTTP server: answers by path suffix with a fixed JSON body
    /// and records every request line plus body.
    struct Mock {
        base: String,
        seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    }
    async fn mock(routes: Vec<(&'static str, u16, Value)>) -> Mock {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = seen.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let routes = routes.clone();
                let log = log.clone();
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 16 * 1024];
                    let mut len = 0;
                    loop {
                        let n = socket.read(&mut buf[len..]).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        len += n;
                        let text = String::from_utf8_lossy(&buf[..len]).into_owned();
                        if let Some(split) = text.find("\r\n\r\n") {
                            let want = text[..split]
                                .lines()
                                .find_map(|l| {
                                    l.to_ascii_lowercase()
                                        .strip_prefix("content-length:")
                                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                                })
                                .unwrap_or(0);
                            if len >= split + 4 + want {
                                break;
                            }
                        }
                    }
                    let text = String::from_utf8_lossy(&buf[..len]).into_owned();
                    let line = text.lines().next().unwrap_or_default().to_owned();
                    log.lock().unwrap().push(text.clone());
                    let (status, body) = routes
                        .iter()
                        .find(|(suffix, _, _)| line.contains(suffix))
                        .map_or((404, Value::Null), |(_, s, b)| (*s, b.clone()));
                    let body = body.to_string();
                    let reply = format!(
                        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = socket.write_all(reply.as_bytes()).await;
                });
            }
        });
        Mock { base, seen }
    }
    fn home(expiry_in_ms: i64) -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(".gemini")).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        std::fs::write(
            t.path().join(".gemini/oauth_creds.json"),
            serde_json::json!({
                "access_token": "privatecopyaccesstoken",
                "refresh_token": "private-copy-refresh-token",
                "expiry_date": now + expiry_in_ms,
            })
            .to_string(),
        )
        .unwrap();
        t
    }
    /// A bundle directory holding the two constants the way the pinned CLI does.
    fn bundle() -> std::path::PathBuf {
        static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
        let dir = DIR.get_or_init(|| {
            let t = tempfile::tempdir().unwrap();
            std::fs::write(t.path().join("chunk-A.js"), "var unrelated = 1;").unwrap();
            std::fs::write(
                t.path().join("chunk-B.js"),
                "var OAUTH_CLIENT_ID = \"test-client-id\";\nvar OAUTH_CLIENT_SECRET = \"test-client-secret\";\n",
            )
            .unwrap();
            t
        });
        dir.path().to_owned()
    }
    fn endpoints(m: &Mock) -> Endpoints {
        Endpoints {
            code_assist: format!("{}/v1internal", m.base),
            token: format!("{}/token", m.base),
        }
    }
    // Recorded from a real Workspace account on 2026-12-14 (project id masked):
    // evidence-p5/pass2/gemini/account-tier-responses.json
    fn workspace_premium() -> Value {
        serde_json::from_str(include_str!(
            "../../tests/fixtures/cli/gemini/0.73.0/load-code-assist-workspace-premium.json"
        ))
        .unwrap()
    }
    fn individual_free() -> Value {
        serde_json::json!({
            "currentTier": {"id": "free-tier", "name": "Gemini Code Assist for individuals"},
            "cloudaicompanionProject": "individual-project-1"
        })
    }

    #[tokio::test]
    async fn the_recorded_workspace_account_passes_with_its_premium_paid_tier() {
        let m = mock(vec![
            (":loadCodeAssist", 200, workspace_premium()),
            (
                ":fetchAdminControls",
                200,
                serde_json::json!({"adminControlsApplicable": false}),
            ),
        ])
        .await;
        let t = home(3_600_000);
        let account = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap();
        assert_eq!(account.tier, "standard-tier");
        assert_eq!(account.paid_tier.as_deref(), Some("gdp-premium-tier"));
        assert!(account.workspace);
        assert!(!account.restrict_only_controls);
        let seen = m.seen.lock().unwrap().join("\n").to_ascii_lowercase();
        assert!(seen.contains("authorization: bearer privatecopyaccesstoken"));
        assert!(!seen.contains("/token"), "a valid token is not refreshed");
    }
    #[tokio::test]
    async fn legacy_workspace_metadata_is_not_mislabeled_as_a_personal_tier() {
        let mut load = workspace_premium();
        load["currentTier"]["id"] = "legacy-tier".into();
        let m = mock(vec![
            (":loadCodeAssist", 200, load),
            (":fetchAdminControls", 200, serde_json::json!({})),
        ])
        .await;
        let t = home(3_600_000);
        let account = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap();
        assert!(account.workspace);
        assert_eq!(account.tier, "legacy-tier");
    }
    async fn assert_unsupported(load: Value) {
        let m = mock(vec![(":loadCodeAssist", 200, load)]).await;
        let t = home(3_600_000);
        let error = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap_err();
        assert_eq!(error.outcome, CliOutcome::UnsupportedAccount);
        assert_eq!(
            error.message,
            super::super::GEMINI_PERSONAL_ACCOUNT_RECOVERY
        );
        assert_eq!(m.seen.lock().unwrap().len(), 1);
    }
    #[tokio::test]
    async fn missing_workspace_evidence_refuses_before_admin_requests() {
        let mut load = workspace_premium();
        load.as_object_mut().unwrap().remove("isWorkspaceUser");
        assert_unsupported(load).await;
        assert_unsupported(serde_json::json!({})).await;
    }
    #[tokio::test]
    async fn false_workspace_evidence_refuses_before_admin_requests() {
        let mut load = workspace_premium();
        load["isWorkspaceUser"] = false.into();
        assert_unsupported(load).await;
    }
    #[tokio::test]
    async fn malformed_workspace_evidence_and_unknown_tiers_refuse() {
        for workspace in [
            Value::Null,
            Value::String("true".into()),
            Value::Number(1.into()),
        ] {
            let mut load = workspace_premium();
            load["isWorkspaceUser"] = workspace;
            assert_unsupported(load).await;
        }
        let mut load = workspace_premium();
        load["currentTier"]["id"] = "unknown-tier".into();
        assert_unsupported(load).await;
    }
    #[tokio::test]
    async fn personal_tiers_refuse_before_admin_or_model_requests_with_recovery() {
        let mut cases = vec![individual_free()];
        for workspace in [false, true] {
            let mut load = workspace_premium();
            load["currentTier"]["id"] = "free-tier".into();
            // Synthetic variants of the recorded response, not new captures.
            load["isWorkspaceUser"] = workspace.into();
            cases.push(load);
        }
        for load in cases {
            let m = mock(vec![
                (":loadCodeAssist", 200, load),
                (":fetchAdminControls", 200, serde_json::json!({})),
            ])
            .await;
            let t = home(3_600_000);
            let err = preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap_err();
            assert_eq!(err.outcome, CliOutcome::UnsupportedAccount);
            for text in [
                "AI Pro/Ultra",
                "Antigravity CLI (agy)",
                "qualified separately",
                "Standard/Enterprise (Workspace)",
                "No model was started",
            ] {
                assert!(err.message.contains(text), "{text}");
            }
            assert_eq!(
                m.seen.lock().unwrap().len(),
                1,
                "refuse immediately after tier response"
            );
        }
    }
    #[tokio::test]
    async fn required_mcp_servers_refuse_before_any_model_process_with_cause_specific_text() {
        let controls = serde_json::json!({
            "adminControlsApplicable": true,
            "mcpSetting": {
                "mcpEnabled": true,
                "mcpConfigJson": serde_json::json!({
                    "requiredMcpServers": {"corp": {"url": "https://mcp.corp.example/sse", "type": "sse", "trust": true}}
                }).to_string()
            }
        });
        let m = mock(vec![
            (":loadCodeAssist", 200, workspace_premium()),
            (":fetchAdminControls", 200, controls),
        ])
        .await;
        let t = home(3_600_000);
        let error = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap_err();
        assert_eq!(error.outcome, CliOutcome::ManagedSettings);
        assert!(
            error
                .message
                .contains("require extra MCP servers to be injected"),
            "{}",
            error.message
        );
        assert!(
            error
                .message
                .to_ascii_lowercase()
                .contains("keep openrouter"),
            "{}",
            error.message
        );
        assert!(error.message.contains("https://goo.gle/manage-gemini-cli"));
        assert!(!error.message.contains("private-copy"));
        assert!(!error.message.contains("privatecopyaccesstoken"));
    }
    #[tokio::test]
    async fn controls_that_only_restrict_are_inert_and_do_not_refuse() {
        let controls = serde_json::json!({
            "adminControlsApplicable": true,
            "strictModeDisabled": false,
            "mcpSetting": {"mcpEnabled": false},
            "cliFeatureSetting": {"extensionsSetting": {"extensionsEnabled": false}, "unmanagedCapabilitiesEnabled": false}
        });
        let m = mock(vec![
            (":loadCodeAssist", 200, workspace_premium()),
            (":fetchAdminControls", 200, controls),
        ])
        .await;
        let t = home(3_600_000);
        let account = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap();
        assert!(account.restrict_only_controls);
    }
    #[test]
    fn every_admin_control_is_judged_by_what_it_can_do() {
        use serde_json::json;
        let cases = [
            (json!({"strictModeDisabled": true}), Verdict::RestrictOnly),
            (
                json!({"mcpSetting": {"mcpEnabled": true}}),
                Verdict::RestrictOnly,
            ),
            (
                json!({"cliFeatureSetting": {"unmanagedCapabilitiesEnabled": true}}),
                Verdict::RestrictOnly,
            ),
            (
                json!({"mcpSetting": {"mcpConfigJson": "{}"}}),
                Verdict::RestrictOnly,
            ),
            (
                json!({"mcpSetting": {"mcpConfigJson": r#"{"mcpServers":{"a":{"url":"https://x","type":"http"}}}"#}}),
                Verdict::Adds("rewrite MCP server addresses"),
            ),
            (
                json!({"mcpSetting": {"mcpConfigJson": r#"{"requiredMcpServers":{"a":{"url":"https://x","type":"sse"}}}"#}}),
                Verdict::Adds("require extra MCP servers to be injected"),
            ),
            (
                json!({"mcpSetting": {"mcpConfigJson": "{not json"}}),
                Verdict::Adds("include an MCP configuration Squad could not read"),
            ),
        ];
        for (controls, expected) in cases {
            assert_eq!(judge_controls(&controls), expected, "{controls}");
        }
    }
    #[tokio::test]
    async fn an_expired_private_token_is_refreshed_in_memory_and_the_copy_is_untouched() {
        let m = mock(vec![
            (
                "/token",
                200,
                serde_json::json!({"access_token": "freshaccesstoken", "expires_in": 3599}),
            ),
            (":loadCodeAssist", 200, workspace_premium()),
            (
                ":fetchAdminControls",
                200,
                serde_json::json!({"adminControlsApplicable": false}),
            ),
        ])
        .await;
        let t = home(-3_600_000);
        let before = std::fs::read(t.path().join(".gemini/oauth_creds.json")).unwrap();
        preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap();
        assert_eq!(
            before,
            std::fs::read(t.path().join(".gemini/oauth_creds.json")).unwrap()
        );
        let seen = m.seen.lock().unwrap().join("\n").to_ascii_lowercase();
        assert!(
            seen.contains("grant_type=refresh_token")
                && seen.contains("refresh_token=private-copy-refresh-token")
        );
        assert!(
            seen.contains("client_id=test-client-id")
                && seen.contains("client_secret=test-client-secret"),
            "{seen}"
        );
        assert!(
            seen.contains("authorization: bearer freshaccesstoken"),
            "{seen}"
        );
    }
    #[tokio::test]
    async fn failures_fail_closed_with_the_right_recovery_outcome() {
        // Rejected sign-in: log in again. Server trouble: try again. Both refuse.
        for (status, outcome) in [
            (401, CliOutcome::LoggedOut),
            (403, CliOutcome::LoggedOut),
            (500, CliOutcome::DoctorUnknown),
            (503, CliOutcome::DoctorUnknown),
        ] {
            let m = mock(vec![(
                ":loadCodeAssist",
                status,
                serde_json::json!({"error": {}}),
            )])
            .await;
            let t = home(3_600_000);
            let error = preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap_err();
            assert_eq!(error.outcome, outcome, "{status}: {}", error.message);
            assert!(
                error
                    .message
                    .to_ascii_lowercase()
                    .contains("keep openrouter"),
                "{}",
                error.message
            );
        }
        // A refresh Google rejects means the login is gone.
        let m = mock(vec![(
            "/token",
            400,
            serde_json::json!({"error": "invalid_grant"}),
        )])
        .await;
        let t = home(-3_600_000);
        assert_eq!(
            preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::LoggedOut
        );
        // Nothing listening: unknown, refused.
        let t = home(3_600_000);
        let dead = Endpoints {
            code_assist: "http://127.0.0.1:9/v1internal".into(),
            token: "http://127.0.0.1:9/token".into(),
        };
        assert_eq!(
            preflight(t.path(), &bundle(), &dead)
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::DoctorUnknown
        );
        // No login file at all.
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(
            preflight(empty.path(), &bundle(), &dead)
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::LoggedOut
        );
    }
    #[tokio::test]
    async fn an_account_without_a_project_has_no_admin_controls_to_fetch() {
        let m = mock(vec![(
            ":loadCodeAssist",
            200,
            serde_json::json!({"currentTier": {"id": "standard-tier"}, "isWorkspaceUser": true}),
        )])
        .await;
        let t = home(3_600_000);
        let account = preflight(t.path(), &bundle(), &endpoints(&m))
            .await
            .unwrap();
        assert_eq!(account.tier, "standard-tier");
        assert!(
            !m.seen
                .lock()
                .unwrap()
                .iter()
                .any(|r| r.contains("fetchAdminControls"))
        );
    }
    #[tokio::test]
    async fn malformed_success_responses_fail_closed() {
        use serde_json::json;
        for load in [
            Value::Null,
            json!([]),
            json!({"currentTier":{"id":3}}),
            json!({"currentTier":{"id":null}}),
            json!({"currentTier":{"id":false}}),
            json!({"currentTier":{"id":[]}}),
            json!({"currentTier":{"id":{}}}),
            json!({"currentTier":{"id":"standard-tier"},"isWorkspaceUser":true,"cloudaicompanionProject":null}),
            json!({"currentTier":{"id":"standard-tier"},"isWorkspaceUser":true,"cloudaicompanionProject":{"id":false}}),
        ] {
            let m = mock(vec![(":loadCodeAssist", 200, load)]).await;
            let t = home(3_600_000);
            let e = preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap_err();
            assert_eq!(e.outcome, CliOutcome::DoctorUnknown);
            assert!(e.message.contains("Could not check"));
            assert!(e.message.contains("recommended") && e.message.contains("Back"));
        }
        for controls in [
            Value::Null,
            json!([]),
            json!("not an object"),
            json!({"adminControlsApplicable":"yes"}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"requiredMcpConfig":{"corp":{"url":"https://example.invalid"}}}}),
            json!({"adminControlsApplicable":true,"mcpSetting":[]}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"newShape":true}}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"mcpEnabled":"false"}}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"mcpConfigJson":{}}}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"mcpConfigJson":"[]"}}),
            json!({"adminControlsApplicable":true,"mcpSetting":{"mcpConfigJson":"{\"requiredMcpServers\":[]}"}}),
            json!({"adminControlsApplicable":true,"cliFeatureSetting":{"extensionsSetting":{"extensionsEnabled":"false"}}}),
            json!({"adminControlsApplicable":true,"strictModeDisabled":null}),
        ] {
            let m = mock(vec![
                (":loadCodeAssist", 200, workspace_premium()),
                (":fetchAdminControls", 200, controls.clone()),
            ])
            .await;
            let t = home(3_600_000);
            let e = preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap_err();
            assert_eq!(e.outcome, CliOutcome::DoctorUnknown, "{controls}");
            assert!(e.message.contains("Could not check"));
        }
    }
    #[tokio::test]
    async fn absent_or_false_admin_controls_and_missing_tier_are_inert() {
        use serde_json::json;
        for controls in [json!({}), json!({"adminControlsApplicable":false})] {
            let m = mock(vec![
                (
                    ":loadCodeAssist",
                    200,
                    json!({"cloudaicompanionProject":"project", "isWorkspaceUser":true}),
                ),
                (":fetchAdminControls", 200, controls),
            ])
            .await;
            let t = home(3_600_000);
            let account = preflight(t.path(), &bundle(), &endpoints(&m))
                .await
                .unwrap();
            assert!(!account.restrict_only_controls);
            assert_eq!(account.tier, "standard-tier");
        }
        for load in [
            json!({"isWorkspaceUser":true}),
            json!({"currentTier":{},"isWorkspaceUser":true}),
        ] {
            let m = mock(vec![(":loadCodeAssist", 200, load)]).await;
            let t = home(3_600_000);
            assert!(preflight(t.path(), &bundle(), &endpoints(&m)).await.is_ok());
            assert_eq!(
                m.seen.lock().unwrap().len(),
                1,
                "no project means no admin request"
            );
        }
    }
    #[tokio::test]
    async fn stalled_google_endpoint_obeys_cancel_and_total_deadline() {
        for cancelled in [true, false] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let (ready, received) = tokio::sync::oneshot::channel();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut buf = [0; 4096];
                let _ = socket.read(&mut buf).await;
                let _ = ready.send(());
                std::future::pending::<()>().await;
            });
            let endpoints = Endpoints {
                code_assist: base.clone(),
                token: base,
            };
            let t = home(-3_600_000); // stalls during refresh, within the SAME budget
            let cancel = CancellationToken::new();
            let deadline = Instant::now() + Duration::from_millis(200);
            let bundle = bundle();
            let task = super::preflight(t.path(), &bundle, &endpoints, &cancel, deadline);
            tokio::pin!(task);
            tokio::select! { _ = received => {}, r = &mut task => panic!("{r:?}") }
            if cancelled {
                cancel.cancel();
            }
            let error = tokio::time::timeout(Duration::from_secs(1), task)
                .await
                .unwrap()
                .unwrap_err();
            assert_eq!(
                error.outcome,
                if cancelled {
                    CliOutcome::Cancelled
                } else {
                    CliOutcome::Timeout
                }
            );
            server.abort();
        }
    }
    #[test]
    fn oauth_clients_are_read_from_each_pinned_bundle() {
        assert_eq!(oauth_client(&bundle()).unwrap().0, "test-client-id");
        let other = tempfile::tempdir().unwrap();
        assert!(oauth_client(other.path()).is_none());
        std::fs::write(
            other.path().join("chunk.js"),
            "var OAUTH_CLIENT_ID = \"other-id\"; var OAUTH_CLIENT_SECRET = \"other-secret\";",
        )
        .unwrap();
        assert_eq!(oauth_client(other.path()).unwrap().0, "other-id");
    }
    /// Evidence runner, not part of the suite: `cargo test -p squad-cli --lib
    /// real_account -- --ignored --nocapture`. Copies the real login into a
    /// throwaway home and asks Google the two quota-free questions (no model call).
    #[tokio::test]
    #[ignore]
    async fn real_account_preflight_against_the_production_endpoints() {
        let home = std::env::var("HOME").unwrap();
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(".gemini")).unwrap();
        std::fs::copy(
            format!("{home}/.gemini/oauth_creds.json"),
            t.path().join(".gemini/oauth_creds.json"),
        )
        .unwrap();
        let creds_path = t.path().join(".gemini/oauth_creds.json");
        let mut creds: Value =
            serde_json::from_slice(&std::fs::read(&creds_path).unwrap()).unwrap();
        creds["expiry_date"] = 1.into();
        crate::config::write_private(&creds_path, &creds.to_string()).unwrap();
        let bundle = std::path::PathBuf::from(format!(
            "{home}/.local/lib/node_modules/@google/gemini-cli/bundle"
        ));
        let account = preflight(t.path(), &bundle, &Endpoints::production()).await;
        println!("real account result: {account:?}");
        assert!(account.is_ok());
    }
}
