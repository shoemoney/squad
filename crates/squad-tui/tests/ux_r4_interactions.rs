use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers as M};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::bindings::BINDINGS,
    input_events::InputEvents,
    palette::{Effect, Entry, Palette},
    widgets::input::EditorAction,
};
use std::time::Duration;
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.input_events = InputEvents { kitty: false };
    a.session.snapshot.context.roster = vec![Nick::new("claude").unwrap()];
    a
}
fn key(a: &mut App, code: KeyCode, mods: M) {
    a.handle(Event::Key(KeyEvent::new(code, mods)), Duration::ZERO);
}
fn text(a: &mut App, s: &str) {
    a.input.apply(EditorAction::Insert(s.into())).unwrap();
}
fn entry(a: &App, key: &str) -> Entry {
    Palette::from_app(a)
        .entries
        .into_iter()
        .find(|e| e.key == key)
        .unwrap()
}
fn run(a: &mut App, key: &str) {
    let e = entry(a, key);
    a.run_palette_entry(&e, Duration::ZERO).unwrap();
}
fn contest(a: &mut App, status: &str) -> ContestId {
    let id = ContestId::new();
    a.session.contests.entry(id).or_default().state =
        Some(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Debate,
            state_version: 3,
            status: Text::new(status).unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }));
    id
}
#[test]
fn export_resolves_latest_failed_and_restored_contests_before_path() {
    let mut a = app();
    contest(&mut a, "COMPLETED");
    let latest = contest(&mut a, "FAILED");
    // The same retained states are rebuilt when a room is resumed.
    let states = a.session.contests.clone();
    for restored in [false, true] {
        let mut b = app();
        b.session.contests = states.clone();
        if restored {
            let mut snapshot = b.session.snapshot.clone();
            for (n, view) in states.values().enumerate() {
                let mut event: CommittedEnvelope=serde_json::from_value(serde_json::json!({
                    "version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),"sender":"system","recipients":["me"],"createdAt":"2026-11-29T00:00:00Z","seq":(n+1).to_string(),"acceptedAt":"2026-11-29T00:00:00Z","commitIndex":0,"commitSize":1,"kind":"contest.state","payload":view.state.as_ref().unwrap()
                })).unwrap();
                event.content = EnvelopePayload::ContestState(view.state.clone().unwrap());
                snapshot.events.push(event);
            }
            b.session.restore(snapshot);
        }
        text(&mut b, "/export debate");
        key(&mut b, KeyCode::Enter, M::NONE);
        assert!(b.export_path.is_some());
        assert_eq!(b.export_scope, Some((ExportScope::Debate, Some(latest))));
        key(&mut b, KeyCode::Enter, M::NONE);
        assert_eq!(b.pending_export.as_ref().unwrap().id, Some(latest));
    }
    let mut b = app();
    text(&mut b, "/export debate");
    key(&mut b, KeyCode::Enter, M::NONE);
    assert!(b.export_path.is_none());
    assert!(b.notice.as_deref().unwrap().contains("No debate contest"));
    let mut b = a;
    text(&mut b, &format!("/export debate {latest}"));
    key(&mut b, KeyCode::Enter, M::NONE);
    assert_eq!(b.export_scope, Some((ExportScope::Debate, Some(latest))));
}
#[test]
fn key_search_aliases_clear_and_empty_hint() {
    for q in ["Ctrl+L", "C-l", "ctrl l", " ctrl  + l "] {
        let mut p = Palette::from_app(&app());
        p.query = q.into();
        assert_eq!(p.selected_entry().unwrap().key, "Ctrl+L");
    }
    let mut a = app();
    key(&mut a, KeyCode::Char('p'), M::CONTROL);
    a.handle(Event::Paste("nonesuchxyz".into()), Duration::ZERO);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(screen.contains("Ctrl+U"));
    key(&mut a, KeyCode::Char('u'), M::CONTROL);
    assert!(a.palette.as_ref().unwrap().query.is_empty());
}
#[test]
fn submit_is_truthful_and_structurally_guarded_with_positive_control() {
    let mut direct = app();
    text(&mut direct, "@all explain X");
    key(&mut direct, KeyCode::Enter, M::NONE);
    assert!(
        direct.pending.is_some(),
        "fixture must submit paid work directly"
    );
    let mut a = app();
    text(&mut a, "@all explain X");
    assert!(entry(&a, "Enter").unavailable.is_some());
    let i = BINDINGS
        .iter()
        .position(|b| b.key == "Shift+Enter")
        .unwrap();
    let forged = Entry {
        title: "forged".into(),
        description: String::new(),
        key: "Shift+Enter",
        effect: Effect::Key(i),
        unavailable: None,
    };
    a.run_palette_entry(&forged, Duration::ZERO).unwrap();
    assert!(a.pending.is_none());
    assert!(a.notice.as_deref().unwrap().contains("never sends paid"));
    key(&mut a, KeyCode::Enter, M::NONE);
    assert!(a.pending.is_some(), "replay flag must clear");
}
#[test]
fn palette_edit_run_has_one_recovery_checkpoint() {
    let mut a = app();
    text(&mut a, "preserve this draft");
    for _ in 0..3 {
        run(&mut a, "Backspace");
    }
    run(&mut a, "Ctrl+W");
    key(&mut a, KeyCode::Up, M::NONE);
    assert_eq!(a.input.text(), "preserve this draft");
    assert_eq!(a.input.history_position(), Some((1, 1)));
}
#[test]
fn refused_palette_action_does_not_hide_reason_when_saving_draft() {
    let mut a = app();
    text(&mut a, "draft");
    a.input.accept_submission();
    text(&mut a, "stashed draft");
    key(&mut a, KeyCode::Up, M::NONE);
    text(&mut a, " edited");
    let e = Entry {
        title: "save".into(),
        description: String::new(),
        key: "",
        effect: Effect::Local("/save".into()),
        unavailable: None,
    };
    a.run_palette_entry(&e, Duration::ZERO).unwrap();
    assert!(
        a.notice.as_deref().unwrap().contains("Nothing"),
        "{:?}",
        a.notice
    );
    let mut recovered = Vec::new();
    for _ in 0..4 {
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        recovered.push(a.input.text().to_owned());
    }
    assert!(recovered.contains(&"stashed draft".to_owned()));
    assert!(recovered.contains(&"draft edited".to_owned()));
}

