#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::{Buffer, CellWidth},
    layout::Rect,
};
use squad_protocol::{Actor, ContestId, ContestKind, MessageId};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    guided::{Door, Screen},
    ui,
};
use std::time::Duration;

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
        "@alpha hello",
        "─ Input · To fake",
        "لا لا لا",
        "שלום العربية\u{202e}abc\u{2066}def\u{2069}",
        "a\u{200b}\u{200d}\u{feff}z",
        "a\tb\r\nc",
        "x\x1b[2J\x1b]0;TITLE\x07\0\u{009b}2Jy",
        "\r> Squad [Enter] Send\x08\x1b[H? help",
        // Minimized hosted macOS failure: a wide grapheme at the detail edge.
        "Ⱥ{&uD\u{a4d18}&$Ⱥ{�\u{4c21c}\u{ca250}Ⱥ$~**\u{66f4b}辪\\U{[\\¥:🕴 %\u{6d3bb}\t\u{95}*k\u{a2398}\u{feff}\u{398e7}",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(["x".repeat(65_536)])
    .collect()
}
fn app() -> App {
    let mut a = App::new(
        TerminalCaps::resolve(
            |k| (k == "SQUAD_FX").then(|| "off".into()),
            false,
            (120, 36).into(),
        )
        .unwrap(),
    );
    a.session = nancy_view::session(squad_protocol::NegativeNancyStatus::Complete);
    a.session.snapshot.context.roster = ["alpha", "beta"].map(|n| n.parse().unwrap()).to_vec();
    a
}
fn assert_buffer(b: &Buffer, context: &str) {
    for y in 0..b.area.height {
        for x in 0..b.area.width {
            let cell = &b[(x, y)];
            let symbol = cell.symbol();
            let unsafe_symbol = symbol.chars().any(|c| c.is_control() || matches!(c,
                '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'));
            let columns = if unsafe_symbol {
                0
            } else {
                usize::from(cell.cell_width())
            };
            let overflow = columns > usize::from(b.area.width - x);
            if (unsafe_symbol || overflow)
                && let Ok(path) = std::env::var("TEXT_SAFETY_FAILURE_CAPTURE")
            {
                let rows = b
                    .content
                    .chunks(usize::from(b.area.width).max(1))
                    .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
                    .collect::<Vec<_>>();
                std::fs::write(
                    path,
                    serde_json::to_vec_pretty(&serde_json::json!({
                        "context":context,"width":b.area.width,"height":b.area.height,
                        "cell":{"x":x,"y":y,"symbol":symbol,"columns":columns},"rows":rows
                    }))
                    .unwrap(),
                )
                .unwrap();
            }
            assert!(!unsafe_symbol, "unsafe {context} ({x},{y}): {symbol:?}");
            assert!(!overflow, "overflow {context} ({x},{y}): {symbol:?}");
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
            exercise_room_surfaces(input.clone(), w, h);
        }
    }
}
fn exercise_room_surfaces(input: String, w: u16, h: u16) {
    let mut a = app();
    a.notice = Some(input.clone());
    a.session_id = Some(input.clone());
    let inserted = a
        .input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            input.clone(),
        ));
    if input.len() > 32768 {
        assert!(inserted.is_err(), "oversized drafts must be rejected");
    } else {
        inserted.unwrap();
    }
    if let Ok(slug) = input.parse() {
        a.session.snapshot.models = vec![squad_protocol::Model {
            nick: Actor::Member("alpha".parse().unwrap()),
            requested_slug: slug,
            resolved_slug: input.parse().unwrap(),
            roster_order: Some(0),
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0","completion":"0"}),
            resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
        }];
    }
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
    let mut clean = app();
    let chrome = frame(&mut clean, w, h, "clean chrome");
    let rendered = frame(&mut a, w, h, "room/status/footer/roster");
    if w >= 80 && h >= 24 {
        let divider = (0..h)
            .rev()
            .find(|&y| {
                (0..w)
                    .map(|x| rendered[(x, y)].symbol())
                    .collect::<String>()
                    .starts_with("─ Input ·")
            })
            .expect("composer chrome remains visible");
        // Recipient captions and line counters are generated from user input.
        // Preserve the fixed title, then compare the whole row to the same
        // composer input without hostile transcript/catalog/notice content.
        for x in 0..7 {
            assert_eq!(
                rendered[(x, divider)],
                chrome[(x, h - 3)],
                "fixed composer title overwritten"
            );
        }
        if input.len() <= 32768 {
            clean
                .input
                .apply(squad_tui::widgets::input::EditorAction::Insert(
                    input.clone(),
                ))
                .unwrap();
        }
        let trusted = frame(&mut clean, w, h, "trusted composer caption");
        // Draft presence legitimately changes the quit hint. Compare the entire
        // footer against the same trusted draft, retaining every chrome cell check.
        let y = h - 1;
        for x in 0..w {
            assert_eq!(
                rendered[(x, y)],
                trusted[(x, y)],
                "content overwrote footer at {x},{y}"
            );
        }
        let trusted_y = (0..h)
            .rev()
            .find(|&y| {
                (0..w)
                    .map(|x| trusted[(x, y)].symbol())
                    .collect::<String>()
                    .starts_with("─ Input ·")
            })
            .expect("trusted composer title");
        for x in 0..w {
            assert_eq!(
                rendered[(x, divider)],
                trusted[(x, trusted_y)],
                "content overwrote composer caption at {x},{divider}"
            );
        }
    }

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
    let mut help = squad_tui::widgets::help::HelpState::new(squad_tui::help::HelpContext::Composer);
    help.filter = input.clone();
    help.filtering = true;
    help.notice = Some(input.clone());
    a.help = Some(help);
    frame(&mut a, w, h, "help");
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(16))]
    #[test]
    fn arbitrary_content_on_major_room_surfaces(input in ".{0,128}", size in 0usize..SIZES.len()) {
        let (w,h) = SIZES[size];
        exercise_setup_surfaces(input.clone(),w,h);
        exercise_room_surfaces(input,w,h);
    }
}

