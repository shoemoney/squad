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
                settings.proven.insert(kind, "invented:proof".into());
                assert!(!crate::cli_seats::admitted(kind, &settings));
                let pin = Pin {
                    bin: "/not/run".into(),
                    sha256: String::new(),
                    version: entry["version"].as_str().unwrap().into(),
                    runtime_sha256: None,
                    interp: None,
                    interp_sha256: None,
                };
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
