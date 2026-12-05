#[path = "support/quota_fixture.rs"]
mod quota_fixture;
#[path = "support/saved_followups.rs"]
mod saved_followups;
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
fn registered_help_keys(label: &str) -> bool {
    help::bindings::parse(label).is_some()
        || (label.contains(" / ")
            && label
                .split(" / ")
                .all(|key| !key.is_empty() && help::bindings::parse(key).is_some()))
}
#[test]
fn help_key_groups_validate_every_advertised_key() {
    for valid in [
        "Left / Right / Home / End",
        "Backspace / Delete",
        "Up / Down",
    ] {
        assert!(registered_help_keys(valid), "{valid}");
    }
    for invalid in ["Left / unknown", "unknown / Right", "Left / ", " / Right"] {
        assert!(!registered_help_keys(invalid), "{invalid}");
    }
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
            assert!(registered_help_keys(key), "{ctx:?}: {key}");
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
                frame.contains("Topics:") && frame.contains("close") && frame.contains("Tab index")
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
            assert_eq!(state.context, *state.topics().last().unwrap());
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
    assert_eq!(help.topics().first(), Some(&HelpContext::Forecast));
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
            assert_eq!(
                squad_protocol::parser::Verb::from_name(t.id).expect("registered help mode"),
                squad_protocol::parser::Verb::from_name(mode.trim_start_matches('$'))
                    .expect("registered command spelling"),
                "{context:?}"
            );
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
    assert_ne!(before, buffer);
    let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert!(text.contains("Terminal too small") && text.contains("Ctrl+C"));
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
        row.trim_matches([' ', '│', '┃']) == "--"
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
    assert!(
        settings
            .lines()
            .zip(settings.lines().skip(1))
            .any(|(daily, ordinary)| {
                daily.contains("SQUAD_DAILY_MAX_USD") && ordinary.contains("SQUAD_CONFIRM_USD: $2")
            })
    );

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
fn every_printable_ascii_character_belongs_to_every_text_editor() {
    for byte in b' '..=b'~' {
        let character = byte as char;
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
            if field == "pick" {
                a.session.snapshot.context.pending_pick =
                    Some(squad_protocol::parser::PendingPick {
                        contest_id: squad_protocol::ContestId::new(),
                        mode: squad_protocol::parser::QuestionFirstMode::Debate,
                        eligible: vec![],
                    });
            }
            if field == "answer" {
                a.session.snapshot.context.pending_human =
                    Some(squad_protocol::parser::PendingHuman {
                        contest_id: squad_protocol::ContestId::new(),
                        kind: squad_protocol::ContestKind::Tune,
                        state_version: 1,
                        step_id: squad_protocol::StepId::new(),
                        prompt: "Answer".into(),
                        items: vec![],
                        choices: vec![],
                        outcome_labels: vec![],
                        answers: Default::default(),
                    });
            }
            press(&mut a, KeyCode::Char(character));
            assert!(a.help.is_none(), "{field}");
            if let Some(path) = &a.export_path {
                assert_eq!(path.text(), character.to_string());
            } else if field == "search" {
                assert_eq!(a.search.query, character.to_string());
            } else {
                assert!(a.input.text().ends_with(character), "{field}");
            }
            press(&mut a, KeyCode::F(1));
            assert!(a.help.is_some(), "{field}");
        }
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
                            .any(|(cmd, _)| *cmd == format!("/{word}"))
                            || squad_tui::typeahead::LOCAL_COMMANDS
                                .iter()
                                .any(|(cmd, _)| *cmd == format!("/{word}")),
                        "{ctx:?}: /{word}"
                    );
                } else {
                    assert!(
                        squad_protocol::parser::Verb::NAMES.contains(&word.as_str()),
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

#[test]
fn every_binding_drives_real_dispatch() {
    use help::bindings::{Action, BINDINGS};
    use squad_protocol::*;
    for binding in BINDINGS
        .iter()
        .filter(|b| !matches!(b.action, Action::Editor | Action::Globals | Action::Setup))
        // Setup runs before App exists; its consent keys are exercised by CLI PTYs.
        .filter(|b| b.context != Some(HelpContext::ScanConsent))
    {
        let mut a = app();
        a.focus_input = false;
        if binding.context == Some(HelpContext::FreeQuota) {
            a = quota_fixture::app(
                squad_protocol::free_quota::now().timestamp_millis() + 3_600_000,
            );
            let quoted = quota_fixture::quote(&mut a);
            assert_eq!(a.help_context(), HelpContext::FreeQuota);
            let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
                .unwrap();
            a.handle(
                Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
                Duration::ZERO,
            );
            match binding.key {
                "p" => assert!(
                    a.pending.is_none()
                        && a.notice
                            .as_deref()
                            .unwrap()
                            .contains("eligible held contests")
                ),
                "c" => assert!(matches!(
                    a.pending,
                    Some(Request::FreeQuotaPaid { quote_id: Some(id), .. }) if id == quoted
                )),
                "q" => assert!(a.quit && a.pending.is_none()),
                _ => panic!("unexercised quota binding: {}", binding.key),
            }
            assert!(a.help.is_none());
            continue;
        }
        if binding.context == Some(HelpContext::ResultReader) {
            use squad_tui::widgets::menu::{Menu, OptionRow};
            a.now_what.menu = Some(Menu::new(
                vec!["Result".into()],
                vec![OptionRow {
                    key: 'v',
                    label: "Read".into(),
                    compact_label: None,
                    description: "Read retained result".into(),
                    action: squad_tui::now_what::Action::Read,
                    price: None,
                }],
                0,
            ));
            let mut renderer = squad_tui::markdown::MarkdownRenderer::new();
            renderer.update("keys", &"Line\n\n".repeat(100), true, 80);
            a.now_what.reader_markdown = Some(renderer);
            a.now_what.reader_height = 22;
            a.now_what.read_scroll = 10;
            a.now_what.reading = true;
            if binding.action == Action::ResultDetails {
                a.now_what.reader_details = Some("## Run details\nRetained evidence".into());
            }
            a.handle(
                Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
                Duration::ZERO,
            );
            assert!(a.now_what.reading);
            assert!(a.help.is_none() && a.pending.is_none());
            if binding.action == Action::ResultDetails {
                assert!(a.now_what.reading_details);
                assert_eq!(a.now_what.result_scroll, 10);
                assert_eq!(a.now_what.read_scroll, 0);
                a.handle(
                    Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
                    Duration::ZERO,
                );
                assert!(!a.now_what.reading_details);
                assert_eq!(a.now_what.read_scroll, 10);
            } else {
                assert_eq!(
                    a.now_what.read_scroll,
                    if binding.action == Action::End { 78 } else { 0 }
                );
            }
            continue;
        }
        match binding.action {
            Action::Guidance => {}
            Action::Palette => {}
            Action::Editor | Action::Globals | Action::Setup | Action::ResultDetails => {
                unreachable!("context-specific bindings have their own journey checks")
            }
            Action::Redraw | Action::Suspend => {}
            Action::Help => {}
            Action::Escape => a.debug_open = true,
            Action::Focus => {}
            Action::Participants
            | Action::Detail
            | Action::Grid
            | Action::Trace
            | Action::Debug => {}
            Action::PageUp | Action::PageDown => {
                let mut h = HelpState::new(HelpContext::Composer);
                h.scroll = 20;
                a.help = Some(h);
            }
            Action::End => a.session.transcript.pause_follow(),
            Action::Search | Action::Copy | Action::Quit => {}
            Action::Up | Action::Down | Action::Filter => {
                let mut h = HelpState::new(HelpContext::Composer);
                h.selected = 1;
                a.help = Some(h);
            }
            Action::Enter => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("/help forecast".into()));
            }
            Action::ClearLine => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("clear me".into()));
            }
            Action::Complete => {
                a.focus_input = true;
            }
            Action::HistoryPrevious => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("old".into()));
                a.input.accept_submission();
            }
            Action::HistoryNext => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("old".into()));
                a.input.accept_submission();
                let _ = a.input.apply(EditorAction::HistoryPrevious);
            }
            Action::SearchPrevious => {
                a.session
                    .transcript
                    .complete(MessageId::new(), Actor::Me, 0, "x x x".into());
                a.open_search();
                a.search.query = "x".into();
                a.refresh_search();
            }
            Action::DeleteWord => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("alpha beta".into()));
            }
            Action::KillLine => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("alpha beta".into()));
                let _ = a.input.apply(EditorAction::Home(false));
            }
            Action::LineEnd => {
                a.focus_input = true;
                let _ = a.input.apply(EditorAction::Insert("abc".into()));
                let _ = a.input.apply(EditorAction::Home(false));
            }
            Action::Select => a.msg_focus = Some(EventId::new()),
            Action::Retry | Action::Regenerate | Action::Stop => {}
            Action::MenuChoice => {
                a.session.snapshot.context.roster = ["member0", "member1"]
                    .into_iter()
                    .map(|n| n.parse().unwrap())
                    .collect();
                let mut result = squad_tui::now_what::ResultPlan {
                    repeat: None,
                    chain: None,
                    id: ContestId::new(),
                    kind: ContestKind::Survey,
                    question: "A plan".into(),
                    rematch_prompt: "A plan".into(),
                    rematch_command: None,
                    plan: Some("A plan".into()),
                    action: None,
                    champion: None,
                    members: vec!["member0".into(), "member1".into()],
                    saved: None,
                    root: None,
                    findings: None,
                    status: squad_tui::session::LifecycleStatus::Complete,
                    error: None,
                    can_save: true,
                };
                saved_followups::attach(&mut a, &mut result);
                a.now_what.result = Some(result);
                a.rebuild_now_what();
            }
            Action::Confirm | Action::Cancel => {
                a.session
                    .snapshot
                    .preflights
                    .push(PendingPreflight::Debate(DebatePreflight {
                        judge_only: false,
                        debate_id: ContestId::new(),
                        plan_id: PlanId::new(),
                        expires_at: "2026-11-30T00:00:00Z".parse().unwrap(),
                        estimate: DebateEstimate {
                            estimated_usd: 1.,
                            reserved_usd: 1.,
                            remaining_usd: 10.,
                            model_calls: 2,
                        },
                        judge_model: None,
                        warning: None,
                        confirmation_required: true,
                        debaters: [Nick::new("alice").unwrap(), Nick::new("bob").unwrap()],
                        rounds: 1,
                        judge_requested: false,
                        opening_round_required: false,
                    }));
            }
        }
        if matches!(binding.action, Action::Confirm | Action::Cancel) {
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
                .unwrap();
        }
        let before_selected = a.help.as_ref().map(|h| h.selected);
        a.handle(
            Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
            Duration::ZERO,
        );
        match binding.action {
            Action::Guidance => assert!(!a.guided_menus_enabled()),
            Action::Palette => assert!(a.palette.is_some()),
            Action::Editor | Action::Globals | Action::Setup | Action::ResultDetails => {
                unreachable!("context-specific bindings have their own journey checks")
            }
            Action::Redraw => assert!(a.redraw),
            Action::Suspend => assert!(a.notice.as_deref().unwrap().contains("Ctrl+C")),
            Action::Help => assert!(a.help.is_some()),
            Action::Escape => assert!(!a.debug_open),
            Action::Focus => assert!(a.focus_input),
            Action::Participants => assert!(a.participant_details),
            Action::Detail => assert!(a.notice.as_deref().unwrap().contains("expands")),
            Action::Grid => assert!(a.notice.as_deref().unwrap().contains("opens")),
            Action::Trace => assert!(a.notice.as_deref().unwrap().contains("selects")),
            Action::Debug => assert!(a.debug_open),
            Action::PageUp => assert_eq!(a.help.as_ref().unwrap().scroll, 10),
            Action::PageDown => assert_eq!(a.help.as_ref().unwrap().scroll, 30),
            Action::End => assert!(a.session.transcript.follow),
            Action::Search => assert!(a.search_open),
            Action::Copy => assert!(a.notice.as_deref().unwrap().contains("Nothing selected")),
            Action::Quit => assert!(a.quit),
            Action::Up | Action::Down => {
                assert_ne!(a.help.as_ref().map(|h| h.selected), before_selected)
            }
            Action::Enter => assert_eq!(a.help.as_ref().unwrap().context, HelpContext::Forecast),
            Action::Filter => assert!(a.help.as_ref().unwrap().filtering),
            Action::ClearLine => assert!(a.input.text().is_empty()),
            Action::Complete => assert!(a.completion_open),
            Action::HistoryPrevious => assert_eq!(a.input.text(), "old"),
            Action::HistoryNext => assert_eq!(a.input.text(), ""),
            Action::SearchPrevious => assert_eq!(a.search.current, Some(2)),
            Action::DeleteWord => assert_eq!(a.input.text(), "alpha "),
            Action::KillLine => assert_eq!(a.input.text(), ""),
            Action::LineEnd => assert_eq!(a.input.cursor(), 3),
            Action::Select => assert_eq!(a.msg_selected.len(), 1),
            Action::Retry => assert!(a.notice.as_deref().unwrap().contains("retry")),
            Action::Regenerate => assert!(matches!(a.pending, Some(Request::Regen { .. }))),
            Action::Stop => assert!(a.notice.as_deref().unwrap().contains("Stop")),
            Action::MenuChoice => {
                assert_eq!(
                    a.now_what.confirmation,
                    Some(squad_tui::now_what::Action::Prd)
                );
                assert!(
                    matches!(&a.pending,Some(Request::FollowupQuote {source,..}) if source.mode==FollowupMode::Prd),
                    "the menu requests a read-only quote before approving provider work"
                );
                assert!(a.now_what.quote_pending);
            }
            Action::Confirm => assert!(matches!(a.pending, Some(Request::DebateConfirm { .. }))),
            Action::Cancel => assert!(matches!(a.pending, Some(Request::DebateCancel { .. }))),
        }
    }
}

#[test]
fn question_mark_types_in_help_filter() {
    let mut a = app();
    press(&mut a, KeyCode::F(1));
    press(&mut a, KeyCode::Char('/'));
    press(&mut a, KeyCode::Char('?'));
    assert_eq!(a.help.as_ref().unwrap().filter, "?");
    press(&mut a, KeyCode::F(1));
    assert!(a.help.is_none());
}

#[test]
fn visible_surfaces_override_sticky_details_and_help_preserves_stop_arm() {
    let mut a = app();
    a.composed.verdict_expanded = true;
    a.action_menu = true;
    assert_eq!(a.help_context(), HelpContext::Actions);
    a.transient = Some("ROUNDS: 1".into());
    assert_eq!(a.help_context(), HelpContext::Settings);
    a.transient = None;
    a.action_menu = false;
    a.stop_confirmation = Some(Duration::from_secs(2));
    press(&mut a, KeyCode::F(1));
    assert_eq!(a.stop_confirmation, Some(Duration::from_secs(2)));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| {
            squad_tui::widgets::help::render(a.help.as_ref().unwrap(), f.area(), f.buffer_mut())
        })
        .unwrap();
    let rendered = text(&terminal);
    assert!(rendered.contains("Stop armed"));
    assert!(!rendered.contains("y: Confirm plan"));
    assert!(
        a.help
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("Stop armed")
    );
}

