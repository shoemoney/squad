#[path = "support/human_price.rs"]
mod human_price;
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
            a.key_repair_available = true;
            let g = generation();
            status(&mut a.session, &g, WorkStatus::Failed);
            let mut e = error(g.work_id, g.trigger_event_id);
            e.provider_status = Some(http);
            a.session.error_payload = Some(e);
            a.expire(Duration::ZERO);
            let d = squad_tui::recovery::decision(&a).expect("failure choices");
            assert_eq!(d.options.len(), 4);
            if http == 401 {
                assert!(d.options[1].selected);
            } else {
                assert!(
                    d.options
                        .iter()
                        .any(|option| option.selected && option.action == RecoveryAction::Cancel),
                    "an unquoted retry needs its printed key"
                );
            }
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
                    human_price::contains(
                        text,
                        &cost.map_or_else(
                            || "charged: unknown".to_owned(),
                            |c| if c == 0. {
                                "charged: $0.00".to_owned()
                            } else {
                                "charged: $0.01".to_owned()
                            }
                        )
                    ),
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
                    "F7 details",
                    "Esc leave",
                ] {
                    assert!(visible.contains(label), "{visible}");
                }
            }
        }
    }
}

#[test]
fn selected_retry_still_requires_provider_start_admission() {
    for size in [(80, 24), (120, 36)] {
        let store = squad_store::Store::open(":memory:").unwrap();
        let nick = Nick::new("claude").unwrap();
        let mut router = squad_core::router::Router::new(
            store.clone(),
            vec![nick.clone()],
            std::collections::BTreeMap::from([(
                "claude".into(),
                ExecutorBinding {
                    model: Text::new("test/model").unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )]),
            0,
        )
        .unwrap();
        store.call(|db|{db.execute("INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"1\",\"completion\":\"1\"}','[]','2026-11-25T00:00:00Z')",[])?;Ok(())}).unwrap();
        let meta = parser::SubmissionMeta::default();
        let parsed = parse("@claude retry", &meta, &router.parse_context().unwrap()).unwrap();
        router
            .process(
                Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap(),
                None,
            )
            .unwrap();
        let (work, message, trigger): (String, String, String) = store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT work_id,message_id,trigger_event_id FROM work LIMIT 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?)
            })
            .unwrap();
        store
            .call(|db| {
                db.execute("UPDATE work SET status='failed',attempt=1", [])?;
                Ok(())
            })
            .unwrap();
        let g = GenerationIdentity {
            work_id: work.parse().unwrap(),
            message_id: message.parse().unwrap(),
            trigger_event_id: trigger.parse().unwrap(),
            attempt: 1,
        };
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        status(&mut a.session, &g, WorkStatus::Failed);
        a.session.error_payload.as_mut().unwrap().provider_status = Some(500);
        a.handle(
            crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('r'),
                crossterm::event::KeyModifiers::NONE,
            )),
            Duration::ZERO,
        );
        let request = a.pending.take().expect("explicit Retry choice");
        assert!(matches!(request,Request::Retry{work_id,..} if work_id==g.work_id));
        router.process(request, None).unwrap();
        let replacement: String = store
            .call(|db| {
                Ok(
                    db.query_row("SELECT replacement_work_id FROM superseded", [], |r| {
                        r.get(0)
                    })?,
                )
            })
            .unwrap();
        let replacement: WorkId = replacement.parse().unwrap();
        let owner = ExecutorKey::Member(nick);
        let claimed = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                    work_id: replacement,
                })),
                Some(owner.clone()),
            )
            .unwrap();
        let RequestResult::Internal(InternalResult::Claimed(grant)) = claimed.result else {
            panic!("claim")
        };
        store
            .call(|db| {
                db.execute(
                    "UPDATE catalog SET pricing_json='{\"prompt\":\"1\",\"completion\":\"1\"}'",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let started = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
                    work_id: replacement,
                    attempt: grant.work.attempt,
                    fence: grant.fence,
                    input_tokens: Some(10),
                })),
                Some(owner),
            )
            .unwrap();
        assert!(
            matches!(&started.result,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED),
            "{:?}",
            started.result
        );
        let attempts: i64 = store
            .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?))
            .unwrap();
        assert_eq!(attempts, 0, "no provider attempt above the limit");
    }
}

