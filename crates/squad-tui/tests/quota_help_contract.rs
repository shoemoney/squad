#[path = "support/human_price.rs"]
mod human_price;
#[path = "support/quota_fixture.rs"]
mod quota_fixture;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use quota_fixture::{app, quote};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, help::HelpContext, widgets::input::EditorAction};
use std::time::Duration;

fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}

fn frame(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}
#[test]
fn escape_keeps_quota_session_draft_and_exact_quote() {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let id = quote(&mut a);
    let _ = a.input.apply(EditorAction::Insert("saved draft".into()));
    let events = serde_json::to_value(&a.session.snapshot.events).unwrap();
    key(&mut a, KeyCode::Esc);
    assert!(!a.quit && !a.quit_confirmation);
    assert!(a.pending.is_none());
    assert_eq!(a.input.text(), "saved draft");
    assert_eq!(
        serde_json::to_value(&a.session.snapshot.events).unwrap(),
        events
    );
    let _ = frame(&mut a);
    key(&mut a, KeyCode::Char('c'));
    assert!(
        matches!(a.pending, Some(Request::FreeQuotaPaid { quote_id: Some(quoted), .. }) if quoted == id)
    );
}
#[test]
fn quota_help_filters_and_closes_without_changing_the_paused_decision() {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let id = quote(&mut a);
    let _ = a.input.apply(EditorAction::Insert("saved draft".into()));
    a.session.last_error = Some("Spending cap refused this quote.".into());
    let events = serde_json::to_value(&a.session.snapshot.events).unwrap();
    key(&mut a, KeyCode::F(1));
    let help = a.help.as_ref().expect("F1 opens the shared reader");
    assert_eq!(help.opened_from(), HelpContext::FreeQuota);
    assert_eq!(help.display_context(), HelpContext::FreeQuota);
    let visible = frame(&mut a);
    for action in [
        "When idle: exit until reset",
        "Review paid switching",
        "exact displayed paid quote",
        "Esc never quits",
    ] {
        assert!(visible.contains(action), "missing {action}: {visible}");
    }
    key(&mut a, KeyCode::Char('/'));
    for c in "quota".chars() {
        key(&mut a, KeyCode::Char(c));
    }
    let help = a.help.as_ref().unwrap();
    assert!(help.filtering);
    assert_eq!(help.filter, "quota");
    assert!(help.topics().contains(&HelpContext::FreeQuota));
    assert!(!a.quit);
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::Esc);
    assert!(a.help.is_none());
    assert!(!a.quit);
    assert_eq!(a.input.text(), "saved draft");
    assert_eq!(
        serde_json::to_value(&a.session.snapshot.events).unwrap(),
        events
    );
    let restored = frame(&mut a);
    for action in [
        "[c] Run",
        "$0.0010",
        "Spending cap refused",
        "[Esc] Stay",
        "[F1 / ?]",
    ] {
        assert!(
            human_price::contains(&restored, action),
            "missing {action}: {restored}"
        );
    }
    key(&mut a, KeyCode::Char('c'));
    assert!(
        matches!(a.pending, Some(Request::FreeQuotaPaid { quote_id: Some(quoted), .. }) if quoted == id)
    );
}
#[test]
fn quota_help_never_submits_and_paid_review_still_needs_a_quote() {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let visible = frame(&mut a);
    assert!(visible.contains("> Enter: wait and resume") && visible.contains("(exit now)"));
    assert!(visible.contains("[q] Quit"));
    assert!(!visible.contains("[c] Run"));
    key(&mut a, KeyCode::Char('c'));
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::Char('?'));
    assert!(a.help.is_some());
    key(&mut a, KeyCode::Enter);
    assert!(a.help.is_some() && a.pending.is_none() && !a.quit);
    key(&mut a, KeyCode::F(1));
    assert!(a.help.is_none());
    key(&mut a, KeyCode::Char('p'));
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::F(1));
    key(&mut a, KeyCode::Esc);
    assert!(a.pending.is_none());
    assert!(!a.quit);
}
#[test]
fn quota_exit_retains_the_shared_interrupt_and_unsaved_draft_guards() {
    let mut idle = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    key(&mut idle, KeyCode::Char('q'));
    assert!(idle.quit);
    let mut control = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    control.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(control.quit);
    let mut active = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    active.awaiting_ack = true;
    active.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(!active.quit);
    assert!(active.pending.is_none());
    assert!(active.awaiting_ack);
    assert!(frame(&mut active).contains("Cancelling work"));
    let mut draft = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let _ = draft.input.apply(EditorAction::Insert("keep me".into()));
    key(&mut draft, KeyCode::Enter);
    assert!(draft.quit_confirmation && !draft.quit);
    assert!(frame(&mut draft).contains("Discard unsaved draft?"));
    key(&mut draft, KeyCode::Esc);
    assert!(!draft.quit_confirmation && !draft.quit);
    assert_eq!(draft.input.text(), "keep me");
}

