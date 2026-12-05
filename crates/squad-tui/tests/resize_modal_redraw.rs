use crossterm::event::Event;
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

const SIZES: [(u16, u16); 6] = [(80, 15), (60, 20), (40, 24), (200, 60), (80, 24), (120, 36)];
#[test]
fn guided_modal_resize_updates_geometry_and_requests_redraw() {
    for size in SIZES {
        let mut a = app();
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: paid_plan(),
            cursor: Cursor::new(1).unwrap(),
        });
        a.dirty = false;
        a.handle(Event::Resize(size.0, size.1), Duration::ZERO);
        assert_eq!(a.viewport_size, ratatui::layout::Size::new(size.0, size.1));
        assert!(a.dirty, "{size:?}");
    }
}
fn sessions(kind: usize) {
    use squad_tui::session_picker::{PickerEdit, SessionPicker};
    for size in SIZES {
        let mut a = app();
        a.guided.enabled = false;
        a.guided.screen = None;
        a.session_picker = Some(SessionPicker {
            edit: match kind {
                1 => PickerEdit::Rename {
                    text: "retained résumé".into(),
                    cursor: 6,
                    member: None,
                },
                2 => PickerEdit::Delete {
                    choice: 0,
                    files: "saved docs".into(),
                },
                _ => PickerEdit::Browse,
            },
            ..Default::default()
        });
        a.dirty = false;
        a.handle(Event::Resize(size.0, size.1), Duration::ZERO);
        assert!(a.dirty, "{kind}, {size:?}");
        assert_eq!(a.viewport_size, ratatui::layout::Size::new(size.0, size.1));
        if let PickerEdit::Rename { text, cursor, .. } = &a.session_picker.as_ref().unwrap().edit {
            assert_eq!(text, "retained résumé");
            assert_eq!(*cursor, 6);
        }
    }
}
#[test]
fn session_browser_resize_requests_redraw() {
    sessions(0);
}
#[test]
fn rename_resize_keeps_bytes_and_cursor_and_requests_redraw() {
    sessions(1);
}
#[test]
fn delete_resize_keeps_choice_and_requests_redraw() {
    sessions(2);
}