#[test]
fn human_help_projects_real_choices_labels_and_answer_syntax() {
    use squad_protocol::*;
    let mut p = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Debugging,
        state_version: 3,
        step_id: StepId::new(),
        prompt: "Run resolver".into(),
        items: vec!["DNS test".into()],
        choices: vec![vec!["No address".into()]],
        outcome_labels: vec!["O7".into()],
        answers: Default::default(),
    };
    let debug = HelpState::human_prompt(&p);
    assert!(debug.contains("/answer O7 the test returned no output"));
    assert!(debug.contains("Run resolver") && debug.contains("unknown test result"));
    p.kind = ContestKind::Readback;
    let readback = HelpState::human_prompt(&p);
    assert!(readback.contains("/answer 1: your own reading"));
    assert!(readback.contains("a: No address") && readback.contains("OPEN"));
    let mut a = app();
    a.session.snapshot.context.pending_human = Some(p);
    a.action_menu = true;
    assert_eq!(a.help_context(), HelpContext::Actions);
    a.action_menu = false;
    press(&mut a, KeyCode::F(1));
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::HumanStep);
    assert!(a.help.unwrap().notice.unwrap().contains("a: No address"));
}

#[test]
fn mode_example_enters_composer_without_submission() {
    let mut a = app();
    a.help = Some(HelpState::new(HelpContext::Rank));
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_none());
    assert!(a.input.text().contains("\n--\n"));
    assert!(a.pending.is_none());
    assert!(help::bindings::newline_hint().contains("Ctrl+J"));
    for key in [
        "Ctrl+J",
        "Alt+Enter",
        "Shift+Enter",
        "Alt+Up",
        "Alt+Down",
        "Ctrl+A",
        "Shift+Left",
        "Shift+Tab",
        "Mouse wheel",
    ] {
        assert!(help::bindings::parse(key).is_some(), "{key}");
    }
}

#[test]
fn full_help_search_accepts_paste_and_navigation_does_not_scroll() {
    let mut a = app();
    press(&mut a, KeyCode::F(1));
    a.handle(Event::Paste("Ctrl+J".into()), Duration::ZERO);
    let h = a.help.as_mut().unwrap();
    assert_eq!(h.filter, "Ctrl+J");
    assert!(h.topics().contains(&HelpContext::Composer));
    for (query, expected) in [
        ("newline", HelpContext::Composer),
        ("retry", HelpContext::Transcript),
        ("/export", HelpContext::Rank),
    ] {
        h.filter = query.into();
        assert!(h.topics().contains(&expected), "{query}");
    }
    h.filter.clear();
    h.scroll = 4;
    h.key(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(h.scroll, 0);
    assert!(a.input.text().is_empty());
}

#[test]
fn global_keys_are_explicitly_disclosed() {
    let mut h = HelpState::new(HelpContext::Composer);
    assert!(!h.globals);
    let mut terminal = Terminal::new(TestBackend::new(120, 100)).unwrap();
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    assert!(!text(&terminal).contains("F12: Diagnostics"));
    h.key(&KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
    assert!(h.globals);
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    assert!(text(&terminal).contains("F12: Diagnostics"));
    assert!(!text(&terminal).contains("Ctrl+J: newline"));
    h.key(&KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
    assert!(!h.globals);
}

#[test]
fn diagnostics_and_budget_explain_visible_counters() {
    let debug = help::topic(HelpContext::Debug).summary;
    for name in ["draws", "feed_items", "max_feed_batch"] {
        assert!(debug.contains(name));
    }
    let budget = help::topic(HelpContext::Participants).summary;
    for name in ["spent", "pending", "reserve", "Unknown", "Remaining"] {
        assert!(budget.contains(name));
    }
}

#[test]
fn active_mode_help_includes_stage_and_phase() {
    use squad_protocol::*;
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(ContestState::Generic(GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Rank,
        state_version: 1,
        status: Text::new("COMPARING").unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    }));
    press(&mut a, KeyCode::F(1));
    let h = a.help.unwrap();
    assert_eq!(h.context, HelpContext::Rank);
    assert_eq!(h.mode, Some(HelpContext::Rank));
    let n = h.notice.unwrap();
    assert!(n.contains("Now running: Rank mode · Comparing"), "{n}");
    assert!(n.contains("/help rank"));
}

#[test]
fn help_command_body_query_starts_at_first_match() {
    let mut a = app();
    let _ = a.input.apply(EditorAction::Insert("/help newline".into()));
    press(&mut a, KeyCode::Enter);
    let h = a.help.as_ref().unwrap();
    assert_eq!(h.selected, 0);
    assert!(h.topics().contains(&HelpContext::Composer));
    assert!(h.topics().contains(&HelpContext::Rank));
}

#[test]
fn help_coverage_insert_example_preserves_draft_in_history() {
    let mut a = app();
    a.focus_input = false;
    let _ = a
        .input
        .apply(EditorAction::Insert("my unsent draft".into()));
    a.help = Some(HelpState::new(HelpContext::Rank));
    press(&mut a, KeyCode::Enter);
    assert!(a.focus_input);
    assert!(a.input.text().contains("$rank"));
    assert!(a.notice.as_deref().unwrap().contains("Up recalls"));
    let _ = a.input.apply(EditorAction::HistoryPrevious);
    assert_eq!(a.input.text(), "my unsent draft");
}

#[test]
fn help_coverage_editing_keys_stay_in_search() {
    let mut a = app();
    let _ = a.input.apply(EditorAction::Insert("hidden draft".into()));
    a.search_open = true;
    a.search.query = "needle".into();
    for c in ['w', 'k', 'e', 'u', 'a'] {
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert_eq!(a.input.text(), "hidden draft");
        assert_eq!(a.search.query, "needle");
    }
}

#[test]
fn help_coverage_editing_keys_stay_in_help_filter() {
    let mut a = app();
    let _ = a.input.apply(EditorAction::Insert("hidden draft".into()));
    let mut h = HelpState::new(HelpContext::Composer);
    h.filtering = true;
    h.filter = "needle".into();
    a.help = Some(h);
    for c in ['w', 'k', 'e', 'u', 'a'] {
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert_eq!(a.input.text(), "hidden draft");
    }
}

#[test]
fn help_coverage_editing_keys_stay_in_export_path() {
    let mut a = app();
    let _ = a.input.apply(EditorAction::Insert("hidden draft".into()));
    let mut path = squad_tui::widgets::input::InputState::new();
    let _ = path.apply(EditorAction::Insert("my export.md".into()));
    a.export_path = Some(path);
    for c in ['w', 'k', 'e', 'u', 'a'] {
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert_eq!(a.input.text(), "hidden draft");
    }
    assert_ne!(a.export_path.as_ref().unwrap().text(), "my export.md");
}

fn help_event(
    content: squad_protocol::EnvelopePayload,
    seq: i64,
) -> squad_protocol::CommittedEnvelope {
    use squad_protocol::*;
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: "2026-11-29T00:00:00Z".parse().unwrap(),
        },
        content,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
fn help_state(status: &str) -> squad_protocol::ContestState {
    use squad_protocol::*;
    ContestState::Generic(GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Survey,
        state_version: 1,
        status: Text::new(status).unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    })
}
#[test]
fn help_coverage_healthy_accounting_and_live_completion() {
    use squad_protocol::*;
    let mut a = app();
    let state = help_state("COLLECTING");
    a.session.snapshot.context.active_contest = Some(state.clone());
    a.session.snapshot.daily_spend.unknown_calls = 1;
    a.session.snapshot.daily_spend.reserved_usd = 0.5;
    a.session.snapshot.events.push(help_event(
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            target: Target::Member("alice".parse().unwrap()),
            context_id: ContextId("member:alice".into()),
            attempt: 1,
            status: WorkStatus::Running,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        1,
    ));
    assert_eq!(a.help_context(), HelpContext::Survey);
    press(&mut a, KeyCode::F(1));
    assert!(
        a.help
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("Now running")
    );
    let mut done = state;
    if let ContestState::Generic(s) = &mut done {
        s.status = Text::new("COMPLETE").unwrap();
        s.state_version += 1;
    }
    let id = squad_tui::widgets::contest_status::identity(&done).0;
    a.session.snapshot.context.active_contest = None;
    a.session.snapshot.daily_spend.unknown_calls = 0;
    a.session.contests.insert(
        id,
        squad_tui::session::ContestView {
            state: Some(done.clone()),
            ..Default::default()
        },
    );
    a.session
        .snapshot
        .events
        .push(help_event(EnvelopePayload::ContestState(done), 2));
    a.expire(Duration::ZERO);
    let notice = a.help.as_ref().unwrap().notice.as_ref().unwrap();
    assert!(
        notice.contains("Latest result: Survey mode · Complete"),
        "{notice}"
    );
    assert!(notice.contains("/save") && notice.contains("/export survey"));
    assert!(!notice.contains("/stop"));
    a.session.snapshot.daily_spend.unknown_calls = 2;
    assert_eq!(a.help_context(), HelpContext::Error);
    a.participant_details = true;
    assert_eq!(a.help_context(), HelpContext::Participants);
}

#[test]
fn help_coverage_answer_first_compact_reader_and_index() {
    let mut h = HelpState::new(HelpContext::HumanStep);
    h.notice = Some("Which outcome did you observe?\n/answer O1 resolver returned no address\n/continue records unknown".into());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    let frame = text(&terminal);
    assert!(
        frame.find("/answer O1").unwrap() < frame.find("Local keys").unwrap(),
        "{frame}"
    );
    assert!(frame.contains("Topics: Human") && !frame.contains("All topics"));
    assert!(frame.contains(" of ") && frame.contains("end"));
    h.key(&KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    assert!(h.index_open);
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    assert!(text(&terminal).contains("Enter open topic"));
    h.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(!h.index_open);
    let mut a = app();
    let mut h = HelpState::new(HelpContext::Rank);
    h.index_open = true;
    a.help = Some(h);
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_some() && a.input.text().is_empty());
    terminal
        .draw(|f| {
            squad_tui::widgets::help::render(a.help.as_ref().unwrap(), f.area(), f.buffer_mut())
        })
        .unwrap();
    assert!(text(&terminal).contains("Enter insert example"));
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_none() && a.input.text().contains("$rank"));
}

#[test]
fn help_coverage_human_identifiers_follow_answer() {
    use squad_protocol::*;
    let p = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Readback,
        state_version: 9,
        step_id: StepId::new(),
        prompt: "What should retention mean?".into(),
        items: vec!["Retention".into()],
        choices: vec![],
        outcome_labels: vec![],
        answers: Default::default(),
    };
    let prompt = HelpState::human_prompt(&p);
    assert!(prompt.find("/answer 1:").unwrap() < prompt.find("step ").unwrap());
    assert!(prompt.starts_with("What should retention mean?\n/answer"));
}

#[test]
fn help_coverage_keyboard_audit_is_searchable_and_true() {
    use help::bindings;
    let mut a = app();
    a.last_recipients = vec!["@alice".into(), "@bob".into()];
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert_eq!(a.input.text(), "@alice @bob ");
    let row = bindings::parse("Ctrl+R").unwrap();
    assert!(row.description.to_lowercase().contains("last recipients"));
    for key in [
        "Mouse wheel",
        "Left click",
        "Ctrl+L",
        "Ctrl+Z",
        "g",
        "/",
        "Tab",
    ] {
        assert!(bindings::parse(key).is_some(), "{key}");
        let mut h = HelpState::new(HelpContext::Composer);
        h.filter = key.into();
        assert!(h.topics().contains(&HelpContext::Composer), "{key}");
    }
    for key in ["Left click", "Ctrl+L", "Ctrl+Z", "g", "/"] {
        let b = bindings::parse(key).unwrap();
        assert!(help::keyboard_reference().contains(&format!("{}: {}", b.key, b.description)));
    }
}

#[test]
fn help_coverage_every_lifecycle_has_a_real_next_action() {
    use squad_protocol::*;
    for (status, label, explanation) in [
        ("COLLECTING", "Now running", "/stop"),
        ("COMPLETE", "Complete", "/save"),
        ("FAILED", "Failed", "rerun"),
        ("STOPPED", "Stopped", "partial evidence"),
        ("CANCELLED", "Cancelled", "start again"),
        ("CompleteUnjudged", "Unjudged", "without a ruling"),
    ] {
        let mut a = app();
        let state = help_state(status);
        a.session.snapshot.context.active_contest = Some(state);
        let (_, n) = help::task_context(&a).unwrap();
        assert!(
            n.contains(label) && n.contains(explanation),
            "{status}: {n}"
        );
        if status != "COLLECTING" {
            assert!(!n.contains("/stop"), "{n}");
            assert!(n.contains("/export survey") && n.contains("F7 details"));
        }
    }
    let mut a = app();
    let mut state = help_state("CompleteUnjudged");
    if let ContestState::Generic(s) = &mut state {
        s.kind = ContestKind::Debate;
    }
    let id = squad_tui::widgets::contest_status::identity(&state).0;
    a.session.snapshot.context.active_contest = Some(state);
    assert!(
        help::task_context(&a)
            .unwrap()
            .1
            .contains(&format!("/judge {id}"))
    );
}

