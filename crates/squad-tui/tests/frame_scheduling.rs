//! Exercise the production loop with a real ANSI backend and a counted writer.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, TerminalOptions, Viewport, layout::Rect};
use squad_tui::{app::App, event_loop, fx::TerminalCaps, session::FakeRoom};
use std::{
    io::{self, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::sync::mpsc;

#[derive(Clone, Default)]
struct Output {
    bytes: Arc<AtomicUsize>,
    flushes: Arc<AtomicUsize>,
    data: Arc<Mutex<Vec<u8>>>,
}
impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.fetch_add(bytes.len(), Ordering::SeqCst);
        self.data.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}
// Keep real ANSI writers while fixing only the OS size query. A CI process
// need not own a terminal, and resize must use the same geometry for both backends.
struct SizedBackend<B> {
    inner: B,
    size: ratatui::layout::Size,
}
impl<B: ratatui::backend::Backend> ratatui::backend::Backend for SizedBackend<B> {
    type Error = B::Error;
    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
    {
        self.inner.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<ratatui::layout::Position, Self::Error> {
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<ratatui::layout::Position>>(
        &mut self,
        p: P,
    ) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(p)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }
    fn clear_region(&mut self, kind: ratatui::backend::ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(kind)
    }
    fn append_lines(&mut self, n: u16) -> Result<(), Self::Error> {
        self.inner.append_lines(n)
    }
    fn size(&self) -> Result<ratatui::layout::Size, Self::Error> {
        Ok(self.size)
    }
    fn window_size(&mut self) -> Result<ratatui::backend::WindowSize, Self::Error> {
        Ok(ratatui::backend::WindowSize {
            columns_rows: self.size,
            pixels: ratatui::layout::Size::ZERO,
        })
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        self.inner.flush()
    }
}
async fn painted(output: &Output, count: usize) {
    tokio::time::timeout(Duration::from_secs(2), async {
        while output.flushes.load(Ordering::SeqCst) < count {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("loop did not paint");
}
fn quiet() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.composed.started = true;
    app.tips_enabled = true;
    // Hide the welcome tip by editing, without disabling the user's tip policy.
    app.handle(Event::Paste("draft".into()), Duration::ZERO);
    // Real rooms retain this error mailbox even when no error occurs.
    app.storage_errors = Some(Arc::new(Mutex::new(None)));
    app
}
async fn drive(app: &mut App, output: Output, rx: &mut mpsc::Receiver<io::Result<Event>>) {
    drive_room(app, output, rx, Arc::new(FakeRoom::new())).await;
}
async fn drive_room(
    app: &mut App,
    output: Output,
    rx: &mut mpsc::Receiver<io::Result<Event>>,
    room: Arc<FakeRoom>,
) {
    let mut terminal = Terminal::with_options(
        squad_tui::terminal::FrameBackend::new(output),
        TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)),
        },
    )
    .unwrap();
    tokio::time::timeout(
        Duration::from_secs(15),
        event_loop::run_with_clipboard(app, room, &mut terminal, rx, &mut Vec::new()),
    )
    .await
    .expect("loop did not stop")
    .unwrap();
}

#[tokio::test]
async fn presence_heartbeats_update_state_without_painting_but_queue_changes_paint() {
    use squad_protocol::*;
    fn presence(sequence: u64, depth: u32) -> FeedItem {
        let at = DateTime::from(std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(sequence));
        FeedItem::Presence(ProducerEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::Member(Nick::new("claude").unwrap()),
                recipients: vec![Recipient::Me],
                created_at: at,
            },
            content: EnvelopePayload::Presence(Presence {
                nick: Nick::new("claude").unwrap(),
                status: PresenceStatus::Idle,
                work_id: None,
                queue_depth: depth,
                error_code: None,
                observed_at: at,
            }),
        })
    }
    let mut app = quiet();
    let room = Arc::new(FakeRoom::new());
    let producer_room = room.clone();
    let output = Output::default();
    let observed = output.clone();
    let (tx, mut rx) = mpsc::channel(16);
    let producer = tokio::spawn(async move {
        painted(&observed, 1).await;
        producer_room.emit(presence(0, 0));
        painted(&observed, 2).await;
        let bytes = observed.bytes.load(Ordering::SeqCst);
        for sequence in 1..=5 {
            producer_room.emit(presence(sequence, 0));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 2);
        assert_eq!(observed.bytes.load(Ordering::SeqCst), bytes);
        producer_room.emit(presence(6, 1));
        painted(&observed, 3).await;
        producer_room.emit(presence(7, 1));
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 3);
        drop(tx);
    });
    drive_room(&mut app, output, &mut rx, room).await;
    producer.await.unwrap();
    assert_eq!(app.draws, 3);
    assert_eq!(app.feed_items, 8);
    let last = app
        .session
        .snapshot
        .participants
        .iter()
        .find(|p| p.nick.as_str() == "claude")
        .unwrap();
    assert_eq!(
        last.observed_at,
        DateTime::from(std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(7))
    );
    assert_eq!(last.queue_depth, 1);
}

