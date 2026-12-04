#[path = "support/human_price.rs"]
mod human_price;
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
    assert!(text.contains("Stay; wait for the free reset"), "{text}");
    assert!(text.contains("Resets") && text.contains("[q] Quit"));
    key(&mut a, KeyCode::Char('p'));
    assert!(matches!(
        a.pending,
        Some(Request::FreeQuotaPaid { quote_id: None, .. })
    ));
    assert!(!a.quit);
    let mut waiting = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    key(&mut waiting, KeyCode::Enter);
    assert!(!waiting.quit);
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

fn deliver(app: &mut App, event: CommittedEnvelope) {
    app.session.reduce(
        FeedItem::Committed(event),
        squad_tui::fx::FeedOrigin::Live,
        Duration::ZERO,
        &mut squad_tui::fx::FxQueue::new(),
    );
}
fn held_app() -> (App, WorkId) {
    let reset: DateTime = "2026-12-01T18:00:00Z".parse().unwrap();
    let received: DateTime = "2026-12-01T10:00:00Z".parse().unwrap();
    let mut a = app(reset.timestamp_millis()); // The provider reset is long past.
    a.session.snapshot.events[0].commit.accepted_at = received;
    if let EnvelopePayload::WorkState(w) = &mut a.session.snapshot.events[0].content {
        let error = w.error.as_mut().unwrap();
        let mut raw: serde_json::Value =
            serde_json::from_str(error.provider_message.as_ref().unwrap()).unwrap();
        raw["error"]["metadata"]["quota_received_ms"] =
            serde_json::json!(received.timestamp_millis());
        error.provider_message = Some(raw.to_string());
    }
    let mut event = a.session.snapshot.events[0].clone();
    let work: WorkId = "01900000-0000-7000-8000-000000000001".parse().unwrap();
    if let EnvelopePayload::WorkState(w) = &mut a.session.snapshot.events[0].content {
        w.work_id = work;
    }
    event.base.id = EventId::new();
    event.commit.seq = Cursor::new(2).unwrap();
    event.commit.accepted_at = "2026-12-01T12:00:00Z".parse().unwrap();
    event.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic("FREE_QUOTA_AUTOMATIC_LIMIT"),
        text: Text::diagnostic("Automatic retry limit"),
        work_id: Some(work),
        contest_id: Some(ContestId::new()),
        case_id: None,
        debate_id: None,
    });
    let EnvelopePayload::SystemNotice(n) = &event.content else {
        panic!()
    };
    a.session.snapshot.context.active_contest =
        Some(ContestState::Selection(ContestSelectionState {
            contest_id: n.contest_id.unwrap(),
            kind: ContestKind::Debate,
            state: ContestSelectionStatus::AwaitingPick,
            state_version: 1,
            question_message_id: MessageId::new(),
            addressed: vec![],
            answers: vec![],
            required_picks: 2,
        }));
    deliver(&mut a, event);
    (a, work)
}
#[test]
fn held_after_reset_expiry_ctrl_c_and_reopen_keep_work() {
    let (mut a, _) = held_app();
    assert!(squad_tui::free_quota::held(&a).is_some());
    key(&mut a, KeyCode::Esc); // Leaving the surface must not turn held work into running work.
    let mut back = Terminal::new(TestBackend::new(80, 24)).unwrap();
    back.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let header = back.backend().buffer().content[..80]
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(header.contains("Saved and waiting") && header.contains("free retry limit"));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(a.pending.is_none());
    assert!(a.quit);
    let snapshot = a.session.snapshot.clone();
    let mut reopened = app(1);
    reopened.session.restore(snapshot);
    assert!(squad_tui::free_quota::held(&reopened).is_some());
    let mut screen = Terminal::new(TestBackend::new(80, 24)).unwrap();
    screen
        .draw(|f| squad_tui::ui::render(&mut reopened, f, Duration::ZERO))
        .unwrap();
    let text = screen
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(text.contains("Reopened and waiting to start") && text.contains("[p] Pay to continue"));
    key(&mut reopened, KeyCode::Enter);
    assert!(!reopened.quit);
    assert!(reopened.pending.is_none());
}
#[test]
fn held_clears_only_for_matching_work_or_paid_contest_approval() {
    for status in [
        WorkStatus::Running,
        WorkStatus::Completed,
        WorkStatus::Failed,
        WorkStatus::Cancelled,
    ] {
        let (mut a, work) = held_app();
        let mut e = a.session.snapshot.events[0].clone();
        e.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::WorkState(w) = &mut e.content else {
            panic!()
        };
        w.work_id = WorkId::new();
        w.status = status.clone();
        e.base.id = EventId::new();
        deliver(&mut a, e.clone());
        assert!(squad_tui::free_quota::held(&a).is_some());
        let EnvelopePayload::WorkState(w) = &mut e.content else {
            panic!()
        };
        w.work_id = work;
        e.commit.seq = Cursor::new(4).unwrap();
        e.base.id = EventId::new();
        deliver(&mut a, e);
        assert!(squad_tui::free_quota::held(&a).is_none());
    }
    let (mut a, _) = held_app();
    let mut approval = a.session.snapshot.events.last().unwrap().clone();
    approval.commit.seq = Cursor::new(3).unwrap();
    let EnvelopePayload::SystemNotice(n) = &mut approval.content else {
        panic!()
    };
    n.code = Text::diagnostic("FREE_QUOTA_PAID_APPROVED");
    n.work_id = None;
    approval.base.id = EventId::new();
    deliver(&mut a, approval);
    assert!(squad_tui::free_quota::held(&a).is_none());
}
#[test]
fn held_paid_quote_is_explicit_and_discard_requires_confirmation() {
    let (mut a, _) = held_app();
    key(&mut a, KeyCode::Char('p'));
    assert!(matches!(
        a.pending,
        Some(Request::FreeQuotaPaidFor { quote_id: None, .. })
    ));
    let (mut a, _) = held_app();
    key(&mut a, KeyCode::Char('d'));
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::Esc);
    assert!(a.pending.is_none());
    assert!(squad_tui::free_quota::held(&a).is_some());
    let (mut a, _) = held_app();
    key(&mut a, KeyCode::Char('d'));
    key(&mut a, KeyCode::Char('d'));
    assert!(matches!(a.pending, Some(Request::ContestStop { .. })));
}
#[test]
fn held_screens_mark_recommended_without_colour() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let screen = t
            .backend()
            .buffer()
            .content
            .chunks(w as usize)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(screen.contains("> Enter:") && screen.contains("(recommended)"));
        assert!(screen.contains("PAID quote"));
        let screen = normalize_held_local_times(screen);
        insta::assert_snapshot!(format!("quota_held_{w}x{h}"), screen);
    }
}

#[test]
fn held_enter_never_approves_an_above_limit_paid_quote() {
    let (mut a, _) = held_app();
    a.session.snapshot.daily_spend.limit_usd = 0.;
    let mut quote = a.session.snapshot.events.last().unwrap().clone();
    quote.commit.seq = Cursor::new(3).unwrap();
    let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
        panic!()
    };
    n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{}", EventId::new()));
    n.text = Text::diagnostic("PAID quote: up to $100.00; above your current limit.");
    a.session.snapshot.events.push(quote);
    key(&mut a, KeyCode::Enter);
    assert!(!a.quit);
    assert!(a.pending.is_none());
}

