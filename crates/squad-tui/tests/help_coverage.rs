use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{self, HelpContext},
    widgets::{help::HelpState, input::EditorAction},
};
use std::time::Duration;
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap())
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn text(t: &Terminal<TestBackend>) -> String {
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn help_coverage_every_context_renders_and_keys_resolve() {
    for &ctx in HelpContext::ALL {
        let topic = help::topic(ctx);
        assert!(help::bindings::footer(ctx).ends_with("? help"));
        assert!(
            !topic.title.is_empty() && !topic.summary.is_empty(),
            "{ctx:?}"
        );
        assert!(
            !topic.keys.is_empty() || !topic.commands.is_empty(),
            "{ctx:?}"
        );
        for (key, _) in topic.keys {
            assert!(help::bindings::parse(key).is_some(), "{ctx:?}: {key}");
        }
        for (w, h) in [(80, 24), (120, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            let mut state = HelpState::new(ctx);
            terminal
                .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
                .unwrap();
            let frame = text(&terminal);
            let body: String = terminal.backend().buffer().content
                [usize::from(w) * 3..usize::from(w) * (usize::from(h) - 9)]
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(
                body.contains(topic.summary.split_whitespace().next().unwrap()),
                "{ctx:?}: empty body"
            );
            assert!(frame.contains(topic.title), "{ctx:?} {w}x{h}");
            assert!(
                frame.contains("All topics")
                    && frame.contains("close")
                    && frame.contains("Enter open")
            );
            // Every topic remains accessible after scrolling, including the last index entry.
            for _ in 0..HelpContext::ALL.len() + 20 {
                state.key(&KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
            }
            terminal
                .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
                .unwrap();
            for _ in 0..HelpContext::ALL.len() {
                state.key(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
            }
            state.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert_eq!(state.context, *HelpContext::ALL.last().unwrap());
            terminal
                .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
                .unwrap();
            assert!(text(&terminal).contains(help::topic(state.context).title));
        }
    }
}
#[test]
fn help_coverage_f1_escape_and_question_mark_draft() {
    let mut app = app();
    press(&mut app, KeyCode::F(1));
    assert!(app.help.is_some());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    assert!(text(&terminal).contains("Help ·"));
    insta::assert_snapshot!("help_f1_80x24", terminal.backend());
    press(&mut app, KeyCode::Esc);
    assert!(app.help.is_none());
    app.focus_input = false;
    press(&mut app, KeyCode::Char('?'));
    assert!(app.help.is_some());
    press(&mut app, KeyCode::Char('?'));
    assert!(app.help.is_none());
    app.focus_input = true;
    let _ = app.input.apply(EditorAction::Insert("why".into()));
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.input.text(), "why?");
    assert!(app.help.is_none());
    press(&mut app, KeyCode::F(1));
    assert!(app.help.is_some());
    press(&mut app, KeyCode::F(1));
    assert!(app.help.is_none());
    let _ = app.input.apply(EditorAction::SelectAll);
    app.handle(Event::Paste("/help forecast".into()), Duration::ZERO);
    app.refresh_preview();
    assert!(app.preview.is_ok());
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.help.as_ref().unwrap().context, HelpContext::Forecast);
    assert!(app.pending.is_none());
}
#[test]
fn help_coverage_filter_and_open_topic() {
    let mut help = HelpState::new(HelpContext::Composer);
    for c in "/forecast".chars() {
        help.key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    assert_eq!(help.topics(), vec![HelpContext::Forecast]);
    help.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(help.context, HelpContext::Forecast);
}

#[test]
fn help_coverage_mode_start_examples_parse() {
    use squad_protocol::{
        Nick,
        parser::{ParseContext, SubmissionMeta},
    };
    let ctx = ParseContext {
        roster: ["grok", "claude", "gemini", "openai", "muse", "deepseek"]
            .map(|s| Nick::new(s).unwrap())
            .to_vec(),
        ..Default::default()
    };
    for &context in HelpContext::ALL {
        let t = help::topic(context);
        for (command, _) in t.commands.iter().filter(|(c, _)| c.starts_with('@')) {
            let mode = command
                .split_whitespace()
                .find(|word| word.starts_with('$'))
                .unwrap();
            assert_eq!(t.id, mode.trim_start_matches('$'), "{context:?}");
            assert!(
                squad_protocol::parse(command, &SubmissionMeta::default(), &ctx).is_ok(),
                "{context:?}: {command}: {:?}",
                squad_protocol::parse(command, &SubmissionMeta::default(), &ctx)
            );
        }
    }
}

#[test]
fn help_coverage_modal_preserves_surroundings_and_small_viewport() {
    use ratatui::{
        buffer::{Buffer, Cell},
        layout::Rect,
    };
    let area = Rect::new(0, 0, 120, 40);
    let mut buffer = Buffer::filled(area, Cell::new("x"));
    squad_tui::widgets::help::render(&HelpState::new(HelpContext::Composer), area, &mut buffer);
    assert_eq!(buffer[(0, 0)].symbol(), "x");
    assert_eq!(buffer[(119, 39)].symbol(), "x");
    let area = Rect::new(0, 0, 79, 23);
    let mut buffer = Buffer::filled(area, Cell::new("x"));
    let before = buffer.clone();
    squad_tui::widgets::help::render(&HelpState::new(HelpContext::TooSmall), area, &mut buffer);
    assert_eq!(before, buffer);
}

#[test]
fn help_coverage_topic_typeahead() {
    let completion = squad_tui::widgets::completion::CompletionState::at(
        "/help fore",
        10,
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(
        completion.items.first().map(String::as_str),
        Some("forecast")
    );
    assert_eq!(completion.replace, 6..10);
    let exact = squad_tui::widgets::completion::CompletionState::at(
        "/help debug",
        11,
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(exact.items.first().map(String::as_str), Some("debug"));
}

#[test]
fn help_coverage_multiline_commands_preserve_separator_rows() {
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    let state = HelpState::new(HelpContext::Decide);
    terminal
        .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert!((0..40).any(|y| {
        let row = (0..120)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>();
        row.trim_matches([' ', '│']) == "--"
    }));
}
#[test]
fn help_references_follow_inventories_and_current_values() {
    use squad_protocol::parser::{SLASH_COMMANDS, VARIABLE_INVENTORY};
    let mut vars = std::collections::BTreeMap::new();
    vars.insert(VARIABLE_INVENTORY[0].name.clone(), 7);
    let commands = help::reference(HelpContext::Commands, &vars);
    for (name, _) in SLASH_COMMANDS {
        assert!(commands.contains(name));
    }
    let settings = help::reference(HelpContext::Settings, &vars);
    for v in VARIABLE_INVENTORY {
        assert!(settings.contains(v.name.as_str()));
    }
    assert!(settings.contains(": 7 ("));
    assert_eq!(
        squad_tui::typeahead::describe("/help", &[]),
        help::command_hint("/help")
    );
}

#[test]
fn question_marks_belong_to_every_text_editor() {
    for field in [
        "empty composer",
        "composer",
        "search",
        "export",
        "save",
        "pick",
        "answer",
    ] {
        let mut a = app();
        if field == "composer" {
            let _ = a.input.apply(EditorAction::Insert("why".into()));
        }
        if field == "search" {
            a.open_search();
        }
        if field == "export" || field == "save" {
            a.export_path = Some(Default::default());
        }
        press(&mut a, KeyCode::Char('?'));
        assert!(a.help.is_none(), "{field}");
        if let Some(path) = &a.export_path {
            assert_eq!(path.text(), "?");
        } else if field != "search" {
            assert!(a.input.text().ends_with('?'), "{field}");
        }
        press(&mut a, KeyCode::F(1));
        assert!(a.help.is_some(), "{field}");
    }
    assert!(help::bindings::key_strip(true).contains("F1 help"));
    assert!(help::bindings::key_strip(false).contains("? help"));
}

#[test]
fn every_help_token_is_registered() {
    use squad_protocol::parser::SLASH_COMMANDS;
    for &ctx in HelpContext::ALL {
        let t = help::topic(ctx);
        let mut strings = vec![
            t.id.to_owned(),
            t.title.into(),
            t.summary.into(),
            help::bindings::footer(ctx),
            help::reference(ctx, &Default::default()),
        ];
        strings.extend(
            t.keys
                .iter()
                .chain(t.commands)
                .flat_map(|(a, b)| [a.to_string(), b.to_string()]),
        );
        strings.extend(t.tips.iter().map(|s| s.to_string()));
        for s in strings {
            for (i, c) in s.char_indices().filter(|(_, c)| *c == '/' || *c == '$') {
                let word: String = s[i + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                    .collect();
                if word.is_empty() {
                    continue;
                }
                if c == '/' {
                    assert!(
                        SLASH_COMMANDS
                            .iter()
                            .any(|(cmd, _)| *cmd == format!("/{word}")),
                        "{ctx:?}: /{word}"
                    );
                } else {
                    assert!(
                        HelpContext::ALL
                            .iter()
                            .any(|ctx| help::topic(*ctx).id == word
                                && !help::topic(*ctx).commands.is_empty()),
                        "{ctx:?}: ${word}"
                    );
                }
            }
        }
    }
}

#[test]
fn binding_labels_and_uppercase_confirmation_are_canonical() {
    use help::bindings::{self, Action};
    for c in ['y', 'Y'] {
        assert!(bindings::matches(
            &KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT),
            Action::Confirm
        ));
    }
    assert!(
        bindings::BINDINGS
            .iter()
            .any(|b| b.key == "q" && b.context == Some(HelpContext::Transcript))
    );
    assert_eq!(
        bindings::admission_hint(),
        "Admission pending · Y Confirm · N Cancel"
    );
    assert_eq!(
        help::topic(HelpContext::Commands).summary,
        "Supported room commands and their syntax"
    );
}
