//! Human presentation only. Stored documents and machine records remain intact.
use serde_json::Value;
use std::collections::BTreeMap;

pub fn text(source: &str) -> String {
    let clean = squad_tui::markdown::sanitize(source);
    let source = if let Ok(value) = serde_json::from_str::<Value>(&clean)
        && (value.is_object() || value.is_array())
    {
        let mut lines = Vec::new();
        public_json(&value, &mut lines);
        if lines.is_empty() {
            "Details are available with --json.".to_owned()
        } else {
            lines.join("\n")
        }
    } else {
        clean
    };
    let mut aliases = BTreeMap::new();
    let mut output = String::new();
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let mut replaced = false;
        for size in [36, 32] {
            if let Some(candidate) = rest.get(..size)
                && candidate.is_ascii()
                && uuid::Uuid::parse_str(candidate).is_ok()
                && (at == 0 || !source.as_bytes()[at-1].is_ascii_alphanumeric())
                && rest.as_bytes().get(size).is_none_or(|c| !c.is_ascii_alphanumeric())
                // A real saved path must remain copyable, even if chosen by the user.
                && !source[..at].rsplit(char::is_whitespace).next().unwrap_or("").contains(['/', '\\'])
                && !rest.split_whitespace().next().unwrap_or("").contains(['/', '\\'])
            {
                let next = aliases.len() + 1;
                let number = *aliases.entry(candidate.to_owned()).or_insert(next);
                output.push_str(&format!("reference {number}"));
                at += size;
                replaced = true;
                break;
            }
        }
        if replaced {
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_ascii_uppercase() {
            let end = rest
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(rest.len());
            let token = &rest[..end];
            let code = serde_json::from_value::<squad_protocol::ErrorCode>(Value::String(
                token.to_owned(),
            ))
            .is_ok();
            if token.contains('_') && code {
                output.push_str(&token.to_ascii_lowercase().replace('_', " "));
            } else {
                output.push_str(token);
            }
            at += end;
        } else {
            output.push(ch);
            at += ch.len_utf8();
        }
    }
    output
}

fn public_json(value: &Value, lines: &mut Vec<String>) {
    match value {
        Value::String(text) => lines.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                public_json(item, lines);
            }
        }
        Value::Object(fields) => {
            for key in [
                "title", "nick", "name", "status", "outcome", "message", "text", "content", "body",
                "summary", "reason", "notice", "models", "members", "error", "errors", "warnings",
            ] {
                if let Some(value) = fields.get(key) {
                    public_json(value, lines);
                }
            }
        }
        _ => {}
    }
}

pub fn document(source: &str) -> String {
    let mut output = String::new();
    let mut comment = false;
    let mut details = false;
    for line in source.lines() {
        if line.contains("<!--") {
            comment = true;
        }
        if line.contains("<details") {
            details = true;
        }
        if !comment && !details {
            output.push_str(line);
            output.push('\n');
        }
        if line.contains("-->") {
            comment = false;
        }
        if line.contains("</details>") {
            details = false;
        }
    }
    text(&output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_references_are_stable_without_changing_copyable_paths() {
        let id = "01900000-0000-7000-8000-000000000001";
        assert_eq!(
            text(&format!("{id} links {id}: WORK_CANCELLED")),
            "reference 1 links reference 1: work cancelled"
        );
        assert_eq!(
            text(&format!("/tmp/{id}/report.md")),
            format!("/tmp/{id}/report.md")
        );
        assert_eq!(
            text(&format!("Saved: /tmp/report-{id}.md")),
            format!("Saved: /tmp/report-{id}.md")
        );
    }
    #[test]
    fn machine_metadata_is_not_a_human_json_fallback() {
        assert_eq!(text("42"), "42");
        assert_eq!(text("true"), "true");
        let result =
            text(r#"{"workId":"private","providerRequestId":"private","message":"Try again"}"#);
        assert_eq!(result, "Try again");
        assert_eq!(
            text("Set OPENROUTER_API_KEY; PROVIDER_ERROR"),
            "Set OPENROUTER_API_KEY; provider error"
        );
    }
}
