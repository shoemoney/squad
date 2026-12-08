use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;

#[test]
fn question_review_requires_explicit_fresh_approval() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.guided.screen = None;
        let run_id = EventId::new();
        let review = PendingPreflight::Question(QuestionPreflight {
            run_id,
            receipt_id: "fixture".into(),
            quote: AdmissionQuoteView {
                fingerprint: "fixture".into(),
                upper_bound_micros: 123_456,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::AboveThreshold,
        });
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            cursor: Cursor::new(1).unwrap(),
            preflight: review.clone(),
        });
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(screen.contains("$0.123456"), "{screen}");
        assert!(screen.contains("Enter/Esc Back (recommended)"));
        for key in [
            KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT),
            KeyEvent::new_with_kind(KeyCode::Char('y'), KeyModifiers::NONE, KeyEventKind::Repeat),
        ] {
            app.handle(Event::Key(key), Duration::ZERO);
            assert!(app.pending.is_none());
        }
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(app.pending, Some(Request::QuestionCancel { run_id: id, .. }) if id == run_id)
        );
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.guided.screen = None;
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            cursor: Cursor::new(1).unwrap(),
            preflight: review,
        });
        let approve = Event::Key(KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT));
        app.handle(approve.clone(), Duration::ZERO);
        assert!(app.pending.is_none(), "an undrawn quote cannot be approved");
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        app.handle(approve, Duration::ZERO);
        assert!(
            matches!(app.pending, Some(Request::QuestionConfirm { run_id: id, confirm: true, .. }) if id == run_id)
        );
    }
}
