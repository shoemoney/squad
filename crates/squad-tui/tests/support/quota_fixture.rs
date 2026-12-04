use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};

pub fn app(reset: i64) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (100, 24).into()).unwrap());
    let received = squad_protocol::free_quota::now();
    let raw = serde_json::json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"quota_received_ms":received.timestamp_millis(),"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Remaining":"0","X-RateLimit-Reset":reset.to_string()}}}}).to_string();
    let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":received,"seq":"1","acceptedAt":received,"commitIndex":0,"commitSize":1,"kind":"work.state","payload":{"workId":WorkId::new(),"triggerEventId":EventId::new(),"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":{"code":"RATE_LIMITED","text":"Account quota exhausted","retryable":false,"providerStatus":429,"providerMessage":raw}}})).unwrap();
    app.session.snapshot.events.push(event);
    app
}
pub fn quote(app: &mut App) -> EventId {
    let id = EventId::new();
    let mut event = app.session.snapshot.events[0].clone();
    event.base.id = EventId::new();
    event.commit.seq = Cursor::new(
        app.session
            .snapshot
            .events
            .iter()
            .map(|e| e.commit.seq.get())
            .max()
            .unwrap()
            + 1,
    )
    .unwrap();
    let contest_id = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::WorkState(w) => w.contest_id,
            _ => None,
        });
    event.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{id}")),
        text: Text::diagnostic("Paid continuation quote: up to $0.001000. Press c to accept."),
        work_id: None,
        debate_id: None,
        case_id: None,
        contest_id,
    });
    app.session.snapshot.events.push(event);
    id
}
