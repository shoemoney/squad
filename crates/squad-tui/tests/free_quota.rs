use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;

fn app(reset: i64) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (100, 24).into()).unwrap());
    let received = squad_protocol::free_quota::now();
    let raw = serde_json::json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"quota_received_ms":received.timestamp_millis(),"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Remaining":"0","X-RateLimit-Reset":reset.to_string()}}}}).to_string();
    let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":received,"seq":"1","acceptedAt":received,"commitIndex":0,"commitSize":1,"kind":"work.state","payload":{"workId":WorkId::new(),"triggerEventId":EventId::new(),"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":{"code":"RATE_LIMITED","text":"Account quota exhausted","retryable":false,"providerStatus":429,"providerMessage":raw}}})).unwrap();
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
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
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
    let mut waiting = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    key(&mut waiting, KeyCode::Enter);
    assert!(waiting.quit);
    assert!(waiting.pending.is_none());
    assert_eq!(waiting.session.snapshot.events.len(), 1);
    let reset = app(1);
    assert!(squad_tui::free_quota::reset(&reset).is_none());
}

#[test]
fn paid_quote_and_a_spending_refusal_are_both_visible() {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let mut quoted = a.session.snapshot.events[0].clone();
    quoted.base.id = EventId::new();
    quoted.commit.seq = Cursor::new(2).unwrap();
    let quote_id = EventId::new();
    quoted.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{quote_id}")),
        text: Text::diagnostic("Paid continuation quote: up to $0.001000. Press c to accept."),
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
    assert!(text.contains("$0.001000"), "{text}");
    assert!(text.contains("exceeds today's spending cap"), "{text}");
    assert!(text.contains("[q] Quit"), "{text}");
    key(&mut a, KeyCode::Char('c'));
    assert!(
        matches!(a.pending,Some(Request::FreeQuotaPaid { quote_id:Some(id),.. }) if id == quote_id)
    );
}

#[test]
fn legacy_quota_replay_uses_its_saved_local_receipt() {
    let now = squad_protocol::free_quota::now();
    let reset = now.timestamp_millis() + 6 * 3_600_000;
    let mut original = app(reset);
    let event = &mut original.session.snapshot.events[0];
    event.commit.accepted_at = now - Duration::from_secs(18 * 3_600);
    let EnvelopePayload::WorkState(work) = &mut event.content else {
        unreachable!()
    };
    let error = work.error.as_mut().unwrap();
    let mut raw: serde_json::Value =
        serde_json::from_str(error.provider_message.as_deref().unwrap()).unwrap();
    raw["error"]["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("quota_received_ms");
    error.provider_message = Some(raw.to_string());
    let receipt = event.commit.accepted_at;
    let expected = DateTime::from_timestamp_millis(reset);
    assert_eq!(squad_tui::free_quota::reset(&original), expected);
    let saved = serde_json::to_string(&original.session.snapshot.events).unwrap();
    let mut reopened = app(1);
    reopened.session.snapshot.events = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        reopened.session.snapshot.events[0].commit.accepted_at,
        receipt
    );
    assert_eq!(squad_tui::free_quota::reset(&reopened), expected);
    // The old year-2100 fixture was implausible, independently of replay fixes.
    assert!(squad_tui::free_quota::reset(&app(4_102_444_800_000)).is_none());
}

#[test]
fn quota_keys_do_not_cancel_a_question_behind_the_pause() {
    for code in [KeyCode::Char('n'), KeyCode::Char('q')] {
        let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
        a.session
            .snapshot
            .preflights
            .push(PendingPreflight::Question(QuestionPreflight {
                run_id: EventId::new(),
                receipt_id: "fixture".into(),
                quote: AdmissionQuoteView {
                    fingerprint: "fixture".into(),
                    upper_bound_micros: 1_250_000,
                    price_class: AdmissionPriceClass::Paid,
                },
                work_ids: vec![],
                expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
                reason: QuestionReviewReason::AboveThreshold,
            }));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        key(&mut a, code);
        assert!(a.pending.is_none());
        assert_eq!(a.quit, code == KeyCode::Char('q'));
    }
}