#[test]
fn help_coverage_open_items_and_stale_human_refresh() {
    use squad_protocol::*;
    let mut a = app();
    let mut state = help_state("AWAITING_HUMAN");
    if let ContestState::Generic(s) = &mut state {
        s.kind = ContestKind::Readback;
    }
    let id = squad_tui::widgets::contest_status::identity(&state).0;
    let pending = parser::PendingHuman {
        contest_id: id,
        kind: ContestKind::Readback,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "How long should data be retained?".into(),
        items: vec!["Retention".into()],
        choices: vec![],
        outcome_labels: vec![],
        answers: Default::default(),
    };
    a.session.snapshot.context.active_contest = Some(state.clone());
    a.session.snapshot.context.pending_human = Some(pending);
    press(&mut a, KeyCode::F(1));
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::HumanStep);
    assert!(
        a.help
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("/answer 1:")
    );
    if let ContestState::Generic(s) = &mut state {
        s.status = Text::new("COMPLETE").unwrap();
        s.state_version += 1;
    }
    let artifact = ContestArtifact {
        kind: Some(ContestKind::Readback),
        round: None,
        actor: None,
        audience: Some(ArtifactAudience::Human),
        body: Some(
            serde_json::json!({"rounds":[],"rawAnswers":[],"finalSpec":"Keep data for thirty days",
            "reason":"round_limit", "lastRewriteNotReadBack":false,
            "convergence":[{"round":1,"specVersion":1,"acceptedInterpretations":1,"ledgerEntries":1,"resolved":0,"open":1,"cut":0}]}),
        ),
        contest_id: id,
        step_id: StepId::new(),
        artifact_kind: Text::new("readback.report").unwrap(),
        work_id: None,
        source_refs: vec![],
        data: serde_json::json!({}),
    };
    a.session.contests.insert(
        id,
        squad_tui::session::ContestView {
            state: Some(state.clone()),
            artifacts: [(EventId::new(), artifact)].into(),
            ..Default::default()
        },
    );
    a.session.snapshot.context.active_contest = None;
    a.session
        .snapshot
        .events
        .push(help_event(EnvelopePayload::ContestState(state), 1));
    // Intentionally leave the pending projection behind, as a delayed feed can.
    assert_eq!(a.help_context(), HelpContext::Composer);
    a.expire(Duration::ZERO);
    let h = a.help.as_ref().unwrap();
    assert_eq!(h.context, HelpContext::Composer);
    let notice = h.notice.as_ref().unwrap();
    assert!(
        notice.contains("Complete with open items") && notice.contains("OPEN entries"),
        "{notice}"
    );
    assert!(notice.contains("/save") && !notice.contains("/answer"));
    // A manually selected reference cannot inherit the old task's prompt.
    let h = a.help.as_mut().unwrap();
    h.selected = h
        .topics()
        .iter()
        .position(|c| *c == HelpContext::Error)
        .unwrap();
    h.index_open = true;
    h.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(h.context, HelpContext::Error);
    assert!(h.notice.is_none());
}

#[test]
fn help_coverage_mode_reference_refreshes_without_resetting_reader() {
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(help_state("COLLECTING"));
    a.focus_input = false;
    press(&mut a, KeyCode::F(1));
    let h = a.help.as_mut().unwrap();
    assert_eq!(h.context, HelpContext::Survey);
    assert!(h.notice.as_ref().unwrap().contains("Collecting"));
    h.scroll = 5;
    h.filter = "survey".into();
    if let Some(squad_protocol::ContestState::Generic(s)) =
        &mut a.session.snapshot.context.active_contest
    {
        s.status = squad_protocol::Text::new("COMPLETE").unwrap();
    }
    a.expire(Duration::ZERO);
    let h = a.help.as_ref().unwrap();
    assert!(h.notice.as_ref().unwrap().contains("Latest result"));
    assert_eq!(h.scroll, 5);
    assert_eq!(h.filter, "survey");
}

#[test]
fn help_coverage_search_ranks_exact_keys_and_commands() {
    let mut h = HelpState::new(HelpContext::Composer);
    for (query, expected) in [
        ("retry", HelpContext::Retry),
        ("Ctrl+J", HelpContext::Composer),
        ("RETRY", HelpContext::Retry),
        ("cost", HelpContext::Participants),
    ] {
        h.filter = query.into();
        assert_eq!(h.topics().first(), Some(&expected), "{query}");
    }
    h.filter = "budget".into();
    assert!(h.topics().contains(&HelpContext::Participants));
    h.filter = "/answer".into();
    let best = help::topic(h.topics()[0]);
    assert!(
        best.commands
            .iter()
            .any(|(command, _)| command.starts_with("/answer"))
    );
    h.filter = "no-such-help-topic".into();
    h.index_open = true;
    assert!(h.topics().is_empty());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    assert!(text(&terminal).contains("> [Enter] Clear search · Backspace to edit"));
    assert!(!text(&terminal).contains("Enter open topic"));
    h.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(h.filter, "no-such-help-topi");
}

#[test]
fn help_coverage_current_validation_error_outranks_informational_notice() {
    let mut a = app();
    a.notice = Some("Saved Survey result".into());
    assert_eq!(a.help_context(), HelpContext::Composer);
    a.handle(Event::Paste("/not-a-command".into()), Duration::ZERO);
    press(&mut a, KeyCode::Enter);
    assert_eq!(a.help_context(), HelpContext::Error);
}

#[test]
fn help_coverage_human_examples_parse_and_metadata_is_last() {
    use squad_protocol::*;
    for kind in [
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::BassAckwardsPrd,
    ] {
        let p = parser::PendingHuman {
            contest_id: ContestId::new(),
            kind,
            state_version: 3,
            step_id: StepId::new(),
            prompt: "What did you observe · step carefully?".into(),
            items: vec!["Retention".into()],
            choices: vec![],
            outcome_labels: vec!["O1".into()],
            answers: Default::default(),
        };
        let prompt = HelpState::human_prompt(&p);
        let answer = prompt.lines().find(|l| l.starts_with("/answer ")).unwrap();
        assert!(!answer.contains('<'), "{answer}");
        let ctx = parser::ParseContext {
            pending_human: Some(p),
            ..Default::default()
        };
        assert!(
            squad_tui::validation::validate(answer, &Default::default(), &ctx).is_ok(),
            "{kind:?}: {answer}"
        );
        let mut h = HelpState::new(HelpContext::HumanStep);
        h.notice = Some(prompt);
        let mut terminal = Terminal::new(TestBackend::new(120, 80)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
            .unwrap();
        let frame = text(&terminal);
        assert!(frame.find("What did you observe").unwrap() < frame.find("/answer ").unwrap());
        assert!(frame.find("Local keys").unwrap() < frame.rfind(" · step ").unwrap());
    }
}

#[test]
fn help_coverage_error_fix_precedes_diagnostic_and_requires_retry_target() {
    let mut a = app();
    a.session.error_payload = Some(serde_json::from_value(serde_json::json!({
        "code":"PROVIDER_ERROR", "text":"HTTP 500 fixture", "retryable":true, "providerStatus":500
    })).unwrap());
    a.session.last_error = Some("HTTP 500 fixture".into());
    let h = HelpState::from_app(&a, HelpContext::Error);
    let notice = h.notice.unwrap();
    assert!(notice.starts_with("Check model configuration"), "{notice}");
    assert!(notice.ends_with("HTTP 500 fixture"));
    assert!(!notice.contains("then t"));
}

#[test]
fn help_coverage_reader_enter_uses_visible_example_after_leaving_search() {
    let mut a = app();
    let mut h = HelpState::new(HelpContext::Rank);
    h.filter = "error".into();
    h.filtering = true;
    h.index_open = true;
    h.key(&KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    assert!(!h.index_open && !h.filtering);
    a.help = Some(h);
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_none());
    assert!(a.input.text().contains("$rank"));
}

#[test]
fn help_coverage_queued_provider_work_is_healthy_but_final_unknown_cost_is_not() {
    use squad_protocol::*;
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(help_state("COLLECTING"));
    a.session.snapshot.daily_spend.day = "2026-11-29".into();
    a.session.snapshot.daily_spend.unknown_calls = 1;
    let work = WorkId::new();
    a.session.snapshot.events.push(help_event(
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: Target::Member("alice".parse().unwrap()),
            context_id: ContextId("member:alice".into()),
            attempt: 1,
            status: WorkStatus::Queued,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        1,
    ));
    assert_eq!(a.help_context(), HelpContext::Survey);
    let record: UsageRecord = serde_json::from_value(serde_json::json!({
        "workId": work, "attempt":1, "target":Target::Member("alice".parse().unwrap()),
        "contextId":"member:alice", "model":"fixture/alice", "startedAt":"2026-11-29T00:00:00Z",
        "endedAt":"2026-11-29T00:00:01Z", "outcome":"completed", "usage":null,
        "responseModel":null, "day":"2026-11-29"
    }))
    .unwrap();
    a.session
        .snapshot
        .events
        .push(help_event(EnvelopePayload::UsageRecord(record.clone()), 2));
    assert_eq!(a.help_context(), HelpContext::Error);
    let mut settled = record;
    settled.usage = Some(Usage {
        input_tokens: 1,
        output_tokens: 1,
        cost_usd: Some(0.01),
    });
    a.session
        .snapshot
        .events
        .push(help_event(EnvelopePayload::UsageRecord(settled), 3));
    assert_eq!(a.help_context(), HelpContext::Survey);
}

#[test]
fn help_coverage_command_query_edits_immediately_with_backspace() {
    let mut a = app();
    let _ = a
        .input
        .apply(EditorAction::Insert("/help no-such-topic".into()));
    press(&mut a, KeyCode::Enter);
    assert_eq!(a.help.as_ref().unwrap().filter, "no-such-topic");
    press(&mut a, KeyCode::Backspace);
    assert_eq!(a.help.as_ref().unwrap().filter, "no-such-topi");
    press(&mut a, KeyCode::Char('c'));
    assert_eq!(a.help.as_ref().unwrap().filter, "no-such-topic");
    assert!(a.input.text().is_empty());
}

#[test]
fn help_coverage_help_controls_globals_never_insert_a_hidden_example() {
    let mut a = app();
    a.help = Some(HelpState::new(HelpContext::Rank));
    press(&mut a, KeyCode::Char('g'));
    assert!(a.help.as_ref().unwrap().globals);
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_some(), "Enter in global keys must keep help open");
    assert!(a.input.text().is_empty());
    press(&mut a, KeyCode::Tab);
    press(&mut a, KeyCode::Enter);
    assert!(!a.help.as_ref().unwrap().globals);
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::Rank);
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_none() && a.input.text().contains("$rank"));
}

#[test]
fn help_coverage_help_controls_filter_footer_only_offers_working_keys() {
    let mut h = HelpState::new(HelpContext::Rank);
    h.key(&KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::widgets::help::render(&h, f.area(), f.buffer_mut()))
        .unwrap();
    let footer: String = terminal.backend().buffer().content[22 * 80..23 * 80]
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(!footer.contains("g globals"), "{footer}");
    assert!(footer.contains("Backspace edit") && footer.contains("Enter open topic"));
    h.key(&KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
    assert_eq!(h.filter, "g");
    assert!(!h.globals);
}

#[test]
fn sessions_reference_teaches_open_switch_and_back() {
    let topic = help::topic(HelpContext::Sessions);
    for phrase in [
        "/sessions",
        "Ctrl+P",
        "Enter switches",
        "Esc / q close",
        "/stop",
    ] {
        assert!(topic.summary.contains(phrase), "{phrase}");
    }
    let mut app = app();
    app.handle(Event::Paste("/sessions".into()), Duration::ZERO);
    assert!(app.preview.is_ok());
    app.submit();
    assert!(app.session_picker.is_some() && app.pending.is_none());
}

#[test]
fn startup_teaches_ping_recovery_and_free_notice() {
    let topic = squad_tui::help::topic(squad_tui::help::HelpContext::Startup);
    for text in ["/ping", "Retry", "quit", "Free", "Rate limits"] {
        assert!(topic.summary.contains(text), "{text}");
    }
}

#[test]
fn help_coverage_guided_screens_return_from_help() {
    use squad_tui::guided::{Door, Screen};
    for screen in [
        Screen::Start,
        Screen::Modes(Door::Build),
        Screen::Modes(Door::Break),
        Screen::Input(Door::Build, "$tournament".into()),
        Screen::Participants(Door::Build, "$tournament".into(), "A plan".into()),
        Screen::Offer,
    ] {
        let mut app = app();
        app.guided.screen = Some(screen.clone());
        assert_eq!(app.help_context(), HelpContext::GuidedMenus);
        let specific = help::surface_context(&app, app.help_context());
        assert_ne!(specific, HelpContext::GuidedMenus);
        press(&mut app, KeyCode::F(1));
        assert_eq!(app.guided.screen.as_ref(), Some(&screen));
        assert_eq!(app.help.as_ref().unwrap().context, HelpContext::GuidedMenus);
        assert_eq!(app.help.as_ref().unwrap().display_context(), specific);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                squad_tui::widgets::help::render(
                    app.help.as_ref().unwrap(),
                    f.area(),
                    f.buffer_mut(),
                )
            })
            .unwrap();
        assert!(text(&terminal).contains(help::topic(specific).title));
        press(&mut app, KeyCode::Esc);
        assert!(app.help.is_none());
        assert_eq!(app.guided.screen.as_ref(), Some(&screen));
        assert!(app.pending.is_none());
    }
}

#[test]
fn help_coverage_nancy_is_distinct_from_blow_it_up_and_lists_rounds() {
    let help = help::topic(HelpContext::NegativeNancy);
    assert!(help.summary.contains("--rounds 1..5"));
    assert!(help.summary.contains("Blow It Up"));
    assert!(
        help.commands
            .iter()
            .any(|(command, _)| command.contains("$negative_nancy"))
    );
    let ctx = squad_protocol::parser::ParseContext {
        roster: ["alpha", "beta", "gamma"]
            .map(|n| n.parse().unwrap())
            .to_vec(),
        ..Default::default()
    };
    for (command, _) in help.commands {
        if command.contains("$negative_nancy") {
            assert!(squad_protocol::parse(command, &Default::default(), &ctx).is_ok());
        }
    }
}

#[test]
fn theme_help_teaches_preview_keep_and_restore() {
    let reference = help::reference(HelpContext::Commands, &Default::default());
    for label in ["/theme", "Up/Down preview", "Enter keep", "Esc restore"] {
        assert!(reference.contains(label), "missing {label}: {reference}");
    }
    let mut a = app();
    a.handle(Event::Paste("/theme".into()), Duration::ZERO);
    press(&mut a, KeyCode::Enter);
    assert!(a.theme_picker.is_some());
    assert!(a.pending.is_none());
    press(&mut a, KeyCode::F(1));
    assert!(a.help.is_some());
}

#[test]
fn lifecycle_registry_is_specific_exhaustive_and_used_by_f1() {
    let phases = help::states::mode_phases();
    let mut seen = std::collections::BTreeSet::new();
    let mut modes = std::collections::BTreeSet::new();
    for phase in phases {
        assert!(seen.insert((help::topic(phase.context).id, phase.wire.clone())));
        modes.insert(help::topic(phase.context).id);
        assert!(!phase.answer.is_empty(), "missing phase help: {phase:?}");
        assert!(help::costs::is_mode(phase.context));
        let routed = help::states::phase_help(phase.context, &phase.wire).unwrap();
        assert_eq!(routed.answer, phase.answer);
        assert!(help::topic(phase.context).summary.contains("Choose it"));
        assert!(!phase.label.contains('_'));
        let mut a = app();
        a.focus_input = true;
        a.session.last_error = Some("Previous stage error".into());
        a.session.snapshot.context.active_contest = Some(squad_protocol::ContestState::Generic(
            squad_protocol::GenericContestState {
                contest_id: squad_protocol::ContestId::new(),
                kind: serde_json::from_value(serde_json::json!(help::topic(phase.context).id))
                    .unwrap(),
                state_version: 1,
                status: squad_protocol::Text::new(&phase.wire).unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            },
        ));
        let running = squad_tui::widgets::contest_status::outcome(
            a.session.snapshot.context.active_contest.as_ref().unwrap(),
        ) == squad_tui::widgets::contest_status::RunOutcome::Running;
        if !running {
            a.focus_input = false;
            a.session.last_error = None;
        }
        assert_eq!(a.help_context(), phase.context, "{phase:?}");
        press(&mut a, KeyCode::F(1));
        let h = a.help.as_ref().unwrap();
        assert_eq!(h.context, phase.context);
        let notice = h.notice.as_deref().unwrap();
        if running {
            let normalized = phase.wire.replace('_', "").to_ascii_lowercase();
            if matches!(
                normalized.as_str(),
                "waitingforplan" | "awaitinghuman" | "waitingforhuman" | "humanreview"
            ) {
                assert!(
                    notice.starts_with("Waiting for you:"),
                    "{phase:?}: {notice}"
                );
            } else {
                assert!(notice.starts_with("Now running:"), "{phase:?}: {notice}");
                assert!(notice.contains("Next:"), "{phase:?}: {notice}");
            }
            assert!(notice.contains(phase.answer), "{phase:?}: {notice}");
        } else {
            assert!(notice.contains("Latest result:"), "{phase:?}: {notice}");
        }
    }
    assert_eq!(modes.len(), 19);
}

