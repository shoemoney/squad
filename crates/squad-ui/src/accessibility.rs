//! Shared presentation policy. Environment resolution is pure for contract tests.
use std::io::IsTerminal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presentation {
    pub fullscreen: bool,
    pub plain: bool,
    pub color: bool,
    pub ascii: bool,
    pub reduced_motion: bool,
}
impl Presentation {
    pub fn resolve(env: impl Fn(&str) -> Option<String>, tty: bool) -> Self {
        let enabled = |name| env(name).is_some_and(|v| !v.is_empty() && v != "0");
        let plain = enabled("SQUAD_PLAIN");
        let dumb = env("TERM").as_deref() == Some("dumb");
        let forced = enabled("CLICOLOR_FORCE") || enabled("FORCE_COLOR");
        let locale = env("LC_ALL")
            .filter(|s| !s.is_empty())
            .or_else(|| env("LC_CTYPE").filter(|s| !s.is_empty()))
            .or_else(|| env("LANG"))
            .unwrap_or_else(|| "UTF-8".into())
            .to_ascii_lowercase();
        Self {
            fullscreen: tty && !dumb && !plain,
            plain,
            color: !env("NO_COLOR").is_some_and(|v| !v.is_empty())
                && env("FORCE_COLOR").as_deref() != Some("0")
                && !plain
                && (forced || (tty && !dumb && env("CLICOLOR").as_deref() != Some("0"))),
            ascii: !locale.contains("utf-8") && !locale.contains("utf8"),
            reduced_motion: enabled("SQUAD_REDUCED_MOTION") || plain,
        }
    }
    pub fn detect() -> Self {
        let mut policy = Self::resolve(
            |key| std::env::var_os(key).map(|v| v.to_string_lossy().into_owned()),
            std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
        );
        policy.reduced_motion |= macos_reduce_motion();
        policy
    }
}
#[cfg(target_os = "macos")]
fn macos_reduce_motion() -> bool {
    // A local preferences read, once at startup; no service or network access.
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::process::Command::new("/usr/bin/defaults")
            .args(["read", "com.apple.universalaccess", "reduceMotion"])
            .output()
            .is_ok_and(|out| out.status.success() && out.stdout.starts_with(b"1"))
    })
}
#[cfg(not(target_os = "macos"))]
fn macos_reduce_motion() -> bool {
    false
}

/// Total fallback: every non-ASCII scalar has a printable replacement, including
/// provider content and newly introduced glyphs. Never send unrepresentable text.
pub fn ascii(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            c if c.is_ascii() => c,
            '─' | '━' | '═' | '—' | '–' | '┄' | '┅' | '┈' | '┉' | '╌' | '╍' => {
                '-'
            }
            '│' | '┃' | '║' | '┆' | '┇' | '┊' | '┋' | '╎' | '╏' => '|',
            '╱' => '/',
            '╲' => '\\',
            '╳' => 'x',
            '┌'..='╿' => '+',
            '✓' | '✔' | '☑' | '✅' => 'v',
            '☐' => '_',
            '⚠' => '!',
            '✗' | '✘' | '×' | '❌' | '🚫' => 'x',
            '▶' | '▷' | '▸' | '▹' | '→' | '›' => '>',
            '◀' | '◁' | '◂' | '◃' | '←' | '‹' => '<',
            '↑' | '▲' | '△' => '^',
            '↓' | '▼' | '▽' => 'v',
            '•' | '·' | '●' => '*',
            '○' | '◌' => 'o',
            '◉' => '@',
            '▱' | '░' => '.',
            '▰' | '▓' => '#',
            '▒' => ':',
            '▁' => '1',
            '▂' => '2',
            '▃' => '3',
            '▄' => '4',
            '▅' => '5',
            '▆' => '6',
            '▇' => '7',
            '█' => '8',
            '⠋' | '⠼' | '⠇' => '|',
            '⠙' | '⠴' | '⠏' => '/',
            '⠹' | '⠦' => '-',
            '⠸' | '⠧' => '\\',
            '…' => '.',
            _ => '?',
        })
        .collect()
}
/// Human headless output uses the same total glyph fallback as the cell backend.
/// Keep JSON and saved documents on their original UTF-8 writers.
pub struct TextOutput<W> {
    pub inner: W,
    pub ascii: bool,
}
impl<W: std::io::Write> std::io::Write for TextOutput<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.ascii {
            self.inner
                .write_all(ascii(&String::from_utf8_lossy(bytes)).as_bytes())?;
            Ok(bytes.len())
        } else {
            self.inner.write(bytes)
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
