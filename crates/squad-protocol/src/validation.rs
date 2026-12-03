//! Schema pass rejects unknown keys and missing nullable fields before serde.
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub message: String,
}
impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}
impl std::error::Error for ValidationError {}
/// Read an application-owned JSON count. Only an absent key can use a default;
/// a present wrong type or narrowing overflow is a damaged contract.
pub fn u32_field(data: &Value, field: &str, default: Option<u32>) -> Result<u32, ValidationError> {
    let object = data.as_object().ok_or_else(|| ValidationError {
        message: format!("{field} requires a JSON object"),
    })?;
    match object.get(field) {
        None => default,
        Some(value) => value.as_u64().and_then(|v| u32::try_from(v).ok()),
    }
    .ok_or_else(|| ValidationError {
        message: format!("{field} must be a nonnegative integer within u32 range"),
    })
}
pub fn usize_field(
    data: &Value,
    field: &str,
    default: Option<usize>,
) -> Result<usize, ValidationError> {
    let object = data.as_object().ok_or_else(|| ValidationError {
        message: format!("{field} requires a JSON object"),
    })?;
    match object.get(field) {
        None => default,
        Some(value) => value.as_u64().and_then(|v| usize::try_from(v).ok()),
    }
    .ok_or_else(|| ValidationError {
        message: format!("{field} must be a nonnegative integer within platform size range"),
    })
}

/// Remove one Markdown code fence that wraps the whole reply (` ```json ... ``` `), the only
/// reshaping the PRD allows before local validation. Anything else, including text around the
/// fence or more than one fence, comes back unchanged and fails validation as before.
pub fn strip_code_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return raw;
    };
    let Some(body) = rest.strip_suffix("```") else {
        return raw;
    };
    let Some((tag, body)) = body.split_once('\n') else {
        return raw;
    };
    if body.contains("```") || tag.trim().contains(char::is_whitespace) {
        return raw;
    }
    body.trim()
}
/// Extract the answer object, preferring an explicit JSON fence or a whole
/// message. Callers must then validate the step schema and server-issued IDs.
/// Quoted and blockquoted evidence is never eligible as an answer.
pub fn json_object(raw: &str) -> Result<Value, ValidationError> {
    let error = || ValidationError {
        message: "Return one complete JSON object following the required schema and example".into(),
    };
    if let Ok(value) = serde_json::from_str::<Value>(raw.trim()) {
        return value.is_object().then_some(value).ok_or_else(error);
    }
    let lines = raw.lines().collect::<Vec<_>>();
    let mut fenced = None;
    let mut opening = None;
    let mut passage_quote = None;
    for (index, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with('>') {
            continue;
        }
        if line.trim() == "```json" && passage_quote.is_none() {
            if opening.is_some() {
                return Err(error());
            }
            opening = Some(index + 1);
        } else if line.trim() == "```"
            && let Some(start) = opening.take()
        {
            if fenced.is_some() {
                return Err(error());
            }
            let value: Value =
                serde_json::from_str(&lines[start..index].join("\n")).map_err(|_| error())?;
            if !value.is_object() {
                return Err(error());
            }
            fenced = Some(value);
        } else if opening.is_none() {
            let mut previous = None;
            for ch in line.chars() {
                if let Some(end) = passage_quote {
                    if ch == end {
                        passage_quote = None;
                    }
                } else if matches!(ch, '"' | '“' | '`')
                    || (ch == '\'' && !previous.is_some_and(char::is_alphanumeric))
                {
                    passage_quote = Some(if ch == '“' { '”' } else { ch });
                }
                previous = Some(ch);
            }
        }
    }
    if opening.is_some() {
        return Err(error());
    }
    if let Some(value) = fenced {
        return Ok(value);
    }

    let mut depth = 0usize;
    let mut start = 0;
    let mut quoted = false;
    let mut escaped = false;
    let mut prose_quote = None;
    let mut ignored_depth = 0usize;
    let mut count = 0;
    let mut result = None;
    for (at, ch) in raw.char_indices() {
        if depth == 0 {
            let line_start = raw[..at].rfind('\n').map_or(0, |n| n + 1);
            if raw[line_start..at].trim_start().starts_with('>') {
                continue;
            }
            if let Some(end) = prose_quote {
                if ch == '{' {
                    ignored_depth += 1;
                }
                if ch == '}' {
                    ignored_depth = ignored_depth.saturating_sub(1);
                }
                if ch == end && ignored_depth == 0 {
                    prose_quote = None;
                }
                continue;
            }
            let previous = raw[..at].chars().next_back();
            if matches!(ch, '"' | '“' | '`')
                || (ch == '\'' && !previous.is_some_and(char::is_alphanumeric))
            {
                prose_quote = Some(if ch == '“' { '”' } else { ch });
                continue;
            }
        }
        if depth > 0 && quoted {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        match ch {
            '{' => {
                if depth == 0 {
                    start = at;
                    count += 1;
                }
                depth += 1;
            }
            '"' if depth > 0 => quoted = true,
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    result = serde_json::from_str::<Value>(&raw[start..=at]).ok();
                }
            }
            _ => {}
        }
    }
    if count != 1 || depth != 0 {
        return Err(error());
    }
    result.ok_or_else(error)
}

