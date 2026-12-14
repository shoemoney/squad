//! Call-specific answer framing. Pack text and ordinary markers cannot select an answer.
use super::health::CliOutcome;
pub fn markers(nonce: &str) -> (String, String) {
    (
        format!("<<<SQUAD_ANSWER:{nonce}>>>"),
        format!("<<<END_SQUAD_ANSWER:{nonce}>>>"),
    )
}
pub fn instructions(nonce: &str) -> String {
    let (start, end) = markers(nonce);
    format!(
        "\nReturn only the finished answer between these exact markers, once each:\n{start}\nYour answer\n{end}\nDo not use tools."
    )
}
pub fn answer(raw: &str, nonce: &str) -> Result<String, CliOutcome> {
    let raw = strip_ansi(raw);
    let (start, end) = markers(nonce);
    if raw.matches(&start).count() != 1 || raw.matches(&end).count() != 1 {
        return Err(CliOutcome::Protocol);
    }
    let from = raw.find(&start).unwrap() + start.len();
    let to = raw.find(&end).unwrap();
    if to < from {
        return Err(CliOutcome::Protocol);
    }
    let text = raw[from..to].trim();
    if text.is_empty() {
        Err(CliOutcome::NoText)
    } else {
        Ok(text.to_owned())
    }
}
pub(super) fn strip_ansi(raw: &str) -> String {
    let mut chars = raw.chars().peekable();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\x07' || (c == '\x1b' && chars.next() == Some('\\')) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentinel_rules() {
        let n = "0123456789abcdef";
        let (a, b) = markers(n);
        let good = format!("chatter\n{a}\n\x1b[32mPRD<<<SQUAD_ANSWER>>>\x1b[0m\n{b}\nchatter");
        assert_eq!(answer(&good, n).unwrap(), "PRD<<<SQUAD_ANSWER>>>");
        for raw in [
            "plain".into(),
            "<<<SQUAD_ANSWER>>>x<<<END_SQUAD_ANSWER>>>".into(),
            format!("{b}x{a}"),
            format!("{a}{a}x{b}"),
            format!("{a}x{b}{b}"),
        ] {
            assert_eq!(answer(&raw, n), Err(CliOutcome::Protocol));
        }
        assert_eq!(answer(&format!("{a}\n{b}"), n), Err(CliOutcome::NoText));
    }
}

#[cfg(test)]
mod missing_markers_tests {
    #[test]
    fn muse_unframed_answer_cannot_be_saved_even_when_it_looks_like_a_prd() {
        let raw = include_str!(
            "../../tests/fixtures/cli/muse/1.4.28-R10562.1/missing-markers.synthetic.jsonl"
        );
        let event =
            super::super::events::line(super::super::events::EventShape::MuseJson, raw.trim())
                .unwrap();
        assert_eq!(
            super::answer(&event.text, "0123456789abcdef"),
            Err(super::CliOutcome::Protocol)
        );
    }
}