#[tokio::test]
async fn quiet_room_neither_draws_nor_writes_across_maintenance_and_tip_deadlines() {
    let mut app = quiet();
    let output = Output::default();
    let observed = output.clone();
    let (tx, mut rx) = mpsc::channel(16);
    let producer = tokio::spawn(async move {
        painted(&observed, 1).await;
        let bytes = observed.bytes.load(Ordering::SeqCst);
        tokio::time::sleep(Duration::from_secs(10)).await;
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 1, "idle draw");
        assert_eq!(observed.bytes.load(Ordering::SeqCst), bytes, "idle write");
        drop(tx);
    });
    drive(&mut app, output, &mut rx).await;
    producer.await.unwrap();
    assert_eq!(app.draws, 1);
}

#[tokio::test]
async fn one_key_and_a_queued_input_burst_each_paint_once() {
    let mut app = quiet();
    let output = Output::default();
    let observed = output.clone();
    let (tx, mut rx) = mpsc::channel(64);
    let producer = tokio::spawn(async move {
        painted(&observed, 1).await;
        let key = Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        tx.send(Ok(key.clone())).await.unwrap();
        painted(&observed, 2).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 2);
        for _ in 0..20 {
            tx.try_send(Ok(key.clone())).unwrap();
        }
        painted(&observed, 3).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 3);
        drop(tx);
    });
    drive(&mut app, output, &mut rx).await;
    producer.await.unwrap();
    assert_eq!(app.draws, 3);
    assert_eq!(app.input.text(), format!("draft{}", "x".repeat(21)));
}

#[tokio::test]
async fn queued_resizes_paint_once() {
    let mut app = quiet();
    let output = Output::default();
    let observed = output.clone();
    let (tx, mut rx) = mpsc::channel(16);
    let producer = tokio::spawn(async move {
        painted(&observed, 1).await;
        for (width, height) in [(140, 42), (90, 30), (80, 24)] {
            tx.try_send(Ok(Event::Resize(width, height))).unwrap();
        }
        painted(&observed, 2).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(observed.flushes.load(Ordering::SeqCst), 2);
        drop(tx);
    });
    drive(&mut app, output, &mut rx).await;
    producer.await.unwrap();
    assert_eq!(app.draws, 2);
}

#[test]
fn hidden_tips_do_not_schedule_or_dirty_a_frame() {
    let mut app = quiet();
    app.storage_errors = None;
    app.dirty = false;
    app.expire(Duration::from_secs(9));
    assert!(!app.dirty);
    assert_eq!(app.ui_deadline(), None);
}

#[test]
fn held_stream_caret_is_identical_without_an_animation_timer() {
    use ratatui::backend::TestBackend;
    use squad_protocol::{Actor, MessageId, Nick};
    use squad_tui::ui;
    let mut app = quiet();
    app.fx.set_level(squad_tui::fx::FxLevel::Full);
    let id = MessageId::new();
    app.session.transcript.complete(
        id,
        Actor::Member(Nick::new("member0").unwrap()),
        1,
        "partial answer".into(),
    );
    app.session.transcript.cards.get_mut(&id).unwrap().complete = false;
    app.session.transcript.pending_delta(id, false, false);
    assert!(app.session.transcript.streaming());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let first = terminal.backend().buffer().clone();
    assert_eq!(
        app.fx.next_wake(),
        None,
        "a static caret needs no frame clock"
    );
    terminal
        .draw(|f| ui::render(&mut app, f, Duration::from_secs(9)))
        .unwrap();
    assert_eq!(&first, terminal.backend().buffer());
}

