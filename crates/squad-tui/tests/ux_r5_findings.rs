use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    help::{self, HelpContext},
    widgets::help::HelpState,
};
use std::{sync::Arc, time::Duration};
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn frame(app: &mut App) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn finding_1_commands_list_every_accepted_export_scope() {
    let reference = help::reference(HelpContext::Commands, &Default::default());
    for scope in parser::export_scopes() {
        assert!(reference.contains(scope), "{scope}");
    }
    assert!(
        reference.contains("Export scopes:")
            && reference.contains("latest contest")
            && reference.contains("contestId")
    );
}
#[test]
fn finding_2_pick_help_requires_human_action_for_both_modes() {
    for (kind, count) in [(ContestKind::Debate, 2), (ContestKind::Grill, 1)] {
        let mut a = app();
        a.session.snapshot.context.active_contest =
            Some(ContestState::Selection(ContestSelectionState {
                contest_id: ContestId::new(),
                kind,
                state: ContestSelectionStatus::AwaitingPick,
                state_version: 1,
                question_message_id: MessageId::new(),
                addressed: vec![],
                answers: vec![],
                required_picks: count,
            }));
        let (_, text) = help::task_context(&a).unwrap();
        assert!(
            text.contains("Waiting for you")
                && text.contains(&format!("Choose {count}"))
                && text.contains("/stop")
        );
        assert!(!text.contains("progressing"));
    }
}
#[test]
fn finding_3_help_syntax_separates_description() {
    let reference = help::reference(HelpContext::Commands, &Default::default());
    assert!(reference.contains("/help [topic] · Open context help"));
    assert!(!reference.contains("/help Open"));
}
#[test]
fn finding_4_storage_rejection_keeps_draft_and_repair_in_help() {
    let mut a = app();
    a.session.snapshot.context.roster = vec!["member0".parse().unwrap()];
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "@member0 retained draft".into(),
        ))
        .unwrap();
    a.submit();
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"INTERNAL_ERROR","text":"Storage operation failed: disk is full. Free space on the data drive, then retry. [store: /owned/squad.db]","retryable":false})).unwrap();
    a.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error,
    });
    assert_eq!(a.input.text(), "@member0 retained draft");
    press(&mut a, KeyCode::F(1));
    let h = a.help.as_ref().unwrap().notice.as_deref().unwrap();
    assert!(
        h.contains("disk is full") && h.contains("draft is kept") && h.contains("Enter again"),
        "{h}"
    );
}
#[test]
fn finding_5_accounting_routes_to_actual_budget_help() {
    let text = help::next_action(help::DeadEnd::Accounting).message;
    assert!(text.contains("/help participants") && !text.contains("F8"));
    assert!(
        help::topic(HelpContext::Participants)
            .summary
            .contains("reserved money")
    );
}
#[test]
fn finding_6_provider_wait_has_elapsed_bounds_and_stop_then_retires() {
    let mut a = app();
    let work = WorkId::new();
    let at: DateTime = std::time::SystemTime::now().into();
    for (seq, status) in [(1, WorkStatus::Queued), (2, WorkStatus::Completed)] {
        let base = EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::Me,
            recipients: vec![Recipient::Me],
            created_at: at,
        };
        a.session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                commit: CommitFields {
                    seq: Cursor::new(seq).unwrap(),
                    accepted_at: at,
                    commit_index: 0,
                    commit_size: 1,
                },
                base,
                content: EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: work,
                    trigger_event_id: EventId::new(),
                    target: Target::Member("member0".parse().unwrap()),
                    context_id: ContextId("main".into()),
                    attempt: 1,
                    status,
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            }),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        let hint = a.session.provider_wait_hint(at);
        if seq == 1 {
            let text = hint.unwrap();
            for phrase in ["this attempt 0:00", "member0", "/stop cancels"] {
                assert!(text.contains(phrase), "{text}");
            }
            assert!(frame(&mut a).contains("/stop"));
        } else {
            assert!(hint.is_none());
        }
    }
}
#[test]
fn attempt_clock_resets_and_accounting_does_not_keep_execution_alive() {
    let mut a = app();
    let work = WorkId::new();
    let origin = std::time::SystemTime::now();
    for (seq, attempt, status, seconds) in [
        (1, 1, WorkStatus::Running, 0),
        (2, 2, WorkStatus::Running, 120),
        (3, 2, WorkStatus::Completed, 121),
    ] {
        let time: DateTime = (origin + Duration::from_secs(seconds)).into();
        a.session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                commit: CommitFields {
                    seq: Cursor::new(seq).unwrap(),
                    accepted_at: time,
                    commit_index: 0,
                    commit_size: 1,
                },
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: EventId::new(),
                    causation_id: None,
                    sender: Actor::System,
                    recipients: vec![Recipient::Me],
                    created_at: time,
                },
                content: EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: work,
                    trigger_event_id: EventId::new(),
                    target: Target::Member("member0".parse().unwrap()),
                    context_id: ContextId("main".into()),
                    attempt,
                    status,
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            }),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        a.session.snapshot.daily_spend.unknown_calls = 1;
        if seq < 3 {
            assert!(
                a.session
                    .provider_wait_hint(time)
                    .unwrap()
                    .contains("this attempt 0:00")
            );
        } else {
            assert!(a.session.provider_wait_hint(time).is_none());
            assert!(!a.session.execution_in_flight());
            assert!(a.accounting_visible());
        }
    }
}
#[test]
fn finding_7_palette_has_one_help_destination_and_diagnostics() {
    let p = squad_tui::palette::Palette::from_app(&app());
    let help: Vec<_> = p.entries.iter().filter(|e| e.title == "Help").collect();
    assert_eq!(help.len(), 1);
    assert_eq!(help[0].key, "F1");
    assert!(
        p.entries
            .iter()
            .any(|e| e.title == "Diagnostics" && e.key == "F12")
    );
}
#[test]
fn finding_8_help_closes_with_q_except_inside_filter() {
    let mut h = HelpState::new(HelpContext::Composer);
    let q = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(h.key(&q));
    h.filtering = true;
    assert!(!h.key(&q));
    assert_eq!(h.filter, "q");
    let mut a = app();
    press(&mut a, KeyCode::F(12));
    assert!(frame(&mut a).contains("Esc / q / F12 close"));
    press(&mut a, KeyCode::Char('q'));
    assert!(!a.debug_open && !a.quit);
}
#[test]
fn finding_10_palette_never_offers_a_mouse_gesture_as_runnable() {
    let p = squad_tui::palette::Palette::from_app(&app());
    for e in p.entries {
        if let squad_tui::palette::Effect::Key(i) = e.effect {
            assert_ne!(help::bindings::BINDINGS[i].code, KeyCode::Null);
        }
    }
}
struct Navigation;
impl squad_tui::session_picker::SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<squad_tui::session_picker::SessionEntry>, String> {
        Ok(vec![squad_tui::session_picker::SessionEntry {
            id: "other".into(),
            label: "Other session".into(),
            unavailable: false,
        }])
    }
    fn open(
        &self,
        _: &str,
    ) -> squad_tui::session::RoomFuture<
        '_,
        Result<(SquadConfig, Arc<dyn squad_tui::session::RoomPort>), String>,
    > {
        Box::pin(async { Err("not used by reducer test".into()) })
    }
}
#[test]
fn finding_11_picker_has_forward_back_help_and_keeps_draft() {
    let mut a = app();
    a.session_navigation = Some(Arc::new(Navigation));
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "draft stays here".into(),
        ))
        .unwrap();
    let entry = squad_tui::palette::Palette::from_app(&a)
        .entries
        .into_iter()
        .find(|e| e.title == "Sessions")
        .unwrap();
    a.run_palette_entry(&entry, Duration::ZERO).unwrap();
    assert_eq!(a.input.text(), "draft stays here");
    let text = frame(&mut a);
    assert!(text.contains("Enter switch") && text.contains("Esc / q close"));
    press(&mut a, KeyCode::F(1));
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::Sessions);
    press(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Esc);
    assert!(a.session_picker.is_none());
    assert_eq!(a.input.text(), "draft stays here");
    a.open_sessions();
    a.awaiting_ack = true;
    press(&mut a, KeyCode::Enter);
    assert!(!a.quit && a.switch_session.is_none());
    assert!(a.session_picker.is_none());
    assert!(a.pending.is_none(), "wait for the outstanding admission");
    assert!(frame(&mut a).contains("Cancelling work"));
    assert_eq!(a.input.text(), "draft stays here");

    a.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    let Some(Request::Stop {
        request_id,
        target: None,
    }) = a.pending.take()
    else {
        panic!("switch with pending admission must queue a room stop");
    };
    a.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(!a.quit && a.switch_session.is_none());
    assert_eq!(a.input.text(), "draft stays here");
    a.open_sessions();
    press(&mut a, KeyCode::Enter);
    assert_eq!(a.switch_session.as_deref(), Some("other"));
    assert!(a.quit);
}

