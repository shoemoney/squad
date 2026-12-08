//! Final presentation rules shared by saved results and full evidence exports.
//! This boundary never reads runtime state or changes the underlying evidence.
use regex::Regex;
use std::{collections::BTreeSet, fmt::Write, sync::LazyLock};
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

static PROSE_LITERAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[^\s]+[/@\\_][^\s]*|[/@\\_][^\s]+").expect("constant prose literal pattern")
});

pub(super) fn replace_word(text: &str, id: &str, title: &str) -> String {
    Regex::new(&format!(r"\b{}\b", regex::escape(id)))
        .expect("escaped identity")
        .replace_all(text, regex::NoExpand(title))
        .into_owned()
}

fn technical_heading(title: &str) -> bool {
    matches!(
        title,
        "Saved follow-up raw evidence"
            | "Audit reason"
            | "Reusable suite and full archive"
            | "Full contest record"
            | "Extraction and verification evidence"
            | "Ballot label maps"
            | "Raw answers"
            | "Human raw answers"
            | "Provider call could not complete"
            | "Private lens draw"
            | "Win matrix and fitted strengths"
    ) || title.starts_with("Skipped")
        || title.contains("SKIPPED (error)")
        || title.contains("SKIPPED (timeout)")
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
    let mut technical_leaf = false;
    let mut json = false;
    let mut literal_fence: Option<(char, usize)> = None;
    let lines: Vec<_> = body.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let literal = literal_fence.is_some();
        let level = line.chars().take_while(|c| *c == '#').count();
        if !literal && (1..=6).contains(&level) && line[level..].starts_with(' ') {
            if technical_leaf || technical_level.is_some_and(|parent| level <= parent) {
                technical_level = None;
                technical_leaf = false;
            }
            let timed_notice = line[level..].trim() == "Notice"
                && lines[index + 1..]
                    .iter()
                    .find(|line| !line.trim().is_empty())
                    .is_some_and(|line| {
                        line.starts_with("each model has up to")
                            || line.starts_with("Each attempt:")
                    });
            let forfeit = (line[level..].trim().starts_with("Round ")
                || line.contains(" · round "))
                && lines[index + 1..]
                    .iter()
                    .find(|line| !line.trim().is_empty())
                    .is_some_and(|line| line.starts_with("Forfeit"));
            if technical_level.is_none()
                && (technical_heading(line[level..].trim()) || timed_notice || forfeit)
            {
                technical_level = Some(level);
                technical_leaf = timed_notice
                    || forfeit
                    || !matches!(
                        line[level..].trim(),
                        "Full contest record" | "Extraction and verification evidence"
                    );
            }
        }
        let opens_archive = !literal && line.trim() == "```squad-archive";
        let opens_json = !literal
            && (opens_archive
                || (technical_level.is_some() && line.trim_start().starts_with("```json")));
        let diagnostic = !literal
            && ((line.starts_with("Next:") && line.contains("/export "))
                || line.starts_with("Skipped work ")
                || line.starts_with("Skipped work:")
                || line.starts_with("Saved report:")
                || line.starts_with("PRD saved to ")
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
        if opens_archive {
            target.push_str("```json\n");
        } else if !literal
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
        if !json
            && !opens_json
            && matches!(marker, '`' | '~')
            && count >= 3
            && !trimmed[count..].contains(marker)
        {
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

fn append_literal(output: &mut String, literals: &mut Vec<String>, literal: &str) {
    let _ = write!(output, "\u{e000}z{}z\u{e001}", literals.len());
    literals.push(literal.to_owned());
}
fn mask_marker_chars(input: &str, output: &mut String, literals: &mut Vec<String>) {
    for ch in input.chars() {
        if ch == '\u{e000}' {
            append_literal(output, literals, &ch.to_string());
        } else {
            output.push(ch);
        }
    }
}
// Use the renderer's Markdown grammar for exact inline/fenced-code ranges.
// Original marker characters are encoded too; decoding is never recursive.
fn mask_literals(input: &str) -> (String, Vec<String>) {
    mask_literals_with_archives(input, true)
}
fn mask_literals_with_archives(input: &str, protect_archives: bool) -> (String, Vec<String>) {
    use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
    let mut ranges = Vec::new();
    let mut block = None;
    let mut quotes = Vec::new();
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for (event, range) in Parser::new_ext(input, options).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes.push(range.start),
            Event::End(TagEnd::BlockQuote(_)) => {
                if let Some(start) = quotes.pop() {
                    ranges.push(start..range.end);
                }
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language)))
                if !protect_archives && language.as_ref() == "squad-archive" => {}
            Event::Start(Tag::CodeBlock(_)) => block = Some(range.start),
            Event::End(TagEnd::CodeBlock) => {
                if let Some(start) = block.take() {
                    ranges.push(start..range.end);
                }
            }
            Event::Code(_) if block.is_none() => ranges.push(range),
            _ => {}
        }
    }
    if let Some(start) = block {
        ranges.push(start..input.len());
    }
    ranges.sort_unstable_by_key(|range| (range.start, std::cmp::Reverse(range.end)));
    let mut output = String::new();
    let mut literals = Vec::new();
    let mut cursor = 0;
    for range in ranges {
        if range.start < cursor {
            continue;
        }
        let mut end = range.end;
        // Keep block boundaries visible to subsequent line-based formatting.
        if input.get(..end).is_some_and(|text| text.ends_with('\n')) {
            end = end.saturating_sub(1);
        }
        if let (Some(before), Some(literal)) =
            (input.get(cursor..range.start), input.get(range.start..end))
        {
            mask_marker_chars(before, &mut output, &mut literals);
            append_literal(&mut output, &mut literals, literal);
            cursor = end;
        }
    }
    mask_marker_chars(
        input.get(cursor..).unwrap_or_default(),
        &mut output,
        &mut literals,
    );
    (output, literals)
}
fn restore_literals(input: &str, literals: &[String]) -> String {
    let mut output = String::new();
    let mut rest = input;
    while let Some(start) = rest.find('\u{e000}') {
        output.push_str(rest.get(..start).unwrap_or_default());
        let after = rest
            .get(start.saturating_add('\u{e000}'.len_utf8())..)
            .unwrap_or_default();
        if let Some(end) = after.find('\u{e001}')
            && let Some(index) = after
                .get(..end)
                .and_then(|token| token.strip_prefix('z'))
                .and_then(|token| token.strip_suffix('z'))
                .and_then(|token| token.parse::<usize>().ok())
            && let Some(literal) = literals.get(index)
        {
            output.push_str(literal);
            rest = after
                .get(end.saturating_add('\u{e001}'.len_utf8())..)
                .unwrap_or_default();
        } else {
            output.push('\u{e000}');
            rest = after;
        }
    }
    output.push_str(rest);
    output
}
fn mask_paths(input: &str, literals: &mut Vec<String>) -> String {
    Regex::new(r"(?m)(^|[\s(])([^\s<>]*[/@\\][^\s<>]+)")
        .expect("constant path and address pattern")
        .replace_all(input, |caps: &regex::Captures<'_>| {
            let literal = restore_literals(&caps[2], literals);
            let mut encoded = caps[1].to_owned();
            append_literal(&mut encoded, literals, &literal);
            encoded
        })
        .into_owned()
}
pub(super) fn replace_public_reference(markdown: &str, id: &str, label: &str) -> String {
    let (display, mut literals) = mask_literals(markdown);
    let display = mask_paths(&display, &mut literals);
    let mut protected_label = String::new();
    mask_marker_chars(label, &mut protected_label, &mut literals);
    restore_literals(&replace_word(&display, id, &protected_label), &literals)
}
/// Apply a typed prose projection without changing code, URLs, addresses, paths
/// or underscore-bearing user identifiers. Evidence retains the original text.
pub(super) fn map_prose(input: &str, project: impl FnOnce(&str) -> String) -> String {
    let (display, mut literals) = mask_literals(input);
    let protected = PROSE_LITERAL.replace_all(&display, |caps: &regex::Captures<'_>| {
        let mut encoded = String::new();
        let literal = restore_literals(&caps[0], &literals);
        append_literal(&mut encoded, &mut literals, &literal);
        encoded
    });
    restore_literals(&project(&protected), &literals)
}

