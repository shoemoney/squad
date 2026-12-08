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

const SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";
fn scope_contract(size: (u16, u16), guided: bool) {
    let mut a = app();
    a.guided.enabled = guided;
    a.guided.screen = None;
    a.viewport_size = size.into();
    a.confirmation_limit_usd = 3.;
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let buffer = t.backend().buffer();
    let text = (0..size.1)
        .map(|y| {
            (0..size.0)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let normalized = text
        .chars()
        .map(|c| {
            if ('\u{2500}'..='\u{257f}').contains(&c) {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        normalized.contains("Session limit"),
        "{size:?}: {normalized}"
    );
    // Preflight labels occupy the left column on every continuation row.
    assert!(normalized.contains(SCOPE), "{size:?}: {normalized}");
    if guided {
        assert!(
            normalized.contains("available session funds"),
            "{normalized}"
        );
    }
    insta::assert_snapshot!(
        format!(
            "{}_scope_{}x{}",
            if guided { "guided" } else { "preflight" },
            size.0,
            size.1
        ),
        text
    );
}
#[test]
fn preflight_session_scope_80x24() {
    scope_contract((80, 24), false);
}
#[test]
fn preflight_session_scope_120x36() {
    scope_contract((120, 36), false);
}
#[test]
fn guided_session_scope_80x24() {
    scope_contract((80, 24), true);
}
#[test]
fn guided_session_scope_120x36() {
    scope_contract((120, 36), true);
}
#[test]
fn preflight_scope_precedes_optional_long_roster() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.guided.enabled = false;
        a.guided.screen = None;
        let mut plan = paid_plan();
        if let PendingPreflight::Contest(plan) = &mut plan {
            plan.participants = (0..12)
                .map(|n| format!("m{n:031}").parse().unwrap())
                .collect();
        }
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        let mut t =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        t.draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let text = t
            .backend()
            .buffer()
            .content
            .chunks(usize::from(size.0))
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join(" ");
        let normalized = text
            .chars()
            .map(|c| {
                if ('\u{2500}'..='\u{257f}').contains(&c) {
                    ' '
                } else {
                    c
                }
            })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(normalized.contains(SCOPE), "{size:?}: {normalized}");
        assert!(normalized.contains("Session limit"), "{normalized}");
    }
}
