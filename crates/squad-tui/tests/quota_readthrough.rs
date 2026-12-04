#[path = "support/quota_fixture.rs"]
mod fixture;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue},
    help::HelpContext,
    widgets::help::HelpState,
};
use std::time::Duration;
fn key(a: &mut App, code: KeyCode) {
    a.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    )
}
fn control(a: &mut App, c: char) {
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
        Duration::ZERO,
    )
}
fn app(size: (u16, u16)) -> App {
    let mut a = fixture::app(squad_protocol::free_quota::now().timestamp_millis() + 60 * 60 * 1000);
    a.viewport_size = size.into();
    a
}
fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
fn commit(a: &mut App, mut event: CommittedEnvelope) {
    event.base.id = EventId::new();
    event.commit.seq = Cursor::new(a.session.snapshot.events.len() as i64 + 1).unwrap();
    a.session.reduce(
        FeedItem::Committed(event),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::default(),
    );
}
fn paused(size: (u16, u16)) -> App {
    let mut a = app(size);
    let mut failed = a.session.snapshot.events.remove(0);
    let contest = ContestId::new();
    let EnvelopePayload::WorkState(w) = &mut failed.content else {
        unreachable!()
    };
    w.contest_id = Some(contest);
    commit(&mut a, failed.clone());
    let mut queued = failed.clone();
    let EnvelopePayload::WorkState(w) = &mut queued.content else {
        unreachable!()
    };
    w.work_id = WorkId::new();
    w.status = WorkStatus::Queued;
    w.error = None;
    commit(&mut a, queued);
    failed.content = EnvelopePayload::RankState(squad_protocol::rank::RankState {
        contest_id: contest,
        state_version: 1,
        state: squad_protocol::rank::RankStatus::Explaining,
        step_id: Some(StepId::new()),
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: None,
    });
    commit(&mut a, failed);
    a
}
fn c2_hidden_discard_never_accepts_y_at_both_sizes(size: (u16, u16)) {
    for quota in [false, true] {
        let mut a = app(size);
        if !quota {
            a.session = squad_tui::session::Session::default();
        }
        a.input.restore_submission("KEEP THIS DRAFT");
        key(&mut a, KeyCode::F(1));
        assert!(a.help.is_some());
        control(&mut a, 'c');
        assert!(a.quit_confirmation);
        let screen = draw(&mut a, size);
        if a.help.is_some() {
            key(&mut a, KeyCode::Char('y'));
            assert!(!a.quit, "a hidden confirmation must not accept y: {screen}");
            assert_eq!(a.input.text(), "KEEP THIS DRAFT");
            key(&mut a, KeyCode::Esc);
        }
        let screen = draw(&mut a, size);
        assert!(screen.contains("Discard unsaved draft?"), "{screen}");
        key(&mut a, KeyCode::Esc);
        assert!(!a.quit);
        assert_eq!(a.input.text(), "KEEP THIS DRAFT");
    }
}
fn c3_resize_invalidates_financial_visibility_at_both_sizes(size: (u16, u16)) {
    let mut a = app(size);
    fixture::quote(&mut a);
    draw(&mut a, size);
    a.handle(Event::Resize(size.0, 10), Duration::ZERO);
    key(&mut a, KeyCode::Char('c'));
    assert!(
        a.pending.is_none(),
        "a quote cannot be approved after shrinking before repaint"
    );
    let screen = draw(&mut a, (size.0, 10));
    assert!(
        screen.contains(&format!("needs {}×24", size.0)) && screen.contains("Resize"),
        "small view explains safe size: {screen}"
    );
    key(&mut a, KeyCode::Char('c'));
    assert!(a.pending.is_none());
}
fn c3_long_quote_requires_reading_and_scrolling_before_approval_at_both_sizes(size: (u16, u16)) {
    let mut a = app(size);
    let id = fixture::quote(&mut a);
    let EnvelopePayload::SystemNotice(n) =
        &mut a.session.snapshot.events.last_mut().unwrap().content
    else {
        unreachable!()
    };
    n.text = Text::diagnostic(format!(
        "Paid continuation maximum $9.876543\n{}\nEND OF EXACT MAPPING",
        (0..80)
            .map(|i| format!("member{i:02} -> paid/model{i:02}; maximum $0.123456"))
            .collect::<Vec<_>>()
            .join("\n")
    ));
    a.session.last_error = Some("Refusal detail retained after the exact paid mapping".into());
    let first = draw(&mut a, size);
    assert!(!first.contains("END OF EXACT MAPPING"));
    key(&mut a, KeyCode::Char('c'));
    assert!(a.pending.is_none(), "unseen mappings cannot be approved");
    let mut all = first;
    for _ in 0..30 {
        key(&mut a, KeyCode::PageDown);
        all.push_str(&draw(&mut a, size));
    }
    assert!(
        all.contains("END OF EXACT MAPPING") && all.contains("Refusal detail retained"),
        "scrolling must reveal all terms"
    );
    key(&mut a, KeyCode::Char('c'));
    assert!(
        matches!(a.pending,Some(Request::FreeQuotaPaid{quote_id:Some(quoted),..}) if quoted==id)
    );
}
fn c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes(size: (u16, u16)) {
    for retained in [false, true] {
        for rejected in [false, true] {
            for draft in [false, true] {
                let mut a = if retained { paused(size) } else { app(size) };
                if draft {
                    a.input.restore_submission("KEEP QUOTE DRAFT");
                }
                key(&mut a, KeyCode::Char('p'));
                let Some(Request::FreeQuotaPaid {
                    request_id,
                    quote_id: None,
                }) = a.pending.take()
                else {
                    panic!("quote-only request")
                };
                let events = serde_json::to_value(&a.session.snapshot.events).unwrap();
                key(&mut a, KeyCode::Char('q'));
                a.acknowledge(if rejected {
                    RequestResult::Rejected {
                        request_id,
                        error: squad_core::router::error(
                            ErrorCode::DAILY_MAX_REACHED,
                            "Quote refused; saved queue kept",
                        ),
                    }
                } else {
                    RequestResult::Accepted {
                        request_id,
                        event_ids: vec![],
                        cursor: Some(Cursor::new(1).unwrap()),
                    }
                });
                assert!(
                    a.pending.is_none(),
                    "acknowledging read-only review must not queue Stop"
                );
                assert_eq!(
                    serde_json::to_value(&a.session.snapshot.events).unwrap(),
                    events
                );
                if retained {
                    assert!(a.session.active_contest());
                    assert!(a.session.execution_in_flight());
                }
                assert!(if draft {
                    a.quit_confirmation && !a.quit
                } else {
                    a.quit
                });
            }
        }
    }
}
fn c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes(size: (u16, u16)) {
    for legacy in [false, true] {
        terminal_quota_back(size, legacy);
    }
}
fn terminal_quota_back(size: (u16, u16), legacy: bool) {
    let mut a = paused(size);
    if legacy {
        for event in &mut a.session.snapshot.events {
            if let EnvelopePayload::WorkState(work) = &mut event.content
                && let Some(error) = &mut work.error
                && let Some(message) = &mut error.provider_message
            {
                let mut metadata: serde_json::Value = serde_json::from_str(message).unwrap();
                metadata["error"]["metadata"]
                    .as_object_mut()
                    .unwrap()
                    .remove("quota_received_ms");
                *message = metadata.to_string();
            }
        }
    }
    let mut event = a
        .session
        .snapshot
        .events
        .iter()
        .find(
            |e| matches!(&e.content,EnvelopePayload::WorkState(w) if w.status==WorkStatus::Queued),
        )
        .unwrap()
        .clone();
    let EnvelopePayload::WorkState(w) = &mut event.content else {
        unreachable!()
    };
    w.status = WorkStatus::Cancelled;
    commit(&mut a, event);
    let mut event = a
        .session
        .snapshot
        .events
        .iter()
        .find(|e| matches!(e.content, EnvelopePayload::RankState(_)))
        .unwrap()
        .clone();
    let EnvelopePayload::RankState(s) = &mut event.content else {
        unreachable!()
    };
    s.state = squad_protocol::rank::RankStatus::Stopped;
    s.state_version += 1;
    s.terminal_reason = Some(Text::diagnostic("stopped"));
    commit(&mut a, event);
    key(&mut a, KeyCode::Char('p'));
    assert!(
        a.pending.is_none(),
        "a finished contest cannot offer paid resume"
    );
    key(&mut a, KeyCode::Char('b'));
    assert!(
        squad_tui::free_quota::reset(&a).is_some(),
        "navigation cannot remove the account barrier"
    );
    let screen = draw(&mut a, size);
    assert!(
        !screen.contains("Account free quota exhausted"),
        "room and retained output must be reachable"
    );
    control(&mut a, 'f');
    assert!(
        a.search_open,
        "surface={:?} transient={:?} decision={:?} notice={:?} screen={screen}",
        a.help_context(),
        a.transient,
        squad_tui::recovery::decision(&a),
        a.notice
    );
    key(&mut a, KeyCode::Esc);
    a.input.restore_submission("/sessions");
    a.submit();
    assert!(a.session_picker.is_some());
    let screen = draw(&mut a, size);
    assert!(screen.contains("Sessions"), "{screen}");
    assert!(a.pending.is_none());
}
fn c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes(size: (u16, u16)) {
    let mut a = app(size);
    let failure = a.session.snapshot.events.remove(0);
    a.help = Some(HelpState::new(HelpContext::Debate));
    assert!(a.help.as_ref().unwrap().example().is_some());
    commit(&mut a, failure);
    a.expire(Duration::ZERO);
    let screen = draw(&mut a, size);
    assert!(
        !screen.contains("Enter insert example"),
        "quota must remove stale insert advertisement: {screen}"
    );
    assert!(a.help.as_ref().unwrap().example().is_none());
    let input = a.input.text().to_owned();
    key(&mut a, KeyCode::Enter);
    assert!(a.pending.is_none());
    assert_eq!(a.input.text(), input);
    assert!(!a.quit);
}

