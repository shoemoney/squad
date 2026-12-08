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
fn long_error_wraps_above_permanent_keys_at_80_columns() {
    let mut a = app();
    a.session.last_error=Some("Invalid request: choose a supported contest mode and provide all required arguments. Try: @all $survey Which approach should we choose for the next release?".into());
    let s = screen(&mut a);
    assert!(s.contains("F7"));
    key(&mut a, KeyCode::F(7));
    let details = a.transient.as_deref().expect("F7 opens full recovery");
    assert!(
        details.contains("Try:") && details.contains("required") && details.contains("arguments")
    );
    assert!(s.contains("Esc close"));
    assert!(s.lines().last().unwrap().contains("F1 help · Ctrl+C quit"));
}
#[test]
fn empty_room_teaches_live_roster_and_clear_and_resume() {
    let mut a = app();
    a.session.snapshot.context.roster = vec![MemberNick::new("alice").unwrap()];
    let s = screen(&mut a);
    assert!(s.contains("Ask one: @alice"));
    assert!(s.contains("@all your question"));
    assert!(s.contains("type $ to see 19 modes"));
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
    assert!(!screen(&mut a).contains("Resumed session"));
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
            content: "restored reply".into(),
        }),
    );
    a.session.restore(a.session.snapshot.clone());
    let resumed = screen(&mut a);
    assert!(resumed.contains("SQUAD / New room · Resumed: 1 message"));
    assert!(!resumed.contains("fixture-id"));
    key(&mut a, KeyCode::F(7));
    assert!(
        a.transient
            .as_deref()
            .unwrap()
            .contains("Session: fixture-id")
    );
}

use squad_tui::session::{RoomError, RoomFeed, RoomFuture, RoomPort, RoomSnapshot};
struct Stub(String);
impl RoomPort for Stub {
    fn submit(&self, _: Request) -> RoomFuture<'_, RequestResult> {
        unimplemented!()
    }
    fn subscribe(&self, _: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        unimplemented!()
    }
    fn page_events(
        &self,
        _: Option<Cursor>,
        _: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        unimplemented!()
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        unimplemented!()
    }
    fn export(
        &self,
        _: ExportScope,
        _: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        let text = self.0.clone();
        Box::pin(async move { Ok(text) })
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        unimplemented!()
    }
}

