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

#[test]
fn every_topic_has_content_under_each_displayed_section() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let headings = [
        "What can I do here?",
        "Local keys",
        "If this went wrong",
        "Related topics",
    ];
    for topic in HelpContext::ALL {
        let area = Rect::new(0, 0, 120, 1000);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::help::render(&HelpState::new(*topic), area, &mut buffer);
        let rows = (0..1000)
            .map(|y| {
                (0..120)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .trim()
                    .trim_matches('│')
                    .trim()
                    .to_owned()
            })
            .filter(|row| !row.is_empty())
            .collect::<Vec<_>>();
        for (i, row) in rows.iter().enumerate() {
            if headings.contains(&row.as_str()) {
                let next = rows.get(i + 1).expect("section requires content");
                assert!(
                    !headings.contains(&next.as_str()) && !next.starts_with("Topics:"),
                    "{topic:?}: empty {row}"
                );
            }
        }
    }
}

#[test]
fn overlays_above_panels_keep_their_own_help_priority() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.debug_open = true;
    app.palette = Some(squad_tui::palette::Palette::from_app(&app));
    assert_eq!(
        HelpState::from_app(&app, app.help_context()).display_context(),
        HelpContext::Palette
    );
    app.quit_confirmation = true;
    assert_eq!(
        HelpState::from_app(&app, app.help_context()).display_context(),
        HelpContext::QuitConfirm
    );
}
