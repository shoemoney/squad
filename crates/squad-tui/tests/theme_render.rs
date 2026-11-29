//! The real shell, drawn in every theme and colour depth.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color, style::Modifier};
use squad_protocol::{Nick, parser::ParseContext};
use squad_tui::{
    app::App,
    fx::{
        TerminalCaps,
        palette::{LIGHT_BACKGROUND, TEXT_CONTRAST, contrast_ratio, to_rgb},
    },
    ui,
};
use std::{collections::BTreeMap, time::Duration};

fn app(vars: &[(&str, &str)]) -> App {
    let vars: BTreeMap<_, _> = vars.iter().copied().collect();
    let caps = TerminalCaps::resolve(
        |key| vars.get(key).map(|v| (*v).to_owned()),
        false,
        (100, 30).into(),
    )
    .unwrap();
    let mut app = App::new(caps);
    app.session.snapshot.context = ParseContext {
        roster: ["claude", "fable", "openai", "gemini", "grok", "muse"]
            .map(|s| Nick::new(s).unwrap())
            .to_vec(),
        ..Default::default()
    };
    app
}
fn draw(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|f| ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal.backend().buffer().clone()
}
fn row_text(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}
fn divider_row(buffer: &Buffer) -> u16 {
    (0..buffer.area.height)
        .find(|y| row_text(buffer, *y).contains("Input · To"))
        .expect("input divider")
}
const LIGHT: &[(&str, &str)] = &[
    ("TERM", "xterm-256color"),
    ("COLORTERM", "truecolor"),
    ("SQUAD_THEME", "light"),
];

#[test]
fn light_theme_frame_has_no_foreground_below_text_contrast_on_white() {
    for vars in [
        LIGHT.to_vec(),
        vec![("TERM", "xterm-256color"), ("SQUAD_THEME", "light")],
    ] {
        let mut app = app(&vars);
        let buffer = draw(&mut app);
        let mut coloured = 0;
        for cell in &buffer.content {
            if let Some(rgb) = to_rgb(cell.fg) {
                coloured += 1;
                let ratio = contrast_ratio(rgb, LIGHT_BACKGROUND);
                assert!(
                    ratio >= 3.0,
                    "{:?} on {:?}: {ratio:.2}:1 ({vars:?})",
                    cell.fg,
                    cell.symbol()
                );
                if cell.symbol().chars().any(char::is_alphanumeric) {
                    assert!(
                        ratio >= TEXT_CONTRAST,
                        "{:?} {:?}: {ratio:.2}:1",
                        cell.fg,
                        cell.symbol()
                    );
                }
            }
        }
        assert!(coloured > 20, "the frame should actually use colour");
    }
}

#[test]
fn dark_theme_keeps_the_gold_accent() {
    let mut app = app(&[
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("SQUAD_THEME", "dark"),
    ]);
    let buffer = draw(&mut app);
    let y = divider_row(&buffer);
    assert_eq!(buffer[(2, y)].fg, Color::Rgb(255, 210, 63));
}

#[test]
fn mono_frame_carries_no_colour_at_all() {
    for vars in [
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("NO_COLOR", "1"),
        ],
        vec![("TERM", "xterm-256color"), ("SQUAD_THEME", "mono")],
    ] {
        let mut app = app(&vars);
        let buffer = draw(&mut app);
        for cell in &buffer.content {
            assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset), "{vars:?}");
        }
    }
}

#[test]
fn rgb_is_never_emitted_below_truecolor() {
    for vars in [
        vec![("TERM", "xterm-256color")],
        vec![("TERM", "xterm-256color"), ("SQUAD_THEME", "light")],
        vec![("TERM", "xterm-16color")],
        vec![("TERM", "xterm-16color"), ("SQUAD_THEME", "light")],
    ] {
        let mut app = app(&vars);
        let buffer = draw(&mut app);
        let sixteen = vars.iter().any(|(_, v)| *v == "xterm-16color");
        for cell in &buffer.content {
            for color in [cell.fg, cell.bg] {
                assert!(!matches!(color, Color::Rgb(..)), "{vars:?}: {color:?}");
                assert!(
                    !(sixteen && matches!(color, Color::Indexed(_))),
                    "{vars:?}: {color:?}"
                );
            }
        }
    }
}

#[test]
fn mono_focus_is_reversed_and_dim_rule_never_is() {
    let mut app = app(&[("TERM", "xterm-256color"), ("NO_COLOR", "1")]);
    let focused = draw(&mut app);
    let y = divider_row(&focused);
    assert!(
        focused[(2, y)].modifier.contains(Modifier::REVERSED),
        "label reversed when focused"
    );
    assert!(focused[(2, y)].modifier.contains(Modifier::BOLD));
    let width = focused.area.width - 1;
    assert!(
        !focused[(width, y)].modifier.contains(Modifier::REVERSED),
        "rule stays plain"
    );
    assert!(
        focused[(width, y)].modifier.contains(Modifier::DIM),
        "rule is dim"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let unfocused = draw(&mut app);
    assert!(!unfocused[(2, y)].modifier.contains(Modifier::REVERSED));
    assert!(unfocused[(2, y)].modifier.contains(Modifier::DIM));
}
