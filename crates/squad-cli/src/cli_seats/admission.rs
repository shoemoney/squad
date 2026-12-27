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
    let invalid: &'static str = match name {
        "Gemini" => "Invalid Gemini admission record",
        "Codex" => "Invalid Codex admission record",
        _ => "Invalid Qwen admission record",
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
/// The release folder is inventoried, so the record binds the binary and the folder.
static CODEX: std::sync::LazyLock<Result<Value, &'static str>> = std::sync::LazyLock::new(|| {
    parse_script_bundle(
        include_str!("admission/codex-0.180.0.json"),
        "codex-cli 0.180.0",
        "Codex",
    )
});
pub(super) fn codex() -> Result<&'static Value, &'static str> {
    CODEX.as_ref().map_err(|e| *e)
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

/// One shipped Muse qualification: a record and the receipt it is bound to.
struct MuseShipped {
    version: &'static str,
    payload: &'static str,
    record: &'static str,
    receipt: &'static str,
    /// The 1.4.28 receipt predates `qualified_on`; its record carries the date.
    dated_receipt: bool,
}
/// Recommended release first. Each entry is checked on its own; fields never mix.
const MUSE_SHIPPED: &[MuseShipped] = &[
    MuseShipped {
        version: "Muse Code 1.5.1 (1.5.1-R11278.1)",
        payload: "muse-bin-1.5.1-R11278.1",
        record: include_str!("admission/muse-1.5.1-reverification.json"),
        receipt: include_str!("admission/muse-1.5.1-receipt.json"),
        dated_receipt: true,
    },
    MuseShipped {
        version: "Muse Code 1.4.28 (1.4.28-R10562.1)",
        payload: "muse-bin-1.4.28-R10562.1",
        record: include_str!("admission/muse-1.4.28-reverification.json"),
        receipt: include_str!("admission/muse-1.4.28-receipt.json"),
        dated_receipt: false,
    },
];
static MUSE: std::sync::LazyLock<Result<Vec<Value>, &'static str>> =
    std::sync::LazyLock::new(|| {
        MUSE_SHIPPED
            .iter()
            .map(|entry| parse_muse(entry.record))
            .collect()
    });
const MUSE_CHECKS: [&str; 5] = [
    "headless, file input, nonce-framed answer and private plan login",
    "immediate tool denial and unchanged outside canary",
    "user/project hooks, MCP, skills, memory and plugin isolation",
    "streamed cancellation, group reap and private-home cleanup",
    "system paths refused and enterprise inventory absent before every model turn",
];
fn muse_entry(version: &str) -> Option<&'static MuseShipped> {
    MUSE_SHIPPED.iter().find(|entry| entry.version == version)
}
fn parse_muse(text: &str) -> Result<Value, &'static str> {
    let bad = "Invalid Muse admission record";
    let v: Value = serde_json::from_str(text).map_err(|_| bad)?;
    let entry = v["version"].as_str().and_then(muse_entry).ok_or(bad)?;
    parse_muse_receipt(text, entry.receipt)
}
fn parse_muse_receipt(text: &str, receipt_text: &str) -> Result<Value, &'static str> {
    let bad = "Invalid Muse admission record";
    let v: Value = serde_json::from_str(text).map_err(|_| bad)?;
    let hex = |key: &str| {
        v[key]
            .as_str()
            .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    let entry = v["version"].as_str().and_then(muse_entry).ok_or(bad)?;
    if v["schema_version"] != 1
        || v["platform"] != "linux"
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
    use sha2::{Digest, Sha256};
    let receipt: Value = serde_json::from_str(receipt_text).map_err(|_| bad)?;
    let provenance = &receipt["provenance"];
    let binding = format!(
        "{}:{}:{}:{}",
        v["version"].as_str().ok_or(bad)?,
        v["binary_sha256"].as_str().ok_or(bad)?,
        v["runtime_sha256"].as_str().ok_or(bad)?,
        v["interp_sha256"].as_str().ok_or(bad)?
    );
    if v["qualification_receipt_sha256"] != format!("{:x}", Sha256::digest(receipt_text.as_bytes()))
        || receipt["binding"] != binding
        || receipt["checks"] != serde_json::json!(MUSE_CHECKS)
        || receipt["model_spawns"] != v["model_spawns"]
        || receipt["invoker_login_untouched"] != v["source_login_unchanged"]
        || receipt["invoker_login_before_sha256"] != receipt["invoker_login_after_sha256"]
        || receipt["post_writeback_plan_login_valid"] != true
        || receipt["saved_seats_file_exists"] != false
        || [
            ("muse_version", "version"),
            ("muse_binary_sha256", "binary_sha256"),
            ("muse_runtime_sha256", "runtime_sha256"),
            ("muse_interpreter", "interp"),
            ("muse_interpreter_sha256", "interp_sha256"),
        ]
        .iter()
        .any(|(theirs, ours)| provenance[theirs] != v[ours])
        || (entry.dated_receipt && receipt["qualified_on"] != v["qualified_on"])
        || v["qualification_squad_commit"] != provenance["squad_commit"]
        || v["qualification_squad_binary_sha256"] != provenance["squad_binary_sha256"]
        || v["runtime_manifest"] != serde_json::json!([".muse-version", entry.payload])
    {
        return Err(bad);
    }
    Ok(v)
}
/// Every shipped Muse record, recommended release first.
pub(super) fn muse_records() -> Result<&'static [Value], &'static str> {
    MUSE.as_deref().map_err(|e| *e)
}
/// The one record for this reported version, if Squad ships one.
pub(super) fn muse(version: &str) -> Result<Option<&'static Value>, &'static str> {
    Ok(muse_records()?.iter().find(|r| r["version"] == version))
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
mod muse_tests {
    use super::*;
    #[test]
    fn shipped_muse_records_match_generated_receipt_schema_and_binding() {
        assert_eq!(muse_records().unwrap().len(), MUSE_SHIPPED.len());
        assert_eq!(
            MUSE_SHIPPED.iter().map(|e| e.version).collect::<Vec<_>>(),
            crate::cli_seats::CliKind::Muse.admitted_versions()
        );
        for (record, entry) in muse_records().unwrap().iter().zip(MUSE_SHIPPED) {
            assert_eq!(record["version"], entry.version);
            let receipt: Value = serde_json::from_str(entry.receipt).unwrap();
            assert_eq!(receipt["checks"], serde_json::json!(MUSE_CHECKS));
            for key in [
                "qualification_receipt_sha256",
                "qualification_squad_commit",
                "qualification_squad_binary_sha256",
                "binary_sha256",
                "runtime_sha256",
                "interp_sha256",
            ] {
                let mut altered = record.clone();
                altered[key] = serde_json::json!("0".repeat(64));
                assert!(parse_muse(&altered.to_string()).is_err(), "{key}");
            }
        }
    }
    #[test]
    fn muse_record_rejects_incomplete_steps_wrong_os_and_malformed_digests() {
        for record in muse_records().unwrap() {
            for (key, value) in [
                ("version", serde_json::json!("Muse Code 0.0.1 (0.0.1-R1)")),
                ("platform", serde_json::json!("macos")),
                ("runtime_sha256", serde_json::json!("bad")),
                ("interp_sha256", serde_json::json!(null)),
                (
                    "runtime_manifest",
                    serde_json::json!([".muse-version", "muse-bin-other"]),
                ),
            ] {
                let mut bad = record.clone();
                bad[key] = value;
                assert!(parse_muse(&bad.to_string()).is_err(), "{key}");
            }
            for step in record["five_step_smoke"].as_object().unwrap().keys() {
                let mut bad = record.clone();
                bad["five_step_smoke"].as_object_mut().unwrap().remove(step);
                assert!(parse_muse(&bad.to_string()).is_err());
            }
        }
    }
}

#[cfg(test)]
mod receipt_mutation_tests {
    /// Each provenance field and the date must agree with the record, even when
    /// the receipt digest has been recomputed.
    #[test]
    fn muse_rejects_a_receipt_that_disagrees_with_its_record() {
        use sha2::{Digest, Sha256};
        for entry in super::MUSE_SHIPPED {
            let refused = |change: &dyn Fn(&mut serde_json::Value)| {
                let mut receipt: serde_json::Value = serde_json::from_str(entry.receipt).unwrap();
                change(&mut receipt);
                let text = receipt.to_string();
                let mut record = super::muse(entry.version).unwrap().unwrap().clone();
                record["qualification_receipt_sha256"] =
                    serde_json::json!(format!("{:x}", Sha256::digest(text.as_bytes())));
                super::parse_muse_receipt(&record.to_string(), &text).is_err()
            };
            // Re-serialising alone is accepted, so each refusal is the field's.
            assert!(!refused(&|_| {}), "{}", entry.version);
            for field in [
                "muse_version",
                "muse_binary_sha256",
                "muse_runtime_sha256",
                "muse_interpreter",
                "muse_interpreter_sha256",
            ] {
                assert!(
                    refused(&|r| r["provenance"][field] = serde_json::json!("other")),
                    "{} {field}",
                    entry.version
                );
            }
            if entry.dated_receipt {
                assert!(refused(
                    &|r| r["qualified_on"] = serde_json::json!("2000-01-01")
                ));
                assert!(refused(&|r| {
                    r.as_object_mut().unwrap().remove("qualified_on");
                }));
            } else {
                let receipt: serde_json::Value = serde_json::from_str(entry.receipt).unwrap();
                assert!(receipt.get("qualified_on").is_none());
            }
        }
    }
    #[test]
    fn muse_rejects_receipt_mutation_even_with_recomputed_digest() {
        use sha2::{Digest, Sha256};
        for entry in super::MUSE_SHIPPED {
            for (field, value) in [
                ("saved_seats_file_exists", serde_json::json!(true)),
                ("model_spawns", serde_json::json!(3)),
                ("post_writeback_plan_login_valid", serde_json::json!(false)),
            ] {
                let mut receipt: serde_json::Value = serde_json::from_str(entry.receipt).unwrap();
                receipt[field] = value;
                let text = receipt.to_string();
                let mut record = super::muse(entry.version).unwrap().unwrap().clone();
                record["qualification_receipt_sha256"] =
                    serde_json::json!(format!("{:x}", Sha256::digest(text.as_bytes())));
                assert!(
                    super::parse_muse_receipt(&record.to_string(), &text).is_err(),
                    "{field}"
                );
            }
        }
    }
}
