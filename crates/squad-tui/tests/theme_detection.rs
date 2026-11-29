//! Theme selection, colour depth and the terminal-background probe.
use ratatui::layout::Size;
use squad_tui::{
    fx::{Background, ColorTier, TerminalCaps, ThemeMode},
    terminal::{BACKGROUND_QUERY, parse_background_reply, query_background},
};
use std::{collections::BTreeMap, io, time::Duration};

fn caps(vars: &[(&str, &str)]) -> TerminalCaps {
    let vars: BTreeMap<_, _> = vars.iter().copied().collect();
    TerminalCaps::resolve(
        |key| vars.get(key).map(|v| (*v).to_owned()),
        false,
        Size::new(80, 24),
    )
    .unwrap()
}

#[test]
fn squad_theme_selects_the_palette() {
    let base = [("TERM", "xterm-256color")];
    let with = |theme: &'static str| {
        let mut vars = base.to_vec();
        vars.push(("SQUAD_THEME", theme));
        caps(&vars)
    };
    assert_eq!(caps(&base).theme, ThemeMode::Dark);
    assert!(caps(&base).theme_auto);
    assert_eq!(with("light").theme, ThemeMode::Light);
    assert!(!with("light").theme_auto);
    assert_eq!(with("dark").theme, ThemeMode::Dark);
    assert_eq!(with("auto").theme, ThemeMode::Dark);
    assert!(with("auto").theme_auto);
    let mono = with("mono");
    assert_eq!(
        (mono.theme, mono.color),
        (ThemeMode::Mono, ColorTier::NoColor)
    );
    assert_eq!(with("LIGHT").theme, ThemeMode::Light);
}

#[test]
fn no_color_forces_mono_whatever_the_theme_says() {
    let caps = caps(&[
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("SQUAD_THEME", "light"),
        ("NO_COLOR", "1"),
    ]);
    assert_eq!(
        (caps.theme, caps.color),
        (ThemeMode::Mono, ColorTier::NoColor)
    );
    assert!(!caps.wants_background_query());
}

#[test]
fn colorfgbg_is_the_fallback_and_osc11_outranks_it() {
    let light = |value| caps(&[("TERM", "xterm-256color"), ("COLORFGBG", value)]);
    assert_eq!(light("0;15").theme, ThemeMode::Light);
    assert_eq!(light("0;default;15").theme, ThemeMode::Light);
    assert_eq!(light("15;0").theme, ThemeMode::Dark);
    assert_eq!(light("garbage").theme, ThemeMode::Dark);
    let mut c = light("0;15");
    c.apply_background(Some(Background::Dark));
    assert_eq!(c.theme, ThemeMode::Dark, "OSC 11 wins over COLORFGBG");
    c.apply_background(None);
    assert_eq!(
        c.theme,
        ThemeMode::Dark,
        "no answer leaves the choice alone"
    );
    let mut explicit = caps(&[("TERM", "xterm-256color"), ("SQUAD_THEME", "dark")]);
    explicit.apply_background(Some(Background::Light));
    assert_eq!(
        explicit.theme,
        ThemeMode::Dark,
        "an explicit theme ignores the terminal"
    );
}

#[test]
fn colour_depth_follows_colorterm_then_term() {
    let tier = |vars: &[(&str, &str)]| caps(vars).color;
    assert_eq!(
        tier(&[("TERM", "xterm"), ("COLORTERM", "truecolor")]),
        ColorTier::TrueColor
    );
    assert_eq!(
        tier(&[("TERM", "xterm"), ("COLORTERM", "24bit")]),
        ColorTier::TrueColor
    );
    assert_eq!(tier(&[("TERM", "xterm-256color")]), ColorTier::Indexed256);
    assert_eq!(tier(&[("TERM", "xterm-kitty")]), ColorTier::Indexed256);
    assert_eq!(tier(&[("TERM", "alacritty")]), ColorTier::Indexed256);
    for term in [
        "xterm-16color",
        "xterm-color",
        "linux",
        "vt100",
        "screen",
        "ansi",
        "xterm",
    ] {
        assert_eq!(tier(&[("TERM", term)]), ColorTier::Ansi16, "{term}");
    }
    assert_eq!(tier(&[("TERM", "dumb")]), ColorTier::NoColor);
}