#[test]
fn c2_hidden_discard_never_accepts_y_at_both_sizes_80x24() {
    c2_hidden_discard_never_accepts_y_at_both_sizes((80, 24));
}

#[test]
fn c2_hidden_discard_never_accepts_y_at_both_sizes_120x36() {
    c2_hidden_discard_never_accepts_y_at_both_sizes((120, 36));
}

#[test]
fn c3_resize_invalidates_financial_visibility_at_both_sizes_80x24() {
    c3_resize_invalidates_financial_visibility_at_both_sizes((80, 24));
}

#[test]
fn c3_resize_invalidates_financial_visibility_at_both_sizes_120x36() {
    c3_resize_invalidates_financial_visibility_at_both_sizes((120, 36));
}

#[test]
fn c3_long_quote_requires_reading_and_scrolling_before_approval_at_both_sizes_80x24() {
    c3_long_quote_requires_reading_and_scrolling_before_approval_at_both_sizes((80, 24));
}

#[test]
fn c3_long_quote_requires_reading_and_scrolling_before_approval_at_both_sizes_120x36() {
    c3_long_quote_requires_reading_and_scrolling_before_approval_at_both_sizes((120, 36));
}

#[test]
fn c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes_80x24() {
    c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes((80, 24));
}

#[test]
fn c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes_120x36() {
    c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes((120, 36));
}

#[test]
fn c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes_80x24() {
    c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes((80, 24));
}

#[test]
fn c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes_120x36() {
    c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes((120, 36));
}

#[test]
fn c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes_80x24() {
    c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes((80, 24));
}

#[test]
fn c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes_120x36() {
    c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes((120, 36));
}
