use ratatui::{Terminal, backend::TestBackend};
use squad_tui::{
    app::App,
    event_loop::{self, FRAME_PERIOD, frame_deadline},
    fx::TerminalCaps,
    session::FakeRoom,
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;
#[test]
fn frame_scheduler_caps_every_source_and_disarms_idle() {
    assert_eq!(
        frame_deadline(Duration::ZERO, None, false, None, None),
        None
    );
    assert_eq!(
        frame_deadline(Duration::ZERO, Some(Duration::ZERO), true, None, None),
        Some(FRAME_PERIOD)
    );
    assert_eq!(
        frame_deadline(
            Duration::ZERO,
            None,
            false,
            Some(Duration::from_millis(50)),
            None
        ),
        Some(Duration::from_millis(50))
    );
    assert_eq!(
        frame_deadline(
            Duration::from_secs(5),
            Some(Duration::ZERO),
            false,
            None,
            None
        ),
        None
    );
}
#[tokio::test]
async fn idle_room_draws_once_and_stays_disarmed_for_five_seconds() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.composed.started = true; // This test starts after the startup reveal.
    let room = Arc::new(FakeRoom::new());
    let (tx, mut rx) = mpsc::channel(8);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        drop(tx);
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "event_loop_shell event loop exits after fixture input closes",
        event_loop::run(&mut app, room, &mut terminal, &mut rx),
    )
    .await
    .expect("event loop completion")
    .unwrap();
    assert_eq!(app.draws, 1);
}
#[tokio::test]
async fn ready_input_precedes_initial_draw() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let (tx, mut rx) = mpsc::channel(8);
    drop(tx);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "event_loop_shell event loop exits after fixture input closes",
        event_loop::run(&mut app, Arc::new(FakeRoom::new()), &mut terminal, &mut rx),
    )
    .await
    .expect("event loop completion")
    .unwrap();
    assert_eq!(app.draws, 0);
}

#[tokio::test]
async fn sustained_feed_draws_between_bounded_batches_and_quit_stays_responsive() {
    use squad_protocol::*;
    let room = Arc::new(FakeRoom::new());
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24)).unwrap(),
    );
    let sender = room.clone();
    let (tx, mut rx) = mpsc::channel(8);
    let producer = tokio::spawn(async move {
        let item = FeedItem::Presence(ProducerEnvelope {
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
            content: EnvelopePayload::Presence(Presence {
                nick: Nick::new("claude").unwrap(),
                status: PresenceStatus::Idle,
                work_id: None,
                queue_depth: 0,
                error_code: None,
                observed_at: std::time::SystemTime::now().into(),
            }),
        });
        for _ in 0..30 {
            for _ in 0..512 {
                sender.emit(item.clone());
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        drop(tx);
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "event_loop_shell event loop exits after fixture input closes",
        event_loop::run(&mut app, room, &mut terminal, &mut rx),
    )
    .await
    .expect("event loop completion")
    .unwrap();
    producer.await.unwrap();
    assert!(app.feed_items > 512, "feed was exercised");
    assert_eq!(app.max_feed_batch, 256);
    assert!(app.draws > 1, "sustained feed cannot starve drawing");
}

#[tokio::test]
async fn effects_finish_then_idle_timer_stays_disarmed() {
    use squad_tui::fx::{CatalogueEffect, FeedOrigin, FxCue, TimedCue};
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.composed.started = true;
    app.fx.queue_mut().push(
        FeedOrigin::Live,
        TimedCue {
            event_id: squad_protocol::EventId::new(),
            at: Duration::ZERO,
            cue: FxCue::Catalogue {
                effect: CatalogueEffect::Chrome,
                target: "logo".into(),
                duration: Duration::from_millis(100),
            },
        },
    );
    let (tx, mut rx) = mpsc::channel(8);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(5300)).await;
        drop(tx);
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "event_loop_shell event loop exits after fixture input closes",
        event_loop::run(&mut app, Arc::new(FakeRoom::new()), &mut terminal, &mut rx),
    )
    .await
    .expect("event loop completion")
    .unwrap();
    assert!(
        (2..=12).contains(&app.draws),
        "draws should end with the 100ms effect, got {}",
        app.draws
    );
    assert!(app.fx.next_wake().is_none());
}

