//! Final presentation rules shared by saved results and full evidence exports.
//! This boundary never reads runtime state or changes the underlying evidence.
use regex::Regex;
use std::{collections::BTreeMap, fmt::Write, sync::LazyLock};
use unicode_width::UnicodeWidthStr;

static OPAQUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:[[:xdigit:]]{8}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{12}|[[:xdigit:]]{8,})\b")
        .expect("constant identity pattern")
});
static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Z][A-Z0-9]+(?:_[A-Z0-9]+)+\b").expect("constant reason pattern")
});
static HTML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<!--.*?-->|</?[A-Za-z][^>]*>").expect("constant HTML pattern")
});

/// Resolve retained anonymous item headings in older committed exports too.
pub(super) fn resolve_titles(markdown: &str) -> String {
    let mut named = markdown.to_owned();
    let lines: Vec<_> = markdown.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if let Some(id) = line.strip_prefix("## ")
            && OPAQUE.find(id).is_some_and(|m| m.as_str() == id)
            && let Some(title) = lines[i + 1..].iter().find(|l| !l.trim().is_empty())
            && !title.starts_with('#')
        {
            named = named.replace(id, title);
        }
    }
    named
}

pub(super) fn replace_word(text: &str, id: &str, title: &str) -> String {
    Regex::new(&format!(r"\b{}\b", regex::escape(id)))
        .expect("escaped identity")
        .replace_all(text, regex::NoExpand(title))
        .into_owned()
}

static SHORT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b([HCOSIRGDocP])([0-9]+)\b").expect("constant short identity pattern")
});

/// Format prose without turning an internal identity into a shorter internal identity.
/// Unknown references get stable generated labels; known titles are resolved by
/// the typed mode projection before reaching this boundary.
pub(super) fn document(markdown: &str) -> String {
    let markdown = markdown
        .replace("<details>", "")
        .replace("</details>", "")
        .replace("<summary>Evidence and provenance</summary>", "")
        .replace("## Appendix: evidence and provenance", "## Run details");
    let markdown = HTML.replace_all(&markdown, |caps: &regex::Captures<'_>| {
        if caps[0].starts_with("<!--") {
            String::new()
        } else {
            caps[0].replace('<', "&lt;").replace('>', "&gt;")
        }
    });
    let (body, details) = markdown
        .split_once("\n## Run details\n")
        .unwrap_or((&markdown, ""));
    let mut references = BTreeMap::<String, String>::new();
    let body = OPAQUE.replace_all(body, |caps: &regex::Captures<'_>| {
        let number = references.len() + 1;
        references
            .entry(caps[0].to_owned())
            .or_insert_with(|| format!("Reference {number}"))
            .clone()
    });
    let body = CODE.replace_all(&body, |caps: &regex::Captures<'_>| {
        caps[0].to_lowercase().replace('_', " ")
    });
    let body = SHORT_ID.replace_all(&body, |caps: &regex::Captures<'_>| {
        let kind = match &caps[1] {
            "H" => "Hypothesis",
            "C" => "Claim",
            "O" => "Outcome",
            "S" => "Source",
            "I" => "Item",
            "P" => "Comparison",
            "R" => "Finding",
            "G" => "Gap",
            "D" => "Done item",
            "o" => "Option",
            "c" => "Criterion",
            _ => "Item",
        };
        format!("{kind} {}", &caps[2])
    });
    let mut output = narrow_tables(&body);
    if !details.is_empty() || !references.is_empty() {
        output.push_str("\n## Run details\n\n");
        output.push_str(narrow_tables(details).trim());
        output.push('\n');
        for (id, label) in references {
            let _ = writeln!(output, "- {label}: `{id}`");
        }
    }
    output.trim_end().to_owned() + "\n"
}

/// Tables whose longest row exceeds a normal terminal become labelled lists.
/// Measure display cells, so wide characters obey the same limit as ASCII.
fn narrow_tables(markdown: &str) -> String {
    let mut out = String::new();
    let mut lines = markdown.lines().peekable();
    let mut fenced = false;
    while let Some(line) = lines.next() {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
        }
        if !fenced && line.trim_start().starts_with('|') {
            let mut table = vec![line];
            while lines
                .peek()
                .is_some_and(|l| l.trim_start().starts_with('|'))
            {
                if let Some(row) = lines.next() {
                    table.push(row);
                }
            }
            if table.iter().any(|l| UnicodeWidthStr::width(*l) > 76) {
                let cells = |row: &str| {
                    row.trim()
                        .trim_matches('|')
                        .split('|')
                        .map(|s| s.trim().to_owned())
                        .collect::<Vec<_>>()
                };
                let headers = cells(table[0]);
                for row in table.iter().skip(1) {
                    let values = cells(row);
                    if values
                        .iter()
                        .all(|v| v.chars().all(|c| matches!(c, '-' | ':' | ' ')))
                    {
                        continue;
                    }
                    out.push('\n');
                    for (i, value) in values.iter().enumerate() {
                        let label = headers.get(i).map(String::as_str).unwrap_or("Value");
                        let _ = writeln!(out, "- **{label}:** {value}");
                    }
                }
                out.push('\n');
            } else {
                for row in table {
                    let _ = writeln!(out, "{row}");
                }
            }
        } else {
            let _ = writeln!(out, "{line}");
        }
    }
    out
}
