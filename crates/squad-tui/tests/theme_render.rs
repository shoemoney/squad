//! The real shell, drawn in every theme and colour depth.
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color};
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
        roster: [
            "claude",
            "fable",
            "openai",
            "gemini",
            "grok",
            "muse",
            "perplexity",
        ]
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

fn app_with_markdown(vars: &[(&str, &str)]) -> App {
    let mut app = app(vars);
    app.session.transcript.complete(
        squad_protocol::MessageId::new(),
        squad_protocol::Actor::Member(Nick::new("claude").unwrap()),
        0,
        "Run `cargo test` then read [the docs](https://example.com).\n\n> quoted words\n\n```rust\nfn main() { let answer = 42; println!(\"{answer}\"); }\n```\n\n~~old~~ **new**".into(),
    );
    app
}

#[test]
fn markdown_and_syntax_colours_are_pulled_onto_the_theme() {
    let light = [
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("SQUAD_THEME", "light"),
        ("SQUAD_FX", "off"),
    ];
    let buffer = draw(&mut app_with_markdown(&light));
    let mut seen = 0;
    for cell in &buffer.content {
        let Some(rgb) = to_rgb(cell.fg) else { continue };
        if cell.symbol().chars().any(char::is_alphanumeric) {
            seen += 1;
            let ratio = contrast_ratio(rgb, LIGHT_BACKGROUND);
            assert!(
                ratio >= TEXT_CONTRAST,
                "{:?} on {:?}: {ratio:.2}:1",
                cell.fg,
                cell.symbol()
            );
        }
    }
    assert!(seen > 40);
    for tier in ["xterm-256color", "xterm-16color"] {
        for theme in ["dark", "light"] {
            let buffer = draw(&mut app_with_markdown(&[
                ("TERM", tier),
                ("SQUAD_THEME", theme),
                ("SQUAD_FX", "off"),
            ]));
            for cell in &buffer.content {
                assert!(
                    !matches!(cell.fg, Color::Rgb(..)) && !matches!(cell.bg, Color::Rgb(..)),
                    "{tier}/{theme}: syntax colour reached a terminal that cannot show it"
                );
            }
        }
    }
}
