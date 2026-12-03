use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::Action,
    session::{RoomSnapshot, Session},
};
use std::time::Duration;

fn event(seq: i64, request: EventId, content: EnvelopePayload) -> CommittedEnvelope {
    let now = std::time::SystemTime::now().into();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: request,
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: now,
        },
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: now,
            commit_index: 0,
            commit_size: 1,
        },
        content,
    }
}
fn state(contest: ContestId, state: BassAckwardsPrdStatus) -> BassAckwardsPrdState {
    BassAckwardsPrdState {
        contest_id: contest,
        state_version: 2,
        state,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: state
            .is_terminal()
            .then(|| Text::new("fixture outcome").unwrap()),
    }
}
fn plan(contest: ContestId, maximum: f64) -> ContestPreflight {
    ContestPreflight {
        contest_id: contest,
        kind: ContestKind::BassAckwardsPrd,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: maximum / 2.,
            reserved_usd: maximum,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({}),
    }
}
struct History {
    snapshot: RoomSnapshot,
    original: ContestPreflight,
    live: ContestPreflight,
    original_request: EventId,
    live_request: EventId,
    source: SavedFollowup,
    live_source: SavedFollowup,
}
fn history(include_live: bool) -> History {
    let original = plan(ContestId::new(), 32.278162);
    let recovered = plan(ContestId::new(), 1.752540);
    let live = plan(ContestId::new(), 1.);
    let original_request = EventId::new();
    let replacement_request = EventId::new();
    let live_request = EventId::new();
    let mut seq = 0;
    let mut next = |request, content| {
        seq += 1;
        event(seq, request, content)
    };
    let original_setup = next(
        original_request,
        EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
            contest_id: original.contest_id,
            kind: ContestKind::BassAckwardsPrd,
            script_version: Text::new("fixture").unwrap(),
            participants: original.participants.clone(),
            source_event_ids: vec![],
            settings: serde_json::json!({"endResult":"Original complete goal"}),
        }),
    );
    let source: SavedFollowup = serde_json::from_value(serde_json::json!({"mode":"prd","question":original_setup.base.id,"plan":null,"finalEntries":[],"findings":[],"participants":["a","b","c"],"leader":"a","summary":true,"prdStaged":true})).unwrap();
    let mut events = vec![
        original_setup,
        next(
            original_request,
            EnvelopePayload::ContestPreflight(original.clone()),
        ),
        // Historical run-13 logs have no preflight-result for this failure.
        next(
            original_request,
            EnvelopePayload::BassAckwardsPrdState(state(
                original.contest_id,
                BassAckwardsPrdStatus::Failed,
            )),
        ),
        next(
            replacement_request,
            EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                contest_id: recovered.contest_id,
                kind: ContestKind::BassAckwardsPrd,
                script_version: Text::new("fixture").unwrap(),
                participants: recovered.participants.clone(),
                source_event_ids: vec![source.question],
                settings: serde_json::json!({"endResult":"Smaller original goal","savedFollowup":source}),
            }),
        ),
        next(
            replacement_request,
            EnvelopePayload::ContestPreflight(recovered.clone()),
        ),
        next(
            replacement_request,
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: recovered.contest_id,
                plan_id: recovered.plan_id,
                status: PreflightStatus::Confirmed,
                confirmation: None,
                error: None,
            }),
        ),
        next(
            replacement_request,
            EnvelopePayload::BassAckwardsPrdState(state(
                recovered.contest_id,
                BassAckwardsPrdStatus::Complete,
            )),
        ),
    ];
    let live_setup = next(
        live_request,
        EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
            contest_id: live.contest_id,
            kind: ContestKind::BassAckwardsPrd,
            script_version: Text::new("fixture").unwrap(),
            participants: live.participants.clone(),
            source_event_ids: vec![],
            settings: serde_json::json!({"endResult":"An unrelated live goal"}),
        }),
    );
    let mut live_source = source.clone();
    live_source.question = live_setup.base.id;
    let mut preflights = vec![
        PendingPreflight::Contest(original.clone()),
        PendingPreflight::Contest(recovered.clone()),
    ];
    if include_live {
        events.extend([
            live_setup,
            next(
                live_request,
                EnvelopePayload::BassAckwardsPrdState(state(
                    live.contest_id,
                    BassAckwardsPrdStatus::Preflight,
                )),
            ),
            next(
                live_request,
                EnvelopePayload::ContestPreflight(live.clone()),
            ),
        ]);
        preflights.push(PendingPreflight::Contest(live.clone()));
    }
    let mut snapshot = RoomSnapshot {
        events,
        preflights,
        ..Default::default()
    };
    if include_live {
        snapshot.context.active_contest = Some(ContestState::BassAckwardsPrd(state(
            live.contest_id,
            BassAckwardsPrdStatus::Preflight,
        )));
    }
    History {
        snapshot,
        original,
        live,
        original_request,
        live_request,
        source,
        live_source,
    }
}
fn ids(session: &Session) -> Vec<ContestId> {
    session
        .snapshot
        .preflights
        .iter()
        .filter_map(|preflight| match preflight {
            PendingPreflight::Contest(plan) => Some(plan.contest_id),
            _ => None,
        })
        .collect()
}
#[test]
fn historical_failed_and_completed_prd_modals_retire_on_live_reduce_and_restore() {
    let history = history(true);
    let mut live = Session::default();
    for committed in &history.snapshot.events {
        live.reduce(
            FeedItem::Committed(committed.clone()),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    assert_eq!(ids(&live), [history.live.contest_id]);
    let mut restored = Session::default();
    restored.restore(history.snapshot);
    assert_eq!(
        ids(&restored),
        [history.live.contest_id],
        "a stale snapshot must not resurrect retired admission modals after replay"
    );
    assert!(
        matches!(&restored.snapshot.context.active_contest, Some(ContestState::BassAckwardsPrd(state)) if state.contest_id == history.live.contest_id)
    );
}
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn refusal(contest: Option<ContestId>, source: &SavedFollowup) -> ErrorPayload {
    let mut error = squad_core::router::error(
        ErrorCode::DAILY_MAX_REACHED,
        "Old full PRD exceeds the budget",
    );
    error.contest_id = contest;
    error.recovery.as_mut().unwrap().details = serde_json::json!({"preStart":true,"savedFollowup":true,"prd":true,"savedFollowupSource":source});
    error
}
#[test]
fn completed_recovery_retires_original_different_contest_pending_error_and_idle_exit() {
    for scoped_error in [false, true] {
        let history = history(false);
        let mut app = app();
        app.session.restore(history.snapshot);
        app.now_what.pending_request = Some(Request::FollowupStart {
            request_id: history.original_request,
            source: history.source.clone(),
        });
        app.pending = Some(Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: history.original.contest_id,
            plan_id: history.original.plan_id,
        });
        app.now_what.blocked_action = Some(Action::Prd);
        app.now_what
            .unavailable_actions
            .insert(Action::Prd, "Old full PRD exceeds the budget".into());
        app.now_what
            .unavailable_actions
            .insert(Action::Patch, "Unrelated patch limitation".into());
        app.now_what.prd_recovery.source = Some(history.source.clone());
        app.now_what.prd_recovery.current = Some("retired-prd-refusal".into());
        app.now_what.prd_recovery.recovering = true;
        app.recovery_review = true;
        let error = refusal(
            scoped_error.then_some(history.original.contest_id),
            &history.source,
        );
        app.session.last_error = Some(error.text.to_string());
        app.session.error_payload = Some(error);
        app.expire(Duration::ZERO);
        assert!(app.session.snapshot.preflights.is_empty());
        assert!(app.pending.is_none() && app.now_what.pending_request.is_none());
        assert!(app.session.error_payload.is_none() && app.session.last_error.is_none());
        assert!(app.now_what.blocked_action.is_none());
        assert!(!app.now_what.unavailable_actions.contains_key(&Action::Prd));
        assert!(
            app.now_what
                .unavailable_actions
                .contains_key(&Action::Patch)
        );
        assert!(
            app.now_what.prd_recovery.current.is_none() && !app.now_what.prd_recovery.recovering
        );
        assert!(!app.recovery_review);
        app.interrupt();
        assert!(
            app.quit && app.pending.is_none(),
            "idle exit must not cancel the failed original PRD"
        );
    }
}
#[test]
fn completed_old_prd_preserves_unrelated_live_admission_and_recovery() {
    let history = history(true);
    let mut app = app();
    app.session.restore(history.snapshot);
    app.now_what.pending_request = Some(Request::FollowupStart {
        request_id: history.live_request,
        source: history.live_source.clone(),
    });
    app.pending = Some(Request::ContestConfirm {
        request_id: EventId::new(),
        contest_id: history.live.contest_id,
        plan_id: history.live.plan_id,
    });
    app.now_what.blocked_action = Some(Action::Prd);
    app.now_what.prd_recovery.source = Some(history.live_source.clone());
    app.now_what.prd_recovery.current = Some("unrelated-live-refusal".into());
    app.recovery_review = true;
    app.session.error_payload = Some(refusal(Some(history.live.contest_id), &history.live_source));
    app.expire(Duration::ZERO);
    assert_eq!(ids(&app.session), [history.live.contest_id]);
    assert!(
        matches!(app.pending, Some(Request::ContestConfirm { contest_id, .. }) if contest_id == history.live.contest_id)
    );
    assert!(
        matches!(app.now_what.pending_request, Some(Request::FollowupStart { request_id, .. }) if request_id == history.live_request)
    );
    assert_eq!(
        app.session.error_payload.as_ref().unwrap().contest_id,
        Some(history.live.contest_id)
    );
    assert!(app.recovery_review);
    assert_eq!(
        app.now_what.prd_recovery.current.as_deref(),
        Some("unrelated-live-refusal")
    );
}

#[test]
fn late_completed_prd_does_not_dismiss_a_newer_live_prd_error() {
    let history = history(true);
    let complete = history.snapshot.events.iter().find(|event| matches!(&event.content, EnvelopePayload::BassAckwardsPrdState(state) if state.state == BassAckwardsPrdStatus::Complete)).unwrap().clone();
    let mut session = Session::default();
    for event in history
        .snapshot
        .events
        .into_iter()
        .filter(|event| event.base.id != complete.base.id)
    {
        session.reduce(
            FeedItem::Committed(event),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
    }
    session.error_payload = Some(refusal(Some(history.live.contest_id), &history.live_source));
    session.reduce(
        FeedItem::Committed(complete),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    assert_eq!(
        session.error_payload.as_ref().unwrap().contest_id,
        Some(history.live.contest_id)
    );
    assert_eq!(ids(&session), [history.live.contest_id]);
}

#[test]
fn newer_same_material_prd_request_survives_old_stage_retirement() {
    let history = history(false);
    let mut app = app();
    app.session.restore(history.snapshot);
    let request_id = EventId::new();
    let request = Request::FollowupStart {
        request_id,
        source: history.source.clone(),
    };
    app.now_what.pending_request = Some(request.clone());
    app.now_what.prd_recovery.source = Some(history.source);
    app.now_what.prd_recovery.current = Some("explicit-new-attempt".into());
    app.queue(request);
    app.expire(Duration::ZERO);
    assert!(app.awaiting_ack);
    assert!(
        matches!(app.pending, Some(Request::FollowupStart { request_id: id, .. }) if id == request_id)
    );
    assert!(
        matches!(app.now_what.pending_request, Some(Request::FollowupStart { request_id: id, .. }) if id == request_id)
    );
    assert_eq!(
        app.now_what.prd_recovery.current.as_deref(),
        Some("explicit-new-attempt")
    );
}

#[test]
fn late_refused_prd_acknowledgement_does_not_resurrect_error_or_unlock_new_request() {
    let history = history(false);
    let mut app = app();
    app.session.restore(history.snapshot);
    let request_id = EventId::new();
    let request = Request::FollowupStart {
        request_id,
        source: history.source.clone(),
    };
    app.now_what.pending_request = Some(request.clone());
    app.queue(request);
    app.acknowledge(RequestResult::Rejected {
        request_id: history.original_request,
        error: refusal(Some(history.original.contest_id), &history.source),
    });
    assert!(
        app.awaiting_ack,
        "an old failed admission cannot acknowledge the new request"
    );
    assert!(
        app.session.error_payload.is_none(),
        "the completed stage cannot reopen its old refusal"
    );
    assert!(
        matches!(app.pending, Some(Request::FollowupStart { request_id: id, .. }) if id == request_id)
    );
}

#[test]
fn completed_prd_retires_inflight_quote_created_before_completion() {
    let mut history = history(false);
    let complete_index = history.snapshot.events.iter().position(|event| matches!(&event.content, EnvelopePayload::BassAckwardsPrdState(state) if state.state == BassAckwardsPrdStatus::Complete)).unwrap();
    let complete = history.snapshot.events.remove(complete_index);
    let mut app = app();
    app.session.restore(history.snapshot);
    app.now_what.prd_recovery.source = Some(history.source.clone());
    app.now_what.confirmation = Some(Action::Prd);
    app.now_what.quote_pending = true;
    app.queue(Request::FollowupQuote {
        request_id: EventId::new(),
        source: history.source,
    });
    app.pending.take(); // The event loop already handed the quote to the room.
    app.session.reduce(
        FeedItem::Committed(complete),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    app.expire(Duration::ZERO);
    assert!(!app.awaiting_ack && app.pending.is_none());
    assert!(!app.now_what.quote_pending && app.now_what.confirmation.is_none());
    assert!(app.now_what.prd_recovery.current.is_none());
}
