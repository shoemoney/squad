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

/// Capabilities audited against the base dispatch. Unlike the canonical key
/// registry, this table rejects a valid key advertised on the wrong screen.
#[test]
fn risky_topic_key_rows_require_an_audited_origin_handler() {
    use HelpContext::*;
    for &context in HelpContext::ALL {
        for &(key, _) in help::topic(context).keys {
            let allowed = match key {
                "y" => matches!(context, Confirm | QuitConfirm | FollowupConfirm),
                "n" => matches!(context, Confirm | QuitConfirm),
                "c" | "p" => context == FreeQuota,
                "t" => matches!(context, Transcript | Retry),
                "r" | "x" => context == Transcript,
                "q" => matches!(
                    context,
                    GuidedMenus
                        | FollowupConfirm
                        | ThemePicker
                        | FreeQuota
                        | ScanConsent
                        | CreditsLink
                ),
                "Delete" => false, // session rename/delete are prose-qualified, not universal key rows
                "Enter" => matches!(
                    context,
                    Composer
                        | Palette
                        | Search
                        | Typeahead
                        | QuitConfirm
                        | ExportPath
                        | GuidedMenus
                        | GuidedStart
                        | GuidedBuild
                        | GuidedBreak
                        | GuidedMaterial
                        | GuidedParticipants
                        | GuidedOffer
                        | ResultMenu
                        | FollowupConfirm
                        | ThemePicker
                        | CreditsLink
                        | ReadinessGate
                        | Actions
                        | PatchRunning
                        | FreeQuota
                ),
                // Esc and Ctrl+C are global, state-dependent handlers. Real
                // cancellation/exit/default cases are exercised below.
                _ => true,
            };
            assert!(
                allowed,
                "{context:?} advertises {key} without an audited dispatch handler"
            );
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
            .contains("Recovery review: Enter approves")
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
            footer.contains("Enter / Esc / n keep editing")
                && footer.contains("y discard and quit")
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
