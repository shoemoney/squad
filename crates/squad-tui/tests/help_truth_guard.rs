//! Offline dispatch contracts for the help reader and the room footer owners.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Size;
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{self, HelpContext},
    widgets::{help::HelpState, input::EditorAction},
};
use std::time::Duration;

fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, Size::new(120, 40)).unwrap());
    a.guided.screen = None;
    a
}
fn press(a: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    a.handle(Event::Key(KeyEvent::new(key, modifiers)), Duration::ZERO);
}
fn plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.0,
            reserved_usd: 3.0,
            remaining_usd: 10.0,
            model_calls: 3,
        },
        participants: vec![
            "alpha".parse().unwrap(),
            "beta".parse().unwrap(),
            "gamma".parse().unwrap(),
        ],
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({}),
    })
}

#[test]
fn every_topic_has_resolvable_keys_and_a_working_non_destructive_return() {
    for &context in HelpContext::ALL {
        let topic = help::topic(context);
        assert!(
            topic
                .tips
                .last()
                .is_some_and(|tip| tip.contains("Esc or F1 closes help")),
            "{context:?}"
        );
        for &(key, _) in topic.keys {
            assert!(
                help::bindings::parse(key).is_some(),
                "{context:?}: unknown {key}"
            );
        }
        for close in [KeyCode::Esc, KeyCode::F(1)] {
            let mut a = app();
            a.input
                .apply(EditorAction::Insert("retained draft".into()))
                .unwrap();
            a.transient = Some("Read-only origin".into());
            a.help = Some(HelpState::read_only(context));
            // Money/destruction letters in a help page never execute origin actions.
            for code in [
                KeyCode::Char('y'),
                KeyCode::Char('c'),
                KeyCode::Char('p'),
                KeyCode::Delete,
                KeyCode::Enter,
            ] {
                press(&mut a, code, KeyModifiers::NONE);
                assert!(
                    !a.quit
                        && a.pending.is_none()
                        && a.pending_save.is_none()
                        && a.pending_export.is_none(),
                    "{context:?}: {code:?}"
                );
                assert_eq!(a.input.text(), "retained draft");
            }
            press(&mut a, close, KeyModifiers::NONE);
            assert!(a.help.is_none(), "{context:?}: {close:?} did not return");
            assert!(!a.quit && a.pending.is_none());
        }
    }
}

fn surface(name: &str) -> App {
    let mut a = app();
    match name {
        "participants" => a.participant_details = true,
        "diagnostics" => a.debug_open = true,
        "actions" => {
            a.action_menu = true;
            a.focus_input = false;
        }
        "settings" => a.transient = Some("Settings".into()),
        "status" => a.transient = Some("Status details\nSaved material".into()),
        "search" => a.search_open = true,
        "export" => a.export_path = Some(Default::default()),
        "plan" => a.session.snapshot.preflights.push(plan()),
        "sessions" => a.session_picker = Some(Default::default()),
        "discard" => {
            a.input.apply(EditorAction::Insert("keep".into())).unwrap();
            a.request_quit();
        }
        "help" => a.help = Some(HelpState::read_only(HelpContext::Composer)),
        "help-filter" => {
            let mut h = HelpState::read_only(HelpContext::Composer);
            h.filtering = true;
            a.help = Some(h);
        }
        "transcript" => a.focus_input = false,
        "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
        "palette-running" => {
            a.palette = Some(squad_tui::palette::Palette::from_app(&a));
            a.session.snapshot.participants.push(Presence {
                nick: "alpha".parse().unwrap(),
                status: PresenceStatus::Thinking,
                work_id: Some(WorkId::new()),
                queue_depth: 0,
                error_code: None,
                observed_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            });
        }
        "composer" => (),
        _ => panic!("unknown surface"),
    }
    a
}

#[test]
fn modal_footer_never_advertises_search_focus_or_live_keys_consumed_by_dispatch() {
    for name in [
        "participants",
        "diagnostics",
        "actions",
        "settings",
        "status",
        "search",
        "export",
        "plan",
        "sessions",
        "discard",
        "help",
        "help-filter",
    ] {
        let a = surface(name);
        let footer = squad_tui::ui::room_key_help(&a);
        for (label, code, modifiers) in [
            ("Ctrl+F", KeyCode::Char('f'), KeyModifiers::CONTROL),
            ("F6", KeyCode::F(6), KeyModifiers::NONE),
        ] {
            if name == "search" && label == "Ctrl+F" {
                continue;
            }
            let mut a = surface(name);
            let focus = a.focus_input;
            let searching = a.search_open;
            press(&mut a, code, modifiers);
            assert_eq!(
                (a.focus_input, a.search_open),
                (focus, searching),
                "fixture no longer swallows {label}: {name}"
            );
            assert!(
                !footer.contains(label),
                "{name} advertises swallowed {label}: {footer}"
            );
        }
        assert!(!footer.contains("back to live"));
    }
    for name in ["composer", "transcript"] {
        let mut a = surface(name);
        assert!(squad_tui::ui::room_key_help(&a).contains("F6"));
        let before = a.focus_input;
        press(&mut a, KeyCode::F(6), KeyModifiers::NONE);
        assert_ne!(a.focus_input, before);
    }
}

#[test]
fn plan_help_and_footer_follow_actual_approval_cancel_and_interrupt_dispatch() {
    // This base deliberately documents the old recovery Enter exception. When the
    // confirmation owner lands its repair, this contract requires copy review too.
    assert!(
        help::topic(HelpContext::Confirm)
            .summary
            .contains("do not use Enter above your confirmation limit")
    );
    for recovery in [false, true] {
        for code in [
            KeyCode::Enter,
            KeyCode::Char('y'),
            KeyCode::Char('n'),
            KeyCode::Char('q'),
            KeyCode::Char('c'),
        ] {
            let mut a = surface("plan");
            a.recovery_review = recovery;
            let footer = squad_tui::ui::room_key_help(&a);
            assert!(footer.contains("Ctrl+C cancel plan") && !footer.contains("Ctrl+C quit"));
            let modifiers = if code == KeyCode::Char('c') {
                KeyModifiers::CONTROL
            } else {
                KeyModifiers::NONE
            };
            press(&mut a, code, modifiers);
            let approves = code == KeyCode::Char('y') || (code == KeyCode::Enter && recovery);
            assert_eq!(
                matches!(a.pending, Some(Request::ContestConfirm { .. })),
                approves,
                "{code:?} recovery={recovery}"
            );
            assert_eq!(
                matches!(a.pending, Some(Request::ContestCancel { .. })),
                !approves
            );
            assert!(!a.quit);
        }
    }
}