#[test]
fn held_quit_key_keeps_the_queued_contest() {
    let (mut a, _) = held_app();
    let events = a.session.snapshot.events.clone();
    key(&mut a, KeyCode::Char('q'));
    assert!(a.quit);
    assert!(a.pending.is_none());
    assert_eq!(a.session.snapshot.events, events);
}

#[test]
fn held_paid_refusal_is_visible_and_never_silently_approved() {
    let (mut a, _) = held_app();
    a.notice =
        Some("Paid quote exceeds your daily limit; choose free models or change the limit.".into());
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let screen = t
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(screen.contains("Paid quote exceeds your daily limit"));
    key(&mut a, KeyCode::Enter);
    assert!(!a.quit);
    assert!(a.pending.is_none());
}

#[test]
fn held_order_rehold_and_clear_replay_match_live() {
    let (mut a, work) = held_app();
    let marker = a.session.snapshot.events.last().unwrap().clone();
    let mut running = a.session.snapshot.events[0].clone();
    let EnvelopePayload::WorkState(w) = &mut running.content else {
        panic!()
    };
    w.work_id = work;
    w.status = WorkStatus::Running;
    w.error = None;
    running.base.id = EventId::new();
    running.commit.seq = Cursor::new(1).unwrap();
    deliver(&mut a, running.clone()); // A historical start cannot release the newer hold.
    assert!(squad_tui::free_quota::held(&a).is_some());
    key(&mut a, KeyCode::Esc);
    running.base.id = EventId::new();
    running.commit.seq = Cursor::new(3).unwrap();
    deliver(&mut a, running.clone());
    assert!(squad_tui::free_quota::held(&a).is_none());
    let mut again = marker.clone();
    again.base.id = EventId::new();
    again.commit.seq = Cursor::new(4).unwrap();
    deliver(&mut a, again);
    assert!(squad_tui::free_quota::held(&a).is_some());
    assert!(
        squad_tui::free_quota::reset(&a).is_some(),
        "a new hold must reopen its recovery choices"
    );
    running.base.id = EventId::new();
    running.commit.seq = Cursor::new(4).unwrap();
    deliver(&mut a, running); // Equal sequence is not a later start.
    assert!(squad_tui::free_quota::held(&a).is_some());
    let mut replay = app(1);
    replay.session.restore(a.session.snapshot.clone());
    assert_eq!(
        squad_tui::free_quota::held(&a),
        squad_tui::free_quota::held(&replay)
    );
    let mut clear = marker.clone();
    clear.base.id = EventId::new();
    clear.commit.seq = Cursor::new(10).unwrap();
    clear.content =
        serde_json::from_value(serde_json::json!({"kind":"room.cleared","payload":{"epoch":2}}))
            .unwrap();
    deliver(&mut a, clear);
    assert!(squad_tui::free_quota::held(&a).is_none());
    let mut replay = app(1);
    replay.session.restore(a.session.snapshot.clone());
    assert!(squad_tui::free_quota::held(&replay).is_none());
    let mut stale = marker.clone();
    stale.base.id = EventId::new();
    stale.commit.seq = Cursor::new(7).unwrap();
    deliver(&mut a, stale); // A late page from before clear cannot resurrect held work.
    assert!(squad_tui::free_quota::held(&a).is_none());
    assert!(a.session.transcript.cards.is_empty());
}

#[test]
fn reopened_held_screens_still_mark_the_safe_default() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (initial, _) = held_app();
        let mut a = app(1);
        a.session.restore(initial.session.snapshot);
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let screen = t
            .backend()
            .buffer()
            .content
            .chunks(w as usize)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(screen.contains("Reopened and waiting to start"));
        assert!(screen.contains("> Enter:") && screen.contains("(recommended)"));
        let screen = normalize_held_local_times(screen);
        insta::assert_snapshot!(format!("quota_reopened_{w}x{h}"), screen);
    }
}

#[test]
fn held_paid_approval_is_contest_scoped_and_ordered() {
    let (mut a, _) = held_app();
    let marker = a.session.snapshot.events.last().unwrap().clone();
    let mut second = marker.clone();
    second.base.id = EventId::new();
    second.commit.seq = Cursor::new(3).unwrap();
    let EnvelopePayload::SystemNotice(n) = &mut second.content else {
        panic!()
    };
    n.work_id = Some(WorkId::new());
    deliver(&mut a, second);
    let other = WorkId::new();
    let other_contest = ContestId::new();
    let mut third = marker.clone();
    third.base.id = EventId::new();
    third.commit.seq = Cursor::new(4).unwrap();
    let EnvelopePayload::SystemNotice(n) = &mut third.content else {
        panic!()
    };
    n.work_id = Some(other);
    n.contest_id = Some(other_contest);
    deliver(&mut a, third);
    let mut approval = marker.clone();
    approval.base.id = EventId::new();
    approval.commit.seq = Cursor::new(5).unwrap();
    let EnvelopePayload::SystemNotice(n) = &mut approval.content else {
        panic!()
    };
    n.code = Text::diagnostic("FREE_QUOTA_PAID_APPROVED");
    n.work_id = None;
    deliver(&mut a, approval.clone());
    assert!(
        squad_tui::free_quota::held(&a).is_some(),
        "approval cannot release another contest"
    );
    let mut start = a.session.snapshot.events[0].clone();
    start.base.id = EventId::new();
    start.commit.seq = Cursor::new(6).unwrap();
    let EnvelopePayload::WorkState(w) = &mut start.content else {
        panic!()
    };
    w.work_id = other;
    w.contest_id = Some(other_contest);
    w.status = WorkStatus::Running;
    w.error = None;
    deliver(&mut a, start);
    assert!(
        squad_tui::free_quota::held(&a).is_none(),
        "approval must have released every held row of its contest"
    );
    let mut again = marker;
    again.base.id = EventId::new();
    again.commit.seq = Cursor::new(7).unwrap();
    deliver(&mut a, again);
    approval.base.id = EventId::new();
    deliver(&mut a, approval);
    assert!(
        squad_tui::free_quota::held(&a).is_some(),
        "old approval cannot release a later marker"
    );
}

