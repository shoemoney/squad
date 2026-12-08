//! Keep literal reflected authorization credentials out of successful provider material.
//! This matches the configured key's exact bytes, including across text deltas;
//! arbitrary encodings and obfuscations of provider material are not decoded.
use super::*;

impl OpenRouterClient {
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
}
impl<'a> TextRedactor<'a> {
    pub(super) fn new(key: &'a str) -> Self {
        Self {
            key,
            pending: String::new(),
        }
    }
    pub(super) fn push(&mut self, text: &str) -> String {
        self.pending.push_str(text);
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
