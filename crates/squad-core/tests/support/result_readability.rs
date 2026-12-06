use regex::Regex;
use unicode_width::UnicodeWidthStr;

#[allow(dead_code)]
pub fn violations(markdown: &str) -> Vec<String> {
    let mut errors = vec![];
    let opaque =
        Regex::new(r"(?i)\b(?:[0-9a-f]{8,}|[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})\b")
            .unwrap();
    let code = Regex::new(r"\b[A-Z][A-Z0-9]+(?:_[A-Z0-9]+)+\b").unwrap();

    let (body, details) = markdown
        .split_once("\n## Run details\n")
        .unwrap_or((markdown, ""));
    if !markdown.starts_with("# ") {
        errors.push("missing opening title".into());
    }
    let summary = markdown.split("\n\n").nth(1).unwrap_or("");
    if !(2..=4).contains(&summary.lines().count()) || summary.starts_with('#') {
        errors.push(format!(
            "missing two-to-four line outcome summary: {summary:?}"
        ));
    }
    let mut prose = String::new();
    let mut literal = false;
    let mut quoted = 0usize;
    for event in pulldown_cmark::Parser::new(body) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => literal = true,
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => literal = false,
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::BlockQuote(_)) => quoted += 1,
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::BlockQuote(_)) => {
                quoted = quoted.saturating_sub(1)
            }
            pulldown_cmark::Event::Text(text) if !literal && quoted == 0 => {
                prose.push_str(&text);
                prose.push(' ');
            }
            _ => {}
        }
    }
    if opaque.is_match(&prose) {
        errors.push("opaque identity in body".into());
    }
    for token in code.find_iter(&prose) {
        errors.push(format!("internal reason code in body: {}", token.as_str()));
    }
    if Regex::new(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b")
        .unwrap()
        .is_match(&prose)
    {
        errors.push("enum-style token in body prose".into());
    }
    if Regex::new(r"(?i)\bcase 0\b").unwrap().is_match(&prose) {
        errors.push("zero-based case label in body".into());
    }
    if pulldown_cmark::Parser::new(markdown).any(|event| {
        matches!(
            event,
            pulldown_cmark::Event::Html(_) | pulldown_cmark::Event::InlineHtml(_)
        )
    }) {
        errors.push("raw HTML".into());
    }
    if markdown.matches("\n## Run details\n").count() != 1 {
        errors.push("expected one final Run details section".into());
    }
    if pulldown_cmark::Parser::new(details).any(|event| {
        matches!(
            event,
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading {
                level: pulldown_cmark::HeadingLevel::H1 | pulldown_cmark::HeadingLevel::H2,
                ..
            })
        )
    }) {
        errors.push("a top-level section follows Run details".into());
    }
    let mut fenced = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
        }
        if !fenced && line.trim_start().starts_with('|') && UnicodeWidthStr::width(line) > 76 {
            errors.push(format!("wide table: {line}"));
        }
    }
    errors.extend(headline_violations(markdown));
    errors
}