#[tokio::test]
async fn real_core_reopen_rearms_view_and_provider_start_follows_ledger_commit() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        db.execute("INSERT INTO catalog VALUES ('fixture/model:free',131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[\"reasoning\"]','2026-12-04T00:00:00Z')",[])?;
        Ok(())
    }).unwrap();
    let nick: Nick = "alpha".parse().unwrap();
    let router = squad_core::router::Router::new(
        store.clone(),
        vec![nick.clone()],
        std::collections::BTreeMap::from([(
            "alpha".into(),
            ExecutorBinding {
                model: Text::diagnostic("fixture/model:free"),
                effort: ReasoningEffort::Medium,
            },
        )]),
        1_000_000,
    )
    .unwrap();
    let bus = squad_core::bus::InProcessBus::start(router).unwrap();
    let context = parser::ParseContext {
        roster: vec![nick.clone()],
        ..Default::default()
    };
    let meta = parser::SubmissionMeta::default();
    let parsed = parse("@alpha saved free work", &meta, &context).unwrap();
    assert!(matches!(
        bus.send(Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap())
            .await,
        RequestResult::Accepted { .. }
    ));
    let work = store
        .call(|db| {
            let id: String = db.query_row(
                "SELECT work_id FROM work ORDER BY rowid DESC LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            Ok(id.parse::<WorkId>().unwrap())
        })
        .unwrap();
    // Cross the automatic limit after a valid claim, before provider start.
    // Core itself must requeue the unused ordinal and emit the held marker.
    let submit = bus.executor_submit(ExecutorKey::Member(nick.clone()));
    let RequestResult::Internal(InternalResult::Claimed(first)) = submit
        .submit(ExecutorRequest::Claim { work_id: work })
        .await
    else {
        panic!("initial claim")
    };
    store.call(move|db| {
        let now:DateTime=std::time::SystemTime::now().into();
        db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.quotaFirstPauseMs',?,'$.quotaAutomaticReplacements',3) WHERE work_id=?",(now.timestamp_millis(),work.to_string()))?;
        Ok(())
    }).unwrap();
    let parked = submit
        .submit(ExecutorRequest::StartAttempt {
            work_id: work,
            attempt: first.work.attempt,
            fence: first.fence,
            input_tokens: Some(32),
        })
        .await;
    assert!(
        matches!(parked,RequestResult::Rejected {ref error,..} if error.code==ErrorCode::STALE_WORK_ATTEMPT),
        "{parked:?}"
    );
    let history = store
        .call(|db| squad_store::events::page(db, None, 500))
        .unwrap();
    let marker=history.iter().find(|e|matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="FREE_QUOTA_AUTOMATIC_LIMIT")).unwrap().clone();
    let queued=history.iter().find(|e|matches!(&e.content,EnvelopePayload::WorkState(w) if w.work_id==work && w.status==WorkStatus::Queued)).unwrap();
    assert!(queued.commit.seq < marker.commit.seq);
    let queued = queued.clone();
    store
        .call(move |db| {
            let ordinal: i64 = db.query_row(
                "SELECT attempt FROM work WHERE work_id=?",
                [work.to_string()],
                |r| r.get(0),
            )?;
            let EnvelopePayload::WorkState(w) = &queued.content else {
                unreachable!()
            };
            assert_eq!(i64::from(w.attempt), ordinal);
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
    squad_core::router::recovery::recover_on_open_mode(
        &store,
        OpenMode::Interactive,
        std::time::SystemTime::now().into(),
    )
    .unwrap();
    let mut a = app(1);
    a.session.restore(squad_tui::session::RoomSnapshot {
        events: history,
        ..Default::default()
    });
    assert!(squad_tui::free_quota::held(&a).is_some());
    let submit = bus.executor_submit(ExecutorKey::Member(nick));
    let RequestResult::Internal(InternalResult::Claimed(grant)) = submit
        .submit(ExecutorRequest::Claim { work_id: work })
        .await
    else {
        panic!("reopened work can be claimed")
    };
    let after_claim = store
        .call(move |db| squad_store::events::page(db, Some(marker.commit.seq), 500))
        .unwrap();
    assert!(!after_claim.iter().any(|e|matches!(&e.content,EnvelopePayload::WorkState(w) if w.work_id==work && w.status==WorkStatus::Running)));
    for event in after_claim {
        deliver(&mut a, event);
    }
    assert!(
        squad_tui::free_quota::held(&a).is_none(),
        "interactive reopening emits durable rearm evidence"
    );
    assert!(squad_tui::free_quota::rearmed_waiting(&a));
    for (w, h) in [(80, 24), (120, 40)] {
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("Reopened; saved work waiting"), "{screen}");
        assert!(!screen.contains("Free work saved and held"), "{screen}");
        let mut reopened = app(0);
        reopened.session.restore(a.session.snapshot.clone());
        assert!(drawn(&mut reopened, w, h).contains("Reopened; saved work waiting"));
        reopened.interrupt();
        assert!(reopened.quit && reopened.pending.is_none());
    }
    let started = submit
        .submit(ExecutorRequest::StartAttempt {
            work_id: work,
            attempt: grant.work.attempt,
            fence: grant.fence,
            input_tokens: Some(32),
        })
        .await;
    assert!(
        matches!(started, RequestResult::Internal(InternalResult::Started(_))),
        "{started:?}"
    );
    let events = store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                1
            );
            squad_store::events::page(db, Some(marker.commit.seq), 500)
        })
        .unwrap();
    assert!(events.iter().any(|e|matches!(&e.content,EnvelopePayload::WorkState(w) if w.work_id==work && w.status==WorkStatus::Running && w.error.is_none())));
    for event in events {
        deliver(&mut a, event);
    }
    assert!(squad_tui::free_quota::held(&a).is_none());
    assert!(
        !squad_tui::free_quota::rearmed_waiting(&a),
        "Running retires waiting-to-start status"
    );
    let mut replay = app(1);
    replay.session.restore(a.session.snapshot.clone());
    assert!(squad_tui::free_quota::held(&replay).is_none());
}

#[test]
fn held_queued_after_marker_is_still_saved_and_waiting() {
    let (mut a, work) = held_app();
    let mut queued = a.session.snapshot.events[0].clone();
    queued.base.id = EventId::new();
    queued.commit.seq = Cursor::new(3).unwrap();
    let EnvelopePayload::WorkState(w) = &mut queued.content else {
        panic!()
    };
    w.work_id = work;
    w.status = WorkStatus::Queued;
    w.error = None;
    deliver(&mut a, queued);
    assert!(squad_tui::free_quota::held(&a).is_some());
    let mut replay = app(1);
    replay.session.restore(a.session.snapshot.clone());
    assert_eq!(
        squad_tui::free_quota::held(&a),
        squad_tui::free_quota::held(&replay)
    );
    a.interrupt();
    assert!(a.quit && a.pending.is_none());
}

fn drawn(a: &mut App, w: u16, h: u16) -> String {
    let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(w as usize)
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn marker_contest(a: &App) -> ContestId {
    a.session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_AUTOMATIC_LIMIT" => {
                n.contest_id
            }
            _ => None,
        })
        .unwrap()
}
#[test]
fn review_reset_guidance_uses_original_receipt_and_local_reset() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, work) = held_app();
        let received: DateTime = "2026-12-01T10:00:00Z".parse().unwrap();
        let reset: DateTime = "2026-12-01T18:00:00Z".parse().unwrap();
        let e = &mut a.session.snapshot.events[0];
        e.commit.accepted_at = received;
        let EnvelopePayload::WorkState(ws) = &mut e.content else {
            panic!()
        };
        ws.work_id = work;
        ws.error.as_mut().unwrap().provider_message=Some(serde_json::json!({"error":{"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Reset":reset.timestamp_millis().to_string()}}}}).to_string());
        let screen = drawn(&mut a, w, h);
        let local = squad_protocol::free_quota::line(reset)
            .split("Resets ")
            .nth(1)
            .unwrap()
            .split(". Wait")
            .next()
            .unwrap()
            .to_owned();
        assert!(screen.contains(&local), "{screen}");
        assert!(screen.contains("reset"), "{screen}");
        let (mut unknown, _) = held_app();
        if let EnvelopePayload::WorkState(ws) = &mut unknown.session.snapshot.events[0].content {
            ws.error.as_mut().unwrap().provider_message = None;
        }
        assert!(drawn(&mut unknown, w, h).contains("reset time is unknown"));
    }
}
#[test]
fn review_resolved_hold_and_clear_remove_the_drawn_quota_surface() {
    for (w, h) in [(80, 24), (120, 40)] {
        for status in [
            None,
            Some(WorkStatus::Running),
            Some(WorkStatus::Completed),
            Some(WorkStatus::Failed),
            Some(WorkStatus::Cancelled),
        ] {
            let (mut a, work) = held_app();
            let fresh = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
            a.session.snapshot.events[0].content = fresh.session.snapshot.events[0].content.clone();
            if let EnvelopePayload::WorkState(ws) = &mut a.session.snapshot.events[0].content {
                ws.work_id = work;
            }
            let mut resolved = a.session.snapshot.events[0].clone();
            resolved.base.id = EventId::new();
            resolved.commit.seq = Cursor::new(3).unwrap();
            if let Some(status) = status {
                let EnvelopePayload::WorkState(ws) = &mut resolved.content else {
                    panic!()
                };
                ws.status = status;
                ws.error = None;
            } else {
                resolved.content = serde_json::from_value(
                    serde_json::json!({"kind":"room.cleared","payload":{"epoch":2}}),
                )
                .unwrap();
            }
            deliver(&mut a, resolved);
            for replay in [false, true] {
                if replay {
                    let snapshot = a.session.snapshot.clone();
                    a = app(0);
                    a.session.restore(snapshot);
                }
                let screen = drawn(&mut a, w, h);
                assert!(
                    !screen.contains("Account free quota exhausted")
                        && !screen.contains("Free work saved and held"),
                    "{screen}"
                );
            }
        }
    }
}

