use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::{FakeRoom, RoomPort},
};
use std::time::Duration;
fn event(payload: EnvelopePayload, seq: i64) -> CommittedEnvelope {
    CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        content: payload,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: std::time::SystemTime::now().into(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
fn app(size: (u16, u16)) -> App {
    App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap())
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn reduce(app: &mut App, event: CommittedEnvelope) {
    app.session.reduce(
        FeedItem::Committed(event),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
}
#[test]
fn case_and_report_cards_receive_contextual_help_live_and_after_replay() {
    for size in [(80, 24), (120, 36)] {
        for replay in [false, true] {
            let mut app = app(size);
            let case = event(
                EnvelopePayload::CaseOpened(CaseOpened {
                    case_id: CaseId::new(),
                    judge_invocation_id: EventId::new(),
                    work_id: None,
                    judge_model: Text::new("fixture/judge").unwrap(),
                    material: CaseMaterial::Standalone {
                        messages: vec![],
                        question: Text::new("Which plan?").unwrap(),
                    },
                    debate_id: None,
                    contest_id: None,
                }),
                1,
            );
            let report = event(
                EnvelopePayload::ContestReport(ContestReport {
                    contest_id: ContestId::new(),
                    step_id: StepId::new(),
                    artifact_event_ids: vec![],
                    skipped_work_ids: vec![],
                    data: serde_json::json!({"summary":"Saved result"}),
                }),
                2,
            );
            if replay {
                app.session.snapshot.events = vec![case.clone(), report.clone()];
                app.session.restore(app.session.snapshot.clone());
            } else {
                reduce(&mut app, case.clone());
                reduce(&mut app, report.clone());
            }
            key(&mut app, KeyCode::F(6));
            key(&mut app, KeyCode::Up);
            assert_eq!(app.msg_focus, Some(report.base.id));
            assert_eq!(app.help_context(), squad_tui::help::HelpContext::Reports);
            key(&mut app, KeyCode::Char(' '));
            assert!(app.msg_selected.is_empty());
            key(&mut app, KeyCode::Enter);
            assert_eq!(
                app.help.as_ref().unwrap().display_context(),
                squad_tui::help::HelpContext::Reports
            );
            key(&mut app, KeyCode::Esc);
            key(&mut app, KeyCode::Up);
            assert_eq!(app.msg_focus, Some(case.base.id));
            assert_eq!(app.help_context(), squad_tui::help::HelpContext::Case);
            key(&mut app, KeyCode::Char(' '));
            assert!(app.msg_selected.is_empty());
            key(&mut app, KeyCode::Enter);
            assert_eq!(
                app.help.as_ref().unwrap().display_context(),
                squad_tui::help::HelpContext::Case
            );
            assert!(app.quotes.ids.is_empty());
        }
    }
}
#[tokio::test]
async fn arrow_focus_and_x_cancel_a_live_reply() {
    for size in [(80, 24), (120, 36)] {
        let room = FakeRoom::new();
        let mut feed = room.subscribe(None).unwrap();
        let mut app = app(size);
        let context = room.state().await.context;
        let request = squad_tui::validation::request(
            "@claude hello",
            &parser::SubmissionMeta::default(),
            &context,
            EventId::new(),
        )
        .unwrap();
        room.submit(request).await;
        squad_test_support::timeout(Duration::from_secs(2), "live reply", async {
            while !app.session.transcript.cards.values().any(|c| !c.complete) {
                let d = feed.recv().await.unwrap();
                app.session.reduce(
                    d.item,
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
            }
        })
        .await
        .unwrap();
        key(&mut app, KeyCode::F(6));
        key(&mut app, KeyCode::Up);
        assert!(app.notice.as_ref().unwrap().contains("x Stop"));
        key(&mut app, KeyCode::Char(' '));
        assert!(
            app.msg_selected.is_empty(),
            "live text cannot become a durable quote"
        );
        key(&mut app, KeyCode::Char('x'));
        let request = app.pending.take().expect("focused stop request");
        assert!(
            matches!(&request, Request::Stop { target: Some(nick), .. } if nick.as_str() == "claude")
        );
        room.submit(request).await;
        assert!(room.state().await.events.iter().any(|e| matches!(&e.content, EnvelopePayload::WorkState(w) if w.status == WorkStatus::Cancelled)));
    }
}

#[test]
fn case_rulings_remain_quotable() {
    for size in [(80, 24), (120, 36)] {
        let mut app = app(size);
        let mut ruling = event(
            EnvelopePayload::CaseRuling(CaseRuling {
                case_id: CaseId::new(),
                judge_invocation_id: EventId::new(),
                in_reply_to_event_id: EventId::new(),
                content: Text::new("Use the reversible plan").unwrap(),
                completed: CompletedGeneration {
                    generation: GenerationIdentity {
                        message_id: MessageId::new(),
                        work_id: WorkId::new(),
                        trigger_event_id: EventId::new(),
                        attempt: 1,
                    },
                    model: Text::new("fixture/judge").unwrap(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                },
            }),
            1,
        );
        ruling.base.sender = Actor::Judge;
        let id = ruling.base.id;
        reduce(&mut app, ruling);
        key(&mut app, KeyCode::F(6));
        key(&mut app, KeyCode::Up);
        assert_eq!(app.help_context(), squad_tui::help::HelpContext::Case);
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.quotes.ids, vec![id]);
        assert!(app.focus_input);
    }
}
