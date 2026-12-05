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
        store.call(|db|{db.execute("INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]','2026-11-25T00:00:00Z')",[])?;Ok(())}).unwrap();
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
            matches!(&started.result,RequestResult::Rejected{error,..} if error.code == ErrorCode::INVALID_STATE_TRANSITION
                && error.text.as_str().contains("selected as free")),
            "{:?}",
            started.result
        );
        let attempts: i64 = store
            .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?))
            .unwrap();
        assert_eq!(
            attempts, 0,
            "a free retry has no provider attempt after a paid reprice"
        );
    }
}

#[test]
fn same_class_retry_reaches_daily_max_with_zero_starts_and_no_hold() {
    for size in [(80, 24), (120, 36)] {
        let store = squad_store::Store::open(":memory:").unwrap();
        let nick = Nick::new("claude").unwrap();
        let daily_max = 0i64;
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
            daily_max,
        )
        .unwrap();
        // Paid catalog so the retry stays in the paid class.
        store
            .call(|db| {
                db.execute(
                    "INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"1\",\"completion\":\"1\"}','[]','2026-11-25T00:00:00Z')",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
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
        assert!(matches!(request, Request::Retry { work_id, .. } if work_id == g.work_id));
        router.process(request, None).unwrap();
        let replacement: String = store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT replacement_work_id FROM superseded",
                    [],
                    |r| r.get(0),
                )?)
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
            panic!("claim: {:?}", claimed.result);
        };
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
            matches!(
                &started.result,
                RequestResult::Rejected { error, .. } if error.code == ErrorCode::DAILY_MAX_REACHED
            ),
            "{:?}",
            started.result
        );
        let attempts: i64 = store
            .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?))
            .unwrap();
        assert_eq!(attempts, 0, "daily cap refusal leaves zero provider starts");
        let (spent, reserved, holds): (i64, i64, i64) = store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT COALESCE(SUM(spent_micros),0), COALESCE(SUM(reserved_micros),0), COALESCE((SELECT COUNT(*) FROM reservations),0) FROM spend_daily",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?)
            })
            .unwrap();
        assert_eq!(spent, 0, "daily spend unchanged");
        assert_eq!(reserved, 0, "no hold reserved after cap refusal");
        assert_eq!(holds, 0, "no reservation created after cap refusal");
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
