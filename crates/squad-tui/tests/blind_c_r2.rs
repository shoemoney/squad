use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_tui::{app::App, fx::TerminalCaps, help::HelpContext};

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
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let text = app.transient.as_ref().expect("advertised current event");
        assert!(
            text.contains("The provider service could not process this request.")
                && !text.contains("new 500 failure")
                && text.contains(&event.to_string())
                && text.contains(&work.to_string())
        );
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
