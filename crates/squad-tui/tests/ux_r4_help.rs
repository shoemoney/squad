use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::HelpContext,
    widgets::help::HelpState,
};
use std::time::Duration;

fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap())
}
fn frame(h: &HelpState) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::widgets::help::render(h, f.area(), f.buffer_mut()))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn f1_running_cost_and_human_tasks_precede_reference() {
    use squad_protocol::*;
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(ContestState::Generic(GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Survey,
        state_version: 1,
        status: Text::new("COLLECTING").unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    }));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(text.find("/stop").unwrap() < text.find("Local keys").unwrap());
    a.help = None;
    a.session.snapshot.context.active_contest = None;
    a.session.snapshot.daily_spend.unknown_calls = 1;
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(
        text.find("Wait for accounting").unwrap() < text.find("/help:").unwrap(),
        "{text}"
    );
    a.help = None;
    a.session.snapshot.daily_spend.unknown_calls = 0;
    a.session.snapshot.context.pending_human = Some(parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Debugging,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "Which result did you observe?".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec!["O1".into()],
        answers: Default::default(),
    });
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let text = frame(a.help.as_ref().unwrap());
    assert!(text.find("/answer O1").unwrap() < text.find("Local keys").unwrap());
    assert!(text.contains("/continue records an unknown"));
}

#[test]
fn f1_plan_confirmation_explains_authorization_before_reference() {
    use squad_protocol::*;
    let mut a = app();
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
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let h = a.help.as_ref().unwrap();
    assert_eq!(h.context, HelpContext::Confirm);
    let text = frame(h);
    assert!(text.find("Enter runs only when").unwrap() < text.find("/help:").unwrap_or(text.len()));
    assert!(text.contains("Expected cost") && text.contains("upper bound"));
    assert_eq!(
        a.session.snapshot.preflights.len(),
        1,
        "F1 cannot authorize the plan"
    );
    assert!(a.pending.is_none());
}