#[test]
fn human_waiting_without_typed_continuation_agrees_on_screen_help_and_default() {
    use squad_tui::session::{ContestView, LifecycleStatus};
    let mut checked = Vec::new();
    for phase in help::states::mode_phases() {
        if !matches!(
            phase.wire.replace('_', "").to_ascii_lowercase().as_str(),
            "waitingforplan" | "awaitinghuman" | "waitingforhuman" | "humanreview"
        ) {
            continue;
        }
        checked.push(help::topic(phase.context).id);
        let mut a = app();
        a.guided.screen = None;
        a.focus_input = true;
        let id = squad_protocol::ContestId::new();
        let state = squad_protocol::ContestState::Generic(squad_protocol::GenericContestState {
            contest_id: id,
            kind: serde_json::from_value(serde_json::json!(help::topic(phase.context).id)).unwrap(),
            state_version: 1,
            status: squad_protocol::Text::new(&phase.wire).unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        });
        a.session.snapshot.context.active_contest = Some(state.clone());
        a.session.contests.insert(
            id,
            ContestView {
                state: Some(state),
                ..Default::default()
            },
        );
        let lifecycle = a.session.latest_lifecycle().unwrap();
        assert_eq!(lifecycle.status, LifecycleStatus::HumanWaiting, "{phase:?}");
        assert!(lifecycle.context_line().starts_with("Waiting for you:"));
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let frame = text(&terminal);
        assert!(frame.contains("waiting for you"), "{phase:?}: {frame}");
        assert!(
            frame.contains("recommended") && frame.contains("/stop"),
            "{phase:?}: {frame}"
        );
        assert!(!frame.contains("Choose participants"), "{phase:?}: {frame}");
        press(&mut a, KeyCode::F(1));
        let notice = a.help.as_ref().unwrap().notice.as_deref().unwrap();
        assert!(
            notice.starts_with("Waiting for you:"),
            "{phase:?}: {notice}"
        );
        assert!(notice.contains(phase.answer));
        assert!(!notice.contains("Enter waits"));
        press(&mut a, KeyCode::Esc);
        // Missing review data cannot silently accept a plan or authorize more work.
        let default = squad_tui::pause::continuation(&a.session.snapshot.context).unwrap();
        assert_eq!(default.command, "/stop");
    }
    assert_eq!(
        checked,
        ["census", "readback", "debug", "bass_ackwards_prd"]
    );
}

#[test]
fn every_refusal_has_a_specific_repair() {
    let source = include_str!("../../squad-protocol/src/errors.rs");
    let variants: Vec<_> = source
        .lines()
        .filter_map(|line| {
            let name = line.trim().strip_suffix(',')?;
            name.chars()
                .all(|c| c.is_ascii_uppercase() || c == '_')
                .then_some(name)
        })
        .collect();
    assert_eq!(variants.len(), help::recovery::ERRORS.len());
    for code in help::recovery::ERRORS {
        let wire = serde_json::to_value(code).unwrap();
        assert!(variants.contains(&wire.as_str().unwrap()));
        let repair = help::recovery::repair(*code);
        assert!(
            repair.len() > 40 && !repair.contains("error code"),
            "{code:?}"
        );
    }
}

#[test]
fn mode_prices_are_exact_observations_from_the_cost_study() {
    let study = include_str!("../../../docs/costs.md");
    for &context in HelpContext::ALL {
        if !help::costs::is_mode(context) {
            continue;
        }
        if let Some(amount) = help::costs::paid_observation(context) {
            assert!(study.contains(amount), "{context:?}: {amount}");
        } else {
            assert_eq!(context, HelpContext::NegativeNancy);
        }
        let reference = help::reference(context, &Default::default());
        for phrase in [
            "Free models:",
            "Paid models:",
            "historical",
            "session limit",
            "If this went wrong",
            "Related:",
        ] {
            assert!(reference.contains(phrase), "{context:?}: {phrase}");
        }
    }
}

#[test]
fn back_restores_reader_position_query_and_dynamic_answer() {
    let mut h = HelpState::new(HelpContext::Rank);
    h.scroll = 7;
    h.notice = Some("Your original answer".into());
    h.filter = "forecast".into();
    h.selected = 0;
    h.index_open = true;
    h.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(h.context, HelpContext::Forecast);
    assert!(h.notice.is_none());
    h.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(h.context, HelpContext::Rank);
    assert_eq!(h.scroll, 7);
    assert_eq!(h.filter, "forecast");
    assert_eq!(h.notice.as_deref(), Some("Your original answer"));
    assert!(h.index_open);
}

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;

#[tokio::test]
async fn every_starter_runs_to_completion_against_the_offline_fixture() {
    use squad_agents::openrouter::OpenRouterClient;
    use squad_core::room::RoomHandle;
    use squad_protocol::*;
    use std::collections::BTreeMap;

    for &context in HelpContext::ALL {
        if !help::costs::is_mode(context) {
            continue;
        }
        // Exercise every insertable spelling, including aliases.
        for &(command, _) in help::topic(context)
            .commands
            .iter()
            .filter(|(c, _)| c.starts_with('@'))
        {
            let root = tempfile::tempdir().unwrap();
            let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
            let options = config::LoadOptions {
                env_file: None,
                data_dir: Some(root.path().join("data")),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            };
            let mut config = SquadConfig::load_with_env(
                &options,
                &BTreeMap::from([
                    ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                    ("SQUAD_ROUNDS".into(), "1".into()),
                ]),
            )
            .unwrap();
            config.agents = (0..6)
                .map(|i| config::AgentConfig {
                    nick: format!("member{i}").parse().unwrap(),
                    model: format!("fixture/member{i}"),
                    persona: String::new(),
                    reasoning_effort: None,
                })
                .collect();
            config.judge.model = "fixture/judge".into();
            config.budget.daily_max_usd = 200.;
            config.budget.debate_confirm_usd = 100.;
            let room = RoomHandle::open_with_client(
                config.clone(),
                "main",
                OpenMode::Interactive,
                OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
            )
            .await
            .unwrap();
            let ctx = parser::ParseContext {
                roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
                vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
                ..Default::default()
            };
            let meta = Default::default();
            let parsed = parse(command, &meta, &ctx).unwrap();
            let result = room
                .submit(
                    Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true)
                        .unwrap(),
                )
                .await;
            assert!(
                matches!(result, RequestResult::Accepted { .. }),
                "{context:?}: {command}: {result:?}"
            );
            let db = squad_store::open(config.data_dir.join("squad.db")).unwrap();
            squad_test_support::timeout(
                Duration::from_secs(90),
                "help starter completion",
                async {
                    loop {
                        let (ended, raw): (bool, String) = db.query_row(
                        "SELECT active=0,state_json FROM contests ORDER BY rowid DESC LIMIT 1", [],
                        |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
                        let state: serde_json::Value = serde_json::from_str(&raw).unwrap();
                        if ended {
                            let status = state["state"]
                                .as_str()
                                .or_else(|| state["status"].as_str())
                                .unwrap();
                            assert!(
                                matches!(status, "COMPLETE" | "COMPLETED"),
                                "{command}: {raw}; work: {:?}; recent events: {:?}",
                                db.prepare("SELECT kind,status,error_json FROM work ORDER BY rowid DESC LIMIT 16").unwrap().query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<String>>(2)?))).unwrap().collect::<Result<Vec<_>,_>>().unwrap(),
                                db.prepare("SELECT kind,substr(payload,1,4000) FROM events ORDER BY seq DESC LIMIT 12").unwrap().query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).unwrap().collect::<Result<Vec<_>,_>>().unwrap()
                            );
                            break;
                        }
                        if let Some(ContestState::Selection(selection)) =
                            room.state().await.active_contest
                            && selection.state == ContestSelectionStatus::AwaitingPick
                        {
                            let receipt = room
                                .submit(Request::ContestPick {
                                    request_id: EventId::new(),
                                    contest_id: selection.contest_id,
                                    nicks: (0..selection.required_picks)
                                        .map(|i| format!("member{i}").parse().unwrap())
                                        .collect(),
                                })
                                .await;
                            assert!(
                                matches!(receipt, RequestResult::Accepted { .. }),
                                "{receipt:?}"
                            );
                        }
                        if state["status"] == "WAITING_FOR_PLAN" {
                            let receipt = room
                                .submit(Request::CensusContinue {
                                    request_id: EventId::new(),
                                    contest_id: serde_json::from_value(state["contestId"].clone())
                                        .unwrap(),
                                    expected_state_version: state["stateVersion"].as_u64().unwrap(),
                                    plan_event_id: None,
                                    replacement_text: None,
                                })
                                .await;
                            assert!(
                                matches!(receipt, RequestResult::Accepted { .. }),
                                "{receipt:?}"
                            );
                        }
                        if let Some(pending) =
                            squad_store::contest_steps::pending_human(&db).unwrap()
                        {
                            let text = (context == HelpContext::Debugging)
                                .then(|| "O1 resolver returned no address".into());
                            let receipt = room
                                .submit(Request::HumanAnswer {
                                    request_id: EventId::new(),
                                    contest_id: pending.contest_id,
                                    expected_state_version: pending.state_version,
                                    text,
                                })
                                .await;
                            assert!(
                                matches!(receipt, RequestResult::Accepted { .. }),
                                "{receipt:?}"
                            );
                        }
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                },
            )
            .await
            .unwrap_or_else(|error| panic!("{command}: {error}"));
            let failures: Vec<String> = db
                .prepare("SELECT error_json FROM work WHERE error_json IS NOT NULL")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            assert!(failures.is_empty(), "{command}: {failures:?}");
            room.shutdown().await.unwrap();
        }
    }
}

#[test]
fn representative_help_frames_answer_before_the_fold() {
    let cases = [
        HelpContext::Composer,
        HelpContext::Confirm,
        HelpContext::ExportPath,
        HelpContext::HumanStep,
        HelpContext::GuidedStart,
        HelpContext::ModelPicker,
        HelpContext::FollowupConfirm,
        HelpContext::Participants,
        HelpContext::GuidedMaterial,
        HelpContext::ResultMenu,
        HelpContext::Tournament,
        HelpContext::NegativeNancy,
        HelpContext::Error,
    ];
    for context in cases {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let reader = if context == HelpContext::HumanStep {
            let mut a = app();
            a.session.snapshot.context.pending_human = Some(squad_protocol::parser::PendingHuman {
                contest_id: "01900000-0000-7000-8000-000000000001".parse().unwrap(),
                kind: squad_protocol::ContestKind::Readback,
                state_version: 1,
                step_id: "01900000-0000-7000-8000-000000000002".parse().unwrap(),
                prompt: "How long should records be kept?".into(),
                items: vec!["Retention".into()],
                choices: vec![],
                outcome_labels: vec![],
                answers: Default::default(),
            });
            HelpState::from_app(&a, context)
        } else {
            HelpState::new(context)
        };
        terminal
            .draw(|f| squad_tui::widgets::help::render(&reader, f.area(), f.buffer_mut()))
            .unwrap();
        let frame = text(&terminal);
        assert!(frame.contains("What can I do here?"));
        assert!(
            frame.contains(
                help::topic(context)
                    .summary
                    .split_whitespace()
                    .next()
                    .unwrap()
            )
        );
        assert!(frame.contains("Esc") && frame.contains("Tab index"));
        let prose = (0..24)
            .map(|y| {
                (2..78)
                    .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" ");
        let prose = prose.split_whitespace().collect::<Vec<_>>().join(" ");
        if context == HelpContext::GuidedStart {
            assert!(prose.contains("A PRD is a product requirements document"));
        }
        if context == HelpContext::ModelPicker {
            assert!(prose.contains("Proven passed the full recorded model check"));
            assert!(prose.contains("Ready passed a short ranking check"));
            assert!(help::topic(context).tips.iter().any(|tip| {
                tip.contains("SQUAD_MODEL_<NICK>=<OpenRouter model ID>")
                    && tip.contains("only the members you list")
            }));
        }
        if context == HelpContext::FollowupConfirm {
            assert!(prose.contains("Decide whether to run this follow-up"));
            assert!(prose.contains("Y explicitly approves"));
        }
        if context == HelpContext::Participants {
            assert!(prose.contains("FREE models cost $0"));
            assert!(prose.contains("The session limit is this session’s spending budget"));
        }
        if let Some(directory) = std::env::var_os("SQUAD_HELP_CAPTURE_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            let buffer = terminal.backend().buffer();
            let rows: Vec<String> = (0..24)
                .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect())
                .collect();
            std::fs::write(
                directory.join(format!("80x24-{}.txt", help::topic(context).id)),
                rows.join("\n") + "\n",
            )
            .unwrap();
        }
    }
}

#[test]
fn back_after_index_navigation_restores_the_original_reader_scroll() {
    let mut h = HelpState::new(HelpContext::Rank);
    h.scroll = 12;
    h.notice = Some("Retained dynamic answer".into());
    for code in [KeyCode::Tab, KeyCode::Down, KeyCode::Enter] {
        h.key(&KeyEvent::new(code, KeyModifiers::NONE));
    }
    assert_ne!(h.context, HelpContext::Rank);
    h.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(h.context, HelpContext::Rank);
    assert_eq!(h.scroll, 12);
    assert!(!h.index_open);
    assert_eq!(h.notice.as_deref(), Some("Retained dynamic answer"));
}

