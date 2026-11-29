use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
};
use std::time::Duration;
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap())
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn feed(app: &mut App, content: EnvelopePayload) {
    let now = "2026-11-29T00:00:00Z".parse().unwrap();
    let seq = app.session.snapshot.cursor.get() + 1;
    app.session.reduce(
        FeedItem::Committed(CommittedEnvelope {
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
            content,
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: now,
                commit_index: 0,
                commit_size: 1,
            },
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn screen(app: &mut App) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(80)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn escape_closes_model_panel_during_live_contest_and_confirms_stop() {
    for status in ["framing", "explaining"] {
        let mut a = app();
        feed(
            &mut a,
            EnvelopePayload::ContestState(ContestState::Generic(GenericContestState {
                contest_id: ContestId::new(),
                kind: ContestKind::Crosscheck,
                state_version: 1,
                status: Text::new(status).unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            })),
        );
        assert!(a.session.active_contest());
        key(&mut a, KeyCode::F(8));
        key(&mut a, KeyCode::Esc);
        assert!(!a.participant_details);
        assert!(a.pending.is_none());
        assert!(a.session.active_contest());
        key(&mut a, KeyCode::Esc);
        assert!(a.pending.is_none());
        assert!(a.stop_confirmation.is_some());
        key(&mut a, KeyCode::Esc);
        assert!(matches!(a.pending, Some(Request::Stop { .. })));
    }
}
#[test]
fn idle_escape_never_submits_stop() {
    let mut a = app();
    key(&mut a, KeyCode::Esc);
    assert!(a.pending.is_none());
    assert!(a.notice.is_none());
}
#[test]
fn errors_clear_after_success_clear_restore_and_dismiss() {
    let mut a = app();
    a.session.last_error = Some("old provider error".into());
    feed(
        &mut a,
        EnvelopePayload::MessageFinal(Completion {
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: MessageId::new(),
                    work_id: WorkId::new(),
                    attempt: 1,
                },
                model: Text::new("fixture/model").unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            in_reply_to_message_id: MessageId::new(),
            content: "success".into(),
        }),
    );
    assert!(a.session.last_error.is_none());
    a.session.last_error = Some("old".into());
    feed(
        &mut a,
        EnvelopePayload::RoomCleared(RoomCleared {
            epoch: 1,
            previous_through: None,
        }),
    );
    assert!(a.session.last_error.is_none());
    a.session.last_error = Some("old".into());
    a.session.restore(a.session.snapshot.clone());
    assert!(a.session.last_error.is_none());
    a.session.last_error = Some("old".into());
    key(&mut a, KeyCode::Esc);
    assert!(a.session.last_error.is_none());
    assert!(a.pending.is_none());
}
#[test]
fn long_error_wraps_above_permanent_keys_at_80_columns() {
    let mut a = app();
    a.session.last_error=Some("Invalid request: choose a supported contest mode and provide all required arguments. Try: @all $survey Which approach should we choose for the next release?".into());
    let s = screen(&mut a);
    assert!(s.contains("Try:"));
    assert!(s.contains("Esc dismiss"));
    assert!(s.lines().last().unwrap().contains("F1 help · Ctrl+C quit"));
    assert!(s.contains("required arguments"));
}
#[test]
fn empty_room_teaches_live_roster_and_clear_and_resume() {
    let mut a = app();
    a.session.snapshot.context.roster = vec![MemberNick::new("alice").unwrap()];
    let s = screen(&mut a);
    assert!(s.contains("Ask one: @alice"));
    assert!(s.contains("@all your question"));
    assert!(s.contains("type $ to see 18 modes"));
    feed(
        &mut a,
        EnvelopePayload::RoomCleared(RoomCleared {
            epoch: 1,
            previous_through: None,
        }),
    );
    assert!(screen(&mut a).contains("kept spend"));
    a.session_id = Some("fixture-id".into());
    a.session.restore(a.session.snapshot.clone());
    assert!(screen(&mut a).contains("Resumed session fixture-id · 0 messages"));
}
