//! A terminal result cannot be covered or keyed by a retired admission quote.
#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::{App, EscapeAction},
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    now_what::ResultPlan,
    save::SavedResult,
    session::{LifecycleStatus, RoomSnapshot},
};
use std::{path::PathBuf, time::Duration};

fn app(size: (u16, u16)) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.guided.enabled = false;
    app.confirmation_limit_usd = 2.;
    app
}
fn event(seq: i64, content: EnvelopePayload) -> CommittedEnvelope {
    let now = "2026-12-04T00:00:00Z".parse().unwrap();
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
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
fn plan(owner: ContestId, likely: f64) -> ContestPreflight {
    ContestPreflight {
        contest_id: owner,
        kind: ContestKind::Tune,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: likely,
            reserved_usd: 0.75,
            remaining_usd: 10.,
            model_calls: 3,
        },
        participants: ["alpha", "beta", "gamma"]
            .map(|nick| nick.parse().unwrap())
            .into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({}),
    }
}
fn complete(owner: ContestId) -> EnvelopePayload {
    EnvelopePayload::TuneState(TuneState {
        contest_id: owner,
        state_version: 2,
        state: TuneStatus::Complete,
        step_id: None,
        round: 1,
        artifact_event_ids: vec![],
        terminal_reason: Some(Text::diagnostic("finished")),
    })
}
fn result(plan: &ContestPreflight, status: PreflightStatus) -> EnvelopePayload {
    EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
        contest_id: plan.contest_id,
        plan_id: plan.plan_id,
        status,
        confirmation: Some(Confirmation::Explicit),
        error: None,
    })
}
fn history(plan: &ContestPreflight, include_resolution: bool) -> RoomSnapshot {
    let mut events = vec![event(1, EnvelopePayload::TunePreflight(plan.clone()))];
    if include_resolution {
        events.push(event(2, result(plan, PreflightStatus::Confirmed)));
    }
    events.push(event(3, complete(plan.contest_id)));
    RoomSnapshot {
        cursor: Some(Cursor::new(3).unwrap()),
        events,
        preflights: vec![PendingPreflight::Contest(plan.clone())],
        ..Default::default()
    }
}
fn show_result(app: &mut App, owner: ContestId, kind: ContestKind) {
    app.now_what.result = Some(ResultPlan {
        repeat: None,
        chain: None,
        id: owner,
        kind,
        question: "A finished plan".into(),
        rematch_prompt: "A finished plan".into(),
        rematch_command: None,
        plan: Some("The saved result stays readable.".into()),
        action: None,
        champion: Some("alpha".into()),
        members: vec!["alpha".into(), "beta".into(), "gamma".into()],
        saved: Some(SavedResult {
            path: PathBuf::from("fixture-finished.md"),
            markdown: "The saved result stays readable.".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    });
    app.rebuild_now_what();
}
fn draw(app: &mut App, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn id(plan: &PendingPreflight) -> PlanId {
    match plan {
        PendingPreflight::Question(_) => {
            panic!("stale-preflight fixture expected a contest or debate plan")
        }
        PendingPreflight::Contest(p) => p.plan_id,
        PendingPreflight::Debate(p) => p.plan_id,
        PendingPreflight::Question(_) => panic!("expected a debate or contest review"),
    }
}
fn stale_finished(size: (u16, u16)) {
    for resolved in [true, false] {
        let old = plan(ContestId::new(), 0.123456);
        let mut app = app(size);
        app.session.restore(history(&old, resolved));
        show_result(&mut app, old.contest_id, old.kind);
        let visible = draw(&mut app, size);
        assert!(
            !visible.contains("Preflight"),
            "terminal result covered by retired quote: {visible}"
        );
        assert!(app.cost_review().is_none());
        assert!(
            !app.read_only_surface(),
            "retired vector cannot own the result's keys"
        );
        assert_ne!(app.escape_action(Duration::ZERO), EscapeAction::Plan);
        key(&mut app, KeyCode::Char('v'));
        assert!(app.now_what.reading, "finished result's Read key must work");
        assert!(app.pending.is_none());
    }
}
fn stale_keys(size: (u16, u16)) {
    for code in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('y')] {
        let old = plan(ContestId::new(), 0.123456);
        let mut app = app(size);
        app.session.restore(history(&old, true));
        show_result(&mut app, old.contest_id, old.kind);
        draw(&mut app, size);
        key(&mut app, code);
        assert!(
            !matches!(app.pending,Some(Request::ContestConfirm {plan_id,..}|Request::ContestCancel {plan_id,..}) if plan_id==old.plan_id),
            "{code:?} dispatched a retired plan"
        );
    }
    let old = plan(ContestId::new(), 0.123456);
    let mut app = app(size);
    app.session.restore(history(&old, true));
    app.interrupt();
    assert!(
        app.quit && app.pending.is_none(),
        "idle interrupt must exit, not cancel a finished quote"
    );
}
fn live_after_stale_head(size: (u16, u16)) {
    let old = plan(ContestId::new(), 0.123456);
    let live = plan(ContestId::new(), 0.234560);
    let mut snapshot = history(&old, true);
    snapshot
        .preflights
        .push(PendingPreflight::Contest(live.clone()));
    let mut app = app(size);
    app.session.restore(snapshot);
    let visible = draw(&mut app, size);
    assert!(
        human_price::contains(&visible, "$0.23"),
        "live second quote must be selected: {visible}"
    );
    assert_eq!(app.cost_review().map(id), Some(live.plan_id));
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm {plan_id,..}) if plan_id==live.plan_id)
    );
}
fn unrelated_fresh(size: (u16, u16)) {
    let old = plan(ContestId::new(), 0.123456);
    let live = plan(ContestId::new(), 0.234560);
    let mut snapshot = history(&old, true);
    snapshot.preflights = vec![PendingPreflight::Contest(live.clone())];
    let mut app = app(size);
    app.session.restore(snapshot);
    draw(&mut app, size);
    assert_eq!(app.cost_review().map(id), Some(live.plan_id));
    key(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm {plan_id,..}) if plan_id==live.plan_id)
    );
}
fn fresh_same_owner_ack_cursor(size: (u16, u16), ack_cursor: i64) {
    let old = plan(ContestId::new(), 0.123456);
    let live = plan(old.contest_id, 0.234560);
    let mut app = app(size);
    app.session.restore(history(&old, true));
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: PendingPreflight::Contest(live.clone()),
        cursor: Cursor::new(ack_cursor).unwrap(),
    });
    assert_eq!(
        app.cost_review().map(id),
        Some(live.plan_id),
        "fresh ack precedes its new quote feed"
    );
    draw(&mut app, size);
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm {plan_id,..}) if plan_id==live.plan_id)
    );
    app.pending = None;
    app.awaiting_ack = false;
    app.session.reduce(
        FeedItem::Committed(event(5, complete(live.contest_id))),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    assert!(
        app.cost_review().is_none(),
        "newer terminal state must retire the once-fresh ack"
    );
}
fn fresh_same_owner_ack(size: (u16, u16)) {
    fresh_same_owner_ack_cursor(size, 4);
}
fn fresh_same_owner_equal_cursor(size: (u16, u16)) {
    fresh_same_owner_ack_cursor(size, 3);
}
fn fresh_same_owner_replayed(size: (u16, u16)) {
    let old = plan(ContestId::new(), 0.123456);
    let live = plan(old.contest_id, 0.234560);
    let mut snapshot = history(&old, true);
    snapshot
        .events
        .push(event(4, EnvelopePayload::TunePreflight(live.clone())));
    snapshot.cursor = Some(Cursor::new(4).unwrap());
    snapshot.preflights = vec![PendingPreflight::Contest(live.clone())];
    let mut app = app(size);
    app.session.restore(snapshot);
    draw(&mut app, size);
    assert_eq!(
        app.cost_review().map(id),
        Some(live.plan_id),
        "quote newer than terminal history stays live after restore"
    );
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(app.pending,Some(Request::ContestConfirm {plan_id,..}) if plan_id==live.plan_id)
    );
}
fn fresh_judge_only(size: (u16, u16)) {
    let owner = DebateId::new();
    let old = DebatePreflight {
        judge_only: false,
        debate_id: owner,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.1,
            reserved_usd: 0.2,
            remaining_usd: 10.,
            model_calls: 3,
        },
        judge_model: Some("fixture/judge".into()),
        warning: None,
        confirmation_required: true,
        debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
        rounds: 1,
        judge_requested: true,
        opening_round_required: false,
    };
    let live = DebatePreflight {
        judge_only: true,
        plan_id: PlanId::new(),
        ..old.clone()
    };
    let state = DebateState {
        debate_id: owner,
        state: DebateStatus::CompleteUnjudged,
        debaters: old.debaters.clone(),
        round: 1,
        total_rounds: 1,
        judge_model: "fixture/judge".into(),
        judge_requested: true,
        state_version: 2,
        terminal_reason: Some("Judge unavailable".into()),
        case_id: None,
        case_ids: vec![],
    };
    let snapshot = RoomSnapshot {
        events: vec![
            event(1, EnvelopePayload::DebatePreflight(old.clone())),
            event(
                2,
                EnvelopePayload::DebatePreflightResult(DebatePreflightResult {
                    debate_id: owner,
                    plan_id: old.plan_id,
                    status: PreflightStatus::Confirmed,
                    confirmation: Some(Confirmation::Explicit),
                    error: None,
                }),
            ),
            event(3, EnvelopePayload::DebateState(state)),
        ],
        preflights: vec![PendingPreflight::Debate(old)],
        cursor: Some(Cursor::new(3).unwrap()),
        ..Default::default()
    };
    let mut app = app(size);
    app.session.restore(snapshot);
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: PendingPreflight::Debate(live.clone()),
        cursor: Cursor::new(4).unwrap(),
    });
    let visible = draw(&mut app, size);
    assert!(visible.contains("judge only"), "{visible}");
    assert_eq!(app.cost_review().map(id), Some(live.plan_id));
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(app.pending,Some(Request::DebateConfirm {plan_id,..}) if plan_id==live.plan_id)
    );
}
fn retired_guided(size: (u16, u16)) {
    let mut old = plan(ContestId::new(), 0.123456);
    old.kind = ContestKind::Tournament;
    old.settings = serde_json::json!({"guidedChain":{"stages":[],"reservedUsd":0.75,"remainingUsd":10.,"affordable":true,"nextStageAffordable":true,"method":"Fixture quote"}});
    let mut app = app(size);
    app.guided.enabled = true;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: PendingPreflight::Contest(old.clone()),
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(app.guided_chain_review.is_some());
    let snapshot = RoomSnapshot {
        preflights: vec![PendingPreflight::Contest(old.clone())],
        cursor: Some(Cursor::new(3).unwrap()),
        events: vec![
            event(1, EnvelopePayload::ContestPreflight(old.clone())),
            event(2, result(&old, PreflightStatus::Confirmed)),
            event(
                3,
                EnvelopePayload::TournamentState(TournamentState {
                    contest_id: old.contest_id,
                    state: TournamentStatus::Complete,
                    state_version: 2,
                    round: 1,
                    replay: 0,
                    survivors: old.participants.clone(),
                    eliminated: vec![],
                    terminal_reason: None,
                }),
            ),
        ],
        ..Default::default()
    };
    app.session.restore(snapshot);
    show_result(&mut app, old.contest_id, old.kind);
    app.expire(Duration::ZERO);
    let visible = draw(&mut app, size);
    assert!(
        app.guided_chain_review.is_none(),
        "retired guided review still owns screen: {visible}"
    );
    key(&mut app, KeyCode::Char('v'));
    assert!(app.now_what.reading && app.pending.is_none());
}
fn resolved_without_terminal(size: (u16, u16)) {
    for status in [
        PreflightStatus::Confirmed,
        PreflightStatus::Cancelled,
        PreflightStatus::Expired,
        PreflightStatus::Rejected,
    ] {
        let old = plan(ContestId::new(), 0.123456);
        let snapshot = RoomSnapshot {
            events: vec![
                event(1, EnvelopePayload::ContestPreflight(old.clone())),
                event(2, result(&old, status)),
            ],
            preflights: vec![PendingPreflight::Contest(old.clone())],
            ..Default::default()
        };
        let mut app = app(size);
        app.session.restore(snapshot);
        draw(&mut app, size);
        assert!(
            app.cost_review().is_none(),
            "resolved exact plan must retire before terminal state arrives"
        );
    }
}
macro_rules! sizes {
    ($small:ident,$large:ident,$contract:ident) => {
        #[test]
        fn $small() {
            $contract((80, 24));
        }
        #[test]
        fn $large() {
            $contract((120, 36));
        }
    };
}
sizes!(
    finished_result_80x24,
    finished_result_120x36,
    stale_finished
);
sizes!(finished_keys_80x24, finished_keys_120x36, stale_keys);
sizes!(live_second_80x24, live_second_120x36, live_after_stale_head);
sizes!(
    unrelated_fresh_80x24,
    unrelated_fresh_120x36,
    unrelated_fresh
);
sizes!(
    same_owner_ack_80x24,
    same_owner_ack_120x36,
    fresh_same_owner_ack
);
sizes!(
    same_owner_replay_80x24,
    same_owner_replay_120x36,
    fresh_same_owner_replayed
);
sizes!(judge_only_80x24, judge_only_120x36, fresh_judge_only);
sizes!(retired_guided_80x24, retired_guided_120x36, retired_guided);
sizes!(resolved_80x24, resolved_120x36, resolved_without_terminal);

