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

fn key(a: &mut App, code: KeyCode) {
    a.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(a, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn safe_highlight(size: (u16, u16)) {
    for limit in [0.1, 0.] {
        for explicit in ['1', '2', '3'] {
            let mut a = app();
            a.viewport_size = size.into();
            a.confirmation_limit_usd = limit;
            let plan = paid_plan();
            let PendingPreflight::Contest(frozen) = &plan else {
                unreachable!()
            };
            let plan_id = frozen.plan_id;
            a.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: plan,
                cursor: Cursor::new(1).unwrap(),
            });
            for code in [KeyCode::Up, KeyCode::Up, KeyCode::Up, KeyCode::Down] {
                key(&mut a, code);
                let visible = draw(&mut a, size);
                assert!(
                    visible.contains("> 4/q Cancel · keep the brief (recommended)"),
                    "{size:?}, limit {limit}: arrow moved the safe highlight: {visible}"
                );
                for unsafe_row in ["> 1/f", "> 2/c", "> 3/t"] {
                    assert!(!visible.contains(unsafe_row), "{visible}");
                }
                assert!(
                    visible.contains("1/2 Choose models") && visible.contains("3/t/T Run"),
                    "{visible}"
                );
                assert!(visible.contains("Enter Back"), "{visible}");
                assert!(!visible.contains("↑/↓ Highlight"), "{visible}");
                assert_eq!(visible.matches("(recommended)").count(), 1, "{visible}");
            }
            // Draw the exact quote through the real renderer before using any
            // deliberate price-class action; never inject a visibility receipt.
            key(&mut a, KeyCode::Char(explicit));
            let request_id = match &a.pending {
                Some(Request::ContestConfirm {
                    plan_id: received, ..
                }) if explicit == '3' => {
                    assert_eq!(*received, plan_id);
                    assert!(a.guided_chain_review.is_none());
                    continue;
                }
                Some(
                    request @ Request::ContestCancel {
                        plan_id: received, ..
                    },
                ) if explicit != '3' => {
                    assert_eq!(*received, plan_id);
                    squad_core::router::request_id(request)
                }
                other => panic!("explicit {explicit} dispatched wrong exact plan: {other:?}"),
            };
            a.acknowledge(RequestResult::Accepted {
                request_id,
                event_ids: vec![],
                cursor: Some(Cursor::new(2).unwrap()),
            });
            assert!(a.picker_requested);
            assert_eq!(a.prd_free_scan_requested, explicit == '1');
            assert_eq!(
                a.guided_chain_price_class,
                (explicit == '2').then_some(squad_tui::wizard::PaidPriceClass::Cheap)
            );
        }
        let mut a = app();
        a.viewport_size = size.into();
        a.confirmation_limit_usd = limit;
        let plan = paid_plan();
        let PendingPreflight::Contest(frozen) = &plan else {
            unreachable!()
        };
        let plan_id = frozen.plan_id;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        key(&mut a, KeyCode::Up);
        draw(&mut a, size);
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { plan_id: received, .. }) if received == plan_id)
        );
        assert!(a.guided_chain_review.is_none());
        assert!(!a.picker_requested && !a.prd_free_scan_requested);
        assert!(a.guided_chain_price_class.is_none());
    }
}
#[test]
fn guided_safe_highlight_80x24() {
    safe_highlight((80, 24));
}
#[test]
fn guided_safe_highlight_120x36() {
    safe_highlight((120, 36));
}
