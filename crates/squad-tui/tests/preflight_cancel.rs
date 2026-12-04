//! Neutral controller/feed regressions: no provider, credentials or filesystem state.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::{FakeRoom, RoomPort},
    widgets::input::EditorAction,
};
use std::time::Duration;

fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.guided.screen = None;
    app.confirmation_limit_usd = 0.0;
    app.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    app
}
fn key(app: &mut App, key: KeyCode) {
    let size = app.viewport_size;
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.width, size.height))
            .unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    app.handle(
        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn preflight(id: ContestId) -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: id,
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.1,
            reserved_usd: 0.2,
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
fn cancelling_preview_restores_exact_composer_and_attachments_for_both_keys() {
    for (cancel, debate) in [
        (KeyCode::Enter, false),
        (KeyCode::Esc, false),
        (KeyCode::Enter, true),
        (KeyCode::Esc, true),
    ] {
        let mut a = app();
        // Enter is Back in this explicit no-allowance cancellation fixture.
        a.confirmation_limit_usd = 0.0;
        let draft = if debate {
            "@alpha @beta $debate Keep a bounded queue and daily backups"
        } else {
            "@alpha @beta @gamma $tournament Keep a bounded queue and daily backups"
        };
        a.input.apply(EditorAction::Insert(draft.into())).unwrap();
        a.input.apply(EditorAction::Left(false)).unwrap();
        a.input.apply(EditorAction::Left(true)).unwrap();
        let caret = a.input.cursor();
        let selection = a.input.selection();
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending.take(), Some(Request::UserMessage { .. })),
            "{:?}",
            a.notice
        );
        let quote = EventId::new();
        let reply = EventId::new();
        a.quotes.ids = vec![quote];
        a.quotes.reply_to = vec![reply];
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: if debate {
                let PendingPreflight::Contest(p) = preflight(ContestId::new()) else {
                    unreachable!()
                };
                PendingPreflight::Debate(DebatePreflight {
                    debate_id: DebateId::new(),
                    plan_id: p.plan_id,
                    expires_at: p.expires_at,
                    estimate: p.estimate,
                    debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
                    rounds: 1,
                    judge_requested: false,
                    opening_round_required: false,
                    judge_only: false,
                    judge_model: None,
                    warning: None,
                    confirmation_required: true,
                })
            } else {
                preflight(ContestId::new())
            },
            cursor: Cursor::new(1).unwrap(),
        });
        key(&mut a, cancel);
        assert!(matches!(
            a.pending.take(),
            Some(Request::ContestCancel { .. } | Request::DebateCancel { .. })
        ));
        a.acknowledge(RequestResult::Accepted {
            request_id: EventId::new(),
            event_ids: vec![],
            cursor: None,
        });
        assert_eq!(a.input.text(), draft);
        assert_eq!(a.input.cursor(), caret);
        assert_eq!(a.input.selection(), selection);
        assert_eq!(a.quotes.ids, [quote]);
        assert_eq!(a.quotes.reply_to, [reply]);
        assert!(a.focus_input && a.now_what.menu.is_none());
    }
}

