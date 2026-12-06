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
    let seq = app.session.snapshot.cursor.map_or(0, |c| c.get()) + 1;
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
fn errors_clear_after_success_clear_restore_and_dismiss() {
    let mut a = app();
    feed(&mut a, EnvelopePayload::Error(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"401 invalid key","providerStatus":401,"retryable":false})).unwrap()));
    feed(
        &mut a,
        EnvelopePayload::MessageFinal(Completion {
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    trigger_event_id: EventId::new(),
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
    assert_eq!(a.session.last_error.as_deref(), Some("401 invalid key"));
    a.session.last_error = Some("old".into());
    feed(
        &mut a,
        EnvelopePayload::RoomCleared(RoomCleared {
            epoch: 1,
            previous_through: None,
        }),
    );
    assert!(a.session.last_error.is_none());
    feed(&mut a, EnvelopePayload::Error(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR", "text":"historical failure", "retryable":false})).unwrap()));
    assert!(a.session.last_error.is_some());
    a.session.restore(a.session.snapshot.clone());
    assert!(a.session.last_error.is_none());
    a.session.last_error = Some("old".into());
    key(&mut a, KeyCode::Esc);
    assert!(a.session.last_error.is_none());
    assert!(a.pending.is_none());
}
#[test]
fn escape_confirms_ordinary_running_work_and_other_keys_cancel() {
    let mut a = app();
    feed(
        &mut a,
        EnvelopePayload::Presence(Presence {
            nick: MemberNick::new("alice").unwrap(),
            status: PresenceStatus::Thinking,
            work_id: Some(WorkId::new()),
            queue_depth: 0,
            error_code: None,
            observed_at: "2026-11-29T00:00:00Z".parse().unwrap(),
        }),
    );
    key(&mut a, KeyCode::Esc);
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
    assert_eq!(a.notice.as_deref(), Some("Stopping reply…"));
}

#[test]
fn work_scoped_errors_remain_with_failed_reply_after_dismissal() {
    let mut a = app();
    let id = MessageId::new();
    let work = WorkId::new();
    a.session.transcript.cards.insert(
        id,
        squad_tui::transcript::ReplyCard {
            id,
            work_id: Some(work),
            terminal: Some(WorkStatus::Failed),
            author: Actor::Member(MemberNick::new("alice").unwrap()),
            attempt: 1,
            text: "partial answer".into(),
            pending_text: String::new(),
            next_chunk: 0,
            complete: true,
        },
    );
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Provider declined the request","retryable":true,"workId":work})).unwrap();
    feed(&mut a, EnvelopePayload::Error(error));
    key(&mut a, KeyCode::Esc);
    assert!(a.session.last_error.is_none());
    assert!(
        a.session.transcript.cards[&id]
            .text
            .contains("Provider declined the request")
    );
    assert!(!squad_tui::actions::notice_message("File exists (os error 17)").contains("os error"));
}

#[test]
fn escape_dismisses_visible_overlay_before_underlying_surfaces() {
    let mut a = app();
    a.participant_details = true;
    a.debug_open = true;
    key(&mut a, KeyCode::Esc);
    assert!(!a.debug_open);
    assert!(a.participant_details);
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::Esc);
    assert!(!a.participant_details);
    assert!(a.pending.is_none());
    a.completion_open = true;
    a.open_search();
    key(&mut a, KeyCode::Esc);
    assert!(!a.search_open);
    assert!(a.completion_open);
    assert!(a.pending.is_none());
}

#[test]
fn cap_notice_retires_when_the_limit_has_room_again() {
    let mut a = app();
    a.acknowledge(RequestResult::Rejected { request_id:EventId::new(), error:serde_json::from_value(serde_json::json!({"code":"DAILY_MAX_REACHED","text":"Daily max of $0.00 reached. (Spent $0.000000 today; this request needs up to $1.000000 reserved.)","retryable":true})).unwrap() });
    feed(
        &mut a,
        EnvelopePayload::BudgetState(BudgetStateEvent {
            spent_usd: 0.,
            reserved_usd: 0.,
            limit_usd: 200.,
            estimated_usd: 0.,
            unresolved_attempts: 0,
            day: "2026-11-29".into(),
            unknown_calls: 0,
        }),
    );
    assert!(a.session.last_error.is_none());
    assert!(!screen(&mut a).contains("Daily max of $0.00 reached"));
}

#[test]
fn estimate_refusal_requires_a_sufficiently_raised_cap() {
    let mut a = app();
    a.session.snapshot.daily_spend.day = "2026-11-29".into();
    a.session.snapshot.daily_spend.limit_usd = 10.;
    a.acknowledge(RequestResult::Rejected { request_id: EventId::new(), error: serde_json::from_value(serde_json::json!({
        "code":"DAILY_MAX_REACHED", "text":"Daily max of $10.00 reached. (Spent $2.000000 today; this request needs up to $12.000000 reserved.)", "retryable":true
    })).unwrap() });
    for (limit, remains) in [(10., true), (13., true), (15., false)] {
        feed(
            &mut a,
            EnvelopePayload::BudgetState(BudgetStateEvent {
                day: "2026-11-29".into(),
                spent_usd: 2.,
                reserved_usd: 0.,
                limit_usd: limit,
                estimated_usd: 0.,
                unresolved_attempts: 0,
                unknown_calls: 0,
            }),
        );
        assert_eq!(a.session.last_error.is_some(), remains);
    }
}

#[test]
fn contest_completion_retires_stop_confirmation_and_idle_double_escape_does_nothing() {
    let mut a = app();
    a.session.snapshot.context.active_contest = Some(ContestState::Generic(GenericContestState {
        contest_id: ContestId::new(),
        kind: ContestKind::Crosscheck,
        state_version: 1,
        status: Text::new("framing").unwrap(),
        step_id: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    }));
    key(&mut a, KeyCode::Esc);
    assert!(a.stop_confirmation.is_some());
    a.session.snapshot.context.active_contest = None;
    a.expire(Duration::ZERO);
    assert!(a.notice.is_none());
    assert!(a.stop_confirmation.is_none());
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Esc);
    assert!(a.pending.is_none());
    assert!(a.notice.is_none());
}

#[test]
fn export_only_suggests_a_numbered_name_for_collisions() {
    for (message, alternative) in [
        ("That file already exists. Choose another name.", true),
        (
            "The destination folder does not exist. Choose an existing folder.",
            false,
        ),
        ("Permission denied. Choose a writable folder.", false),
        ("Report is not ready", false),
    ] {
        let mut a = app();
        a.export_path = Some(Default::default());
        a.acknowledge(RequestResult::Rejected {
            request_id: EventId::new(),
            error: serde_json::from_value(
                serde_json::json!({"code":"INVALID_COMMAND","text":message,"retryable":false}),
            )
            .unwrap(),
        });
        assert_eq!(a.export_alternative.is_some(), alternative);
        assert!(a.export_error.as_ref().unwrap().starts_with(message));
    }
}

#[test]
fn stop_while_awaiting_ack_does_not_claim_to_stop() {
    let mut a = app();
    a.queue(squad_tui::actions::who());
    a.stop_confirmation = Some(Duration::from_secs(2));
    key(&mut a, KeyCode::Esc);
    assert!(matches!(a.pending, Some(Request::Who)));
    assert!(!a.notice.as_deref().unwrap_or_default().contains("Stopping"));
}

#[test]
fn plain_question_without_a_recipient_goes_to_all_as_the_placeholder_promises() {
    let mut a = app();
    a.session.snapshot.context.roster = vec![MemberNick::new("alice").unwrap()];
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "hello?".into(),
        ))
        .unwrap();
    a.refresh_preview();
    assert!(a.preview.is_ok(), "{:?}", a.preview.as_ref().err());
    a.submit();
    let Some(Request::UserMessage { input, .. }) = &a.pending else {
        panic!("no request was queued: {:?}", a.notice);
    };
    assert_eq!(input.text.as_str(), "@all hello?");
    assert!(a.notice.is_none(), "{:?}", a.notice);
}

#[test]
fn ctrl_u_clears_to_start_of_current_line_and_is_in_help() {
    use squad_tui::widgets::input::EditorAction;
    let mut a = app();
    a.input
        .apply(EditorAction::Insert("first\n雪abcTAIL".into()))
        .unwrap();
    for _ in 0..4 {
        a.input.apply(EditorAction::Left(false)).unwrap();
    }
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert_eq!(a.input.text(), "first\nTAIL");
    assert_eq!(a.input.cursor(), "first\n".len());
    a.input.apply(EditorAction::SelectAll).unwrap();
    a.input
        .apply(EditorAction::Insert("clear me".into()))
        .unwrap();
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(a.input.text().is_empty());
    assert!(
        squad_tui::help::topic(squad_tui::help::HelpContext::Composer)
            .keys
            .iter()
            .any(|(k, _)| *k == "Ctrl+U")
    );
}
