//! Append-only, linear screen-reader renderer. The menu controller can feed
//! snapshots here without entering raw mode or the alternate screen.
use std::io::{self, Write};
#[derive(Default)]
pub struct Renderer {
    last: String,
}
impl Renderer {
    pub fn menu(
        &mut self,
        out: &mut impl Write,
        title: &str,
        options: &[(&str, &str)],
        selected: usize,
    ) -> io::Result<()> {
        let mut text = format!("{}\n", crate::markdown::sanitize(title));
        for (i, (label, key)) in options.iter().enumerate() {
            text.push_str(&format!(
                "{}: {} ({})\n",
                if i == selected { "Selected" } else { "Option" },
                crate::markdown::sanitize(label),
                crate::markdown::sanitize(key)
            ));
        }
        self.emit(out, text)
    }
    pub fn result(&mut self, out: &mut impl Write, label: &str, body: &str) -> io::Result<()> {
        self.emit(
            out,
            format!(
                "Result: {}\n{}\n",
                crate::markdown::sanitize(label),
                crate::markdown::sanitize(body)
            ),
        )
    }
    fn emit(&mut self, out: &mut impl Write, text: String) -> io::Result<()> {
        let text = if crate::accessibility::Presentation::detect().ascii {
            crate::accessibility::ascii(&text)
        } else {
            text
        };
        if text != self.last {
            out.write_all(text.as_bytes())?;
            out.flush()?;
            self.last = text;
        }
        Ok(())
    }
}
