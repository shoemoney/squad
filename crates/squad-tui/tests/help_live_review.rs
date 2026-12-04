//! Help must describe the exact live price review selected by the app.
#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App, fx::TerminalCaps, help::HelpContext, session::RoomSnapshot, widgets::help::HelpState,
};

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

fn render(state: &HelpState, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::widgets::help::render(state, frame.area(), frame.buffer_mut()))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}
fn live_second(size: (u16, u16)) {
    let retired = plan(ContestId::new(), 0.1234);
    let mut live = plan(ContestId::new(), 0.2345);
    live.participants = ["delta", "epsilon", "zeta"]
        .map(|nick| nick.parse().unwrap())
        .into();
    let mut snapshot = history(&retired, true);
    snapshot
        .preflights
        .push(PendingPreflight::Contest(live.clone()));
    let mut app = app(size);
    app.session.restore(snapshot);
    let selected = match app.cost_review().unwrap() {
        PendingPreflight::Contest(plan) => plan.plan_id,
        _ => unreachable!(),
    };
    assert_eq!(
        selected, live.plan_id,
        "fixture must have a live second quote"
    );
    let help = HelpState::from_app(&app, HelpContext::Confirm);
    let notice = help.notice.as_deref().unwrap();
    assert!(
        notice.contains("delta, epsilon, zeta"),
        "help must describe the plan approved by the keys: {notice}"
    );
    assert!(
        !notice.contains("alpha, beta, gamma"),
        "retired roster leaked into help: {notice}"
    );
    assert!(
        human_price::contains(&notice, "$0.23"),
        "help uses live cost: {notice}"
    );
    assert!(
        !human_price::contains(&notice, "$0.12"),
        "retired cost leaked into help: {notice}"
    );
    let visible = render(&help, size);
    assert!(
        visible.contains("delta, epsilon, zeta"),
        "live roster must be on the first help page: {visible}"
    );
}
fn retired_does_not_block_examples(size: (u16, u16)) {
    let retired = plan(ContestId::new(), 0.1234);
    let snapshot = history(&retired, true);
    let mut control = app(size);
    let mut without_retired_row = snapshot.clone();
    without_retired_row.preflights.clear();
    control.session.restore(without_retired_row);
    let ordinary = HelpState::from_app(&control, HelpContext::Tune);
    let example = ordinary.example().expect("Tune offers a starter example");
    let mut app = app(size);
    app.session.restore(snapshot);
    assert!(app.cost_review().is_none(), "fixture has no live review");
    let help = HelpState::from_app(&app, HelpContext::Tune);
    assert_eq!(
        help.example(),
        Some(example),
        "retired history cannot disable prompt examples"
    );
    assert_eq!(
        render(&help, size),
        render(&ordinary, size),
        "retired reviews cannot change help availability or guidance"
    );
}
#[test]
fn help_describes_live_second_review_80x24() {
    live_second((80, 24));
}
#[test]
fn help_describes_live_second_review_120x36() {
    live_second((120, 36));
}
#[test]
fn retired_review_does_not_block_help_examples_80x24() {
    retired_does_not_block_examples((80, 24));
}
#[test]
fn retired_review_does_not_block_help_examples_120x36() {
    retired_does_not_block_examples((120, 36));
}
