//! Exercise visible hints against a fresh real App for each key (no provider calls).
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_tui::app::App;
use std::time::Duration;
fn screen(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
pub fn assert_visible_keys_work(make: impl Fn() -> App, hints: &[(String, KeyCode, KeyModifiers)]) {
    for (label, code, modifiers) in hints {
        let mut app = make();
        let before = screen(&mut app);
        assert!(
            before.contains(label),
            "hint {label:?} must actually be visible: {before}"
        );
        let prior = (
            app.input.text().to_owned(),
            app.focus_input,
            app.quit,
            app.now_what.menu.as_ref().map(|m| m.selected),
        );
        app.handle(Event::Key(KeyEvent::new(*code, *modifiers)), Duration::ZERO);
        let after = screen(&mut app);
        let changed = prior
            != (
                app.input.text().to_owned(),
                app.focus_input,
                app.quit,
                app.now_what.menu.as_ref().map(|m| m.selected),
            );
        assert!(
            before != after || changed || app.pending.is_some(),
            "{label} did nothing"
        );
        for rejection in [
            "Focus a member reply",
            "No quotable message",
            "Nothing selected",
            "Unknown command",
        ] {
            assert!(
                !app.notice
                    .as_deref()
                    .unwrap_or_default()
                    .contains(rejection),
                "{label}: {:?}",
                app.notice
            );
        }
    }
}
