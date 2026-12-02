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
fn mono_focus_is_bold_and_reverse_is_reserved_for_selected_rows() {
    let mut app = app(&[("TERM", "xterm-256color"), ("NO_COLOR", "1")]);
    let focused = draw(&mut app);
    let y = divider_row(&focused);
    assert!(
        !focused[(2, y)].modifier.contains(Modifier::REVERSED),
        "focus labels use bold without a selection bar"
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
    assert!(unfocused[(2, y)].modifier.contains(Modifier::ITALIC));
    assert!(!unfocused[(2, y)].modifier.contains(Modifier::DIM));
}

#[test]
fn divider_rule_is_dim_not_bright_and_label_is_the_only_bold_run() {
    for vars in [
        vec![
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "dark"),
        ],
        LIGHT.to_vec(),
    ] {
        let mut app = app(&vars);
        let buffer = draw(&mut app);
        let y = divider_row(&buffer);
        let label_end = row_text(&buffer, y)
            .chars()
            .enumerate()
            .skip(1)
            .find(|(_, c)| *c == '─')
            .map(|(x, _)| x)
            .unwrap();
        let accent = buffer[(2, y)].fg;
        let rule = &buffer[(buffer.area.width - 1, y)];
        assert_ne!(
            rule.fg, accent,
            "{vars:?}: the rule must not share the bright accent"
        );
        assert!(!rule.modifier.contains(Modifier::BOLD));
        let bold_runs = (0..buffer.area.width)
            .filter(|x| buffer[(*x, y)].modifier.contains(Modifier::BOLD))
            .count();
        assert_eq!(
            bold_runs, label_end,
            "{vars:?}: bold must stop exactly at the label"
        );
    }
}

#[test]
fn no_bottom_row_has_more_than_one_bold_run() {
    for vars in [
        LIGHT.to_vec(),
        vec![("TERM", "xterm-256color"), ("NO_COLOR", "1")],
    ] {
        let mut app = app(&vars);
        let buffer = draw(&mut app);
        for y in buffer.area.height - 6..buffer.area.height {
            let mut runs = 0;
            let mut previous = false;
            for x in 0..buffer.area.width {
                let bold = buffer[(x, y)].modifier.contains(Modifier::BOLD)
                    && buffer[(x, y)].symbol() != " ";
                if bold && !previous {
                    runs += 1;
                }
                previous = bold || (previous && buffer[(x, y)].symbol() == " ");
            }
            assert!(
                runs <= 1,
                "row {y} has {runs} bold runs: {:?}",
                row_text(&buffer, y)
            );
        }
    }
}

/// A busy room: answers, a debate with a verdict and a pick, drawn at two sizes.
async fn demo_frames(vars: &[(&str, &str)], width: u16, height: u16) -> Vec<Buffer> {
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::new();
    room.start_demo().await.unwrap();
    let snapshot = room.state().await;
    let vars: BTreeMap<_, _> = vars.iter().copied().collect();
    let mut frames = Vec::new();
    for keep in [snapshot.events.len() / 2, snapshot.events.len()] {
        let caps = TerminalCaps::resolve(
            |key| vars.get(key).map(|v| (*v).to_owned()),
            true,
            (width, height).into(),
        )
        .unwrap();
        let mut app = App::new(caps);
        let mut state = snapshot.clone();
        state.events.truncate(keep);
        app.session.restore(state);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|f| ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        frames.push(terminal.backend().buffer().clone());
    }
    frames
}

#[tokio::test(start_paused = true)]
async fn a_busy_room_in_the_light_theme_stays_readable_in_every_colour_depth() {
    for tier in [
        vec![("COLORTERM", "truecolor")],
        vec![("TERM", "xterm-256color")],
    ] {
        let mut vars = tier.clone();
        vars.extend([("SQUAD_FX", "off"), ("SQUAD_THEME", "light")]);
        for (width, height) in [(80, 24), (140, 42)] {
            let mut coloured = 0;
            for buffer in demo_frames(&vars, width, height).await {
                for cell in &buffer.content {
                    let Some(rgb) = to_rgb(cell.fg) else { continue };
                    coloured += 1;
                    let ratio = contrast_ratio(rgb, LIGHT_BACKGROUND);
                    let needed = if cell.symbol().chars().any(char::is_alphanumeric) {
                        TEXT_CONTRAST
                    } else {
                        3.0
                    };
                    assert!(
                        ratio >= needed,
                        "{vars:?} {width}x{height}: {:?} on {:?} is {ratio:.2}:1",
                        cell.fg,
                        cell.symbol()
                    );
                }
            }
            assert!(coloured > 100, "{vars:?}: the demo room should be coloured");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_busy_room_in_mono_has_no_colour_and_still_names_every_member() {
    let frames = demo_frames(&[("SQUAD_FX", "off"), ("NO_COLOR", "1")], 140, 42).await;
    let last = frames.last().unwrap();
    for cell in &last.content {
        assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset));
    }
    let text: String = (0..last.area.height).map(|y| row_text(last, y)).collect();
    assert!(
        text.contains("grok") || text.contains("claude") || text.contains("deepseek"),
        "member identity is in the text, not only the hue"
    );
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

#[test]
fn mono_keeps_what_markdown_colour_meant() {
    let buffer = draw(&mut app_with_markdown(&[
        ("TERM", "xterm-256color"),
        ("NO_COLOR", "1"),
        ("SQUAD_FX", "off"),
    ]));
    let find = |needle: &str| {
        (0..buffer.area.height)
            .find_map(|y| row_text(&buffer, y).find(needle).map(|x| (x as u16, y)))
    };
    let (x, y) = find("cargo test").expect("inline code");
    assert!(
        buffer[(x, y)].modifier.contains(Modifier::BOLD),
        "inline code stays emphasised without yellow"
    );
    let (x, y) = find("the docs").expect("link");
    assert!(
        buffer[(x, y)].modifier.contains(Modifier::UNDERLINED),
        "links stay underlined without cyan"
    );
    for cell in &buffer.content {
        assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset));
    }
}