/// Counts must agree with the accepted items retained in the readable body.
/// This supplements shape checks with semantic checks for counted writer sections.
pub fn headline_violations(markdown: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if !markdown.contains("## Full result\n") {
        return errors;
    }
    let summary = markdown
        .split("\n\n")
        .nth(1)
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let body = markdown
        .split_once("## Full result\n")
        .map_or("", |(_, body)| body)
        .split("## Supporting evidence")
        .next()
        .unwrap_or("");
    let number = |pattern: &str| {
        Regex::new(pattern)
            .unwrap()
            .captures(&summary)
            .and_then(|c| c[1].parse::<usize>().ok())
    };
    if let Some(expected) = number(r"(\d+) criterion scores? assessed") {
        let actual = body
            .lines()
            .filter(|line| {
                line.contains("/10") && (line.starts_with("| ") || line.starts_with("- **Score:**"))
            })
            .count();
        if expected != actual {
            errors.push(format!(
                "criterion score headline {expected} != {actual} rows"
            ));
        }
    }
    if let Some(expected) = number(r"(\d+) unique claims") {
        let accepted = markdown
            .split("### Accepted claims\n")
            .nth(1)
            .unwrap_or("")
            .split("\n### ")
            .next()
            .unwrap_or("");
        let actual = accepted
            .lines()
            .filter(|line| line.starts_with("- "))
            .count();
        if expected != actual {
            errors.push(format!(
                "claim headline {expected} != {actual} accepted claims"
            ));
        }
    }
    if let Some(expected) = number(r"(\d+) retained consolidated findings?") {
        let statuses = Regex::new(r"(?m)^Rebuttal: ([^.]+)\.").unwrap();
        let actual = statuses.captures_iter(body).count();
        if expected != actual {
            errors.push(format!("finding headline {expected} != {actual} findings"));
        }
        for status in ["survived", "weakened", "unruled"] {
            if let Some(expected) = number(&format!(r"(\d+) {status}\b")) {
                let actual = statuses
                    .captures_iter(body)
                    .filter(|c| &c[1] == status)
                    .count();
                if expected != actual {
                    errors.push(format!("{status} headline {expected} != {actual} findings"));
                }
            }
        }
    }
    if let Some(expected) = number(r"(\d+) gaps? found on the coverage grid") {
        let mut actual = 0;
        let mut gap = false;
        for line in body.lines() {
            if let Some(kind) = line.strip_prefix("- **Finding:** ") {
                gap = kind.starts_with("gap:");
            }
            if gap
                && let Some(n) = line
                    .strip_prefix("- **Count:** ")
                    .and_then(|n| n.parse::<usize>().ok())
            {
                actual += n;
            }
            if line.starts_with("| gap:")
                && let Some(n) = line
                    .trim_end_matches('|')
                    .trim_end()
                    .rsplit('|')
                    .next()
                    .and_then(|n| n.trim().parse::<usize>().ok())
            {
                actual += n;
            }
        }
        if expected != actual {
            errors.push(format!(
                "gap headline {expected} != {actual} final findings"
            ));
        }
    }
    errors
}

