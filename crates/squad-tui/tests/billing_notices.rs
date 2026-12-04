use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::{FakeRoom, RoomPort, RoomSnapshot, Session, local_day},
};
use std::time::Duration;

fn reduce(session: &mut Session, event: CommittedEnvelope) {
    session.reduce(
        FeedItem::Committed(event),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn event(seq: u64, payload: EnvelopePayload) -> CommittedEnvelope {
    let content = serde_json::to_value(payload).unwrap();
    serde_json::from_value(serde_json::json!({
        "version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),
        "sender":"system","recipients":["me"],"createdAt":"2026-12-01T12:00:00Z",
        "seq":seq.to_string(),"acceptedAt":"2026-12-01T12:00:00Z","commitIndex":0,"commitSize":1,
        "kind":content["kind"],"payload":content["payload"]
    }))
    .unwrap()
}
fn notice(code: &str, text: &str) -> EnvelopePayload {
    EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(code),
        text: Text::diagnostic(text),
        work_id: None,
        contest_id: None,
        case_id: None,
        debate_id: None,
    })
}
fn budget(day: &str, spent: f64, estimated: f64) -> EnvelopePayload {
    EnvelopePayload::BudgetState(BudgetStateEvent {
        day: day.into(),
        spent_usd: spent,
        reserved_usd: 0.,
        limit_usd: 1.,
        estimated_usd: estimated,
        unknown_calls: 0,
        unresolved_attempts: 0,
    })
}
fn screen(mut session: Session, width: u16, height: u16) -> String {
    screen_state(&mut session, width, height)
}
fn screen_state(session: &mut Session, width: u16, height: u16) -> String {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.session = std::mem::take(session);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content
        .chunks(width as usize)
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");
    *session = app.session;
    rendered
}
#[tokio::test]
async fn billing_notices_render_live_and_reopened_once() {
    let work: WorkId = "01900000-0000-7000-8000-000000000001".parse().unwrap();
    for (name, code, text, spent, estimated, settled) in [
        (
            "estimate",
            billing::ESTIMATE_NOTICE_CODE,
            billing::estimate_notice_text(work, 500_000),
            0.5,
            0.5,
            None,
        ),
        (
            "correction",
            billing::CORRECTION_NOTICE_CODE,
            billing::correction_notice_text(work, &local_day(), 1_420_000, 1_000_000),
            1.42,
            0.,
            None,
        ),
        // The producer's ordinary-correction event is a separate owner hand-off.
        // Exercise the terminal contract with a hand-built event and its budget.
        (
            "ordinary_correction",
            billing::CORRECTION_NOTICE_CODE,
            format!(
                "A provider receipt corrected work {work}: spend for {} is now $0.125000, within its $1.000000 daily limit. The $0.500000 estimate was replaced by the settled provider charge of $0.125000.",
                local_day()
            ),
            0.5,
            0.5,
            Some(0.125),
        ),
    ] {
        assert!(billing::is_notice(code));
        let room = FakeRoom::new();
        room.commit(Actor::System, budget(&local_day(), spent, estimated));
        room.commit(Actor::System, notice(code, &text));
        if let Some(actual) = settled {
            // Core corrections precede the original day's budget in the commit.
            room.commit(Actor::System, budget(&local_day(), actual, 0.));
        }
        let snapshot = room.state().await;
        let mut live = Session::default();
        live.snapshot.context = snapshot.context.clone();
        live.snapshot.models = snapshot.models.clone();
        for e in snapshot.events.clone() {
            reduce(&mut live, e);
        }
        let duplicate = snapshot
            .events
            .iter()
            .find(
                |e| matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()==code),
            )
            .unwrap()
            .clone();
        reduce(&mut live, duplicate.clone());
        assert_eq!(
            live.transcript
                .cards
                .values()
                .filter(|c| c.text == text)
                .count(),
            1
        );
        assert!(
            live.snapshot
                .context
                .records
                .iter()
                .any(|r| r.kind.as_str() == "billing.report")
        );
        let mut reopened = Session::default();
        reopened.restore(snapshot);
        reduce(&mut reopened, duplicate);
        assert_eq!(
            reopened
                .transcript
                .cards
                .values()
                .filter(|c| c.text == text)
                .count(),
            1
        );
        for (w, h) in [(80, 24), (120, 40)] {
            // Replace the local date so the reviewed screen is stable on every day.
            let actual =
                screen(reopened_session(&reopened), w, h).replace(&local_day(), "2026-12-04");
            assert!(
                actual.contains("Billing estimate finalized")
                    || actual.contains("provider receipt corrected"),
                "{actual}"
            );
            if name == "estimate" {
                assert!(
                    actual.lines().nth(1).unwrap().starts_with("~$0.50"),
                    "{actual}"
                );
            }
            if name == "ordinary_correction" {
                assert!(actual.contains("$0.125000"), "{actual}");
                assert!(
                    !actual.lines().nth(1).unwrap().contains("Paid work blocked"),
                    "{actual}"
                );
                assert_eq!(reopened.snapshot.daily_spend.estimated, Some(0));
            }
            if name == "correction" {
                assert!(
                    actual.contains(
                        "Paid work blocked until day ends or limit changes: SQUAD_DAILY_MAX_USD"
                    ),
                    "{actual}"
                );
            }
            let mut live_render = Session::default();
            live_render.snapshot.context = live.snapshot.context.clone();
            live_render.snapshot.models = live.snapshot.models.clone();
            for event in live.snapshot.events.clone() {
                reduce(&mut live_render, event);
            }
            let live_screen = screen(live_render, w, h).replace(&local_day(), "2026-12-04");
            assert_eq!(
                actual.lines().skip(1).collect::<Vec<_>>(),
                live_screen.lines().skip(1).collect::<Vec<_>>()
            );
            insta::assert_snapshot!(format!("billing_{name}_{w}x{h}"), actual);
        }
    }
}
fn reopened_session(source: &Session) -> Session {
    let mut session = Session::default();
    session.restore(source.snapshot.clone());
    session
}
#[test]
fn yesterday_receipt_cannot_replace_today_live_or_reopened() {
    let today = local_day();
    let yesterday = chrono::Local::now()
        .date_naive()
        .pred_opt()
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    let mut session = Session::default();
    reduce(&mut session, event(1, budget(&today, 0.15, 0.)));
    reduce(&mut session, event(2, budget(&yesterday, 0.42, 0.)));
    assert_eq!(session.snapshot.daily_spend.day, today);
    assert_eq!(session.snapshot.daily_spend.spent_usd, 0.15);
    assert_eq!(session.snapshot.events.len(), 2);
    assert_eq!(
        reopened_session(&session).snapshot.daily_spend.spent_usd,
        0.15
    );
}
#[test]
fn idle_budget_rolls_over_on_render_without_an_event() {
    let mut session = Session::default();
    session.snapshot.daily_spend.day = "2000-01-01".into();
    session.snapshot.daily_spend.spent_usd = 0.42;
    session.snapshot.daily_spend.limit_usd = 1.;
    session.snapshot.daily_spend.estimated = Some(420_000);
    session.snapshot.daily_spend.correction_day = Some("2000-01-01".into());
    let output = screen(session, 80, 24);
    assert!(
        output.contains("Today · awaiting accounting update"),
        "{output}"
    );
    assert!(!output.contains("$0.42"), "{output}");
    assert!(!output.contains("Paid work blocked"), "{output}");
    let mut view = squad_tui::session::DailySpendView {
        day: "2026-12-03".into(),
        spent_usd: 0.42,
        limit_usd: 1.,
        ..Default::default()
    };
    view.roll_to_day("2026-12-03");
    assert_eq!(view.spent_usd, 0.42);
    view.roll_to_day("2026-12-04");
    assert_eq!(view.day, "2026-12-04");
    assert_eq!(view.spent_usd, 0.);
    assert!(view.awaiting_day_update);
    let mut current = Session::default();
    current.snapshot.daily_spend = view;
    current.snapshot.daily_spend.roll_to_day(&local_day());
    reduce(&mut current, event(1, budget(&local_day(), 0.25, 0.)));
    assert!(!current.snapshot.daily_spend.awaiting_day_update);
    assert_eq!(current.snapshot.daily_spend.spent_usd, 0.25);
}
#[test]
fn legacy_and_anchored_quota_reset_warnings_survive_reopening() {
    for anchored in [false, true] {
        let received: DateTime = "2026-12-01T12:00:00Z".parse().unwrap();
        let mut metadata = serde_json::json!({"limit_source":"openrouter_free_tier_daily", "quota_reset_ms":received.timestamp_millis()+2*86_400_000});
        if anchored {
            metadata["quota_received_ms"] = (received.timestamp_millis() - 2 * 86_400_000).into();
            // Plausible against event acceptance, bogus against the transport receipt.
            metadata["quota_reset_ms"] = (received.timestamp_millis() + 86_400_000).into();
        }
        let error: ErrorPayload = serde_json::from_value(serde_json::json!({
            "code":"RATE_LIMITED","text":"Account quota exhausted","retryable":false,"providerStatus":429,
            "providerMessage":serde_json::json!({"error":{"metadata":metadata}}).to_string()
        })).unwrap();
        for payload in [EnvelopePayload::Error(error.clone()), serde_json::from_value(serde_json::json!({"kind":"work.state","payload":{"workId":WorkId::new(),"triggerEventId":EventId::new(),"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":error}})).unwrap()] {
            let e=event(1,payload);
            let mut live=Session::default();
            reduce(&mut live,e.clone());
            let mut restored=Session::default();
            restored.restore(RoomSnapshot { events:vec![e], ..Default::default() });
            for session in [&live,&restored] {
                assert!(session.transcript.cards.values().any(|c| c.text.contains(free_quota::IGNORED_RESET_LINE)));
                let line=session.transcript.cards.values().find(|c| c.text.contains(free_quota::IGNORED_RESET_LINE)).unwrap().text.as_str();
                assert!(line.contains("Retry later") && line.contains("paid quote") && line.contains("cancel"),"{line}");
                assert!(!line.contains("Resets"));
                for (w,h) in [(80,24),(120,40)] {
                    let rendered=screen(reopened_session(session),w,h);
                    assert!(rendered.contains("ignored an implausible"),"{rendered}");
                    let words=rendered.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert!(words.contains("paid quote") && words.contains("cancel"),"{rendered}");
                }
            }
        }
    }
}

