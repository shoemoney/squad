use crossterm::event::Event;
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(120, 36)).unwrap(),
    );
    app.guided.enabled = true;
    app.viewport_size = ratatui::layout::Size::new(120, 36);
    app
}
const SIZES: [(u16, u16); 6] = [(80, 15), (60, 20), (40, 24), (200, 60), (80, 24), (120, 36)];
fn sessions(kind: usize) {
    use squad_tui::session_picker::{PickerEdit, SessionPicker};
    for size in SIZES {
        let mut a = app();
        a.guided.enabled = false;
        a.guided.screen = None;
        a.session_picker = Some(SessionPicker {
            edit: match kind {
                1 => PickerEdit::Rename {
                    text: "retained résumé".into(),
                    cursor: 6,
                    member: None,
                },
                2 => PickerEdit::Delete {
                    choice: 0,
                    files: "saved docs".into(),
                },
                _ => PickerEdit::Browse,
            },
            ..Default::default()
        });
        a.dirty = false;
        a.handle(Event::Resize(size.0, size.1), Duration::ZERO);
        assert!(a.dirty, "{kind}, {size:?}");
        assert_eq!(a.viewport_size, ratatui::layout::Size::new(size.0, size.1));
        if let PickerEdit::Rename { text, cursor, .. } = &a.session_picker.as_ref().unwrap().edit {
            assert_eq!(text, "retained résumé");
            assert_eq!(*cursor, 6);
        }
    }
}
#[test]
fn rename_resize_keeps_bytes_and_cursor_and_requests_redraw() {
    sessions(1);
}