sizes!(
    same_cursor_ack_80x24,
    same_cursor_ack_120x36,
    fresh_same_owner_equal_cursor
);

fn opaque_summary_contract(size: (u16, u16), owner_changed: bool, summary_cursor: i64) {
    let old = plan(ContestId::new(), 0.123456);
    let live = plan(old.contest_id, 0.234560);
    let EnvelopePayload::TuneState(terminal) = complete(old.contest_id) else {
        unreachable!()
    };
    let summary = RoomSnapshot {
        cursor: Some(Cursor::new(3).unwrap()),
        context: parser::ParseContext {
            active_contest: Some(ContestState::Tune(terminal)),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut app = app(size);
    app.session.restore(summary);
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: PendingPreflight::Contest(live.clone()),
        cursor: Cursor::new(3).unwrap(),
    });
    assert_eq!(
        app.cost_review().map(id),
        Some(live.plan_id),
        "current-head fresh acknowledgement must bridge opaque history"
    );
    draw(&mut app, size);
    // A later authoritative summary may omit the older state-event history.
    let mut later = app.session.snapshot.clone();
    later.cursor = Some(Cursor::new(summary_cursor).unwrap());
    // Restore projects terminal context into the contest view and clears its
    // active pointer; a later opaque snapshot supplies that summary again.
    later.context.active_contest = app
        .session
        .contests
        .get(&old.contest_id)
        .unwrap()
        .state
        .clone();
    if owner_changed {
        let Some(ContestState::Tune(state)) = &mut later.context.active_contest else {
            unreachable!()
        };
        state.state_version = 3;
    }
    assert!(later.events.is_empty());
    app.session.restore(later);
    let visible = draw(&mut app, size);
    if owner_changed && summary_cursor > 3 {
        assert!(
            app.cost_review().is_none(),
            "an older ack cannot survive a changed terminal owner summary: {visible}"
        );
        assert!(!app.read_only_surface());
        key(&mut app, KeyCode::Char('y'));
        assert!(
            !matches!(app.pending, Some(Request::ContestConfirm { plan_id, .. }) if plan_id == live.plan_id)
        );
    } else {
        assert_eq!(
            app.cost_review().map(id),
            Some(live.plan_id),
            "unrelated head movement cannot retire fresh authority"
        );
        key(&mut app, KeyCode::Char('y'));
        assert!(
            matches!(app.pending, Some(Request::ContestConfirm { plan_id, .. }) if plan_id == live.plan_id)
        );
    }
}
fn opaque_terminal_summary(size: (u16, u16)) {
    opaque_summary_contract(size, true, 4);
}
fn opaque_unchanged_summary(size: (u16, u16)) {
    opaque_summary_contract(size, false, 4);
}

sizes!(
    opaque_terminal_80x24,
    opaque_terminal_120x36,
    opaque_terminal_summary
);

sizes!(
    opaque_unchanged_80x24,
    opaque_unchanged_120x36,
    opaque_unchanged_summary
);

fn opaque_same_head(size: (u16, u16)) {
    opaque_summary_contract(size, true, 3);
}
sizes!(
    opaque_same_head_80x24,
    opaque_same_head_120x36,
    opaque_same_head
);
