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
                !text.trim_start().starts_with("# ") && !text.contains("**"),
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
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session =
        nancy_view::session(squad_protocol::negative_nancy::NegativeNancyStatus::Complete);
    app.awaiting_ack = true;
    app.working = Some("alpha: this attempt 0:03 / 5 min · Wait · /stop cancels".into());
    app.open_themes();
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
        let cells = b.content.iter().map(|c|serde_json::json!({"text":c.symbol(),"fg":format!("{:?}",c.fg),"bg":format!("{:?}",c.bg)})).collect::<Vec<_>>();
        std::fs::write(
            format!("{dir}/live-status-80.json"),
            serde_json::to_vec(&cells).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn report_markdown_keeps_semantic_colours_on_wrapped_rows_and_table_cells() {
    use ratatui::{
        style::{Color, Style},
        text::Line,
    };
    use squad_tui::markdown::rendered_report_lines;
    let quiet = Style::default().fg(Color::DarkGray);
    let source = [
        Line::from("### Differential"),
        Line::from(""),
        Line::from("| Status | Cause |"),
        Line::from("| --- | --- |"),
        Line::styled("| eliminated | **ELIMINATED_CAUSE** with `proof` |", quiet),
        Line::from("| live | LIVE_CAUSE |"),
        Line::from(""),
        Line::styled(
            "eliminated **SECOND_CAUSE** with a long explanation that wraps onto another row",
            quiet,
        ),
        Line::from("LIVE_AGAIN"),
    ];
    for width in [24, 80] {
        let lines = rendered_report_lines(&source, width);
        let text = lines
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!text.contains("###") && !text.contains("**") && !text.contains('`'));
        for marker in ["ELIMINATED_CAUSE", "proof", "SECOND_CAUSE", "explanation"] {
            let spans = lines
                .iter()
                .flat_map(|line| &line.spans)
                .filter(|span| span.content.contains(marker))
                .collect::<Vec<_>>();
            assert!(!spans.is_empty(), "{width}/{marker}: {text}");
            assert!(
                spans
                    .iter()
                    .all(|span| span.style.fg == Some(Color::DarkGray)),
                "{width}/{marker}: {spans:?}"
            );
        }
        for marker in ["LIVE_CAUSE", "LIVE_AGAIN"] {
            let spans = lines
                .iter()
                .flat_map(|line| &line.spans)
                .filter(|span| span.content.contains(marker))
                .collect::<Vec<_>>();
            assert!(!spans.is_empty(), "{width}/{marker}: {text}");
            assert!(
                spans
                    .iter()
                    .all(|span| span.style.fg != Some(Color::DarkGray)),
                "{width}/{marker}: {spans:?}"
            );
        }
    }
}
