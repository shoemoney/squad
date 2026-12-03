use regex::Regex;
use unicode_width::UnicodeWidthStr;

pub fn violations(markdown: &str) -> Vec<String> {
    let mut errors = vec![];
    let opaque =
        Regex::new(r"(?i)\b(?:[0-9a-f]{8,}|[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})\b")
            .unwrap();
    let code = Regex::new(r"\b[A-Z][A-Z0-9]+(?:_[A-Z0-9]+)+\b").unwrap();
    let html = Regex::new(r"<!--|</?[A-Za-z][^>]*>").unwrap();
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
    if opaque.is_match(body) {
        errors.push("opaque identity in body".into());
    }
    if code.is_match(body) {
        errors.push("internal reason code in body".into());
    }
    let mut prose = String::new();
    let mut literal = false;
    for event in pulldown_cmark::Parser::new(body) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => literal = true,
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => literal = false,
            pulldown_cmark::Event::Text(text) if !literal => {
                prose.push_str(&text);
                prose.push(' ');
            }
            _ => {}
        }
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
    if html.is_match(markdown) {
        errors.push("raw HTML".into());
    }
    if markdown.matches("\n## Run details\n").count() != 1 {
        errors.push("expected one final Run details section".into());
    }
    if details
        .lines()
        .any(|line| line.starts_with("# ") || line.starts_with("## "))
    {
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
    errors
}
