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
    press(&mut app, KeyCode::Char('d'));
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(*nav.1.lock().unwrap(), vec![true]);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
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
fn delete_open_session_has_safe_labelled_choices_and_escape_at_both_sizes() {
    for (w, h) in [(80, 24), (120, 36)] {
        for others in [false, true] {
            let mut rows = vec![("open".into(), "Original".into())];
            if others {
                rows.push(("other".into(), "Other".into()));
            }
            let nav = Arc::new(Navigation(Mutex::new(rows), Mutex::default()));
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
            app.session_id = Some("open".into());
            app.handle(Event::Paste("keep my draft".into()), Duration::ZERO);
            app.session_navigation = Some(nav.clone());
            app.open_sessions();
            press(&mut app, KeyCode::Char('d'));
            assert!(matches!(
                app.session_picker.as_ref().unwrap().edit,
                PickerEdit::Delete { choice: 0, .. }
            ));
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
            let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
            assert!(screen.contains("> Keep (recommended)"), "{screen}");
            assert!(screen.contains("new empty session"), "{screen}");
            assert!(screen.contains("Spending ledger is kept"), "{screen}");
            assert!(screen.contains("Esc keeps"), "{screen}");
            press(&mut app, KeyCode::Enter);
            assert!(nav.1.lock().unwrap().is_empty());
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Esc);
            assert!(nav.1.lock().unwrap().is_empty());
            assert!(app.switch_session.is_none());
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            assert!(app.switch_session.is_some());
            assert!(nav.1.lock().unwrap().is_empty(), "open before deleting");
        }
    }
}

fn synthetic_config(root: &std::path::Path) -> squad_protocol::SquadConfig {
    squad_protocol::SquadConfig::load_with_env(
        &squad_protocol::config::LoadOptions {
            env_file: None,
            data_dir: Some(root.join("data")),
            working_dir: root.into(),
            config_dir: None,
            default_data_dir: root.join("data"),
        },
        &std::collections::BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic-key".into()),
            ("SQUAD_PING".into(), "off".into()),
        ]),
    )
    .unwrap()
}

