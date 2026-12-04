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
        let g = generation();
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
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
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
        let first_request = a.pending.take().unwrap();
        // The router allocates NEW IDs for a human retry (unlike retry-after).
        let store = squad_store::Store::open(":memory:").unwrap();
        let nick = Nick::new("claude").unwrap();
        let bindings = std::collections::BTreeMap::from([(
            "claude".into(),
            ExecutorBinding {
                model: Text::new("test/model").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]);
        let mut router = squad_core::router::Router::new(
            store.clone(),
            vec![nick.clone()],
            bindings,
            20_000_000,
        )
        .unwrap();
        // Seed ordinary work through admission, then report its failure.
        store.call(|db| { db.execute("INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]','2026-11-25T00:00:00Z')", [])?; Ok(()) }).unwrap();
        let meta = parser::SubmissionMeta::default();
        let parsed = parse("@claude retry", &meta, &router.parse_context().unwrap()).unwrap();
        router
            .process(
                Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap(),
                None,
            )
            .unwrap();
        // Match the existing failed card identity while retaining router-frozen work data.
        let source_id = a
            .session
            .snapshot
            .events
            .iter()
            .find(|e| matches!(&e.content, EnvelopePayload::WorkState(w) if w.work_id == g.work_id))
            .unwrap()
            .base
            .id;
        let seed_work = g.work_id;
        let seed_message = g.message_id;
        let failure_event = a
            .session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == source_id)
            .unwrap()
            .clone();
        store
            .commit(
                EventId::new(),
                "test".into(),
                "failed".into(),
                move |tx, group| {
                    tx.execute(
                        "UPDATE work SET work_id=?,message_id=?,status='failed'",
                        [seed_work.to_string(), seed_message.to_string()],
                    )?;
                    group.push(
                        tx,
                        ProducerEnvelope {
                            base: failure_event.base,
                            content: failure_event.content,
                        },
                    )?;
                    Ok(group.accepted(EventId::new()))
                },
            )
            .unwrap();
        let outcome = router.process(first_request, None).unwrap();
        a.acknowledge(outcome.result.clone());
        // Acknowledgement may reach the UI before its committed feed events.
        press(&mut a, Action::Retry);
        assert!(
            a.pending.is_none(),
            "ack before feed must not reopen retry eligibility"
        );
        for event in outcome.events {
            a.session.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut FxQueue::new(),
            );
        }
        let card = a.session.transcript.cards.values().next().unwrap();
        let new_work = card.work_id.unwrap();
        let new_message = card.id;
        assert_ne!(new_work, g.work_id);
        assert_eq!(card.text, "Retrying…");
        assert!(!a.session.can_retry(g.work_id));
        delta(
            &mut a.session,
            &g,
            1000,
            "late original token after supersession",
        );
        assert_eq!(a.session.transcript.cards.len(), 1);
        press(&mut a, Action::Retry);
        assert!(
            a.pending.is_none(),
            "second t after ack must not queue a billed request"
        );
        assert_eq!(
            store
                .call(|db| Ok(
                    db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?
                ))
                .unwrap(),
            2
        );
        let g = GenerationIdentity {
            work_id: new_work,
            message_id: new_message,
            attempt: 1,
            ..g
        };
        let g = if partial {
            status(&mut a.session, &g, WorkStatus::Failed);
            assert!(
                a.session.can_retry(g.work_id),
                "the replacement failure is retryable"
            );
            let event = a.session.snapshot.events.last().unwrap().clone();
            a.msg_focus = Some(event.base.id);
            press(&mut a, Action::Retry);
            assert!(
                a.pending.is_none(),
                "unprinted t cannot bypass the failure overlay"
            );
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                matches!(a.pending, Some(Request::Retry { work_id, .. }) if work_id == g.work_id)
            );
            store
                .commit(
                    EventId::new(),
                    "test".into(),
                    "retry failed".into(),
                    move |tx, group| {
                        tx.execute(
                            "UPDATE work SET status='failed' WHERE work_id=?",
                            [new_work.to_string()],
                        )?;
                        group.push(
                            tx,
                            ProducerEnvelope {
                                base: event.base,
                                content: event.content,
                            },
                        )?;
                        Ok(group.accepted(EventId::new()))
                    },
                )
                .unwrap();
            let outcome = router.process(a.pending.take().unwrap(), None).unwrap();
            for event in outcome.events {
                a.session.reduce(
                    FeedItem::Committed(event),
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
            }
            assert!(matches!(
                router.process(
                    Request::Retry {
                        request_id: EventId::new(),
                        work_id: new_work
                    },
                    None
                ),
                Err(squad_store::StoreError::Domain(
                    ErrorCode::INVALID_STATE_TRANSITION,
                    _
                ))
            ));
            let card = a.session.transcript.cards.values().next().unwrap();
            GenerationIdentity {
                work_id: card.work_id.unwrap(),
                message_id: card.id,
                ..g
            }
        } else {
            g
        };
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

