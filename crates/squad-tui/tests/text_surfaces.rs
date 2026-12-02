#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_protocol::{Actor, ContestId, ContestKind, MessageId};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    guided::{Door, Screen},
    ui,
};
use std::time::Duration;
use unicode_width::UnicodeWidthStr;

const SIZES: &[(u16, u16)] = &[
    (80, 24),
    (81, 25),
    (100, 30),
    (120, 36),
    (200, 60),
    (79, 23),
    (40, 10),
    (1, 1),
];
fn inputs() -> Vec<String> {
    [
        "",
        "世界한글カナ",
        "👩🏽‍💻👨‍👩‍👧‍👦🇺🇳",
        "e\u{301}a\u{308}",
        "שלום العربية\u{202e}abc\u{2066}def\u{2069}",
        "a\u{200b}\u{200d}\u{feff}z",
        "a\tb\r\nc",
        "x\x1b[2J\x1b]0;TITLE\x07\0\u{009b}2Jy",
        "\r> Squad [Enter] Send\x08\x1b[H? help",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(["x".repeat(65_536)])
    .collect()
}
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    a.session = nancy_view::session(squad_protocol::NegativeNancyStatus::Complete);
    a.session.snapshot.context.roster = ["alpha", "beta"].map(|n| n.parse().unwrap()).to_vec();
    a
}
fn assert_buffer(b: &Buffer, context: &str) {
    for y in 0..b.area.height {
        for x in 0..b.area.width {
            let s = b[(x, y)].symbol();
            assert!(!s.chars().any(|c| c.is_control() || matches!(c,
                '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')),
                "unsafe {context} ({x},{y}): {s:?}");
            assert!(
                s.width() <= usize::from(b.area.width - x),
                "overflow {context} ({x},{y}): {s:?}"
            );
        }
    }
}
fn frame(a: &mut App, w: u16, h: u16, context: &str) -> Buffer {
    let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
    t.draw(|f| ui::render(a, f, Duration::ZERO)).unwrap();
    let b = t.backend().buffer().clone();
    assert_buffer(&b, context);
    b
}
fn result(a: &mut App, input: &str, failed: bool) {
    a.now_what.result = Some(
        serde_json::from_value(serde_json::json!({
            "id": ContestId::new(), "kind": ContestKind::Forge, "question": input,
            "rematch_prompt": input, "plan": input, "members": ["alpha","beta"],
            "status": if failed {"Failed"} else {"Complete"}, "error": input, "can_save": true,
            "saved": {"path": input, "markdown": input, "acknowledgement": input}
        }))
        .unwrap(),
    );
    a.rebuild_now_what();
}

#[test]
fn hostile_content_on_room_roster_menus_reader_palette_help_and_theme_picker() {
    for input in inputs() {
        for &(w, h) in SIZES {
            let mut a = app();
            a.notice = Some(input.clone());
            a.session_id = Some(input.clone());
            let id = MessageId::new();
            a.session.transcript.complete(
                id,
                Actor::Member("alpha".parse().unwrap()),
                1,
                input.clone(),
            );
            // Arbitrary artifact strings reach the structured contest presenters too.
            for view in a.session.contests.values_mut() {
                for artifact in view
                    .artifacts
                    .values_mut()
                    .chain(view.negative_nancy.artifacts.values_mut())
                {
                    if let Some(body) = &mut artifact.body {
                        replace_strings(body, &input);
                    }
                }
            }
            frame(&mut a, w, h, "room/status/footer/roster");
            a.open_start_menu();
            for screen in [
                Screen::Start,
                Screen::Modes(Door::Build),
                Screen::Modes(Door::Break),
                Screen::Input(Door::Build, "$forge".into()),
                Screen::Participants(Door::Build, "$forge".into(), input.clone()),
            ] {
                a.guided.screen = Some(screen);
                frame(&mut a, w, h, "guided");
            }
            a.guided.screen = None;
            for failed in [false, true] {
                result(&mut a, &input, failed);
                frame(&mut a, w, h, "result/failure");
                a.now_what.reading = true;
                frame(&mut a, w, h, "reader");
                a.now_what.reading = false;
            }
            a.palette = Some(squad_tui::palette::Palette::from_app(&a));
            a.palette.as_mut().unwrap().query = input.clone();
            frame(&mut a, w, h, "palette");
            a.palette = None;
            a.open_themes();
            if let Some(picker) = &mut a.theme_picker {
                picker.notice = Some(input.clone());
                for option in &mut picker.menu.options {
                    option.label = input.clone();
                    option.description = input.clone();
                }
            }
            frame(&mut a, w, h, "theme picker");
            a.theme_picker = None;
            let mut help =
                squad_tui::widgets::help::HelpState::new(squad_tui::help::HelpContext::Composer);
            help.filter = input.clone();
            help.filtering = true;
            help.notice = Some(input.clone());
            a.help = Some(help);
            frame(&mut a, w, h, "help");
        }
    }
}
fn replace_strings(value: &mut serde_json::Value, input: &str) {
    match value {
        serde_json::Value::String(s) => *s = input.into(),
        serde_json::Value::Array(a) => a.iter_mut().for_each(|v| replace_strings(v, input)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|v| replace_strings(v, input)),
        _ => {}
    }
}