#[test]
fn osc11_replies_parse_in_every_common_shape() {
    let dark = Some(Background::Dark);
    let light = Some(Background::Light);
    assert_eq!(
        parse_background_reply(b"\x1b]11;rgb:ffff/ffff/ffff\x07"),
        light
    );
    assert_eq!(
        parse_background_reply(b"\x1b]11;rgb:ffff/ffff/ffff\x1b\\"),
        light
    );
    assert_eq!(
        parse_background_reply(b"\x1b]11;rgb:0000/0000/0000\x07"),
        dark
    );
    assert_eq!(parse_background_reply(b"\x1b]11;rgb:ff/ff/ff\x07"), light);
    assert_eq!(parse_background_reply(b"\x1b]11;rgb:f/f/f\x07"), light);
    assert_eq!(
        parse_background_reply(b"\x1b]11;rgba:1c1c/1c1c/1c1c/ffff\x07"),
        dark
    );
    assert_eq!(
        parse_background_reply(b"\x1b]11;rgb:fdfd/f6f6/e3e3\x07"),
        light
    );
    assert_eq!(
        parse_background_reply(b"junk\x1b]11;rgb:0000/0000/0000\x07\x1b[?62;c"),
        dark
    );
    for bad in [
        &b""[..],
        b"\x1b]11;rgb:zz/zz/zz\x07",
        b"\x1b]11;#ffffff\x07",
        b"\x1b]11;rgb:ff/ff\x07",
        b"\x1b[?62c",
    ] {
        assert_eq!(parse_background_reply(bad), None, "{bad:?}");
    }
}

#[test]
fn a_silent_terminal_returns_none_within_the_budget_and_reads_nothing_back() {
    let mut written = Vec::new();
    let mut calls = 0;
    let started = std::time::Instant::now();
    let answer = query_background(
        &mut written,
        |timeout| {
            calls += 1;
            assert!(timeout <= Duration::from_millis(40));
            std::thread::sleep(timeout);
            Ok(None)
        },
        Duration::from_millis(40),
    );
    assert_eq!(answer, None);
    assert_eq!(written, BACKGROUND_QUERY);
    assert!(calls >= 1);
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "must not hang startup"
    );
}

#[test]
fn a_failing_terminal_or_writer_is_not_fatal() {
    let mut written = Vec::new();
    let answer = query_background(
        &mut written,
        |_| Err(io::Error::from(io::ErrorKind::BrokenPipe)),
        Duration::from_millis(20),
    );
    assert_eq!(answer, None);
    struct Closed;
    impl io::Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assert_eq!(
        query_background(&mut Closed, |_| Ok(None), Duration::from_millis(20)),
        None
    );
}

#[test]
fn fragmented_replies_are_collected_and_the_attribute_reply_ends_the_wait() {
    let mut chunks = [
        b"\x1b]11;rgb:ff".to_vec(),
        b"ff/ffff/ffff\x07\x1b[?6".to_vec(),
        b"2;c".to_vec(),
    ]
    .into_iter();
    let mut reads = 0;
    let answer = query_background(
        &mut Vec::new(),
        |_| {
            reads += 1;
            Ok(chunks.next())
        },
        Duration::from_secs(5),
    );
    assert_eq!(answer, Some(Background::Light));
    assert_eq!(
        reads, 3,
        "stops at the device-attributes reply, not at the timeout"
    );
}

#[test]
fn a_terminal_that_ignores_osc11_but_answers_attributes_finishes_at_once() {
    let mut chunks = [b"\x1b[?62;4c".to_vec()].into_iter();
    let started = std::time::Instant::now();
    let answer = query_background(
        &mut Vec::new(),
        |_| Ok(chunks.next()),
        Duration::from_secs(5),
    );
    assert_eq!(answer, None);
    assert!(started.elapsed() < Duration::from_millis(200));
}

#[test]
fn late_background_replies_never_become_composer_text_and_real_keys_survive() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
    use squad_tui::app::App;
    for st in [false, true] {
        let mut a = App::new(caps(&[("TERM", "xterm-256color")]));
        let mut key = |code, mods| {
            a.handle(
                Event::Key(KeyEvent::new(code, mods)),
                Duration::from_secs(5),
            )
        };
        key(KeyCode::Char('x'), M::NONE);
        // Crossterm decodes ESC ] as Alt+], including when the OSC is split across reads.
        key(KeyCode::Char(']'), M::ALT);
        for c in "11;rgb:ffff/ffff/ffff".chars() {
            key(KeyCode::Char(c), M::NONE);
        }
        if st {
            key(KeyCode::Char('\\'), M::ALT);
        } else {
            key(KeyCode::Char('g'), M::CONTROL);
        }
        key(KeyCode::Char('y'), M::NONE);
        assert_eq!(a.input.text(), "xy");
        assert_eq!(a.theme.mode(), ThemeMode::Light);
    }
}

#[test]
fn async_background_probe_cannot_end_keyboard_negotiation_early() {
    let mut written = Vec::new();
    squad_tui::terminal::request_background(&mut written).unwrap();
    assert_eq!(written, b"\x1b]11;?\x07");
    assert!(!written.windows(3).any(|bytes| bytes == b"\x1b[c"));
}