#[test]
fn a_static_pick_does_not_arm_a_periodic_timer() {
    use squad_tui::fx::{FxContext, FxManager, ManualClock};
    let caps = TerminalCaps::resolve(|_| None, true, (80, 24).into()).unwrap();
    let mut manager = FxManager::new(ManualClock::default(), caps);
    manager.pre(&mut FxContext {
        pending_pick: true,
        ..Default::default()
    });
    assert_eq!(manager.next_wake(), None);
}

#[test]
fn queued_backend_preserves_every_ansi_byte_and_flushes_once_through_resize() {
    use ratatui::backend::CrosstermBackend;
    use squad_tui::{terminal::FrameBackend, ui};
    let stock_output = Output::default();
    let frame_output = Output::default();
    let options = TerminalOptions {
        viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)),
    };
    let mut stock = Terminal::with_options(
        SizedBackend {
            inner: CrosstermBackend::new(stock_output.clone()),
            size: ratatui::layout::Size::new(80, 24),
        },
        options.clone(),
    )
    .unwrap();
    let mut batched = Terminal::with_options(
        SizedBackend {
            inner: FrameBackend::new(frame_output.clone()),
            size: ratatui::layout::Size::new(80, 24),
        },
        options,
    )
    .unwrap();
    let mut stock_app = quiet();
    let mut batched_app = quiet();
    for (index, (width, height)) in [(80, 24), (140, 42), (80, 24)].into_iter().enumerate() {
        if index > 0 {
            stock.backend_mut().size = ratatui::layout::Size::new(width, height);
            batched.backend_mut().size = ratatui::layout::Size::new(width, height);
            stock.resize(Rect::new(0, 0, width, height)).unwrap();
            batched.resize(Rect::new(0, 0, width, height)).unwrap();
            stock_app.handle(Event::Resize(width, height), Duration::ZERO);
            batched_app.handle(Event::Resize(width, height), Duration::ZERO);
        }
        stock
            .draw(|f| ui::render(&mut stock_app, f, Duration::ZERO))
            .unwrap();
        batched
            .draw(|f| ui::render(&mut batched_app, f, Duration::ZERO))
            .unwrap();
        assert_eq!(
            *stock_output.data.lock().unwrap(),
            *frame_output.data.lock().unwrap()
        );
        assert_eq!(frame_output.flushes.load(Ordering::SeqCst), index + 1);
    }
}

