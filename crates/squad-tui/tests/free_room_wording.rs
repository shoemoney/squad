use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::{Actor, Model, Nick, Text};
use squad_tui::{app::App, fx::TerminalCaps, ui};
use std::time::Duration;

fn model(nick: Actor, price: &str) -> Model {
    Model {
        nick,
        requested_slug: Text::new("fixture/model").unwrap(),
        resolved_slug: Text::new("fixture/model").unwrap(),
        roster_order: None,
        context_length: 4096,
        pricing: serde_json::json!({"prompt":price,"completion":"0","request":"0"}),
        resolved_at: "2026-11-30T00:00:00Z".parse().unwrap(),
    }
}
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, true, (80, 24).into()).unwrap());
    let nick = Nick::new("alpha").unwrap();
    app.session.snapshot.context.roster = vec![nick.clone()];
    app.session.snapshot.models = vec![model(Actor::Member(nick), "0")];
    app.session.snapshot.daily_spend.limit_usd = 0.;
    app
}
fn screen(app: &mut App) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(80)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}
#[test]
fn free_room_does_not_hide_unresolved_costs_from_other_or_finished_work() {
    let mut app = app();
    app.session.snapshot.daily_spend.unknown_calls = 2;
    assert_eq!(app.replies_in_progress(), 0);
    assert!(app.accounting_visible());
    let text = screen(&mut app).join("\n");
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("Cost unknown"), "{text}");
    assert!(!text.contains("replies in progress"), "{text}");
}

fn finished_uncosted_call(slug: &str) -> squad_protocol::CommittedEnvelope {
    use squad_protocol::*;
    let now = "2026-12-01T00:00:00Z".parse().unwrap();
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
        content: EnvelopePayload::UsageRecord(UsageRecord {
            provider_metadata: Default::default(),
            work_id: WorkId::new(),
            attempt: 1,
            target: Target::Member(Nick::new("alpha").unwrap()),
            context_id: ContextId("alpha".into()),
            provider_request_id: None,
            model: Text::new(slug).unwrap(),
            started_at: now,
            ended_at: Some(now),
            outcome: UsageOutcome::Completed,
            usage: None,
            estimated_cost_usd: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
            response_model: None,
            day: "2026-12-01".into(),
        }),
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: now,
            commit_index: 0,
            commit_size: 1,
        },
    }
}
#[test]
fn old_free_unpriced_calls_never_hide_a_paid_unknown_call_today() {
    // Session history holds a settled free call from an earlier day; today's
    // single unknown call is a paid one. The notice must stay visible.
    let mut app = app();
    app.session.snapshot.daily_spend.unknown_calls = 1;
    app.session
        .snapshot
        .events
        .push(finished_uncosted_call("fixture/model"));
    assert!(app.accounting_visible());
    assert!(screen(&mut app).join("\n").contains("Cost unknown"));
}
