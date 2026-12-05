use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, widgets::preflight::PreflightView};
fn estimate(calls: u32) -> DebateEstimate {
    DebateEstimate {
        estimated_usd: 0.1234,
        reserved_usd: 0.5,
        remaining_usd: 20.0,
        model_calls: calls,
    }
}
fn debate(rounds: u32, judge: bool, opening: bool, judge_only: bool, calls: u32) -> PreflightView {
    PreflightView {
        pending: false,
        plan: PendingPreflight::Debate(DebatePreflight {
            judge_only,
            debate_id: DebateId::new(),
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: estimate(calls),
            judge_model: judge.then(|| "judge/model".into()),
            warning: None,
            confirmation_required: true,
            debaters: [Nick::new("grok").unwrap(), Nick::new("gemini").unwrap()],
            rounds,
            judge_requested: judge,
            opening_round_required: opening,
        }),
    }
}

fn contract(limit: f64, runs: bool, size: (u16, u16)) {
    for recovery in [false, true] {
        for code in [
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('n'),
            KeyCode::Char('y'),
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = None;
            app.confirmation_limit_usd = limit;
            app.recovery_review = recovery;
            let plan = debate(3, true, false, false, 10).plan;
            let identity = match &plan {
                PendingPreflight::Debate(p) => p.plan_id,
                _ => unreachable!(),
            };
            app.session.snapshot.preflights.push(plan);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
                .unwrap();
            app.handle(
                Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            let approve = code == KeyCode::Char('y') || (code == KeyCode::Enter && runs);
            assert!(
                if approve {
                    matches!(app.pending,Some(Request::DebateConfirm {plan_id,..}) if plan_id==identity)
                } else {
                    matches!(app.pending,Some(Request::DebateCancel {plan_id,..}) if plan_id==identity)
                },
                "{size:?}, limit {limit}, recovery {recovery}, {code:?}: {:?}",
                app.pending
            );
        }
    }
}
#[test]
fn contract_inside_80x24() {
    contract(1.0, true, (80, 24));
}
#[test]
fn contract_inside_120x36() {
    contract(1.0, true, (120, 36));
}
#[test]
fn contract_above_80x24() {
    contract(0.01, false, (80, 24));
}
#[test]
fn contract_above_120x36() {
    contract(0.01, false, (120, 36));
}
#[test]
fn contract_no_limit_80x24() {
    contract(0.0, false, (80, 24));
}
#[test]
fn contract_no_limit_120x36() {
    contract(0.0, false, (120, 36));
}

#[test]
fn pending_confirmation_notice_agrees_with_selected_default() {
    for size in [(80, 24), (120, 36)] {
        for (limit, default) in [
            (1.0, "Run (recommended)"),
            (0.01, "Back (recommended)"),
            (0.0, "Back (recommended)"),
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = None;
            app.confirmation_limit_usd = limit;
            app.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: debate(3, true, false, false, 10).plan,
                cursor: Cursor::new(1).unwrap(),
            });
            assert!(
                app.notice.as_deref().unwrap_or("").contains(default),
                "{size:?}, {limit}: {:?}",
                app.notice
            );
        }
    }
}

