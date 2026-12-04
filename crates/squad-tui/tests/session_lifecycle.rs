use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_tui::{app::App, fx::TerminalCaps, session_picker::*};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
#[derive(Default)]
struct Navigation(Mutex<Vec<(String, String)>>, Mutex<Vec<bool>>);
impl SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<SessionEntry>, String> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|(id, name)| SessionEntry {
                id: id.clone(),
                label: format!("{name} · 2026-12-03 · chat · $0.0000"),
                unavailable: false,
            })
            .collect())
    }
    fn name(&self, id: &str) -> String {
        self.0
            .lock()
            .unwrap()
            .iter()
            .find(|(i, _)| i == id)
            .unwrap()
            .1
            .clone()
    }
    fn rename(&self, id: &str, name: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .iter_mut()
            .find(|(i, _)| i == id)
            .unwrap()
            .1 = name.into();
        Ok(())
    }
    fn delete(&self, id: &str, with_files: bool) -> Result<(), String> {
        self.0.lock().unwrap().retain(|(i, _)| i != id);
        self.1.lock().unwrap().push(with_files);
        Ok(())
    }
    fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
        Box::pin(async { Err("unused".into()) })
    }
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
#[test]
fn unicode_rename_help_cancel_safe_delete_and_empty_state() {
    let nav = Arc::new(Navigation(
        Mutex::new(vec![("other".into(), "原名 · notes".into())]),
        Mutex::default(),
    ));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session_navigation = Some(nav.clone());
    app.open_sessions();
    press(&mut app, KeyCode::Char('r'));
    assert!(
        matches!(&app.session_picker.as_ref().unwrap().edit,PickerEdit::Rename{text,..} if text == "原名 · notes")
    );
    press(&mut app, KeyCode::F(1));
    assert!(app.help.is_some());
    press(&mut app, KeyCode::Esc);
    assert!(matches!(
        app.session_picker.as_ref().unwrap().edit,
        PickerEdit::Rename { .. }
    ));
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Delete);
    app.handle(Event::Paste("新".into()), Duration::ZERO);
    press(&mut app, KeyCode::Enter);
    assert_eq!(nav.name("other"), "新名 · notes");
    press(&mut app, KeyCode::Char('d'));
    press(&mut app, KeyCode::Enter);
    assert!(nav.1.lock().unwrap().is_empty());
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(*nav.1.lock().unwrap(), vec![true]);
    assert!(app.session_picker.as_ref().unwrap().entries.is_empty());
    let area = ratatui::layout::Rect::new(0, 0, 80, 24);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
    let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
    assert!(screen.contains("No saved sessions") && screen.contains("Start work"));
}
#[test]
fn long_selected_name_and_metadata_fit_at_both_sizes() {
    for (w, h) in [(80, 24), (120, 36)] {
        let name = format!("{}END", "界".repeat(250));
        let picker = SessionPicker {
            entries: (0..12)
                .map(|i| SessionEntry {
                    id: format!("id-{i}"),
                    label: format!("{name} · 2026-12-03 · chat · $1.2345"),
                    unavailable: false,
                })
                .collect(),
            selected: 11,
            ..Default::default()
        };
        let area = ratatui::layout::Rect::new(0, 0, w, h);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        render(&picker, area, &mut buffer);
        let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(
            screen.contains("END") && screen.contains("Session ID: id-11"),
            "{screen}"
        );
        assert!(screen.contains("chat · $1.2345"));
    }
}

#[test]
fn busy_session_index_does_not_claim_the_session_list_is_empty() {
    let picker = SessionPicker {
        list_unavailable: true,
        notice: Some(
            "Session index is busy. Keep this room; Esc closes, then /sessions retries.".into(),
        ),
        ..Default::default()
    };
    let area = ratatui::layout::Rect::new(0, 0, 80, 24);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    render(&picker, area, &mut buffer);
    let screen: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert!(
        screen.contains("Session list unavailable") && screen.contains("Session index is busy")
    );
    assert!(!screen.contains("No saved sessions") && !screen.contains("Start work"));
}

#[test]
fn enter_retries_unavailable_session_list_without_starting_work() {
    struct Busy(Arc<std::sync::atomic::AtomicUsize>);
    impl SessionNavigation for Busy {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err("Session index is busy".into())
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            panic!("retrying a list must not open a room")
        }
    }
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session_id = Some("source".into());
    app.session_navigation = Some(Arc::new(Busy(calls.clone())));
    app.open_sessions();
    press(&mut app, KeyCode::Enter);
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert!(app.session_picker.as_ref().unwrap().list_unavailable);
    assert_eq!(app.session_id.as_deref(), Some("source"));
    assert!(app.switch_session.is_none());
}