#[tokio::test]
async fn cancelled_admission_has_no_result_detour_in_live_or_replayed_feed() {
    let room = FakeRoom::new();
    let id = ContestId::new();
    let quote = EventId::new();
    let draft = "@alpha @beta @gamma $tournament Keep the original material";
    // Real initial cancellations never publish a UserMessage; recovery comes
    // from the private persisted pending admission supplied by RoomPort.
    let retained = UserMessageInput {
        tournament_entry_tokens: None,
        message_id: MessageId::new(),
        text: draft.parse().unwrap(),
        quote: Some(vec![quote]),
        reply_to: None,
    };
    room.commit(
        Actor::System,
        EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
            contest_id: id,
            plan_id: PlanId::new(),
            status: PreflightStatus::Cancelled,
            confirmation: None,
            error: None,
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::TournamentState(
            serde_json::from_value(serde_json::json!({
                "contestId": id, "stateVersion": 2, "state": "STOPPED", "round": 0,
                "replay": 0, "survivors": [], "eliminated": [], "terminalReason": "cancelled"
            }))
            .unwrap(),
        ),
    );
    let snapshot = room.state().await;
    for origin in [FeedOrigin::Live, FeedOrigin::Replay] {
        for newer in [false, true] {
            let mut a = app();
            if newer {
                a.input
                    .apply(EditorAction::Insert("A newer draft".into()))
                    .unwrap();
            }
            a.session
                .snapshot
                .cancelled_admissions
                .insert(id, retained.clone());
            for event in &snapshot.events {
                a.session.reduce(
                    FeedItem::Committed(event.clone()),
                    origin,
                    Duration::ZERO,
                    &mut FxQueue::default(),
                );
            }
            assert!(a.prepare_now_what().is_none());
            assert!(a.now_what.menu.is_none() && a.now_what.result.is_none());
            assert_eq!(a.input.text(), if newer { "A newer draft" } else { draft });
            if !newer {
                assert_eq!(a.quotes.ids, [quote]);
            }
            // Repeated preparation must not overwrite subsequent accepted edits.
            a.input
                .apply(EditorAction::Insert(" edited".into()))
                .unwrap();
            assert!(a.prepare_now_what().is_none());
            assert!(a.input.text().ends_with(" edited"));
        }
    }
}

#[test]
fn cancelled_guided_admission_restores_participant_editor_with_literal_material() {
    use squad_tui::guided::{Door, Screen};
    for cancel in [KeyCode::Enter, KeyCode::Esc] {
        let mut a = app();
        // Enter is Back in this explicit no-allowance cancellation fixture.
        a.confirmation_limit_usd = 0.0;
        let material = "```\nOriginal plan with @literal targets\n```";
        a.guided.admission_origin = Some((
            Door::Break,
            "$blow_it_up".into(),
            material.into(),
            "@alpha @beta".into(),
        ));
        a.session
            .snapshot
            .preflights
            .push(preflight(ContestId::new()));
        key(&mut a, cancel);
        assert!(matches!(
            a.pending.take(),
            Some(Request::ContestCancel { .. })
        ));
        a.acknowledge(RequestResult::Accepted {
            request_id: EventId::new(),
            event_ids: vec![],
            cursor: None,
        });
        assert_eq!(a.input.text(), "@alpha @beta");
        assert!(
            matches!(&a.guided.screen, Some(Screen::Participants(Door::Break, mode, text)) if mode == "$blow_it_up" && text == material)
        );
        // The feed normally removes the cancelled plan before editor input.
        a.session.snapshot.preflights.clear();
        key(&mut a, KeyCode::Esc);
        assert_eq!(a.input.text(), material);
    }
}

#[test]
fn approved_admission_keeps_new_edits_and_uses_normal_attachment_cleanup() {
    let mut a = app();
    a.session
        .snapshot
        .preflights
        .push(preflight(ContestId::new()));
    a.input
        .apply(EditorAction::Insert("New editor content".into()))
        .unwrap();
    a.quotes.ids.push(EventId::new());
    key(&mut a, KeyCode::Char('y'));
    assert!(matches!(
        a.pending.take(),
        Some(Request::ContestConfirm { .. })
    ));
    a.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    assert_eq!(a.input.text(), "New editor content");
    assert!(a.quotes.ids.is_empty());
}

#[test]
fn escaping_genuine_running_work_still_requires_the_stop_guard() {
    let mut a = app();
    let state = ContestState::Tournament(
        serde_json::from_value(serde_json::json!({
            "contestId": ContestId::new(), "stateVersion": 2, "state": "ANSWERING", "round": 1,
            "replay": 0, "survivors": ["alpha", "beta"], "eliminated": [], "terminalReason": null
        }))
        .unwrap(),
    );
    let id = squad_tui::widgets::contest_status::identity(&state).0;
    a.session.contests.entry(id).or_default().state = Some(state.clone());
    a.session.snapshot.context.active_contest = Some(state);
    key(&mut a, KeyCode::Esc);
    assert!(
        a.pending.is_none(),
        "first Esc must only arm the stop guard"
    );
    key(&mut a, KeyCode::Esc);
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
}