#[test]
fn discard_and_idle_quit_footer_agree_with_dispatch() {
    for code in [
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Char('n'),
        KeyCode::Char('y'),
    ] {
        let mut a = surface("discard");
        let footer = squad_tui::ui::room_key_help(&a);
        assert!(
            footer.contains("Enter/Esc/n keep editing") && footer.contains("y discard and quit")
        );
        press(&mut a, code, KeyModifiers::NONE);
        assert_eq!(a.quit, code == KeyCode::Char('y'));
        if !a.quit {
            assert_eq!(a.input.text(), "keep");
        }
    }
    for draft in [false, true] {
        let mut a = app();
        if draft {
            a.input.apply(EditorAction::Insert("keep".into())).unwrap();
        }
        assert_eq!(
            squad_tui::ui::room_key_help(&a).contains("confirm quit"),
            draft
        );
        press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(a.quit, !draft);
        assert_eq!(a.quit_confirmation, draft);
    }
}

#[test]
fn waiting_plan_footer_omits_approval_while_dispatch_ignores_it() {
    let mut a = surface("plan");
    a.awaiting_ack = true;
    let footer = squad_tui::ui::room_key_help(&a);
    assert!(footer.contains("Waiting for acknowledgement"));
    assert!(!footer.contains("y approve"));
    press(&mut a, KeyCode::Char('y'), KeyModifiers::NONE);
    assert!(a.pending.is_none() && !a.quit);
}

#[test]
fn global_exit_claims_follow_dispatch_on_every_shared_room_owner() {
    for name in [
        "composer",
        "transcript",
        "participants",
        "diagnostics",
        "actions",
        "settings",
        "status",
        "search",
        "export",
        "sessions",
        "help",
    ] {
        for draft in [false, true] {
            let mut a = surface(name);
            if draft {
                a.input
                    .apply(EditorAction::Insert("retained".into()))
                    .unwrap();
            }
            let confirmation = draft || name == "export";
            assert_eq!(
                squad_tui::ui::interrupt_hint(&a).contains("confirm quit"),
                confirmation,
                "{name}"
            );
            press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
            assert_eq!(a.quit_confirmation, confirmation, "{name} draft={draft}");
            assert_eq!(a.quit, !confirmation, "{name} draft={draft}");
            assert!(a.pending.is_none());
        }
    }
}

#[test]
fn running_work_interrupt_claims_stop_before_exit_on_every_shared_room_owner() {
    for name in [
        "composer",
        "transcript",
        "participants",
        "diagnostics",
        "actions",
        "settings",
        "status",
        "search",
        "export",
        "sessions",
        "help",
    ] {
        let mut a = surface(name);
        a.input
            .apply(EditorAction::Insert("retained".into()))
            .unwrap();
        a.session.snapshot.participants.push(Presence {
            nick: "alpha".parse().unwrap(),
            status: PresenceStatus::Thinking,
            work_id: Some(WorkId::new()),
            queue_depth: 0,
            error_code: None,
            observed_at: "2026-12-04T00:00:00Z".parse().unwrap(),
        });
        assert!(a.session.execution_in_flight(), "{name}: running fixture");
        assert_eq!(squad_tui::ui::interrupt_hint(&a), "Ctrl+C stop");
        press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(matches!(a.pending, Some(Request::Stop { .. })), "{name}");
        assert!(!a.quit && !a.quit_confirmation, "{name}");
        assert_eq!(a.input.text(), "retained");
    }
}

#[test]
fn paused_modal_footers_never_claim_end_resumes_the_transcript() {
    use ratatui::{Terminal, backend::TestBackend};
    for name in [
        "search",
        "export",
        "participants",
        "diagnostics",
        "settings",
        "status",
        "help",
        "help-filter",
    ] {
        let mut a = surface(name);
        a.session.transcript.follow = false;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let row: String = (0..120)
            .map(|x| terminal.backend().buffer()[(x, 39)].symbol())
            .collect();
        assert!(!row.contains("End: back to live"), "{name}: {row}");
        press(&mut a, KeyCode::End, KeyModifiers::NONE);
        assert!(
            !a.session.transcript.follow,
            "{name}: fixture no longer owns End"
        );
    }
}

#[test]
fn running_escape_footer_probes_reply_contest_and_notice_precedence() {
    fn running(contest: bool) -> App {
        let mut a = app();
        a.session.snapshot.participants.push(Presence {
            nick: "alpha".parse().unwrap(),
            status: PresenceStatus::Thinking,
            work_id: Some(WorkId::new()),
            queue_depth: 0,
            error_code: None,
            observed_at: "2026-12-04T00:00:00Z".parse().unwrap(),
        });
        if contest {
            a.session.snapshot.context.active_contest =
                Some(ContestState::Selection(ContestSelectionState {
                    contest_id: ContestId::new(),
                    kind: ContestKind::Debate,
                    state: ContestSelectionStatus::CollectingAnswers,
                    state_version: 1,
                    question_message_id: MessageId::new(),
                    addressed: vec!["alpha".parse().unwrap()],
                    answers: vec![],
                    required_picks: 2,
                }));
        }
        a
    }
    for contest in [false, true] {
        for notice in [false, true] {
            for paused in [false, true] {
                let mut a = running(contest);
                a.notice = notice.then(|| "Read this first".into());
                a.session.transcript.follow = !paused;
                let controls = squad_tui::ui::room_key_help(&a);
                let fitted = squad_tui::ui::fit_room_footer(&a, &controls, 80);
                assert!(unicode_width::UnicodeWidthStr::width(fitted.as_str()) <= 80);
                for part in controls
                    .split(" · ")
                    .filter(|p| p.contains("Esc") || p.contains("Ctrl+C"))
                {
                    assert!(
                        fitted.contains(part),
                        "critical running control clipped: {fitted}"
                    );
                }
            }
        }
    }
    let mut a = running(false);
    assert!(squad_tui::ui::room_key_help(&a).contains("Esc: stop this reply"));
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
    let mut a = running(true);
    assert!(squad_tui::ui::room_key_help(&a).contains("Esc twice: stop the contest"));
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(a.pending.is_none() && a.stop_confirmation.is_some());
    assert!(squad_tui::ui::room_key_help(&a).contains("Esc: stop the contest"));
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
    for contest in [false, true] {
        let mut a = running(contest);
        a.notice = Some("Read this first".into());
        assert!(squad_tui::ui::room_key_help(&a).contains("Esc: dismiss notice; work continues"));
        press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
        assert!(a.pending.is_none() && a.notice.is_none());
    }
}

