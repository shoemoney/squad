use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_tui::{app::App, fx::TerminalCaps, help::HelpContext, widgets::help::HelpState};
#[test]
fn active_panels_and_reader_own_help_above_guided_menus() {
    for topic in [
        HelpContext::Debug,
        HelpContext::Participants,
        HelpContext::StatusDetails,
        HelpContext::ResultReader,
    ] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
        app.guided.screen = Some(squad_tui::guided::Screen::Start);
        app.notice = Some("Tab expands or folds More actions".into());
        match topic {
            HelpContext::Debug => app.debug_open = true,
            HelpContext::Participants => app.participant_details = true,
            HelpContext::StatusDetails => {
                app.transient = Some("Status details\nRetained details".into())
            }
            HelpContext::ResultReader => app.now_what.reading = true,
            _ => unreachable!(),
        }
        let help = HelpState::from_app(&app, app.help_context());
        assert_eq!(help.display_context(), topic);
        if topic == HelpContext::ResultReader {
            assert!(
                !help
                    .notice
                    .as_deref()
                    .unwrap_or("")
                    .contains("More actions")
            );
        }
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert_eq!(app.help.as_ref().unwrap().display_context(), topic);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert!(app.help.is_none());
        assert_eq!(
            squad_tui::help::surface_context(&app, app.help_context()),
            topic
        );
    }
}
