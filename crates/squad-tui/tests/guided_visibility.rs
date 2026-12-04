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
        settings: serde_json::json!({"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn invisible_guided_quote_cannot_approve() {
    for size in [(60, 20), (80, 15), (40, 24), (80, 10), (60, 10)] {
        let mut a = app();
        a.confirmation_limit_usd = 3.0;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        draw(&mut a, size);
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(a.pending.is_none(), "{size:?}: {:?}", a.pending);
    }
}
#[test]
fn guided_resize_invalidates_approval_before_redraw() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.confirmation_limit_usd = 3.0;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        draw(&mut a, size);
        a.handle(Event::Resize(size.0, size.1 + 1), Duration::ZERO);
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(a.pending.is_none());
        draw(&mut a, (size.0, size.1 + 1));
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(matches!(a.pending, Some(Request::ContestConfirm { .. })));
    }
}
#[test]
fn overflowing_guided_prices_require_a_larger_window() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        let mut plan = paid_plan();
        let PendingPreflight::Contest(p) = &mut plan else {
            unreachable!()
        };
        p.settings["guidedChain"]["stages"]=serde_json::json!((0..12).map(|i|serde_json::json!({"stage":format!("stage{i} {}","long mapped model ".repeat(10)),"firstPassBoundUsd":0.123456,"reservedUsd":0.234567})).collect::<Vec<_>>());
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        let visible = draw(&mut a, size);
        assert!(visible.contains("needs"), "{visible}");
        assert!(!visible.contains("$0.234"), "do not show a partial quote");
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(a.pending.is_none());
    }
}

#[test]
fn guided_complete_prices_and_controls_share_supported_frames() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.confirmation_limit_usd = 3.;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        let visible = draw(&mut a, size);
        for amount in [
            "$2.349800",
            "$3.524600",
            "$17.384600",
            "$4.000000",
            "$4.740000",
            "$12.660000",
            "$0.100000",
            "$0.200000",
            "$0.300000",
            "$0.400000",
            "$0.600000",
        ] {
            assert!(
                visible.contains(amount),
                "{size:?} missing {amount}: {visible}"
            );
        }
        assert!(visible.contains("> 3/t") && visible.contains("Esc/q Cancel"));
        insta::assert_snapshot!(format!("guided_full_price_{}x{}", size.0, size.1), visible);
    }
}
#[test]
fn hidden_guided_enter_chooses_safe_back() {
    for size in [(60, 20), (80, 15), (40, 24)] {
        let mut a = app();
        a.confirmation_limit_usd = 3.;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        draw(&mut a, size);
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { .. })),
            "{size:?}: {:?}",
            a.pending
        );
    }
}
