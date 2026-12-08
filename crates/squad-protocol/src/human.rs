//! Human-readable labels for wire enums, so user-facing text never shows Rust `Debug` output.
use serde::Serialize;

/// Shown in place of a value that is absent.
pub const NONE_LABEL: &str = "—";

/// Turns a wire token such as `inProgress`, `IN_PROGRESS` or `in_progress` into `in progress`.
pub fn humanize(token: &str) -> String {
    let explanation = match token {
        "no_shared_done" => Some("The squad did not agree on completion criteria."),
        "insufficient_done" => Some("Too few members supplied usable completion criteria."),
        "insufficient_trees" => Some("Too few members supplied usable build plans."),
        "judge_failed" => Some("The judge could not finish this step."),
        "insufficient_attacks" => Some("Too few members supplied usable findings."),
        "daily_max_reached" => Some("This step would exceed today's spending limit."),
        "tree cycle or depth exceeds four" => {
            Some("The build plan has circular dependencies or too many nested steps.")
        }
        _ => None,
    };
    if let Some(explanation) = explanation {
        return explanation.into();
    }
    if token.chars().count() == 1 {
        return token.to_string();
    }
    let mut out = String::with_capacity(token.len() + 4);
    let mut prev_lower = false;
    for ch in token.chars() {
        if ch == '_' || ch == '-' {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            prev_lower = false;
            continue;
        }
        if ch.is_uppercase() && prev_lower && !out.ends_with(' ') {
            out.push(' ');
        }
        prev_lower = ch.is_lowercase() || ch.is_ascii_digit();
        out.extend(ch.to_lowercase());
    }
    out.trim().to_string()
}

/// Readable label for any serializable value: unit enums become lowercase words, null becomes a dash, lists are comma joined and other shapes fall back to JSON.
pub fn label<T: Serialize + ?Sized>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(v) => label_value(&v),
        Err(_) => NONE_LABEL.to_string(),
    }
}

/// Like [`label`], but an absent value renders as the dash.
pub fn label_opt<T: Serialize>(value: &Option<T>) -> String {
    value.as_ref().map_or_else(|| NONE_LABEL.to_string(), label)
}

/// Comma-joined display forms of a list, or the dash when it is empty.
pub fn list_label<T: std::fmt::Display>(items: &[T]) -> String {
    if items.is_empty() {
        return NONE_LABEL.to_string();
    }
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The nick (or reserved name) of an optional actor, or the dash when unknown.
pub fn actor_label(actor: &Option<crate::Actor>) -> String {
    actor
        .as_ref()
        .map_or_else(|| NONE_LABEL.to_string(), ToString::to_string)
}

/// Keep a finding's description only when it adds information to its title.
/// Whitespace, case and terminal sentence punctuation do not make a new detail.
pub fn distinct_finding_description<'a>(title: &str, description: &'a str) -> Option<&'a str> {
    let normalize = |text: &str| {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .trim_end_matches(['.', '!', '?', ':', ';', '。', '！', '？'])
            .trim_end()
            .to_lowercase()
    };
    let description = description.trim();
    (!description.is_empty() && normalize(title) != normalize(description)).then_some(description)
}

/// Project Markdown finding lists without a repeated title sentence. Code fences
/// and other sections retain their original bytes, including full evidence.
pub fn deduplicate_finding_descriptions(markdown: &str) -> String {
    fn bullet(line: &str) -> Option<String> {
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];
        let (marker, rest) = ["- ", "* ", "• "]
            .into_iter()
            .find_map(|marker| trimmed.strip_prefix(marker).map(|rest| (marker, rest)))
            .or_else(|| {
                let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
                if digits > 0
                    && (trimmed[digits..].starts_with(". ") || trimmed[digits..].starts_with(") "))
                {
                    Some((&trimmed[..digits + 2], &trimmed[digits + 2..]))
                } else {
                    None
                }
            })?;
        let (title, body, bold) = if let Some(rest) = rest.strip_prefix("**") {
            let (title, body) = rest.split_once("**")?;
            (
                title.trim().trim_end_matches(':').trim(),
                body.trim_start().trim_start_matches(':').trim_start(),
                true,
            )
        } else {
            let (title, body) = rest.split_once(": ")?;
            (title.trim(), body, false)
        };
        if title.is_empty() || body.is_empty() {
            return None;
        }
        // Preserve unusually large rows verbatim. Normalization is bounded even
        // for adversarial single-line findings containing many sentence markers.
        if title.len() > 8_192 || body.len() > 8_192 {
            return None;
        }
        let end = std::iter::once(body.len())
            .chain(
                body.char_indices()
                    .filter(|(_, c)| matches!(c, '.' | '!' | '?' | '。' | '！' | '？'))
                    .map(|(i, c)| i + c.len_utf8())
                    .take(32),
            )
            .find(|&end| {
                distinct_finding_description(title, &body[..end]).is_none()
                    && (end == body.len() || body[end..].starts_with(char::is_whitespace))
            })?;
        let rest = body[end..].trim();
        let punctuation = if title.ends_with(['.', '!', '?', '。', '！', '？']) {
            ""
        } else {
            "."
        };
        let title = if bold {
            format!("**{title}**")
        } else {
            title.to_owned()
        };
        Some(format!(
            "{indent}{marker}{title}{punctuation}{}",
            if rest.is_empty() {
                String::new()
            } else {
                format!(" {rest}")
            }
        ))
    }
    let mut out = String::with_capacity(markdown.len());
    let mut risk_level = None;
    let mut fence: Option<(char, usize)> = None;
    for raw in markdown.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\r', '\n']);
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|c| *c == marker).count();
        if matches!(marker, '`' | '~') && count >= 3 {
            if let Some((open, n)) = fence {
                if marker == open && count >= n && trimmed[count..].trim().is_empty() {
                    fence = None;
                }
            } else {
                fence = Some((marker, count));
            }
            out.push_str(raw);
            continue;
        }
        if fence.is_some() {
            out.push_str(raw);
            continue;
        }
        if marker == '#' && (1..=6).contains(&count) && trimmed[count..].starts_with(' ') {
            let heading = trimmed[count..]
                .trim()
                .trim_end_matches('#')
                .trim()
                .to_lowercase();
            if matches!(
                heading.as_str(),
                "risks addressed"
                    | "risks still open"
                    | "risks"
                    | "findings"
                    | "open findings"
                    | "surviving findings"
                    | "what survived"
            ) {
                risk_level = Some(count);
            } else if risk_level.is_some_and(|level| count <= level) {
                risk_level = None;
            }
        }
        if risk_level.is_some()
            && let Some(clean) = bullet(line)
        {
            out.push_str(&clean);
            if raw.ends_with("\r\n") {
                out.push_str("\r\n");
            } else if raw.ends_with('\n') {
                out.push('\n');
            }
        } else {
            out.push_str(raw);
        }
    }
    out
}

