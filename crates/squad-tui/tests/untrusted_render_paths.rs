#[path = "support/nancy_view.rs"]
mod nancy_view;
use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Widget},
};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{ColorTier, TerminalCaps},
    widgets::{
        menu::{Menu, OptionRow},
        negative_nancy,
    },
};
use std::time::Duration;
const ATTACK: &str = "visible\x1b[2J\x1b]52;c;CLIPBOARD\x07\x1b]8;;https://evil.example\x1b\\link\x1b]8;;\x1b\\\x07\u{009b}2J\u{009d}52;c;C1CLIP\u{009c}\u{0085}\u{202e}bidi\u{2066}isolate\u{2069}\0end";
fn safe(text: &str) {
    assert!(!text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\t') || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')), "unsafe: {text:?}");
}
fn safe_buffer(buffer: &Buffer) {
    for cell in &buffer.content {
        safe(cell.symbol());
    }
}
fn draw_lines(lines: Vec<Line<'static>>) {
    let mut b = Buffer::empty(Rect::new(0, 0, 80, 24));
    Paragraph::new(lines).render(b.area, &mut b);
    safe_buffer(&b);
}
#[test]
fn every_untrusted_terminal_and_markdown_boundary_removes_controls() {
    let mut session = nancy_view::session(NegativeNancyStatus::Complete);
    let view = session.contests.values_mut().next().unwrap();
    view.negative_nancy.state.as_mut().unwrap().terminal_reason = Some(ATTACK.parse().unwrap());
    for artifact in view
        .artifacts
        .values_mut()
        .chain(view.negative_nancy.artifacts.values_mut())
    {
        let body = artifact.body.as_mut().unwrap();
        body["summary"] = ATTACK.into();
        body["finished"]["revisedPlan"] = ATTACK.into();
        body["finished"]["savedResultPath"] = ATTACK.into();
        body["revision"]["plan"] = ATTACK.into();
        body["revision"]["dispositions"][0]["why"] = ATTACK.into();
        body["reasons"][0]["title"] = ATTACK.into();
        body["reasons"][0]["occurrences"][0]["evidence"] = ATTACK.into();
    }
    let nancy = &mut view.negative_nancy;
    for expanded in [false, true] {
        nancy.details_expanded = expanded;
        assert!(
            !negative_nancy::terminal_report(nancy).is_empty(),
            "fixture must decode"
        );
        draw_lines(negative_nancy::terminal_report(nancy));
        draw_lines(negative_nancy::styled_lines(nancy));
        for line in negative_nancy::render(nancy) {
            safe(&line);
        }
        for line in negative_nancy::lines(nancy.state.as_ref().unwrap()) {
            safe(&line);
        }
    }
    let mut renderer = squad_tui::markdown::MarkdownRenderer::new();
    renderer.update("attack", ATTACK, true, 80);
    draw_lines(renderer.visible_rows(0..renderer.row_count()).lines);
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session = session;
    app.notice = Some(ATTACK.into());
    app.session_id = Some(ATTACK.into());
    app.session.snapshot.context.roster = vec!["alpha".parse().unwrap(), "beta".parse().unwrap()];
    app.session.snapshot.models = vec![Model {
        nick: Actor::Member("alpha".parse().unwrap()),
        requested_slug: ATTACK.parse().unwrap(),
        resolved_slug: ATTACK.parse().unwrap(),
        roster_order: Some(0),
        context_length: 1000000,
        pricing: serde_json::json!({"prompt":"0", "completion":"0"}),
        resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    }];
    let menu = Menu::new(
        vec![ATTACK.into()],
        vec![OptionRow {
            key: 'q',
            label: ATTACK.into(),
            compact_label: Some(ATTACK.into()),
            description: ATTACK.into(),
            price: Some(ATTACK.into()),
            action: (),
        }],
        0,
    );
    for expert in [false, true] {
        let mut b = Buffer::empty(Rect::new(0, 0, 80, 24));
        menu.render(
            b.area,
            &mut b,
            &squad_tui::theme::Theme::new(ColorTier::NoColor),
            expert,
        );
        safe_buffer(&b);
    }
    let mut term = ratatui::Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    safe_buffer(term.backend().buffer());
    app.now_what.result = Some(serde_json::from_value(serde_json::json!({
        "id": ContestId::new(), "kind": ContestKind::Forge, "question": ATTACK, "rematch_prompt": ATTACK,
        "members": ["alpha", "beta"], "status": "Complete", "can_save": true,
        "saved": {"path": ATTACK, "markdown": ATTACK, "acknowledgement": ATTACK},
    })).unwrap());
    app.rebuild_now_what();
    app.now_what.reading = true;
    term.draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    safe_buffer(term.backend().buffer());
    let model_output = "Saved\x1b]52;c;fixture\x07\x1b[31m red\x1b done.";
    let expected = r"Saved\u{1b}]52;c;fixture\u{7}\u{1b}[31m red\u{1b} done.";
    let dir = tempfile::tempdir().unwrap();
    let path = squad_tui::save::write_numbered(dir.path(), "model-result", model_output).unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), expected);
    let path = dir.path().join("explicit.md");
    squad_tui::save::write_explicit(&path, model_output).unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), expected);
    let mut export = vec![];
    squad_tui::actions::save_export(&mut export, model_output).unwrap();
    assert_eq!(std::str::from_utf8(&export).unwrap(), expected);
    assert!(squad_tui::markdown::sanitize(ATTACK).contains("visible"));
    assert!(!squad_tui::markdown::sanitize(ATTACK).contains("CLIPBOARD"));
}