// Discover key identities from advertised text, including unregistered function
// keys. Expected capabilities come from App.handle observations, not a key table.
fn advertised(text: &str) -> Vec<KeyEvent> {
    let mut keys = Vec::new();
    for token in text.split(|c: char| {
        !(c.is_alphanumeric()
            || c == '+'
            || c == '?'
            || c == '↑'
            || c == '↓'
            || c == '$'
            || c == '@')
    }) {
        let event = match token {
            "PageUp" => Some(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE)),
            "PageDown" => Some(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE)),
            "↑" => Some(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
            "↓" => Some(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
            _ => help::bindings::parse(token)
                .map(|b| KeyEvent::new(b.code, b.modifiers))
                .or_else(|| {
                    token
                        .strip_prefix('F')
                        .and_then(|n| n.parse::<u8>().ok())
                        .map(|n| KeyEvent::new(KeyCode::F(n), KeyModifiers::NONE))
                })
                .or_else(|| {
                    for (prefix, modifier) in [
                        ("Ctrl+", KeyModifiers::CONTROL),
                        ("Alt+", KeyModifiers::ALT),
                    ] {
                        if let Some(c) = token
                            .strip_prefix(prefix)
                            .filter(|s| s.chars().count() == 1)
                            .and_then(|s| s.chars().next())
                        {
                            return Some(KeyEvent::new(
                                KeyCode::Char(c.to_ascii_lowercase()),
                                modifier,
                            ));
                        }
                    }
                    None
                })
                .or_else(|| {
                    let mut chars = token.chars();
                    let c = chars.next()?;
                    (chars.next().is_none() && c.is_ascii())
                        .then(|| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
                }),
        };
        if let Some(event) = event
            && !keys.contains(&event)
        {
            keys.push(event);
        }
    }
    keys
}
fn observe(a: &mut App) -> String {
    // Render with a fixed clock to settle derived viewport state, then observe
    // public state and emitted requests. Dirty/redraw flags are not evidence.
    use ratatui::{Terminal, backend::TestBackend};
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    let screen: String = t
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    serde_json::json!({"screen": screen, "review": squad_tui::review_state::snapshot(a), "notice": a.notice, "palette_notice":a.palette.as_ref().and_then(|p|p.notice.as_deref()), "pending": a.pending, "input":a.input.text(), "export": a.export_path.as_ref().map(|e|(e.text(),e.cursor())), "search":a.search.query, "selected":a.msg_selected, "quit_confirmation":a.quit_confirmation, "debug":a.debug_open, "detail":a.composed.verdict_expanded, "transient":a.transient, "copy": a.pending_copy.is_some(), "save":a.pending_save.is_some(), "write":a.pending_export.is_some(), "status_scroll":a.status_scroll,"guidance":a.guided.enabled,"full_list":a.now_what.menu.as_ref().map(|m|m.full_list),"admission_selected":a.readiness_admission.selected,"recovery_scroll":a.recovery_scroll,"chain_review":a.guided_chain_review.is_some(),"error_payload":a.session.error_payload,"session_picker":a.session_picker.as_ref().map(|p|match &p.edit { squad_tui::session_picker::PickerEdit::Browse=>serde_json::json!({"selected":p.selected,"notice":p.notice}),squad_tui::session_picker::PickerEdit::Rename{text,cursor}=>serde_json::json!({"name":text,"cursor":cursor,"notice":p.notice}),squad_tui::session_picker::PickerEdit::Delete{choice,..}=>serde_json::json!({"choice":choice,"notice":p.notice})})}).to_string()
}
fn populated(name: &str, key: KeyEvent) -> App {
    let mut a = surface(name);
    a.viewport_size = Size::new(80, 24);
    a.input
        .apply(EditorAction::Insert("/help forecast".into()))
        .unwrap();
    for i in 0..80 {
        a.session.transcript.complete(
            MessageId::new(),
            Actor::Me,
            i,
            format!("search target {i}\n{}", "retained text\n".repeat(3)),
        );
    }
    if name == "search" {
        a.search.query = "search".into();
        a.refresh_search();
    }
    if name == "export" {
        a.export_scope = Some((ExportScope::Room, None));
        a.export_path
            .as_mut()
            .unwrap()
            .apply(EditorAction::Insert("/tmp/squad-help-probe.md".into()))
            .unwrap();
    }
    if let Some(p) = a.palette.as_mut() {
        p.query = if matches!(key.code, KeyCode::Enter | KeyCode::Backspace) {
            "no-such-action-zz".into()
        } else {
            String::new()
        };
        p.selected = 20;
    }
    if let Some(h) = a.help.as_mut() {
        h.selected = 1;
        if h.filtering {
            h.filter = "topic".into();
        }
    }
    a.composed.participants.focused = 1;
    a.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
        .map(|n| n.parse().unwrap())
        .into();
    if key.code == KeyCode::PageDown {
        press(&mut a, KeyCode::PageUp, KeyModifiers::NONE);
    }
    a
}
#[test]
fn every_discovered_room_footer_key_has_a_live_dispatch_effect() {
    for name in [
        "composer",
        "transcript",
        "search",
        "export",
        "participants",
        "diagnostics",
        "settings",
        "status",
        "actions",
        "plan",
        "discard",
        "help",
        "help-filter",
        "palette",
        "palette-running",
    ] {
        let a = populated(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        let footer = squad_tui::ui::fit_room_footer(&a, &squad_tui::ui::room_key_help(&a), 80);
        for key in advertised(&footer) {
            let mut a = populated(name, key);
            let before = observe(&mut a);
            a.handle(Event::Key(key), Duration::ZERO);
            assert_ne!(
                observe(&mut a),
                before,
                "{name}: advertised inert {key:?}: {footer}"
            );
        }
    }
}
#[test]
fn eighty_columns_preserve_every_critical_room_action() {
    for name in [
        "composer",
        "search",
        "export",
        "participants",
        "diagnostics",
        "settings",
        "status",
        "plan",
        "discard",
        "help",
        "help-filter",
        "palette",
        "palette-running",
    ] {
        for paused in [false, true] {
            let mut a = populated(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
            a.session.transcript.follow = !paused;
            let controls = squad_tui::ui::room_key_help(&a);
            let fitted = squad_tui::ui::fit_room_footer(&a, &controls, 80);
            assert!(
                unicode_width::UnicodeWidthStr::width(fitted.as_str()) <= 80,
                "{name}: {fitted}"
            );
            for part in controls.split(" · ").filter(|p| {
                p.contains("Esc")
                    || p.contains("Enter")
                    || p.contains("Ctrl+C")
                    || p.starts_with("y ")
                    || p.starts_with("n ")
            }) {
                assert!(
                    fitted.contains(part),
                    "{name}: lost critical {part}: {fitted}"
                );
            }
        }
    }
}

fn topic_origin(context: HelpContext, key: KeyEvent) -> Option<App> {
    use HelpContext::*;
    use squad_tui::guided::{Door, Screen};
    // These run in CLI-owned terminal loops before an App exists, or are stored
    // reference pages with no live origin. Their source checks are listed in
    // docs/reports/help-truth/recheck.md; no default accepts new contexts.
    if matches!(
        context,
        Startup
            | MissingKey
            | RoomLocked
            | WizardKey
            | ModelPicker
            | ScanConsent
            | ModelScan
            | KeyCheck
            | CatalogWait
            | CreditsLink
    ) {
        return None;
    }
    if context == GuidedMenus && key.code == KeyCode::Tab {
        let mut a = topic_origin(ResultMenu, key).unwrap();
        a.now_what.menu.as_mut().unwrap().folded_primary = Some(0);
        return Some(a);
    }
    let mut a = populated(
        match context {
            Palette => "palette",
            Search => "search",
            ExportPath => "export",
            Confirm => "plan",
            QuitConfirm => "discard",
            Participants => "participants",
            Debug => "diagnostics",
            Settings => "settings",
            StatusDetails => "status",
            Sessions => "sessions",
            Transcript | Retry | Actions | Grid | Detail | TraceClaim | Verdict | Reports
            | Case | CensusReport | CrosscheckReport | SurveyReport | ProbeReport => "transcript",
            _ => "composer",
        },
        key,
    );
    // Real committed records let cursor/navigation keys move rather than relying
    // on a request flag or an arbitrary empty-state notice.
    for seq in 1..=8 {
        let event = CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::Me,
                recipients: vec![Recipient::Me],
                created_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            },
            content: EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new(format!("retained message {seq}")).unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: format!("retained message {seq}"),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
                commit_index: 0,
                commit_size: 1,
            },
        };
        a.session.reduce(
            FeedItem::Committed(event),
            squad_tui::fx::FeedOrigin::Live,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::new(),
        );
    }
    let id = help::topic(context).id;
    let mode = format!("${id}");
    if help::mode_input_context(&mode) == context {
        a.guided.screen = Some(Screen::Input(Door::Build, mode));
        return Some(a);
    }
    match context {
        GuidedStart | GuidedMenus => a.guided.screen = Some(Screen::Start),
        GuidedBuild => a.guided.screen = Some(Screen::Modes(Door::Build)),
        GuidedBreak => a.guided.screen = Some(Screen::Modes(Door::Break)),
        GuidedMaterial => a.guided.screen = Some(Screen::Input(Door::Build, "$forge".into())),
        GuidedParticipants => {
            a.input.apply(EditorAction::SelectAll).unwrap();
            a.input
                .apply(EditorAction::Insert("alpha beta gamma".into()))
                .unwrap();
            a.guided.screen = Some(Screen::Participants(
                Door::Build,
                "$forge".into(),
                "brief".into(),
            ));
        }
        GuidedOffer => a.guided.screen = Some(Screen::Offer),
        Typeahead => {
            a.input.apply(EditorAction::SelectAll).unwrap();
            a.input.apply(EditorAction::Insert("/".into())).unwrap();
            a.refresh_preview();
            a.completion_open = true;
            a.completion.items = vec!["/help".into(), "/models".into(), "/who".into()];
            a.completion.replace = 0..1;
            a.completion.selected = 1;
        }
        AdmissionWaiting => a.awaiting_ack = true,
        TooSmall => a.viewport_size = Size::new(79, 23),
        Error => a.session.last_error = Some("Read this cause".into()),
        PatchRunning => {
            a.session.snapshot.participants.push(Presence {
                nick: "alpha".parse().unwrap(),
                status: PresenceStatus::Thinking,
                work_id: Some(WorkId::new()),
                queue_depth: 0,
                error_code: None,
                observed_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            });
        }
        StatusDetails => {
            a.transient = Some(format!(
                "Status details\n{}",
                "retained details\n".repeat(100)
            ));
            a.status_scroll = 10;
        }
        Transcript | Retry | Actions => {
            a.focus_input = false;
            a.msg_focus = a.session.snapshot.events.get(3).map(|e| e.base.id);
            if context == Actions {
                a.action_menu = true;
            }
        }
        ThemePicker => {
            static THEMES: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
            let dir = THEMES.get_or_init(|| tempfile::tempdir().unwrap());
            a.theme_picker = Some(squad_tui::theme::picker::Picker::new(
                &a.theme,
                dir.path().to_owned(),
            ));
        }
        ReadinessGate => {
            a.readiness_admission.pending = Some(Request::Stop {
                request_id: EventId::new(),
                target: None,
            });
            a.readiness_admission.members = vec!["alpha".into()];
            a.readiness_admission.selected = if key.code == KeyCode::Enter { 2 } else { 1 };
        }
        FreeQuota => {
            a = quota_fixture::app(4_102_444_800_000);
            quota_fixture::quote(&mut a);
        }
        ResultMenu | FollowupConfirm | ResultReader => {
            let mut result = squad_tui::now_what::ResultPlan {
                repeat: None,
                chain: None,
                id: ContestId::new(),
                kind: ContestKind::Tournament,
                question: "A plan".into(),
                rematch_prompt: "A plan".into(),
                rematch_command: None,
                plan: Some("A retained plan".into()),
                action: None,
                champion: None,
                members: vec!["alpha".into(), "beta".into(), "gamma".into()],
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
            a.now_what.menu.as_mut().unwrap().selected = 1;
            if context == FollowupConfirm {
                press(&mut a, KeyCode::Char('w'), KeyModifiers::NONE);
                assert!(
                    a.now_what.confirmation.is_some(),
                    "follow-up fixture did not open quote"
                );
                a.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                    estimate: DebateEstimate {
                        estimated_usd: 0.,
                        reserved_usd: 0.,
                        remaining_usd: 10.,
                        model_calls: 1,
                    },
                    approval: None,
                }));
                a.pending = None;
            }
            if context == ResultReader {
                a.now_what.reading = true;
                let mut renderer = squad_tui::markdown::MarkdownRenderer::new();
                renderer.update("guard", &"retained\n\n".repeat(100), true, 80);
                a.now_what.reader_markdown = Some(renderer);
                a.now_what.reader_height = 10;
                a.now_what.read_scroll = 20;
                a.now_what.reader_details = Some("Technical details".into());
            }
        }
        Composer | Search | ExportPath | Confirm | QuitConfirm | Participants | Debug
        | Settings | Grid | Detail | TraceClaim | Verdict | Reports | Case | CensusReport
        | CrosscheckReport | SurveyReport | ProbeReport | Palette | Commands | Pick | HumanStep
        | Sessions | ModelCheck => {}
        _ => {
            panic!("new context needs an origin fixture or explicit pre-App exception: {context:?}")
        }
    }
    Some(a)
}
#[path = "support/quota_fixture.rs"]
mod quota_fixture;
// Explicit pre-App/stored-reference exceptions. This is the only key table:
// those asynchronous CLI loops require a real TerminalGuard and cannot be
// invoked through App.handle without changing the dispatcher API.
fn external_keys(context: HelpContext) -> &'static [&'static str] {
    use HelpContext::*;
    match context {
        Startup | WizardKey | ModelPicker | ModelScan | KeyCheck | CatalogWait => &["Ctrl+C", "F1"],
        MissingKey => &["Ctrl+C", "F1"],
        RoomLocked => &["Ctrl+C"],
        ScanConsent => &["f", "a", "Esc", "q", "?"],
        CreditsLink => &["Enter", "Esc", "q", "F1", "Ctrl+C"],
        _ => panic!("unlisted external key exception: {context:?}"),
    }
}
#[test]
fn each_structured_topic_key_requires_observable_origin_dispatch() {
    let mut probed = 0;
    let mut inert = Vec::new();
    for &context in HelpContext::ALL {
        for &(label, _) in help::topic(context).keys {
            let binding = help::bindings::parse(label).expect("key identity");
            let key = KeyEvent::new(binding.code, binding.modifiers);
            if context == HelpContext::FreeQuota && key.code == KeyCode::Esc {
                continue;
            } // intentional stay/no-op: free_quota.rs Esc arm
            let Some(mut a) = topic_origin(context, key) else {
                assert!(
                    external_keys(context).contains(&label),
                    "unreviewed external key {context:?}: {label}"
                );
                continue;
            };
            let before = observe(&mut a);
            a.handle(Event::Key(key), Duration::ZERO);
            if observe(&mut a) == before {
                inert.push(format!("{context:?}: {label}"));
            }
            probed += 1;
        }
    }
    assert!(inert.is_empty(), "inert advertised topic keys: {inert:?}");
    println!("{probed} structured topic key probes across App origins");
    assert!(probed > 150, "lost topic probe coverage: {probed}");
}

