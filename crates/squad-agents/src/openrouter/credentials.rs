//! Keep literal reflected authorization credentials out of successful provider material.
//! This matches the configured key's exact bytes, including across text deltas;
//! Completed answers also scrub decoded JSON strings and terminal-normalized text.
use super::*;

impl OpenRouterClient {
    /// Scrub completed material after JSON string decoding and terminal cleaning,
    /// before validators can turn it into persisted typed output.
    pub fn scrub_success(&self, text: &str) -> String {
        scrub_success(text, self.credential())
    }

    pub(super) fn credential(&self) -> &str {
        std::str::from_utf8(self.authorization.as_bytes())
            .unwrap_or_default()
            .strip_prefix("Bearer ")
            .unwrap_or_default()
    }

    pub(super) fn redact_value(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = redact(text, self.credential()),
            Value::Array(values) => values.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(values) => {
                for (name, mut value) in std::mem::take(values) {
                    self.redact_value(&mut value);
                    values.insert(redact(&name, self.credential()), value);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn redact(text: &str, key: &str) -> String {
    if key.is_empty() {
        text.to_owned()
    } else {
        text.replace(key, "[REDACTED]")
    }
}

/// Withhold a possible credential prefix until the next delta disambiguates it.
/// Per-delta replacement alone leaks keys split across SSE frames.
pub(super) struct TextRedactor<'a> {
    key: &'a str,
    pending: String,
    terminal: TerminalCleaner,
}
impl<'a> TextRedactor<'a> {
    pub(super) fn new(key: &'a str) -> Self {
        Self {
            key,
            pending: String::new(),
            terminal: TerminalCleaner::default(),
        }
    }
    pub(super) fn push(&mut self, text: &str) -> String {
        self.pending.push_str(&self.terminal.push(text));
        if self.key.is_empty() {
            return std::mem::take(&mut self.pending);
        }
        let clean = redact(&self.pending, self.key);
        let keep = self
            .key
            .char_indices()
            .map(|(n, _)| n)
            .rev()
            .find(|&n| clean.ends_with(&self.key[..n]))
            .unwrap_or(0);
        let boundary = clean.len() - keep;
        self.pending = clean[boundary..].to_owned();
        clean[..boundary].to_owned()
    }
    pub(super) fn finish(&mut self) -> String {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reflected_credentials_are_redacted_at_every_stream_split() {
        for key in ["fixture-reflected-key", "sésame🔑", "a"] {
            let input = format!("prefix {key}{key} suffix");
            let expected = input.replace(key, "[REDACTED]");
            for split in input.char_indices().map(|(n, _)| n) {
                let mut redactor = TextRedactor::new(key);
                let mut output = redactor.push(&input[..split]);
                output.push_str(&redactor.push(&input[split..]));
                output.push_str(&redactor.finish());
                assert_eq!(output, expected, "split {split}");
            }
            let mut redactor = TextRedactor::new(key);
            let mut output = String::new();
            for c in input.chars() {
                output.push_str(&redactor.push(&c.to_string()));
            }
            output.push_str(&redactor.finish());
            assert_eq!(output, expected);
        }
    }
}

// Keep the terminal parser state across deltas, including split CSI/OSC sequences.
#[derive(Default)]
struct TerminalCleaner {
    state: u8,
    escaped: bool,
    cr: bool,
}
impl TerminalCleaner {
    fn push(&mut self, text: &str) -> String {
        let mut output = String::new();
        for c in text.chars() {
            match self.state {
                1 => {
                    self.state = match c {
                        '[' => 2,
                        ']' | 'P' | 'X' | '^' | '_' => 3,
                        ' '..='/' => 4,
                        _ => 0,
                    }
                }
                2 | 4 => {
                    if ('@'..='~').contains(&c) {
                        self.state = 0;
                    }
                }
                3 => {
                    if matches!(c, '\u{9c}' | '\u{7}') || (self.escaped && c == '\\') {
                        self.state = 0;
                    }
                    self.escaped = c == '\u{1b}';
                }
                _ => match c {
                    '\u{1b}' => self.state = 1,
                    '\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}' => self.state = 3,
                    '\u{9b}' => self.state = 2,
                    '\r' => {
                        output.push('\n');
                        self.cr = true;
                    }
                    '\n' if self.cr => self.cr = false,
                    '\n' | '\t' => {
                        output.push(c);
                        self.cr = false;
                    }
                    c if c.is_control()
                        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') =>
                        {}
                    c => {
                        output.push(c);
                        self.cr = false;
                    }
                },
            }
        }
        output
    }
}

fn scrub_success(text: &str, key: &str) -> String {
    let clean = TerminalCleaner::default().push(text);
    // Decode each JSON string token, scrub it, then encode it again. This keeps
    // prose/code fences and JSON structure intact while covering keys and values.
    let mut output = String::new();
    let mut rest = clean.as_str();
    while let Some(start) = rest.find('"') {
        output.push_str(&rest[..start]);
        rest = &rest[start..];
        let mut escaped = false;
        let mut end = None;
        for (offset, c) in rest.char_indices().skip(1) {
            if c == '"' && !escaped {
                end = Some(offset + 1);
                break;
            }
            escaped = c == '\\' && !escaped;
        }
        let Some(end) = end else {
            break;
        };
        let token = &rest[..end];
        if let Ok(decoded) = serde_json::from_str::<String>(token) {
            let scrubbed = redact(&TerminalCleaner::default().push(&decoded), key);
            if scrubbed != decoded {
                output.push_str(&serde_json::to_string(&scrubbed).expect("string serializes"));
            } else {
                output.push_str(token);
            }
        } else {
            output.push_str(token);
        }
        rest = &rest[end..];
    }
    output.push_str(rest);
    redact(&output, key)
}

#[cfg(test)]
mod decoded_tests {
    use super::*;
    fn key() -> String {
        format!("sk-or-v1-{}", "c".repeat(64))
    }
    #[test]
    fn successful_json_is_scrubbed_after_decoding() {
        let key = key();
        let encoded = format!(
            r#"{{"reason":"\u0073{}","nested":{{"{}":"safe"}}}}"#,
            &key[1..],
            key.replace('s', "\\u0073")
        );
        let value: Value = serde_json::from_str(&scrub_success(&encoded, &key)).unwrap();
        assert!(!value.to_string().contains(&key));
        assert_eq!(value["reason"], "[REDACTED]");
    }
    #[test]
    fn successful_text_is_scrubbed_after_terminal_cleaning() {
        let key = key();
        for separator in ["\0", "\x1b[31m", "\u{200e}", "\x1b]title\x07"] {
            let input = format!("s{separator}{}", &key[1..]);
            assert_eq!(scrub_success(&input, &key), "[REDACTED]");
            for split in input.char_indices().map(|(n, _)| n) {
                let mut stream = TextRedactor::new(&key);
                let mut output = stream.push(&input[..split]);
                output.push_str(&stream.push(&input[split..]));
                output.push_str(&stream.finish());
                assert!(!output.contains(&key));
                assert_eq!(output, "[REDACTED]");
            }
        }
    }
}