#[tokio::test]
async fn feed_lag_recovers_authoritative_state_without_losing_draft() {
    use squad_protocol::*;
    use squad_tui::widgets::input::EditorAction;
    let room = Arc::new(FakeRoom::new());
    let producer = room.clone();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.input
        .apply(EditorAction::Insert("unfinished".into()))
        .unwrap();
    let (tx, mut rx) = mpsc::channel(8);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(2)).await;
        let item = FeedItem::Presence(ProducerEnvelope {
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
            content: EnvelopePayload::Presence(Presence {
                nick: Nick::new("claude").unwrap(),
                status: PresenceStatus::Idle,
                work_id: None,
                queue_depth: 0,
                error_code: None,
                observed_at: std::time::SystemTime::now().into(),
            }),
        });
        for _ in 0..6000 {
            producer.emit(item.clone());
        }
        producer.commit(
            Actor::System,
            EnvelopePayload::BudgetState(BudgetStateEvent {
                spent_usd: 3.,
                reserved_usd: 0.,
                limit_usd: 25.,
                estimated_usd: 0.,
                unresolved_attempts: 0,
                day: squad_tui::session::local_day(),
                unknown_calls: 0,
            }),
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(tx);
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    squad_test_support::timeout(
        Duration::from_secs(15),
        "event_loop_shell event loop exits after fixture input closes",
        event_loop::run(&mut app, room, &mut terminal, &mut rx),
    )
    .await
    .expect("event loop completion")
    .unwrap();
    assert_eq!(app.input.text(), "unfinished");
    assert_eq!(app.session.snapshot.daily_spend.spent_usd, 3.);
    assert_eq!(app.notice.as_deref(), Some("Room feed restored."));
}

#[tokio::test(start_paused = true)]
async fn working_indicator_observes_replies_through_the_real_event_loop() {
    use squad_protocol::*;
    // Each run consumes one live committed event. Own echoes must preserve the
    // indicator; a member reply must clear it via event_loop::reduce.
    for sender in [Actor::Me, Actor::Member(Nick::new("alpha").unwrap())] {
        let room = Arc::new(FakeRoom::new());
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.composed.started = true;
        app.working = Some("Waiting for the first response…".into());
        let producer = room.clone();
        let (tx, mut rx) = mpsc::channel(8);
        let actor = sender.clone();
        let task = tokio::spawn(async move {
            // Let run subscribe and restore before publishing the live event.
            tokio::time::sleep(Duration::from_millis(10)).await;
            let question = MessageId::new();
            let content = if actor == Actor::Me {
                EnvelopePayload::UserMessage(UserMessage {
                    input: UserMessageInput {
                        tournament_entry_tokens: None,
                        message_id: question,
                        text: Text::new("@alpha hello").unwrap(),
                        quote: None,
                        reply_to: None,
                    },
                    body: "hello".into(),
                    resolved_quotes: vec![],
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                })
            } else {
                EnvelopePayload::MessageFinal(Completion {
                    completed: CompletedGeneration {
                        generation: GenerationIdentity {
                            message_id: MessageId::new(),
                            work_id: WorkId::new(),
                            trigger_event_id: EventId::new(),
                            attempt: 1,
                        },
                        model: Text::new("fixture/model").unwrap(),
                        finish_reason: FinishReason::Stop,
                        usage: None,
                    },
                    in_reply_to_message_id: question,
                    content: "Hello from alpha.".into(),
                })
            };
            producer.commit(actor, content);
            tokio::time::sleep(Duration::from_millis(50)).await;
            drop(tx);
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        squad_test_support::timeout(
            Duration::from_secs(15),
            "event_loop_shell event loop exits after fixture input closes",
            event_loop::run(&mut app, room, &mut terminal, &mut rx),
        )
        .await
        .expect("event loop completion")
        .unwrap();
        task.await.unwrap();
        assert_eq!(app.feed_items, 1, "the live feed must reach the reducer");
        assert_eq!(
            app.working.is_some(),
            sender == Actor::Me,
            "own echo preserves working; the first member event clears it"
        );
    }
}

#[test]
fn ordinary_input_error_is_reported_by_run() {
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "ordinary_input_error_child",
            "--nocapture",
        ])
        .status()
        .unwrap();
    assert!(
        status.success(),
        "ordinary error was turned into process exit: {status}"
    );
}

#[tokio::test]
#[ignore = "subprocess for ordinary_input_error_is_reported_by_run"]
async fn ordinary_input_error_child() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let (tx, mut rx) = mpsc::channel(8);
    tx.send(Err(std::io::Error::other("fixture input failure")))
        .await
        .unwrap();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let error = event_loop::run(&mut app, Arc::new(FakeRoom::new()), &mut terminal, &mut rx)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "fixture input failure");
}