#[path = "support/saved_followups.rs"]
mod saved_followups;

#[test]
fn discovered_dead_function_key_cannot_hide_behind_registry_membership() {
    let key = KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE);
    assert!(advertised("Esc close · F10 do nothing").contains(&key));
    let unknown_letter = KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE);
    assert!(advertised("z do nothing").contains(&unknown_letter));
    let mut diagnostic = populated("diagnostics", unknown_letter);
    let before = observe(&mut diagnostic);
    diagnostic.handle(Event::Key(unknown_letter), Duration::ZERO);
    assert_eq!(observe(&mut diagnostic), before);
    for name in [
        "composer",
        "search",
        "export",
        "participants",
        "diagnostics",
        "settings",
        "status",
        "plan",
        "help",
        "help-filter",
        "palette",
        "palette-running",
    ] {
        let mut a = populated(name, key);
        let before = observe(&mut a);
        a.handle(Event::Key(key), Duration::ZERO);
        assert_eq!(
            observe(&mut a),
            before,
            "fixture unexpectedly implements F10: {name}"
        );
    }
}
#[test]
fn named_function_and_control_keys_in_topic_prose_use_live_origins() {
    let mut inert = Vec::new();
    for &context in HelpContext::ALL {
        let t = help::topic(context);
        for prose in std::iter::once(t.summary).chain(t.tips.iter().copied()) {
            for key in advertised(prose).into_iter().filter(|k| {
                matches!(k.code, KeyCode::F(_))
                    || k.modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            }) {
                let origin = if (context == HelpContext::Palette
                    && prose.contains("from the room when no modal")
                    || context == HelpContext::Sessions && prose.contains("From the room"))
                    && key.code == KeyCode::Char('p')
                {
                    HelpContext::Composer
                } else {
                    context
                };
                let Some(mut a) = topic_origin(origin, key) else {
                    continue;
                };
                let before = observe(&mut a);
                a.handle(Event::Key(key), Duration::ZERO);
                if observe(&mut a) == before {
                    inert.push(format!("{context:?}: {key:?}"));
                }
            }
        }
    }
    assert!(inert.is_empty(), "inert keys in help prose: {inert:?}");
}
fn chain_wait_fixture() -> App {
    let mut a = app();
    a.guided.enabled = true;
    let mut p = plan();
    if let PendingPreflight::Contest(p) = &mut p {
        p.settings = serde_json::json!({"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.0,"reservedUsd":3.0,"unavailable":null},{"stage":"attack","firstPassBoundUsd":1.0,"reservedUsd":2.0,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":6.2,"remainingUsd":10.,"affordable":true,"nextStageAffordable":true,"method":"Offline footer test."}});
    }
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: p,
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(a.guided_chain_review.is_some());
    press(&mut a, KeyCode::Char('f'), KeyModifiers::NONE);
    assert!(a.guided_chain_review.is_some());
    a
}
#[test]
fn roster_acknowledgement_only_advertises_live_interrupt_and_wait() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut a = chain_wait_fixture();
    a.viewport_size = Size::new(80, 24);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(text.contains("Keep waiting is recommended") && text.contains("Ctrl+C"));
    assert!(
        !text.contains("Esc/q") && !text.contains("F1 Help") && !text.contains("3/t"),
        "{text}"
    );
    for key in [KeyCode::Esc, KeyCode::F(1), KeyCode::Char('q')] {
        let mut a = chain_wait_fixture();
        let before = observe(&mut a);
        press(&mut a, key, KeyModifiers::NONE);
        assert_eq!(observe(&mut a), before);
    }
    let mut a = chain_wait_fixture();
    let before = observe(&mut a);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_ne!(observe(&mut a), before);
}
#[test]
fn refreshed_quote_footer_says_selected_choice_and_back_does_not_run() {
    let key = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    let mut a = topic_origin(HelpContext::FollowupConfirm, key).unwrap();
    let hint = &a.now_what.menu.as_ref().unwrap().hint;
    assert!(
        hint.contains("Enter selected choice") && hint.contains("draft asks"),
        "{hint}"
    );
    for line in hint.lines() {
        assert!(unicode_width::UnicodeWidthStr::width(line) <= 76);
    }
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert!(a.now_what.confirmation.is_none() && a.pending.is_none());
}

