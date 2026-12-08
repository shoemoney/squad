use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(120, 36)).unwrap(),
    );
    app.guided.enabled = true;
    app.viewport_size = ratatui::layout::Size::new(120, 36);
    app
}
fn paid_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.3498,
            reserved_usd: 3.5246,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({"worstCaseUsd":3.5246,"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn contract(size: (u16, u16), limit: f64, enter_runs: bool) {
    check_plan(size, limit, enter_runs, &paid_plan());
}

fn check_plan(size: (u16, u16), limit: f64, enter_runs: bool, plan: &PendingPreflight) {
    let PendingPreflight::Contest(tournament) = plan else {
        unreachable!();
    };
    let expected = (tournament.contest_id, tournament.plan_id);
    for explicit in [false, true] {
        let mut a = app();
        a.viewport_size = size.into();
        a.confirmation_limit_usd = limit;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan.clone(),
            cursor: Cursor::new(1).unwrap(),
        });
        let mut t =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let visible: String = t
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        if tournament.settings["worstCaseUsd"] == 9.0 {
            assert!(visible.contains("at most $9.00"), "{size:?}: {visible}");
        }
        assert!(
            visible.contains(if enter_runs { "> 3/t" } else { "> 4/q" }),
            "{size:?}, {limit}: {visible}"
        );
        assert_eq!(visible.matches("(recommended)").count(), 1, "{visible}");
        a.handle(
            Event::Key(KeyEvent::new(
                if explicit {
                    KeyCode::Char('t')
                } else {
                    KeyCode::Enter
                },
                KeyModifiers::NONE,
            )),
            Duration::ZERO,
        );
        assert!(
            if explicit || enter_runs {
                matches!(a.pending, Some(Request::ContestConfirm { contest_id, plan_id, .. }) if (contest_id, plan_id) == expected)
            } else {
                matches!(a.pending, Some(Request::ContestCancel { contest_id, plan_id, .. }) if (contest_id, plan_id) == expected)
            },
            "{size:?}, {limit}, {explicit}: {:?}",
            a.pending
        );
    }
}
#[test]
fn guided_enter_respects_tournament_ceiling() {
    for size in [(80, 24), (120, 36)] {
        let mut plan = paid_plan();
        let PendingPreflight::Contest(tournament) = &mut plan else {
            unreachable!();
        };
        tournament.confirmation_required = false;
        tournament.settings["worstCaseUsd"] = 9.0.into();
        tournament.settings["rollingReservation"] = true.into();
        check_plan(size, 9.0, false, &plan);
        let PendingPreflight::Contest(tournament) = &mut plan else {
            unreachable!();
        };
        tournament.estimate.remaining_usd = 10.0;
        tournament.settings["guidedChain"]["remainingUsd"] = 10.0.into();
        check_plan(size, 4.0, false, &plan);
        check_plan(size, 9.0, true, &plan);
    }
}

#[test]
fn guided_core_requires_confirmation_inside_limit_80x24() {
    contract((80, 24), 4.0, false);
}
#[test]
fn guided_core_requires_confirmation_inside_limit_120x36() {
    contract((120, 36), 4.0, false);
}
#[test]
fn guided_above_limit_80x24() {
    contract((80, 24), 0.1, false);
}
#[test]
fn guided_above_limit_120x36() {
    contract((120, 36), 0.1, false);
}
#[test]
fn guided_between_estimate_and_ceiling_80x24() {
    guided_between_estimate_and_ceiling((80, 24));
}
#[test]
fn guided_between_estimate_and_ceiling_120x36() {
    guided_between_estimate_and_ceiling((120, 36));
}
fn guided_between_estimate_and_ceiling(size: (u16, u16)) {
    let draft = "@claude test the three-dollar boundary";
    let draw_review = || {
        let mut app = app();
        app.viewport_size = size.into();
        app.confirmation_limit_usd = 3.;
        app.input.restore_submission(draft);
        let plan = paid_plan();
        let PendingPreflight::Contest(tournament) = &plan else {
            unreachable!();
        };
        let id = (tournament.contest_id, tournament.plan_id);
        assert!(tournament.estimate.estimated_usd < app.confirmation_limit_usd);
        assert!(app.confirmation_limit_usd < tournament.estimate.reserved_usd);
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let visible: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(visible.contains("> 4/q Cancel"), "{size:?}: {visible}");
        assert_eq!(
            visible.matches("(recommended)").count(),
            1,
            "{size:?}: {visible}"
        );
        assert!(
            visible.contains("Explicit paid approval required"),
            "{size:?}: {visible}"
        );
        assert!(visible.contains("3/t/T Run"), "{size:?}: {visible}");
        (app, id)
    };

    let (mut app, expected) = draw_review();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestCancel {
        request_id,
        contest_id,
        plan_id,
    }) = app.pending.take()
    else {
        panic!("{size:?}: Enter must cancel: {:?}", app.pending);
    };
    assert_eq!((contest_id, plan_id), expected);
    assert_eq!(app.input.text(), draft);
    app.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    assert_eq!(
        app.input.text(),
        draft,
        "{size:?}: draft must survive cancellation"
    );
    assert!(app.guided_chain_review.is_none());

    let (mut app, expected) = draw_review();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestConfirm {
        contest_id,
        plan_id,
        ..
    }) = app.pending
    else {
        panic!("{size:?}: explicit key must confirm: {:?}", app.pending);
    };
    assert_eq!((contest_id, plan_id), expected);
    assert!(app.guided_chain_review.is_none());
}
#[test]
fn guided_no_limit_80x24() {
    contract((80, 24), 0.0, false);
}
#[test]
fn guided_no_limit_120x36() {
    contract((120, 36), 0.0, false);
}
#[test]
fn arrow_attempt_keeps_enter_on_safe_cancel_above_confirmation_limit() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.viewport_size = size.into();
        a.confirmation_limit_usd = 0.1;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { .. })),
            "{:?}",
            a.pending
        );
    }
}

#[test]
fn covered_guided_review_leaves_escape_to_visible_session_picker() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.viewport_size = size.into();
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        a.session_picker = Some(Default::default());
        let mut t =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            a.session_picker.is_none(),
            "visible picker must receive Escape"
        );
        assert!(
            a.guided_chain_review.is_some(),
            "hidden paid review must remain pending"
        );
        assert!(a.pending.is_none());
    }
}

#[test]
fn hidden_guided_enter_cancels_even_after_selecting_a_different_price_class() {
    for size in [(60, 20), (80, 15), (40, 24), (80, 24), (120, 36)] {
        let mut a = app();
        a.confirmation_limit_usd = 3.;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        // Choosing a different class requires its visible, deliberate action.
        for _ in 0..2 {
            a.handle(
                Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
                Duration::ZERO,
            );
        }
        a.handle(Event::Resize(size.0, size.1), Duration::ZERO);
        // No draw at the new size: Enter must take safe Back, not change classes.
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { .. })),
            "{size:?}: {:?}",
            a.pending
        );
        assert!(
            a.guided_chain_review.is_none(),
            "hidden Enter must not schedule a price-class change"
        );
    }
}