#[test]
fn correction_warning_retires_after_limit_raise_and_ignores_prior_day() {
    let mut session = Session::default();
    let today = local_day();
    let yesterday = chrono::Local::now()
        .date_naive()
        .pred_opt()
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    reduce(&mut session, event(1, budget(&today, 1.42, 0.)));
    reduce(
        &mut session,
        event(
            2,
            notice(
                billing::CORRECTION_NOTICE_CODE,
                &format!("spend for {today} is now above its limit"),
            ),
        ),
    );
    assert!(
        session
            .snapshot
            .daily_spend
            .label()
            .contains("Paid work blocked")
    );
    for (w, h) in [(80, 24), (120, 40)] {
        assert!(
            screen_state(&mut session, w, h)
                .lines()
                .nth(1)
                .unwrap()
                .contains("Paid work blocked")
        );
    }
    // Real producer order: the dated correction precedes its original-day budget.
    reduce(
        &mut session,
        event(
            3,
            notice(
                billing::CORRECTION_NOTICE_CODE,
                &format!("spend for {yesterday} is now above its limit"),
            ),
        ),
    );
    reduce(&mut session, event(4, budget(&yesterday, 2.42, 0.)));
    assert_eq!(
        session.snapshot.daily_spend.correction_day.as_deref(),
        Some(today.as_str())
    );
    for (w, h) in [(80, 24), (120, 40)] {
        let live = screen_state(&mut session, w, h);
        assert!(
            live.lines().nth(1).unwrap().contains("Paid work blocked"),
            "{live}"
        );
    }
    let mut replay = reopened_session(&session);
    assert_eq!(
        replay.snapshot.daily_spend.correction_day.as_deref(),
        Some(today.as_str())
    );
    for (w, h) in [(80, 24), (120, 40)] {
        assert!(
            screen_state(&mut replay, w, h)
                .lines()
                .nth(1)
                .unwrap()
                .contains("Paid work blocked")
        );
    }
    let mut raised = budget(&today, 1.42, 0.);
    if let EnvelopePayload::BudgetState(ref mut b) = raised {
        b.limit_usd = 2.;
    }
    reduce(&mut session, event(5, raised.clone()));
    reduce(&mut replay, event(5, raised));
    for state in [&mut session, &mut replay] {
        assert!(
            !state
                .snapshot
                .daily_spend
                .label()
                .contains("Paid work blocked")
        );
        for (w, h) in [(80, 24), (120, 40)] {
            assert!(
                !screen_state(state, w, h)
                    .lines()
                    .nth(1)
                    .unwrap()
                    .contains("Paid work blocked")
            );
        }
    }
    reduce(
        &mut session,
        event(
            6,
            notice(
                billing::CORRECTION_NOTICE_CODE,
                &format!("spend for {yesterday} is now above its limit"),
            ),
        ),
    );
    assert!(
        !screen(session, 80, 24)
            .lines()
            .nth(1)
            .unwrap()
            .contains("Paid work blocked")
    );
    // The same day scoping applies before the first post-midnight render,
    // when the internal money projection can still belong to yesterday.
    let mut before_render = Session::default();
    reduce(&mut before_render, event(1, budget(&yesterday, 0.25, 0.)));
    reduce(
        &mut before_render,
        event(
            2,
            notice(
                billing::CORRECTION_NOTICE_CODE,
                &format!("spend for {today} is now above its limit"),
            ),
        ),
    );
    reduce(
        &mut before_render,
        event(
            3,
            notice(
                billing::CORRECTION_NOTICE_CODE,
                &format!("spend for {yesterday} is now above its limit"),
            ),
        ),
    );
    reduce(&mut before_render, event(4, budget(&yesterday, 2.42, 0.)));
    assert_eq!(
        before_render.snapshot.daily_spend.correction_day.as_deref(),
        Some(today.as_str())
    );
    let mut before_replay = reopened_session(&before_render);
    for state in [&mut before_render, &mut before_replay] {
        for (w, h) in [(80, 24), (120, 40)] {
            assert!(
                screen_state(state, w, h)
                    .lines()
                    .nth(1)
                    .unwrap()
                    .contains("Paid work blocked")
            );
        }
        let mut raised = budget(&today, 1.42, 0.);
        if let EnvelopePayload::BudgetState(ref mut b) = raised {
            b.limit_usd = 2.;
        }
        reduce(state, event(5, raised));
        assert!(
            !screen_state(state, 80, 24)
                .lines()
                .nth(1)
                .unwrap()
                .contains("Paid work blocked")
        );
    }
}
