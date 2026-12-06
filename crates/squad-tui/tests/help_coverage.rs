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
