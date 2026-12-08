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
            reserved_usd: 3.15,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: false,
        warning: None,
        settings: serde_json::json!({"worstCaseUsd":3.5246,"rollingReservation":true,"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn footer_contract(size: (u16, u16)) {
    for (limit, within) in [(4., true), (0.1, false), (0., false)] {
        for selected in 0..4 {
            for explicit in [false, true] {
                let mut a = app();
                a.confirmation_limit_usd = limit;
                a.viewport_size = size.into();
                let plan = paid_plan();
                let PendingPreflight::Contest(frozen) = &plan else {
                    unreachable!()
                };
                let frozen_id = frozen.plan_id;
                a.acknowledge(RequestResult::PendingConfirmation {
                    request_id: EventId::new(),
                    preflight: plan,
                    cursor: Cursor::new(1).unwrap(),
                });
                let initial = if within { 2 } else { 3 };
                for _ in selected..initial {
                    a.handle(
                        Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
                        Duration::ZERO,
                    );
                }
                for _ in initial..selected {
                    a.handle(
                        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
                        Duration::ZERO,
                    );
                }
                let mut t =
                    ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1))
                        .unwrap();
                t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
                    .unwrap();
                let visible = t
                    .backend()
                    .buffer()
                    .content
                    .chunks(usize::from(size.0))
                    .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                let effective_selection = if within { selected } else { 3 };
                assert!(
                    visible.contains(&format!(
                        "> {}",
                        ["1/f", "2/c", "3/t", "4/q"][effective_selection]
                    )),
                    "{visible}"
                );
                assert_eq!(visible.matches("(recommended)").count(), 1, "{visible}");
                if within {
                    assert!(visible.contains("↑/↓ Highlight"), "{visible}");
                    assert!(visible.contains("Enter Use selected"), "{visible}");
                    assert!(
                        visible.contains(
                            "3/t/T Keep chosen models · Run stage by stage (recommended)"
                        ),
                        "{visible}"
                    );
                } else {
                    assert!(
                        visible.contains("1/2 Choose models") && visible.contains("3/t/T Run"),
                        "{visible}"
                    );
                    assert!(visible.contains("Enter Back"), "{visible}");
                    assert!(!visible.contains("↑/↓ Highlight"), "{visible}");
                    assert!(
                        visible.contains("4/q Cancel · keep the brief (recommended)"),
                        "{visible}"
                    );
                    assert!(!visible.contains("Enter Use selected"), "{visible}");
                    if limit == 0.1 && selected == 3 && !explicit {
                        insta::assert_snapshot!(
                            format!("guided_safe_footer_{}x{}", size.0, size.1),
                            visible
                        );
                    }
                }
                // R6 fixes the highlight to Cancel above/no allowance. Inside
                // the allowance every arrow selection keeps its Enter action.
                // Explicit t always authorizes this exact displayed plan.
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
                if explicit || (within && selected == 2) {
                    assert!(
                        matches!(a.pending,Some(Request::ContestConfirm {plan_id,..}) if plan_id==frozen_id)
                    );
                } else {
                    assert!(
                        matches!(a.pending,Some(Request::ContestCancel {plan_id,..}) if plan_id==frozen_id)
                    );
                }
                assert_eq!(
                    a.guided_chain_review.is_some(),
                    !explicit && within && selected < 2,
                    "only a deliberately selected inside-limit price change waits for cancellation"
                );
            }
        }
    }
}
#[test]
fn guided_footer_80x24() {
    footer_contract((80, 24));
}
#[test]
fn guided_footer_120x36() {
    footer_contract((120, 36));
}

fn guided_modified_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    app.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
}
fn drawn_guided(size: (u16, u16)) -> (App, PlanId) {
    let mut app = app();
    app.viewport_size = size.into();
    app.confirmation_limit_usd = 0.1;
    let plan = paid_plan();
    let PendingPreflight::Contest(frozen) = &plan else {
        unreachable!()
    };
    let id = frozen.plan_id;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: plan,
        cursor: Cursor::new(1).unwrap(),
    });
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        screen.contains("> 4/q Cancel"),
        "above-limit choice must start safe: {screen}"
    );
    assert!(
        screen.contains("3/t") && screen.contains("Enter Back"),
        "{screen}"
    );
    assert!(
        !screen.contains("Window too small"),
        "fixture must really display its full quote: {screen}"
    );
    (app, id)
}
fn guided_modifier_contract(size: (u16, u16)) {
    for (code, modifiers) in [
        (KeyCode::Char('t'), KeyModifiers::CONTROL),
        (KeyCode::Char('t'), KeyModifiers::ALT),
        (KeyCode::Char('3'), KeyModifiers::CONTROL),
        (KeyCode::Char('3'), KeyModifiers::ALT),
        (KeyCode::Enter, KeyModifiers::CONTROL),
    ] {
        let (mut app, id) = drawn_guided(size);
        guided_modified_key(&mut app, code, modifiers);
        assert!(
            app.pending.is_none(),
            "{code:?}/{modifiers:?} dispatched paid decision: {:?}",
            app.pending
        );
        assert!(
            app.guided_chain_review.is_some(),
            "modified key dismissed the pending quote"
        );
        assert!(
            matches!(app.cost_review(), Some(PendingPreflight::Contest(plan)) if plan.plan_id == id)
        );
    }
    for code in [KeyCode::Char('t'), KeyCode::Char('3')] {
        let (mut app, id) = drawn_guided(size);
        guided_modified_key(&mut app, code, KeyModifiers::NONE);
        let request = app
            .pending
            .take()
            .expect("plain advertised choice approves displayed quote");
        assert!(matches!(request, Request::ContestConfirm {plan_id, ..} if plan_id == id));
        guided_modified_key(&mut app, code, KeyModifiers::NONE);
        assert!(
            app.pending.is_none(),
            "a second key before acknowledgement duplicated approval"
        );
    }
    let (mut app, id) = drawn_guided(size);
    guided_modified_key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert!(matches!(app.pending, Some(Request::ContestCancel {plan_id, ..}) if plan_id == id));
    assert!(app.guided_chain_review.is_none());
}
#[test]
fn guided_modifier_contract_80x24() {
    guided_modifier_contract((80, 24));
}
#[test]
fn guided_modifier_contract_120x36() {
    guided_modifier_contract((120, 36));
}
