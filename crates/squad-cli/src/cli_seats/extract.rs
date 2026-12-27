//! Call-specific answer framing. Pack text and ordinary markers cannot select an answer.
use super::health::CliOutcome;
pub fn markers(nonce: &str) -> (String, String) {
    (
        format!("<<<SQUAD_ANSWER:{nonce}>>>"),
        format!("<<<END_SQUAD_ANSWER:{nonce}>>>"),
    )
}
/// Spaces and line ends a marker line may carry and still be recognised. It also bounds the held
/// line, so each character costs the same however long the line is.
const PADDING: usize = 64;
/// Keeps the two marker lines of one call out of the live view. Text passes through as it
/// arrives; only a line that could still turn out to be a marker is held back.
pub struct LiveView {
    markers: [String; 2],
    line: String,
    /// The current line is ordinary text and is already on screen.
    passing: bool,
}
impl LiveView {
    pub fn new(nonce: &str) -> Self {
        let (start, end) = markers(nonce);
        Self {
            markers: [start, end],
            line: String::new(),
            passing: false,
        }
    }
    pub fn push(&mut self, text: &str) -> String {
        let mut shown = String::new();
        for c in text.chars() {
            if self.passing {
                shown.push(c);
                self.passing = c != '\n';
                continue;
            }
            self.line.push(c);
            let held = self.line.trim();
            if c == '\n' {
                if !self.markers.iter().any(|m| m == held) {
                    shown.push_str(&self.line);
                }
                self.line.clear();
            } else if self.line.len() > self.markers[1].len() + PADDING
                || !self.markers.iter().any(|m| m.starts_with(held))
            {
                shown.push_str(&self.line);
                self.line.clear();
                self.passing = true;
            }
        }
        shown
    }
    /// What was still held when the stream ended.
    pub fn finish(&mut self) -> String {
        let line = std::mem::take(&mut self.line);
        if self.markers.iter().any(|m| m == line.trim()) {
            String::new()
        } else {
            line
        }
    }
}
/// The stand-in between the markers; a reply that only repeats it has no answer.
const PLACEHOLDER: &str = "Your answer";
pub fn instructions(nonce: &str) -> String {
    let (start, end) = markers(nonce);
    format!(
        "\nReturn only the finished answer between these exact markers, once each:\n{start}\n{PLACEHOLDER}\n{end}\nDo not use tools."
    )
}
/// How an answer may be closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// One start marker and one end marker.
    EndMarker,
    /// Also a second start marker in place of the end. Muse only, and only after
    /// its stream reported a successful terminal event.
    EndOrRepeatedStart,
}
pub fn answer(raw: &str, nonce: &str, closing: Closing) -> Result<String, CliOutcome> {
    if nonce.is_empty() || !nonce.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(CliOutcome::Protocol);
    }
    let raw = strip_ansi(raw);
    let (start, end) = markers(nonce);
    if closing == Closing::EndOrRepeatedStart
        && let Some(text) = closed_with_start(&raw, &start, &end)
    {
        return accept(text);
    }
    if raw.matches(&start).count() != 1 || raw.matches(&end).count() != 1 {
        return Err(CliOutcome::Protocol);
    }
    let from = raw.find(&start).unwrap() + start.len();
    let to = raw.find(&end).unwrap();
    if to < from {
        return Err(CliOutcome::Protocol);
    }
    accept(raw[from..to].trim().to_owned())
}
fn accept(text: String) -> Result<String, CliOutcome> {
    if text.is_empty() || text == PLACEHOLDER {
        Err(CliOutcome::NoText)
    } else {
        Ok(text)
    }
}
/// Exactly: start marker alone on the first non-blank line, text, start marker
/// alone on the last non-blank line, and no end marker anywhere.
fn closed_with_start(raw: &str, start: &str, end: &str) -> Option<String> {
    if raw.matches(start).count() != 2 || raw.contains(end) {
        return None;
    }
    let (first, rest) = raw.trim().split_once('\n')?;
    let (body, last) = rest.rsplit_once('\n')?;
    let text = body.trim();
    (first.trim() == start && last.trim() == start && !text.is_empty()).then(|| text.to_owned())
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
                    if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            // Longer codes such as ESC ( B: skip through the final character.
            Some(' '..='/') => {
                for c in chars.by_ref() {
                    if ('0'..='~').contains(&c) {
                        break;
                    }
                }
            }
            // Hidden text blocks: skip everything up to ESC \.
            Some('P' | 'X' | '^' | '_') => {
                while let Some(c) = chars.next() {
                    if c == '\x1b' && chars.next_if_eq(&'\\').is_some() {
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
    fn a_doubled_escape_still_ends_a_hidden_block() {
        for hidden in ["\x1bPh\x1b\x1b\\", "\x1b]0;h\x1b\x1b\\"] {
            assert_eq!(strip_ansi(&format!("{hidden}PRD")), "PRD", "{hidden:?}");
        }
    }

    #[test]
    fn a_repeated_instruction_is_not_an_answer() {
        let n = "0123456789abcdef";
        let (a, _) = markers(n);
        for raw in [instructions(n), format!("{a}\nYour answer\n{a}")] {
            assert_eq!(
                answer(&raw, n, Closing::EndOrRepeatedStart),
                Err(CliOutcome::NoText),
                "{raw:?}"
            );
        }
    }
    #[test]
    fn longer_terminal_codes_leave_nothing_behind() {
        assert_eq!(strip_ansi("PRD\x1b(B\x1b[m"), "PRD");
        for code in [
            "\x1bPhidden\x1b\\",
            "\x1bXhidden\x1b\\",
            "\x1b^hidden\x1b\\",
            "\x1b_hidden\x1b\\",
        ] {
            assert_eq!(strip_ansi(&format!("P{code}RD")), "PRD", "{code:?}");
        }
    }
    #[test]
    fn an_empty_or_odd_answer_code_is_refused() {
        for n in ["", " ", "a>b"] {
            let (a, b) = markers(n);
            assert_eq!(
                answer(&format!("{a}\nPRD\n{b}"), n, Closing::EndMarker),
                Err(CliOutcome::Protocol),
                "{n:?}"
            );
        }
    }
    #[test]
    fn sentinel_rules() {
        let n = "0123456789abcdef";
        let (a, b) = markers(n);
        let good = format!("chatter\n{a}\n\x1b[32mPRD<<<SQUAD_ANSWER>>>\x1b[0m\n{b}\nchatter");
        assert_eq!(
            answer(&good, n, Closing::EndMarker).unwrap(),
            "PRD<<<SQUAD_ANSWER>>>"
        );
        for raw in [
            "plain".into(),
            "<<<SQUAD_ANSWER>>>x<<<END_SQUAD_ANSWER>>>".into(),
            format!("{b}x{a}"),
            format!("{a}{a}x{b}"),
            format!("{a}x{b}{b}"),
        ] {
            assert_eq!(
                answer(&raw, n, Closing::EndOrRepeatedStart),
                Err(CliOutcome::Protocol)
            );
        }
        assert_eq!(
            answer(&format!("{a}\n{b}"), n, Closing::EndOrRepeatedStart),
            Err(CliOutcome::NoText)
        );
    }
}

#[cfg(test)]
mod start_closed_tests {
    use super::*;
    const N: &str = "0123456789abcdef";
    #[test]
    fn a_muse_answer_closed_with_the_start_marker_is_accepted() {
        let (a, _) = markers(N);
        for raw in [
            format!("{a}\n# PRD\n\nBody\n{a}"),
            format!("\n  \n{a}\r\n# PRD\n\nBody\n\n{a}\n\n"),
            format!("\x1b[32m{a}\x1b[0m\n# PRD\n\nBody\n{a}"),
        ] {
            let got = answer(&raw, N, Closing::EndOrRepeatedStart).unwrap();
            assert_eq!(got.replace('\r', ""), "# PRD\n\nBody", "{raw:?}");
            // Any other kind of seat refuses the same text.
            assert_eq!(
                answer(&raw, N, Closing::EndMarker),
                Err(CliOutcome::Protocol)
            );
        }
    }
    #[test]
    fn every_other_start_marker_shape_stays_refused() {
        let (a, b) = markers(N);
        let other = markers("ffffffffffffffff").0;
        for raw in [
            format!("{a}\ntruncated answer"),
            format!("truncated answer\n{a}"),
            format!("{a}\none\n{a}\ntwo"),
            format!("chatter\n{a}\nPRD\n{a}"),
            format!("{a}\nPRD\n{a}\nmore"),
            format!("{a} PRD\n{a}"),
            format!("{a}\nPRD {a}"),
            format!("{a}\nPRD\n{a} done"),
            format!("{a}\n{a}"),
            format!("{a}\n\n  \n{a}"),
            format!("{a}\nPRD\n{a}\nmore\n{a}"),
            format!("{a}\nPRD\n{b}\n{a}"),
            format!("{a}\n{b}\nPRD\n{a}"),
            format!("{a}\nPRD\n{other}"),
            format!("{other}\nPRD\n{other}"),
        ] {
            assert_eq!(
                answer(&raw, N, Closing::EndOrRepeatedStart),
                Err(CliOutcome::Protocol),
                "{raw:?}"
            );
        }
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
            super::answer(
                &event.text,
                "0123456789abcdef",
                super::Closing::EndOrRepeatedStart
            ),
            Err(super::CliOutcome::Protocol)
        );
    }
    #[test]
    fn live_text_stops_holding_a_line_too_long_to_be_a_marker() {
        use crate::cli_seats::extract::{LiveView, markers};
        let (start, _) = markers("abc");
        for long in [" ".repeat(4096), format!("{start}{}", " ".repeat(4096))] {
            assert_eq!(LiveView::new("abc").push(&long), long);
        }
        let padded = format!("    {start}  \r\nPRD\n");
        assert_eq!(LiveView::new("abc").push(&padded), "PRD\n");
    }
    #[test]
    fn live_text_hides_marker_lines_however_they_are_split() {
        use crate::cli_seats::extract::{LiveView, markers};
        let (start, end) = markers("abc");
        let full = format!("{start}\n# Plan <<< kept\n<<<also kept\n{end}");
        for size in 1..full.len() {
            let mut view = LiveView::new("abc");
            let mut shown = String::new();
            for chunk in full.as_bytes().chunks(size) {
                shown.push_str(&view.push(std::str::from_utf8(chunk).unwrap()));
            }
            shown.push_str(&view.finish());
            assert_eq!(shown, "# Plan <<< kept\n<<<also kept\n", "chunks of {size}");
        }
    }
}