#[test]
fn review_quotes_must_follow_and_belong_to_selected_hold() {
    for (w, h) in [(80, 24), (120, 40)] {
        for unrelated in [false, true] {
            let (mut a, _) = held_app();
            let mut quote = a.session.snapshot.events.last().unwrap().clone();
            quote.base.id = EventId::new();
            quote.commit.seq = Cursor::new(if unrelated { 3 } else { 1 }).unwrap();
            let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
                panic!()
            };
            n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{}", EventId::new()));
            n.text = Text::diagnostic("STALE PAID $999");
            if unrelated {
                n.contest_id = Some(ContestId::new());
            }
            a.session.snapshot.events.push(quote);
            let screen = drawn(&mut a, w, h);
            assert!(!screen.contains("STALE PAID"), "{screen}");
            key(&mut a, KeyCode::Char('c'));
            assert!(a.pending.is_none());
        }
    }
}
#[test]
fn review_multiple_jobs_have_named_rows_and_selected_discard() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut second = a.session.snapshot.events.last().unwrap().clone();
        let second_id = ContestId::new();
        second.base.id = EventId::new();
        second.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut second.content else {
            panic!()
        };
        n.work_id = Some(WorkId::new());
        n.contest_id = Some(second_id);
        deliver(&mut a, second);
        let mut evidence = a.session.snapshot.events[0].clone();
        evidence.base.id = EventId::new();
        evidence.commit.seq = Cursor::new(1).unwrap();
        let second_work = match &a.session.snapshot.events.last().unwrap().content {
            EnvelopePayload::SystemNotice(n) => n.work_id.unwrap(),
            _ => panic!(),
        };
        if let EnvelopePayload::WorkState(ws) = &mut evidence.content {
            ws.work_id = second_work;
            ws.context_id = ContextId("member:beta".into());
        }
        a.session.snapshot.events.push(evidence);
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("member:alpha") && screen.contains("member:beta"),
            "{screen}"
        );
        assert!(screen.contains("2 held jobs"), "{screen}");
        assert!(screen.contains("1.") && screen.contains("2."), "{screen}");
        key(&mut a, KeyCode::Down);
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("> 2."), "{screen}");
        key(&mut a, KeyCode::Char('d'));
        key(&mut a, KeyCode::Char('d'));
        assert!(
            matches!(a.pending,Some(Request::ContestStop{contest_id,..}) if contest_id==second_id)
        );
    }
}
#[test]
fn review_legacy_marker_is_a_plain_notice_with_a_way_out() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (a, _) = held_app();
        let mut marker = a.session.snapshot.events.last().unwrap().clone();
        marker.base.id = EventId::new();
        marker.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
            panic!()
        };
        n.work_id = None;
        n.text = Text::diagnostic("Older held work notice: reopen to continue");
        let mut fresh = app(1);
        deliver(&mut fresh, marker);
        let screen = drawn(&mut fresh, w, h);
        assert!(screen.contains("Older held work notice"), "{screen}");
        assert!(!screen.contains("Free work saved and held"), "{screen}");
        assert!(screen.contains("Ctrl+C"), "{screen}");
    }
}
#[test]
fn review_chain_names_saved_plan_and_waiting_stage() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let id = marker_contest(&a);
        let mut result:squad_tui::now_what::ResultPlan=serde_json::from_value(serde_json::json!({"id":id,"kind":"debate","question":"Improve checkout","rematch_prompt":"","rematch_command":null,"plan":null,"action":null,"champion":null,"members":[],"saved":null,"root":null,"findings":null,"status":"Running","error":null,"can_save":false})).unwrap();
        result.chain = Some(squad_tui::plan_chain::PlanChain {
            references: None,
            id: EventId::new(),
            question: "Improve checkout".into(),
            files: vec![],
            plan: "Saved plan".into(),
            plan_label: "Checkout chain".into(),
            findings: vec![],
        });
        let directory = tempfile::tempdir().unwrap();
        a.configure_plan_chains(directory.path());
        a.now_what.lineage = Some((result, squad_tui::now_what::Action::Patch));
        a.persist_plan_chains().unwrap();
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("Checkout chain")
                && screen.contains("patch")
                && screen.contains("saved"),
            "{screen}"
        );
        let mut reopened = app(0);
        reopened.session.restore(a.session.snapshot.clone());
        reopened.configure_plan_chains(directory.path());
        let screen = drawn(&mut reopened, w, h);
        assert!(
            screen.contains("Checkout chain")
                && screen.contains("patch")
                && screen.contains("saved"),
            "{screen}"
        );
    }
}

#[test]
fn review_paid_quote_for_selected_job_is_visible_and_enter_remains_safe() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        key(&mut a, KeyCode::Char('p'));
        assert!(matches!(
            a.pending.take(),
            Some(Request::FreeQuotaPaidFor { quote_id: None, .. })
        ));
        let mut quote = a.session.snapshot.events.last().unwrap().clone();
        quote.base.id = EventId::new();
        quote.commit.seq = Cursor::new(3).unwrap();
        let quote_id = EventId::new();
        let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
            panic!()
        };
        n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{quote_id}"));
        n.text =
            Text::diagnostic("PAID quote: up to $100.000000; review this exact price before c.");
        deliver(&mut a, quote);
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("$100.000000"), "{screen}");
        assert_eq!(screen.matches("(recommended)").count(), 1);
        key(&mut a, KeyCode::Enter);
        assert!(!a.quit && a.pending.is_none());
        let mut reopened = app(0);
        reopened.session.restore(a.session.snapshot.clone());
        let _ = drawn(&mut reopened, w, h);
        key(&mut reopened, KeyCode::Char('c'));
        assert!(
            matches!(reopened.pending,Some(Request::FreeQuotaPaidFor{quote_id:Some(id),..}) if id==quote_id)
        );
    }
}
#[test]
fn review_multiple_calls_in_one_contest_are_one_selected_job() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut sibling = a.session.snapshot.events.last().unwrap().clone();
        sibling.base.id = EventId::new();
        sibling.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut sibling.content else {
            panic!()
        };
        n.work_id = Some(WorkId::new());
        deliver(&mut a, sibling);
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("1 held job") && !screen.contains("2 held jobs"),
            "{screen}"
        );
        key(&mut a, KeyCode::Char('d'));
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("and its held calls"), "{screen}");
    }
}