#[test]
fn debate_count_refusal_requires_two_explicit_existing_members() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.session.snapshot.context.roster = ["alice", "bob", "carol"]
            .into_iter()
            .map(|n| Nick::new(n).unwrap())
            .collect();
        a.input
            .restore_submission("$debate Compare `@carol` safely");
        a.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"INVALID_COMMAND","text":"$debate requires exactly two distinct debaters.","retryable":false})).unwrap());
        let press = |a: &mut App, key| {
            a.handle(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                Duration::ZERO,
            )
        };
        press(&mut a, KeyCode::Enter);
        assert!(a.debate_repair.is_some(), "open exactly-two picker");
        assert!(a.debate_repair.as_ref().unwrap().selected.is_empty());
        press(&mut a, KeyCode::F(1));
        assert_eq!(
            a.help.as_ref().unwrap().display_context(),
            squad_tui::help::HelpContext::DebateMembers
        );
        press(&mut a, KeyCode::Esc);
        assert!(a.debate_repair.as_ref().unwrap().selected.is_empty());
        press(&mut a, KeyCode::Down);
        press(&mut a, KeyCode::Char(' '));
        press(&mut a, KeyCode::Down);
        press(&mut a, KeyCode::Char(' '));
        press(&mut a, KeyCode::Down);
        press(&mut a, KeyCode::Char(' '));
        assert_eq!(
            a.debate_repair.as_ref().unwrap().selected.len(),
            2,
            "a third member cannot silently replace a chosen member"
        );
        press(&mut a, KeyCode::Down);
        press(&mut a, KeyCode::Enter);
        assert!(a.debate_repair.is_none());
        assert!(a.input.text().contains("@alice @bob"));
        assert!(
            a.input.text().contains("`@carol`"),
            "protected source text is preserved"
        );
        assert!(a.pending.is_none());
        let parsed = parse(
            a.input.text(),
            &parser::SubmissionMeta::default(),
            &a.session.snapshot.context,
        )
        .unwrap();
        assert!(matches!(parsed, parser::ParsedInput::Debate { .. }));
    }
}

#[test]
fn unavailable_key_repair_is_never_recommended() {
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        let g = generation();
        status(&mut a.session, &g, WorkStatus::Failed);
        a.session.error_payload.as_mut().unwrap().retryable = false;
        a.expire(Duration::ZERO);
        let decision = squad_tui::recovery::decision(&a).unwrap();
        assert!(decision.options[3].selected);
        for (i, option) in decision.options.iter().enumerate() {
            if option.label.contains("recommended") {
                assert!(decision.details["disabled"].get(i.to_string()).is_none());
            }
        }
    }
}

