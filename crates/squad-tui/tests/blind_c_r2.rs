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
            let expected = match &edit {
                PickerEdit::Rename { .. } => HelpContext::SessionRename,
                PickerEdit::Delete { .. } => HelpContext::SessionDelete,
                _ => HelpContext::Sessions,
            };
            app.session_picker = Some(SessionPicker {
                edit,
                ..Default::default()
            });
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            assert_eq!(app.help.as_ref().unwrap().display_context(), expected);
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

#[test]
fn advertised_details_survive_old_material_and_failure_choices() {
    for size in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        app.guided.screen = Some(squad_tui::guided::Screen::Start);
        let work = squad_protocol::WorkId::new();
        let event = squad_protocol::EventId::new();
        app.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"new 500 failure","retryable":true,"workId":work,"relatedEventId":event,"providerStatus":500})).unwrap());
        app.expire(std::time::Duration::ZERO);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert_eq!(
            app.help.as_ref().unwrap().display_context(),
            HelpContext::Error
        );
        app.help = None;
        app.transient = Some("Saved material\nolder unrelated result".into());
        app.session_picker = Some(SessionPicker {
            edit: PickerEdit::Rename {
                text: "session underneath".into(),
                cursor: 0,
            },
            ..Default::default()
        });
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let text = app.transient.as_ref().expect("advertised current event");
        assert!(
            text.contains("new 500 failure")
                && text.contains(&event.to_string())
                && text.contains(&work.to_string())
        );
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
            .unwrap();
        let visible = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            visible.contains("new 500 failure") && !visible.contains("session underneath"),
            "{visible}"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert_eq!(
            app.help.as_ref().unwrap().display_context(),
            HelpContext::StatusDetails
        );
        app.help = None;
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert!(app.transient.is_none());
        assert!(
            app.session.error_payload.is_some(),
            "details back returns to same failure"
        );
    }
}
