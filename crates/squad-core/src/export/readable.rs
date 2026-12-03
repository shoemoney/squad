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

fn technical_heading(title: &str) -> bool {
    matches!(
        title,
        "Full contest record"
            | "Extraction and verification evidence"
            | "Ballot label maps"
            | "Raw answers"
            | "Human raw answers"
            | "Private lens draw"
            | "Win matrix and fitted strengths"
    ) || title.starts_with("Skipped")
        || title.starts_with("Call failure details ·")
        || title.starts_with("Provider diagnostic ·")
        || title
            .split(" · ")
            .next()
            .and_then(|name| name.split_once('.'))
            .is_some_and(|(mode, _)| {
                matches!(
                    mode,
                    "survey"
                        | "debate"
                        | "tournament"
                        | "grill"
                        | "census"
                        | "crosscheck"
                        | "probe"
                        | "forge"
                        | "forecast"
                        | "decide"
                        | "negotiate"
                        | "blow_it_up"
                        | "negative_nancy"
                        | "rank"
                        | "readback"
                        | "debug"
                        | "trace"
                        | "tune"
                        | "bass_ackwards_prd"
                )
            })
}

/// Keep wire records and diagnostics intact, after the readable result. In
/// particular, never replace identities or numeric values inside audit JSON.
fn partition_details(markdown: &str) -> (String, String) {
    let (body, retained) = markdown
        .split_once("\n## Run details\n")
        .unwrap_or((markdown, ""));
    let mut prose = String::new();
    let mut details = retained.to_owned();
    let mut technical_level = None;
    let mut json = false;
    let mut literal_fence: Option<(char, usize)> = None;
    let lines: Vec<_> = body.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let literal = literal_fence.is_some();
        let level = line.chars().take_while(|c| *c == '#').count();
        if !literal && (1..=6).contains(&level) && line[level..].starts_with(' ') {
            if technical_level.is_some_and(|parent| level <= parent) {
                technical_level = None;
            }
            let timed_notice = line[level..].trim() == "Notice"
                && lines[index + 1..]
                    .iter()
                    .find(|line| !line.trim().is_empty())
                    .is_some_and(|line| {
                        line.starts_with("each model has up to")
                            || line.starts_with("Each attempt:")
                    });
            if technical_level.is_none()
                && (technical_heading(line[level..].trim()) || timed_notice)
            {
                technical_level = Some(level);
            }
        }
        let opens_json = !literal && line.trim_start().starts_with("```json");
        let diagnostic = !literal
            && (line.starts_with("Skipped work ")
                || line.starts_with("Skipped work:")
                || line.starts_with("Chao1 provenance:")
                || line.starts_with("State:")
                || line.contains("normal calls ·")
                || line.starts_with("Planned calls:")
                || line.starts_with("Skipped")
                || line.starts_with("Missing:")
                || line.starts_with("Members without usable comparisons:"));
        let target = if technical_level.is_some() || json || opens_json || diagnostic {
            &mut details
        } else {
            &mut prose
        };
        if !literal
            && technical_level.is_some()
            && (1..=6).contains(&level)
            && line[level..].starts_with(' ')
        {
            let _ = writeln!(
                target,
                "{}{}",
                "#".repeat((level + 1).clamp(3, 6)),
                &line[level..]
            );
        } else {
            let _ = writeln!(target, "{line}");
        }
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|ch| *ch == marker).count();
        if !json && !opens_json && matches!(marker, '`' | '~') && count >= 3 {
            match literal_fence {
                Some((ch, n)) if ch == marker && count >= n => literal_fence = None,
                None => literal_fence = Some((marker, count)),
                _ => {}
            }
        }
        if opens_json {
            json = true;
        } else if json && line.trim() == "```" {
            json = false;
        }
    }
    (prose, details)
}