struct LifecycleNavigation {
    rows: Mutex<Vec<String>>,
    fail: bool,
    old_closed: Arc<std::sync::atomic::AtomicBool>,
    db: std::path::PathBuf,
}
impl SessionNavigation for LifecycleNavigation {
    fn list(&self) -> Result<Vec<SessionEntry>, String> {
        unreachable!()
    }
    fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
        unreachable!()
    }
    fn open_new(
        &self,
        config: squad_protocol::SquadConfig,
    ) -> squad_tui::session::RoomFuture<'_, NewSession> {
        Box::pin(async move {
            assert!(!self.old_closed.load(std::sync::atomic::Ordering::SeqCst));
            if self.fail {
                return Err("fixture allocation failed".into());
            }
            self.rows.lock().unwrap().push("new".into());
            Ok((
                "new".into(),
                config,
                Arc::new(ClosingRoom(Default::default())) as Arc<dyn squad_tui::session::RoomPort>,
            ))
        })
    }
    fn delete(&self, id: &str, with_files: bool) -> Result<(), String> {
        assert!(self.old_closed.load(std::sync::atomic::Ordering::SeqCst));
        let mut rows = self.rows.lock().unwrap();
        assert!(
            rows.contains(&"new".into()),
            "destination must exist before deletion"
        );
        let mut db = squad_store::open(&self.db).unwrap();
        squad_store::session_lifecycle::delete(&mut db).unwrap();
        if with_files {
            std::fs::remove_file(self.db.with_extension("md")).unwrap();
        }
        rows.retain(|row| row != id);
        assert!(!rows.is_empty());
        Ok(())
    }
}
struct ClosingRoom(Arc<std::sync::atomic::AtomicBool>);
impl squad_tui::session::RoomPort for ClosingRoom {
    fn submit(
        &self,
        _: squad_protocol::Request,
    ) -> squad_tui::session::RoomFuture<'_, squad_protocol::RequestResult> {
        unreachable!()
    }
    fn subscribe(
        &self,
        _: Option<squad_protocol::Cursor>,
    ) -> Result<squad_tui::session::RoomFeed, squad_tui::session::RoomError> {
        unreachable!()
    }
    fn page_events(
        &self,
        _: Option<squad_protocol::Cursor>,
        _: usize,
    ) -> squad_tui::session::RoomFuture<
        '_,
        Result<Vec<squad_protocol::CommittedEnvelope>, squad_tui::session::RoomError>,
    > {
        unreachable!()
    }
    fn state(&self) -> squad_tui::session::RoomFuture<'_, squad_tui::session::RoomSnapshot> {
        unreachable!()
    }
    fn export(
        &self,
        _: squad_protocol::ExportScope,
        _: Option<squad_protocol::ContestId>,
    ) -> squad_tui::session::RoomFuture<'_, Result<String, squad_tui::session::RoomError>> {
        unreachable!()
    }
    fn shutdown(
        &self,
    ) -> squad_tui::session::RoomFuture<'_, Result<(), squad_tui::session::RoomError>> {
        Box::pin(async {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
    }
}
#[tokio::test]
async fn deletion_opens_destination_before_closing_and_retains_ledger() {
    for others in [false, true] {
        for fail in [false, true] {
            for with_files in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let path = root.path().join("old.db");
                std::fs::write(path.with_extension("md"), "saved file").unwrap();
                let mut db = squad_store::open(&path).unwrap();
                squad_store::schema::migrate(&mut db).unwrap();
                db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('original'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',42,0,0);").unwrap();
                let closed = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let mut rows = vec!["old".into()];
                if others {
                    rows.push("other".into());
                }
                let nav = LifecycleNavigation {
                    rows: Mutex::new(rows.clone()),
                    fail,
                    old_closed: closed.clone(),
                    db: path,
                };
                let config = synthetic_config(root.path());
                let result = navigate(
                    &nav,
                    &SessionDestination::New,
                    config,
                    &ClosingRoom(closed.clone()),
                    Some(("old", with_files)),
                )
                .await;
                if fail {
                    assert!(result.is_err());
                    assert!(!closed.load(std::sync::atomic::Ordering::SeqCst));
                    assert_eq!(*nav.rows.lock().unwrap(), rows);
                    assert_eq!(
                        db.query_row("SELECT text FROM conversation", [], |r| r
                            .get::<_, String>(0))
                            .unwrap(),
                        "original"
                    );
                } else {
                    let (id, _, _, notice, deleted) = result.unwrap();
                    assert!(deleted);
                    assert_eq!(nav.db.with_extension("md").exists(), !with_files);
                    assert_eq!(id, "new");
                    assert_eq!(notice.unwrap(), deletion_notice("old", with_files));
                    assert_eq!(
                        db.query_row("SELECT count(*) FROM conversation", [], |r| r
                            .get::<_, i64>(0))
                            .unwrap(),
                        0
                    );
                }
                assert_eq!(
                    db.query_row("SELECT spent_micros FROM spend_daily", [], |r| r
                        .get::<_, i64>(0))
                        .unwrap(),
                    42
                );
            }
        }
    }
}
#[test]
fn deletion_notice_names_deleted_and_kept_items_on_one_line_at_both_sizes() {
    for (w, h) in [(80, 24), (120, 36)] {
        for files in [false, true] {
            let text = deletion_notice("01234567-aaaa-bbbb-cccc-0123456789ab", files);
            assert!(text.contains("Deleted 0123456"));
            assert!(text.contains(if files { "files deleted" } else { "files kept" }));
            assert!(text.contains("spending ledger kept."));
            assert!(!text.contains('\n'));
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
            app.notice = Some(text.clone());
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
                .unwrap();
            let screen: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(screen.contains(&text), "{screen}");
            let picker = SessionPicker {
                notice: Some(text.clone()),
                ..Default::default()
            };
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            render(&picker, area, &mut buffer);
            assert!(buffer.content.chunks(w as usize).any(|line| {
                line.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .contains(&text)
            }));
        }
    }
}

#[test]
fn failed_creation_returns_to_picker_and_keeps_original_draft() {
    for (w, h) in [(80, 24), (120, 36)] {
        let nav = Arc::new(Navigation(
            Mutex::new(vec![("open".into(), "Original".into())]),
            Mutex::default(),
        ));
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
        app.session_id = Some("open".into());
        app.handle(Event::Paste("original draft".into()), Duration::ZERO);
        app.session_navigation = Some(nav.clone());
        app.open_sessions();
        press(&mut app, KeyCode::Char('d'));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        app.switch_session.take();
        app.session_navigation_failed("fixture allocation failed");
        assert!(!app.quit);
        assert_eq!(app.input.text(), "original draft");
        assert_eq!(app.session_id.as_deref(), Some("open"));
        assert!(matches!(
            app.session_picker.as_ref().unwrap().edit,
            PickerEdit::Outcome { choice: 0, .. }
        ));
        assert!(nav.1.lock().unwrap().is_empty());
        let area = ratatui::layout::Rect::new(0, 0, w, h);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
        let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(screen.contains("fixture allocation failed"));
        assert!(screen.contains("Manage sessions / recovery"));
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.input.text(), "original draft");
    }
}

