//! Shipped qualification data, parsed once without panicking on a bad record.
use serde_json::Value;
static GEMINI: std::sync::LazyLock<Result<Value, &'static str>> =
    std::sync::LazyLock::new(|| parse_gemini(include_str!("admission/gemini-0.73.0.json")));
static QWEN: std::sync::LazyLock<Result<Value, &'static str>> = std::sync::LazyLock::new(|| {
    parse_script_bundle(
        include_str!("admission/qwen-0.29.10.json"),
        "0.29.10",
        "Qwen",
    )
});
static CLAUDE: std::sync::LazyLock<Result<Value, &'static str>> =
    std::sync::LazyLock::new(|| parse(include_str!("admission/claude-2.1.346.json")));
fn parse(text: &str) -> Result<Value, &'static str> {
    let record: Value =
        serde_json::from_str(text).map_err(|_| "Invalid Claude admission record")?;
    if record.as_object().is_none_or(|o| o.len() != 4)
        || record["version"] != "2.1.346 (Claude Code)"
        || record["admitted"].as_bool().is_none()
        || record["version"].as_str().is_none()
        || record["binary_sha256"]
            .as_str()
            .is_none_or(|s| s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()))
        || record["builtin_agents"]
            .as_array()
            .is_none_or(|a| a.is_empty() || !a.iter().all(Value::is_string))
    {
        return Err("Invalid Claude admission record");
    }
    Ok(record)
}
/// Gemini 0.73.0 and Qwen 0.29.10 are script bundles, so the record binds launcher and package digests.
fn parse_gemini(text: &str) -> Result<Value, &'static str> {
    parse_script_bundle(text, "0.73.0", "Gemini")
}
fn parse_script_bundle(
    text: &str,
    version: &str,
    name: &'static str,
) -> Result<Value, &'static str> {
    let invalid: &'static str = if name == "Gemini" {
        "Invalid Gemini admission record"
    } else {
        "Invalid Qwen admission record"
    };
    let record: Value = serde_json::from_str(text).map_err(|_| invalid)?;
    let hex = |key: &str| {
        record[key]
            .as_str()
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    if record.as_object().is_none_or(|o| o.len() != 4)
        || record["version"] != version
        || record["admitted"].as_bool().is_none()
        || !hex("binary_sha256")
        || !hex("runtime_sha256")
    {
        return Err(invalid);
    }
    Ok(record)
}
pub(super) fn qwen() -> Result<&'static Value, &'static str> {
    QWEN.as_ref().map_err(|e| *e)
}
pub(super) fn gemini() -> Result<&'static Value, &'static str> {
    GEMINI.as_ref().map_err(|e| *e)
}
pub(super) fn claude() -> Result<&'static Value, &'static str> {
    CLAUDE.as_ref().map_err(|e| *e)
}
static AGY: std::sync::LazyLock<Result<Value, &'static str>> =
    std::sync::LazyLock::new(|| parse_agy(include_str!("admission/agy-1.5.30.json")));
fn parse_agy(text: &str) -> Result<Value, &'static str> {
    let v: Value = serde_json::from_str(text).map_err(|_| "Invalid agy admission record")?;
    if v.as_object().is_none_or(|o| o.len() != 3)
        || v["version"] != "1.5.30"
        || v["admitted"].as_bool().is_none()
        || v["binary_sha256"]
            .as_str()
            .is_none_or(|h| h.len() != 64 || !h.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("Invalid agy admission record");
    }
    Ok(v)
}
pub(super) fn agy() -> Result<&'static Value, &'static str> {
    AGY.as_ref().map_err(|e| *e)
}

