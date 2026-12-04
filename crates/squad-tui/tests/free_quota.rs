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

fn deliver(app: &mut App, event: CommittedEnvelope) {
    app.session.reduce(
        FeedItem::Committed(event),
        squad_tui::fx::FeedOrigin::Live,
        Duration::ZERO,
        &mut squad_tui::fx::FxQueue::new(),
    );
}
fn held_app() -> (App, WorkId) {
    let mut a = app(1); // The provider reset is long past.
    let mut event = a.session.snapshot.events[0].clone();
    let work = WorkId::new();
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
    assert!(
        text.contains("Reopened and waiting to start") && text.contains("[p] Review a PAID quote")
    );
    key(&mut reopened, KeyCode::Enter);
    assert!(reopened.quit);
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
        Some(Request::FreeQuotaPaid { quote_id: None, .. })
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
        assert!(screen.contains("2026-12-01") && screen.contains("PAID quote"));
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
    assert!(a.quit);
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
    assert!(a.quit);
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
async fn real_core_resumed_start_releases_view_only_after_ledger_commit() {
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
    assert!(squad_tui::free_quota::held(&a).is_some());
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