fn replace_strings(value: &mut serde_json::Value, input: &str) {
    match value {
        serde_json::Value::String(_) => {}
        serde_json::Value::Array(a) => a.iter_mut().for_each(|v| replace_strings(v, input)),
        serde_json::Value::Object(o) => o.iter_mut().for_each(|(key, v)| {
            if [
                "summary",
                "revisedPlan",
                "savedResultPath",
                "plan",
                "why",
                "title",
                "evidence",
            ]
            .contains(&key.as_str())
            {
                *v = input.into();
            } else {
                replace_strings(v, input);
            }
        }),
        _ => {}
    }
}

#[test]
fn hostile_setup_and_generic_menu_slots() {
    for input in inputs() {
        for &(w, h) in SIZES {
            exercise_setup_surfaces(input.clone(), w, h);
        }
    }
}
fn exercise_setup_surfaces(input: String, w: u16, h: u16) {
    use squad_tui::{
        widgets::menu::{Menu, OptionRow},
        wizard,
    };
    let theme = app().theme;
    let report = squad_core::ping::PingReport {
        models: vec![squad_core::ping::PingResult {
            readiness: None,
            nick: input.clone(),
            model: input.clone(),
            free: true,
            price_known: true,
            ok: false,
            detail: input.clone(),
            response: Some(input.clone()),
            latency_ms: 0,
            cached_age_seconds: None,
        }],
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
    for screen in 0..6 {
        let mut b = Buffer::empty(Rect::new(0, 0, w, h));
        match screen {
            0 => {
                wizard::render_key_themed(&theme, b.area, &mut b, 12, &input, wizard::Tone::Problem)
            }
            1 => wizard::render_scan_consent(&theme, b.area, &mut b, &input),
            2 => picker.render_themed(&theme, b.area, &mut b),
            3 => squad_tui::startup::render_ping_failure_themed(&theme, &report, b.area, &mut b),
            _ => menu.render(b.area, &mut b, &theme, screen == 5),
        }
        assert_buffer(
            &b,
            &format!(
                "setup/menu {screen} {w}x{h} input={:?}",
                input.chars().take(256).collect::<String>()
            ),
        );
    }
}

#[test]
fn streaming_contest_recovers_after_fifty_deterministic_random_resizes() {
    use crossterm::event::Event;
    let mut a = app();
    a.session = nancy_view::session(squad_protocol::NegativeNancyStatus::Attacking);
    a.session.snapshot.context.roster = ["alpha", "beta"].map(|n| n.parse().unwrap()).to_vec();
    let id = MessageId::new();
    let mut source = String::new();
    let mut seed = 0x5afe_u64;
    let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
    for fixed in SIZES
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::repeat_n(None, 50 - SIZES.len()))
    {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let (w, h) = fixed.unwrap_or(((seed % 200 + 1) as u16, ((seed >> 32) % 60 + 1) as u16));
        source.push_str("Evidence 世界 👩🏽‍💻 e\u{301}\n");
        a.session.transcript.complete(
            id,
            Actor::Member("alpha".parse().unwrap()),
            1,
            source.clone(),
        );
        a.session.transcript.cards.get_mut(&id).unwrap().complete = false;
        a.session.transcript.cards.get_mut(&id).unwrap().terminal = None;
        assert_eq!(
            a.session.transcript.state_of(id),
            Some(squad_tui::transcript::CardState::Streaming)
        );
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
    let differences: Vec<_> = actual
        .content
        .iter()
        .zip(&expected.content)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| (i % 120, i / 120, a, b))
        .take(16)
        .collect();
    assert!(
        differences.is_empty(),
        "resize must restore fresh layout: {differences:?}"
    );
}
