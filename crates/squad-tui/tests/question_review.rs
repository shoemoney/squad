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
        app.session.snapshot.preflights.push(review.clone());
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
        assert!(screen.contains("$0.123456"));
        assert!(screen.contains("Cancel and go back (recommended)"));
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
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: run_id,
            preflight: review,
            cursor: Cursor::new(1).unwrap(),
        });
        let approve = Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.handle(approve.clone(), Duration::ZERO);
        assert!(app.pending.is_none(), "approval before the first frame");
        for code in [KeyCode::Char('n'), KeyCode::Char('q')] {
            let mut hidden =
                App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
            hidden.session.snapshot.preflights = app.session.snapshot.preflights.clone();
            hidden.handle(
                Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(!matches!(
                hidden.pending,
                Some(Request::QuestionCancel { .. })
            ));
        }

        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let replacement_id = EventId::new();
        let Some(PendingPreflight::Question(mut replacement)) =
            app.session.snapshot.preflights.first().cloned()
        else {
            panic!("expected the drawn question");
        };
        replacement.run_id = replacement_id;
        replacement.receipt_id = "replacement".into();
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: replacement_id,
            preflight: PendingPreflight::Question(replacement),
            cursor: Cursor::new(2).unwrap(),
        });
        app.handle(approve.clone(), Duration::ZERO);
        assert!(
            app.pending.is_none(),
            "the earlier frame cannot authorize a replacement"
        );
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        app.handle(approve, Duration::ZERO);
        assert!(
            matches!(app.pending, Some(Request::QuestionConfirm { run_id: id, confirm: true, .. }) if id == replacement_id)
        );

        let mut shifted =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        shifted.session.snapshot.preflights = app.session.snapshot.preflights.clone();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut shifted, frame, Duration::ZERO))
            .unwrap();
        shifted.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT)),
            Duration::ZERO,
        );
        assert!(
            matches!(shifted.pending, Some(Request::QuestionConfirm { run_id: id, confirm: true, .. }) if id == replacement_id)
        );
        let help = squad_tui::widgets::help::HelpState::from_app(
            &shifted,
            squad_tui::help::HelpContext::Confirm,
        );
        assert!(
            help.notice
                .as_deref()
                .is_some_and(|notice| notice.contains("Wait for acknowledgement (recommended)"))
        );

        for code in [KeyCode::Esc, KeyCode::Char('n'), KeyCode::Char('q')] {
            let mut visible =
                App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
            visible.session.snapshot.preflights = app.session.snapshot.preflights.clone();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut visible, frame, Duration::ZERO))
                .unwrap();
            visible.handle(
                Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                matches!(visible.pending, Some(Request::QuestionCancel { run_id: id, .. }) if id == replacement_id)
            );
        }
    }
}