/// Format prose without turning an internal identity into a shorter internal identity.
/// Unknown references get stable generated labels; known titles are resolved by
/// the typed mode projection before reaching this boundary.
pub(super) fn document(markdown: &str) -> String {
    let markdown = markdown.replace("## Appendix: evidence and provenance", "## Run details");
    let markdown = HTML.replace_all(&markdown, |caps: &regex::Captures<'_>| {
        caps[0].replace('<', "&lt;").replace('>', "&gt;")
    });
    let (body, details) = partition_details(&markdown);
    let mut references = BTreeMap::<String, String>::new();
    let body = OPAQUE.replace_all(&body, |caps: &regex::Captures<'_>| {
        let number = references.len() + 1;
        references
            .entry(caps[0].to_owned())
            .or_insert_with(|| format!("Reference {number}"))
            .clone()
    });
    // Provenance references add nothing to an attributed heading. Retain their
    // identities in Run details, while keeping the person and round in the body.
    let body = Regex::new(r"(?m)^(#{1,6} [^\n]*?)(?: · (?:debate |work )?Reference \d+)([^\n]*)$")
        .expect("constant provenance heading pattern")
        .replace_all(&body, "$1$2");
    let body = Regex::new(
        r"(?m)^(#{1,6} (?:Probe|Decide|Tournament|Grill|Census|RANK|TUNE)) Reference \d+",
    )
    .expect("constant contest heading pattern")
    .replace_all(&body, "$1");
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
        output.push_str(narrow_tables(&details).trim());
        output.push('\n');
        for (id, label) in references {
            let _ = writeln!(output, "- {label}: `{id}`");
        }
    }
    output.trim_end().to_owned() + "\n"
}

fn table_cells(row: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut escaped = false;
    let mut code = false;
    let row = row.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = row.strip_suffix('|').unwrap_or(row);
    for ch in row.chars() {
        if ch == '|' && !escaped && !code {
            cells.push(String::new());
        } else {
            cells.last_mut().expect("one cell").push(ch);
            if ch == '`' && !escaped {
                code = !code;
            }
        }
        escaped = ch == '\\' && !escaped;
    }
    cells
        .into_iter()
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn separator(values: &[String]) -> bool {
    values
        .iter()
        .all(|v| !v.is_empty() && v.chars().all(|c| matches!(c, '-' | ':' | ' ')))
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
            let rows: Vec<_> = table.iter().map(|row| table_cells(row)).collect();
            let mut widths = vec![];
            for row in &rows {
                for (i, cell) in row.iter().enumerate() {
                    if i == widths.len() {
                        widths.push(3);
                    }
                    widths[i] = widths[i].max(UnicodeWidthStr::width(cell.as_str()));
                }
            }
            let width = 1 + widths.iter().map(|w| w + 3).sum::<usize>();
            if width > 76 {
                for values in rows.iter().skip(1).filter(|row| !separator(row)) {
                    out.push('\n');
                    for (i, value) in values.iter().enumerate() {
                        let label = rows[0].get(i).map(String::as_str).unwrap_or("Value");
                        let _ = writeln!(out, "- **{label}:** {value}");
                    }
                }
                out.push('\n');
            } else {
                for row in &rows {
                    out.push('|');
                    for (i, width) in widths.iter().enumerate() {
                        let cell = row.get(i).map(String::as_str).unwrap_or("");
                        let cell = if separator(row) {
                            format!(
                                "{}{}",
                                "-".repeat(width.saturating_sub(usize::from(cell.ends_with(':')))),
                                if cell.ends_with(':') { ":" } else { "" }
                            )
                        } else {
                            cell.to_owned()
                        };
                        let padding =
                            " ".repeat(width.saturating_sub(UnicodeWidthStr::width(cell.as_str())));
                        let _ = write!(out, " {cell}{padding} |");
                    }
                    out.push('\n');
                }
            }
        } else {
            let _ = writeln!(out, "{line}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prose_versions_and_literal_code_do_not_become_diagnostics() {
        let source = "# Deliverable\n\n## v1.2\n\nKeep this plan.\n\n```text\nState: do not move this code\n# forge.example\n```\n\n<details>Literal markup</details>\n";
        let rendered = document(source);
        assert!(rendered.contains("## v1.2\n\nKeep this plan."));
        assert!(rendered.contains("```text\nState: do not move this code\n# forge.example\n```"));
        assert!(rendered.contains("&lt;details&gt;Literal markup&lt;/details&gt;"));
        assert!(!rendered.contains("## Run details"));
    }

    #[test]
    fn tables_preserve_escaped_pipes_inline_code_and_wide_characters() {
        let table = "| Choice | Why |\n|---|---|\n| 東京 | A \\| B and `x|y` |\n";
        let rendered = narrow_tables(table);
        assert!(rendered.contains("A \\| B and `x|y`"));
        let widths: Vec<_> = rendered.lines().map(UnicodeWidthStr::width).collect();
        assert!(
            widths
                .iter()
                .all(|width| *width == widths[0] && *width <= 76)
        );
        let wide = table.replace("東京", &"東京".repeat(30));
        let rendered = narrow_tables(&wide);
        assert!(
            rendered.contains("- **Choice:**") && rendered.contains("- **Why:** A \\| B and `x|y`")
        );
        assert!(!rendered.lines().any(|line| line.starts_with('|')));
    }
}