struct FaultRoom {
    inner: FakeRoom,
    source: String,
    subscriptions: std::sync::atomic::AtomicUsize,
}
impl squad_tui::session::RoomPort for FaultRoom {
    fn submit(
        &self,
        r: squad_protocol::Request,
    ) -> squad_tui::session::RoomFuture<'_, squad_protocol::RequestResult> {
        self.inner.submit(r)
    }
    fn subscribe(
        &self,
        c: Option<squad_protocol::Cursor>,
    ) -> Result<squad_tui::session::RoomFeed, squad_tui::session::RoomError> {
        if self.source == "subscribe"
            || (self.source == "recovery"
                && self
                    .subscriptions
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    > 0)
        {
            return Err(squad_tui::session::RoomError {
                code: squad_protocol::ErrorCode::INTERNAL_ERROR,
                message: format!("fixture {} failure", self.source),
            });
        }
        self.inner.subscribe(c)
    }
    fn page_events(
        &self,
        c: Option<squad_protocol::Cursor>,
        n: usize,
    ) -> squad_tui::session::RoomFuture<
        '_,
        Result<Vec<squad_protocol::CommittedEnvelope>, squad_tui::session::RoomError>,
    > {
        self.inner.page_events(c, n)
    }
    fn state(&self) -> squad_tui::session::RoomFuture<'_, squad_tui::session::RoomSnapshot> {
        Box::pin(async move {
            let snapshot = self.inner.state().await;
            if self.source == "recovery" {
                use squad_protocol::*;
                for _ in 0..10000 {
                    self.inner.emit(FeedItem::Presence(ProducerEnvelope {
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
                        content: EnvelopePayload::Presence(Presence {
                            nick: "a".parse().unwrap(),
                            status: PresenceStatus::Idle,
                            work_id: None,
                            queue_depth: 0,
                            error_code: None,
                            observed_at: std::time::SystemTime::now().into(),
                        }),
                    }));
                }
            }
            snapshot
        })
    }
    fn export(
        &self,
        s: squad_protocol::ExportScope,
        c: Option<squad_protocol::ContestId>,
    ) -> squad_tui::session::RoomFuture<'_, Result<String, squad_tui::session::RoomError>> {
        self.inner.export(s, c)
    }
    fn shutdown(
        &self,
    ) -> squad_tui::session::RoomFuture<'_, Result<(), squad_tui::session::RoomError>> {
        if self.source == "shutdown" {
            Box::pin(async {
                Err(squad_tui::session::RoomError {
                    code: squad_protocol::ErrorCode::INTERNAL_ERROR,
                    message: "fixture shutdown failure".into(),
                })
            })
        } else {
            self.inner.shutdown()
        }
    }
}
#[test]
fn review_each_room_error_returns_its_message() {
    let mut failures = Vec::new();
    for source in ["subscribe", "recovery", "shutdown", "draw"] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "review_room_error_child",
                "--nocapture",
            ])
            .env("SQUAD_REVIEW_ERROR", source)
            .output()
            .unwrap();
        if !output.status.success() {
            failures.push(format!(
                "{source}: {}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stdout)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[tokio::test]
#[ignore = "child for review_each_room_error_returns_its_message"]
async fn review_room_error_child() {
    let source = std::env::var("SQUAD_REVIEW_ERROR").unwrap();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.quit = source == "shutdown";
    let room = Arc::new(FaultRoom {
        inner: FakeRoom::new(),
        source: source.clone(),
        subscriptions: Default::default(),
    });
    let (_tx, mut rx) = mpsc::channel(8);
    let error = if source == "draw" {
        struct Fail;
        impl std::io::Write for Fail {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("fixture draw failure"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut terminal = Terminal::with_options(
            ratatui::backend::CrosstermBackend::new(Fail),
            ratatui::TerminalOptions {
                viewport: ratatui::Viewport::Fixed(ratatui::layout::Rect::new(0, 0, 80, 24)),
            },
        )
        .unwrap();
        event_loop::run(&mut app, room, &mut terminal, &mut rx)
            .await
            .unwrap_err()
    } else {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        squad_test_support::timeout(
            Duration::from_secs(3),
            "event_loop_shell event loop reports a terminal failure",
            event_loop::run(&mut app, room, &mut terminal, &mut rx),
        )
        .await
        .expect("event loop completion")
        .unwrap_err()
    };
    assert_eq!(error.to_string(), format!("fixture {source} failure"));
}