/// Copy exact evidence with a fence longer than any source backtick run.
pub(super) fn verbatim(out: &mut String, source: &str) {
    verbatim_clean(
        out,
        &visible_controls(&squad_protocol::config::redact_credentials(source)),
    );
}

pub(super) fn verbatim_clean(out: &mut String, source: &str) {
    let longest = source.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(4.max(longest + 1));
    let _ = writeln!(out, "{fence}markdown\n{source}\n{fence}\n");
}

/// Preserve controls as visible Unicode escapes, never terminal instructions.
pub(super) fn visible_controls(text: &str) -> String {
    squad_store::document::escape_markdown(text)
}

/// A source-owned table cell or short label cannot introduce Markdown syntax.
pub(crate) fn inline(source: &str) -> String {
    if source
        .strip_prefix("squadsourcefield")
        .and_then(|value| value.strip_suffix("end"))
        .is_some_and(|digest| digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return source.to_owned();
    }
    let source = serde_json::to_string(&visible_controls(source)).expect("string serialization");
    let width = source.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1;
    let fence = "`".repeat(width);
    format!("{fence}{source}{fence}")
}

/// Source-owned text shown as ordinary prose in a PRD body. Controls stay
/// visible and nothing can start a heading, list, fence, link, table cell or tag;
/// the words themselves are not wrapped in code or numbered as excerpts.
pub(crate) fn prose(source: &str) -> String {
    let flat = visible_controls(source)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::with_capacity(flat.len() + 8);
    for (index, c) in flat.chars().enumerate() {
        match c {
            '\\' | '`' | '<' | '>' | '[' | ']' | '|' => {
                out.push('\\');
                out.push(c);
            }
            '#' | '-' | '+' | '=' if index == 0 => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// First sentence or about 160 characters, for a back-reference to prose
/// already given in full earlier in the document.
pub(crate) fn prose_reference(source: &str) -> String {
    let full = prose(source);
    let mut end = full.len();
    for (index, c) in full.char_indices() {
        if index >= 60 && matches!(c, '.' | ';' | '!' | '?') {
            end = index + 1;
            break;
        }
        if index >= 160 {
            end = index;
            break;
        }
    }
    if end >= full.len() {
        full
    } else {
        format!("{}…", full[..end].trim_end())
    }
}

fn escape_nonliteral_html(markdown: &str) -> String {
    let (display, literals) = mask_literals(markdown);
    let escaped = HTML.replace_all(&display, |caps: &regex::Captures<'_>| {
        caps[0].replace('<', "&lt;").replace('>', "&gt;")
    });
    restore_literals(&escaped, &literals)
}

/// Format prose without turning an internal identity into a shorter internal identity.
/// References are resolved only by the typed mode projection. Authored tokens
/// never acquire meaning from their spelling at this presentation boundary.
pub(super) fn document(markdown: &str) -> String {
    document_with_references(markdown, true)
}

/// Find an application heading without matching quoted Markdown or fences.
pub(super) fn heading_range(markdown: &str, heading: &str) -> Option<std::ops::Range<usize>> {
    use pulldown_cmark::{Event, Parser, Tag};
    Parser::new(markdown)
        .into_offset_iter()
        .find_map(|(event, range)| {
            (matches!(event, Event::Start(Tag::Heading { .. }))
                && markdown[range.clone()].trim() == heading)
                .then_some(range)
        })
}

pub(super) fn saved_document(markdown: &str) -> String {
    document_with_references(markdown, false)
}

fn document_with_references(markdown: &str, include_identity_map: bool) -> String {
    // Only generated headings participate in provenance partitioning. Protect
    // authored code and quotes before interpreting even reserved section names.
    // The writer's explicit archive fence remains visible to the partitioner.
    let (protected, source_literals) = mask_literals_with_archives(markdown, false);
    let protected = protected
        .split_inclusive('\n')
        .map(|line| match line {
            "## Appendix: evidence and provenance\n" => "## Run details\n",
            "## Appendix: evidence and provenance" => "## Run details",
            _ => line,
        })
        .collect::<String>();
    let (body, details) = partition_details(&protected);
    let body = restore_literals(&body, &source_literals);
    let details = restore_literals(&details, &source_literals);
    let mut original_answers = Vec::new();
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        if line == "**Answer**" {
            let mut source = Vec::new();
            while let Some(line) = lines.next_if(|line| line.starts_with("> ")) {
                if let Some(quoted) = line.strip_prefix("> ") {
                    source.push(quoted);
                }
            }
            let source = source.join("\n");
            if source.len() > 1024 && (CODE.is_match(&source) || OPAQUE.is_match(&source)) {
                let mut exact = String::new();
                verbatim(&mut exact, &source);
                original_answers.push(exact.trim_end().to_owned());
            }
        }
    }
    // A narrow companion for wide tables is supplementary; exact authored
    // fences remain in place and are never renamed or replaced.
    let mut quoted = original_answers;
    let mut fenced = None;
    for (event, range) in pulldown_cmark::Parser::new(&body).into_offset_iter() {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => {
                fenced = Some(range.start);
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => {
                if let Some(start) = fenced.take() {
                    let source = &body[start..range.end];
                    if source
                        .lines()
                        .any(|line| line.starts_with('|') && separator(&table_cells(line)))
                        && source
                            .lines()
                            .any(|line| line.starts_with('|') && UnicodeWidthStr::width(line) > 76)
                    {
                        quoted.push(source.trim_end().to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    let (body, mut literals) = mask_literals(&body);
    let body = mask_paths(&body, &mut literals);
    let body = Regex::new(r"(?i)(?:<br\s*/?>|&lt;br\s*/?&gt;)")
        .expect("constant break pattern")
        .replace_all(&body, " · ");
    let body = HTML.replace_all(&body, |caps: &regex::Captures<'_>| {
        caps[0].replace('<', "&lt;").replace('>', "&gt;")
    });
    let body = restore_literals(&body, &literals);
    let mut output = narrow_tables(&body);
    if !details.is_empty() || !quoted.is_empty() {
        output.push_str("\n## Run details\n\n");
        output.push_str(narrow_tables(&escape_nonliteral_html(&details)).trim());
        output.push('\n');
        let plain: Vec<_> = quoted
            .iter()
            .filter(|source| {
                !source.trim_start().starts_with("```")
                    && !source.trim_start().starts_with("~~~")
                    && !quoted.iter().any(|block| {
                        (block.trim_start().starts_with("```")
                            || block.trim_start().starts_with("~~~"))
                            && block
                                .contains(source.trim_start().strip_prefix("> ").unwrap_or(source))
                    })
            })
            .collect();
        let blocks: Vec<_> = quoted
            .iter()
            .filter(|source| {
                source.trim_start().starts_with("```") || source.trim_start().starts_with("~~~")
            })
            .collect();
        if !blocks.is_empty() || (!plain.is_empty() && plain.len() <= 8) {
            if !details.lines().any(|line| line == "### Verbatim source") {
                output.push_str("\n### Verbatim source\n\n");
            }
            for source in blocks {
                let raw = source.lines().skip(1).collect::<Vec<_>>();
                let raw = raw
                    .get(..raw.len().saturating_sub(1))
                    .unwrap_or_default()
                    .join("\n");
                let narrow = narrow_tables(&raw);
                if narrow.trim_end_matches('\n') != raw.trim_end_matches('\n') {
                    output.push_str("#### Narrow source rendering\n\n");
                    output.push_str(&escape_nonliteral_html(&narrow));
                    output.push_str("\n\n#### Exact source (optional evidence)\n\n");
                }
                let _ = writeln!(output, "{source}\n");
            }
            if plain.len() <= 8 {
                for source in &plain {
                    if source.trim_start().starts_with('|')
                        && UnicodeWidthStr::width(source.as_str()) > 76
                    {
                        output.push_str("\nNarrow source fields (in source order):\n\n");
                        for (i, cell) in table_cells(source).iter().enumerate() {
                            let _ = writeln!(
                                output,
                                "- Field {}: {}",
                                i + 1,
                                escape_nonliteral_html(cell)
                            );
                        }
                        output.push_str("\nExact source (optional evidence):\n\n");
                        verbatim(&mut output, source);
                    } else if include_identity_map {
                        if source.trim_start().starts_with("- ") {
                            let _ = writeln!(output, "{source}");
                        } else {
                            let _ = writeln!(output, "- {source}");
                        }
                    } else {
                        verbatim(&mut output, source);
                    }
                }
            }
        }
        if plain.len() > 8 {
            // The body retains the surrounding text. Keep each original marker
            // once instead of repeating every simulated turn in provenance.
            let markers: BTreeSet<_> = plain
                .iter()
                .flat_map(|source| CODE.find_iter(source).map(|token| token.as_str()))
                .collect();
            output.push_str("\n### Original markers\n\n");
            for marker in markers {
                let _ = writeln!(output, "- `{marker}`");
            }
        }
    }
    output.trim_end().to_owned() + "\n"
}

/// Read a displayed column from either a narrow table or its labelled-list form.
pub(super) fn table_column(markdown: &str, column: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = None;
    let mut in_table = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with('|') {
            let cells = table_cells(line);
            if !in_table {
                index = cells
                    .iter()
                    .position(|cell| cell.eq_ignore_ascii_case(column));
                in_table = true;
            } else if !separator(&cells)
                && let Some(value) = index.and_then(|i| cells.get(i))
            {
                values.push(value.clone());
            }
        } else {
            index = None;
            in_table = false;
            if let Some((label, value)) = line
                .trim_start()
                .strip_prefix("- **")
                .and_then(|line| line.split_once(":**"))
                && label.eq_ignore_ascii_case(column)
            {
                values.push(value.trim().to_owned());
            }
        }
    }
    values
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
    let mut lines = markdown.split_inclusive('\n').peekable();
    let mut fence: Option<(char, usize)> = None;
    while let Some(raw) = lines.next() {
        let line = raw.trim_end_matches(['\r', '\n']);
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|ch| *ch == marker).count();
        let was_fenced = fence.is_some();
        if matches!(marker, '`' | '~') && count >= 3 {
            match fence {
                Some((ch, n))
                    if ch == marker && count >= n && trimmed[count..].trim().is_empty() =>
                {
                    fence = None;
                }
                None if marker != '`' || !trimmed[count..].contains('`') => {
                    fence = Some((marker, count));
                }
                _ => {}
            }
        }
        if !was_fenced && fence.is_none() && trimmed.starts_with('|') {
            let mut table = vec![line];
            while lines
                .peek()
                .is_some_and(|l| l.trim_start().starts_with('|'))
            {
                if let Some(row) = lines.next() {
                    table.push(row.trim_end_matches(['\r', '\n']));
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
            // Non-table content includes exact authored code and quote blocks.
            out.push_str(raw);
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
    fn diagnostic_notices_do_not_hide_following_flat_event_headings() {
        let rendered = document(
            "# Result\n\n## Notice\n\neach model has up to 3 min\nEach attempt: up to 180 s total.\n\n### Ruling\n\nAdd a concrete control.\n\n## Full contest record\n\n### forecast.frame\n\n```json\n{\"question\":\"Will it launch?\"}\n```\n",
        );
        let (body, details) = rendered.split_once("\n## Run details\n").unwrap();
        assert!(body.contains("### Ruling") && body.contains("Add a concrete control."));
        assert!(!body.contains("Each attempt:") && details.contains("Each attempt:"));
        assert!(details.contains("forecast.frame") && details.contains("```json"));
    }

    #[test]
    fn literal_markers_and_code_are_retained_without_rewriting_the_source() {
        let code = "```rust\nconst MAX_RETRIES: u32 = 3;\n// AUDIT_SOURCE\n```";
        let rendered = document(&format!(
            "# Result\n\nAUDIT_CANONICAL_QUESTION answered by AUDIT_VERDICT.\n\n{code}\n"
        ));
        assert!(rendered.contains("AUDIT_CANONICAL_QUESTION answered by AUDIT_VERDICT."));
        assert!(rendered.contains(code));
        let authored = "> MAX_RETRIES M1.P2.L3 01900000-0000-7000-8000-000000000001 press Enter";
        assert!(document(authored).contains(authored));
        let prose = "MAX_RETRIES and M1.P2.L3 are authored literals.";
        assert!(document(prose).contains(prose));
    }

    #[test]
    fn authored_reserved_headings_are_preserved_before_metadata_partitioning() {
        for source in [
            "````markdown\n## Run details\nMAX_RETRIES M1.P2.L3\n## Appendix: evidence and provenance\n````",
            "> ## Appendix: evidence and provenance\n> press Enter 01900000-0000-7000-8000-000000000001",
        ] {
            let input = format!(
                "# Result\n\nSummary.\n\n{source}\n\n## Run details\n\n### How this was produced\n\nRecorded facts.\n"
            );
            for rendered in [document(&input), super::saved_document(&input)] {
                assert!(
                    rendered.contains(source),
                    "authored bytes changed: {rendered}"
                );
                assert!(rendered.contains("### How this was produced\n\nRecorded facts."));
            }
        }
    }

    #[test]
    fn private_cache_locators_stay_intact_for_redaction_in_run_details() {
        let path = "/private/room/sessions/01900000-0000-7000-8000-000000000001/result.md";
        let rendered = document(&format!(
            "# Nancy\n\nA revised plan.\n\nSaved report: {path}\n"
        ));
        let (body, details) = rendered.split_once("\n## Run details\n").unwrap();
        assert!(!body.contains("/private/room"));
        assert!(details.contains(path));
        let shared = rendered.replace(path, "session report (private locator omitted)");
        assert!(!shared.contains("/private/room") && !shared.contains("/sessions/"));
    }

    #[test]
    fn nested_fence_markers_leave_literal_tables_verbatim() {
        for (open, inner, close) in [("````markdown", "```", "````"), ("~~~text", "```", "~~~")] {
            let source = format!("{open}\n{inner}\n| A | B |\n|---|---|\n| x | y |\n{close}\n");
            assert_eq!(narrow_tables(&source), source);
        }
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

#[cfg(test)]
mod inline_fence_regression {
    #[test]
    fn slot_shaped_authored_link_remains_literal() {
        let source = "squadsourcefield[approval](https://example.invalid)end";
        let rendered = super::inline(source);
        assert!(pulldown_cmark::Parser::new(&rendered).any(|event| {
            matches!(event, pulldown_cmark::Event::Code(value) if value.as_ref() == format!("\"{source}\""))
        }), "{rendered}");
    }

    #[test]
    fn inline_code_does_not_hide_following_technical_headings() {
        let rendered = super::document(
            "# Result\n\nSummary.\n\n```An inline target.```\n\n## blow_it_up.tally · system\n\n```json\n{\"vectorId\": \"abcdef123456\"}\n```\n",
        );
        let (body, details) = rendered.split_once("\n## Run details\n").unwrap();
        assert!(!body.contains("vectorId"));
        assert!(details.contains("vectorId"));
        assert!(!details.contains("Verbatim source"));
    }
}

#[cfg(test)]
mod integration_literal_tests {
    use super::document;
    #[test]
    fn decimal_prose_and_inline_identifiers_keep_their_meaning() {
        let rendered = document(
            "# Result\n\nCapacity is 10000000 bytes; use `MAX_RETRIES` and `H1` literally.\n",
        );
        let body = rendered.split("\n## Run details\n").next().unwrap();
        assert!(body.contains("10000000"), "{body}");
        assert!(
            body.contains("`MAX_RETRIES`") && body.contains("`H1`"),
            "{body}"
        );
    }
    #[test]
    fn generic_syntax_and_technical_json_remain_verbatim() {
        let code = "```rust\nfn f<T>() { MAX_RETRIES }\n```";
        let plain_code = "```rust\nlet marker = \"```\";\nfn f<T>() {}\n```";
        let json = "{\"generic\":\"<T>\",\"code\":\"MAX_RETRIES\"}";
        let rendered = document(&format!(
            "# Result\n\n{code}\n\n{plain_code}\n\n## forecast.frame · system\n\n```json\n{json}\n```\n"
        ));
        assert!(rendered.contains(code), "{rendered}");
        assert!(rendered.contains(plain_code), "{rendered}");
        assert!(rendered.contains(json), "{rendered}");
    }
}

#[cfg(test)]
mod integration_literal_edge_tests {
    use super::{document, replace_public_reference};
    #[test]
    fn mismatched_backtick_runs_do_not_hide_plain_html() {
        for input in ["`<b>unsafe</b>``", "``<b>unsafe</b>`"] {
            let rendered = document(&format!("# Result\n\n{input} H1\n"));
            assert!(rendered.contains("&lt;b&gt;unsafe&lt;/b&gt;"), "{rendered}");
        }
        let literal = "``<b>kept</b> ``` MAX_RETRIES``";
        assert!(document(literal).contains(literal));
    }
    #[test]
    fn nonliteral_details_escape_html_but_json_stays_verbatim() {
        let rendered = document(
            "# Result\n\n## Raw answers\n\n<b>unsafe</b>\n\n```json\n{\"value\":\"<T>\"}\n```\n",
        );
        assert!(rendered.contains("&lt;b&gt;unsafe&lt;/b&gt;"), "{rendered}");
        assert!(rendered.contains("{\"value\":\"<T>\"}"), "{rendered}");
    }
    #[test]
    fn public_labels_cannot_decode_an_unrelated_literal() {
        let label = "\u{e000}z0z\u{e001}";
        assert_eq!(
            replace_public_reference("`private` UUID", "UUID", label),
            format!("`private` {label}")
        );
    }
    #[test]
    fn an_unclosed_span_cannot_hide_html_across_paragraphs() {
        let rendered = document("# Result\n\n`start\n\n<b>unsafe</b>\n\nend`\n");
        assert!(rendered.contains("&lt;b&gt;unsafe&lt;/b&gt;"), "{rendered}");
    }
}

#[cfg(test)]
mod round_ten_preservation_tests {
    use super::document;

    #[test]
    fn lowercase_identifiers_links_paths_and_addresses_remain_verbatim() {
        let literals = [
            "[guide](https://example.com/reset_password)",
            "/tmp/reset_password/report_file.md",
            "build_bot@example.com",
            "retry_queue",
        ];
        let source = format!("# Result\n\nSummary.\n\n{}\n", literals.join("\n\n"));
        let rendered = document(&source);
        for literal in literals {
            assert!(rendered.contains(literal), "lost {literal:?}: {rendered}");
        }
    }

    #[test]
    fn zero_based_source_mentions_do_not_renumber_unrelated_cases() {
        let source = "# Result\n\nEvidence cites case 0 and case 42.\n";
        let rendered = document(source);
        assert!(
            rendered.contains("Evidence cites case 0 and case 42."),
            "{rendered}"
        );
    }
}

#[cfg(test)]
mod run_thirteen_source_tests {
    use super::*;

    #[test]
    fn wide_preserved_source_has_a_narrow_rendering_and_exact_original() {
        let row = format!(
            "| A choice | {} |",
            "A neutral complete explanation. ".repeat(48)
        );
        let source = format!("# Plan\n\nOBSERVED_SOURCE\n\n| Choice | Reason |\n|---|---|\n{row}");
        let quoted = source
            .lines()
            .map(|line| format!("> {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        let rendered = document(&format!("# Result\n\nSummary.\n\n**Answer**\n{quoted}\n"));
        assert!(
            rendered.contains("#### Narrow source rendering"),
            "{rendered}"
        );
        assert!(rendered.contains("- **Reason:**"));
        assert!(rendered.contains(&source));
        assert!(rendered.contains("Exact source (optional evidence)"));
        let saved = super::super::result::render(
            &rendered,
            squad_protocol::ContestKind::Tournament,
            &super::super::result::ResultMeta::default(),
        );
        assert!(
            saved.contains(&source),
            "export/save round trip lost the exact source"
        );
        assert!(saved.contains("Narrow source rendering"));
    }

    #[test]
    fn ascii_banner_is_not_a_source_table() {
        let banner = format!("```text\n| {} |\n```\n", "_ ".repeat(60));
        let rendered = document(&format!("# Result\n\nDone.\n\n{banner}"));
        assert!(rendered.contains(&banner));
        assert!(!rendered.contains("Narrow source rendering"));
        assert!(!rendered.contains("Verbatim source"));
    }

    #[test]
    fn typed_field_prose_preserves_code_links_paths_addresses_and_other_identifiers() {
        let text = "Existing dependsOn stays frozen; `dependsOn`, https://example.test/dependsOn, /tmp/dependsOn, dependsOn@example.test and dependsOn_queue stay literal.";
        let rendered = super::super::bass_ackwards_prd::review_prose(text);
        assert!(rendered.starts_with("Existing task dependency list stays frozen;"));
        for literal in [
            "`dependsOn`",
            "https://example.test/dependsOn",
            "/tmp/dependsOn",
            "dependsOn@example.test",
            "dependsOn_queue",
        ] {
            assert!(rendered.contains(literal), "{rendered}");
        }
    }

    #[test]
    fn escaped_controls_cannot_join_a_literal_closing_fence() {
        let mut output = String::new();
        verbatim(&mut output, "``\x1b[31m``\n# Literal evidence");
        assert_eq!(
            output,
            "````markdown\n``\\u{1b}[31m``\n# Literal evidence\n````\n\n"
        );
        assert!(!output.contains('\x1b'));
    }

    #[test]
    fn verbatim_fences_cannot_be_closed_by_the_source() {
        let source = "````\nA literal fence inside the source.\n````\n";
        let mut output = String::new();
        verbatim(&mut output, source);
        assert!(output.starts_with("`````markdown\n"));
        assert!(output.contains(source));
        assert!(output.ends_with("`````\n\n"));
    }
}

#[cfg(test)]
mod review_regressions {
    #[test]
    fn adjacent_literal_and_path_fragments_round_trip_without_nested_placeholders() {
        for source in [
            "`dependsOn`/suffix",
            "`dependsOn`_suffix",
            "`dependsOn`/false_positive",
            "`\u{e000}z0z\u{e001}`/suffix",
        ] {
            assert_eq!(
                super::map_prose(source, |text| text
                    .replace("dependsOn", "dependency list")
                    .replace("false_positive", "false positive")),
                source
            );
        }
    }
}

#[cfg(test)]
mod unbound_short_reference_tests {
    #[test]
    fn ordinary_named_products_are_not_bound_entity_addresses() {
        let source = "# Result\n\nSummary.\n\n## S3 · Object storage\nUse S3 and R2.\n\n## R2 · Radio hardware\nKeep R2 unchanged.\n";
        let rendered = super::document(source);
        assert!(rendered.contains("## S3 · Object storage"));
        assert!(rendered.contains("Use S3 and R2."));
        assert!(rendered.contains("## R2 · Radio hardware"));
        assert_eq!(
            super::replace_public_reference(
                "H1 H10 `H1` /tmp/H1 [link](https://example.com/H1)",
                "H1",
                "Hypothesis 1"
            ),
            "Hypothesis 1 H10 `H1` /tmp/H1 [link](https://example.com/H1)"
        );
    }
}