#[test]
fn paid_approval_only_releases_the_matching_contests_quota_pause() {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let contest = ContestId::new();
    let EnvelopePayload::WorkState(work) = &mut a.session.snapshot.events[0].content else {
        panic!("fixture must contain the real quota failure");
    };
    work.contest_id = Some(contest);
    let mut approval = a.session.snapshot.events[0].clone();
    approval.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic("FREE_QUOTA_PAID_APPROVED"),
        text: Text::diagnostic("An exact paid continuation was approved."),
        work_id: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    });
    a.session.snapshot.events.push(approval.clone());
    assert!(squad_tui::free_quota::reset(&a).is_some());
    let EnvelopePayload::SystemNotice(notice) = &mut approval.content else {
        unreachable!();
    };
    notice.contest_id = Some(ContestId::new());
    a.session.snapshot.events.push(approval.clone());
    assert!(squad_tui::free_quota::reset(&a).is_some());
    let EnvelopePayload::SystemNotice(notice) = &mut approval.content else {
        unreachable!();
    };
    notice.contest_id = Some(contest);
    a.session.snapshot.events.push(approval);
    assert!(squad_tui::free_quota::reset(&a).is_none());
}

fn paused_native_contest() -> App {
    let mut a = app(squad_protocol::free_quota::now().timestamp_millis() + 3_600_000);
    let contest = ContestId::new();
    let mut failed = a.session.snapshot.events[0].clone();
    let EnvelopePayload::WorkState(work) = &mut failed.content else {
        panic!("fixture must contain the recorded quota failure");
    };
    work.contest_id = Some(contest);
    a.session.snapshot.events.clear();
    let mut effects = squad_tui::fx::FxQueue::default();
    a.session.reduce(
        FeedItem::Committed(failed.clone()),
        squad_tui::fx::FeedOrigin::Replay,
        Duration::ZERO,
        &mut effects,
    );
    let mut queued = failed;
    queued.base.id = EventId::new();
    queued.commit.seq = Cursor::new(2).unwrap();
    let EnvelopePayload::WorkState(work) = &mut queued.content else {
        unreachable!();
    };
    work.work_id = WorkId::new();
    work.status = WorkStatus::Queued;
    work.error = None;
    a.session.reduce(
        FeedItem::Committed(queued),
        squad_tui::fx::FeedOrigin::Replay,
        Duration::ZERO,
        &mut effects,
    );
    // The native engine retains its current phase and queued replacement at a
    // quota barrier. Neither is a provider call currently executing.
    a.session.snapshot.context.active_contest =
        Some(ContestState::Decide(squad_protocol::decide::DecideState {
            contest_id: contest,
            state_version: 1,
            state: squad_protocol::decide::DecideStatus::Explaining,
            step_id: Some(StepId::new()),
            round: 0,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }));
    assert!(a.session.active_contest());
    assert!(
        a.session.execution_in_flight(),
        "queued work is still retained"
    );
    a
}