#[test]
fn hostile_setup_and_generic_menu_slots() {
    use squad_tui::{
        widgets::menu::{Menu, OptionRow},
        wizard,
    };
    let theme = app().theme;
    for input in inputs() {
        let report = squad_core::ping::PingReport {
            models: vec![],
            notice: Some(input.clone()),
        };
        let mut picker = wizard::Picker::new(
            vec![squad_protocol::roster::PickerCandidate {
                id: input.clone(),
                nick: input.clone(),
                free: true,
                note: Some(input.clone()),
                order: 0,
                hidden: false,
            }],
            report.clone(),
            true,
        );
        picker.message = input.clone();
        let menu = Menu::new(
            vec![input.clone()],
            vec![OptionRow {
                key: 'q',
                label: input.clone(),
                compact_label: Some(input.clone()),
                description: input.clone(),
                price: Some(input.clone()),
                action: (),
            }],
            0,
        );
        for &(w, h) in SIZES {
            for screen in 0..6 {
                let mut b = Buffer::empty(Rect::new(0, 0, w, h));
                match screen {
                    0 => wizard::render_key_themed(
                        &theme,
                        b.area,
                        &mut b,
                        12,
                        &input,
                        wizard::Tone::Problem,
                    ),
                    1 => wizard::render_scan_consent(&theme, b.area, &mut b, &input),
                    2 => picker.render_themed(&theme, b.area, &mut b),
                    3 => squad_tui::startup::render_ping_failure_themed(
                        &theme, &report, b.area, &mut b,
                    ),
                    _ => menu.render(b.area, &mut b, &theme, screen == 5),
                }
                assert_buffer(&b, &format!("setup/menu {screen} {w}x{h}"));
            }
        }
    }
}

#[test]
fn streaming_contest_recovers_after_fifty_deterministic_random_resizes() {
    use crossterm::event::Event;
    let mut a = app();
    let id = MessageId::new();
    let mut source = String::new();
    let mut seed = 0x5afe_u64;
    let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
    for index in 0..50 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let (w, h) = if index < SIZES.len() {
            SIZES[index]
        } else {
            ((seed % 200 + 1) as u16, ((seed >> 32) % 60 + 1) as u16)
        };
        source.push_str("Evidence 世界 👩🏽‍💻 e\u{301}\n");
        a.session.transcript.complete(
            id,
            Actor::Member("alpha".parse().unwrap()),
            1,
            source.clone(),
        );
        a.session.transcript.cards.get_mut(&id).unwrap().complete = false;
        terminal.backend_mut().resize(w, h);
        terminal.resize(Rect::new(0, 0, w, h)).unwrap();
        a.handle(Event::Resize(w, h), Duration::ZERO);
        terminal
            .draw(|f| ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        assert_buffer(terminal.backend().buffer(), "resize");
    }
    a.handle(Event::Resize(120, 36), Duration::ZERO);
    let actual = frame(&mut a, 120, 36, "restored");
    let mut fresh = app();
    fresh.session = std::mem::take(&mut a.session);
    let expected = frame(&mut fresh, 120, 36, "fresh");
    assert_eq!(
        actual, expected,
        "resize must restore the same layout as a fresh room"
    );
}
