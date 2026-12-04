#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;

fn app(reset: i64) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (100, 24).into()).unwrap());
    let raw = serde_json::json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Remaining":"0","X-RateLimit-Reset":reset.to_string()}}}}).to_string();
    let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-03T00:00:00Z","seq":"1","acceptedAt":"2026-12-03T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"work.state","payload":{"workId":WorkId::new(),"triggerEventId":EventId::new(),"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":{"code":"RATE_LIMITED","text":"Account quota exhausted","retryable":false,"providerStatus":429,"providerMessage":raw}}})).unwrap();
    app.session.snapshot.events.push(event);
    app
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
#[test]
fn quota_screen_defaults_to_durable_wait_and_paid_starts_with_a_quote() {
    let mut a = app(4102444800000);
    let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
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
    assert!(text.contains("> Enter: wait and resume"), "{text}");
    assert!(text.contains("Resets") && text.contains("[q] Quit"));
    key(&mut a, KeyCode::Char('p'));
    assert!(matches!(
        a.pending,
        Some(Request::FreeQuotaPaid { quote_id: None, .. })
    ));
    assert!(!a.quit);
    let mut waiting = app(4102444800000);
    key(&mut waiting, KeyCode::Enter);
    assert!(waiting.quit);
    assert!(waiting.pending.is_none());
    assert_eq!(waiting.session.snapshot.events.len(), 1);
    let reset = app(1);
    assert!(squad_tui::free_quota::reset(&reset).is_none());
}

#[test]
fn paid_quote_and_a_spending_refusal_are_both_visible() {
    let mut a = app(4102444800000);
    let mut quoted = a.session.snapshot.events[0].clone();
    quoted.base.id = EventId::new();
    quoted.commit.seq = Cursor::new(2).unwrap();
    let quote_id = EventId::new();
    quoted.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{quote_id}")),
        text: Text::diagnostic("Paid continuation quote: up to $0.0010. Press c to accept."),
        work_id: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    });
    a.session.snapshot.events.push(quoted);
    a.session.last_error =
        Some("The quote exceeds today's spending cap. Raise the cap or wait for reset.".into());
    let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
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
    assert!(human_price::contains(&text, "$0.0010"), "{text}");
    assert!(text.contains("exceeds today's spending cap"), "{text}");
    assert!(text.contains("[q] Quit"), "{text}");
    key(&mut a, KeyCode::Char('c'));
    assert!(
        matches!(a.pending,Some(Request::FreeQuotaPaid { quote_id:Some(id),.. }) if id == quote_id)
    );
}
