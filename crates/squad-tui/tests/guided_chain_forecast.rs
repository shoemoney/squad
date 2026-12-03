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
    PendingPreflight::Tournament(TournamentPreflight {
        base: ContestPreflight {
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
        },
        total_rounds: 2,
        entry_attempts: 2,
        judge_attempts: 3,
        replays: 1,
    })
}
#[test]
fn captured_paid_tournament_cannot_spend_before_unaffordable_chain_defaults_to_free_repair() {
    let mut app = app();
    let request_id = EventId::new();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id,
        preflight: paid_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestCancel {
        request_id: cancel_id,
        ..
    }) = app.pending.take()
    else {
        panic!("default must cancel the paid admission before selecting a covered chain")
    };
    app.acknowledge(RequestResult::Accepted {
        request_id: cancel_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(
        app.picker_requested && app.prd_free_scan_requested,
        "first Enter must offer a genuinely free replacement before the captured paid tournament spends"
    );
}