#[test]
fn enter_row_labels_unavailability_instead_of_runs() {
    let a = app();
    let e = entry(&a, "Enter");
    let p = Palette {
        entries: vec![e],
        ..Palette::default()
    };
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
    squad_tui::widgets::palette::render(&p, buffer.area, &mut buffer);
    let screen = buffer
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(screen.contains("unavailable Enter"));
    assert!(screen.contains("Submit from the composer"));
}
#[test]
fn palette_recovery_preserves_edited_recall_and_stash_and_new_runs() {
    let mut a = app();
    text(&mut a, "sent");
    a.input.accept_submission();
    text(&mut a, "stash");
    key(&mut a, KeyCode::Up, M::NONE);
    text(&mut a, " edited");
    run(&mut a, "Backspace");
    run(&mut a, "Backspace");
    a.input.restore_draft();
    assert_eq!(a.input.text(), "stash");
    a.input.apply(EditorAction::HistoryPrevious).unwrap();
    assert_eq!(a.input.text(), "sent edited");
    let mut b = app();
    text(&mut b, "draft");
    run(&mut b, "Backspace");
    key(&mut b, KeyCode::Char('!'), M::NONE);
    run(&mut b, "Backspace");
    b.input.apply(EditorAction::HistoryPrevious).unwrap();
    assert_eq!(b.input.text(), "draf!");
    b.input.apply(EditorAction::HistoryPrevious).unwrap();
    assert_eq!(b.input.text(), "draft");
}

#[test]
fn leftover_clearing_recalled_input_ends_history_navigation_and_preserves_draft() {
    let mut a = app();
    a.input.seed_history(&["old one".into(), "old two".into()]);
    text(&mut a, "unsent draft");
    key(&mut a, KeyCode::Up, M::NONE);
    assert!(a.input.history_position().is_some());
    key(&mut a, KeyCode::Char('u'), M::CONTROL);
    assert_eq!(a.input.text(), "");
    a.handle(Event::Paste("replacement".into()), Duration::ZERO);
    assert_eq!(a.input.text(), "replacement");
    assert_eq!(a.input.history_position(), None);
    // The former stashed draft is still recoverable from Up history.
    key(&mut a, KeyCode::Home, M::NONE);
    key(&mut a, KeyCode::Up, M::NONE);
    assert_eq!(a.input.text(), "unsent draft");
}
