use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::HelpContext,
    session_picker::{PickerEdit, SessionPicker},
};
#[test]
fn topmost_session_and_search_help_wins() {
    for size in [(80, 24), (120, 36)] {
        for edit in [
            PickerEdit::Browse,
            PickerEdit::Rename {
                text: String::new(),
                cursor: 0,
            },
            PickerEdit::Delete {
                choice: 0,
                files: String::new(),
            },
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = Some(squad_tui::guided::Screen::Start);
            app.session_picker = Some(SessionPicker {
                edit,
                ..Default::default()
            });
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            assert_eq!(
                app.help.as_ref().unwrap().display_context(),
                HelpContext::Sessions
            );
        }
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        app.guided.screen = Some(squad_tui::guided::Screen::Start);
        app.search_open = true;
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert_eq!(
            app.help.as_ref().unwrap().display_context(),
            HelpContext::Search
        );
    }
}

#[test]
fn advertised_error_details_keep_the_error_identity() {
    for size in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        let work = squad_protocol::WorkId::new();
        app.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"current failure","retryable":true,"workId":work,"providerStatus":401})).unwrap());
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let details = app.transient.as_deref().unwrap_or("");
        assert!(
            details.contains("current failure") && details.contains(&work.to_string()),
            "{details}"
        );
    }
}