fn component_fixture(name: &str, key: KeyEvent) -> App {
    use squad_tui::session_picker::{PickerEdit, SessionEntry};
    match name {
        "sessions-browse" | "sessions-rename" | "sessions-delete" => {
            let mut a = populated("sessions", key);
            a.session_id = Some("current".into());
            let picker = a.session_picker.as_mut().unwrap();
            picker.entries = vec![SessionEntry {
                id: "current".into(),
                label: "Current".into(),
                unavailable: false,
            }];
            picker.edit = match name {
                "sessions-rename" => PickerEdit::Rename {
                    text: "Editable name".into(),
                    cursor: 8,
                },
                "sessions-delete" => PickerEdit::Delete {
                    choice: if key.code == KeyCode::Enter { 0 } else { 1 },
                    files: "Fixture path".into(),
                },
                _ => PickerEdit::Browse,
            };
            a
        }
        "recovery" => {
            let mut a = populated("composer", key);
            a.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"INVALID_COMMAND","text":"Fixture refusal","retryable":false})).unwrap());
            squad_tui::recovery::ensure_decision(&mut a);
            a.recovery_scroll = 10;
            a
        }
        "palette-empty" | "palette-one" | "palette-disabled" => {
            let mut a = populated("palette", key);
            let p = a.palette.as_mut().unwrap();
            p.selected = 0;
            p.notice = None;
            if name == "palette-empty" {
                p.query = "no-such-action-zz".into();
            } else {
                let entry = p
                    .entries
                    .iter()
                    .find(|e| e.unavailable.is_some() == (name == "palette-disabled"))
                    .unwrap()
                    .clone();
                p.entries = vec![entry];
                p.query.clear();
            }
            a
        }
        "chain-recovery" => {
            let mut a = populated("composer", key);
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("plan-chains.json"), "invalid fixture").unwrap();
            a.configure_plan_chains(dir.path());
            if key.code == KeyCode::Enter {
                a.now_what.menu.as_mut().unwrap().selected = 2;
            }
            a
        }
        "followup-recovery" => {
            let mut a = topic_origin(HelpContext::ResultMenu, key).unwrap();
            a.show_followup_recovery(squad_tui::now_what::Action::Prd, "Fixture refusal".into());
            a.now_what.menu.as_mut().unwrap().selected =
                if key.code == KeyCode::Down { 0 } else { 1 };
            a
        }
        "readiness" => topic_origin(HelpContext::ReadinessGate, key).unwrap(),
        "result-menu" => topic_origin(HelpContext::ResultMenu, key).unwrap(),
        "quote-menu" => topic_origin(HelpContext::FollowupConfirm, key).unwrap(),
        "theme" => topic_origin(HelpContext::ThemePicker, key).unwrap(),
        _ => panic!("unknown component: {name}"),
    }
}
fn component_footer(a: &App, name: &str) -> String {
    match name {
        "sessions-browse" | "sessions-rename" | "sessions-delete" => {
            squad_tui::session_picker::footer(&a.session_picker.as_ref().unwrap().edit).into()
        }
        "recovery" => {
            squad_tui::recovery::footer(squad_tui::recovery::decision(a).unwrap().options.len())
                .into()
        }
        "palette-empty" | "palette-one" | "palette-disabled" => {
            squad_tui::widgets::palette::footer(a.palette.as_ref().unwrap())
        }
        "readiness" => squad_tui::readiness_admission::footer()
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(" · "),
        "result-menu" | "quote-menu" | "chain-recovery" | "followup-recovery" => {
            a.now_what.menu.as_ref().unwrap().hint.clone()
        }
        "theme" => a.theme_picker.as_ref().unwrap().menu.hint.clone(),
        _ => unreachable!(),
    }
}
#[test]
fn every_discovered_component_footer_key_has_a_live_dispatch_effect() {
    let mut inert = Vec::new();
    for name in [
        "sessions-browse",
        "sessions-rename",
        "sessions-delete",
        "recovery",
        "readiness",
        "result-menu",
        "quote-menu",
        "chain-recovery",
        "followup-recovery",
        "palette-empty",
        "palette-one",
        "palette-disabled",
        "theme",
    ] {
        let a = component_fixture(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        let footer = component_footer(&a, name);
        for key in advertised(&footer) {
            let mut a = component_fixture(name, key);
            let before = observe(&mut a);
            a.handle(Event::Key(key), Duration::ZERO);
            if observe(&mut a) == before {
                inert.push(format!("{name}: {key:?}"));
            }
        }
    }
    assert!(inert.is_empty(), "inert component footer keys: {inert:?}");
}
#[test]
fn component_critical_controls_are_fully_drawn_at_eighty_columns() {
    use ratatui::{Terminal, backend::TestBackend};
    for name in [
        "sessions-browse",
        "sessions-rename",
        "sessions-delete",
        "recovery",
        "readiness",
        "result-menu",
        "quote-menu",
        "chain-recovery",
        "followup-recovery",
        "palette-empty",
        "palette-one",
        "palette-disabled",
        "theme",
    ] {
        let mut a = component_fixture(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        a.viewport_size = Size::new(80, 24);
        let footer = component_footer(&a, name);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let raw: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        let prose = raw
            .replace(['│', '╭', '╰', '╮', '╯', '└', '┘'], " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for line in footer.lines() {
            for part in line
                .split(" · ")
                .filter(|p| p.contains("Esc") || p.contains("Enter") || p.contains("Ctrl+C"))
            {
                let normalized = part.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    prose.contains(&normalized),
                    "{name}: critical control clipped: {normalized}\n{prose}"
                );
            }
        }
    }
}

#[test]
fn small_reader_fallback_advertises_a_live_exit() {
    use ratatui::{Terminal, backend::TestBackend};
    for code in [KeyCode::Esc, KeyCode::F(1)] {
        let mut a = surface("help");
        a.viewport_size = Size::new(50, 14);
        let mut t = Terminal::new(TestBackend::new(50, 14)).unwrap();
        t.draw(|f| {
            squad_tui::widgets::help::render(a.help.as_ref().unwrap(), f.area(), f.buffer_mut())
        })
        .unwrap();
        let text: String = t
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Esc/F1 closes help"), "{text}");
        press(&mut a, code, KeyModifiers::NONE);
        assert!(a.help.is_none());
    }
}

#[test]
fn rendered_guided_footer_keys_use_the_live_owner() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut inert = Vec::new();
    for &context in HelpContext::ALL {
        let id = help::topic(context).id;
        let mode = format!("${id}");
        if !matches!(
            context,
            HelpContext::GuidedStart
                | HelpContext::GuidedBuild
                | HelpContext::GuidedBreak
                | HelpContext::GuidedMaterial
                | HelpContext::GuidedParticipants
                | HelpContext::GuidedOffer
        ) && help::mode_input_context(&mode) != context
        {
            continue;
        }
        let mut a =
            topic_origin(context, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE)).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(160, 50)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let buffer = terminal.backend().buffer();
        for row in buffer.content.chunks(160) {
            let line: String = row.iter().map(|c| c.symbol()).collect();
            if !line.contains(" · ")
                || !(line.contains("Esc") || line.contains("Ctrl+C") || line.contains("F1"))
            {
                continue;
            }
            for key in advertised(&line) {
                let mut a = topic_origin(context, key).unwrap();
                let before = observe(&mut a);
                a.handle(Event::Key(key), Duration::ZERO);
                if observe(&mut a) == before {
                    inert.push(format!("{context:?}: {key:?}: {line}"));
                }
            }
        }
    }
    assert!(
        inert.is_empty(),
        "inert rendered guided footer keys: {inert:?}"
    );
}

