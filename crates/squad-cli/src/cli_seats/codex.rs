//! Codex ChatGPT-plan member seats. The child gets an owned config, a model
//! catalog with every tool removed, and a login copy that cannot rotate.
use super::{CliSettings, workspace::Error};
use super::{Pin, detect, health::CliOutcome, run, workspace};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tokio_util::sync::CancellationToken;

pub const DEFAULT_MODEL: &str = "gpt-6.3-astra";
/// Models whose request was captured with no tool in it.
pub const MODELS: &[&str] = &["gpt-6.3-astra", "gpt-6.2-sol", "gpt-6.1-sol"];
/// Stage policy shown wherever Codex seats are configured or priced.
pub const STAGE_POLICY: &str = "Codex is a member seat: it writes PRDs and attacks in Blow it up. Combine, ruling, debate and design use OpenRouter under the seat failure policy, with prices shown.";
/// Replaces the coding-agent instructions Codex sends as its developer message.
/// Those tell the model to keep going and add more.
const BASE_INSTRUCTIONS: &str = "You have no tools. Give your whole answer in one reply, in the structure the request asks for.";
/// Ends every Codex seat prompt. Without it an idea PRD ran to about 17,600
/// words, and a limit placed only in the developer message was ignored.
const LENGTH_LIMIT: &str = "LENGTH LIMIT for the reply requested above. It overrides any wording there that asks for more detail. Aim for 4,000 words and never exceed 5,000, counting tables and code blocks. Give each section its share of that before writing, and stop adding rows, examples and sub-cases once the share is used. State each fact once and refer to it by number. Keep every required section and every real finding: shorten their text instead of dropping any.";
/// A copied login must outlive the longest call, because it cannot be refreshed.
const LOGIN_MARGIN_SECS: i64 = 3600;
const BUNDLED: [&str; 3] = ["debug", "models", "--bundled"];
const DISABLED: [&str; 18] = [
    "shell_tool",
    "unified_exec",
    "apps",
    "plugins",
    "hooks",
    "multi_agent",
    "goals",
    "browser_use",
    "computer_use",
    "image_generation",
    "view_image",
    "sleep_tool",
    "tool_suggest",
    "code_mode_host",
    "in_app_browser",
    "skill_mcp_dependency_install",
    "shell_snapshot",
    "memories",
];

pub fn model_args(model: Option<&str>) -> Result<Vec<String>, String> {
    model_args_at(model, super::Effort::Low)
}
pub fn model_args_at(model: Option<&str>, effort: super::Effort) -> Result<Vec<String>, String> {
    let model = model.unwrap_or(DEFAULT_MODEL);
    if !MODELS.contains(&model) {
        return Err(format!(
            "Invalid SQUAD_CLI_CODEX_MODEL. Use {DEFAULT_MODEL} (recommended), one of {}, or Back",
            MODELS.join(", ")
        ));
    }
    let mut args: Vec<String> = [
        "exec",
        "--strict-config",
        "--skip-git-repo-check",
        "--ephemeral",
        "--ignore-rules",
        "--json",
        "--sandbox",
        "read-only",
        "-m",
        model,
        "--effort",
        effort.as_str(),
    ]
    .map(str::to_owned)
    .into();
    for feature in DISABLED {
        args.extend(["--disable".into(), feature.into()]);
    }
    args.extend(["--no-subagents".into(), "-".into()]);
    Ok(args)
}
pub fn reinstall_guidance() -> String {
    let digest = super::admission::codex()
        .ok()
        .and_then(|r| r["binary_sha256"].as_str())
        .unwrap_or("unavailable (keep OpenRouter and reinstall Squad)");
    format!(
        "Copy the Linux Codex CLI 0.180.0 standalone release folder (bin, codex-package.json, codex-path, codex-resources) into a private read-only directory. Verify bin/codex has SHA-256 {digest} with sha256sum, then choose Confirm another binary and enter its absolute path. See docs/cli-seats.md. Keep OpenRouter (recommended), confirm the binary, or Back. No local prove path exists."
    )
}

/// Every field a 0.180.0 entry of the offered models has (names only). Another
/// name could switch on a tool this patch does not know about.
pub(super) const CATALOG_FIELDS: &[&str] = &[
    "additional_speed_tiers",
    "apply_patch_tool_type",
    "availability_nux",
    "base_instructions",
    "comp_hash",
    "context_window",
    "default_reasoning_level",
    "default_reasoning_summary",
    "default_verbosity",
    "description",
    "display_name",
    "effective_context_window_percent",
    "experimental_supported_tools",
    "include_apps_usage_instructions",
    "include_plugin_usage_instructions",
    "include_skills_usage_instructions",
    "input_modalities",
    "max_context_window",
    "model_messages",
    "multi_agent_reasoning_effort",
    "multi_agent_version",
    "node_repl_auto_review_required",
    "node_repl_disabled",
    "priority",
    "service_tiers",
    "shell_type",
    "slug",
    "support_verbosity",
    "supported_in_api",
    "supported_reasoning_levels",
    "supports_experimental_context",
    "supports_image_detail_original",
    "supports_reasoning_effort_updates",
    "supports_search_tool",
    "tool_mode",
    "truncation_policy",
    "upgrade",
    "use_responses_lite",
    "visibility",
    "web_search_tool_type",
];

