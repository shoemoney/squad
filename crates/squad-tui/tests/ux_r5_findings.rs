use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, help::HelpContext};
use std::{sync::Arc, time::Duration};
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn frame(app: &mut App) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn finding_4_storage_rejection_keeps_draft_and_repair_in_help() {
    let mut a = app();
    a.session.snapshot.context.roster = vec!["member0".parse().unwrap()];
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "@member0 retained draft".into(),
        ))
        .unwrap();
    a.submit();
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"INTERNAL_ERROR","text":"Storage operation failed: disk is full. Free space on the data drive, then retry. [store: /owned/squad.db]","retryable":false})).unwrap();
    a.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error,
    });
    assert_eq!(a.input.text(), "@member0 retained draft");
    press(&mut a, KeyCode::F(1));
    let h = a.help.as_ref().unwrap().notice.as_deref().unwrap();
    assert!(
        h.contains("disk is full") && h.contains("draft is kept") && h.contains("Enter again"),
        "{h}"
    );
}
struct Navigation;
impl squad_tui::session_picker::SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<squad_tui::session_picker::SessionEntry>, String> {
        Ok(vec![squad_tui::session_picker::SessionEntry {
            id: "other".into(),
            label: "Other session".into(),
            unavailable: false,
        }])
    }
    fn open(
        &self,
        _: &str,
    ) -> squad_tui::session::RoomFuture<
        '_,
        Result<(SquadConfig, Arc<dyn squad_tui::session::RoomPort>), String>,
    > {
        Box::pin(async { Err("not used by reducer test".into()) })
    }
}
#[test]
fn finding_11_picker_has_forward_back_help_and_keeps_draft() {
    let mut a = app();
    a.session_navigation = Some(Arc::new(Navigation));
    a.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "draft stays here".into(),
        ))
        .unwrap();
    let entry = squad_tui::palette::Palette::from_app(&a)
        .entries
        .into_iter()
        .find(|e| e.title == "Sessions")
        .unwrap();
    a.run_palette_entry(&entry, Duration::ZERO).unwrap();
    assert_eq!(a.input.text(), "draft stays here");
    let text = frame(&mut a);
    assert!(text.contains("Enter switch") && text.contains("Esc / q close"));
    press(&mut a, KeyCode::F(1));
    assert_eq!(a.help.as_ref().unwrap().context, HelpContext::Sessions);
    press(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Esc);
    assert!(a.session_picker.is_none());
    assert_eq!(a.input.text(), "draft stays here");
    a.open_sessions();
    a.awaiting_ack = true;
    press(&mut a, KeyCode::Enter);
    assert!(!a.quit && a.switch_session.is_none());
    assert!(a.session_picker.is_none());
    assert!(a.pending.is_none(), "wait for the outstanding admission");
    assert!(frame(&mut a).contains("Cancelling work"));
    assert_eq!(a.input.text(), "draft stays here");

    a.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    let Some(Request::Stop {
        request_id,
        target: None,
    }) = a.pending.take()
    else {
        panic!("switch with pending admission must queue a room stop");
    };
    a.acknowledge(RequestResult::Accepted {
        request_id,
        event_ids: vec![],
        cursor: None,
    });
    assert!(!a.quit && a.switch_session.is_none());
    assert_eq!(a.input.text(), "draft stays here");
    a.open_sessions();
    press(&mut a, KeyCode::Enter);
    assert_eq!(a.switch_session.as_deref(), Some("other"));
    assert!(a.quit);
}

#[test]
fn background_storage_failure_reaches_screen_without_a_committed_error_event() {
    let mut a = app();
    a.storage_errors=Some(Arc::new(std::sync::Mutex::new(Some("Storage operation failed: disk is full. Free space on the data drive, then retry. [store: /owned/session/squad.db]".into()))));
    a.expire(Duration::ZERO);
    let text = frame(&mut a);
    assert!(text.contains("disk is full") && text.contains("Free space"));
    press(&mut a, KeyCode::F(1));
    assert!(
        a.help
            .as_ref()
            .unwrap()
            .notice
            .as_deref()
            .unwrap()
            .contains("/owned/session/squad.db")
    );
}