#[test]
fn background_storage_failure_reaches_screen_without_a_committed_error_event() {
    let mut a = app();
    a.storage_errors=Some(Arc::new(std::sync::Mutex::new(Some("Storage operation failed: disk is full. Free space on the data drive, then retry. [store: /owned/session/squad.db]".into()))));
    a.expire(Duration::ZERO);
    let text = frame(&mut a);
    assert!(text.contains("disk is full") && text.contains("Free space"));
    press(&mut a, KeyCode::F(1));
    assert!(
        a.help
            .as_ref()
            .unwrap()
            .notice
            .as_deref()
            .unwrap()
            .contains("/owned/session/squad.db")
    );
}

#[test]
fn ordinary_presence_without_work_state_still_has_a_wait_horizon() {
    let mut a = app();
    let at: DateTime = std::time::SystemTime::now().into();
    let work = WorkId::new();
    for status in [
        PresenceStatus::Thinking,
        PresenceStatus::Streaming,
        PresenceStatus::Idle,
    ] {
        let busy = matches!(status, PresenceStatus::Thinking | PresenceStatus::Streaming);
        a.session.reduce(
            FeedItem::Presence(ProducerEnvelope {
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: EventId::new(),
                    causation_id: None,
                    sender: Actor::Member("member0".parse().unwrap()),
                    recipients: vec![Recipient::Me],
                    created_at: at,
                },
                content: EnvelopePayload::Presence(Presence {
                    nick: "member0".parse().unwrap(),
                    status,
                    work_id: busy.then_some(work),
                    queue_depth: 0,
                    error_code: None,
                    observed_at: at,
                }),
            }),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        assert_eq!(a.session.provider_wait_hint(at).is_some(), busy);
        if busy {
            assert!(frame(&mut a).contains("/stop"));
        }
    }
}