#[test]
fn cancelled_and_contest_work_offer_supported_actions() {
    for contest in [false, true] {
        let mut a = app();
        let g = generation();
        if contest {
            delta(&mut a.session, &g, 0, "contest partial");
        }
        let mut failure = error(g.work_id, g.trigger_event_id);
        failure.contest_id = contest.then(ContestId::new);
        commit(
            &mut a.session,
            &g,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: g.work_id,
                trigger_event_id: g.trigger_event_id,
                target: Target::Member(Nick::new("claude").unwrap()),
                context_id: ContextId("main".into()),
                attempt: 1,
                status: if contest {
                    WorkStatus::Failed
                } else {
                    WorkStatus::Cancelled
                },
                error: contest.then_some(failure),
                debate_id: None,
                case_id: None,
                contest_id: contest.then(ContestId::new),
            }),
        );
        assert!(!a.session.can_retry(g.work_id));
        let card = a.session.transcript.cards.values().next().unwrap();
        assert!(!card.text.contains("t retry"));
        assert!(card.text.contains(if contest {
            "rerun the contest"
        } else {
            "send again: Up recalls it"
        }));
        a.msg_focus = a
            .session
            .snapshot
            .context
            .records
            .iter()
            .find(|r| r.message_id == Some(card.id))
            .map(|r| r.event_id);
        a.retry_focused();
        assert!(a.pending.is_none());
        if contest {
            assert_eq!(
                squad_tui::help::dead_end(&a),
                Some(squad_tui::help::DeadEnd::ContestFailure)
            );
        }
    }
}

#[test]
fn recovery_freshness_uses_sequence_even_when_uuid_order_is_reversed() {
    let mut a = app();
    let g = generation();
    let id = "01900000-0000-7fff-bfff-ffffffffffff".parse().unwrap();
    commit(
        &mut a.session,
        &g,
        EnvelopePayload::ContestState(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Forge,
            state_version: 1,
            status: Text::new("FAILED").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })),
    );
    assert_eq!(
        squad_tui::help::dead_end(&a),
        Some(squad_tui::help::DeadEnd::Failed)
    );
    let mut event = a.session.snapshot.events[0].clone();
    // Deliberately put the later event below the contest's UUID, at the same timestamp.
    event.base.id = "01900000-0000-7000-8000-000000000001".parse().unwrap();
    event.base.sender = Actor::Me;
    event.commit.seq = Cursor::new(2).unwrap();
    event.content = EnvelopePayload::UserMessage(UserMessage {
        input: UserMessageInput {
            tournament_entry_tokens: None,
            message_id: MessageId::new(),
            text: Text::new("@claude new question").unwrap(),
            quote: None,
            reply_to: None,
        },
        body: "new question".into(),
        resolved_quotes: vec![],
        debate_id: None,
        case_id: None,
        contest_id: None,
    });
    a.session.reduce(
        FeedItem::Committed(event),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    assert_ne!(
        squad_tui::help::dead_end(&a),
        Some(squad_tui::help::DeadEnd::Failed)
    );
}

#[test]
fn rejected_retry_releases_local_request_guard() {
    let mut a = app();
    let g = generation();
    status(&mut a.session, &g, WorkStatus::Failed);
    let request = squad_tui::actions::retry(g.work_id);
    let Request::Retry { request_id, .. } = request else {
        unreachable!()
    };
    a.queue(request);
    assert!(!a.session.can_retry(g.work_id));
    let snapshot = a.session.snapshot.clone();
    a.session.restore(snapshot);
    assert!(
        a.session.can_retry(g.work_id),
        "lag recovery rebuilds eligibility from committed work"
    );
    a.pending.take();
    a.acknowledge(RequestResult::Rejected {
        request_id,
        error: error(g.work_id, g.trigger_event_id),
    });
    assert!(a.session.can_retry(g.work_id));
}