#[test]
fn command_picker_running_and_paused_work_offer_safe_stop_choices() {
    use squad_protocol::*;
    for (w, h) in [(80, 24), (120, 36)] {
        for phase in 0..3 {
            let paused = phase == 1;
            let nav = Arc::new(Navigation(
                Mutex::new(vec![("open".into(), "Original".into())]),
                Mutex::default(),
            ));
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
            app.session_id = Some("open".into());
            app.session_navigation = Some(nav.clone());
            app.handle(Event::Paste("/sessions".into()), Duration::ZERO);
            press(&mut app, KeyCode::Enter);
            assert!(app.session_picker.is_some());
            if paused {
                app.session.snapshot.context.active_contest =
                    Some(ContestState::Selection(ContestSelectionState {
                        contest_id: ContestId::new(),
                        kind: ContestKind::Debate,
                        state: ContestSelectionStatus::AwaitingPick,
                        state_version: 1,
                        question_message_id: MessageId::new(),
                        addressed: vec![],
                        answers: vec![],
                        required_picks: 2,
                    }));
            } else if phase == 2 {
                let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({"version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-12-04T00:00:00Z","seq":"1","acceptedAt":"2026-12-04T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"work.state","payload":{"workId":WorkId::new(),"triggerEventId":EventId::new(),"target":"alpha","contextId":"member:alpha","attempt":1,"status":"queued"}})).unwrap();
                app.session.reduce(
                    FeedItem::Committed(event),
                    squad_tui::fx::FeedOrigin::Replay,
                    Duration::ZERO,
                    &mut squad_tui::fx::FxQueue::new(),
                );
                assert!(app.session.execution_in_flight());
            } else {
                app.awaiting_ack = true;
            }
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            assert!(matches!(
                app.session_picker.as_ref().unwrap().edit,
                PickerEdit::Busy { choice: 0 }
            ));
            assert!(!app.quit && app.switch_session.is_none());
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
            let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
            assert!(
                screen.contains("> Back (recommended)")
                    && screen.contains("Stop work / cancel plan")
            );
            press(&mut app, KeyCode::Esc);
            assert!(nav.1.lock().unwrap().is_empty());
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            assert!(app.session_picker.is_none() && !app.quit);
            assert!(if paused || phase == 2 {
                app.pending.is_some()
            } else {
                app.awaiting_ack && app.pending.is_none()
            });
            assert!(nav.1.lock().unwrap().is_empty());
        }
    }
}

#[test]
fn unclassified_delete_error_never_claims_nothing_was_deleted() {
    struct Unclassified;
    impl SessionNavigation for Unclassified {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(vec![])
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            Box::pin(async { Err("unused".into()) })
        }
    }
    assert!(matches!(
        Unclassified.delete_outcome("old", true),
        DeletionOutcome::Unknown(_)
    ));
}

#[test]
fn rename_question_mark_is_text_and_f1_still_opens_help() {
    let nav = Arc::new(Navigation(
        Mutex::new(vec![("other".into(), "Name".into())]),
        Mutex::default(),
    ));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session_navigation = Some(nav);
    app.open_sessions();
    press(&mut app, KeyCode::Char('r'));
    press(&mut app, KeyCode::Char('?'));
    assert!(app.help.is_none());
    assert!(
        matches!(&app.session_picker.as_ref().unwrap().edit,PickerEdit::Rename{text,..} if text=="Name?")
    );
    press(&mut app, KeyCode::F(1));
    assert!(app.help.is_some());
}

#[test]
fn every_outcome_opens_a_safe_action_list_at_both_sizes() {
    for (w, h) in [(80, 24), (120, 36)] {
        for outcome in [
            DeletionOutcome::Deleted,
            DeletionOutcome::Kept("kept".into()),
            DeletionOutcome::Retired("pending".into()),
            DeletionOutcome::Unknown("unknown".into()),
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
            app.show_session_outcome(outcome.notice("old", true));
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buf = ratatui::buffer::Buffer::empty(area);
            render(app.session_picker.as_ref().unwrap(), area, &mut buf);
            let screen: String = buf.content.iter().map(|c| c.symbol()).collect();
            assert!(
                screen.contains("> Return to room (recommended)")
                    && screen.contains("Manage sessions / recovery")
                    && screen.contains("Esc: return")
            );
            assert_eq!(screen.matches("(recommended)").count(), 1);
            press(&mut app, KeyCode::Esc);
            assert!(app.session_picker.is_none());
        }
    }
}

#[test]
fn manage_after_partial_delete_keeps_pending_recovery_visible_at_both_sizes() {
    struct Pending(std::sync::atomic::AtomicBool);
    impl SessionNavigation for Pending {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(vec![SessionEntry {
                id: "old".into(),
                label: if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                    "[Recovery] Retired: cleanup pending"
                } else {
                    "Old"
                }
                .into(),
                unavailable: false,
            }])
        }
        fn delete_outcome(&self, _: &str, _: bool) -> DeletionOutcome {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
            DeletionOutcome::Retired("cleanup fault".into())
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            Box::pin(async { Err("unused".into()) })
        }
    }
    for (w, h) in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
        app.session_navigation = Some(Arc::new(Pending(std::sync::atomic::AtomicBool::new(false))));
        app.open_sessions();
        press(&mut app, KeyCode::Char('d'));
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        let picker = app.session_picker.as_ref().unwrap();
        assert!(matches!(picker.edit, PickerEdit::Browse));
        assert!(
            picker
                .entries
                .iter()
                .any(|r| r.id == "old" && r.label.contains("cleanup pending"))
        );
    }
}