#[test]
fn completed_result_footer_always_preserves_the_way_out() {
    for scope in [
        "bass_ackwards_prd",
        "negative_nancy",
        "tournament",
        "debate",
    ] {
        for follow in [false, true] {
            let row = squad_tui::ui::completion_hints(scope, 80, follow);
            assert!(row.starts_with("Esc dismiss · Ctrl+C stop/quit"), "{row}");
            assert!(unicode_width::UnicodeWidthStr::width(row.as_str()) <= 80);
        }
    }
}

#[test]
fn recovery_help_replaces_retained_transcript_and_chain_topics() {
    use ratatui::{Terminal, backend::TestBackend};
    for name in ["recovery", "chain-recovery"] {
        let mut a = component_fixture(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        a.focus_input = false;
        press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            text.contains(if name == "recovery" {
                "Recovery choices"
            } else {
                "Saved chain recovery"
            }),
            "{text}"
        );
        assert!(
            !text.contains("F6: Focus") && !text.contains("The contest has ended"),
            "{text}"
        );
        press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
        assert!(a.help.is_none());
    }
}
#[test]
fn preflight_labels_respect_focus_and_above_limit_recovery() {
    use squad_tui::widgets::preflight::PreflightView;
    for focus in [false, true] {
        for recovery in [false, true] {
            let mut a = surface("plan");
            a.focus_input = focus;
            a.recovery_review = recovery;
            a.confirmation_limit_usd = 0.5;
            let view = PreflightView {
                plan: plan(),
                pending: false,
            };
            let text = squad_tui::ui::price_review_controls(&a, &view);
            if !focus || recovery {
                assert!(!text.contains("Enter"), "{text}");
            } else {
                assert!(text.contains("Enter edit request"), "{text}");
            }
            assert!(text.contains("cancel"));
            press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
            if !focus {
                assert!(
                    a.pending.is_none(),
                    "transcript Enter must not be advertised as price review"
                );
            } else {
                // This records the current over-limit recovery defect so its owner fix forces copy review.
                assert_eq!(
                    matches!(a.pending, Some(Request::ContestConfirm { .. })),
                    recovery
                );
                assert_eq!(
                    matches!(a.pending, Some(Request::ContestCancel { .. })),
                    !recovery
                );
            }
        }
    }
}
#[test]
fn shared_picker_interrupt_copy_distinguishes_direct_quit() {
    let topic = help::topic(HelpContext::ModelPicker);
    let description = topic
        .keys
        .iter()
        .find(|(key, _)| *key == "Ctrl+C")
        .unwrap()
        .1;
    assert!(description.contains("no-usable recovery: quit directly"));
    assert!(description.contains("Member picker: quit choices"));
    // The CLI terminal-loop exception is reviewed against its separate interrupt arm.
    let dispatcher = include_str!("../../squad-cli/src/wizard/unavailable.rs");
    assert!(dispatcher.contains("Decision::Quit"));
    assert!(dispatcher.contains("interrupted"));
}