#[test]
fn restore_clears_pending_retry_request_from_previous_projection() {
    let mut session = Session::default();
    let g = generation();
    status(&mut session, &g, WorkStatus::Failed);
    assert!(session.can_retry(g.work_id));
    session.begin_request(&Request::Retry {
        request_id: EventId::new(),
        work_id: g.work_id,
    });
    assert!(!session.can_retry(g.work_id));
    let snapshot = session.snapshot.clone();
    session.restore(snapshot);
    assert!(
        session.can_retry(g.work_id),
        "resync retained an unacknowledged stale retry request"
    );
}

fn key(a: &mut App, code: crossterm::event::KeyCode) {
    a.handle(
        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            code,
            crossterm::event::KeyModifiers::NONE,
        )),
        Duration::ZERO,
    );
}

#[test]
fn quote_moves_to_composer_and_followup_is_literal() {
    use crossterm::event::KeyCode::*;
    let mut a = app();
    complete(&mut a.session, &generation(), "a reply");
    key(&mut a, F(6));
    key(&mut a, Down);
    key(&mut a, Enter);
    key(&mut a, Enter);
    assert!(a.focus_input);
    assert_eq!(a.quotes.ids.len(), 1);
    assert!(a.notice.as_deref().unwrap().contains("type your follow-up"));
    for c in "why".chars() {
        key(&mut a, Char(c));
    }
    assert_eq!(a.input.text(), "why");
    assert!(a.pending.is_none());
}

#[test]
fn read_only_panels_own_keys_and_paste() {
    use crossterm::event::{Event, KeyCode::*};
    for panel in ["models", "debug", "settings", "actions", "confirm"] {
        let mut a = app();
        complete(&mut a.session, &generation(), "a reply");
        match panel {
            "models" => key(&mut a, F(8)),
            "debug" => key(&mut a, F(12)),
            "settings" => a.transient = Some("settings".into()),
            "confirm" => a
                .session
                .snapshot
                .preflights
                .push(PendingPreflight::Contest(ContestPreflight {
                    contest_id: ContestId::new(),
                    kind: ContestKind::Survey,
                    plan_id: PlanId::new(),
                    expires_at: "2026-11-30T00:00:00Z".parse().unwrap(),
                    estimate: DebateEstimate {
                        estimated_usd: 1.,
                        reserved_usd: 1.,
                        remaining_usd: 10.,
                        model_calls: 2,
                    },
                    participants: vec![],
                    confirmation_required: true,
                    warning: None,
                    settings: serde_json::json!({}),
                })),
            _ => {
                key(&mut a, F(6));
                key(&mut a, Down);
                key(&mut a, Enter);
            }
        }
        for c in "wht".chars() {
            key(&mut a, Char(c));
        }
        a.last_recipients = vec!["@claude".into()];
        a.handle(
            Event::Key(crossterm::event::KeyEvent::new(
                Char('r'),
                crossterm::event::KeyModifiers::CONTROL,
            )),
            Duration::ZERO,
        );
        a.handle(Event::Paste("hidden".into()), Duration::ZERO);
        assert_eq!(a.input.text(), "", "{panel}");
        assert!(a.pending.is_none(), "{panel}");
        key(&mut a, Char('q'));
        assert!(!a.quit);
        if panel == "confirm" {
            assert!(matches!(a.pending, Some(Request::ContestCancel { .. })));
        }
        assert!(!a.debug_open && !a.participant_details && a.transient.is_none() && !a.action_menu);
    }
}

#[test]
fn reply_actions_follow_eligibility_and_menu_explains_absence() {
    use crossterm::event::KeyCode::*;
    for (state, expected) in [
        (WorkStatus::Completed, "r Regen"),
        (WorkStatus::Failed, "t Retry"),
        (WorkStatus::Running, "x Stop"),
        (WorkStatus::Cancelled, ""),
    ] {
        let mut a = app();
        let g = generation();
        complete(&mut a.session, &g, "a reply");
        status(&mut a.session, &g, state.clone());
        key(&mut a, F(6));
        key(&mut a, Down);
        let notice = a.notice.as_deref().unwrap();
        for hint in ["r Regen", "t Retry", "x Stop"] {
            assert_eq!(
                notice.contains(hint),
                hint == expected,
                "{state:?}: {notice}"
            );
        }
        key(&mut a, Enter);
        let menu = a.notice.as_deref().unwrap();
        assert!(menu.contains(if state == WorkStatus::Failed {
            "t Retry"
        } else {
            "Retry — only for failed replies"
        }));
        assert!(menu.contains(if state == WorkStatus::Completed {
            "r Regen"
        } else {
            "Regenerate — only for completed ordinary replies"
        }));
        assert!(menu.contains(if state == WorkStatus::Running {
            "x Stop"
        } else {
            "Stop — only for running replies"
        }));
    }
}