#[test]
fn documented_nancy_round_bounds_and_author_flag_parse() {
    let ctx = squad_protocol::parser::ParseContext {
        roster: ["alpha", "beta", "gamma"]
            .map(|s| s.parse().unwrap())
            .to_vec(),
        ..Default::default()
    };
    for rounds in 0..=6 {
        let command = format!(
            "@all $negative_nancy --rounds {rounds} --author alpha Review the rollout plan"
        );
        assert_eq!(
            squad_protocol::parse(&command, &Default::default(), &ctx).is_ok(),
            (1..=5).contains(&rounds),
            "{command}"
        );
    }
    let summary = help::topic(HelpContext::NegativeNancy).summary;
    assert!(
        summary.contains("--rounds 1..5")
            && summary.contains("default 3")
            && summary.contains("--author nick")
    );
}

#[test]
fn every_displayed_room_command_example_parses_in_its_state() {
    use squad_protocol::*;
    for &context in HelpContext::ALL {
        for &(command, _) in help::topic(context).commands {
            if !command.starts_with('/') {
                continue;
            }
            let mut a = app();
            a.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
                .map(|s| s.parse().unwrap())
                .to_vec();
            if context == HelpContext::HumanStep {
                a.session.snapshot.context.pending_human = Some(parser::PendingHuman {
                    contest_id: ContestId::new(),
                    kind: ContestKind::BassAckwardsPrd,
                    state_version: 1,
                    step_id: StepId::new(),
                    prompt: "Review the requirements".into(),
                    items: vec![],
                    choices: vec![],
                    outcome_labels: vec![],
                    answers: Default::default(),
                });
            }
            let command = command.replace(
                "<your observation or decision>",
                "Keep the existing constraints",
            );
            a.handle(Event::Paste(command.clone()), Duration::ZERO);
            a.refresh_preview();
            assert!(a.preview.is_ok(), "{context:?}: {command}: {:?}", a.preview);
        }
    }
}

#[test]
fn checked_in_audit_covers_the_runtime_help_inventory() {
    let output = std::process::Command::new("python3")
        .args(["docs/help/audit.py", "--check"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("python3 is required for code-derived help discovery");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let contracts: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../docs/help/state-contracts.json")).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for contract in &contracts {
        let key = contract["key"].as_str().unwrap();
        assert!(seen.insert(key), "duplicate audited contract: {key}");
        let state = contract["state"].as_str().unwrap();
        let parts: Vec<_> = state.split('/').collect();
        let normalized = |s: &str| s.replace('_', "").to_lowercase();
        match parts[0] {
            "surface" => {
                let context = *HelpContext::ALL
                    .iter()
                    .find(|context| format!("{context:?}") == parts[1])
                    .expect("audited surface must route to a topic");
                if context == HelpContext::ThemePicker {
                    let mut a = app();
                    a.open_themes();
                    press(&mut a, KeyCode::Down);
                    let selected = a.theme_picker.as_ref().unwrap().menu.selected;
                    let preview = a.theme.name().to_owned();
                    press(&mut a, KeyCode::F(1));
                    assert_eq!(
                        a.help
                            .as_ref()
                            .expect("theme picker F1 must open help")
                            .display_context(),
                        context,
                        "Theme picker F1 must open its own answer; excluded owner hook still opens generic Commands help"
                    );
                    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
                    terminal
                        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
                        .unwrap();
                    assert!(
                        text(&terminal).contains("What can I do here?"),
                        "theme preview must not paint over help"
                    );
                    let area = ratatui::layout::Rect::new(0, 0, 80, 24);
                    let mut expected = ratatui::buffer::Buffer::empty(area);
                    squad_tui::widgets::help::render_themed(
                        a.help.as_ref().unwrap(),
                        area,
                        &mut expected,
                        &a.theme,
                    );
                    let modal = squad_tui::widgets::help::modal_rect(area).unwrap();
                    for y in modal.top()..modal.bottom() {
                        for x in modal.left()..modal.right() {
                            assert_eq!(
                                terminal.backend().buffer()[(x, y)].symbol(),
                                expected[(x, y)].symbol(),
                                "layout lane: theme must not paint over help at {x},{y}"
                            );
                        }
                    }
                    press(&mut a, KeyCode::Esc);
                    assert_eq!(
                        a.theme.name(),
                        preview,
                        "help must retain the previewed theme"
                    );
                    assert_eq!(
                        a.theme_picker.as_ref().map(|picker| picker.menu.selected),
                        Some(selected),
                        "help must retain the selected theme"
                    );
                    assert!(
                        a.theme_picker.is_some(),
                        "theme picker must retain its preview and selection across help"
                    );
                }
                let reader = HelpState::new(context);
                assert_eq!(reader.display_context(), context);
                assert!(!help::topic(context).summary.is_empty());
            }
            "phase" => {
                let phase = help::states::mode_phases()
                    .iter()
                    .find(|phase| {
                        format!("{:?}", phase.context) == parts[1]
                            && normalized(&phase.wire) == normalized(parts[2])
                    })
                    .expect("audited phase must have a specific runtime answer");
                assert_eq!(
                    help::states::phase_help(phase.context, &phase.wire)
                        .unwrap()
                        .answer,
                    phase.answer
                );
            }
            "selection" => assert!(
                help::states::selection_phases()
                    .iter()
                    .any(|phase| normalized(&phase.wire) == normalized(parts[1]))
            ),
            "refusal" => {
                let code: squad_protocol::ErrorCode =
                    serde_json::from_value(serde_json::json!(parts[1]))
                        .expect("audited refusal code");
                let mut a = app();
                a.session.error_payload = Some(squad_core::router::error(code, "Fixture refusal"));
                a.expire(Duration::ZERO);
                press(&mut a, KeyCode::F(1));
                assert!(
                    a.help
                        .as_ref()
                        .unwrap()
                        .notice
                        .as_deref()
                        .unwrap()
                        .contains(help::recovery::repair(code)),
                    "{key}"
                );
            }
            "recovery" => {
                let state = *help::DeadEnd::ALL
                    .iter()
                    .find(|state| format!("{state:?}") == parts[1])
                    .expect("audited recovery");
                let line = help::next_action_line(state);
                assert!(line.contains("Ctrl+C") && line.contains("help"), "{key}");
            }
            "ping-failure" | "readiness" => audited_picker_cause(parts[0], parts[1]),
            "menu-action" => {
                let action = *help::menus::ACTIONS
                    .iter()
                    .find(|action| format!("{action:?}") == parts[1])
                    .expect("audited menu action needs a plain name");
                let label = help::menus::action_label(action);
                assert!(!label.contains('_') && !label.starts_with('$'));
                assert!(
                    help::reference(HelpContext::ResultMenu, &Default::default()).contains(label)
                );
            }
            "detail" => assert!(
                help::details::all().iter().any(|detail| detail.id == state),
                "missing specific detail: {key}"
            ),
            "setup" => assert!(
                help::setup::repair(contract["cause"].as_str().unwrap()).is_some(),
                "missing setup cause repair: {key}"
            ),
            "mcp" => assert!(
                help::mcp::repair(contract["cause"].as_str().unwrap()).is_some(),
                "missing MCP cause repair: {key}"
            ),
            "terminal" | "terminal-call" => {
                let reason = parts.last().unwrap();
                if reason.contains(' ') {
                    let explanation = help::recovery::terminal_explanation("Fixture runtime cause");
                    assert!(
                        explanation.contains("Fixture runtime cause")
                            && explanation.contains("Ctrl+C")
                    );
                } else {
                    assert!(
                        help::recovery::terminal_repair(reason).is_some(),
                        "missing terminal repair: {key}"
                    );
                }
            }
            _ => panic!("audit has an untested category: {key}"),
        }
    }
    for &context in HelpContext::ALL {
        assert!(seen.contains(format!("surface/{context:?}").as_str()));
    }
    for detail in help::details::all() {
        assert!(seen.contains(detail.id.as_str()));
    }
}

#[test]
fn detail_states_have_specific_explanations_in_their_help_contexts() {
    let mut seen = std::collections::BTreeSet::new();
    for state in help::details::all() {
        assert!(
            seen.insert(&state.id),
            "duplicate detail state: {}",
            state.id
        );
        assert!(!state.contexts.is_empty());
        assert!(state.answer.len() > 40, "{}", state.id);
        assert!(!state.title.contains('_'));
        for &context in state.contexts {
            assert!(
                help::reference(context, &Default::default()).contains(state.answer),
                "{}: {context:?}",
                state.id
            );
            let mut search = HelpState::new(context);
            search.filter = state.answer.into();
            assert!(
                search.topics().contains(&context),
                "unsearchable detail: {}",
                state.id
            );
        }
    }
}

#[test]
fn focused_member_f1_opens_on_the_actual_presence_answer() {
    use squad_protocol::*;
    for status in [
        PresenceStatus::Idle,
        PresenceStatus::Thinking,
        PresenceStatus::Streaming,
        PresenceStatus::Error,
        PresenceStatus::Offline,
    ] {
        let mut a = app();
        a.participant_details = true;
        a.session.snapshot.participants.push(Presence {
            nick: "alpha".parse().unwrap(),
            status: status.clone(),
            work_id: None,
            queue_depth: 0,
            error_code: None,
            observed_at: "2026-11-29T00:00:00Z".parse().unwrap(),
        });
        press(&mut a, KeyCode::F(1));
        let h = a.help.as_ref().unwrap();
        let wire = serde_json::to_value(status).unwrap();
        let expected = help::details::all()
            .iter()
            .find(|row| {
                row.id.starts_with("detail/PresenceStatus/") && row.wire == wire.as_str().unwrap()
            })
            .unwrap();
        assert!(h.notice.as_deref().unwrap().starts_with(&expected.title));
        assert!(h.notice.as_deref().unwrap().contains(expected.answer));
        press(&mut a, KeyCode::Esc);
        assert!(a.participant_details);
    }
}

#[test]
fn dynamic_terminal_cause_is_preserved_with_a_repair_and_exit() {
    let answer = help::recovery::terminal_explanation("The author could not finish the rewrite.");
    assert!(answer.contains("The author could not finish the rewrite."));
    assert!(answer.contains("/save") && answer.contains("Ctrl+C"));
    let answer = help::recovery::terminal_explanation("new_terminal_cause");
    assert!(answer.contains("new terminal cause") && !answer.contains("new_terminal_cause"));
}

#[test]
fn admission_wait_help_has_only_wait_controls_and_refreshes_when_the_request_settles() {
    let mut a = app();
    a.awaiting_ack = true;
    press(&mut a, KeyCode::F(1));
    let mut reader = a.help.take().unwrap();
    assert_eq!(reader.display_context(), HelpContext::AdmissionWaiting);
    let topic = help::topic(reader.display_context());
    assert!(topic.summary.contains("waiting"));
    assert!(
        topic
            .keys
            .iter()
            .all(
                |(key, _)| help::bindings::parse(key).is_some_and(|binding| matches!(
                    binding.action,
                    help::bindings::Action::Help | help::bindings::Action::Quit
                ))
            )
    );
    a.awaiting_ack = false;
    assert!(reader.refresh(&a, HelpContext::Composer));
    assert_eq!(reader.display_context(), HelpContext::Composer);
    a.help = Some(reader);
    press(&mut a, KeyCode::Esc);
    assert!(a.help.is_none() && a.pending.is_none());
}

#[test]
fn retained_result_reader_f1_explains_reading_and_preserves_its_scroll() {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    let mut a = app();
    a.now_what.menu = Some(Menu::new(
        vec!["Retained result".into()],
        vec![OptionRow {
            key: 'q',
            label: "Back to room".into(),
            compact_label: None,
            description: String::new(),
            price: None,
            action: Action::Leave,
        }],
        0,
    ));
    a.now_what.reading = true;
    a.now_what.read_scroll = 37;
    press(&mut a, KeyCode::F(1));
    assert_eq!(
        a.help.as_ref().unwrap().display_context(),
        HelpContext::ResultReader
    );
    let summary = help::topic(HelpContext::ResultReader).summary;
    assert!(summary.contains("scroll") && summary.contains("same options"));
    press(&mut a, KeyCode::Down);
    press(&mut a, KeyCode::Esc);
    assert!(a.now_what.reading && a.now_what.menu.is_some());
    assert_eq!(a.now_what.read_scroll, 37);
    assert!(a.pending.is_none());
}

#[test]
fn setup_help_does_not_advertise_prompt_insertion_and_keeps_browsed_answers() {
    let mut reader = HelpState::read_only(HelpContext::KeyCheck);
    reader.notice = Some("The key check is running".into());
    reader.filter = "tournament".into();
    reader.filtering = true;
    reader.index_open = true;
    reader.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(reader.context, HelpContext::Tournament);
    assert!(reader.example().is_none());
    reader.set_origin_notice("The key was rejected. Close help to edit it.".into());
    assert!(
        reader.notice.is_none(),
        "completion must not replace the browsed topic"
    );
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::widgets::help::render(&reader, frame.area(), frame.buffer_mut()))
        .unwrap();
    assert!(!text(&terminal).contains("Enter insert example"));
    reader.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(reader.context, HelpContext::KeyCheck);
    assert_eq!(
        reader.notice.as_deref(),
        Some("The key was rejected. Close help to edit it.")
    );
    assert!(
        HelpState::new(HelpContext::Tournament).example().is_some(),
        "room prompt insertion must remain available"
    );
}

#[test]
fn examples_wait_for_an_available_room_prompt_instead_of_changing_a_hidden_draft() {
    use squad_tui::guided::Screen;
    let mut a = app();
    a.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
        .map(|name| name.parse().unwrap())
        .to_vec();
    a.guided.screen = Some(Screen::Start);
    press(&mut a, KeyCode::F(1));
    a.help.as_mut().unwrap().paste("tournament");
    press(&mut a, KeyCode::Enter);
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::Tournament);
    assert!(a.help.as_ref().unwrap().example().is_none());
    let draft = a.input.text().to_owned();
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_some() && a.pending.is_none());
    assert_eq!(a.input.text(), draft);
    assert_eq!(a.guided.screen, Some(Screen::Start));
    a.guided.screen = None;
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
        .unwrap();
    assert!(a.help.as_ref().unwrap().example().is_some());
    press(&mut a, KeyCode::Enter);
    assert!(a.help.is_none() && a.pending.is_none());
    assert!(a.input.text().contains("$tournament") && a.preview.is_ok());
}

