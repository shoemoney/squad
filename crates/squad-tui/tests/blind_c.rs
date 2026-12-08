#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::{
    app::App,
    fx::{ColorTier, TerminalCaps, ThemeMode},
    help::HelpContext,
    session_picker::{PickerEdit, SessionPicker},
    widgets::help::HelpState,
};

fn screen(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn reader_controls_precede_menu_only_actions() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.now_what.reading = true;
        app.now_what.menu = Some(squad_tui::widgets::menu::Menu::new(
            vec![],
            vec![squad_tui::widgets::menu::OptionRow {
                key: 'r',
                label: "Write PRD again".into(),
                compact_label: None,
                description: "Generate more work".into(),
                price: Some("paid".into()),
                action: squad_tui::now_what::Action::Prd,
            }],
            0,
        ));
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let mut state = app.help.take().unwrap();
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::help::render(&state, area, &mut buffer);
        let visible = screen(&buffer);
        assert!(
            visible.contains("Up/Down")
                && visible.contains("position")
                && visible.contains("document"),
            "{visible}"
        );
        if let Some(menu) = visible.find("Write PRD again") {
            assert!(
                visible.find("Up/Down").unwrap() < menu,
                "menu work precedes reading controls: {visible}"
            );
            assert!(visible.find("Esc: Back to result options").unwrap() < menu);
        }
        // The menu remains documented, explicitly requiring a return to that view.
        let area = Rect::new(0, 0, width, 200);
        let mut buffer = Buffer::empty(area);
        state.scroll = 0;
        squad_tui::widgets::help::render(&state, area, &mut buffer);
        let full = screen(&buffer);
        assert!(
            full.contains("After returning to result options") && full.contains("Write PRD again")
        );
        assert!(!full.contains("All offered keys work directly"));
    }
}

#[test]
fn session_editor_and_confirmation_have_their_own_footer() {
    for (width, height) in [(80, 24), (120, 36)] {
        for (edit, expected, excluded) in [
            (
                PickerEdit::Rename {
                    text: "name".into(),
                    cursor: 4,
                    member: None,
                },
                "Enter saves",
                "Enter switch",
            ),
            (
                PickerEdit::Delete {
                    choice: 0,
                    files: "Saved files remain".into(),
                },
                "Enter confirms",
                "r rename",
            ),
        ] {
            let picker = SessionPicker {
                edit,
                ..Default::default()
            };
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            squad_tui::session_picker::render(&picker, area, &mut buffer);
            let text = screen(&buffer);
            let footer = text.lines().nth(usize::from(height - 2)).unwrap();
            assert!(
                footer.contains(expected) && !footer.contains(excluded),
                "{footer}"
            );
            if matches!(picker.edit, PickerEdit::Delete { .. }) {
                assert!(text.contains("> Keep (recommended)"));
            }
        }
    }
}

#[test]
fn exact_topic_title_beats_command_mentions() {
    let mut state = HelpState::new(HelpContext::GuidedStart);
    state.filter = "Read the result".into();
    assert_eq!(state.topics().first(), Some(&HelpContext::ResultReader));
    state.filter = "Sessions".into();
    assert_eq!(state.topics().first(), Some(&HelpContext::Sessions));
    state.filter = "session".into();
    assert_eq!(state.topics().first(), Some(&HelpContext::Sessions));
    state.filter = "trace".into();
    assert_eq!(state.topics().first(), Some(&HelpContext::Trace));
}

#[test]
fn budget_header_never_turns_recorded_microdollars_into_zero() {
    use squad_tui::widgets::budget::{DailySpendView, render};
    for (amount, expected) in [
        (1, "$0.000001"),
        (100, "$0.00010"),
        (1_200, "$0.0012"),
        (9_999, "$0.01"),
    ] {
        let view = DailySpendView {
            actual: Some(amount),
            pending: Some(0),
            max: Some(amount),
            ..Default::default()
        };
        assert!(human_price::contains(&view.labels(), expected));
        let snapshot = squad_tui::session::DailySpendView {
            spent_usd: amount as f64 / 1_000_000.0,
            limit_usd: amount as f64 / 1_000_000.0,
            ..Default::default()
        };
        assert_eq!(human_price::count(&snapshot.label(), expected), 2);
        for width in [80, 120] {
            let area = Rect::new(0, 0, width, 1);
            let mut buffer = Buffer::empty(area);
            render(
                &view,
                area,
                &mut buffer,
                &squad_tui::theme::Theme::new(ColorTier::TrueColor).palette,
            );
            assert_eq!(human_price::count(&screen(&buffer), expected), 2);
        }
    }
}

#[test]
fn palette_names_model_details_honestly() {
    let app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let palette = squad_tui::palette::Palette::from_app(&app);
    let details = palette
        .entries
        .iter()
        .find(|entry| entry.key == "F8")
        .unwrap();
    assert_eq!(details.title, "Models: identity and usage");
}

#[test]
fn shared_setup_and_help_frame_uses_supported_plain_lines() {
    for (width, height) in [(80, 24), (120, 36)] {
        for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Mono] {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            use ratatui::widgets::Widget;
            let theme = squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, mode);
            theme.overlay("Setup").render(area, &mut buffer);
            assert_eq!(buffer[(0, 0)].symbol(), "┌");
            squad_tui::widgets::help::render_themed(
                &HelpState::new(HelpContext::WizardKey),
                area,
                &mut buffer,
                &theme,
            );
            assert!(
                !buffer
                    .content
                    .iter()
                    .any(|cell| "┏┓┗┛━┃".contains(cell.symbol())),
                "{}",
                screen(&buffer)
            );
        }
    }
}
