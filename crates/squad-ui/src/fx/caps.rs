//! Startup capability resolution. Probing uses the TUI's input owner, never a second reader.
use super::{
    clock::{Clock, SystemClock},
    level::{FxLevel, InvalidFxLevel},
};
use ratatui::layout::Size;
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorTier {
    TrueColor,
    Indexed256,
    Ansi16,
    NoColor,
}
/// Which palette the room is drawn with. `Mono` is the no-colour theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    Mono,
}
/// Terminal background as reported by OSC 11 or `COLORFGBG`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Background {
    Dark,
    Light,
}
impl Background {
    /// Pick whichever of black and white text would contrast more with `rgb`.
    pub fn from_rgb(rgb: (u8, u8, u8)) -> Self {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let luminance = 0.2126 * linear(rgb.0) + 0.7152 * linear(rgb.1) + 0.0722 * linear(rgb.2);
        if luminance > 0.179 {
            Self::Light
        } else {
            Self::Dark
        }
    }
    /// `COLORFGBG` is `fg;bg` or `fg;default;bg`; the last field is the background slot.
    pub fn from_colorfgbg(value: &str) -> Option<Self> {
        match value.rsplit(';').next()?.trim().parse::<u8>().ok()? {
            0..=6 | 8 => Some(Self::Dark),
            7 | 9..=15 => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCaps {
    pub color: ColorTier,
    /// Hardware tier available when a user switches away from the mono preference.
    pub available_color: ColorTier,
    pub theme: ThemeMode,
    pub theme_name: Option<String>,
    /// `SQUAD_THEME=auto` (or unset): the terminal background may still pick the theme.
    pub theme_auto: bool,
    pub synchronized_output: bool,
    pub ssh: bool,
    pub tmux: bool,
    pub size: Size,
    pub level: FxLevel,
    pub debug: bool,
}
impl TerminalCaps {
    /// Pure resolver: tests need not mutate the process environment.
    pub fn resolve(
        env: impl Fn(&str) -> Option<String>,
        synchronized_output: bool,
        size: Size,
    ) -> Result<Self, InvalidFxLevel> {
        let term = env("TERM").unwrap_or_default().to_ascii_lowercase();
        let colorterm = env("COLORTERM").unwrap_or_default().to_ascii_lowercase();
        let preference = env("SQUAD_THEME").unwrap_or_default().to_ascii_lowercase();
        let mono = preference == "mono";
        let no_color = env("NO_COLOR").is_some_and(|v| !v.is_empty());
        let forced = ["CLICOLOR_FORCE", "FORCE_COLOR"]
            .iter()
            .any(|key| env(key).is_some_and(|v| !v.is_empty() && v != "0"));
        let forced_tier = env("FORCE_COLOR")
            .filter(|v| !v.is_empty() && v != "0")
            .map(|v| match v.as_str() {
                "3" => ColorTier::TrueColor,
                "2" => ColorTier::Indexed256,
                _ => ColorTier::Ansi16,
            });
        let available_color = if no_color
            || env("FORCE_COLOR").as_deref() == Some("0")
            || (term == "dumb" && !forced)
            || env("CLICOLOR").as_deref() == Some("0") && !forced
        {
            ColorTier::NoColor
        } else if let Some(tier) = forced_tier {
            tier
        } else if colorterm == "truecolor" || colorterm == "24bit" || term.ends_with("-direct") {
            ColorTier::TrueColor
        } else if term.is_empty() || term == "dumb" || low_colour_term(&term) {
            ColorTier::Ansi16
        } else {
            ColorTier::Indexed256
        };
        let color = if mono {
            ColorTier::NoColor
        } else {
            available_color
        };
        let theme_auto = preference.is_empty() || preference == "auto";
        let theme = match (color, preference.as_str()) {
            (ColorTier::NoColor, _) => ThemeMode::Mono,
            (_, "dark") => ThemeMode::Dark,
            (_, "light") => ThemeMode::Light,
            _ => match env("COLORFGBG").and_then(|v| Background::from_colorfgbg(&v)) {
                Some(Background::Light) => ThemeMode::Light,
                _ => ThemeMode::Dark,
            },
        };
        let ssh = env("SSH_TTY").is_some();
        Ok(Self {
            color,
            available_color,
            theme,
            theme_auto,
            theme_name: (!theme_auto && !matches!(preference.as_str(), "dark" | "light" | "mono"))
                .then_some(preference),
            synchronized_output,
            ssh,
            tmux: env("TMUX").is_some(),
            size,
            level: if crate::accessibility::Presentation::resolve(&env, true).reduced_motion {
                FxLevel::Off
            } else {
                FxLevel::resolve(env("SQUAD_FX").as_deref(), ssh, synchronized_output)?
            },
            debug: env("SQUAD_FX_DEBUG").as_deref() == Some("1"),
        })
    }
    pub fn detect(synchronized_output: bool) -> Result<Self, InvalidFxLevel> {
        Self::detect_with_file(synchronized_output, &[])
    }
    /// Like `detect`, with `SQUAD_THEME` and `SQUAD_FX` lines from the env file as the layer
    /// under the process environment. A bad `SQUAD_FX` in the file is ignored; a bad one in the
    /// process environment is still an error.
    pub fn detect_with_file(
        synchronized_output: bool,
        file: &[(String, String)],
    ) -> Result<Self, InvalidFxLevel> {
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        let args = std::env::args().collect::<Vec<_>>();
        let flag = args
            .windows(2)
            .find(|v| v[0] == "--theme")
            .map(|v| v[1].clone())
            .or_else(|| {
                args.iter()
                    .find_map(|v| v.strip_prefix("--theme=").map(str::to_owned))
            });
        let saved = std::fs::read_to_string(crate::theme::data::config_dir().join("theme"))
            .ok()
            .map(|s| s.trim().to_owned());
        let process = |key: &str| std::env::var_os(key).map(|v| v.to_string_lossy().into_owned());
        let size = Size::new(width, height);
        let resolve = |file: &[(String, String)]| {
            Self::resolve(
                |key| {
                    if key == "SQUAD_THEME" {
                        flag.clone()
                            .or_else(|| layered(&process, file, key))
                            .or_else(|| saved.clone())
                    } else {
                        layered(&process, file, key)
                    }
                },
                synchronized_output,
                size,
            )
        };
        let mut caps = match resolve(file) {
            Err(_) if process("SQUAD_FX").is_none() => {
                let without_fx: Vec<_> = file
                    .iter()
                    .filter(|(k, _)| k != "SQUAD_FX")
                    .cloned()
                    .collect();
                resolve(&without_fx)?
            }
            other => other?,
        };
        if crate::accessibility::Presentation::detect().reduced_motion {
            caps.level = FxLevel::Off;
        }
        Ok(caps)
    }
    /// Whether asking the terminal for its background could change anything.
    pub fn wants_background_query(&self) -> bool {
        self.theme_auto && self.color != ColorTier::NoColor
    }
    /// OSC 11 outranks `COLORFGBG`; only `SQUAD_THEME=auto` listens to either.
    pub fn apply_background(&mut self, background: Option<Background>) {
        if self.wants_background_query()
            && let Some(background) = background
        {
            self.theme = match background {
                Background::Dark => ThemeMode::Dark,
                Background::Light => ThemeMode::Light,
            };
        }
    }
    pub fn full_buffer_passes(&self) -> bool {
        self.synchronized_output && self.level == FxLevel::Full
    }
}

/// One setting: the process environment first; for the two Squad look settings, the env file
/// (last line wins) when the process has none.
pub fn layered(
    process: &impl Fn(&str) -> Option<String>,
    file: &[(String, String)],
    key: &str,
) -> Option<String> {
    process(key).or_else(|| {
        matches!(key, "SQUAD_THEME" | "SQUAD_FX")
            .then(|| {
                file.iter()
                    .rev()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            })
            .flatten()
    })
}

/// TERM values that cannot show 256 colours. Anything else gets the 256 palette.
fn low_colour_term(term: &str) -> bool {
    matches!(
        term,
        "xterm"
            | "linux"
            | "ansi"
            | "screen"
            | "tmux"
            | "rxvt"
            | "rxvt-unicode"
            | "cons25"
            | "putty"
            | "sun"
            | "vt100"
            | "vt102"
            | "vt220"
            | "vt320"
    ) || term.ends_with("-color")
        || term.ends_with("16color")
        || term.ends_with("8color")
        || term.ends_with("88color")
        || term.starts_with("vt")
}

pub const SYNC_QUERY: &[u8] = b"\x1b[?2026$p";
pub const PROBE_TIMEOUT: Duration = Duration::from_millis(100);
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SyncProbeResult {
    pub supported: bool,
    pub pending_input: Vec<u8>,
}

/// `read` is supplied by the terminal input owner and MUST return within its timeout.
/// Unrelated bytes (including keys typed during startup) are returned for normal handling.
/// Invoke in raw mode before starting crossterm's event decoder.
pub fn probe_sync_output(
    writer: &mut impl Write,
    read: impl FnMut(Duration) -> io::Result<Vec<u8>>,
) -> io::Result<SyncProbeResult> {
    probe_with_clock(writer, read, &SystemClock::default())
}
pub fn probe_with_clock(
    writer: &mut impl Write,
    mut read: impl FnMut(Duration) -> io::Result<Vec<u8>>,
    clock: &impl Clock,
) -> io::Result<SyncProbeResult> {
    writer.write_all(SYNC_QUERY)?;
    writer.flush()?;
    let start = clock.now();
    let mut input = Vec::new();
    loop {
        if let Some((start, end, status)) = find_response(&input) {
            input.drain(start..end);
            return Ok(SyncProbeResult {
                supported: matches!(status, b'1' | b'2'),
                pending_input: input,
            });
        }
        let remaining = PROBE_TIMEOUT.saturating_sub(clock.now().saturating_sub(start));
        if remaining.is_zero() {
            break;
        }
        match read(remaining) {
            Ok(bytes) if bytes.is_empty() => break,
            Ok(bytes) => input.extend(bytes),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(SyncProbeResult {
        supported: false,
        pending_input: input,
    })
}
fn find_response(input: &[u8]) -> Option<(usize, usize, u8)> {
    let prefix = b"\x1b[?2026;";
    input
        .windows(prefix.len() + 3)
        .enumerate()
        .find_map(|(i, bytes)| {
            (bytes.starts_with(prefix)
                && bytes[prefix.len() + 1..] == *b"$y"
                && matches!(bytes[prefix.len()], b'0'..=b'4'))
            .then_some((i, i + prefix.len() + 3, bytes[prefix.len()]))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps(
        process: &[(&str, &str)],
        file: &[(&str, &str)],
    ) -> Result<TerminalCaps, InvalidFxLevel> {
        let process = |key: &str| {
            process
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_owned())
        };
        let file: Vec<(String, String)> = file
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        TerminalCaps::resolve(|key| layered(&process, &file, key), true, Size::new(80, 24))
    }

    #[test]
    fn the_env_file_sets_theme_and_motion_and_the_process_wins() {
        let term = ("TERM", "xterm-256color");
        let from_file = caps(&[term], &[("SQUAD_THEME", "light"), ("SQUAD_FX", "off")]).unwrap();
        assert_eq!(from_file.theme, ThemeMode::Light);
        assert!(!from_file.theme_auto);
        assert_eq!(from_file.level, FxLevel::Off);

        let named = caps(&[term], &[("SQUAD_THEME", "dracula")]).unwrap();
        assert_eq!(named.theme_name.as_deref(), Some("dracula"));

        let process_wins = caps(
            &[term, ("SQUAD_THEME", "dark"), ("SQUAD_FX", "full")],
            &[("SQUAD_THEME", "light"), ("SQUAD_FX", "off")],
        )
        .unwrap();
        assert_eq!(process_wins.theme, ThemeMode::Dark);
        assert_eq!(process_wins.level, FxLevel::Full);

        let later_line_wins = caps(
            &[term],
            &[("SQUAD_THEME", "light"), ("SQUAD_THEME", "dark")],
        )
        .unwrap();
        assert_eq!(later_line_wins.theme, ThemeMode::Dark);

        let other_keys_stay_process_only = caps(&[term], &[("NO_COLOR", "1")]).unwrap();
        assert_ne!(other_keys_stay_process_only.color, ColorTier::NoColor);
    }
}