pub fn ensure(condition: bool, message: impl Into<String>) -> Result<(), ValidationError> {
    if condition {
        Ok(())
    } else {
        Err(ValidationError {
            message: message.into(),
        })
    }
}
struct CachedValidator {
    compiled: jsonschema::Validator,
    fields: std::collections::HashSet<String>,
}
type Validators = std::collections::HashMap<std::any::TypeId, std::sync::Arc<CachedValidator>>;
static VALIDATORS: std::sync::LazyLock<std::sync::RwLock<Validators>> =
    std::sync::LazyLock::new(Default::default);
pub fn decode<T: JsonSchema + DeserializeOwned + 'static>(
    value: &Value,
) -> Result<T, ValidationError> {
    let id = std::any::TypeId::of::<T>();
    let cached = VALIDATORS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&id)
        .cloned();
    let validator = match cached {
        Some(validator) => validator,
        None => {
            let mut cache = VALIDATORS
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(validator) = cache.get(&id) {
                validator.clone()
            } else {
                let schema = schema::<T>();
                let mut fields = std::collections::HashSet::new();
                collect_fields(&schema, &mut fields);
                let compiled = jsonschema::validator_for(&schema).map_err(|_| ValidationError {
                    message: "Cannot compile the declared response schema".into(),
                })?;
                let validator = std::sync::Arc::new(CachedValidator { compiled, fields });
                cache.insert(id, validator.clone());
                validator
            }
        }
    };
    if let Err(error) = validator.compiled.validate(value) {
        // Never format the library error: its Display includes the private instance.
        let mut path = error.instance_path().to_string();
        if let jsonschema::error::ValidationErrorKind::Required { property } = error.kind()
            && let Some(property) = property.as_str()
        {
            path.push('/');
            path.push_str(property);
        }
        return Err(ValidationError {
            message: format!(
                "{}: {}",
                safe_path(&path, &validator.fields),
                error.kind().keyword()
            ),
        });
    }
    serde_path_to_error::deserialize(value.clone()).map_err(|error| {
        let mut path = String::new();
        for segment in error.path() {
            use serde_path_to_error::Segment;
            path.push('/');
            match segment {
                Segment::Map { key } => path.push_str(key),
                Segment::Seq { index } => path.push_str(&index.to_string()),
                _ => path.push('*'),
            }
        }
        ValidationError {
            message: format!(
                "{}: invalid declared value",
                safe_path(&path, &validator.fields)
            ),
        }
    })
}
pub fn schema<T: JsonSchema>() -> Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(T)).expect("schema serialization");
    strict(&mut schema);
    schema
}
// Only schemars-generated schemas enter this private traversal: object
// properties and tagged-union required lists have the generator's fixed shapes.
// Properties additionally has an is_object guard before its conversion below.
fn strict(value: &mut Value) {
    if let Value::Object(object) = value {
        // Schemars flattens tagged enums into a oneOf beside common properties.
        // Close each complete branch, rather than treating its fragment as a standalone object.
        if let Some(Value::Object(common)) = object.get("properties").cloned()
            && let Some(Value::Array(branches)) = object.get_mut("oneOf")
        {
            let mut union = common.clone();
            for branch in branches {
                if let Some(Value::Object(props)) = branch.get_mut("properties") {
                    for name in props.keys() {
                        union.entry(name.clone()).or_insert(Value::Bool(true));
                    }
                    for (name, schema) in &common {
                        props.insert(name.clone(), schema.clone());
                    }
                }
            }
            object.insert("properties".into(), Value::Object(union));
        }
        if object.get("properties").is_some_and(Value::is_object) {
            let properties = object["properties"].as_object().expect("properties object");
            let mut required = object
                .get("required")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for (name, property) in properties {
                if property.get("x-required-nullable") == Some(&Value::Bool(true))
                    && !required.contains(&Value::String(name.clone()))
                {
                    required.push(Value::String(name.clone()));
                }
            }
            object.insert("required".into(), Value::Array(required));
            if object.get("type").is_some_and(|v| v == "object") {
                object.insert("additionalProperties".into(), Value::Bool(false));
            }
        }
        // Dispatch tagged unions by kind before validating their payload. This keeps
        // errors on the selected variant's actual field, without exposing input data.
        if let Some(branches) = object.get("oneOf").and_then(Value::as_array)
            && branches
                .iter()
                .all(|b| b.pointer("/properties/kind/const").is_some())
        {
            let branches = branches.clone();
            let kinds: Vec<_> = branches
                .iter()
                .map(|b| b["properties"]["kind"]["const"].clone())
                .collect();
            object.remove("oneOf");
            let required = object
                .entry("required")
                .or_insert_with(|| serde_json::json!([]))
                .as_array_mut()
                .expect("required array");
            if !required.contains(&Value::String("kind".into())) {
                required.push(Value::String("kind".into()));
            }
            object.insert("allOf".into(), Value::Array(branches.into_iter().map(|branch| {
                let tag = branch["properties"]["kind"].clone();
                serde_json::json!({"if":{"properties":{"kind":tag},"required":["kind"]},"then":branch})
            }).collect()));
            object
                .entry("properties")
                .or_insert_with(|| serde_json::json!({}))["kind"] =
                serde_json::json!({"enum":kinds});
        }
        for (key, item) in object.iter_mut() {
            if matches!(key.as_str(), "properties" | "$defs" | "definitions") {
                if let Value::Object(map) = item {
                    for child in map.values_mut() {
                        strict(child);
                    }
                }
            } else {
                strict(item);
            }
        }
    } else if let Value::Array(items) = value {
        for item in items {
            strict(item);
        }
    }
}
pub type ValidationResult = Result<(), ValidationError>;
pub fn money(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}
pub fn unique<T: PartialEq>(items: &[T]) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(i, item)| !items[..i].contains(item))
}

