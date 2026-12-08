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
fn all_free_room_keeps_no_charge_wording_while_replies_run() {
    let mut app = app();
    for calls in [0, 2] {
        app.session.snapshot.participants = (0..calls)
            .map(|i| squad_protocol::Presence {
                nick: Nick::new(&format!("member{i}")).unwrap(),
                status: squad_protocol::PresenceStatus::Streaming,
                work_id: Some(squad_protocol::WorkId::new()),
                queue_depth: 0,
                error_code: None,
                observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
            })
            .collect();
        assert_eq!(app.replies_in_progress(), calls);
        // Free calls with known zero cost do not invent unknown accounting.
        let rows = screen(&mut app);
        let text = rows.join("\n");
        assert!(text.contains("Free models: no charge"), "{text}");
        assert_eq!(text.contains("2 replies in progress"), calls == 2, "{text}");
        assert!(!text.contains("No paid budget"));
        assert!(!text.contains("unknown"));
        assert!(!app.accounting_visible());
    }
}
#[test]
fn mixed_room_keeps_existing_budget_and_accounting_wording() {
    let mut app = app();
    app.session
        .snapshot
        .models
        .push(model(Actor::Member(Nick::new("beta").unwrap()), "0.01"));
    app.session.snapshot.daily_spend.unknown_calls = 2;
    let rows = screen(&mut app);
    let text = rows.join("\n");
    assert!(
        text.contains("No paid budget · 2 calls awaiting accounting"),
        "{text}"
    );
    // Check the complete advice across its wrapping at 80 columns.
    assert!(text.contains("F7"));
    let flat = app
        .status_notices
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        flat.contains(
            "Cost unknown: pending is a held reserve, unknown counts calls without a final cost."
        ),
        "{text}"
    );
    assert!(
        flat.contains("Use /help participants for the budget terms before another run."),
        "{text}"
    );
    assert!(!text.contains("Free models: no charge"));
    assert!(app.accounting_visible());
}
#[test]
fn free_member_header_does_not_invent_a_judge_seat() {
    let mut app = app();
    for separate_judge in [false, true] {
        if separate_judge {
            app.session.snapshot.models.push(model(Actor::Judge, "0"));
        }
        let rows = screen(&mut app);
        assert!(
            rows[0].contains("SQUAD / New room · FREE: alpha"),
            "{}",
            rows[0]
        );
        assert!(!rows[0].contains("judge"), "{}", rows[0]);
    }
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
#[test]
fn finished_paid_calls_without_a_receipt_cost_still_raise_the_unknown_cost_notice() {
    let mut app = app();
    app.session
        .snapshot
        .models
        .push(model(Actor::Member(Nick::new("beta").unwrap()), "0.01"));
    app.session.snapshot.daily_spend.unknown_calls = 1;
    app.session
        .snapshot
        .events
        .push(finished_uncosted_call("fixture/model"));
    assert!(app.accounting_visible());
}
#[test]
fn a_free_call_does_not_hide_an_unrelated_unknown_call() {
    let mut app = app();
    app.session.snapshot.daily_spend.unknown_calls = 2;
    app.session
        .snapshot
        .events
        .push(finished_uncosted_call("fixture/model"));
    assert!(app.accounting_visible());
}