#[test]
fn unavailable_path_actions_never_read_or_mutate_the_store_at_both_sizes() {
    struct Unavailable;
    impl SessionNavigation for Unavailable {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(vec![SessionEntry {
                id: "bad".into(),
                label: format!("[Recovery] Unavailable: {}", "obstructed path ".repeat(200)),
                unavailable: true,
            }])
        }
        fn needs_recovery(&self, _: &str) -> bool {
            true
        }
        fn name(&self, _: &str) -> String {
            panic!("must not inspect an unavailable path")
        }
        fn rename(&self, _: &str, _: &str) -> Result<(), String> {
            panic!("must not rename an unavailable path")
        }
        fn recover(&self, _: &str, _: bool) -> Result<String, String> {
            panic!("must not recover an unavailable path")
        }
        fn delete_outcome(&self, _: &str, _: bool) -> DeletionOutcome {
            panic!("must not delete an unavailable path")
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            panic!("must not open an unavailable path")
        }
    }
    for (w, h) in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
        app.session_navigation = Some(Arc::new(Unavailable));
        app.open_sessions();
        let before = matrix_frame(&app, w, h);
        press(&mut app, KeyCode::Char('r'));
        assert_eq!(matrix_frame(&app, w, h), before);
        for code in [KeyCode::Char('d'), KeyCode::Enter] {
            press(&mut app, code);
            assert!(matches!(
                app.session_picker.as_ref().unwrap().edit,
                PickerEdit::Recovery { .. }
            ));
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buf = ratatui::buffer::Buffer::empty(area);
            render(app.session_picker.as_ref().unwrap(), area, &mut buf);
            let screen: String = buf.content.iter().map(|c| c.symbol()).collect();
            assert!(
                screen.contains("> Back to session management (recommended)")
                    && screen.contains("Esc: leave this path unchanged")
            );
            press(&mut app, KeyCode::Enter);
            assert!(matches!(
                app.session_picker.as_ref().unwrap().edit,
                PickerEdit::Browse
            ));
            assert!(!app.quit && app.switch_session.is_none());
        }
        press(&mut app, KeyCode::Esc);
        assert!(app.session_picker.is_none());
    }
}

fn full_session_frame(app: &mut App) -> String {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    let buffer = terminal.backend().buffer();
    (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn session_browser_recommendation_stays_when_cursor_moves() {
    for current in [None, Some("current".to_owned())] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session_id = current;
        app.session_navigation = Some(Arc::new(Navigation(
            Mutex::new(vec![
                ("current".into(), "Current room".into()),
                ("other".into(), "Other room".into()),
            ]),
            Mutex::default(),
        )));
        app.open_sessions();
        for _ in 0..2 {
            let screen = full_session_frame(&mut app);
            assert_eq!(screen.matches("(recommended)").count(), 1);
            assert!(screen.contains("Keep current room (recommended)"));
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Esc);
        assert!(app.session_picker.is_none() && !app.quit && app.switch_session.is_none());
    }
}
#[test]
fn delete_decision_full_80x24_snapshot() {
    struct SnapshotNavigation;
    impl SessionNavigation for SnapshotNavigation {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(vec![SessionEntry {
                id: "01a240e2-1234-7000-8000-000000000001".into(),
                label: "Project notes and pending decisions ".repeat(7),
                unavailable: false,
            }])
        }
        fn files_location(&self, _: &str) -> String {
            "Saved files: ~/Library/Application Support/Squad/sessions/01a240e2-1234-7000-8000-000000000001/reports/quarterly-planning-and-review-material/exports/retained-project-notes.md".into()
        }
        fn delete(&self, _: &str, _: bool) -> Result<(), String> {
            panic!("Esc must keep the session")
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            panic!("decision must not open another room")
        }
    }
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session_navigation = Some(Arc::new(SnapshotNavigation));
    app.open_sessions();
    press(&mut app, KeyCode::Char('d'));
    let screen = full_session_frame(&mut app);
    assert!(
        screen.contains("Keep (recommended)")
            && screen.contains("Delete conversation; keep files")
            && screen.contains("Delete conversation and session files")
            && screen.contains("Esc keeps")
    );
    insta::assert_snapshot!("session_delete_decision_full_80x24", screen);
    for (w, h) in [(80, 24), (120, 36)] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        for label in [
            "Keep (recommended)",
            "Delete conversation; keep files",
            "Delete conversation and session files",
            "Esc keeps",
        ] {
            assert!(text.contains(label), "{w}x{h}: {label}");
        }
    }
    press(&mut app, KeyCode::Esc);
    assert!(matches!(
        app.session_picker.as_ref().unwrap().edit,
        PickerEdit::Browse
    ));
}

#[test]
fn session_browser_enter_keeps_current_room_without_navigation() {
    for current in [None, Some("current".to_owned())] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session_id = current;
        app.session_navigation = Some(Arc::new(Navigation(
            Mutex::new(vec![("other".into(), "Other room".into())]),
            Mutex::default(),
        )));
        app.open_sessions();
        assert!(full_session_frame(&mut app).contains("> Keep current room (recommended)"));
        press(&mut app, KeyCode::Enter);
        assert!(app.session_picker.is_none() && !app.quit && app.switch_session.is_none());
    }
}