#[test]
fn collecting_pick_interrupt_help_describes_stop_and_keeps_room_open() {
    let mut a = app();
    a.session.snapshot.context.active_contest =
        Some(ContestState::Selection(ContestSelectionState {
            contest_id: ContestId::new(),
            kind: ContestKind::Debate,
            state: ContestSelectionStatus::CollectingAnswers,
            state_version: 1,
            question_message_id: MessageId::new(),
            addressed: vec!["alpha".parse().unwrap()],
            answers: vec![],
            required_picks: 2,
        }));
    let text = help::states::selection_surface(&a).unwrap();
    assert!(text.contains("Ctrl+C stops active work") && !text.contains("Ctrl+C exits"));
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
    assert!(!a.quit);
}

#[path = "support/nancy_view.rs"]
mod nancy_footer_fixture;
#[test]
fn paused_completed_room_keeps_escape_and_conditional_quit_visible_at_eighty() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut a = app();
    a.session = nancy_footer_fixture::session(
        squad_protocol::negative_nancy::NegativeNancyStatus::Complete,
    );
    a.session.snapshot.context.active_contest = a
        .session
        .contests
        .values()
        .next()
        .and_then(|v| v.state.clone());
    // The view fixture also needs the committed terminal event used by Esc's dismissal target.
    a.session.snapshot.events.push(CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::Me,
            recipients: vec![Recipient::Me],
            created_at: "2026-12-04T00:00:00Z".parse().unwrap(),
        },
        content: EnvelopePayload::ContestState(
            a.session.snapshot.context.active_contest.clone().unwrap(),
        ),
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    });
    // Known accounting isolates outcome dismissal from the separate unknown-cost notice.
    a.session.snapshot.daily_spend.unknown_calls = 0;
    a.session.transcript.follow = false;
    a.input
        .apply(EditorAction::Insert("Retained draft".into()))
        .unwrap();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let row: String = terminal
        .backend()
        .buffer()
        .content
        .chunks(80)
        .last()
        .unwrap()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(
        row.contains("Esc dismiss") && row.contains("Ctrl+C confirm quit"),
        "{row}"
    );
    press(&mut a, KeyCode::End, KeyModifiers::NONE);
    assert!(a.session.transcript.follow);
    assert!(!a.composed.outcome_bar.is_empty());
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(a.composed.outcome_bar.is_empty());
    assert!(!a.quit && a.pending.is_none());
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let footer: String = terminal
        .backend()
        .buffer()
        .content
        .chunks(80)
        .last()
        .unwrap()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(footer.contains("Ctrl+C confirm quit"), "{footer}");
    assert!(
        !footer.contains("Esc dismiss"),
        "post-dismiss {:?}: {footer}",
        a.escape_action(Duration::ZERO)
    );
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(a.quit_confirmation && !a.quit);
    assert_eq!(a.input.text(), "Retained draft");
}

