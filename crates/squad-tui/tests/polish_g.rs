use squad_tui::markdown::MarkdownRenderer;
#[test]
fn shared_markdown_layout_removes_syntax_wraps_wide_text_and_reuses_cache() {
    let source = "# Full result\n\n\n\n**Champion:** *alpha*\n\n### high / likely · One database can fail\n\n- 界界 durable jobs\n- `lease` fences writes\n\n[Evidence](https://example.invalid)\n\n```rust\nlet durable = true;\n```\n";
    for width in [20, 80, 82] {
        let mut renderer = MarkdownRenderer::new();
        renderer.update("fixture", source, true, width);
        let rows = renderer.visible_rows(0..renderer.row_count());
        for line in &rows.lines {
            let text = line.to_string();
            assert!(
                !text.trim_start().starts_with("# ") && !text.contains("**") && !text.contains('`'),
                "{text}"
            );
            assert!(line.width() <= width, "{text}");
        }
        assert!(
            rows.lines
                .iter()
                .any(|line| line.to_string().contains("Champion: alpha"))
        );
        assert!(
            rows.lines
                .windows(2)
                .all(|pair| !pair.iter().all(|line| line.to_string().trim().is_empty()))
        );
        let before = renderer.stats();
        renderer.update("fixture", source, true, width);
        assert_eq!(before, renderer.stats());
    }
}

#[test]
fn overlays_clear_complete_underlying_lines() {
    use ratatui::{buffer::Buffer, layout::Rect};
    for width in [80, 82] {
        let canvas = Rect::new(0, 0, width, 24);
        let mut buffer = Buffer::empty(canvas);
        for y in 0..24 {
            buffer.set_string(
                0,
                y,
                "x".repeat(usize::from(width)),
                ratatui::style::Style::default(),
            );
        }
        let modal = Rect::new(18, 4, 42, 12);
        squad_tui::ui::clear_overlay_rows(modal, canvas, &mut buffer);
        for y in 0..24 {
            for x in 0..width {
                assert_eq!(
                    buffer[(x, y)].symbol(),
                    if (4..16).contains(&y) { " " } else { "x" }
                );
            }
        }
    }
}

#[path = "support/nancy_view.rs"]
mod nancy_view;
#[test]
fn populated_theme_preview_leaves_complete_status_lines_visible() {
    use ratatui::{Terminal, backend::TestBackend};
    use squad_tui::{app::App, fx::TerminalCaps, ui};
    let mut app = App::new(
        TerminalCaps::resolve(
            |key| match key {
                "TERM" => Some("xterm-256color".into()),
                "COLORTERM" => Some("truecolor".into()),
                _ => None,
            },
            false,
            (80, 24).into(),
        )
        .unwrap(),
    );
    app.session =
        nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
    app.session.snapshot.context.roster =
        ["alpha", "beta"].map(|name| name.parse().unwrap()).into();
    app.session.snapshot.context.active_contest = app
        .session
        .contests
        .values()
        .next()
        .and_then(|view| view.state.clone());
    app.awaiting_ack = true;
    app.working = Some("alpha: this attempt 0:03 / 5 min · Wait · /stop cancels".into());
    app.open_themes();
    let picker = app.theme_picker.as_mut().unwrap();
    picker.menu.selected = picker
        .menu
        .options
        .iter()
        .position(|row| row.action == "everforest-dark")
        .unwrap()
        - 1;
    app.handle(
        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Down,
            crossterm::event::KeyModifiers::NONE,
        )),
        std::time::Duration::ZERO,
    );
    assert_eq!(app.theme.name(), "everforest-dark");

    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| ui::render(&mut app, f, std::time::Duration::ZERO))
        .unwrap();
    let b = terminal.backend().buffer();
    let rows = b
        .content
        .chunks(80)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>();
    let status = rows
        .iter()
        .position(|row| row.contains("/stop cancels"))
        .unwrap_or_else(|| panic!("whole cancellation hint remains visible: {rows:?}"));
    assert!(!rows[status].contains('│') && !rows[status].contains('┘'));
    if let Ok(dir) = std::env::var("POLISH_G_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        let cells = b.content.iter().map(|c|serde_json::json!({"text":c.symbol(),"fg":format!("{:?}",c.fg),"bg":format!("{:?}",c.bg),"modifier":format!("{:?}",c.modifier)})).collect::<Vec<_>>();
        std::fs::write(
            format!("{dir}/live-status-80.json"),
            serde_json::to_vec(&cells).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn help_and_palette_cover_whole_room_rows() {
    use ratatui::{Terminal, backend::TestBackend, layout::Rect};
    use squad_tui::{app::App, fx::TerminalCaps, ui};
    for width in [80, 82] {
        for help in [true, false] {
            let mut app =
                App::new(TerminalCaps::resolve(|_| None, false, (width, 24).into()).unwrap());
            app.session =
                nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
            let area = Rect::new(0, 0, width, 24);
            let rect = if help {
                app.help = Some(squad_tui::widgets::help::HelpState::new(
                    squad_tui::help::HelpContext::Commands,
                ));
                squad_tui::widgets::help::modal_rect(area).unwrap()
            } else {
                app.palette = Some(squad_tui::palette::Palette::from_app(&app));
                squad_tui::widgets::palette::modal_rect(area)
            };
            let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
            terminal
                .draw(|f| ui::render(&mut app, f, std::time::Duration::ZERO))
                .unwrap();
            let b = terminal.backend().buffer();
            for y in rect.y..rect.bottom() {
                for x in (0..rect.x).chain(rect.right()..width) {
                    assert_eq!(
                        b[(x, y)].symbol(),
                        " ",
                        "partial room line beside overlay: help={help}, x={x}, y={y}"
                    );
                }
            }
        }
    }
}

#[test]
fn html_wrappers_hide_tags_without_deleting_inner_text_or_code() {
    let source = "<!-- hidden\nmetadata -->\n# Report\n\n<details>\n<summary data-note=\"x > y\">Evidence label</summary>\n\nRetained body text.\n\n</details>\n\n```html\n<code-example>verbatim</code-example>\n<!-- code comment -->\n```";
    let lines = squad_tui::markdown::rendered_lines(source, 80);
    let shown = lines
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(shown.contains("Evidence label") && shown.contains("Retained body text."));
    assert!(!shown.contains("metadata") && !shown.contains("<!-- hidden"));
    assert!(!shown.contains("<details>") && !shown.contains("<summary>"));
    assert!(shown.contains("<code-example>verbatim</code-example>"));
    assert!(shown.contains("<!-- code comment -->"));
    let html = squad_tui::markdown::rendered_lines("<div>x < 5 and y > 2; a<b</div>", 80)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(html.contains("x < 5 and y > 2; a<b"), "{html}");
}