#[tokio::test]
async fn export_collision_keeps_path_and_offers_numbered_alternative() {
    use squad_tui::widgets::input::{EditorAction, InputState};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("squad-export.md");
    std::fs::write(&path, "keep").unwrap();
    let mut a = app();
    let mut editor = InputState::new();
    editor
        .apply(EditorAction::Insert(path.display().to_string()))
        .unwrap();
    a.export_path = Some(editor);
    a.export_scope = Some((ExportScope::Room, None));
    key(&mut a, KeyCode::Enter);
    assert!(a.export_path.is_some());
    let result =
        squad_tui::actions::export_file(&Stub("markdown".into()), a.pending_export.take().unwrap())
            .await;
    a.acknowledge(result);
    assert_eq!(
        a.export_path.as_ref().unwrap().text(),
        path.display().to_string()
    );
    assert!(a.export_error.as_ref().unwrap().contains("already exists"));
    assert!(screen(&mut a).contains("Tab uses this name"));
    key(&mut a, KeyCode::Tab);
    assert!(
        a.export_path
            .as_ref()
            .unwrap()
            .text()
            .ends_with("squad-export-2.md")
    );
    assert_eq!(std::fs::read_to_string(path).unwrap(), "keep");
    key(&mut a, KeyCode::Enter);
    let result = squad_tui::actions::export_file(
        &Stub("retried markdown".into()),
        a.pending_export.take().expect("retry job"),
    )
    .await;
    a.acknowledge(result);
    assert!(a.export_path.is_none());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("squad-export-2.md")).unwrap(),
        "retried markdown"
    );
    for kind in [
        std::io::ErrorKind::NotFound,
        std::io::ErrorKind::PermissionDenied,
        std::io::ErrorKind::Other,
    ] {
        let message = squad_tui::actions::io_error_message(&std::io::Error::from(kind));
        assert!(!message.contains("os error"));
        assert!(message.contains("folder") || message.contains("disk"));
    }
}
#[test]
fn unavailable_function_keys_explain_without_pausing_and_focus_is_visible() {
    for (n, word) in [(5, "Crosscheck"), (9, "Trace"), (7, "expands")] {
        let mut a = app();
        key(&mut a, KeyCode::F(n));
        assert!(a.notice.as_ref().unwrap().contains(word));
        assert!(a.session.transcript.follow);
        assert!(screen(&mut a).contains(word));
    }
    let mut a = app();
    key(&mut a, KeyCode::F(6));
    assert!(screen(&mut a).contains("TRANSCRIPT"));
    a.open_search();
    assert!(screen(&mut a).contains("No matches · edit the search or Esc"));
    a.close_search();
    key(&mut a, KeyCode::F(12));
    assert!(screen(&mut a).contains("draws = frames"));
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
fn input_chrome_preserves_pick_and_pending_settings() {
    let mut a = app();
    a.session.snapshot.context.pending_pick = Some(squad_protocol::parser::PendingPick {
        contest_id: ContestId::new(),
        mode: squad_protocol::parser::QuestionFirstMode::Debate,
        eligible: vec![Nick::new("alice").unwrap()],
    });
    assert!(screen(&mut a).contains("Pick: @alice"));
    a.session.snapshot.context.pending_pick = None;
    a.pending_updates
        .push(squad_protocol::parser::VariableUpdate {
            name: squad_protocol::parser::VariableName::Rounds,
            value: 3,
        });
    assert!(screen(&mut a).contains("ROUNDS=3 pending"));
}

#[test]
fn notice_hints_describe_real_escape_effects() {
    let mut a = app();
    let initial = screen(&mut a);
    assert!(initial.contains("Next: Write @all"));
    assert!(!initial.contains("Esc close"));
    a.notice = Some("A dismissible notice".into());
    assert!(screen(&mut a).contains("Esc close"));
    key(&mut a, KeyCode::Esc);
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
    assert!(screen(&mut a).contains("Esc stop"));
    a.session.snapshot.context.active_contest = None;
    a.expire(Duration::ZERO);
    a.session.transcript.pause_follow();
    assert!(screen(&mut a).contains("End: back to live"));
}

#[test]
fn request_success_retires_only_the_related_request_kind() {
    let mut a = app();
    a.session.begin_request(&Request::Configure {
        request_id: EventId::new(),
        updates: vec![],
    });
    a.session.note_result(&RequestResult::Rejected {
        request_id: EventId::new(),
        error: serde_json::from_value(serde_json::json!({
            "code":"INVALID_COMMAND","text":"Invalid setting","retryable":false
        }))
        .unwrap(),
    });
    a.session.begin_request(&Request::Stop {
        request_id: EventId::new(),
        target: None,
    });
    a.session.note_result(&RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    assert!(a.session.last_error.is_some());
    a.session.begin_request(&Request::Configure {
        request_id: EventId::new(),
        updates: vec![],
    });
    a.session
        .note_result(&RequestResult::Internal(InternalResult::Text {
            text: "Updated".into(),
        }));
    assert!(a.session.last_error.is_none());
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
fn recipient_validation_has_an_addressing_hint() {
    let mut a = app();
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "@nobody hello?".into(),
        ))
        .unwrap();
    a.refresh_preview();
    a.submit();
    let hint = squad_tui::help::next_action_line(squad_tui::help::dead_end(&a).unwrap());
    assert!(hint.contains("Add @all or a member name"));
    assert!(!hint.contains("retry"));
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
fn slash_commands_and_unknown_recipients_are_not_rewritten_to_all() {
    let mut a = app();
    for text in ["/nonsense", "@nobody hello?"] {
        a.input
            .apply(squad_tui::widgets::input::EditorAction::SelectAll)
            .unwrap();
        a.input
            .apply(squad_tui::widgets::input::EditorAction::Insert(text.into()))
            .unwrap();
        a.refresh_preview();
        if let Ok(valid) = &a.preview {
            assert!(!valid.parsed.raw().starts_with("@all "), "{text}");
        }
    }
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

#[cfg(unix)]
#[tokio::test]
async fn leftover_export_file_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private.md");
    squad_tui::actions::export_file(
        &Stub("markdown".into()),
        squad_tui::actions::ExportJob {
            request_id: squad_protocol::EventId::new(),
            scope: ExportScope::Room,
            id: None,
            path: path.clone(),
        },
    )
    .await;
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn double_escape_stops_ordinary_reply_while_rate_limited_with_a_notice() {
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
    a.notice = Some("Provider asked us to wait.".into());
    key(&mut a, KeyCode::Esc);
    assert!(a.notice.is_none());
    assert!(a.pending.is_none());
    key(&mut a, KeyCode::Esc);
    assert!(matches!(
        a.pending,
        Some(Request::Stop { target: None, .. })
    ));
    assert_eq!(a.notice.as_deref(), Some("Stopping reply…"));
}