#[test]
fn followup_approval_help_projects_the_actual_menu_instead_of_core_preview_keys() {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    let mut a = app();
    let mut menu = Menu::new(
        vec![
            "Using the saved plan".into(),
            "Follow-up worst case: fixture $0.25".into(),
        ],
        vec![
            OptionRow {
                key: 'y',
                label: "Run this step".into(),
                compact_label: None,
                description: String::new(),
                price: Some("fixture $0.25".into()),
                action: Action::Nancy,
            },
            OptionRow {
                key: 'q',
                label: "Back to my result".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: Action::Back,
            },
        ],
        1,
    );
    menu.selected = 1;
    a.now_what.menu = Some(menu);
    a.now_what.confirmation = Some(Action::Nancy);
    press(&mut a, KeyCode::F(1));
    let reader = a.help.as_ref().unwrap();
    assert_eq!(reader.display_context(), HelpContext::FollowupConfirm);
    let notice = reader.notice.as_deref().unwrap();
    assert!(notice.contains("Using the saved plan") && notice.contains("fixture $0.25"));
    assert!(notice.contains("Run Negative Nancy"));
    assert!(notice.contains("> Enter / q: Back to my result"));
    assert!(
        !help::topic(HelpContext::FollowupConfirm)
            .keys
            .iter()
            .any(|(key, _)| *key == "n")
    );
    press(&mut a, KeyCode::Esc);
    assert_eq!(a.now_what.confirmation, Some(Action::Nancy));
    assert_eq!(a.now_what.menu.as_ref().unwrap().selected, 1);
    assert!(a.pending.is_none());
}

#[test]
fn result_help_names_the_live_options_prices_default_and_unavailable_cause() {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    let mut a = app();
    let mut menu = Menu::new(
        vec!["The review ended without a readable report".into()],
        vec![
            OptionRow {
                key: 'v',
                label: "Read the result".into(),
                compact_label: None,
                description: String::new(),
                price: Some("free".into()),
                action: Action::Read,
            },
            OptionRow {
                key: 'q',
                label: "Back to the room".into(),
                compact_label: None,
                description: String::new(),
                price: Some("free".into()),
                action: Action::Leave,
            },
        ],
        1,
    );
    menu.selected = 1;
    menu.unavailable.insert(
        0,
        "No readable result was retained. Start a new task or leave.".into(),
    );
    a.now_what.menu = Some(menu);
    press(&mut a, KeyCode::F(1));
    let reader = a.help.as_ref().unwrap();
    assert_eq!(reader.display_context(), HelpContext::ResultMenu);
    let answer = reader.notice.as_deref().unwrap();
    assert!(answer.contains("v: Read the result · free · Unavailable: No readable result"));
    assert!(
        answer.contains("> Enter / q: Back to the room · free")
            && answer.contains("Ctrl+C cancels work; idle Ctrl+C quits")
    );
    assert!(!answer.contains("Ctrl+C exits"));
    press(&mut a, KeyCode::Esc);
    assert!(a.now_what.menu.is_some() && a.pending.is_none());
    assert_eq!(a.now_what.menu.as_ref().unwrap().selected, 1);
}

fn readiness_app() -> App {
    use squad_core::ping::readiness::{Check, Readiness};
    use squad_protocol::*;
    let mut a = app();
    a.session.snapshot.context.roster = ["bad", "alpha", "beta", "replacement"]
        .map(|name| name.parse().unwrap())
        .to_vec();
    a.session.snapshot.models = ["bad", "alpha", "beta", "replacement"].map(|name| serde_json::from_value(serde_json::json!({"nick":name,"requestedSlug":format!("fixture/{name}"),"resolvedSlug":format!("fixture/{name}"),"contextLength":1000,"pricing":{"prompt":"0","completion":"0"},"resolvedAt":"2026-12-01T00:00:00Z"})).unwrap()).to_vec();
    for name in ["bad", "alpha", "beta", "replacement"] {
        a.readiness_admission.checks.insert(
            format!("fixture/{name}"),
            Check {
                status: if name == "bad" {
                    Readiness::NotReady
                } else {
                    Readiness::Ready
                },
                reason: if name == "bad" {
                    "The ballot response was unusable.".into()
                } else {
                    "The contest check passed.".into()
                },
                catalog_version: "fixture".into(),
                checked_at: 0,
            },
        );
    }
    a.queue(Request::FollowupStart {
        request_id: EventId::new(),
        source: SavedFollowup {
            prd_staged: false,
            prd_free_roster: false,
            mode: FollowupMode::NegativeNancy,
            question: EventId::new(),
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: ["bad", "alpha", "beta"]
                .map(|name| name.parse().unwrap())
                .to_vec(),
            leader: None,
            summary: false,
        },
    });
    assert!(a.readiness_admission.pending.is_some() && a.pending.is_none());
    a
}

#[test]
fn readiness_guard_help_is_visible_and_cannot_swap_or_run_the_pending_contest() {
    for selected in 0..squad_tui::readiness_admission::CHOICES.len() {
        let mut a = readiness_app();
        let original =
            serde_json::to_value(a.readiness_admission.pending.as_ref().unwrap()).unwrap();
        for _ in 0..selected {
            press(&mut a, KeyCode::Down);
        }
        assert_eq!(a.readiness_admission.selected, selected);
        for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('r'), modifiers)),
                Duration::ZERO,
            );
            assert!(
                a.pending.is_none() && a.readiness_admission.pending.is_some(),
                "an unlisted modified key must not choose Run anyway"
            );
        }
        press(&mut a, KeyCode::F(1));
        let reader = a.help.as_ref().unwrap();
        assert_eq!(reader.display_context(), HelpContext::ReadinessGate);
        let answer = reader.notice.as_deref().unwrap();
        assert!(answer.contains("@bad: The ballot response was unusable."));
        let (key, label) = squad_tui::readiness_admission::CHOICES[selected];
        assert!(answer.contains(&format!("> Enter / {key}: {label}")));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
            .unwrap();
        assert!(
            text(&terminal).contains("What can I do here?") && text(&terminal).contains("Help ·"),
            "the safeguard must not paint over help"
        );
        if selected == 0
            && let Some(directory) = std::env::var_os("SQUAD_HELP_CAPTURE_DIR")
        {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            let buffer = terminal.backend().buffer();
            let rows = (0..24)
                .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
                .collect::<Vec<_>>();
            std::fs::write(
                directory.join("80x24-contest-readiness.txt"),
                rows.join("\n") + "\n",
            )
            .unwrap();
        }
        press(&mut a, KeyCode::Char('r'));
        assert!(a.help.is_some() && a.pending.is_none());
        assert_eq!(
            serde_json::to_value(a.readiness_admission.pending.as_ref().unwrap()).unwrap(),
            original
        );
        press(&mut a, KeyCode::Esc);
        assert!(a.help.is_none() && a.readiness_admission.pending.is_some());
        assert_eq!(a.readiness_admission.selected, selected);
        press(&mut a, KeyCode::Char('c'));
        assert!(a.readiness_admission.pending.is_none() && a.pending.is_none());
    }
    for &(key, _) in squad_tui::readiness_admission::CHOICES {
        let mut a = readiness_app();
        press(&mut a, KeyCode::Char(key.chars().next().unwrap()));
        assert!(
            a.readiness_admission.pending.is_none(),
            "advertised shortcut {key} must act"
        );
    }
}

#[test]
fn detail_routing_uses_status_fields_not_words_in_user_text() {
    assert!(!help::details::contains(
        &serde_json::json!({"body":"failed", "nick":"error"}),
        "failed"
    ));
    assert!(help::details::contains(
        &serde_json::json!({"data":{"claims":[{"status":"failed"}]}}),
        "failed"
    ));
}

#[test]
fn every_selected_report_detail_opens_its_status_answer() {
    use squad_protocol::*;
    for detail in help::details::all()
        .iter()
        .filter(|row| row.contexts.contains(&HelpContext::Detail))
    {
        let field = if detail.id.starts_with("detail/RebuttalStatus/") {
            "rebuttalStatus"
        } else if detail.id.starts_with("detail/ForfeitReason/") {
            "reasonCode"
        } else if detail.id.starts_with("detail/FinishReason/") {
            "finishReason"
        } else if detail.id.starts_with("detail/GrillPassReason/") {
            "reason"
        } else {
            "status"
        };
        let mut a = app();
        let artifact = ContestArtifact {
            contest_id: ContestId::new(),
            step_id: StepId::new(),
            artifact_kind: "fixture.report".parse().unwrap(),
            work_id: None,
            source_refs: vec![],
            data: serde_json::json!({}),
            kind: None,
            round: None,
            actor: None,
            audience: None,
            body: Some(serde_json::json!({field: detail.wire})),
        };
        let event = help_event(EnvelopePayload::ContestArtifact(artifact), 1);
        a.msg_focus = Some(event.base.id);
        a.session.snapshot.events.push(event);
        a.focus_input = false;
        a.composed.verdict_expanded = true;
        press(&mut a, KeyCode::F(1));
        let reader = a.help.as_ref().unwrap();
        assert_eq!(reader.display_context(), HelpContext::Detail);
        assert!(
            reader.notice.as_deref().unwrap().contains(detail.answer),
            "{}: {:?}",
            detail.id,
            reader.notice
        );
        press(&mut a, KeyCode::Esc);
        assert!(a.composed.verdict_expanded && a.msg_focus.is_some());
    }
}

#[test]
fn trace_help_opens_on_the_selected_claim_not_an_unrelated_message() {
    use squad_protocol::{trace::*, *};
    for status in [
        TraceClaimStatus::Supported,
        TraceClaimStatus::Disputed,
        TraceClaimStatus::Unsupported,
        TraceClaimStatus::Unverified,
    ] {
        let mut a = app();
        let id = ContestId::new();
        let view = &mut a.session.contests.entry(id).or_default().trace;
        view.state = Some(TraceState {
            contest_id: id,
            state_version: 1,
            state: TraceStatus::Verifying,
            step_id: None,
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        });
        view.selected_claim = Some("C1".into());
        let wire = serde_json::to_value(status).unwrap();
        view.artifacts.insert(EventId::new(), ContestArtifact { contest_id: id, step_id: StepId::new(), artifact_kind: "trace.ledger".parse().unwrap(), work_id: None, source_refs: vec![], data: serde_json::json!({}), kind: Some(ContestKind::Trace), round: Some(0), actor: None, audience: None, body: Some(serde_json::json!({"claims":[{"claimId":"C1","status":wire},{"claimId":"C2","status":"unverified"}]})) });
        a.focus_input = false;
        press(&mut a, KeyCode::F(1));
        let reader = a.help.as_ref().unwrap();
        assert_eq!(reader.display_context(), HelpContext::TraceClaim);
        let expected = help::details::all()
            .iter()
            .find(|row| {
                row.id.starts_with("detail/TraceClaimStatus/") && row.wire == wire.as_str().unwrap()
            })
            .unwrap();
        assert!(
            reader
                .notice
                .as_deref()
                .unwrap()
                .starts_with(&expected.title)
        );
        assert!(reader.notice.as_deref().unwrap().contains(expected.answer));
        if status != TraceClaimStatus::Unverified {
            let unrelated = help::details::all()
                .iter()
                .find(|row| row.id == "detail/TraceClaimStatus/Unverified")
                .unwrap();
            assert!(!reader.notice.as_deref().unwrap().contains(unrelated.answer));
        }
        press(&mut a, KeyCode::Esc);
        assert_eq!(
            a.session.contests[&id].trace.selected_claim.as_deref(),
            Some("C1")
        );
    }
}

#[test]
fn refusal_help_names_the_actual_preselected_option_without_consuming_it() {
    use squad_protocol::*;
    let mut a = app();
    let error = squad_core::router::error(
        ErrorCode::INVALID_COMMAND,
        "The command is not supported here.",
    );
    a.session.error_payload = Some(error.clone());
    a.session.last_error = Some(error.text.to_string());
    press(&mut a, KeyCode::F(1));
    let notice = a.help.as_ref().unwrap().notice.as_ref().unwrap();
    let selected = error
        .recovery
        .as_ref()
        .unwrap()
        .options
        .iter()
        .find(|option| option.selected)
        .unwrap();
    assert!(notice.contains(&format!("> Enter / {}: {}", selected.key, selected.label)));
    assert!(notice.contains("Esc cancels and keeps the draft"));
    press(&mut a, KeyCode::Esc);
    assert!(a.help.is_none() && a.pending.is_none());
    assert_eq!(
        a.session.error_payload.as_ref().unwrap().recovery,
        error.recovery
    );
}

fn audited_picker_cause(category: &str, variant: &str) {
    use squad_core::ping::{
        FailureKind, PingReport, PingResult,
        readiness::{Check, Readiness},
    };
    use squad_protocol::roster::PickerCandidate;
    use squad_tui::wizard::Picker;
    let mut result = PingResult {
        nick: "alpha".into(),
        model: "fixture/alpha".into(),
        free: true,
        price_known: true,
        ok: true,
        detail: "answered".into(),
        response: None,
        latency_ms: 0,
        cached_age_seconds: None,
        readiness: None,
    };
    let expected = if category == "ping-failure" {
        result.ok = false;
        result.detail = match variant {
            "Busy" => "rate limited",
            "NoAccess" => "no access",
            "NeedsCredits" => "no access; needs credits",
            "NotFound" => "not found",
            "PriceUnavailable" => "price unavailable; no current price is known",
            "NoProviderWithinPrice" => "no provider within selected price; [r] Retry scan (same cap, selected); [Esc] Back to choose a cheaper model, refresh prices, or cancel.",
            "TimedOut" => "timed out",
            "NotChecked" => "provider error; paid scan not approved",
            "CheckBlocked" => "budget/accounting refused",
            "Connection" => "connection failed",
            "Overloaded" => "overloaded",
            "Unavailable" => "temporarily unavailable",
            "Rejected" => "request rejected",
            "BadResponse" => "bad response",
            "Other" => "unexpected failure",
            _ => panic!("new failure needs an audited fixture: {variant}"),
        }
        .into();
        if variant == "PriceUnavailable" {
            result.price_known = false;
        }
        assert_eq!(
            format!("{:?}", FailureKind::from_detail(&result.detail)),
            variant
        );
        result.explanation()
    } else {
        let status = match variant {
            "Ready" => Readiness::Ready,
            "Shaky" => Readiness::Shaky,
            "NotReady" => Readiness::NotReady,
            "Unknown" => Readiness::Unknown,
            _ => panic!("new readiness needs an audited fixture: {variant}"),
        };
        result.readiness = Some(Check {
            status,
            reason: format!("Fixture explanation for {variant}"),
            catalog_version: "fixture".into(),
            checked_at: 0,
        });
        format!("{}: Fixture explanation for {variant}", status.label())
    };
    let picker = Picker::new(
        vec![PickerCandidate {
            id: result.model.clone(),
            nick: result.nick.clone(),
            free: true,
            note: None,
            order: 0,
            hidden: false,
        }],
        PingReport {
            models: vec![result],
            notice: None,
        },
        true,
    );
    let reader = picker.help();
    assert_eq!(reader.display_context(), HelpContext::ModelPicker);
    assert!(
        reader.notice.as_deref().unwrap().contains(&expected),
        "{category}/{variant}: {:?}",
        reader.notice
    );
}