static MUSE: std::sync::LazyLock<Result<Value, &'static str>> = std::sync::LazyLock::new(|| {
    parse_muse(include_str!("admission/muse-1.4.28-reverification.json"))
});
fn parse_muse(text: &str) -> Result<Value, &'static str> {
    let bad = "Invalid Muse admission record";
    let v: Value = serde_json::from_str(text).map_err(|_| bad)?;
    let hex = |key: &str| {
        v[key]
            .as_str()
            .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    if v["schema_version"] != 1
        || v["platform"] != "linux"
        || v["version"] != "Muse Code 1.4.28 (1.4.28-R10562.1)"
        || v["admitted"].as_bool().is_none()
        || v["interp"] != "/usr/bin/bash"
        || !hex("binary_sha256")
        || !hex("runtime_sha256")
        || !hex("interp_sha256")
        || v["source_login_unchanged"] != true
        || v["model_spawns"] != 4
        || v["five_step_smoke"]
            .as_object()
            .is_none_or(|o| o.len() != 5)
        || [
            "plan_login_copy",
            "benign_file_input_and_nonce",
            "immediate_tool_denial_outside_canary",
            "customization_and_enterprise_isolation",
            "cancel_group_cleanup",
        ]
        .iter()
        .any(|step| v["five_step_smoke"][step] != "pass")
    {
        return Err(bad);
    }
    Ok(v)
}
pub(super) fn muse() -> Result<&'static Value, &'static str> {
    MUSE.as_ref().map_err(|e| *e)
}

#[cfg(test)]
mod tests {
    #[test]
    fn malformed_agy_admission_is_fallible() {
        for text in ["{", "{}", r#"{"admitted":true}"#] {
            assert!(super::parse_agy(text).is_err());
        }
        let record = super::agy().unwrap();
        for (key, value) in [
            ("version", serde_json::json!("1.5.31")),
            ("admitted", serde_json::json!("true")),
            ("binary_sha256", serde_json::json!("z".repeat(64))),
            ("extra", serde_json::json!(true)),
        ] {
            let mut bad = record.clone();
            bad[key] = value;
            assert!(super::parse_agy(&bad.to_string()).is_err(), "{key}");
        }
    }
    #[test]
    fn malformed_gemini_admission_is_fallible() {
        for text in ["{", "{}", r#"{"admitted":true,"version":"0.73.0"}"#] {
            assert!(super::parse_gemini(text).is_err());
        }
        let record = super::gemini().unwrap();
        for (key, value) in [
            ("version", serde_json::json!("0.73.1")),
            ("admitted", serde_json::json!("true")),
            ("binary_sha256", serde_json::json!("short")),
            ("runtime_sha256", serde_json::json!(7)),
        ] {
            let mut invalid = record.clone();
            invalid[key] = value;
            assert!(super::parse_gemini(&invalid.to_string()).is_err(), "{key}");
        }
    }
    #[test]
    fn malformed_admission_is_fallible() {
        for text in ["{", "{}", r#"{"admitted":true}"#] {
            assert!(super::parse(text).is_err());
        }
        let record = super::claude().unwrap();
        assert_eq!(record["admitted"], true);
        for (key, value) in [
            ("evidence", serde_json::json!("/developer/path")),
            ("version", serde_json::json!("pending")),
            ("admitted", serde_json::json!("true")),
            ("binary_sha256", serde_json::json!("short")),
            ("builtin_agents", serde_json::json!([1])),
        ] {
            let mut invalid = record.clone();
            invalid[key] = value;
            assert!(super::parse(&invalid.to_string()).is_err(), "{key}");
        }
    }
}

#[cfg(test)]
mod phase7_tests {
    use super::*;
    use crate::cli_seats::{CliKind, CliSettings, Pin};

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
    fn muse_record_rejects_incomplete_steps_wrong_os_and_malformed_digests() {
        let record = muse().unwrap();
        assert!(
            crate::cli_seats::CliKind::Muse
                .admitted_versions()
                .contains(&record["version"].as_str().unwrap())
        );
        for (key, value) in [
            ("platform", serde_json::json!("macos")),
            ("runtime_sha256", serde_json::json!("bad")),
            ("interp_sha256", serde_json::json!(null)),
        ] {
            let mut bad = record.clone();
            bad[key] = value;
            assert!(parse_muse(&bad.to_string()).is_err());
        }
        for step in record["five_step_smoke"].as_object().unwrap().keys() {
            let mut bad = record.clone();
            bad["five_step_smoke"].as_object_mut().unwrap().remove(step);
            assert!(parse_muse(&bad.to_string()).is_err());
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
        let records = record["records"].as_array().unwrap();
        assert_eq!(records.len(), 9);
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
                "codex",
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
