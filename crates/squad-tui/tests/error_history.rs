use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
};
use std::time::Duration;
#[test]
fn round_three_restored_failure_is_safe_in_phase_and_f7() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 50).into()).unwrap());
    app.guided.screen = None;
    let work = WorkId::new();
    let error = serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","providerStatus":400,"text":"provider rejected the request: INTERNAL_BODY\nSECOND_INTERNAL_LINE","providerMessage":"INTERNAL_BODY","retryable":false,"workId":work})).unwrap();
    let content = EnvelopePayload::WorkState(WorkStateEvent {
        work_id: work,
        trigger_event_id: EventId::new(),
        target: Target::Judge,
        context_id: ContextId("saved".into()),
        attempt: 1,
        status: WorkStatus::Failed,
        error: Some(error),
        debate_id: None,
        case_id: None,
        contest_id: Some(ContestId::new()),
    });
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
                created_at: chrono_now(),
            },
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: chrono_now(),
                commit_index: 0,
                commit_size: 1,
            },
            content,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    let saved = app.session.snapshot.clone();
    app.session.restore(saved);
    let sibling = MessageId::new();
    app.session.transcript.complete(
        sibling,
        Actor::Member("peer".parse().unwrap()),
        1,
        "A sibling answer stays visible".into(),
    );
    app.session
        .transcript
        .cards
        .get_mut(&sibling)
        .unwrap()
        .pending_text = " pending delta".into();
    let mut terminal = Terminal::new(TestBackend::new(120, 50)).unwrap();
    for details in [false, true] {
        if details {
            app.transient = Some(format!(
                "Status details\n{}",
                app.session.contest_call_details()
            ));
        }
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(!text.contains("INTERNAL_BODY"), "{text}");
        assert!(text.contains("Cost unknown:"), "{text}");
        assert!(text.contains("Recommended"), "{text}");
        assert!(!text.contains("SECOND_INTERNAL_LINE"), "{text}");
        let sibling_card = app
            .session
            .transcript
            .cards
            .get(&sibling)
            .expect("cleanup must keep sibling streams");
        assert!(
            format!("{}{}", sibling_card.text, sibling_card.pending_text)
                .contains(" pending delta")
        );
    }
}
fn chrono_now() -> DateTime {
    std::time::SystemTime::now().into()
}

#[test]
fn local_save_cause_and_save_only_repair_survive_the_same_boundary() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 50).into()).unwrap());
    app.guided.screen = None;
    let text =
        "The save destination's folder does not exist. Saved evidence is kept.\nINTERNAL_BODY";
    app.session.error_payload = Some(
        serde_json::from_value(
            serde_json::json!({"code":"INVALID_COMMAND","text":text,"retryable":false}),
        )
        .unwrap(),
    );
    app.session.last_error = Some(text.into());
    let mut terminal = Terminal::new(TestBackend::new(120, 50)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    let public = app.session.error_payload.as_ref().unwrap().text.as_str();
    assert!(public.starts_with("The save destination's folder does not exist."));
    assert!(public.contains("/save out.md"));
    assert!(public.contains("Cost unknown:"));
    assert!(!public.contains("INTERNAL_BODY"));
}