#[test]
fn participant_selection_help_names_the_actual_count_eligible_members_and_failure() {
    use squad_protocol::*;
    for (kind, required_picks) in [(ContestKind::Debate, 2), (ContestKind::Grill, 1)] {
        for eligible in [
            vec![],
            vec!["alpha".parse().unwrap(), "beta".parse().unwrap()],
        ] {
            let mut a = app();
            let request = ContestPickRequested {
                contest_id: ContestId::new(),
                kind,
                question_message_id: MessageId::new(),
                eligible,
                required_picks,
                banner: String::new(),
            };
            a.session.pick = Some(squad_tui::session::PickView {
                request: request.clone(),
            });
            a.session.last_error = Some("Choose eligible names only".into());
            press(&mut a, KeyCode::F(1));
            let reader = a.help.as_ref().unwrap();
            assert_eq!(reader.display_context(), HelpContext::Pick);
            let notice = reader.notice.as_deref().unwrap();
            assert!(
                notice.contains(&format!("exactly {required_picks}")) && notice.contains("Ctrl+C")
            );
            assert!(notice.contains("Choose eligible names only"));
            if request.eligible.is_empty() {
                assert!(notice.contains("No eligible names"));
            } else {
                assert!(notice.contains("@alpha, @beta"));
            }
            press(&mut a, KeyCode::Esc);
            assert_eq!(a.session.pick.as_ref().unwrap().request, request);
            assert!(a.pending.is_none());
        }
    }
}

#[test]
fn every_mode_material_help_preserves_the_origin_and_handles_reader_controls() {
    use squad_tui::guided::{Door, Screen};
    for &context in HelpContext::ALL
        .iter()
        .filter(|context| help::costs::is_mode(**context))
    {
        let mut a = app();
        let command = help::topic(context)
            .commands
            .iter()
            .find_map(|(text, _)| text.split_whitespace().find(|word| word.starts_with('$')))
            .unwrap()
            .to_owned();
        let screen = Screen::Input(Door::Build, command.clone());
        a.guided.screen = Some(screen.clone());
        a.guided.selected = 2;
        a.input
            .apply(EditorAction::Insert("My unchanged material".into()))
            .unwrap();
        let caret = a.input.cursor();
        let expected = help::mode_input_context(&command);
        assert_eq!(expected, context);
        assert_ne!(expected, HelpContext::GuidedMaterial, "{command}");
        press(&mut a, KeyCode::F(1));
        assert_eq!(a.help.as_ref().unwrap().display_context(), expected);
        if let Ok(directory) = std::env::var("SQUAD_BETA_HELP_CAPTURE_DIR") {
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
                .unwrap();
            let frame = text(&terminal);
            for answer in ["What can I do here?", "Enter:", "Esc:"] {
                assert!(frame.contains(answer), "{context:?}: {answer}");
            }
            let directory = std::path::Path::new(&directory);
            std::fs::create_dir_all(directory).unwrap();
            let rows = terminal
                .backend()
                .buffer()
                .content
                .chunks(80)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            std::fs::write(
                directory.join(format!("80x24-{}.txt", help::topic(context).id)),
                rows + "\n",
            )
            .unwrap();
        }
        press(&mut a, KeyCode::Tab);
        assert!(a.help.as_ref().unwrap().index_open);
        press(&mut a, KeyCode::Tab);
        press(&mut a, KeyCode::Char('g'));
        assert!(a.help.as_ref().unwrap().globals);
        press(&mut a, KeyCode::Char('g'));
        press(&mut a, KeyCode::Char('/'));
        assert!(a.help.as_ref().unwrap().filtering);
        press(&mut a, KeyCode::Esc);
        if a.help.is_some() {
            press(&mut a, KeyCode::Esc);
        }
        assert_eq!(a.guided.screen, Some(screen));
        assert_eq!(a.guided.selected, 2);
        assert_eq!(a.input.text(), "My unchanged material");
        assert_eq!(a.input.cursor(), caret);
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert!(
            a.input.text().ends_with('\n'),
            "{context:?}: advertised newline key"
        );
        press(&mut a, KeyCode::Enter);
        assert!(
            matches!(&a.guided.screen, Some(Screen::Participants(_, mode, _)) if mode == &command)
        );
        assert!(a.pending.is_none());
    }
}

#[test]
fn status_details_help_explains_status_and_preserves_scroll() {
    let mut a = app();
    a.transient = Some("Status details\nA call is waiting for a response.".into());
    a.status_scroll = 7;
    press(&mut a, KeyCode::F(1));
    assert_eq!(
        a.help.as_ref().unwrap().display_context(),
        HelpContext::StatusDetails
    );
    press(&mut a, KeyCode::Esc);
    assert_eq!(a.status_scroll, 7);
    assert!(a.transient.as_ref().unwrap().starts_with("Status details"));
}

#[test]
fn shared_setup_and_room_reader_controls_do_what_their_footer_says() {
    for &context in HelpContext::ALL {
        for setup in [false, true] {
            let mut state = if setup {
                HelpState::read_only(context)
            } else {
                HelpState::new(context)
            };
            let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
            assert!(!state.key(&key(KeyCode::Tab)));
            assert!(state.index_open, "{context:?}: Tab index");
            state.key(&key(KeyCode::Down));
            assert_eq!(state.selected, 1, "{context:?}: Down selects");
            state.key(&key(KeyCode::Up));
            assert_eq!(state.selected, 0);
            state.key(&key(KeyCode::Tab));
            assert!(!state.index_open);
            state.key(&key(KeyCode::Char('g')));
            assert!(state.globals);
            state.key(&key(KeyCode::Char('g')));
            assert!(!state.globals);
            state.key(&key(KeyCode::PageDown));
            assert!(state.scroll > 0);
            state.key(&key(KeyCode::PageUp));
            assert_eq!(state.scroll, 0);
            state.key(&key(KeyCode::Char('/')));
            if matches!(context, HelpContext::WizardKey | HelpContext::KeyCheck) {
                // Credential-entry help permits browsing but must never turn
                // unbracketed pasted secrets into visible search text.
                state.paste("tournament");
                assert!(state.filter.is_empty());
                assert!(
                    state
                        .notice
                        .as_deref()
                        .unwrap()
                        .contains("masked key field")
                );
                assert!(state.key(&key(KeyCode::Esc)));
                continue;
            }
            assert!(state.filtering && state.index_open);
            state.paste("tournament");
            assert_eq!(state.filter, "tournament");
            state.key(&key(KeyCode::Backspace));
            assert_eq!(state.filter, "tournamen");
            assert!(state.key(&key(KeyCode::Esc)));
        }
    }
}

#[test]
fn failure_help_leads_with_repair_and_returns_to_the_same_choice() {
    use squad_protocol::{ContestId, ContestKind, ErrorCode};
    use squad_tui::session::LifecycleStatus;
    for (status, code, http, answer) in [
        (
            LifecycleStatus::Failed,
            Some(ErrorCode::PROVIDER_ERROR),
            Some(401),
            "Key rejected; OpenRouter refused this key.",
        ),
        (
            LifecycleStatus::Failed,
            Some(ErrorCode::RATE_LIMITED),
            Some(429),
            "The provider is rate limiting this request",
        ),
        (
            LifecycleStatus::Failed,
            Some(ErrorCode::PROVIDER_TIMEOUT),
            Some(504),
            "The provider timed out",
        ),
        (
            LifecycleStatus::Failed,
            Some(ErrorCode::CONTEXT_TOO_LARGE),
            None,
            "The material exceeds",
        ),
        (
            LifecycleStatus::Failed,
            Some(ErrorCode::PROVIDER_NETWORK_ERROR),
            None,
            "The connection dropped",
        ),
        (
            LifecycleStatus::Cancelled,
            None,
            None,
            "This run was cancelled",
        ),
        (
            LifecycleStatus::Complete,
            None,
            None,
            "The result is kept, but saving failed",
        ),
        (
            LifecycleStatus::Complete,
            Some(ErrorCode::PROVIDER_ERROR),
            Some(401),
            "The result is kept, but saving failed",
        ),
        (
            LifecycleStatus::CompleteWithOpenItems,
            Some(ErrorCode::PROVIDER_ERROR),
            Some(401),
            "The result is kept, but saving failed",
        ),
        (
            LifecycleStatus::Unjudged,
            Some(ErrorCode::PROVIDER_ERROR),
            Some(401),
            "The result is kept, but saving failed",
        ),
    ] {
        let mut a = app();
        let id = ContestId::new();
        a.session.snapshot.context.roster = ["one", "two"]
            .into_iter()
            .map(|name| name.parse().unwrap())
            .collect();
        a.now_what.result = Some(squad_tui::now_what::ResultPlan {
            chain: None,
            repeat: None,
            id,
            kind: ContestKind::Survey,
            question: "Keep this plan".into(),
            rematch_prompt: "Keep this plan".into(),
            rematch_command: None,
            plan: Some("Retained evidence".into()),
            action: None,
            champion: None,
            members: vec!["one".into(), "two".into()],
            saved: None,
            root: None,
            findings: None,
            status,
            error: Some(
                if matches!(
                    status,
                    LifecycleStatus::Complete
                        | LifecycleStatus::CompleteWithOpenItems
                        | LifecycleStatus::Unjudged
                ) {
                    "Chain not saved. Fixture write failure"
                } else {
                    "fixture diagnostic"
                }
                .into(),
            ),
            can_save: matches!(
                status,
                LifecycleStatus::Complete
                    | LifecycleStatus::CompleteWithOpenItems
                    | LifecycleStatus::Unjudged
            ),
        });
        if let Some(code) = code {
            a.session.error_payload = Some(serde_json::from_value(serde_json::json!({
                "code":code,"text":"fixture diagnostic","retryable":false,"contestId":id,"providerStatus":http
            })).unwrap());
        }
        a.rebuild_now_what();
        let selected = a.now_what.menu.as_ref().unwrap().selected;
        press(&mut a, KeyCode::F(1));
        assert!(
            a.help
                .as_ref()
                .unwrap()
                .notice
                .as_ref()
                .unwrap()
                .starts_with(answer),
            "{answer}: {:?}",
            a.help.as_ref().unwrap().notice
        );
        press(&mut a, KeyCode::Esc);
        assert_eq!(a.now_what.menu.as_ref().unwrap().selected, selected);
        assert_eq!(a.now_what.result.as_ref().unwrap().id, id);
        assert!(a.pending.is_none());
    }
}

#[test]
fn palette_help_preserves_the_palette_query_and_selection() {
    let mut a = app();
    a.palette = Some(squad_tui::palette::Palette::from_app(&a));
    a.palette.as_mut().unwrap().query = "help".into();
    assert!(a.palette.as_ref().unwrap().matches().len() > 1);
    a.palette.as_mut().unwrap().selected = 1;
    a.input
        .apply(EditorAction::Insert("Palette draft".into()))
        .unwrap();
    let before = a.palette.as_ref().unwrap().selected;
    assert_eq!(
        HelpState::from_app(&a, a.help_context()).display_context(),
        HelpContext::Palette
    );
    press(&mut a, KeyCode::F(1));
    assert_eq!(
        a.help
            .as_ref()
            .expect("keys lane: palette F1 must dispatch to shared help")
            .display_context(),
        HelpContext::Palette
    );
    press(&mut a, KeyCode::Esc);
    assert_eq!(a.palette.as_ref().unwrap().query, "help");
    assert_eq!(a.palette.as_ref().unwrap().selected, before);
    assert_eq!(a.input.text(), "Palette draft");
}