/// Keep one model from the binary's own catalog, remove every tool from it and
/// give it the seat's own instructions.
/// A field that is missing means the release changed shape: refuse.
pub(super) fn patch_catalog(bundled: &[u8], model: &str) -> Result<String, String> {
    let catalog: Value = serde_json::from_slice(bundled)
        .map_err(|_| "Codex bundled model catalog is not JSON".to_owned())?;
    let mut entry = catalog["models"]
        .as_array()
        .and_then(|models| models.iter().find(|m| m["slug"] == model))
        .cloned()
        .ok_or_else(|| format!("Codex bundled model catalog has no {model}"))?;
    let object = entry
        .as_object_mut()
        .ok_or("Codex catalog entry is not an object")?;
    if let Some(field) = object
        .keys()
        .find(|k| !CATALOG_FIELDS.contains(&k.as_str()))
    {
        return Err(format!(
            "Codex catalog has an unknown field {field}, so its tools cannot be ruled out"
        ));
    }
    for (field, value) in [
        ("apply_patch_tool_type", Value::Null),
        ("shell_type", json!("disabled")),
        ("experimental_supported_tools", json!([])),
        ("tool_mode", json!("direct")),
        ("multi_agent_version", Value::Null),
        ("supports_search_tool", json!(false)),
        ("input_modalities", json!(["text"])),
        ("base_instructions", json!(BASE_INSTRUCTIONS)),
    ] {
        *object.get_mut(field).ok_or_else(|| {
            format!("Codex catalog field {field} is missing, so the seat cannot be locked down")
        })? = value;
    }
    Ok(json!({"models": [entry]}).to_string())
}

/// Read the catalog from the pinned binary and write the patched copy into the
/// private CODEX_HOME. Quota-free; runs before every health check and call.
pub(super) async fn prepare(
    pin: &Pin,
    ws: &Arc<workspace::Workspace>,
    settings: &CliSettings,
    cancel: &CancellationToken,
    budget: Duration,
    integrity: detect::Integrity,
    model: Option<&str>,
) -> Result<(), Error> {
    // A model Squad will not run fails here, in setup and doctor, not after the quote.
    model_args(model).map_err(|e| Error::new(CliOutcome::BadFlags, e))?;
    let output = run::probe_checked(pin, &BUNDLED, ws, settings, cancel, budget, integrity).await?;
    if !output.status.success() {
        return Err(Error::new(
            CliOutcome::BadFlags,
            "Codex could not list its bundled models",
        ));
    }
    let catalog = patch_catalog(&output.stdout, model.unwrap_or(DEFAULT_MODEL))
        .map_err(|e| Error::new(CliOutcome::BadFlags, e))?;
    ws.write_codex_catalog(&catalog)
}

/// What [`input`] adds to a prompt, so the size checks can count it.
pub(crate) const SUFFIX_CHARS: usize = LENGTH_LIMIT.len() + 2;

/// The prompt as the seat sends it on stdin.
pub(crate) fn input(prompt: &str) -> String {
    format!("{prompt}\n\n{LENGTH_LIMIT}")
}

fn refused(outcome: CliOutcome, message: &str) -> Error {
    Error::new(outcome, message)
}

/// Unix expiry from a JWT payload. The token is never verified or shown.
fn expiry(jwt: &str) -> Option<i64> {
    let mut bits = 0u32;
    let mut held = 0;
    let mut bytes = Vec::new();
    for c in jwt.split('.').nth(1)?.bytes().filter(|c| *c != b'=') {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push((bits >> held) as u8);
        }
    }
    serde_json::from_slice::<Value>(&bytes).ok()?["exp"].as_i64()
}