#[test]
fn room_quote_requires_the_visible_exact_receipt() {
    let size = (80, 24);
    for (key, modifiers, draw, replace, confirm) in [
        (KeyCode::Char('y'), KeyModifiers::NONE, false, false, None),
        (KeyCode::Char('y'), KeyModifiers::NONE, true, true, None),
        (KeyCode::Enter, KeyModifiers::CONTROL, true, false, None),
        (KeyCode::Enter, KeyModifiers::NONE, true, false, Some(false)),
        (
            KeyCode::Char('Y'),
            KeyModifiers::SHIFT,
            true,
            false,
            Some(true),
        ),
    ] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        app.guided.screen = None;
        app.confirmation_limit_usd = 10.0;
        let run_id = EventId::new();
        let mut quote = QuestionPreflight {
            run_id,
            receipt_id: "first".into(),
            quote: AdmissionQuoteView {
                fingerprint: "first-fingerprint".into(),
                upper_bound_micros: 2_340_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![WorkId::new()],
            expires_at: DateTime::from(
                std::time::SystemTime::now() + std::time::Duration::from_secs(120),
            ),
            reason: QuestionReviewReason::Requested,
        };
        app.session.snapshot.preflights = vec![PendingPreflight::Question(quote.clone())];
        if draw {
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
                .unwrap();
            let frame: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(frame.contains("$2.34"), "{frame}");
        }
        if replace {
            quote.receipt_id = "replacement".into();
            quote.quote.fingerprint = "replacement-fingerprint".into();
            app.session.snapshot.preflights = vec![PendingPreflight::Question(quote)];
        }
        app.handle(
            Event::Key(KeyEvent::new(key, modifiers)),
            std::time::Duration::ZERO,
        );
        match (confirm, app.pending.take()) {
            (
                Some(true),
                Some(Request::QuestionConfirm {
                    run_id: actual,
                    request_id,
                    confirm: true,
                    ..
                }),
            )
            | (
                Some(false),
                Some(Request::QuestionCancel {
                    run_id: actual,
                    request_id,
                }),
            ) => {
                assert_eq!(actual, run_id);
                app.acknowledge(RequestResult::Accepted {
                    request_id: EventId::new(),
                    event_ids: vec![],
                    cursor: None,
                });
                assert!(app.cost_review().is_some(), "unrelated acknowledgement");
                app.acknowledge(RequestResult::Accepted {
                    request_id,
                    event_ids: vec![],
                    cursor: None,
                });
                assert!(app.cost_review().is_none(), "resolved exact receipt");
            }
            (None, None) => {}
            (expected, actual) => {
                panic!("{key:?} {modifiers:?}: expected {expected:?}, got {actual:?}")
            }
        }
    }
}

#[test]
fn small_terminal_interrupt_cancels_the_question_preview() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.guided.screen = None;
    app.session.snapshot.context.roster = vec!["member0".parse().unwrap()];
    let draft = "@member0 keep this draft";
    app.handle(Event::Paste(draft.into()), std::time::Duration::ZERO);
    app.submit();
    let request = app.pending.take().expect("submitted question");
    let run_id = squad_core::router::request_id(&request);
    assert!(app.input.text().is_empty());
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: run_id,
        cursor: Cursor::new(1).unwrap(),
        preflight: PendingPreflight::Question(QuestionPreflight {
            run_id,
            receipt_id: "fixture".into(),
            quote: AdmissionQuoteView {
                fingerprint: "fixture".into(),
                upper_bound_micros: 1_250_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::AboveThreshold,
        }),
    });
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(50, 14)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
        .unwrap();
    let frame: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(frame.contains("Cancel preview"), "{frame}");
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        std::time::Duration::ZERO,
    );
    let Some(Request::QuestionCancel {
        request_id,
        run_id: cancelled,
    }) = app.pending.take()
    else {
        panic!("small screen did not cancel the quote");
    };
    assert_eq!(cancelled, run_id);
    app.acknowledge(RequestResult::Accepted {
        request_id,
        cursor: Some(Cursor::new(2).unwrap()),
        event_ids: vec![],
    });
    assert!(!app.quit);
    assert_eq!(app.input.text(), draft);
    assert!(app.cost_review().is_none());
}