#[test]
fn control_keys_redraw_and_explain_suspend() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let mut a = app();
    for c in ['l', 'z'] {
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
    }
    assert!(a.redraw && a.dirty);
    assert!(a.notice.unwrap().contains("Ctrl+C"));
    assert!(squad_tui::terminal::mouse_capture_enabled(None));
    assert!(!squad_tui::terminal::mouse_capture_enabled(Some("off")));
}

#[test]
fn mouse_click_focuses_composer_and_selects_visible_reply() {
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut a = app();
    let g = generation();
    complete(&mut a.session, &g, "click target");
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 36)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let click = |a: &mut App, column, row| {
        a.handle(
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            }),
            Duration::ZERO,
        )
    };
    let r = a.composed.viewport;
    click(&mut a, r.x, r.y);
    assert!(!a.focus_input);
    assert_eq!(
        a.session
            .snapshot
            .context
            .record(a.msg_focus.unwrap())
            .unwrap()
            .message_id,
        Some(g.message_id)
    );
    let r = a.input_area;
    click(&mut a, r.x, r.y);
    assert!(a.focus_input);
}

#[test]
fn provider_help_requires_retryable_work() {
    for failed in [false, true] {
        let mut a = app();
        let g = generation();
        if failed {
            status(&mut a.session, &g, WorkStatus::Failed);
        }
        let mut e = error(g.work_id, g.trigger_event_id);
        e.provider_status = Some(500);
        if !failed {
            e.work_id = None;
        }
        a.session.error_payload = Some(e);
        let d = squad_tui::help::dead_end(&a).unwrap();
        let text = squad_tui::help::recovery_message(&a, d);
        assert_eq!(text.contains("then t"), failed, "{text}");
    }
}

#[test]
fn recipient_recall_from_transcript_focuses_composer() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let mut a = app();
    a.focus_input = false;
    a.last_recipients = vec!["@claude".into()];
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(a.focus_input);
    assert_eq!(a.input.text(), "@claude ");
    key(&mut a, KeyCode::Char('w'));
    assert_eq!(a.input.text(), "@claude w");
}

#[test]
fn focused_actions_refresh_after_work_finishes_without_idle_redraws() {
    use crossterm::event::KeyCode::*;
    let mut a = app();
    a.tips_enabled = false;
    let g = generation();
    complete(&mut a.session, &g, "a reply");
    status(&mut a.session, &g, WorkStatus::Running);
    key(&mut a, F(6));
    key(&mut a, Down);
    assert!(a.notice.as_deref().unwrap().contains("x Stop"));
    status(&mut a.session, &g, WorkStatus::Completed);
    a.expire(Duration::ZERO);
    assert!(a.notice.as_deref().unwrap().contains("r Regen"));
    assert!(!a.notice.as_deref().unwrap().contains("x Stop"));
    a.dirty = false;
    a.expire(Duration::ZERO);
    assert!(!a.dirty);
}

#[test]
fn rate_limit_card_teaches_retry_once() {
    let text = failed_card_text("PROVIDER_ERROR", Some(429), false);
    assert_eq!(
        text.matches("F6, then ↑/↓ to this reply, then t").count(),
        1,
        "{text}"
    );
}

const RETRY_STEPS: &str = "F6, then ↑/↓ to this reply, then t";

fn failed_card_text(code: &str, status_code: Option<u16>, retry_pending: bool) -> String {
    outcome_card_text(code, status_code, retry_pending, WorkStatus::Failed)
}

fn outcome_card_text(
    code: &str,
    status_code: Option<u16>,
    retry_pending: bool,
    outcome: WorkStatus,
) -> String {
    let mut a = app();
    let g = generation();
    if retry_pending {
        a.session.begin_request(&Request::Retry {
            request_id: EventId::new(),
            work_id: g.work_id,
        });
    }
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code": code, "text": "fixture failure", "retryable": true,
        "workId": g.work_id, "relatedEventId": g.trigger_event_id,
        "providerStatus": status_code
    }))
    .unwrap();
    commit(
        &mut a.session,
        &g,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: g.work_id,
            trigger_event_id: g.trigger_event_id,
            target: Target::Member(Nick::new("claude").unwrap()),
            context_id: ContextId("main".into()),
            attempt: g.attempt,
            status: outcome,
            error: Some(error),
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
    a.session
        .transcript
        .cards
        .values()
        .find(|c| c.work_id == Some(g.work_id))
        .unwrap_or_else(|| panic!("{code}: no failed card"))
        .text
        .clone()
}