async fn drive_loop(
    a: &mut App,
    room: std::sync::Arc<squad_tui::session::FakeRoom>,
    size: (u16, u16),
    key: crossterm::event::KeyCode,
) {
    use crossterm::event::{Event, KeyEvent, KeyModifiers};
    use squad_tui::session::RoomPort;
    let state = room
        .state()
        .await
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::WorkState(s) => Some(s.clone()),
            _ => None,
        });
    let feed = room.clone();
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(40)).await;
        if let Some(state) = state {
            feed.commit(Actor::System, EnvelopePayload::WorkState(state));
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
        tx.send(Ok(Event::Key(KeyEvent::new(key, KeyModifiers::NONE))))
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(700)).await;
    });
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(10),
        "ordinary recovery app loop",
        squad_tui::event_loop::run_with(
            a,
            room,
            &mut terminal,
            &mut rx,
            &mut Vec::new(),
            None,
            std::future::pending(),
        ),
    )
    .await
    .unwrap()
    .unwrap();
}
fn failed_room(g: &GenerationIdentity, http: u16) -> std::sync::Arc<squad_tui::session::FakeRoom> {
    let room = std::sync::Arc::new(squad_tui::session::FakeRoom::new());
    let mut session = Session::default();
    let input=serde_json::from_value(serde_json::json!({"messageId":MessageId::new(),"text":"@claude question","body":"question","resolvedQuotes":[]})).unwrap();
    commit(&mut session, g, EnvelopePayload::UserMessage(input));
    complete(&mut session, g, "saved partial reply");
    status(&mut session, g, WorkStatus::Failed);
    if let EnvelopePayload::WorkState(state) =
        &mut session.snapshot.events.last_mut().unwrap().content
    {
        state.error.as_mut().unwrap().provider_status = Some(http);
        state.error.as_mut().unwrap().retryable = http == 500;
    }
    for event in session.snapshot.events {
        room.emit(FeedItem::Committed(event));
    }
    room
}
#[tokio::test]
async fn real_app_loop_500_retry_succeeds_and_escape_keeps_work() {
    use crossterm::event::KeyCode;
    for size in [(80, 24), (120, 36)] {
        for key in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('r')] {
            let g = generation();
            let room = failed_room(&g, 500);
            let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            drive_loop(&mut a, room, size, key).await;
            assert!(a.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.completed.generation.work_id==g.work_id && m.content=="saved partial reply")));
            let succeeded=a.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.content.contains("Regenerated local demo reply.")));
            assert_eq!(
                succeeded,
                key == KeyCode::Char('r'),
                "{size:?} {key:?}, error {:?}, notice {:?}, guided {:?}, pending {:?}",
                a.session.error_payload,
                a.notice,
                a.guided.screen,
                a.pending
            );
        }
    }
}
#[tokio::test]
async fn real_app_loop_401_key_handoff_returns_to_same_work_then_retry_succeeds() {
    use crossterm::event::KeyCode;
    for size in [(80, 24), (120, 36)] {
        let g = generation();
        let room = failed_room(&g, 401);
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.key_repair_available = true;
        drive_loop(&mut a, room.clone(), size, KeyCode::Enter).await;
        let mut draft = squad_tui::room_adapter::RoomDraft::capture(&a);
        assert!(
            draft.ordinary_repair.is_some(),
            "host receives key repair: error {:?}, notice {:?}, guided {:?}, pending {:?}",
            a.session.error_payload,
            a.notice,
            a.guided.screen,
            a.pending
        );
        let repair = draft.ordinary_repair.as_ref().unwrap();
        assert_eq!(repair.error.work_id, Some(g.work_id));
        assert!(repair.change_key);
        assert_eq!(repair.member.as_str(), "claude");
        assert!(a.pending.is_none(), "opening the host sends no generation");
        // The host's checked-key authorization is a new durable state for this work.
        let mut state = a
            .session
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(|e| match &e.content {
                EnvelopePayload::WorkState(s) if s.work_id == g.work_id => Some(s.clone()),
                _ => None,
            })
            .unwrap();
        state.error.as_mut().unwrap().retryable = true;
        state.error.as_mut().unwrap().recovery = Some(RecoveryDecision {
            options: Vec::new(),
            details: serde_json::json!({"keyRepaired":true}),
        });
        room.commit(Actor::System, EnvelopePayload::WorkState(state));
        let mut resumed = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        draft.ordinary_repair.as_mut().unwrap().applied = true;
        resumed.key_repair_available = true;
        draft.restore(&mut resumed);
        drive_loop(&mut resumed, room, size, KeyCode::Char('r')).await;
        assert!(resumed.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.content.contains("Regenerated local demo reply."))));
    }
}

#[tokio::test]
async fn real_app_loop_model_choice_is_bound_to_the_failed_seat_and_sends_nothing() {
    use crossterm::event::KeyCode;
    for size in [(80, 24), (120, 36)] {
        let g = generation();
        let room = failed_room(&g, 500);
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.key_repair_available = true;
        drive_loop(&mut a, room, size, KeyCode::Char('m')).await;
        let draft = squad_tui::room_adapter::RoomDraft::capture(&a);
        let repair = draft.ordinary_repair.unwrap();
        assert_eq!(repair.member.as_str(), "claude");
        assert_eq!(repair.error.work_id, Some(g.work_id));
        assert!(!repair.change_key);
        assert!(!repair.applied);
        assert!(a.pending.is_none());
        assert!(!a.session.snapshot.events.iter().any(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.content.contains("Regenerated local demo reply."))));
    }
}

#[test]
fn replacement_key_screen_has_its_own_actions_and_help_at_both_sizes() {
    for (width, height) in [(80, 24), (120, 36)] {
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        let theme = squad_tui::theme::Theme::with_mode(
            squad_tui::fx::ColorTier::NoColor,
            squad_tui::fx::ThemeMode::Mono,
        );
        squad_tui::recovery::key_repair::render(
            &theme,
            area,
            &mut buffer,
            8,
            "Input and partial output kept; charged: unknown",
            false,
        );
        let visible = buffer
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        for label in [
            "Check key (recommended)",
            "Back to the failed reply",
            "charged: unknown",
            "no key file is written",
        ] {
            assert!(visible.contains(label), "{visible}");
        }
        assert!(!visible.contains("Quit setup"));
        let topic = squad_tui::help::topic(squad_tui::help::HelpContext::ReplyKey);
        assert!(
            topic
                .keys
                .iter()
                .any(|(key, action)| *key == "Esc" && action.contains("failed reply"))
        );
    }
}