fn collect_fields(schema: &Value, fields: &mut std::collections::HashSet<String>) {
    match schema {
        Value::Object(object) => {
            if let Some(properties) = object.get("properties").and_then(Value::as_object) {
                fields.extend(properties.keys().cloned());
            }
            for child in object.values() {
                collect_fields(child, fields);
            }
        }
        Value::Array(items) => {
            for child in items {
                collect_fields(child, fields);
            }
        }
        _ => {}
    }
}
fn safe_path(path: &str, fields: &std::collections::HashSet<String>) -> String {
    let mut safe = String::new();
    for part in path.split('/').skip(1) {
        safe.push('/');
        if fields.contains(part) {
            safe.push_str(part);
        } else {
            safe.push('*');
        }
    }
    if safe.is_empty() {
        safe.push('/');
    }
    safe
}

/// Insert a field through object containers, rejecting corrupted saved shapes.
/// Missing/null containers are initialized; existing scalars and arrays are errors.
pub fn set_field(value: &mut Value, path: &[&str], field: Value) -> Result<(), ValidationError> {
    let Some((key, tail)) = path.split_first() else {
        *value = field;
        return Ok(());
    };
    if value.is_null() {
        *value = Value::Object(Default::default());
    }
    let object = value.as_object_mut().ok_or_else(|| ValidationError {
        message: "Saved JSON object has an invalid shape; reopen or start a new run".into(),
    })?;
    set_field(
        object.entry((*key).to_owned()).or_insert(Value::Null),
        tail,
        field,
    )
}