#[test]
fn review_many_saved_jobs_keep_selection_and_choices_visible() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let template = a.session.snapshot.events.last().unwrap().clone();
        for seq in 3..=21 {
            let mut e = template.clone();
            e.base.id = EventId::new();
            e.commit.seq = Cursor::new(seq).unwrap();
            let EnvelopePayload::SystemNotice(n) = &mut e.content else {
                panic!()
            };
            n.work_id = Some(WorkId::new());
            n.contest_id = Some(ContestId::new());
            deliver(&mut a, e);
        }
        for _ in 0..19 {
            key(&mut a, KeyCode::Down);
        }
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("20 held jobs") && screen.contains("> 20."),
            "{screen}"
        );
        assert!(
            screen.contains("[d]") && screen.contains("[p]") && screen.contains("(recommended)"),
            "{screen}"
        );
        let selected = marker_contest(&a);
        key(&mut a, KeyCode::Char('p'));
        assert!(
            matches!(a.pending,Some(Request::FreeQuotaPaidFor{contest_id:Some(id),quote_id:None,..}) if id==selected)
        );
    }
}

#[test]
fn review_implausible_held_reset_stays_unknown_after_replay() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let EnvelopePayload::WorkState(ws) = &mut a.session.snapshot.events[0].content else {
            panic!()
        };
        let error = ws.error.as_mut().unwrap();
        let mut raw: serde_json::Value =
            serde_json::from_str(error.provider_message.as_ref().unwrap()).unwrap();
        raw["error"]["metadata"]["headers"]["X-RateLimit-Reset"] =
            serde_json::json!("1796680800000");
        error.provider_message = Some(raw.to_string());
        for replay in [false, true] {
            if replay {
                let snapshot = a.session.snapshot.clone();
                a = app(0);
                a.session.restore(snapshot);
            }
            let screen = drawn(&mut a, w, h);
            assert!(
                screen.contains("reset time is unknown")
                    && !screen.contains("Free allowance expected back"),
                "{screen}"
            );
        }
    }
}

#[test]
fn review_replacement_uses_the_predecessors_account_reset() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        if let EnvelopePayload::WorkState(ws) = &mut a.session.snapshot.events[0].content {
            ws.work_id = WorkId::new();
            ws.contest_id = None;
        }
        let reset: DateTime = "2026-12-01T18:00:00Z".parse().unwrap();
        let local = squad_protocol::free_quota::line(reset)
            .split("Resets ")
            .nth(1)
            .unwrap()
            .split(". Wait")
            .next()
            .unwrap()
            .to_owned();
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains(&local), "{screen}");
    }
}

#[test]
fn review_job_without_a_scoped_cancel_never_stops_the_whole_room() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let EnvelopePayload::SystemNotice(n) =
            &mut a.session.snapshot.events.last_mut().unwrap().content
        else {
            panic!()
        };
        n.contest_id = None;
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("[d] Cancel selected job") && screen.contains("[Esc] Back"),
            "{screen}"
        );
        key(&mut a, KeyCode::Char('d'));
        key(&mut a, KeyCode::Char('d'));
        assert!(matches!(a.pending, Some(Request::CancelHeldWork { .. })));
    }
}

fn ordinary_pause(active: bool, quoted: bool) -> (App, String) {
    let reset = squad_protocol::free_quota::now() + Duration::from_secs(3600);
    let mut a = app(reset.timestamp_millis());
    if active {
        let mut running = a.session.snapshot.events[0].clone();
        running.base.id = EventId::new();
        running.commit.seq = Cursor::new(2).unwrap();
        let EnvelopePayload::WorkState(ws) = &mut running.content else {
            panic!()
        };
        ws.work_id = WorkId::new();
        ws.status = WorkStatus::Running;
        ws.error = None;
        deliver(&mut a, running);
        assert!(a.session.execution_in_flight());
    }
    if quoted {
        let mut quote = a.session.snapshot.events[0].clone();
        quote.base.id = EventId::new();
        quote.commit.seq = Cursor::new(3).unwrap();
        quote.content = EnvelopePayload::SystemNotice(SystemNotice {
            code: Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{}", EventId::new())),
            text: Text::diagnostic(
                "PAID continuation quote: up to $0.123456 for this saved contest's full call bound. Paid models: provider/long-model-name, provider/another-model. Press c to approve this exact quote within your limits; Stay keeps saved work without payment.",
            ),
            work_id: None,
            contest_id: None,
            case_id: None,
            debate_id: None,
        });
        deliver(&mut a, quote);
    }
    let local = squad_protocol::free_quota::line(reset)
        .split("Resets ")
        .nth(1)
        .unwrap()
        .split(". Wait")
        .next()
        .unwrap()
        .to_owned();
    (a, local)
}
#[test]
fn audit_four_quota_choices_name_waiting_as_recommended() {
    for (w, h) in [(80, 24), (120, 40)] {
        for active in [false, true] {
            for quoted in [false, true] {
                let (mut a, reset) = ordinary_pause(active, quoted);
                let screen = drawn(&mut a, w, h);
                assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
                assert!(
                    screen.contains("Stay; wait for the free reset (recommended)"),
                    "{screen}"
                );
                assert!(
                    screen.contains("[q]")
                        && screen.contains("Esc Stay")
                        && screen.contains("F1 help"),
                    "{screen}"
                );
                if quoted {
                    assert!(
                        screen.contains("$0.123456") && screen.contains("payment."),
                        "{screen}"
                    );
                }
                if quoted && (w, h) == (80, 24) {
                    assert!(screen.contains(&reset), "{screen}");
                    let screen = screen.replace(&reset, "2026-12-04 12:00:00 -06:00 (-06:00)");
                    insta::assert_snapshot!(
                        if active {
                            "quota_pause_active_paid_quote_full_80x24"
                        } else {
                            "quota_pause_paid_quote_full_80x24"
                        },
                        screen
                    );
                }
            }
        }
    }
}
#[test]
fn audit_unknown_accounting_drawer_full_80x24() {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.session.snapshot.daily_spend.day = "2026-12-04".into();
    a.session.snapshot.daily_spend.unknown_calls = 1;
    a.session.snapshot.daily_spend.reserved_usd = 1.5;
    a.session.snapshot.daily_spend.spent_usd = 3.42;
    a.session.snapshot.daily_spend.limit_usd = 20.;
    let before = drawn(&mut a, 80, 24);
    assert!(
        before.contains("$1.50") && before.contains("unknown"),
        "{before}"
    );
    key(&mut a, KeyCode::F(7));
    let screen = drawn(&mut a, 80, 24);
    assert!(screen.to_lowercase().contains("accounting"), "{screen}");
    assert!(screen.contains("Esc"), "{screen}");
    insta::assert_snapshot!("unknown_accounting_drawer_full_80x24", screen);
}
#[test]
fn review_legacy_marker_keeps_active_work_safe_on_ctrl_c() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut marker = a.session.snapshot.events.last().unwrap().clone();
        marker.base.id = EventId::new();
        let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
            panic!()
        };
        n.work_id = None;
        n.text = Text::diagnostic("Older held work notice: reopen to continue");
        a.session.snapshot.events.clear();
        deliver(&mut a, marker);
        for replay in [false, true] {
            if replay {
                let snapshot = a.session.snapshot.clone();
                a = app(0);
                a.session.restore(snapshot);
            }
            let screen = drawn(&mut a, w, h);
            assert!(screen.contains("Older held work notice"), "{screen}");
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                Duration::ZERO,
            );
            assert!(
                a.quit && a.pending.is_none(),
                "An older marker must keep saved work on quit"
            );
        }
    }
}