#[test]
fn browser_shared_menu_recommends_only_keep_at_both_sizes() {
    for (w, h) in [(80, 24), (120, 36)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
        app.session_navigation = Some(Arc::new(Navigation(
            Mutex::new(vec![("other".into(), "Other room".into())]),
            Mutex::default(),
        )));
        app.open_sessions();
        for _ in 0..2 {
            let picker = app.session_picker.as_ref().unwrap();
            let menu = picker.browse_menu();
            assert_eq!(menu.recommended, Some(0));
            assert_eq!(menu.options[0].label, "Keep current room");
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buf = ratatui::buffer::Buffer::empty(area);
            render(picker, area, &mut buf);
            let screen: String = buf.content.iter().map(|c| c.symbol()).collect();
            assert_eq!(screen.matches("(recommended)").count(), 1);
            assert!(!screen.contains("Session ID: other (recommended)"));
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Esc);
        assert!(app.switch_session.is_none());
    }
}

struct MatrixNavigation {
    calls: Mutex<[usize; 3]>,
    saved: std::path::PathBuf,
    recovery: bool,
    label: String,
}
impl MatrixNavigation {
    fn mutate(&self, index: usize) {
        self.calls.lock().unwrap()[index] += 1;
        std::fs::write(&self.saved, b"mutation").unwrap();
    }
}
impl SessionNavigation for MatrixNavigation {
    fn list(&self) -> Result<Vec<SessionEntry>, String> {
        Ok(vec![SessionEntry {
            id: "target".into(),
            label: self.label.clone(),
            unavailable: self.recovery,
        }])
    }
    fn needs_recovery(&self, _: &str) -> bool {
        self.recovery
    }
    fn delete(&self, _: &str, _: bool) -> Result<(), String> {
        self.mutate(0);
        Ok(())
    }
    fn recover(&self, _: &str, _: bool) -> Result<String, String> {
        self.mutate(1);
        Ok("Recovered".into())
    }
    fn recover_new(&self, _: &str) -> Result<String, String> {
        self.mutate(2);
        Ok("Restored files".into())
    }
    fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
        Box::pin(async { Err("unused".into()) })
    }
}
fn matrix_app(
    w: u16,
    h: u16,
    mode: usize,
    current: bool,
    path: &std::path::Path,
) -> (App, Arc<MatrixNavigation>) {
    std::fs::write(path, b"saved conversation and ledger").unwrap();
    let nav = Arc::new(MatrixNavigation {
        calls: Mutex::new([0; 3]),
        saved: path.into(),
        recovery: mode >= 4,
        label: if matches!(mode, 14..=17) {
            "[Recovery] Interrupted deletion"
        } else if mode == 9 {
            "[Recovery] Unavailable: obstructed path"
        } else if (6..=8).contains(&mode) {
            "[Recovery] Restore destination unavailable"
        } else if mode >= 4 {
            "[Recovery] Retired: cleanup pending"
        } else {
            "Other room"
        }
        .into(),
    });
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
    app.session_id = current.then(|| "target".into());
    app.session_navigation = Some(nav.clone());
    app.open_sessions();
    let picker = app.session_picker.as_mut().unwrap();
    picker.keep_current = false;
    picker.notice = Some("Existing notice".into());
    picker.edit = match mode {
        0 | 1 | 10 | 16 | 17 => PickerEdit::Browse,
        14 | 15 => PickerEdit::Recovery { choice: mode - 14 },
        18 => PickerEdit::Delete {
            choice: 0,
            files: "Saved files".into(),
        },
        19 => PickerEdit::Busy { choice: 0 },
        20 => PickerEdit::Outcome {
            choice: 1,
            message: "Retained outcome".into(),
        },
        2 | 3 => PickerEdit::Delete {
            choice: mode - 1,
            files: "Saved files".into(),
        },
        4 | 5 => PickerEdit::Recovery { choice: mode - 4 },
        6..=8 => PickerEdit::Recovery { choice: mode - 6 },
        9 => PickerEdit::Recovery { choice: 0 },
        11 => PickerEdit::Busy { choice: 1 },
        12 => PickerEdit::Rename {
            text: "Retained name".into(),
            cursor: 4,
        },
        _ => PickerEdit::Outcome {
            choice: 0,
            message: "Retained outcome".into(),
        },
    };
    if mode == 10 {
        app.session_picker.as_mut().unwrap().keep_current = true;
    }
    app.now_what.return_to_start = true;
    app.notice = Some("> Wait: returning to start retained".into());
    app.dirty = false;
    (app, nav)
}
fn matrix_state(app: &App) -> String {
    let picker = app.session_picker.as_ref().unwrap();
    let edit = match &picker.edit {
        PickerEdit::Browse => "Browse".into(),
        PickerEdit::Delete { choice, files } => format!("Delete {choice} {files}"),
        PickerEdit::Recovery { choice } => format!("Recovery {choice}"),
        PickerEdit::Busy { choice } => format!("Busy {choice}"),
        PickerEdit::Rename { text, cursor } => format!("Rename {text} {cursor}"),
        PickerEdit::Outcome { choice, message } => format!("Outcome {choice} {message}"),
    };
    let flags = format!(
        "{} {} {} {}",
        app.dirty, app.quit_confirmation, app.awaiting_ack, app.now_what.return_to_start
    );
    format!(
        "{flags} {edit} {} {} {:?} {:?} {} {} {} {} {:?}",
        picker.keep_current,
        picker.selected,
        picker.notice,
        picker
            .entries
            .iter()
            .map(|e| (&e.id, &e.label, e.unavailable))
            .collect::<Vec<_>>(),
        app.quit,
        app.session_switching
            .load(std::sync::atomic::Ordering::Acquire),
        app.switch_session.is_some(),
        app.input.text(),
        app.notice
    )
}
fn matrix_frame(app: &App, w: u16, h: u16) -> ratatui::buffer::Buffer {
    let area = ratatui::layout::Rect::new(0, 0, w, h);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
    buffer
}
#[test]
fn destructive_session_keys_require_fresh_plain_press_modifier_matrix() {
    use crossterm::event::KeyEventKind;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("saved-state");
    for (w, h) in [(80, 24), (120, 36)] {
        for current in [false, true] {
            for bits in 0..64 {
                let modifiers = KeyModifiers::from_bits_truncate(bits);
                for kind in [
                    KeyEventKind::Press,
                    KeyEventKind::Repeat,
                    KeyEventKind::Release,
                ] {
                    for mode in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15, 16, 17, 18] {
                        let (mut app, nav) = matrix_app(w, h, mode, current, &path);
                        let before = matrix_host_frame(&mut app, w, h);
                        app.dirty = false;
                        let state = matrix_state(&app);
                        let picker_before = app.session_picker.clone();
                        let saved = std::fs::read(&path).unwrap();
                        let code = match mode {
                            0 | 16 => KeyCode::Char('d'),
                            1 => KeyCode::Delete,
                            10 => KeyCode::Char('r'),
                            _ => KeyCode::Enter,
                        };
                        app.handle(
                            Event::Key(KeyEvent {
                                code,
                                modifiers,
                                kind,
                                state: crossterm::event::KeyEventState::NONE,
                            }),
                            Duration::ZERO,
                        );
                        let allowed = modifiers.is_empty()
                            && kind == KeyEventKind::Press
                            && !matches!(mode, 1 | 10);
                        let calls = *nav.calls.lock().unwrap();
                        if !allowed {
                            assert_eq!(app.session_picker, picker_before);
                            assert_eq!(
                                matrix_state(&app),
                                state,
                                "{w}x{h} {mode} {current} {modifiers:?} {kind:?}"
                            );
                            assert_eq!(matrix_host_frame(&mut app, w, h), before);
                            assert_eq!(std::fs::read(&path).unwrap(), saved);
                            assert_eq!(calls, [0; 3]);
                            assert!(app.switch_session.is_none());
                        } else if matches!(mode, 16 | 17) {
                            assert!(matches!(
                                app.session_picker.as_ref().unwrap().edit,
                                PickerEdit::Recovery { choice: 0 }
                            ));
                        } else if mode == 18 {
                            assert!(matches!(
                                app.session_picker.as_ref().unwrap().edit,
                                PickerEdit::Browse
                            ));
                            assert_eq!(calls, [0; 3]);
                        } else if mode == 0 {
                            assert!(matches!(
                                app.session_picker.as_ref().unwrap().edit,
                                PickerEdit::Delete { .. }
                            ));
                        } else if matches!(mode, 8 | 9) {
                            assert_eq!(calls, [0; 3]);
                            assert!(app.switch_session.is_none());
                        } else if current {
                            assert_eq!(calls, [0; 3]);
                            assert!(matches!(app.switch_session, Some(SessionDestination::New)));
                            if matches!(mode, 2 | 3) {
                                assert_eq!(
                                    app.session_picker
                                        .as_ref()
                                        .unwrap()
                                        .deferred_deletion("target"),
                                    Some(("target".into(), mode == 3))
                                );
                            } else {
                                assert_eq!(
                                    app.session_picker
                                        .as_ref()
                                        .unwrap()
                                        .deferred_recovery("target"),
                                    Some(("target".into(), matches!(mode, 5 | 7 | 15), mode == 6))
                                );
                            }
                        } else {
                            let expected = match mode {
                                2 | 3 => [1, 0, 0],
                                6 => [0, 0, 1],
                                _ => [0, 1, 0],
                            };
                            assert_eq!(calls, expected);
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn session_picker_exits_directly_without_mutation_from_every_state() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("saved-state");
    for (w, h) in [(80, 24), (120, 36)] {
        for mode in 0..21 {
            for current in [false, true] {
                for draft in [false, true] {
                    for pending in 0..5 {
                        for help in [false, true] {
                            for ctrl_c in [false, true] {
                                let (mut app, nav) = matrix_app(w, h, mode, current, &path);
                                if draft {
                                    app.input
                                        .apply(squad_tui::widgets::input::EditorAction::Insert(
                                            "retained draft".into(),
                                        ))
                                        .unwrap();
                                }
                                app.awaiting_ack = pending == 1;
                                if pending == 2 {
                                    app.session.snapshot.preflights = vec![matrix_preflight()];
                                }
                                if pending >= 3 {
                                    matrix_running(&mut app, pending == 3);
                                }
                                if help {
                                    press(&mut app, KeyCode::F(1));
                                    assert!(app.help.is_some());
                                }
                                let saved = std::fs::read(&path).unwrap();
                                if ctrl_c {
                                    app.handle(
                                        Event::Key(KeyEvent::new(
                                            KeyCode::Char('c'),
                                            KeyModifiers::CONTROL,
                                        )),
                                        Duration::ZERO,
                                    );
                                    if pending == 1 || pending >= 3 {
                                        assert!(
                                            app.session_picker.is_none()
                                                && app
                                                    .notice
                                                    .as_deref()
                                                    .is_some_and(|v| v.contains("Cancelling work"))
                                                && !app.quit
                                        );
                                    } else if pending == 2 {
                                        assert!(
                                            !app.quit && app.session.snapshot.preflights.len() == 1
                                        );
                                    } else if draft {
                                        assert!(app.quit_confirmation && !app.quit);
                                    } else {
                                        assert!(app.quit);
                                    }
                                } else {
                                    press(&mut app, KeyCode::Esc);
                                    if help {
                                        assert!(app.help.is_none());
                                        assert!(app.session_picker.is_some());
                                    } else {
                                        assert!(
                                            app.session_picker.as_ref().is_none_or(|p| matches!(
                                                p.edit,
                                                PickerEdit::Browse
                                            ))
                                        );
                                    }
                                }
                                assert_eq!(*nav.calls.lock().unwrap(), [0; 3]);
                                assert_eq!(std::fs::read(&path).unwrap(), saved);
                                assert!(app.switch_session.is_none());
                                assert!(
                                    !app.session_switching
                                        .load(std::sync::atomic::Ordering::Acquire)
                                );
                                if draft {
                                    assert!(app.input.text().contains("retained draft"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn matrix_host_frame(app: &mut App, w: u16, h: u16) -> ratatui::buffer::Buffer {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal.backend().buffer().clone()
}
fn matrix_preflight() -> squad_protocol::PendingPreflight {
    use squad_protocol::*;
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2099-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.1,
            reserved_usd: 0.2,
            remaining_usd: 10.0,
            model_calls: 3,
        },
        participants: vec![],
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({}),
    })
}

fn matrix_running(app: &mut App, contest: bool) {
    use squad_protocol::*;
    if contest {
        app.session.snapshot.context.active_contest =
            Some(ContestState::Selection(ContestSelectionState {
                contest_id: ContestId::new(),
                kind: ContestKind::Tournament,
                state: ContestSelectionStatus::AwaitingPick,
                state_version: 1,
                question_message_id: MessageId::new(),
                addressed: vec![],
                answers: vec![],
                required_picks: 1,
            }));
    } else {
        let at: DateTime = std::time::SystemTime::now().into();
        app.session.reduce(
            FeedItem::Committed(CommittedEnvelope {
                commit: CommitFields {
                    seq: Cursor::new(1).unwrap(),
                    accepted_at: at,
                    commit_index: 0,
                    commit_size: 1,
                },
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: EventId::new(),
                    causation_id: None,
                    sender: Actor::Me,
                    recipients: vec![Recipient::Me],
                    created_at: at,
                },
                content: EnvelopePayload::WorkState(WorkStateEvent {
                    work_id: WorkId::new(),
                    trigger_event_id: EventId::new(),
                    target: Target::Member("member0".parse().unwrap()),
                    context_id: ContextId("main".into()),
                    attempt: 1,
                    status: WorkStatus::Queued,
                    error: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                }),
            }),
            squad_tui::fx::FeedOrigin::Live,
            Duration::ZERO,
            &mut squad_tui::fx::FxQueue::new(),
        );
        assert!(app.session.execution_in_flight());
    }
}
#[test]
fn picker_prints_all_active_controls_and_ignores_removed_navigation() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("saved-state");
    for (w, h) in [(80, 24), (120, 36)] {
        for mode in 0..21 {
            let (mut app, _) = matrix_app(w, h, mode, false, &path);
            let frame = matrix_frame(&app, w, h);
            let text: String = frame.content.iter().map(|c| c.symbol()).collect();
            for key in ["Enter", "Esc", "F1", "Ctrl+C", "(recommended)"] {
                assert!(text.contains(key), "{mode}: {key}");
            }
            assert_eq!(text.matches("(recommended)").count(), 1);
            assert!(text.contains("Ctrl+C exit") || text.contains("Ctrl+C quit"));
            assert!(text.contains("F1 help"));
            if mode == 12 {
                for key in ["Home/End", "Backspace/Delete", "Ctrl+U"] {
                    assert!(text.contains(key));
                }
                continue;
            }
            assert!(text.contains("↑/↓"));
            if matches!(
                app.session_picker.as_ref().unwrap().edit,
                PickerEdit::Browse
            ) && mode >= 4
            {
                assert!(!text.contains("r rename"));
                assert!(text.contains("recover"));
            }
            for key in [
                KeyCode::Tab,
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::PageUp,
                KeyCode::PageDown,
            ] {
                let before = matrix_state(&app);
                press(&mut app, key);
                assert_eq!(matrix_state(&app), before);
                assert_eq!(matrix_frame(&app, w, h), frame);
            }
        }
    }
    let summary = squad_tui::help::topic(squad_tui::help::HelpContext::Sessions).summary;
    assert!(!summary.contains("d or Delete"));
    assert!(summary.contains("Recovery rows use Enter or d"));
}

#[tokio::test]
async fn deferred_recovery_dispatch_keeps_exact_action_after_opening_new_room() {
    struct Dispatch(Mutex<Vec<String>>);
    impl SessionNavigation for Dispatch {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(vec![])
        }
        fn open_new(
            &self,
            config: squad_protocol::SquadConfig,
        ) -> squad_tui::session::RoomFuture<'_, NewSession> {
            self.0.lock().unwrap().push("open".into());
            Box::pin(async move {
                Ok((
                    "new".into(),
                    config,
                    Arc::new(ClosingRoom(Arc::new(std::sync::atomic::AtomicBool::new(
                        false,
                    )))) as Arc<dyn squad_tui::session::RoomPort>,
                ))
            })
        }
        fn delete(&self, id: &str, files: bool) -> Result<(), String> {
            self.0.lock().unwrap().push(format!("{id}:delete={files}"));
            Ok(())
        }
        fn recover(&self, id: &str, finish: bool) -> Result<String, String> {
            self.0.lock().unwrap().push(format!("{id}:finish={finish}"));
            Ok("done".into())
        }
        fn recover_new(&self, id: &str) -> Result<String, String> {
            self.0.lock().unwrap().push(format!("{id}:new"));
            Ok("done".into())
        }
        fn open(&self, _: &str) -> squad_tui::session::RoomFuture<'_, OpenSession> {
            Box::pin(async { Err("unused".into()) })
        }
    }
    let root = tempfile::tempdir().unwrap();
    for (mode, expected) in [
        (4, "target:finish=false"),
        (5, "target:finish=true"),
        (6, "target:new"),
        (7, "target:finish=true"),
        (14, "target:finish=false"),
        (15, "target:finish=true"),
    ] {
        let (mut app, _) = matrix_app(80, 24, mode, true, &root.path().join("state"));
        press(&mut app, KeyCode::Enter);
        let (id, finish, restart) = app
            .session_picker
            .as_ref()
            .unwrap()
            .deferred_recovery("target")
            .unwrap();
        assert_eq!(id, "target");
        let nav = Dispatch(Mutex::new(vec![]));
        let closed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        navigate_recovery_choice(
            &nav,
            synthetic_config(root.path()),
            &ClosingRoom(closed.clone()),
            "target",
            finish,
            restart,
        )
        .await
        .unwrap();
        assert!(closed.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(*nav.0.lock().unwrap(), vec!["open", expected]);
    }
    for mode in [2, 3] {
        let (mut app, _) = matrix_app(80, 24, mode, true, &root.path().join("state"));
        press(&mut app, KeyCode::Enter);
        let (id, files) = app
            .session_picker
            .as_ref()
            .unwrap()
            .deferred_deletion("target")
            .unwrap();
        let nav = Dispatch(Mutex::new(vec![]));
        let closed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        navigate(
            &nav,
            app.switch_session.as_ref().unwrap(),
            synthetic_config(root.path()),
            &ClosingRoom(closed.clone()),
            Some((&id, files)),
        )
        .await
        .unwrap();
        assert!(closed.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(
            *nav.0.lock().unwrap(),
            vec!["open".to_owned(), format!("target:delete={}", mode == 3)]
        );
    }
}

#[test]
fn empty_picker_has_no_inert_rename_or_delete_offer() {
    let root = tempfile::tempdir().unwrap();
    for (w, h) in [(80, 24), (120, 36)] {
        let (mut app, _) = matrix_app(w, h, 0, false, &root.path().join("state"));
        let p = app.session_picker.as_mut().unwrap();
        p.entries.clear();
        p.keep_current = true;
        let before = matrix_frame(&app, w, h);
        let text: String = before.content.iter().map(|c| c.symbol()).collect();
        assert!(!text.contains("r rename") && !text.contains("d delete"));
        for key in [KeyCode::Char('r'), KeyCode::Char('d'), KeyCode::Delete] {
            let state = matrix_state(&app);
            press(&mut app, key);
            assert_eq!(matrix_state(&app), state);
            assert_eq!(matrix_frame(&app, w, h), before);
        }
        press(&mut app, KeyCode::Enter);
        assert!(app.session_picker.is_none());
        assert!(app.switch_session.is_none());
    }
}
