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
        if field == "pick" {
            a.session.snapshot.context.pending_pick = Some(squad_protocol::parser::PendingPick {
                contest_id: squad_protocol::ContestId::new(),
                mode: squad_protocol::parser::QuestionFirstMode::Debate,
                eligible: vec![],
            });
        }
        if field == "answer" {
            a.session.snapshot.context.pending_human = Some(squad_protocol::parser::PendingHuman {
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
        press(&mut a, KeyCode::Char('?'));
        assert!(a.help.is_none(), "{field}");
        if let Some(path) = &a.export_path {
            assert_eq!(path.text(), "?");
        } else if field == "search" {
            assert_eq!(a.search.query, "?");
        } else {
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
        match binding.action {
            Action::Guidance => {}
            Action::Palette => {}
            Action::Editor | Action::Globals | Action::Setup => unreachable!(),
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
                a.help = Some(HelpState::new(HelpContext::Composer))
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
        let before_selected = a.help.as_ref().map(|h| h.selected);
        a.handle(
            Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
            Duration::ZERO,
        );
        match binding.action {
            Action::Guidance => assert!(!a.guided_menus_enabled()),
            Action::Palette => assert!(a.palette.is_some()),
            Action::Editor | Action::Globals | Action::Setup => unreachable!(),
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
fn composer_help_includes_active_mode_and_phase() {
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
    assert_eq!(h.context, HelpContext::Composer);
    assert_eq!(h.mode, Some(HelpContext::Rank));
    let n = h.notice.unwrap();
    assert!(n.contains("Now running: Rank mode · COMPARING"), "{n}");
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
    assert_eq!(a.help_context(), HelpContext::Composer);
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
        notice.contains("Latest result: survey · Complete"),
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
    h.selected = HelpContext::ALL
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
    assert!(h.notice.as_ref().unwrap().contains("COLLECTING"));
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
    ] {
        h.filter = query.into();
        assert_eq!(h.topics().first(), Some(&expected), "{query}");
    }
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
    assert!(text(&terminal).contains("no matches · Backspace to edit"));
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
    assert_eq!(a.help_context(), HelpContext::Composer);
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
    assert_eq!(a.help_context(), HelpContext::Composer);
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
        press(&mut app, KeyCode::F(1));
        assert_eq!(app.guided.screen, Some(screen.clone()));
        assert_eq!(app.help.as_ref().unwrap().context, HelpContext::GuidedMenus);
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.guided.screen, Some(screen));
        assert!(app.help.is_none());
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