#[test]
fn patch_recovery_stays_with_its_saved_result_instead_of_ordinary_reply_choices() {
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        let g = generation();
        let mut failure = error(g.work_id, g.trigger_event_id);
        failure.recovery = Some(RecoveryDecision {
            options: Vec::new(),
            details: serde_json::json!({"patchFailedModel":"test/model"}),
        });
        commit(
            &mut a.session,
            &g,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: g.work_id,
                trigger_event_id: g.trigger_event_id,
                target: Target::Member(Nick::new("claude").unwrap()),
                context_id: ContextId("followup:saved-plan:claude".into()),
                attempt: 1,
                status: WorkStatus::Failed,
                error: Some(failure),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        a.expire(Duration::ZERO);
        assert!(squad_tui::recovery::decision(&a).is_none());
        assert_eq!(
            a.session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .details["patchFailedModel"],
            "test/model"
        );
    }
}

#[test]
fn transient_partial_reply_survives_the_host_handoff_without_claiming_it_was_saved() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.key_repair_available = true;
        let g = generation();
        delta(&mut a.session, &g, 0, "unsaved partial tokens");
        a.session.transcript.flush(Duration::from_secs(1));
        status(&mut a.session, &g, WorkStatus::Failed);
        let snapshot = a.session.snapshot.clone();
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let draft = squad_tui::room_adapter::RoomDraft::capture(&a);
        assert!(
            draft
                .ordinary_repair
                .as_ref()
                .unwrap()
                .visible_reply
                .as_ref()
                .unwrap()
                .contains("unsaved partial tokens")
        );
        let mut resumed = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        draft.restore(&mut resumed);
        resumed.session.restore(snapshot);
        resumed.expire(Duration::ZERO);
        assert!(
            resumed
                .session
                .transcript
                .cards
                .values()
                .any(|c| c.text.contains("unsaved partial tokens"))
        );
        let receipt = squad_tui::recovery::decision(&resumed).unwrap().details["accounting"]
            .as_str()
            .unwrap();
        assert!(receipt.contains("Partial output saved: no"), "{receipt}");
    }
}

#[test]
fn large_debate_picker_keeps_back_review_and_exit_visible_at_both_sizes() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.session.snapshot.context.roster = (0..30)
            .map(|i| Nick::new(&format!("member{i}")).unwrap())
            .collect();
        a.input.restore_submission("$debate compare options");
        a.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"INVALID_COMMAND","text":"$debate requires exactly two distinct debaters.","retryable":false})).unwrap());
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        for _ in 0..31 {
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
                Duration::ZERO,
            );
        }
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|frame| squad_tui::recovery::render(&a, frame))
            .unwrap();
        let visible = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        for label in [
            "Back (recommended)",
            "Use selected two",
            "F1 help",
            "Esc back",
        ] {
            assert!(visible.contains(label), "{visible}");
        }
        assert!(a.pending.is_none());
    }
}

#[test]
fn replacement_key_help_never_accepts_private_paste_at_both_sizes() {
    for size in [(80, 24), (120, 36)] {
        let mut help =
            squad_tui::widgets::help::HelpState::read_only(squad_tui::help::HelpContext::ReplyKey);
        help.paste("fixture-private-credential-without-standard-prefix");
        assert!(
            help.filter.is_empty(),
            "replacement-key help must be private"
        );
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&help, f.area(), f.buffer_mut()))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(!text.contains("fixture-private-credential"));
    }
}

#[test]
fn ordinary_overlay_ignores_unprinted_transcript_retry_key() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend};
    for size in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        app.guided.screen = None;
        let g = generation();
        status(&mut app.session, &g, WorkStatus::Failed);
        app.expire(Duration::ZERO);
        app.focus_input = false;
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let frame = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(frame.contains("r. Retry"), "{frame}");
        assert_eq!(frame.matches("(recommended)").count(), 1, "{frame}");
        let before = squad_tui::recovery::decision(&app).unwrap().clone();
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert_eq!(squad_tui::recovery::decision(&app), Some(&before));
        assert!(app.pending.is_none());
    }
}