#[test]
fn every_failure_class_teaches_retry_exactly_once_when_a_reply_can_be_retried() {
    let classes: [(&str, Option<u16>); 12] = [
        ("PROVIDER_ERROR", Some(401)),
        ("CREDENTIALS_MISSING", None),
        ("PROVIDER_ERROR", Some(429)),
        ("RATE_LIMITED", None),
        ("PROVIDER_TIMEOUT", None),
        ("MODE_INVALID_OUTPUT", None),
        ("COST_UNKNOWN", None),
        ("DAILY_MAX_REACHED", None),
        ("INTERNAL_ERROR", None),
        ("STORAGE_LIMIT", None),
        ("INVALID_COMMAND", None),
        ("UNKNOWN_RECIPIENT", None),
    ];
    for (code, status_code) in classes {
        let text = failed_card_text(code, status_code, false);
        assert_eq!(
            text.matches(RETRY_STEPS).count(),
            1,
            "{code} {status_code:?}: {text}"
        );
        assert!(
            !text.to_lowercase().contains("contest"),
            "{code} {status_code:?} is an ordinary reply and must not mention a contest: {text}"
        );
    }
}

#[test]
fn no_failure_class_teaches_retry_when_a_retry_is_already_pending() {
    for (code, status_code) in [
        ("PROVIDER_ERROR", Some(401)),
        ("PROVIDER_ERROR", Some(429)),
        ("MODE_INVALID_OUTPUT", None),
        ("INTERNAL_ERROR", None),
    ] {
        let text = failed_card_text(code, status_code, true);
        assert!(!text.contains(RETRY_STEPS), "{code}: {text}");
        assert!(!text.to_lowercase().contains("contest"), "{code}: {text}");
        assert!(text.contains("fixture failure"), "{code}: {text}");
    }
}

#[test]
fn cancelled_work_never_teaches_the_failed_reply_retry_steps() {
    for (code, status_code) in [
        ("PROVIDER_ERROR", Some(401)),
        ("PROVIDER_ERROR", Some(429)),
        ("INTERNAL_ERROR", None),
    ] {
        let text = outcome_card_text(code, status_code, false, WorkStatus::Cancelled);
        assert!(!text.contains(RETRY_STEPS), "{code}: {text}");
        assert!(text.contains("send again: Up recalls it"), "{code}: {text}");
    }
}

#[test]
fn contest_work_waits_while_running_and_only_suggests_rerun_after_it_ends() {
    for (code, status_code) in [
        ("PROVIDER_ERROR", Some(401)),
        ("PROVIDER_ERROR", Some(429)),
        ("MODE_INVALID_OUTPUT", None),
        ("INTERNAL_ERROR", None),
    ] {
        let mut a = app();
        let g = generation();
        let error: ErrorPayload = serde_json::from_value(serde_json::json!({
            "code": code, "text": "fixture failure", "retryable": true,
            "workId": g.work_id, "relatedEventId": g.trigger_event_id,
            "providerStatus": status_code
        }))
        .unwrap();
        let contest = ContestId::new();
        commit(
            &mut a.session,
            &g,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: g.work_id,
                trigger_event_id: g.trigger_event_id,
                target: Target::Member(Nick::new("claude").unwrap()),
                context_id: ContextId("main".into()),
                attempt: g.attempt,
                status: WorkStatus::Failed,
                error: Some(error),
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
        );
        assert!(!a.session.can_retry(g.work_id), "{code}");
        assert_eq!(a.session.retry_next_action(g.work_id), "rerun the contest");
        a.session.snapshot.context.active_contest =
            Some(ContestState::Generic(GenericContestState {
                contest_id: contest,
                kind: ContestKind::Rank,
                state_version: 1,
                status: "RUNNING".parse().unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }));
        assert_eq!(
            a.session.retry_next_action(g.work_id),
            "the contest continues; wait, or /stop to end it"
        );
        a.session.snapshot.context.active_contest =
            Some(ContestState::Generic(GenericContestState {
                contest_id: contest,
                kind: ContestKind::Rank,
                state_version: 2,
                status: "FAILED".parse().unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }));
        assert_eq!(a.session.retry_next_action(g.work_id), "rerun the contest");

        assert!(
            a.session
                .transcript
                .cards
                .values()
                .all(|c| !c.text.contains(RETRY_STEPS)),
            "{code}"
        );
    }
}