#[test]
fn quota_paused_native_contest_quits_without_cancelling_queued_resume() {
    for (code, modifiers) in [
        (KeyCode::Enter, KeyModifiers::NONE),
        (KeyCode::Char('q'), KeyModifiers::NONE),
        (KeyCode::Char('c'), KeyModifiers::CONTROL),
    ] {
        let mut a = paused_native_contest();
        let before = serde_json::to_value(&a.session.snapshot.events).unwrap();
        assert!(frame(&mut a).contains("> Enter: wait and resume"));
        a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
        assert!(a.quit, "{code:?} must retain the paused session and exit");
        assert!(a.pending.is_none(), "waiting must never submit Stop");
        assert_eq!(
            serde_json::to_value(&a.session.snapshot.events).unwrap(),
            before
        );
        assert!(a.session.active_contest());
    }
    let mut draft = paused_native_contest();
    let _ = draft
        .input
        .apply(EditorAction::Insert("keep this plan".into()));
    key(&mut draft, KeyCode::F(1));
    draft.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(!draft.quit && draft.quit_confirmation && draft.pending.is_none());
    assert!(draft.help.is_none(), "discard confirmation must be visible");
    assert!(frame(&mut draft).contains("Discard unsaved draft?"));
    key(&mut draft, KeyCode::Esc);
    assert!(!draft.quit && !draft.quit_confirmation);
    assert_eq!(draft.input.text(), "keep this plan");
}

#[test]
fn quota_quote_is_read_only_while_real_running_work_and_paid_approval_cancel_first() {
    let mut review = paused_native_contest();
    let mut marker = review.session.snapshot.events.last().unwrap().clone();
    let EnvelopePayload::WorkState(work) = &marker.content else {
        panic!("expected queued replacement");
    };
    let (work_id, contest_id) = (work.work_id, work.contest_id);
    marker.base.id = EventId::new();
    marker.commit.seq = Cursor::new(3).unwrap();
    marker.content = EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic("FREE_QUOTA_AUTOMATIC_LIMIT"),
        text: Text::diagnostic("Automatic retry limit"),
        work_id: Some(work_id),
        contest_id,
        case_id: None,
        debate_id: None,
    });
    review.session.reduce(
        FeedItem::Committed(marker),
        squad_tui::fx::FeedOrigin::Replay,
        Duration::ZERO,
        &mut squad_tui::fx::FxQueue::default(),
    );
    key(&mut review, KeyCode::Char('p'));
    assert!(review.awaiting_ack);
    review.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(
        review.quit,
        "a read-only quote does not need a Stop request"
    );
    assert!(matches!(
        review.pending,
        Some(Request::FreeQuotaPaidFor { quote_id: None, work_id: Some(target), contest_id: selected, .. }) if target == work_id && selected == contest_id
    ));

    for code in [KeyCode::Enter, KeyCode::Char('q')] {
        let mut active = paused_native_contest();
        let mut running = active.session.snapshot.events.last().unwrap().clone();
        running.base.id = EventId::new();
        running.commit.seq = Cursor::new(3).unwrap();
        let EnvelopePayload::WorkState(work) = &mut running.content else {
            unreachable!();
        };
        work.status = WorkStatus::Running;
        active.session.reduce(
            FeedItem::Committed(running),
            squad_tui::fx::FeedOrigin::Replay,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::default(),
        );
        assert!(frame(&mut active).contains("cancel active work"));
        key(&mut active, code);
        assert!(!active.quit && matches!(active.pending, Some(Request::Stop { .. })));
    }

    let mut approving = paused_native_contest();
    let quoted = quote(&mut approving);
    let _ = frame(&mut approving);
    key(&mut approving, KeyCode::Char('c'));
    let Some(Request::FreeQuotaPaid {
        request_id,
        quote_id: Some(id),
    }) = approving.pending.take()
    else {
        panic!("explicit acceptance must submit the exact paid quote");
    };
    assert_eq!(id, quoted);
    approving.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(!approving.quit);
    approving.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(matches!(approving.pending, Some(Request::Stop { .. })));
    assert!(!approving.quit);
}