#[test]
fn palette_dynamic_notice_distinguishes_every_enter_outcome() {
    for name in ["palette-empty", "palette-one", "palette-disabled"] {
        let a = component_fixture(name, KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        let help = HelpState::from_app(&a, HelpContext::Palette);
        let notice = help.notice.unwrap();
        assert!(notice.contains("activates an available row, explains an unavailable row, or clears the filter when there are no matches"), "{notice}");
        assert!(!notice.contains("Enter runs or inserts"));
    }
}

#[test]
fn result_reader_always_draws_escape_and_returns_to_options_at_eighty() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut a = topic_origin(
        HelpContext::ResultReader,
        KeyEvent::new(KeyCode::Null, KeyModifiers::NONE),
    )
    .unwrap();
    a.now_what.result.as_mut().unwrap().saved = Some(squad_tui::save::SavedResult {
        path: "/tmp/guard-retained-result.md".into(),
        markdown: "Retained result\n\n".repeat(40),
        acknowledgement: "saved fixture".into(),
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(text.contains("Esc"), "{text}");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(!a.now_what.reading && a.now_what.menu.is_some());
}

#[test]
fn recovery_origin_does_not_append_composer_or_mode_reference_keys() {
    use ratatui::{Terminal, backend::TestBackend};
    for context in [
        HelpContext::Composer,
        HelpContext::Transcript,
        HelpContext::Debate,
    ] {
        let a = component_fixture("recovery", KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        let help = HelpState::from_app(&a, context);
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&help, f.area(), f.buffer_mut()))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Recovery choices"));
        for stale in [
            "Ctrl+F",
            "F6:",
            "Space:",
            "Enter submits",
            "The contest has ended",
        ] {
            assert!(!text.contains(stale), "{context:?}: {stale}: {text}");
        }
    }
}

#[test]
fn retained_panels_do_not_advertise_approval_they_block() {
    for owner in ["participants", "diagnostics", "settings"] {
        let mut a = surface(owner);
        a.session.snapshot.preflights.push(plan());
        let view = squad_tui::widgets::preflight::PreflightView {
            plan: plan(),
            pending: false,
        };
        let controls = squad_tui::ui::price_review_controls(&a, &view);
        assert!(!controls.contains("Enter") && !controls.contains("Y explicit"));
        assert!(!squad_tui::ui::room_key_help(&a).contains("y approve"));
        let before = observe(&mut a);
        press(&mut a, KeyCode::Char('y'), KeyModifiers::NONE);
        assert_eq!(observe(&mut a), before);
    }
}

#[test]
#[ignore = "pending owner text fix in app.rs add_recovery_help; see third-review.md"]
fn chain_help_does_not_claim_expansion_without_new_visible_actions() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut a = component_fixture(
        "chain-recovery",
        KeyEvent::new(KeyCode::Null, KeyModifiers::NONE),
    );
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    assert!(
        !a.help
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("Tab expands")
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    let paint = |a: &mut App| {
        let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
        t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
            .unwrap();
        t.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    let before = paint(&mut a);
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(
        paint(&mut a),
        before,
        "three choices must not be described as expansion"
    );
}

#[test]
fn key_help_interrupt_copy_states_the_direct_exit_condition() {
    // Real terminal sibling: squad-cli/tests/pty.rs::help_truth_key_entry_interrupt_with_and_without_open_help.
    let topic = help::topic(HelpContext::WizardKey);
    assert!(topic.summary.contains("In key help: Ctrl+C exits directly"));
    assert!(
        topic
            .keys
            .iter()
            .find(|(k, _)| *k == "Ctrl+C")
            .unwrap()
            .1
            .contains("help open: exit")
    );
}

// Freeze every declaration, including prose and command examples. This census
// prevents additions from bypassing review; it is not a semantic approval.
#[test]
fn help_declaration_census_requires_explicit_review() {
    let mut rows = Vec::new();
    for &context in HelpContext::ALL {
        let topic = help::topic(context);
        rows.push(serde_json::json!({"context":format!("{context:?}"),"kind":"summary","text":topic.summary}));
        for text in topic.tips {
            rows.push(
                serde_json::json!({"context":format!("{context:?}"),"kind":"tip","text":text}),
            );
        }
        for (key, text) in topic.keys {
            rows.push(serde_json::json!({"context":format!("{context:?}"),"kind":"key","key":key,"text":text}));
        }
        for (command, text) in topic.commands {
            rows.push(serde_json::json!({"context":format!("{context:?}"),"kind":"command","key":command,"text":text}));
        }
    }
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("support/help_claim_census.json")).unwrap();
    assert_eq!(
        serde_json::json!(rows),
        expected,
        "review every changed declaration against effect contracts and the outstanding gap ledger"
    );
}

#[path = "support/help_semantics.rs"]
mod help_semantics;

#[test]
fn structured_help_claims_assert_the_advertised_effect() {
    let mut proved = 0;
    let mut gaps = Vec::new();
    for &context in HelpContext::ALL {
        for &(label, description) in help::topic(context).keys {
            let binding = help::bindings::parse(label).unwrap();
            let key = KeyEvent::new(binding.code, binding.modifiers);
            if help_semantics::prove(context, key) {
                proved += 1;
            } else {
                gaps.push(format!("{context:?} | {label} | {description}"));
            }
        }
    }
    println!(
        "Effect-specific contracts: {proved}; outstanding structured claims: {}",
        gaps.len()
    );
    // This is an explicit debt ledger, not permission to classify an observable
    // but unrelated change as proof of the help's advertised effect.
    let actual = format!("{}\n", gaps.join("\n"));
    let ledger = include_str!("support/help_semantic_gaps.txt");
    assert_eq!(
        actual, ledger,
        "review changed claims against their handler; add semantic assertions, never an any-change fallback"
    );
}

#[test]
fn ceiling_threshold_copy_stays_pending_until_admission_is_repaired() {
    let pending = include_str!("../../../docs/reports/help-truth/pending-admission-ceiling.md");
    assert!(pending.contains("PENDING_ADMISSION_CEILING_POLICY"));
    assert!(pending.contains("Work whose ceiling exceeds your threshold requires explicit approval; Enter never starts that work."));
    for &context in HelpContext::ALL {
        let t = help::topic(context);
        assert!(
            !t.summary.contains("Enter never starts that work"),
            "{context:?}: pending policy published before behavior changed"
        );
    }
}

#[test]
fn model_details_money_copy_tracks_the_default_limit_in_whole_cents() {
    let topic = help::topic(HelpContext::Participants);
    assert!(
        topic
            .summary
            .starts_with(&format!("FREE models cost ${:.2}.", 0.0))
    );
    let expected = format!(
        "Set SQUAD_DAILY_MAX_USD before starting Squad; 0 allows free models only. The default is ${:.2} per local day in each session. Other tools using your OpenRouter key are not counted here.",
        squad_protocol::constants::DEFAULT_DAILY_MAX_USD
    );
    assert!(topic.tips.contains(&expected.as_str()));
}