fn label_value(v: &serde_json::Value) -> String {
    use serde_json::Value;
    match v {
        Value::Null => NONE_LABEL.to_string(),
        Value::String(s) if s == "unruled_kept" => "Unruled, kept".into(),
        Value::String(s) => humanize(s),
        Value::Bool(b) => if *b { "yes" } else { "no" }.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) if items.is_empty() => NONE_LABEL.to_string(),
        Value::Array(items) => items.iter().map(label_value).collect::<Vec<_>>().join(", "),
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| format!("{}: {}", humanize(k), label_value(v)))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn humanizes_wire_tokens() {
        assert_eq!(humanize("inProgress"), "in progress");
        assert_eq!(humanize("DAILY_MAX_REACHED"), "daily max reached");
        assert_eq!(humanize("not_found"), "not found");
        assert_eq!(humanize("Idle"), "idle");
    }
    #[test]
    fn labels_values() {
        assert_eq!(label(&"Idle"), "idle");
        assert_eq!(label(&"inProgress"), "in progress");
        assert_eq!(label(&Option::<String>::None), NONE_LABEL);
        assert_eq!(label(&vec!["a", "b"]), "a, b");
    }
}

#[cfg(test)]
mod finding_description_tests {
    use super::distinct_finding_description;
    #[test]
    fn repeated_titles_are_not_descriptions_but_distinct_evidence_is_preserved() {
        let title = "Stale worker can commit twice";
        for detail in [
            title,
            "Stale worker can commit twice.",
            "  stale worker can\ncommit twice!  ",
            "",
        ] {
            assert_eq!(distinct_finding_description(title, detail), None);
        }
        let detail = "Stale worker can commit twice after its lease expires.";
        assert_eq!(distinct_finding_description(title, detail), Some(detail));
        assert_eq!(
            distinct_finding_description("界 can fail", "界 can fail。"),
            None
        );
    }
}

#[cfg(test)]
mod finding_markdown_tests {
    use super::deduplicate_finding_descriptions;
    #[test]
    fn only_duplicate_finding_sentences_are_removed_and_code_records_are_unchanged() {
        let source = "## Risks addressed\n- **Stale worker can commit twice:** Stale worker can commit twice. Raised by alpha. Fence writes.\n- Unique evidence: Unique evidence after expiry.\n- Empty evidence: Empty evidence\n1. Numbered risk: Numbered risk.\n- **Question?**: Question?\n```md\n- **Raw record:** Raw record.\n```\n## Overview\n- **Repeated prose:** Repeated prose.\n";
        let shown = deduplicate_finding_descriptions(source);
        assert!(
            shown.contains("- **Stale worker can commit twice**. Raised by alpha. Fence writes.")
        );
        assert!(shown.contains("Unique evidence: Unique evidence after expiry."));
        assert!(shown.contains("- Empty evidence.\n"));
        assert!(shown.contains("1. Numbered risk.\n"));
        assert!(shown.contains("- **Question?**\n"));
        assert!(shown.contains("```md\n- **Raw record:** Raw record.\n```"));
        assert!(shown.contains("## Overview\n- **Repeated prose:** Repeated prose."));
        assert_eq!(deduplicate_finding_descriptions(&shown), shown);
    }
    #[test]
    fn oversized_single_line_findings_keep_their_bytes_without_unbounded_sentence_scans() {
        let source = format!("## Findings\n- Important: {}\n", "x. ".repeat(100_000));
        assert_eq!(deduplicate_finding_descriptions(&source), source);
    }
}
