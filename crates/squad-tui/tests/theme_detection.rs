//! Theme selection, colour depth and the terminal-background probe.
use ratatui::layout::Size;
use squad_tui::{
    fx::{Background, ColorTier, TerminalCaps, ThemeMode},
    terminal::parse_background_reply,
};
use std::{collections::BTreeMap, time::Duration};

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

mod reply_filter {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
    use squad_tui::{fx::Background, terminal::BackgroundReplies};
    use std::time::{Duration, Instant};

    fn key(code: KeyCode, mods: M) -> Event {
        Event::Key(KeyEvent::new(code, mods))
    }
    fn alt_bracket() -> Event {
        key(KeyCode::Char(']'), M::ALT)
    }
    fn chars(text: &str) -> Vec<Event> {
        text.chars()
            .map(|c| key(KeyCode::Char(c), M::NONE))
            .collect()
    }
    fn feed(filter: &mut BackgroundReplies, events: Vec<Event>) -> Vec<Event> {
        events.into_iter().flat_map(|e| filter.push(e)).collect()
    }

    #[test]
    fn a_users_own_alt_bracket_then_typing_is_replayed_intact_and_in_order() {
        let mut filter = BackgroundReplies::default();
        let mut typed = vec![alt_bracket()];
        typed.extend(chars("hello"));
        let mut replayed = feed(&mut filter, typed.clone());
        assert_eq!(replayed, typed);
        assert!(filter.deadline().is_none(), "nothing stays held");
        assert!(filter.background.is_none());
        // A longer false start that still mismatches the reply prefix.
        let mut typed = vec![alt_bracket()];
        typed.extend(chars("11x"));
        replayed = feed(&mut filter, typed.clone());
        assert_eq!(replayed, typed);
    }

    #[test]
    fn a_held_alt_bracket_is_not_overtaken_by_paste_mouse_or_resize() {
        for other in [
            Event::Paste("pasted".into()),
            Event::Resize(100, 30),
            Event::Mouse(crossterm::event::MouseEvent {
                kind: crossterm::event::MouseEventKind::Moved,
                column: 3,
                row: 4,
                modifiers: M::NONE,
            }),
            Event::FocusGained,
        ] {
            let mut filter = BackgroundReplies::default();
            assert!(filter.push(alt_bracket()).is_empty(), "held");
            assert_eq!(
                filter.push(other.clone()),
                vec![alt_bracket(), other.clone()],
                "the user's key stays ahead of {other:?}"
            );
            assert!(filter.deadline().is_none());
        }
    }

    #[test]
    fn a_resize_in_the_middle_of_a_reply_does_not_leak_it() {
        let mut filter = BackgroundReplies::default();
        let mut out = feed(&mut filter, vec![alt_bracket()]);
        out.extend(feed(&mut filter, chars("11;rgb:ffff")));
        out.extend(filter.push(Event::Resize(90, 30)));
        out.extend(feed(&mut filter, chars("/ffff/ffff")));
        out.extend(filter.push(key(KeyCode::Char('g'), M::CONTROL)));
        assert_eq!(out, vec![Event::Resize(90, 30)]);
        assert_eq!(filter.background, Some(Background::Light));
    }

    #[test]
    fn an_unterminated_reply_is_dropped_and_only_the_next_real_key_survives() {
        let mut filter = BackgroundReplies::default();
        let mut out = feed(&mut filter, vec![alt_bracket()]);
        out.extend(feed(&mut filter, chars("11;rgb:ffff")));
        assert!(out.is_empty(), "held while it still looks like a reply");
        out.extend(filter.push(key(KeyCode::Char('x'), M::NONE)));
        assert_eq!(out, chars("x"), "no reply bytes reach the composer");
        assert!(filter.deadline().is_none());
        assert!(filter.background.is_none(), "never completed");
    }

    #[test]
    fn a_timed_out_reply_is_dropped_but_a_timed_out_user_key_is_replayed() {
        let later = Instant::now() + Duration::from_secs(5);
        let mut filter = BackgroundReplies::default();
        feed(&mut filter, vec![alt_bracket()]);
        feed(&mut filter, chars("11;rgb:ff"));
        assert!(filter.deadline().is_some());
        assert!(filter.expire_at(Instant::now()).is_empty(), "not yet");
        assert!(
            filter.expire_at(later).is_empty(),
            "reply bytes are dropped"
        );
        assert!(filter.deadline().is_none());
        assert_eq!(feed(&mut filter, chars("ok")), chars("ok"));

        let mut filter = BackgroundReplies::default();
        assert!(filter.push(alt_bracket()).is_empty());
        assert_eq!(filter.expire_at(later), vec![alt_bracket()]);
        assert!(filter.deadline().is_none());
    }
}

#[test]
fn the_reply_hold_timeout_is_part_of_ui_deadline_and_expire_releases_held_keys() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
    use squad_tui::app::App;
    let mut a = App::new(caps(&[("TERM", "xterm-256color")]));
    a.tips_enabled = false;
    assert_eq!(a.ui_deadline(), None, "nothing is held");
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char(']'), M::ALT)),
        a.now(),
    );
    let deadline = a
        .ui_deadline()
        .expect("a held key schedules its own wake-up");
    assert!(deadline > a.now(), "the hold has not run out yet");
    assert!(deadline <= a.now() + Duration::from_millis(300));
    std::thread::sleep(Duration::from_millis(300));
    a.expire(a.now());
    assert_eq!(a.ui_deadline(), None, "expire released the held key");
}

#[test]
fn silent_query_timeout_preserves_great_and_only_a_seen_partial_reply_loses_its_tail() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
    use squad_tui::terminal::BackgroundReplies;
    use std::time::Instant;
    let key = |c| Event::Key(KeyEvent::new(KeyCode::Char(c), M::NONE));
    let now = Instant::now();
    let later = now + Duration::from_secs(3);
    let mut silent = BackgroundReplies::default();
    silent.probed = true;
    assert!(silent.expire_at(later).is_empty());
    let typed: Vec<_> = "great".chars().map(key).collect();
    let actual: Vec<_> = typed
        .iter()
        .cloned()
        .flat_map(|event| silent.push_at(event, later))
        .collect();
    assert_eq!(actual, typed);
    let mut partial = BackgroundReplies::default();
    assert!(
        partial
            .push_at(Event::Key(KeyEvent::new(KeyCode::Char(']'), M::ALT)), now)
            .is_empty()
    );
    for c in "11;rgb:ff".chars() {
        assert!(partial.push_at(key(c), now).is_empty());
    }
    assert!(partial.expire_at(later).is_empty());
    for c in "ff/ffff/ffff".chars() {
        assert!(partial.push_at(key(c), later).is_empty());
    }
    assert!(
        partial
            .push_at(
                Event::Key(KeyEvent::new(KeyCode::Char('g'), M::CONTROL)),
                later
            )
            .is_empty()
    );
    let actual: Vec<_> = typed
        .iter()
        .cloned()
        .flat_map(|event| partial.push_at(event, later))
        .collect();
    assert_eq!(actual, typed);
}