fn normalize_held_local_times(screen: String) -> String {
    let reset: DateTime = "2026-12-01T18:00:00Z".parse().unwrap();
    let since: DateTime = "2026-12-01T12:00:00Z".parse().unwrap();
    let reset = reset
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
        .to_string();
    let since = since
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M %Z")
        .to_string();
    assert!(
        screen.contains(&reset) && screen.contains(&since),
        "{screen}"
    );
    // Keep reviewed frame widths stable across developer/CI time zones. The
    // raw frame above must contain each actual local timestamp before masking.
    screen
        .replace(&reset, "2026-12-01 12:00:00 -06:00 (-06:00)")
        .replace(&since, "2026-12-01 06:00 -06:00")
}
#[test]
fn review_legacy_context_protection_retires_after_progress_or_clear() {
    for (w, h) in [(80, 24), (120, 40)] {
        for clear in [false, true] {
            let (mut a, work) = held_app();
            let contest = marker_contest(&a);
            let EnvelopePayload::SystemNotice(n) =
                &mut a.session.snapshot.events.last_mut().unwrap().content
            else {
                panic!()
            };
            n.work_id = None;
            assert!(squad_tui::free_quota::legacy_held(&a));
            let mut done = a.session.snapshot.events[0].clone();
            done.base.id = EventId::new();
            done.commit.seq = Cursor::new(3).unwrap();
            if clear {
                done.content = serde_json::from_value(
                    serde_json::json!({"kind":"room.cleared","payload":{"epoch":2}}),
                )
                .unwrap();
            } else {
                let EnvelopePayload::WorkState(ws) = &mut done.content else {
                    panic!()
                };
                ws.work_id = work;
                ws.contest_id = Some(contest);
                ws.status = WorkStatus::Completed;
                ws.error = None;
            }
            deliver(&mut a, done);
            assert!(!squad_tui::free_quota::legacy_held(&a));
            let screen = drawn(&mut a, w, h);
            assert!(
                !screen.lines().next().unwrap().contains("Older saved work"),
                "{screen}"
            );
        }
    }
}

#[test]
fn review_selection_stays_with_the_contest_when_a_sibling_is_held() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut sibling = a.session.snapshot.events.last().unwrap().clone();
        sibling.base.id = EventId::new();
        sibling.commit.seq = Cursor::new(3).unwrap();
        let contest = ContestId::new();
        let EnvelopePayload::SystemNotice(n) = &mut sibling.content else {
            panic!()
        };
        n.work_id = Some(WorkId::new());
        n.contest_id = Some(contest);
        deliver(&mut a, sibling.clone());
        key(&mut a, KeyCode::Down);
        sibling.base.id = EventId::new();
        sibling.commit.seq = Cursor::new(4).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut sibling.content else {
            panic!()
        };
        n.work_id = Some(WorkId::new());
        deliver(&mut a, sibling);
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("> 2."), "{screen}");
        key(&mut a, KeyCode::Char('d'));
        key(&mut a, KeyCode::Char('d'));
        assert!(
            matches!(a.pending,Some(Request::ContestStop{contest_id,..}) if contest_id==contest)
        );
    }
}

#[test]
fn held_non_contest_rows_offer_wait_and_cancel_without_paid_controls() {
    for (w, h) in [(80, 24), (120, 40)] {
        for kind in ["reply", "case", "debate"] {
            let (mut a, _) = held_app();
            let mut marker = a.session.snapshot.events.last().unwrap().clone();
            marker.base.id = EventId::new();
            marker.commit.seq = Cursor::new(3).unwrap();
            let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
                panic!()
            };
            n.contest_id = None;
            n.case_id = (kind == "case").then(CaseId::new);
            n.debate_id = (kind == "debate").then(ContestId::new);
            // Replace the old contest marker so this fixture is exactly one held job.
            a.session.snapshot.events.pop();
            a.session.snapshot.events[0].commit.seq = Cursor::new(2).unwrap();
            let trigger = match &a.session.snapshot.events[0].content {
                EnvelopePayload::WorkState(ws) => ws.trigger_event_id,
                _ => panic!(),
            };
            let (case_id, debate_id) = match &marker.content {
                EnvelopePayload::SystemNotice(n) => (n.case_id, n.debate_id),
                _ => panic!(),
            };
            let label = format!("Saved {kind} job");
            let mut message = marker.clone();
            message.base.id = trigger;
            message.commit.seq = Cursor::new(1).unwrap();
            message.content = EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    tournament_entry_tokens: None,
                    message_id: MessageId::new(),
                    text: Text::diagnostic(&label),
                    quote: None,
                    reply_to: None,
                },
                body: label.clone(),
                resolved_quotes: vec![],
                contest_id: None,
                case_id,
                debate_id,
            });
            deliver(&mut a, message);
            deliver(&mut a, marker.clone());
            let mut quote = marker;
            quote.base.id = EventId::new();
            quote.commit.seq = Cursor::new(4).unwrap();
            let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
                panic!()
            };
            n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{}", EventId::new()));
            n.text = Text::diagnostic("STALE PAID QUOTE $99.123456");
            deliver(&mut a, quote);
            let screen = drawn(&mut a, w, h);
            assert!(
                screen.contains(&label) && screen.to_lowercase().contains(kind),
                "{screen}"
            );
            assert!(
                screen.contains("Paying to continue is not available for this kind of job."),
                "{screen}"
            );
            assert!(
                screen.contains(if kind == "debate" {
                    "[d] Cancel debate"
                } else {
                    "[d] Cancel selected job"
                }) && screen.contains("(recommended)"),
                "{screen}"
            );
            assert!(
                !screen.contains("[p]")
                    && !screen.contains("[c]")
                    && !screen.contains("$99.123456"),
                "{screen}"
            );
            for key_code in [KeyCode::Char('p'), KeyCode::Char('c')] {
                key(&mut a, key_code);
                assert!(a.pending.is_none());
            }
            let snapshot = a.session.snapshot.clone();
            let mut reopened = app(0);
            reopened.session.restore(snapshot);
            let screen = drawn(&mut reopened, w, h);
            assert!(
                !screen.contains("[p]")
                    && !screen.contains("[c]")
                    && screen.contains("Paying to continue is not available"),
                "{screen}"
            );
        }
    }
}
#[test]
fn held_contest_rows_offer_their_own_paid_review_beside_wait_and_cancel() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("[p] Pay to continue") && screen.contains("[d] Cancel selected job"),
            "{screen}"
        );
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
        assert!(
            !screen.contains("not available for this kind of job"),
            "{screen}"
        );
    }
}