/// Fenced answer/source blocks and block quotes are authored material. Generated
/// JSON archives are never exempt. Inline code remains checked: controls often
/// use inline code. Only the final exact Reference command may contain an ID.
#[allow(dead_code)]
pub fn standalone_violations(markdown: &str) -> Vec<String> {
    use pulldown_cmark::{Event, Tag, TagEnd};
    let mut errors = Vec::new();
    if markdown.contains("Saved follow-up: {") {
        errors.push("machine follow-up admission in document".into());
    }
    // Exempt only the final exact footer, never a matching command elsewhere.
    let footer =
        Regex::new(r"^Reference: `squad -r [0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}`$").unwrap();
    let trimmed = markdown.trim_end_matches('\n');
    let checked = trimmed
        .lines()
        .last()
        .filter(|line| footer.is_match(line))
        .and_then(|line| trimmed.strip_suffix(line))
        .unwrap_or(markdown);
    let mut answer_depth = 0usize;
    let mut generated = String::new();
    let mut json = false;
    let mut heading = String::new();
    let mut in_heading = false;
    for event in pulldown_cmark::Parser::new(checked) {
        match event {
            Event::Start(Tag::Heading { .. }) if answer_depth == 0 => {
                heading.clear();
                in_heading = true;
            }
            Event::End(TagEnd::Heading(_)) if answer_depth == 0 => in_heading = false,
            Event::Start(Tag::CodeBlock(kind)) => {
                let archive_heading = matches!(
                    heading.as_str(),
                    "Run details"
                        | "Document metadata"
                        | "Managed session provenance"
                        | "How this was produced"
                        | "Full contest record"
                        | "Committed proposals and tally inputs"
                        | "Ballot label maps"
                ) || heading.split_whitespace().next().is_some_and(|word| {
                    word.split_once('.').is_some_and(|(mode, _)| {
                        matches!(
                            mode,
                            "forge"
                                | "decide"
                                | "forecast"
                                | "bass_ackwards_prd"
                                | "blow_it_up"
                                | "negative_nancy"
                                | "tune"
                                | "rank"
                                | "readback"
                                | "trace"
                                | "debug"
                        )
                    })
                });
                json = answer_depth == 0
                    && archive_heading
                    && matches!(kind, pulldown_cmark::CodeBlockKind::Fenced(ref language) if language.trim() == "json");
                if json {
                    errors.push("machine JSON archive in document".into());
                }
                answer_depth += 1;
            }
            Event::End(TagEnd::CodeBlock) => {
                answer_depth = answer_depth.saturating_sub(1);
                json = false;
            }
            Event::Start(Tag::BlockQuote(_)) => answer_depth += 1,
            Event::End(TagEnd::BlockQuote(_)) => answer_depth = answer_depth.saturating_sub(1),
            Event::Text(text) if answer_depth == 0 || json => {
                if in_heading {
                    heading.push_str(&text);
                }
                generated.push_str(&text);
                generated.push(' ');
            }
            _ => {}
        }
    }
    for (pattern, message) in [
        (
            r"(?i)\b(?:full context|see|use|run|choose|open)\s*:?\s+[()]?/(?:export|save|resume)\b",
            "running-app command hint",
        ),
        (
            r"(?i)\b(?:send|use|run|choose|open)\s+(?:[a-z]+\s+){0,3}\$(?:grill|tournament|census|survey|forge|forecast|decide|negotiate|rank|readback|debug|trace|tune|blow_it_up|negative_nancy|bass_ackwards_prd|debate|crosscheck)\b",
            "running-app mode hint",
        ),
        (
            r"(?i)(?:\b(?:press|hit|tap)\s+(?:enter|esc(?:ape)?|f[1-9][0-9]?|ctrl)|\b(?:enter|esc(?:ape)?|f[1-9][0-9]?)\s*(?:or\s+f[1-9][0-9]?)?\s+(?:to |key)|\bto view\b|\bctrl\s*[+-]\s*[a-z])",
            "running-app control hint",
        ),
        (
            r"(?i)\b[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\b",
            "raw identifier",
        ),
        (
            r"\b(?:PROVIDER_ERROR|WORK_CANCELLED|MODE_INVALID_OUTPUT|criterionId|optionId|localId|memberLabel|tieKey)\b",
            "internal identifier",
        ),
        (r"\p{L}[…]|\p{L}\.\.\.(?:\s|$)", "cut-off word"),
    ] {
        if Regex::new(pattern).unwrap().is_match(&generated) {
            errors.push(message.into());
        }
    }
    let mut fence: Option<(char, usize)> = None;
    let mut public = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|c| *c == marker).count();
        if matches!(marker, '`' | '~') && count >= 3 {
            match fence {
                Some((c, n)) if c == marker && count >= n => fence = None,
                None => fence = Some((marker, count)),
                _ => {}
            }
            if fence.is_some() {
                public.push("Authored answer block");
            }
            continue;
        }
        if fence.is_none()
            && trimmed.starts_with('>')
            && !trimmed.trim_start_matches('>').trim().is_empty()
        {
            public.push("Authored answer block");
        } else if fence.is_none() && !trimmed.starts_with('>') && !trimmed.is_empty() {
            public.push(trimmed);
        }
    }
    if public
        .iter()
        .filter(|line| **line == "### Verbatim source")
        .count()
        > 1
    {
        errors.push("duplicated Verbatim source section".into());
    }
    let doubled_bullet = Regex::new(r"^[-*+]\s+[-*+]\s+").unwrap();
    let internal_reference = Regex::new(
        r"\b(?:[CFDK][0-9]+|R[0-9]+:[A-Za-z][A-Za-z0-9_-]*|H[0-9]+:[A-Za-z][A-Za-z0-9_-]*)\b",
    )
    .unwrap();
    for line in &public {
        if doubled_bullet.is_match(line) {
            errors.push(format!("doubled bullet prefix: {line}"));
        }
        let prose: String = pulldown_cmark::Parser::new(line)
            .filter_map(|event| match event {
                pulldown_cmark::Event::Text(text) => Some(text.to_string()),
                _ => None,
            })
            .collect();
        if internal_reference.is_match(&prose) {
            errors.push(format!("undefined internal reference: {line}"));
        }
    }
    for (i, line) in public.iter().enumerate() {
        let level = line.chars().take_while(|c| *c == '#').count();
        if level > 0 && line.get(level..).is_some_and(|s| s.starts_with(' ')) {
            let next = public.get(i + 1).copied().unwrap_or("");
            let next_level = next.chars().take_while(|c| *c == '#').count();
            if next.is_empty() || (next_level > 0 && next_level <= level) {
                errors.push(format!("empty heading: {line}"));
            }
        }
        if line.trim_end_matches('*').ends_with(':') {
            let next = public.get(i + 1).copied().unwrap_or("");
            if next.is_empty() || next.starts_with('#') {
                errors.push(format!("empty label: {line}"));
            }
        }
    }
    errors
}