#[tokio::test]
async fn cancelling_judge_only_preview_keeps_the_existing_unjudged_result() {
    let room = FakeRoom::new();
    let id = DebateId::new();
    room.commit(
        Actor::Me,
        EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: "@alpha @beta $debate Choose a queue".parse().unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "Choose a queue".into(),
            resolved_quotes: vec![],
            debate_id: Some(id),
            contest_id: Some(id),
            case_id: None,
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::DebateState(DebateState {
            debate_id: id,
            state: DebateStatus::CompleteUnjudged,
            debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
            round: 1,
            total_rounds: 1,
            judge_model: "fixture/judge".into(),
            judge_requested: false,
            state_version: 3,
            terminal_reason: None,
            case_id: None,
            case_ids: vec![],
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::DebatePreflightResult(DebatePreflightResult {
            debate_id: id,
            plan_id: PlanId::new(),
            status: PreflightStatus::Cancelled,
            confirmation: None,
            error: None,
        }),
    );
    let mut a = app();
    a.session.restore(room.state().await);
    let _save = a.prepare_now_what();
    assert!(
        a.now_what
            .result
            .as_ref()
            .is_some_and(|result| result.id == id && result.kind == ContestKind::Debate)
    );
    assert!(
        a.input.text().is_empty(),
        "do not restore the old debate command"
    );
}

#[test]
fn repeated_interrupt_during_preview_cancellation_never_stops_nonexistent_work() {
    let mut a = app();
    a.input.restore_submission("Keep this draft");
    a.session
        .snapshot
        .preflights
        .push(preflight(ContestId::new()));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(matches!(
        a.pending.take(),
        Some(Request::ContestCancel { .. })
    ));
    assert!(a.awaiting_ack);
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    a.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    assert!(
        a.pending.is_none(),
        "no Stop is submitted after cancelling never-started work"
    );
    assert!(a.quit_confirmation && !a.quit);
    assert_eq!(a.input.text(), "Keep this draft");
}

#[test]
fn every_guided_mode_cancellation_keeps_the_original_participant_caret() {
    use squad_tui::guided::{self, Screen};
    let mut modes = 0;
    for (mode, _) in squad_tui::typeahead::MODES {
        if *mode == "$why_it_fails" {
            continue;
        }
        modes += 1;
        for cancel in [KeyCode::Enter, KeyCode::Esc] {
            let mut a = app();
            a.session.snapshot.context.roster =
                ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]
                    .map(|n| n.parse().unwrap())
                    .to_vec();
            let material = match *mode {
                "$trace" => "Retention\n--\nRecords are retained for thirty days.",
                "$crosscheck" => {
                    "Maintain service\n--\nKeep the service available; no extra staff."
                }
                "$rank" => "user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
                "$tune" => "PROMPT answer clearly\n--\nprovide helpful concise answers",
                "$negotiate" => "Reliable delivery -- Supplier needs cash",
                _ => "Build a database service",
            };
            let door = guided::door(mode);
            a.guided.screen = Some(Screen::Participants(door, (*mode).into(), material.into()));
            let participants = if *mode == "$debate" {
                "alpha beta"
            } else {
                "1 2 3 4 5 6"
            };
            a.input
                .apply(EditorAction::Insert(participants.into()))
                .unwrap();
            a.input.apply(EditorAction::Left(false)).unwrap();
            let caret = a.input.cursor();
            key(&mut a, KeyCode::Enter);
            assert!(a.pending.take().is_some(), "{mode}: {:?}", a.notice);
            a.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: preflight(ContestId::new()),
                cursor: Cursor::new(1).unwrap(),
            });
            key(&mut a, cancel);
            assert!(
                matches!(a.pending.take(), Some(Request::ContestCancel { .. })),
                "{mode}"
            );
            a.acknowledge(RequestResult::Accepted {
                request_id: EventId::new(),
                event_ids: vec![],
                cursor: None,
            });
            assert_eq!(a.input.text(), participants, "{mode}");
            assert_eq!(a.input.cursor(), caret, "{mode}");
            assert!(
                matches!(&a.guided.screen, Some(Screen::Participants(_, actual, text)) if actual == mode && text == material),
                "{mode}"
            );
            assert!(
                a.now_what.menu.is_none() && a.now_what.result.is_none(),
                "{mode}"
            );
        }
    }
    assert_eq!(modes, 19);
}