fn hold_fact(a: &mut App, kind: &str, state: &str) -> CommittedEnvelope {
    let work=match &a.session.snapshot.events.iter().find(|e|matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="FREE_QUOTA_AUTOMATIC_LIMIT")).unwrap().content {EnvelopePayload::SystemNotice(n)=>n.work_id.unwrap(),_=>panic!()};
    let EnvelopePayload::WorkState(ws) = &a.session.snapshot.events[0].content else {
        panic!()
    };
    let mut error = ws.error.clone().unwrap();
    error.work_id = Some(work);
    let received: DateTime = "2026-12-01T10:00:00Z".parse().unwrap();
    let expected: DateTime = "2026-12-01T20:00:00Z".parse().unwrap();
    let check: DateTime = "2026-12-01T14:00:00Z".parse().unwrap();
    let mut details = serde_json::json!({"workId":work,"markerEpoch":1,"markerSeq":Cursor::new(2).unwrap(),"resetReceivedAt":received,"resetKind":kind,"state":state});
    if kind == "provider" {
        details["expectedResetAt"] = serde_json::json!(expected);
    }
    if kind == "fallback" {
        details["checkAfter"] = serde_json::json!(check);
    }
    error.recovery = Some(RecoveryDecision {
        options: vec![],
        details: serde_json::json!({"freeQuotaHold":details}),
    });
    let mut event = a.session.snapshot.events.last().unwrap().clone();
    event.base.id = EventId::new();
    event.commit.seq = Cursor::new(3).unwrap();
    event.content = EnvelopePayload::Error(error);
    event
}
fn local_time(value: &str) -> String {
    value
        .parse::<DateTime>()
        .unwrap()
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
        .to_string()
}
#[test]
fn held_typed_reset_facts_distinguish_provider_check_and_unknown() {
    for (w, h) in [(80, 24), (120, 40)] {
        for kind in ["provider", "fallback", "unknown"] {
            let (mut a, _) = held_app();
            let fact = hold_fact(&mut a, kind, "held");
            deliver(&mut a, fact);
            for replay in [false, true] {
                if replay {
                    let snapshot = a.session.snapshot.clone();
                    a = app(0);
                    a.session.restore(snapshot);
                }
                let screen = drawn(&mut a, w, h);
                match kind {
                    "provider" => {
                        assert!(
                            screen.contains("expected back at")
                                && screen.contains(&local_time("2026-12-01T20:00:00Z")),
                            "{screen}"
                        );
                    }
                    "fallback" => {
                        assert!(
                            screen.contains("Squad will check again at")
                                && screen.contains(&local_time("2026-12-01T14:00:00Z")),
                            "{screen}"
                        );
                        assert!(!screen.contains("expected back"), "{screen}");
                    }
                    _ => assert!(
                        screen.contains("reset time is unknown")
                            && !screen.contains("expected back"),
                        "{screen}"
                    ),
                }
            }
        }
    }
}
#[test]
fn rearm_notice_retires_the_surface_but_keeps_queued_work_safe() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, work) = held_app();
        let fact = hold_fact(&mut a, "provider", "held");
        deliver(&mut a, fact);
        let mut release=a.session.snapshot.events.iter().find(|e|matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="FREE_QUOTA_AUTOMATIC_LIMIT")).unwrap().clone();
        release.base.id = EventId::new();
        release.commit.seq = Cursor::new(4).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut release.content else {
            panic!()
        };
        n.code = Text::diagnostic("FREE_QUOTA_REARMED");
        n.text = Text::diagnostic("The allowance reset; saved work is queued to resume.");
        deliver(&mut a, release.clone());
        assert!(squad_tui::free_quota::held(&a).is_none());
        let screen = drawn(&mut a, w, h);
        assert!(!screen.contains("Free work saved and held"), "{screen}");
        assert!(
            a.session.error_payload.is_none(),
            "a resolved typed hold error must retire"
        );
        let snapshot = a.session.snapshot.clone();
        let mut reopened = app(0);
        reopened.session.restore(snapshot);
        assert!(squad_tui::free_quota::held(&reopened).is_none());
        reopened.interrupt();
        assert!(
            reopened.quit && reopened.pending.is_none(),
            "rearmed queued work is saved, not provider work to stop"
        );
        // An old release cannot retire the next hold of this same work.
        let mut marker = release.clone();
        marker.base.id = EventId::new();
        marker.commit.seq = Cursor::new(5).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
            panic!()
        };
        n.code = Text::diagnostic("FREE_QUOTA_AUTOMATIC_LIMIT");
        n.work_id = Some(work);
        deliver(&mut a, marker);
        release.base.id = EventId::new();
        deliver(&mut a, release);
        assert!(squad_tui::free_quota::held(&a).is_some());
        assert!(drawn(&mut a, w, h).contains("Free work saved and held"));
    }
}

#[test]
fn selected_held_contest_quote_and_refusal_stay_bound_to_that_job() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut marker = a.session.snapshot.events.last().unwrap().clone();
        marker.base.id = EventId::new();
        marker.commit.seq = Cursor::new(3).unwrap();
        let contest = ContestId::new();
        let work = WorkId::new();
        let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
            panic!()
        };
        n.contest_id = Some(contest);
        n.work_id = Some(work);
        deliver(&mut a, marker);
        key(&mut a, KeyCode::Down);
        key(&mut a, KeyCode::Char('p'));
        let Some(Request::FreeQuotaPaidFor {
            request_id,
            quote_id: None,
            contest_id: Some(selected),
            work_id: Some(selected_work),
        }) = a.pending.take()
        else {
            panic!("preview must target selected held contest and work")
        };
        assert_eq!((selected, selected_work), (contest, work));
        let EnvelopePayload::WorkState(ws) = &a.session.snapshot.events[0].content else {
            panic!()
        };
        let mut error = ws.error.clone().unwrap();
        error.code = ErrorCode::INVALID_COMMAND;
        error.text = Text::diagnostic(
            "This saved job lacks frozen model bindings for a remaining paid stage, so its full price cannot be quoted safely. Keep waiting for the free reset (recommended), or cancel this selected job; no paid work was approved.",
        );
        a.acknowledge(RequestResult::Rejected { request_id, error });
        let screen = drawn(&mut a, w, h);
        assert!(screen.contains("lacks frozen model bindings"), "{screen}");
        assert!(
            !screen.contains("[p]") && !screen.contains("[c]"),
            "{screen}"
        );
        assert!(
            screen.contains("[d] Cancel") && screen.contains("(recommended)"),
            "{screen}"
        );
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
        key(&mut a, KeyCode::Char('p'));
        key(&mut a, KeyCode::Char('c'));
        assert!(a.pending.is_none());
    }
}
#[test]
fn selected_non_contest_cancel_echoes_the_exact_marker_cursor() {
    for (w, h) in [(80, 24), (120, 40)] {
        for debate in [false, true] {
            let (mut a, work) = held_app();
            let marker = a.session.snapshot.events.last_mut().unwrap();
            marker.commit.seq = Cursor::new(9_007_199_254_740_993).unwrap();
            let EnvelopePayload::SystemNotice(n) = &mut marker.content else {
                panic!()
            };
            n.contest_id = None;
            n.debate_id = debate.then(ContestId::new);
            let screen = drawn(&mut a, w, h);
            if debate {
                assert!(
                    screen.contains("[d] Cancel debate")
                        && screen.contains("pending turns and judges"),
                    "{screen}"
                );
            }
            key(&mut a, KeyCode::Char('d'));
            assert!(a.pending.is_none());
            key(&mut a, KeyCode::Char('d'));
            let request = a.pending.take().expect("scoped cancel is available");
            assert!(matches!(&request,Request::CancelHeldWork{work_id,..} if *work_id==work));
            assert_eq!(
                serde_json::to_value(&request).unwrap()["CancelHeldWork"]["markerSeq"],
                serde_json::json!("9007199254740993")
            );
        }
    }
}