#[test]
fn enter_and_escape_preserve_the_exact_question_draft() {
    for (key, replacement, rejected) in [
        (KeyCode::Enter, false, false),
        (KeyCode::Esc, false, false),
        (KeyCode::Esc, true, false),
        (KeyCode::Esc, true, true),
    ] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.guided.screen = None;
        app.confirmation_limit_usd = 0.;
        app.session.snapshot.context.roster = vec!["member0".parse().unwrap()];
        let draft = "@member0 Keep this exact draft!";
        app.handle(Event::Paste(draft.into()), std::time::Duration::ZERO);
        app.submit();
        let request = app.pending.take().expect("submitted question");
        let run_id = squad_core::router::request_id(&request);
        assert!(app.input.text().is_empty());
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: run_id,
            cursor: Cursor::new(1).unwrap(),
            preflight: PendingPreflight::Question(QuestionPreflight {
                run_id,
                receipt_id: "fixture".into(),
                quote: AdmissionQuoteView {
                    fingerprint: "fixture".into(),
                    upper_bound_micros: 1_250_000,
                    price_class: AdmissionPriceClass::Paid,
                },
                work_ids: vec![],
                expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
                reason: QuestionReviewReason::AboveThreshold,
            }),
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(frame.contains("Back (recommended)"), "{frame}");
        app.handle(
            Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        let Some(Request::QuestionCancel {
            request_id,
            run_id: cancelled,
        }) = app.pending.take()
        else {
            panic!("Back must cancel the quote");
        };
        assert_eq!(cancelled, run_id);
        app.acknowledge(RequestResult::Internal(InternalResult::Text {
            text: "Unrelated help".into(),
        }));
        assert!(app.input.text().is_empty());
        assert!(
            matches!(app.cost_review(), Some(PendingPreflight::Question(quote)) if quote.receipt_id == "fixture")
        );
        if replacement {
            let Some(PendingPreflight::Question(mut quote)) = app.cost_review().cloned() else {
                panic!("missing question receipt");
            };
            let old_quote = quote.clone();
            quote.receipt_id = "replacement".into();
            quote.quote.fingerprint = "replacement".into();
            app.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: PendingPreflight::Question(quote),
                cursor: Cursor::new(2).unwrap(),
            });
            app.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: PendingPreflight::Question(old_quote),
                cursor: Cursor::new(1).unwrap(),
            });
            app.acknowledge(RequestResult::Accepted {
                request_id: EventId::new(),
                cursor: None,
                event_ids: vec![],
            });
            assert!(
                app.input.text().is_empty(),
                "unrelated acknowledgement must not restore the draft"
            );
        }
        if rejected {
            let mut error =
                squad_core::router::error(ErrorCode::INVALID_STATE_TRANSITION, "Review changed");
            error.recovery = Some(RecoveryDecision {
                options: vec![],
                details: serde_json::json!({"runId": run_id, "receiptId": "fixture", "reason": QuestionReviewReason::Changed}),
            });
            app.acknowledge(RequestResult::Rejected { request_id, error });
        } else {
            app.acknowledge(RequestResult::Accepted {
                request_id,
                cursor: Some(Cursor::new(2).unwrap()),
                event_ids: vec![],
            });
        }
        assert!(!app.quit);
        assert_eq!(app.input.text(), draft);
        if replacement {
            assert!(
                matches!(app.cost_review(), Some(PendingPreflight::Question(quote))
            if quote.receipt_id == "replacement" && quote.reason == QuestionReviewReason::AboveThreshold)
            );
        } else {
            assert!(app.cost_review().is_none());
        }
    }
}

#[test]
fn enter_uses_back_if_question_expires_before_repaint() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.guided.screen = None;
    let run_id = EventId::new();
    app.session
        .snapshot
        .preflights
        .push(PendingPreflight::Question(QuestionPreflight {
            run_id,
            receipt_id: "fixture".into(),
            quote: AdmissionQuoteView {
                fingerprint: "fixture".into(),
                upper_bound_micros: 1_250_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::Requested,
        }));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
        .unwrap();
    let PendingPreflight::Question(review) = &mut app.session.snapshot.preflights[0] else {
        panic!("missing review");
    };
    // Move expiry across the wall-clock boundary without redrawing, while
    // keeping the exact same receipt identity.
    review.expires_at = "2000-01-01T00:00:00Z".parse().unwrap();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT)),
        std::time::Duration::ZERO,
    );
    assert!(app.pending.is_none(), "an expired quote cannot be approved");
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        std::time::Duration::ZERO,
    );
    assert!(
        matches!(app.pending, Some(Request::QuestionCancel { run_id: id, .. }) if id == run_id)
    );
}
