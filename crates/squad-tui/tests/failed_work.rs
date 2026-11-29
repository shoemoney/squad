use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
};
use std::time::Duration;

fn app() -> App {
    App::new(
        TerminalCaps::resolve(
            |k| (k == "SQUAD_FX").then(|| "off".into()),
            true,
            (140, 42).into(),
        )
        .unwrap(),
    )
}
fn generation() -> GenerationIdentity {
    GenerationIdentity {
        message_id: MessageId::new(),
        work_id: WorkId::new(),
        trigger_event_id: EventId::new(),
        attempt: 1,
    }
}
fn base(g: &GenerationIdentity) -> EnvelopeBase {
    EnvelopeBase {
        version: 1,
        id: EventId::new(),
        room_id: MainRoom::Main,
        correlation_id: g.trigger_event_id,
        causation_id: None,
        sender: Actor::Member(Nick::new("claude").unwrap()),
        recipients: vec![Recipient::Me],
        created_at: std::time::SystemTime::now().into(),
    }
}
fn delta(session: &mut Session, g: &GenerationIdentity, chunk: u64, text: &str) {
    session.reduce(
        FeedItem::Delta(ProducerEnvelope {
            base: base(g),
            content: EnvelopePayload::Delta(Delta {
                generation: g.clone(),
                chunk_index: chunk,
                text: text.into(),
                debate_id: None,
                round: None,
                case_id: None,
                contest_id: None,
                step_id: None,
            }),
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn commit(session: &mut Session, g: &GenerationIdentity, content: EnvelopePayload) {
    let base = base(g);
    let seq = session.snapshot.events.len() as i64 + 1;
    session.reduce(
        FeedItem::Committed(CommittedEnvelope {
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: base.created_at,
                commit_index: 0,
                commit_size: 1,
            },
            base,
            content,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
fn complete(session: &mut Session, g: &GenerationIdentity, text: &str) {
    commit(
        session,
        g,
        EnvelopePayload::MessageFinal(Completion {
            completed: CompletedGeneration {
                generation: g.clone(),
                model: Text::new("test/model").unwrap(),
                finish_reason: FinishReason::Stop,
                usage: None,
            },
            in_reply_to_message_id: MessageId::new(),
            content: text.into(),
        }),
    );
}
fn status(session: &mut Session, g: &GenerationIdentity, status: WorkStatus) {
    commit(
        session,
        g,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: g.work_id,
            trigger_event_id: g.trigger_event_id,
            target: Target::Member(Nick::new("claude").unwrap()),
            context_id: ContextId("main".into()),
            attempt: g.attempt,
            status,
            error: Some(error(g.work_id, g.trigger_event_id)),
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
}

fn error(work: WorkId, trigger: EventId) -> ErrorPayload {
    serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR", "text":"HTTP 401 fixture", "retryable":true, "workId":work,"relatedEventId":trigger,"providerStatus":401})).unwrap()
}
#[test]
fn failed_work_before_tokens_and_partial_are_selectable_and_retryable() {
    for partial in [false, true] {
        let mut a = app();
        let mut g = generation();
        if partial {
            delta(&mut a.session, &g, 0, "partial");
        }
        status(&mut a.session, &g, WorkStatus::Failed);
        delta(&mut a.session, &g, 999, "late token must be ignored");
        let r = a
            .session
            .snapshot
            .context
            .records
            .iter()
            .find(|r| r.kind.as_str() == "work.failed")
            .unwrap();
        let event_id = r.event_id;
        let id = r.message_id.unwrap();
        use crossterm::event::{Event, KeyEvent};
        use squad_tui::help::bindings::{Action, BINDINGS};
        let press = |app: &mut App, action| {
            let binding = BINDINGS.iter().find(|b| b.action == action).unwrap();
            app.handle(
                Event::Key(KeyEvent::new(binding.code, binding.modifiers)),
                Duration::ZERO,
            );
        };
        press(&mut a, Action::Focus);
        press(&mut a, Action::Down);
        assert_eq!(a.msg_focus, Some(event_id));
        assert_eq!(a.session.transcript.cards[&id].work_id, Some(g.work_id));
        assert!(
            a.session.transcript.cards[&id]
                .text
                .contains("squad doctor")
        );
        press(&mut a, Action::Retry);
        assert!(matches!(a.pending, Some(Request::Retry { work_id, .. }) if work_id == g.work_id));
        g.attempt += 1;
        complete(&mut a.session, &g, "recovered");
        assert_eq!(a.session.transcript.cards.len(), 1);
        assert!(a.session.last_error.is_none());
        assert!(
            !a.session
                .snapshot
                .context
                .records
                .iter()
                .any(|r| r.kind.as_str() == "work.failed")
        );
        assert_eq!(a.session.transcript.cards[&g.message_id].text, "recovered");
    }
}

#[test]
fn sibling_success_keeps_failure_but_later_request_retires_notice() {
    let mut s = Session::default();
    let failed = generation();
    status(&mut s, &failed, WorkStatus::Failed);
    let mut sibling = generation();
    sibling.trigger_event_id = failed.trigger_event_id;
    complete(&mut s, &sibling, "sibling answer");
    assert!(s.last_error.is_some());
    complete(&mut s, &generation(), "next request answer");
    assert!(s.last_error.is_none());
}

#[test]
fn later_successful_contest_of_same_kind_retires_artifact_only_failure() {
    let mut s = Session::default();
    let g = generation();
    let state = |id, kind, status| {
        ContestState::Generic(GenericContestState {
            contest_id: id,
            kind,
            state_version: 1,
            status: Text::new(status).unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })
    };
    let failed = ContestId::new();
    commit(
        &mut s,
        &g,
        EnvelopePayload::ContestState(state(failed, ContestKind::Forge, "FAILED")),
    );
    let mut error = error(g.work_id, g.trigger_event_id);
    error.contest_id = Some(failed);
    commit(&mut s, &g, EnvelopePayload::Error(error));
    commit(
        &mut s,
        &g,
        EnvelopePayload::ContestState(state(ContestId::new(), ContestKind::Rank, "COMPLETE")),
    );
    assert!(
        s.last_error.is_some(),
        "unrelated contest keeps scoped recovery"
    );
    commit(
        &mut s,
        &g,
        EnvelopePayload::ContestState(state(ContestId::new(), ContestKind::Forge, "COMPLETE")),
    );
    assert!(
        s.last_error.is_none(),
        "a successful rerun retires recovery without an ordinary reply"
    );
}

#[test]
fn unrelated_reply_completion_keeps_local_file_error() {
    let mut s = Session::default();
    let g = generation();
    let mut local = error(g.work_id, g.trigger_event_id);
    local.work_id = None;
    local.code = ErrorCode::INVALID_COMMAND;
    s.note_result(&RequestResult::Rejected {
        request_id: EventId::new(),
        error: local,
    });
    complete(&mut s, &generation(), "unrelated reply");
    assert!(s.last_error.is_some());
}

#[test]
fn successful_pick_mode_rerun_retires_selection_failure() {
    let mut s = Session::default();
    let g = generation();
    let id = ContestId::new();
    commit(
        &mut s,
        &g,
        EnvelopePayload::ContestState(ContestState::Selection(ContestSelectionState {
            contest_id: id,
            kind: ContestKind::Debate,
            state: ContestSelectionStatus::Failed,
            state_version: 1,
            question_message_id: MessageId::new(),
            addressed: vec![],
            answers: vec![],
            required_picks: 2,
        })),
    );
    let mut failure = error(g.work_id, g.trigger_event_id);
    failure.contest_id = Some(id);
    failure.work_id = None;
    commit(&mut s, &g, EnvelopePayload::Error(failure));
    commit(
        &mut s,
        &g,
        EnvelopePayload::ContestState(ContestState::Generic(GenericContestState {
            contest_id: ContestId::new(),
            kind: ContestKind::Debate,
            state_version: 1,
            status: Text::new("COMPLETE").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })),
    );
    assert!(s.last_error.is_none());
}