#[test]
fn a_new_app_dialog_without_a_help_topic_fails_source_discovery() {
    let script = r#"
import importlib.util,sys
spec=importlib.util.spec_from_file_location('help_audit','docs/help/audit.py')
audit=importlib.util.module_from_spec(spec);spec.loader.exec_module(audit)
read=audit.read
def with_dialog(path):
    source=read(path)
    if path=='crates/squad-tui/src/app.rs':
        source=source.replace('pub struct App {','pub struct App {\n    pub fixture_confirmation: bool,',1)
    return source
audit.read=with_dialog
sys.argv=['audit.py','--check']
try:
    audit.main()
except SystemExit as error:
    assert 'Unmapped_fixture_confirmation' in str(error), str(error)
else:
    raise AssertionError('A new dialog without help was silently accepted')
"#;
    let output = std::process::Command::new("python3")
        .args(["-c", script])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn discard_confirmation_help_keeps_the_draft_and_safe_default() {
    let mut app = app();
    app.input
        .apply(EditorAction::Insert("Keep this draft".into()))
        .unwrap();
    app.request_quit();
    assert!(app.quit_confirmation && !app.quit);
    for key in [KeyCode::F(1), KeyCode::Char('?')] {
        press(&mut app, key);
        assert_eq!(
            app.help.as_ref().unwrap().display_context(),
            HelpContext::QuitConfirm
        );
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        assert!(text(&terminal).contains("Keep editing is selected"));
        assert!(app.quit_confirmation && !app.quit);
        press(&mut app, KeyCode::Esc);
        assert!(app.help.is_none() && app.quit_confirmation && !app.quit);
        assert_eq!(app.input.text(), "Keep this draft");
    }
    press(&mut app, KeyCode::Enter);
    assert!(!app.quit_confirmation && !app.quit);
    assert_eq!(app.input.text(), "Keep this draft");
}

#[test]
fn credential_screen_help_never_echoes_typed_or_pasted_nonstandard_keys() {
    for context in [HelpContext::WizardKey, HelpContext::KeyCheck] {
        let secret = "fixture-proxy-credential-without-standard-prefix";
        let mut state = HelpState::read_only(context);
        // Browse to another topic: credential protection follows the origin.
        state.key(&KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        state.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        state.key(&KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
        for c in secret.chars() {
            state.key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
            assert!(state.filter.is_empty());
        }
        state.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        state.paste(secret);
        assert!(state.filter.is_empty());
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
            .unwrap();
        assert!(!text(&terminal).contains(secret));
        assert!(state.key(&KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)));
    }
}

#[test]
fn credential_patterns_never_enter_any_help_filter_or_rendered_buffer() {
    for &context in HelpContext::ALL {
        for secret in ["sk-or-fixture-private-only", "SK-OR-fixture-private-only"] {
            let mut state = HelpState::new(context);
            state.paste(secret);
            assert!(state.filter.is_empty());
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
                .unwrap();
            assert!(!text(&terminal).contains(secret));
            state.paste("another-private-suffix");
            assert!(state.filter.is_empty());
        }
    }
    for separator in ['\t', '\u{0007}', '\u{001b}'] {
        let mut state = HelpState::new(HelpContext::Composer);
        state.paste(&format!("sk-{separator}or-fixture-private-only"));
        assert!(state.filter.is_empty());
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
            .unwrap();
        assert!(!text(&terminal).contains("sk-or-fixture-private-only"));
    }
    let mut state = HelpState::new(HelpContext::Composer);
    state.paste("sk-");
    state.paste("or-fixture-split-paste");
    assert!(state.filter.is_empty());
    state.key(&KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    state.paste("models");
    assert_eq!(state.filter, "models");
    let mut typed = HelpState::new(HelpContext::Composer);
    typed.filtering = true;
    for c in "sk-or-fixture-typed-only".chars() {
        typed.key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    assert!(typed.filter.is_empty());
}

#[test]
fn invisible_key_separators_never_reach_help_filter_or_screen() {
    let invisible = ['\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}'];
    for separator in invisible {
        for typed in [false, true] {
            let secret = format!("sk-{separator}or-fixture-private-only");
            let mut state = HelpState::new(HelpContext::Composer);
            if typed {
                state.paste("");
                for c in secret.chars() {
                    state.key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
                }
            } else {
                state.paste(&secret);
            }
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|f| squad_tui::widgets::help::render(&state, f.area(), f.buffer_mut()))
                .unwrap();
            let visible = text(&terminal).replace(invisible, "");
            assert!(
                !visible.contains("sk-or-fixture-private-only"),
                "private key is visible: {visible}"
            );
            assert!(state.filter.is_empty(), "private text retained in filter");
        }
    }
}

#[test]
fn help_command_search_uses_the_same_private_filter_guard() {
    for secret in ["sk-or-fixture-command-only", "SK-OR-fixture-command-only"] {
        let mut app = app();
        app.guided.screen = None;
        app.input
            .apply(EditorAction::Insert(format!("/help {secret}")))
            .unwrap();
        app.submit();
        assert!(app.help.as_ref().unwrap().filter.is_empty());
        assert!(
            app.help
                .as_ref()
                .unwrap()
                .notice
                .as_deref()
                .unwrap()
                .contains("Paste blocked")
        );
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        assert!(
            !text(&terminal)
                .to_lowercase()
                .contains(&secret.to_lowercase())
        );
        assert!(app.pending.is_none());
    }
}

#[test]
fn help_coverage_review_channel_matches_live_guided_topic() {
    for door in [
        squad_tui::guided::Door::Build,
        squad_tui::guided::Door::Break,
    ] {
        for (mode, _) in squad_tui::guided::modes(door) {
            let mut a = app();
            a.guided.screen = Some(squad_tui::guided::Screen::Input(door, mode.into()));
            a.handle(Event::Paste("Keep this draft".into()), Duration::ZERO);
            let before = squad_tui::review_state::snapshot(&a);
            press(&mut a, KeyCode::F(1));
            let open = squad_tui::review_state::snapshot(&a);
            assert_eq!(open["help"]["topic"], mode.trim_start_matches('$'));
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
                .unwrap();
            assert!(
                text(&terminal)
                    .contains(help::topic(a.help.as_ref().unwrap().display_context()).title)
            );
            press(&mut a, KeyCode::Esc);
            assert_eq!(squad_tui::review_state::snapshot(&a), before);
        }
    }
}

#[test]
fn help_coverage_small_terminal_keeps_its_own_introduction() {
    let mut a = app();
    a.guided.screen = Some(squad_tui::guided::Screen::Input(
        squad_tui::guided::Door::Build,
        "$trace".into(),
    ));
    a.notice = Some("Unrelated previous notice".into());
    a.viewport_size = Size::new(79, 23);
    press(&mut a, KeyCode::F(1));
    assert_eq!(
        a.help.as_ref().unwrap().display_context(),
        HelpContext::TooSmall
    );
    assert!(a.help.as_ref().unwrap().notice.is_none());
    let mut terminal = Terminal::new(TestBackend::new(79, 23)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
        .unwrap();
    let rendered = text(&terminal);
    assert!(rendered.contains("What can I do here?") && rendered.contains("Resize to at least 80"));
    assert!(!rendered.contains("Enter material for Terminal"));
}

#[test]
fn printable_ascii_stays_in_palette_help_and_guided_fields() {
    for byte in b' '..=b'~' {
        let c = byte as char;
        for field in ["palette", "help", "material", "participants"] {
            let mut a = app();
            match field {
                "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
                "help" => {
                    let mut h = HelpState::new(HelpContext::Composer);
                    h.filtering = true;
                    h.index_open = true;
                    a.help = Some(h);
                }
                "material" => {
                    a.guided.screen = Some(squad_tui::guided::Screen::Input(
                        squad_tui::guided::Door::Build,
                        "tournament".into(),
                    ))
                }
                _ => {
                    a.guided.screen = Some(squad_tui::guided::Screen::Participants(
                        squad_tui::guided::Door::Build,
                        "tournament".into(),
                        "brief".into(),
                    ))
                }
            }
            press(&mut a, KeyCode::Char(c));
            assert!(!a.quit && a.pending.is_none(), "{field}: {c}");
            let actual = match field {
                "palette" => a.palette.as_ref().unwrap().query.clone(),
                "help" => a.help.as_ref().unwrap().filter.clone(),
                _ => a.input.text().to_owned(),
            };
            assert_eq!(actual, c.to_string(), "{field}");
        }
    }
}

#[test]
fn empty_palette_enter_restores_actions_and_empty_sessions_enter_starts_work() {
    let mut help = HelpState::new(HelpContext::Composer);
    help.filtering = true;
    help.index_open = true;
    help.filter = "no-such-topic-zzzz".into();
    assert!(help.topics().is_empty());
    assert!(!help.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
    assert!(!help.topics().is_empty());
    let mut a = app();
    let mut palette = squad_tui::palette::Palette::from_app(&a);
    palette.query = "no-such-action-zzzz".into();
    assert!(palette.matches().is_empty());
    a.palette = Some(palette);
    press(&mut a, KeyCode::Enter);
    assert!(!a.palette.as_ref().unwrap().matches().is_empty());
    a.palette = None;
    a.session_picker = Some(Default::default());
    press(&mut a, KeyCode::Enter);
    assert!(a.session_picker.is_none());
    assert_eq!(a.guided.screen, Some(squad_tui::guided::Screen::Start));
}

#[test]
fn healthy_patch_has_running_help_until_its_reply_ends() {
    use squad_protocol::*;
    let mut a = app();
    let source = SavedFollowup {
        mode: FollowupMode::Patch,
        question: EventId::new(),
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: vec!["alpha".parse().unwrap()],
        leader: Some("alpha".parse().unwrap()),
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    let trigger = help_event(
        EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new(format!(
                    "{SAVED_FOLLOWUP_PREFIX}{}",
                    serde_json::to_string(&source).unwrap()
                ))
                .unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "Patch the saved plan".into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        1,
    );
    let work = WorkStateEvent {
        work_id: WorkId::new(),
        trigger_event_id: trigger.base.id,
        target: Target::Member("alpha".parse().unwrap()),
        context_id: ContextId("member:alpha".into()),
        attempt: 1,
        status: WorkStatus::Running,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    };
    let mut snapshot = a.session.snapshot.clone();
    snapshot.events = vec![
        trigger,
        help_event(EnvelopePayload::WorkState(work.clone()), 2),
    ];
    a.session.restore(snapshot.clone());
    a.session.last_error = Some("An earlier stage failed".into());
    assert_eq!(a.help_context(), HelpContext::PatchRunning);
    press(&mut a, KeyCode::F(1));
    assert_eq!(
        a.help.as_ref().unwrap().display_context(),
        HelpContext::PatchRunning
    );
    let topic = help::topic(HelpContext::PatchRunning);
    assert!(topic.summary.contains("seconds to a few minutes"));
    assert!(topic.summary.contains("finding ledger"));
    press(&mut a, KeyCode::Esc);
    let mut done = work;
    done.status = WorkStatus::Completed;
    snapshot
        .events
        .push(help_event(EnvelopePayload::WorkState(done), 3));
    a.session.restore(snapshot);
    assert_ne!(a.help_context(), HelpContext::PatchRunning);
}

#[test]
fn r10_initial_debate_and_grill_help_preserves_live_task_and_real_errors() {
    use squad_protocol::*;
    for (kind, expected) in [
        (ContestKind::Debate, HelpContext::Debate),
        (ContestKind::Grill, HelpContext::Grill),
    ] {
        let mut a = app();
        a.session.snapshot.context.active_contest =
            Some(ContestState::Selection(ContestSelectionState {
                contest_id: ContestId::new(),
                kind,
                state: ContestSelectionStatus::CollectingAnswers,
                state_version: 1,
                question_message_id: MessageId::new(),
                addressed: vec!["alice".parse().unwrap()],
                answers: vec![],
                required_picks: 1,
            }));
        a.session.snapshot.daily_spend.unknown_calls = 1;
        let work = WorkId::new();
        a.session.snapshot.participants.push(Presence {
            nick: "alice".parse().unwrap(),
            status: PresenceStatus::Thinking,
            work_id: Some(work),
            queue_depth: 0,
            error_code: None,
            observed_at: "2026-11-29T00:00:00Z".parse().unwrap(),
        });
        a.session.reduce(
            FeedItem::Committed(help_event(
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: Text::new("PROVIDER_LIMITS").unwrap(),
                    text: Text::new(
                        "Model: each model has up to 5 min\nRepeated per-member timing details",
                    )
                    .unwrap(),
                    work_id: Some(work),
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
                1,
            )),
            squad_tui::fx::FeedOrigin::Live,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::new(),
        );
        assert_eq!(
            a.help_context(),
            expected,
            "{kind:?}: live presence precedes WorkState"
        );
        let before = a.session.snapshot.context.active_contest.clone();
        press(&mut a, KeyCode::F(1));
        let reader = a.help.as_ref().unwrap();
        assert_eq!(reader.opened_from(), expected);
        assert_eq!(reader.context, expected);
        let notice = reader.notice.as_ref().unwrap();
        assert!(notice.contains("Now running"), "{notice}");
        assert!(
            notice.contains("F7 opens per-member call details"),
            "{notice}"
        );
        assert!(
            !notice.contains("Repeated per-member timing details"),
            "{notice}"
        );
        press(&mut a, KeyCode::Esc);
        assert_eq!(a.session.snapshot.context.active_contest, before);
        assert!(!a.quit);
        let error: ErrorPayload = serde_json::from_value(serde_json::json!({"code":"PROVIDER_TIMEOUT","text":"A real provider failure","retryable":true,"workId":work})).unwrap();
        a.session.reduce(
            FeedItem::Committed(help_event(EnvelopePayload::Error(error), 2)),
            squad_tui::fx::FeedOrigin::Live,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::new(),
        );
        assert_eq!(a.help_context(), HelpContext::Error);
        a.session.dismiss_error();
        a.session.snapshot.events.push(help_event(
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work,
                trigger_event_id: EventId::new(),
                target: Target::Member("alice".parse().unwrap()),
                context_id: ContextId("member:alice".into()),
                attempt: 1,
                status: WorkStatus::Completed,
                error: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
            1,
        ));
        assert_eq!(
            a.help_context(),
            HelpContext::Error,
            "terminal work must override stale thinking presence"
        );
        a.session.snapshot.daily_spend.unknown_calls = 0;
        if let Some(ContestState::Selection(s)) = &mut a.session.snapshot.context.active_contest {
            s.state = ContestSelectionStatus::AwaitingPick;
        }
        assert_eq!(a.help_context(), HelpContext::Pick);
    }
}

#[test]
fn new_recovery_dialog_failures_name_saved_material_and_a_specific_return_path() {
    for cause in [
        "Cannot draw judge recovery choices.",
        "Cannot draw exhausted member recovery.",
        "Cannot draw judge selection.",
        "Cannot read exhausted recovery input.",
        "Cannot read judge selection.",
        "Cannot read judge recovery choices.",
    ] {
        let answer = help::setup::repair(cause)
            .expect("new recovery I/O failure needs a cause-specific answer");
        assert!(
            answer.contains("terminal")
                && answer.contains("saved")
                && answer.contains("retained trees"),
            "{cause}: {answer}"
        );
        assert!(
            answer.contains("squad -r")
                && answer.contains("Esc or q")
                && answer.contains("highlighted action"),
            "{cause}: {answer}"
        );
    }
    let answer = help::setup::repair("Judge repair requires an active room.").unwrap();
    assert!(
        answer.contains("active saved room")
            && answer.contains("squad -r <session-id>")
            && answer.contains("Change the judge")
    );
    assert!(answer.contains("saved trees") && answer.contains("Esc or q"));
}

#[test]
fn first_run_picker_scan_and_participant_help_at_both_sizes() {
    use squad_core::ping::{
        PingReport, PingResult,
        readiness::{Check, Readiness},
    };
    use squad_protocol::config::{LoadOptions, SquadConfig};
    use squad_tui::{
        guided::{Door, Screen},
        startup::StartupScreen,
        wizard::Picker,
    };
    use std::collections::BTreeMap;

    let root = tempfile::tempdir().unwrap();
    let env = BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]);
    let options = LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let config = SquadConfig::load_with_env(&options, &env).unwrap();
    let scan = StartupScreen::for_setup(&config);
    let candidates = squad_protocol::roster::picker_candidates()
        .into_iter()
        .filter(|c| c.free)
        .take(3)
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 3);
    let models = candidates
        .iter()
        .map(|c| PingResult {
            readiness: Some(Check {
                status: Readiness::Ready,
                reason: "Strict ballot JSON and labels passed".into(),
                catalog_version: "fixture".into(),
                checked_at: 1,
            }),
            nick: c.nick.clone(),
            model: c.id.clone(),
            free: true,
            price_known: true,
            ok: true,
            detail: String::new(),
            response: None,
            latency_ms: 1,
            cached_age_seconds: None,
        })
        .collect();
    let proof = candidates.iter().map(|c| c.id.clone()).collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        true,
    );
    picker.apply_proven(proof);

    for (w, h) in [(80, 24), (120, 36)] {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal
            .draw(|f| picker.render(f.area(), f.buffer_mut()))
            .unwrap();
        assert!(text(&terminal).contains("✓ proven"), "{}", text(&terminal));
        let mut app = app();
        app.guided.screen = Some(Screen::Participants(
            Door::Build,
            "$tournament".into(),
            "Design a local task tracker".into(),
        ));
        press(&mut app, KeyCode::F(1));
        for (reader, expected) in [
            (
                picker.help(),
                "Proven · passed the full recorded model check.",
            ),
            (scan.help(), "cancels the scan and returns to key entry."),
            (
                app.help.take().unwrap(),
                "Enter starts eligible free work directly",
            ),
        ] {
            terminal
                .draw(|f| squad_tui::widgets::help::render(&reader, f.area(), f.buffer_mut()))
                .unwrap();
            let visible = text(&terminal)
                .replace('│', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(visible.contains(expected), "{expected}: {visible}");
            if reader.context == HelpContext::GuidedParticipants {
                assert!(
                    visible.contains("opens the cost preview if a quote is required"),
                    "{visible}"
                );
            }
        }
        terminal
            .draw(|f| scan.render(f.area(), f.buffer_mut(), Duration::ZERO))
            .unwrap();
        assert!(text(&terminal).contains("Esc Back"), "{}", text(&terminal));
    }
}