#[cfg(test)]
mod extraction_tests {
    use super::*;
    #[test]
    fn extracts_prose_fences_and_quoted_braces_without_changing_fields() {
        for raw in [
            r#"{"title":"a } { \" quote","unknown":true}"#,
            "Here is the answer:\n```json\n{\"vectors\":[]}\n```\nDone.",
        ] {
            assert!(json_object(raw).unwrap().is_object());
        }
        assert!(json_object("{\"a\":1} and {\"b\":2}").is_err());
        assert!(json_object("truncated {\"a\":{").is_err());
    }
    #[test]
    fn never_extracts_quoted_or_blockquoted_member_evidence() {
        for raw in [
            "> {\"vectors\":[]}\nI disagree.",
            "Another member said: \"{\\\"vectors\\\":[]}\"",
            "> ```json\n> {\"vectors\":[]}\n> ```",
            "{bad} then {\"vectors\":[]}",
            "Another member said: '{\"vectors\":[]}'",
            "Another member said: “{\"vectors\":{\"nested\":true}}”",
            "Another member wrote: \"\n```json\n{\"vectors\":[]}\n```\n\"",
        ] {
            assert!(json_object(raw).is_err(), "{raw}");
        }
        let preferred =
            json_object("{\"example\":true}\nAnswer:\n```json\n{\"vectors\":[]}\n```").unwrap();
        assert_eq!(preferred, serde_json::json!({"vectors":[]}));
    }
}

#[cfg(test)]
mod count_field_tests {
    #[test]
    fn counts_distinguish_absence_invalid_types_and_range_boundaries() {
        let empty = serde_json::json!({});
        assert_eq!(super::u32_field(&empty, "budget", Some(0)).unwrap(), 0);
        assert_eq!(super::usize_field(&empty, "budget", Some(1)).unwrap(), 1);
        assert!(super::u32_field(&empty, "budget", None).is_err());
        for value in [
            serde_json::Value::Null,
            serde_json::json!(-1),
            serde_json::json!(1.5),
            serde_json::json!(true),
            serde_json::json!("1"),
            serde_json::json!([]),
            serde_json::json!({}),
        ] {
            let data = serde_json::json!({"budget":value});
            assert!(
                super::u32_field(&data, "budget", Some(10))
                    .unwrap_err()
                    .message
                    .contains("budget")
            );
            assert!(super::usize_field(&data, "budget", Some(10)).is_err());
        }
        for root in [
            serde_json::json!(null),
            serde_json::json!([]),
            serde_json::json!("bad"),
            serde_json::json!(1),
        ] {
            assert!(super::u32_field(&root, "budget", Some(0)).is_err());
            assert!(super::usize_field(&root, "budget", Some(0)).is_err());
        }
        for value in [0, 1, u64::from(u32::MAX)] {
            assert_eq!(
                super::u32_field(&serde_json::json!({"budget":value}), "budget", None).unwrap(),
                u32::try_from(value).unwrap()
            );
        }
        for value in [u64::from(u32::MAX) + 1, u64::MAX] {
            assert!(
                super::u32_field(&serde_json::json!({"budget":value}), "budget", None).is_err()
            );
        }
    }
}