/// The private copy of auth.json. Codex refresh tokens rotate, and the source
/// login is shared with live sessions, so the copy gets no refresh token and
/// is never written back.
pub(super) fn private_login(
    source: &[u8],
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<u8>, Error> {
    const SIGN_IN: &str = "Run codex login with your ChatGPT plan, then Check again";
    let mut login: Value = serde_json::from_slice(source)
        .map_err(|_| refused(CliOutcome::AuthUnknown, "Codex auth.json is not valid JSON"))?;
    if login["OPENAI_API_KEY"]
        .as_str()
        .is_some_and(|k| !k.is_empty())
        || login["auth_mode"] == "apikey"
    {
        return Err(refused(
            CliOutcome::ApiBilling,
            "This Codex login uses API-key billing. Sign in with your ChatGPT plan (recommended), keep OpenRouter, or Back",
        ));
    }
    if login["auth_mode"] != "chatgpt" {
        return Err(refused(CliOutcome::AuthUnknown, SIGN_IN));
    }
    let exp = login["tokens"]["access_token"]
        .as_str()
        .and_then(expiry)
        .ok_or_else(|| refused(CliOutcome::AuthUnknown, SIGN_IN))?;
    if exp <= now.timestamp() + LOGIN_MARGIN_SECS {
        return Err(refused(
            CliOutcome::LoggedOut,
            "The Codex plan token expires within an hour and Squad never refreshes it. Run codex once yourself to refresh it, then Check again",
        ));
    }
    login["tokens"]["refresh_token"] = json!("");
    login["last_refresh"] = json!(now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    Ok(login.to_string().into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(mode: &str, key: Value, exp: i64) -> Vec<u8> {
        // {"exp":N} in unpadded base64url.
        let table = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut payload = String::new();
        for chunk in format!("{{\"exp\":{exp}}}").as_bytes().chunks(3) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                payload.push(table[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        json!({"auth_mode": mode, "OPENAI_API_KEY": key, "last_refresh": "old",
            "tokens": {"access_token": format!("h.{payload}.s"), "refresh_token": "synthetic-refresh"}})
        .to_string()
        .into_bytes()
    }

    #[test]
    fn private_login_cannot_rotate_the_source() {
        let now = chrono::Utc::now();
        let later = now.timestamp() + 86_400;
        let copy: Value = serde_json::from_slice(
            &private_login(&login("chatgpt", Value::Null, later), now).unwrap(),
        )
        .unwrap();
        assert_eq!(copy["tokens"]["refresh_token"], "");
        assert_ne!(copy["last_refresh"], "old");
        for (source, outcome) in [
            (
                login("chatgpt", json!("sk-synthetic"), later),
                CliOutcome::ApiBilling,
            ),
            (login("apikey", Value::Null, later), CliOutcome::ApiBilling),
            (login("other", Value::Null, later), CliOutcome::AuthUnknown),
            (
                login("chatgpt", Value::Null, now.timestamp() + 60),
                CliOutcome::LoggedOut,
            ),
            (b"not json".to_vec(), CliOutcome::AuthUnknown),
        ] {
            assert_eq!(private_login(&source, now).unwrap_err().outcome, outcome);
        }
    }

    #[test]
    fn catalog_patch_removes_tools_and_refuses_a_missing_field() {
        let entry = json!({"slug": DEFAULT_MODEL, "apply_patch_tool_type": "freeform",
            "shell_type": "unified_exec", "experimental_supported_tools": ["clock"],
            "tool_mode": "code_mode_only", "multi_agent_version": "v2",
            "supports_search_tool": true, "input_modalities": ["text", "image"],
            "base_instructions": "You are Codex", "priority": 1});
        let bundled = json!({"models": [{"slug": "other"}, entry]}).to_string();
        let patched: Value =
            serde_json::from_str(&patch_catalog(bundled.as_bytes(), DEFAULT_MODEL).unwrap())
                .unwrap();
        assert_eq!(patched["models"].as_array().unwrap().len(), 1);
        let model = &patched["models"][0];
        assert_eq!(model["shell_type"], "disabled");
        assert_eq!(model["apply_patch_tool_type"], Value::Null);
        assert_eq!(model["experimental_supported_tools"], json!([]));
        assert_eq!(model["base_instructions"], BASE_INSTRUCTIONS);
        assert_eq!(model["priority"], 1);
        let mut extended = entry.clone();
        extended["new_tool_switch"] = json!(true);
        let bundled = json!({"models": [extended]}).to_string();
        let error = patch_catalog(bundled.as_bytes(), DEFAULT_MODEL).unwrap_err();
        assert!(error.contains("new_tool_switch"), "{error}");
        for field in [
            "apply_patch_tool_type",
            "shell_type",
            "tool_mode",
            "multi_agent_version",
            "base_instructions",
        ] {
            let mut broken = entry.clone();
            broken.as_object_mut().unwrap().remove(field);
            let bundled = json!({"models": [broken]}).to_string();
            let error = patch_catalog(bundled.as_bytes(), DEFAULT_MODEL).unwrap_err();
            assert!(error.contains(field), "{error}");
        }
    }

    #[test]
    fn seat_prompt_keeps_the_request_and_ends_with_the_length_limit() {
        let sent = input("the request");
        assert!(sent.starts_with("the request\n\n"));
        assert!(sent.ends_with(LENGTH_LIMIT));
    }

    #[test]
    fn fixed_command_refuses_other_models_and_takes_no_user_flags() {
        let args = model_args(None).unwrap();
        assert_eq!(args.first().map(String::as_str), Some("exec"));
        assert_eq!(args.last().map(String::as_str), Some("-"));
        assert!(args.windows(2).any(|w| w == ["--effort", "low"]));
        assert!(args.windows(2).any(|w| w == ["--sandbox", "read-only"]));
        assert!(model_args(Some("--yolo")).is_err());
        assert!(model_args(Some("gpt-unknown")).is_err());
    }
}
