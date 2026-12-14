//! Shipped qualification data, parsed once without panicking on a bad record.
use serde_json::Value;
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
pub(super) fn claude() -> Result<&'static Value, &'static str> {
    CLAUDE.as_ref().map_err(|e| *e)
}
#[cfg(test)]
mod tests {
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
