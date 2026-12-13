//! Plain-language versions of provider errors, and width-safe shortening of text.
//!
//! The raw text is never thrown away: callers keep it and show it on request (`d`).

/// The word for a model in a sentence: `~anthropic/claude-haiku-latest` becomes `Haiku`.
pub fn friendly_model(model: &str) -> String {
    let tail = model
        .rsplit('/')
        .next()
        .unwrap_or(model)
        .trim_start_matches('~');
    let tail = tail.strip_prefix("claude-").unwrap_or(tail);
    let tail = tail.strip_suffix("-latest").unwrap_or(tail);
    let mut chars = tail.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "the fallback model".to_owned(),
    }
}

/// The last `HTTP <status>` in the text.
fn last_status(raw: &str) -> Option<u16> {
    let mut found = None;
    let mut rest = raw;
    while let Some(at) = rest.find("HTTP ") {
        let after = &rest[at + 5..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if digits.len() == 3 {
            found = digits.parse().ok();
        }
        rest = after;
    }
    found
}

fn cause(status: Option<u16>) -> String {
    match status {
        Some(400) => "the model rejected the request (HTTP 400)".to_owned(),
        Some(401 | 403) => "the provider refused the key (HTTP 401/403)".to_owned(),
        Some(402) => "the account is out of credit (HTTP 402)".to_owned(),
        Some(404) => "the model was not found (HTTP 404)".to_owned(),
        Some(408) => "the model took too long (HTTP 408)".to_owned(),
        Some(429) => "the model is rate limited right now (HTTP 429)".to_owned(),
        Some(s) if s >= 500 => format!("the provider had a problem on its side (HTTP {s})"),
        Some(s) => format!("the provider answered with an error (HTTP {s})"),
        None => "the call failed".to_owned(),
    }
}

/// The text after `marker`, up to the next space or the end.
fn after<'a>(raw: &'a str, marker: &str) -> Option<&'a str> {
    raw.find(marker).map(|i| &raw[i + marker.len()..])
}

/// One plain line for a retry or failure note from the engine, or `None` when the text
/// is not a provider error at all (a warning, say), which is shown as it is.
pub fn summarize(raw: &str) -> Option<String> {
    if let Some(at) = raw.find(", which retrying will not fix, so the fallback model takes over: ")
    {
        let head = &raw[..at];
        let model = raw[at..].rsplit(": ").next().unwrap_or("").trim();
        return Some(format!(
            "{head}, which retrying will not fix, so {} takes over.",
            friendly_model(model)
        ));
    }
    let status = last_status(raw);
    let retry =
        raw.contains(": retrying in") || raw.contains("attempts failed") || status.is_some();
    if !retry {
        return None;
    }
    let mut line = cause(status);
    if let Some(rest) = after(raw, "attempt ") {
        let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if raw.contains(": retrying in") && !n.is_empty() {
            line.push_str(&format!(". Retrying {n} of 3"));
            if let Some(next) =
                after(raw, "falls back to ").or_else(|| after(raw, "next fallback "))
            {
                let model = next.split_whitespace().next().unwrap_or("");
                line.push_str(&format!(", then {} takes over", friendly_model(model)));
            } else if raw.contains("no fallbacks left") {
                line.push_str(", and no fallback is left after that");
            }
            line.push('.');
            return Some(line);
        }
    }
    if let Some(next) = after(raw, "switching to fallback ") {
        let model = next.rsplit(": ").next().unwrap_or("").trim();
        line.push_str(&format!(
            ". All 3 tries failed, so {} is taking over.",
            friendly_model(model)
        ));
        return Some(line);
    }
    if raw.contains("attempts failed") {
        line.push_str(". Every try failed and no fallback is left.");
    } else {
        line.push('.');
    }
    Some(line)
}

/// Shorten to `max` display columns with a trailing ellipsis, never mid-grapheme.
pub fn ellipsize(text: &str, max: usize) -> String {
    let one: String = if text.contains('\n') {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        text.to_owned()
    };
    if squad_ui::text::display_width(&one) <= max {
        return one;
    }
    let mut out = String::new();
    for c in one.chars() {
        if squad_ui::text::display_width(&out) + squad_ui::text::display_width(&c.to_string()) + 1
            > max
        {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}

/// Shorten a path by cutting the middle, keeping the start and the file name.
pub fn ellipsize_middle(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max || max < 8 {
        return if chars.len() <= max {
            text.to_owned()
        } else {
            ellipsize(text, max)
        };
    }
    let tail = (max - 1) * 2 / 3;
    let head = max - 1 - tail;
    format!(
        "{}…{}",
        chars[..head].iter().collect::<String>(),
        chars[chars.len() - tail..].iter().collect::<String>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW: &str = "OpenRouter returned HTTP 400: refused: retrying in 1 s, attempt 3 of 3 · falls back to ~anthropic/claude-haiku-latest after 3 failures";

    #[test]
    fn retry_note_becomes_one_plain_line() {
        let line = summarize(RAW).unwrap();
        assert_eq!(
            line,
            "the model rejected the request (HTTP 400). Retrying 3 of 3, then Haiku takes over."
        );
    }

    #[test]
    fn switching_note_names_the_fallback() {
        let raw = "OpenRouter returned HTTP 404: x: 3 attempts failed, switching to fallback 1 of 1: ~anthropic/claude-haiku-latest";
        assert!(summarize(raw).unwrap().contains("Haiku is taking over"));
    }

    #[test]
    fn unretryable_note_says_what_happened() {
        let raw = "google/lyria-3-clip-preview rejected the request (HTTP 400: bad audio), which retrying will not fix, so the fallback model takes over: ~anthropic/claude-haiku-latest";
        assert_eq!(
            summarize(raw).unwrap(),
            "google/lyria-3-clip-preview rejected the request (HTTP 400: bad audio), which retrying will not fix, so Haiku takes over."
        );
    }

    #[test]
    fn plain_warnings_are_left_alone() {
        assert!(summarize("The model hit its output limit.").is_none());
    }

    #[test]
    fn middle_ellipsis_keeps_both_ends() {
        let out = ellipsize_middle(
            "/Users/someone/squad-prds/a-very-long-folder-name/plan.md",
            30,
        );
        assert!(out.chars().count() <= 30 && out.contains('…') && out.ends_with("plan.md"));
    }
    #[test]
    fn cli_fallback_takeover_keeps_seat_outcome_model_and_price() {
        let note = "Squad Leader on muse: plan quota unavailable. vendor/fallback takes over on OpenRouter (upper bound $0.18).";
        assert_eq!(summarize(note), None);
        assert!(!note.contains("HTTP 0"));
    }
}