#[test]
fn latest_rearmed_facts_retire_fallback_and_unknown_holds_on_replay() {
    for (w, h) in [(80, 24), (120, 40)] {
        for kind in ["fallback", "unknown"] {
            let (mut a, _) = held_app();
            let held = hold_fact(&mut a, kind, "held");
            deliver(&mut a, held);
            let mut rearmed = hold_fact(&mut a, kind, "rearmed");
            rearmed.commit.seq = Cursor::new(4).unwrap();
            deliver(&mut a, rearmed);
            for replay in [false, true] {
                if replay {
                    let snapshot = a.session.snapshot.clone();
                    a = app(0);
                    a.session.restore(snapshot);
                }
                assert!(squad_tui::free_quota::held(&a).is_none());
                let screen = drawn(&mut a, w, h);
                assert!(!screen.contains("Free work saved and held"), "{screen}");
            }
        }
    }
}

#[test]
fn typed_hold_facts_from_another_marker_epoch_or_sender_are_ignored() {
    for (w, h) in [(80, 24), (120, 40)] {
        for invalid in ["epoch", "marker", "sender"] {
            let (mut a, _) = held_app();
            let mut fact = hold_fact(&mut a, "fallback", "held");
            match invalid {
                "sender" => {
                    fact.base.sender = serde_json::from_value(serde_json::json!("me")).unwrap()
                }
                _ => {
                    let EnvelopePayload::Error(error) = &mut fact.content else {
                        panic!()
                    };
                    let details = &mut error.recovery.as_mut().unwrap().details["freeQuotaHold"];
                    if invalid == "epoch" {
                        details["markerEpoch"] = serde_json::json!(99);
                    } else {
                        details["markerSeq"] = serde_json::json!("1");
                    }
                }
            }
            deliver(&mut a, fact);
            let screen = drawn(&mut a, w, h);
            assert!(!screen.contains("Squad will check again at"), "{screen}");
            assert!(screen.contains("expected back at"), "{screen}");
        }
    }
}

#[test]
fn stay_is_default_and_remains_recommended_while_browsing_quota_choices() {
    for (w, h) in [(80, 24), (120, 40)] {
        for active in [false, true] {
            for quoted in [false, true] {
                let (mut a, _) = ordinary_pause(active, quoted);
                let before = a.session.snapshot.events.clone();
                let screen = drawn(&mut a, w, h);
                assert!(
                    screen.contains("Stay") && screen.contains("(recommended)"),
                    "{screen}"
                );
                key(&mut a, KeyCode::Enter);
                assert!(!a.quit && a.pending.is_none());
                assert_eq!(a.session.snapshot.events, before);
                for _ in 0..4 {
                    key(&mut a, KeyCode::Down);
                    let screen = drawn(&mut a, w, h);
                    assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
                    assert!(
                        screen
                            .lines()
                            .any(|line| line.contains("Stay") && line.contains("(recommended)")),
                        "{screen}"
                    );
                }
                key(&mut a, KeyCode::Esc);
                assert!(!a.quit && a.pending.is_none());
                assert_eq!(a.session.snapshot.events, before);
            }
        }
    }
}

#[test]
fn held_stay_enter_preserves_room_and_quote_and_paid_needs_printed_plain_key() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, _) = held_app();
        let mut quote = a.session.snapshot.events.last().unwrap().clone();
        quote.base.id = EventId::new();
        quote.commit.seq = Cursor::new(3).unwrap();
        let id = EventId::new();
        let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
            panic!()
        };
        n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{id}"));
        n.text =
            Text::diagnostic("This contest: up to $0.001000. Press c to approve this contest.");
        deliver(&mut a, quote);
        let screen = drawn(&mut a, w, h);
        assert!(
            screen.contains("Enter: Stay") && screen.contains("recommended"),
            "{screen}"
        );
        key(&mut a, KeyCode::Enter);
        assert!(!a.quit && a.pending.is_none());
        for modifiers in [
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::SHIFT,
        ] {
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, modifiers)),
                Duration::ZERO,
            );
            assert!(a.pending.is_none() && !a.quit);
        }
        a.handle(
            Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                modifiers: KeyModifiers::NONE,
                kind: crossterm::event::KeyEventKind::Repeat,
                state: crossterm::event::KeyEventState::NONE,
            }),
            Duration::ZERO,
        );
        assert!(a.pending.is_none());
        key(&mut a, KeyCode::Char('c'));
        assert!(
            matches!(a.pending,Some(Request::FreeQuotaPaidFor{quote_id:Some(quote),..}) if quote==id)
        );
    }
}
#[test]
fn release_reason_is_optional_and_unknown_values_still_draw() {
    for (w, h) in [(80, 24), (120, 40)] {
        for (reason, expected) in [
            (Some("providerReset"), "Free allowance reset reached"),
            (Some("manualReopen"), "Reopened; saved work waiting"),
            (Some("paidApproval"), "Paid approval for this contest"),
            (Some("futureReason"), "Saved work released; waiting"),
            (None, "Saved work released; waiting"),
        ] {
            let (mut a, _) = held_app();
            let mut fact = hold_fact(&mut a, "unknown", "rearmed");
            if let Some(reason) = reason {
                let EnvelopePayload::Error(error) = &mut fact.content else {
                    panic!()
                };
                error.recovery.as_mut().unwrap().details["freeQuotaHold"]["releaseReason"] =
                    serde_json::json!(reason);
            }
            deliver(&mut a, fact);
            let screen = drawn(&mut a, w, h);
            assert!(screen.contains(expected), "{screen}");
            assert!(!screen.contains("Free work saved and held"), "{screen}");
        }
    }
}
#[test]
fn paid_quote_is_hidden_once_its_own_work_is_released_even_if_a_sibling_is_held() {
    for (w, h) in [(80, 24), (120, 40)] {
        let (mut a, work) = held_app();
        let marker = a.session.snapshot.events.last().unwrap().clone();
        let mut sibling = marker.clone();
        sibling.base.id = EventId::new();
        sibling.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut sibling.content else {
            panic!()
        };
        n.work_id = Some(WorkId::new());
        deliver(&mut a, sibling);
        let mut quote = marker.clone();
        quote.base.id = EventId::new();
        quote.commit.seq = Cursor::new(4).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut quote.content else {
            panic!()
        };
        n.code = Text::diagnostic(format!("FREE_QUOTA_PAID_QUOTE:{}", EventId::new()));
        n.text = Text::diagnostic("RELEASED_WORK_QUOTE $0.005000");
        deliver(&mut a, quote);
        let mut release = marker;
        release.base.id = EventId::new();
        release.commit.seq = Cursor::new(5).unwrap();
        let EnvelopePayload::SystemNotice(n) = &mut release.content else {
            panic!()
        };
        n.code = Text::diagnostic("FREE_QUOTA_REARMED");
        n.work_id = Some(work);
        deliver(&mut a, release);
        let screen = drawn(&mut a, w, h);
        assert!(!screen.contains("RELEASED_WORK_QUOTE"), "{screen}");
        key(&mut a, KeyCode::Char('c'));
        assert!(a.pending.is_none());
    }
}
