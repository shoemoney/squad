use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
};
use std::time::Duration;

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
    let mut base = base(g);
    if matches!(content, EnvelopePayload::UserMessage(_)) {
        base.id = g.trigger_event_id;
    }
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
fn ordinary_failures_have_work_bound_choices_without_sending() {
    for size in [(80, 24), (120, 36)] {
        for http in [401, 500] {
            let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            let g = generation();
            status(&mut a.session, &g, WorkStatus::Failed);
            let mut e = error(g.work_id, g.trigger_event_id);
            e.provider_status = Some(http);
            a.session.error_payload = Some(e);
            a.expire(Duration::ZERO);
            let d = squad_tui::recovery::decision(&a).expect("failure choices");
            assert_eq!(d.options.len(), 4);
            assert!(d.options[if http == 401 { 1 } else { 0 }].selected);
            assert!(
                d.options
                    .iter()
                    .any(|o| o.selected && o.label.contains("recommended"))
            );
            assert_eq!(d.details["ordinaryWork"], g.work_id.to_string());
            assert!(a.pending.is_none());
            a.handle(
                crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Esc,
                    crossterm::event::KeyModifiers::NONE,
                )),
                Duration::ZERO,
            );
            assert!(squad_tui::recovery::decision(&a).is_none());
            assert!(a.pending.is_none());
        }
    }
}

#[test]
fn ledger_receipts_and_saved_partial_output_are_explicit_at_both_sizes() {
    for size in [(80, 24), (120, 36)] {
        for cost in [Some(0.0), Some(0.012345), None] {
            for partial in [false, true] {
                let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
                let g = generation();
                let input=serde_json::from_value(serde_json::json!({"messageId":MessageId::new(),"text":"@claude question","body":"question","resolvedQuotes":[]})).unwrap();
                commit(&mut a.session, &g, EnvelopePayload::UserMessage(input));
                if partial {
                    complete(&mut a.session, &g, "retained partial reply");
                } else {
                    delta(&mut a.session, &g, 0, "");
                }
                status(&mut a.session, &g, WorkStatus::Failed);
                commit(
                    &mut a.session,
                    &g,
                    EnvelopePayload::UsageRecord(UsageRecord {
                        provider_metadata: Default::default(),
                        work_id: g.work_id,
                        attempt: 1,
                        target: Target::Member(Nick::new("claude").unwrap()),
                        context_id: ContextId("main".into()),
                        provider_request_id: None,
                        model: Text::new("test/model").unwrap(),
                        started_at: std::time::SystemTime::now().into(),
                        ended_at: cost.map(|_| std::time::SystemTime::now().into()),
                        outcome: if cost.is_some() {
                            UsageOutcome::Failed
                        } else {
                            UsageOutcome::Unknown
                        },
                        usage: Some(Usage {
                            input_tokens: 1,
                            output_tokens: 1,
                            cost_usd: cost,
                        }),
                        estimated_cost_usd: Some(0.5),
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                        response_model: None,
                        day: "2026-12-04".into(),
                    }),
                );
                a.expire(Duration::ZERO);
                let d = squad_tui::recovery::decision(&a).unwrap();
                let text = d.details["accounting"].as_str().unwrap();
                assert!(
                    text.contains(&cost.map_or_else(
                        || "charged: unknown".into(),
                        |c| format!("charged: ${c:.6}")
                    )),
                    "{text}"
                );
                assert!(text.contains("Input saved: yes"), "{text}");
                assert!(
                    text.contains(if partial {
                        "Partial output saved: yes"
                    } else {
                        "Partial output saved: no"
                    }),
                    "{text}"
                );
                let mut terminal =
                    ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1))
                        .unwrap();
                terminal
                    .draw(|frame| squad_tui::recovery::render(&a, frame))
                    .unwrap();
                let visible = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                for label in [
                    "Retry",
                    "Change key",
                    "Choose another model",
                    "Leave",
                    "charged:",
                ] {
                    assert!(visible.contains(label), "{visible}");
                }
            }
        }
    }
}