#[test]
#[ignore = "33ms release-only resize budget; run with --release --ignored --nocapture"]
fn fixture_room_resize_finishes_within_33ms() {
    use ratatui::backend::TestBackend;
    use squad_protocol::{Actor, MessageId, Nick};
    use squad_tui::ui;
    let mut app = quiet();
    for _ in 0..6 {
        app.session.transcript.complete(
            MessageId::new(),
            Actor::Member(Nick::new("member0").unwrap()),
            1,
            "**Evidence** with Unicode 世界, `inline code`, a list and a quote.\n\n- an item that wraps across the narrow terminal\n\n> a source\n\n".repeat(16),
        );
    }
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    for (width, height) in [(140, 42), (80, 24)] {
        let started = std::time::Instant::now();
        terminal.backend_mut().resize(width, height);
        app.handle(Event::Resize(width, height), app.now());
        terminal
            .draw(|f| ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let elapsed = started.elapsed();
        println!("resize {width}x{height}: {elapsed:?}");
        assert!(
            elapsed < Duration::from_millis(33),
            "resize took {elapsed:?}"
        );
    }
}

#[tokio::test]
async fn question_refresh_keeps_resize_and_exit_responsive() {
    for phase in 0..4 {
        question_refresh_phase(phase).await;
    }
}
async fn question_refresh_phase(phase: u8) {
    use squad_protocol::*;
    use squad_tui::session::{RoomError, RoomFeed, RoomFuture, RoomPort, RoomSnapshot};
    use tokio::sync::{Notify, oneshot};

    struct SlowRefresh {
        inner: FakeRoom,
        reads: AtomicUsize,
        reading: Notify,
        review: QuestionPreflight,
        phase: u8,
        release: Notify,
        finished: AtomicUsize,
    }
    impl RoomPort for SlowRefresh {
        fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
            self.inner.submit(request)
        }
        fn refresh_question(&self, _: EventId) -> RoomFuture<'_, RequestResult> {
            Box::pin(async {
                if self.phase == 1 || self.phase == 3 {
                    self.reading.notify_one();
                    self.release.notified().await;
                    self.finished.store(1, Ordering::SeqCst);
                    let mut replacement = self.review.clone();
                    replacement.run_id = EventId::new();
                    replacement.reason = QuestionReviewReason::Requested;
                    return RequestResult::PendingConfirmation {
                        request_id: replacement.run_id,
                        cursor: Cursor::new(2).unwrap(),
                        preflight: PendingPreflight::Question(replacement),
                    };
                }
                squad_core::router::rejected(
                    EventId::new(),
                    squad_store::StoreError::Domain(
                        ErrorCode::NOT_READY,
                        "Fixture refresh refused",
                    ),
                )
            })
        }
        fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError> {
            self.inner.subscribe(after)
        }
        fn page_events(
            &self,
            before: Option<Cursor>,
            limit: usize,
        ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
            self.inner.page_events(before, limit)
        }
        fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
            Box::pin(async {
                if self.reads.fetch_add(1, Ordering::SeqCst) == 0 {
                    let mut state = self.inner.state().await;
                    state.preflights = vec![PendingPreflight::Question(self.review.clone())];
                    state
                } else {
                    self.reading.notify_one();
                    if self.phase == 2 {
                        self.release.notified().await;
                        let mut state = self.inner.state().await;
                        let mut current = self.review.clone();
                        current.reason = QuestionReviewReason::Expired;
                        state.preflights = vec![PendingPreflight::Question(current)];
                        state
                    } else {
                        std::future::pending().await
                    }
                }
            })
        }
        fn export(
            &self,
            scope: ExportScope,
            id: Option<ContestId>,
        ) -> RoomFuture<'_, Result<String, RoomError>> {
            self.inner.export(scope, id)
        }
        fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
            self.inner.shutdown()
        }
    }

    let room = Arc::new(SlowRefresh {
        inner: FakeRoom::new(),
        reads: AtomicUsize::new(0),
        reading: Notify::new(),
        release: Notify::new(),
        finished: AtomicUsize::new(0),
        phase,
        review: QuestionPreflight {
            run_id: EventId::new(),
            receipt_id: "expired".into(),
            quote: AdmissionQuoteView {
                fingerprint: "fixture".into(),
                upper_bound_micros: 1_250_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2000-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::Changed,
        },
    });
    let (tx, mut rx) = mpsc::channel(8);
    let (exit, signal) = oneshot::channel();
    let signal_seen = Notify::new();
    let mut app = quiet();
    let output = Output::default();
    let mut terminal = Terminal::with_options(
        squad_tui::terminal::FrameBackend::new(output.clone()),
        TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)),
        },
    )
    .unwrap();
    let send = async {
        painted(&output, 1).await;
        tx.send(Ok(Event::Key(KeyEvent::new(
            KeyCode::Char('r'),
            KeyModifiers::NONE,
        ))))
        .await
        .unwrap();
        room.reading.notified().await;
        let before = output.flushes.load(Ordering::SeqCst);
        tx.send(Ok(Event::Resize(96, 30))).await.unwrap();
        painted(&output, before + 1).await;
        if phase == 2 {
            let before = output.flushes.load(Ordering::SeqCst);
            room.release.notify_one();
            painted(&output, before + 1).await;
        }
        exit.send(15).unwrap();
        if phase == 1 {
            signal_seen.notified().await;
            room.release.notify_one();
        }
    };
    let mut clipboard = Vec::new();
    let drive = event_loop::run_with(
        &mut app,
        room.clone(),
        &mut terminal,
        &mut rx,
        &mut clipboard,
        None,
        async {
            let signal = signal.await.unwrap();
            signal_seen.notify_one();
            signal
        },
    );
    let (_, result) =
        tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(send, drive) })
            .await
            .expect("slow refresh blocked terminal input");
    assert_eq!(result.unwrap(), Some(15));
    if phase == 1 {
        assert_eq!(
            room.finished.load(Ordering::SeqCst),
            1,
            "exit abandoned the durable refresh"
        );
    }
    if phase == 3 {
        assert_eq!(
            room.finished.load(Ordering::SeqCst),
            0,
            "the simulated core refresh was never released"
        );
    }
    if phase == 2 {
        assert!(
            matches!(app.cost_review(), Some(PendingPreflight::Question(q)) if q.reason == QuestionReviewReason::Expired)
        );
    }
}
