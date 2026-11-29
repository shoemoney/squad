use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{
        HelpContext,
        bindings::{self, Action},
    },
    palette::{Effect, Palette, rank},
    widgets::{
        help::HelpState,
        input::{EditorAction, InputState},
    },
};
use std::time::Duration;
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn open(app: &mut App) {
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
}
fn query(app: &mut App, query: &str) {
    app.handle(Event::Paste(query.into()), Duration::ZERO);
}
#[test]
fn palette_inventory_covers_commands_modes_settings_and_context_bindings() {
    let mut app = app();
    app.session
        .snapshot
        .context
        .vars
        .insert(squad_protocol::VariableName::Rounds, 3);
    let palette = Palette::from_app(&app);
    for (command, usage) in squad_protocol::parser::SLASH_COMMANDS {
        assert!(
            palette
                .entries
                .iter()
                .any(|e| e.title == *command && e.description.contains(usage))
        );
    }
    for mode in squad_protocol::parser::Verb::NAMES {
        assert!(
            palette
                .entries
                .iter()
                .any(|e| e.title == format!("Start ${mode} …"))
        );
    }
    for spec in squad_protocol::parser::VARIABLE_INVENTORY {
        assert!(
            palette
                .entries
                .iter()
                .any(|e| e.effect == Effect::Insert(format!("/set {} ", spec.name.as_str())))
        );
    }
    assert!(
        palette
            .entries
            .iter()
            .any(|e| e.title == "Set ROUNDS (now 3, 1–20)")
    );
    for b in bindings::BINDINGS.iter().filter(|b| {
        b.action != Action::Palette && b.context.is_none_or(|c| c == app.help_context())
    }) {
        assert!(palette.entries.iter().any(|e| e.key == b.key));
    }
}
#[test]
fn palette_ranking_prefix_word_then_subsequence() {
    assert_eq!(rank("mo", "Models"), Some(0));
    assert_eq!(rank("mo", "Help: Models"), Some(1));
    assert_eq!(rank("mo", "Message options"), Some(2));
    assert_eq!(rank("xyz", "Models"), None);
    let mut palette = Palette::from_app(&app());
    palette.query = "mo".into();
    let ranks: Vec<_> = palette
        .matches()
        .iter()
        .map(|i| rank("mo", &palette.entries[*i].title).unwrap())
        .collect();
    assert!(ranks.windows(2).all(|w| w[0] <= w[1]));
}
#[test]
fn palette_runs_models_and_help_but_inserts_contests_and_stashes_draft() {
    let mut app = app();
    let _ = app.input.apply(EditorAction::Insert("keep me".into()));
    open(&mut app);
    query(&mut app, "Models");
    press(&mut app, KeyCode::Enter);
    assert!(app.participant_details);
    assert_eq!(app.input.text(), "keep me");
    open(&mut app);
    query(&mut app, "Start $debate");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.input.text(), "@all $debate ");
    assert!(app.focus_input);
    assert!(!app.participant_details);
    assert!(app.pending.is_none());
    // The insert ends at the cursor and leaves the previous draft in editor history.
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.input.text(), "@all $debate x");
    let _ = app.input.apply(EditorAction::HistoryPrevious);
    assert_eq!(app.input.text(), "keep me");
    open(&mut app);
    query(&mut app, "Help: Room composer");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.help.as_ref().unwrap().context, HelpContext::Composer);
}
#[test]
fn palette_unavailable_explains_without_dispatch() {
    let mut app = app();
    open(&mut app);
    query(&mut app, "Grid");
    press(&mut app, KeyCode::Enter);
    assert!(
        app.palette
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("Crosscheck")
    );
    assert!(app.pending.is_none());
    let palette = Palette::from_app(&app);
    for e in palette.entries.iter().filter(|e| matches!(e.effect, Effect::Key(i) if matches!(bindings::BINDINGS[i].action, Action::Confirm | Action::Regenerate | Action::Retry))) { assert!(e.unavailable.is_some()); }
}
#[test]
fn palette_owns_keys_paste_pages_escape_and_release() {
    let mut app = app();
    let _ = app.input.apply(EditorAction::Insert("draft".into()));
    open(&mut app);
    press(&mut app, KeyCode::Char('q'));
    assert!(!app.quit);
    assert_eq!(app.input.text(), "draft");
    query(&mut app, "\n");
    assert_eq!(app.palette.as_ref().unwrap().query, "q ");
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.palette.as_ref().unwrap().selected, 10);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.palette.as_ref().unwrap().selected, 0);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.palette.as_ref().unwrap().selected, 1);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.palette.as_ref().unwrap().selected, 0);
    press(&mut app, KeyCode::F(8));
    assert!(!app.participant_details);
    press(&mut app, KeyCode::Esc);
    assert!(app.palette.is_none());
    assert_eq!(app.input.text(), "draft");
    assert!(app.pending.is_none());
}
#[test]
fn palette_ctrl_p_from_every_focus_surface_and_renders_at_80x24() {
    for surface in 0..10 {
        let mut app = app();
        match surface {
            0 => {}
            1 => app.focus_input = false,
            2 => app.help = Some(HelpState::new(HelpContext::Composer)),
            3 => app.search_open = true,
            4 => app.export_path = Some(InputState::new()),
            5 => app.participant_details = true,
            6 => app.debug_open = true,
            7 => app.transient = Some("settings".into()),
            8 => app.action_menu = true,
            _ => app.completion_open = true,
        }
        open(&mut app);
        assert!(app.palette.is_some(), "surface {surface}");
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Filter:"));
        assert!(text.contains("runs"));
        assert!(text.contains("Enter run / insert"));
        press(&mut app, KeyCode::Esc);
        assert!(app.palette.is_none());
    }
}

#[test]
fn palette_local_commands_run_and_argument_commands_only_insert() {
    let mut app = app();
    open(&mut app);
    query(&mut app, "/who");
    assert_eq!(
        app.palette
            .as_ref()
            .unwrap()
            .selected_entry()
            .unwrap()
            .effect
            .label(),
        "runs"
    );
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.pending, Some(squad_protocol::Request::Who)));
    for (query_text, expected) in [("Set ROUNDS", "/set ROUNDS "), ("/export", "/export ")] {
        let mut app = self::app();
        open(&mut app);
        query(&mut app, query_text);
        assert_eq!(
            app.palette
                .as_ref()
                .unwrap()
                .selected_entry()
                .unwrap()
                .effect
                .label(),
            "inserts"
        );
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.input.text(), expected);
        assert!(app.pending.is_none());
    }
}

#[test]
fn palette_requires_reply_targets_and_unavailable_save_explains() {
    let mut app = app();
    app.focus_input = false;
    let palette = Palette::from_app(&app);
    for action in [
        Action::Copy,
        Action::Enter,
        Action::Select,
        Action::Stop,
        Action::Cancel,
    ] {
        let entry = palette
            .entries
            .iter()
            .find(|e| matches!(e.effect, Effect::Key(i) if bindings::BINDINGS[i].action == action))
            .unwrap();
        assert!(entry.unavailable.is_some(), "{action:?}");
    }
    open(&mut app);
    query(&mut app, "/save");
    assert_eq!(
        app.palette
            .as_ref()
            .unwrap()
            .selected_entry()
            .unwrap()
            .effect
            .label(),
        "runs"
    );
    press(&mut app, KeyCode::Enter);
    assert!(app.palette.as_ref().unwrap().notice.is_some()); // No report exists in this empty fixture.
    assert!(app.pending.is_none());
}

#[test]
fn palette_preserves_quit_and_respects_small_viewports() {
    let mut a = app();
    open(&mut a);
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(a.quit);
    let mut a = app();
    open(&mut a);
    a.handle(Event::Resize(79, 24), Duration::ZERO);
    assert!(a.palette.is_none());
    open(&mut a);
    assert!(a.palette.is_none());
    a.handle(Event::Resize(80, 24), Duration::ZERO);
    open(&mut a);
    assert!(a.palette.is_some());
    let mut terminal = Terminal::new(TestBackend::new(80, 23)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    assert!(a.palette.is_none());
    open(&mut a);
    assert!(a.palette.is_none());
}

#[test]
fn binding_inventory_has_unique_context_keys_and_no_stale_build_claims() {
    for (i, b) in bindings::BINDINGS.iter().enumerate() {
        assert!(
            !b.description.contains("in this build"),
            "{}: {}",
            b.key,
            b.description
        );
        assert!(
            !bindings::BINDINGS[..i]
                .iter()
                .any(|old| old.context == b.context && old.key == b.key),
            "duplicate {:?} {}",
            b.context,
            b.key
        );
    }
}

fn listed(a: &App, key: &str) -> Vec<Option<String>> {
    Palette::from_app(a)
        .entries
        .into_iter()
        .filter(|e| e.key == key)
        .map(|e| e.unavailable)
        .collect()
}

fn availability(a: &App, key: &str) -> Vec<Option<String>> {
    let found = listed(a, key);
    assert!(!found.is_empty(), "no palette entry for {key}");
    found
}

#[test]
fn working_redraw_and_composer_bindings_are_available() {
    let a = app();
    for key in [
        "Ctrl+L",
        "Ctrl+J",
        "Up / Down",
        "Esc",
        "Ctrl+R",
        "Ctrl+U",
        "Tab",
        "Ctrl+W",
        "Ctrl+K",
        "Ctrl+E",
        "Alt+Up",
        "Alt+Down",
        "Ctrl+A",
        "Shift+Tab",
    ] {
        for unavailable in availability(&a, key) {
            assert!(unavailable.is_none(), "{key}: {unavailable:?}");
        }
    }
}

#[test]
fn composer_editing_keys_are_unavailable_where_pressing_them_does_nothing() {
    // Always listed; usable only while an editor has the keyboard.
    let global = [
        "Ctrl+U",
        "Tab",
        "Ctrl+W",
        "Ctrl+K",
        "Ctrl+E",
        "Alt+Up",
        "Alt+Down",
        "Shift+Enter",
    ];
    // Listed only in the composer context.
    let contextual = ["Ctrl+J", "Ctrl+A", "Alt+Enter", "Shift+Tab", "Shift+Left"];
    let still_work = ["Ctrl+L", "Up", "Down", "Esc", "Ctrl+F", "Ctrl+C"];
    let mut transcript = app();
    press(&mut transcript, KeyCode::F(6));
    assert!(!transcript.composer_active());
    let mut plan = app();
    pending_plan(&mut plan);
    assert!(!plan.composer_active());
    for surface in [&transcript, &plan] {
        for key in global {
            assert!(
                availability(surface, key).iter().all(Option::is_some),
                "{key} does nothing outside the composer"
            );
        }
        for key in contextual {
            assert!(
                listed(surface, key).iter().all(Option::is_some),
                "{key} does nothing outside the composer"
            );
        }
    }
    for key in still_work {
        for unavailable in availability(&transcript, key) {
            assert!(unavailable.is_none(), "{key}: {unavailable:?}");
        }
    }
    let composer = app();
    assert!(composer.composer_active());
    for key in global.into_iter().chain(contextual) {
        assert!(
            availability(&composer, key).iter().all(Option::is_none),
            "{key} works in the composer"
        );
    }
}

#[test]
fn keys_that_never_act_in_the_current_context_are_unavailable() {
    let a = app();
    assert!(availability(&a, "Mouse wheel").iter().all(Option::is_some));
    assert!(availability(&a, "Left click").iter().all(Option::is_some));
    let mut transcript = app();
    press(&mut transcript, KeyCode::F(6));
    assert!(availability(&transcript, "/").iter().all(Option::is_some));
}

fn recalled_draft() -> App {
    let mut a = app();
    a.input
        .apply(EditorAction::Insert("old submission".into()))
        .unwrap();
    a.input.accept_submission();
    a.input
        .apply(EditorAction::Insert("real draft".into()))
        .unwrap();
    a.input.apply(EditorAction::HistoryPrevious).unwrap();
    assert_eq!(a.input.text(), "old submission");
    a
}

#[test]
fn palette_and_help_save_real_draft_after_history_recall() {
    for path in ["Start $debate", "/who", "help"] {
        let mut a = recalled_draft();
        if path == "help" {
            a.help = Some(HelpState::new(HelpContext::Debate));
        } else {
            open(&mut a);
            query(&mut a, path);
        }
        press(&mut a, KeyCode::Enter);
        assert!(a.notice.as_ref().unwrap().contains("Draft saved"), "{path}");
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        if path == "/who" {
            assert_eq!(a.input.text(), "/who");
            a.input.apply(EditorAction::HistoryPrevious).unwrap();
        }
        assert_eq!(a.input.text(), "real draft", "{path}");
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        assert_eq!(a.input.text(), "old submission", "{path}");
    }
}

/// History entries newest first, walking back from wherever the composer is.
fn history_newest_first(a: &mut App) -> Vec<String> {
    let mut seen = Vec::new();
    loop {
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        seen.push(a.input.text().to_string());
        if a.input.history_position().is_some_and(|(at, _)| at == 1) {
            return seen;
        }
    }
}

fn recalled(stash: &str, edit: Option<&str>) -> App {
    let mut a = app();
    a.input
        .apply(EditorAction::Insert("old submission".into()))
        .unwrap();
    a.input.accept_submission();
    if !stash.is_empty() {
        a.input.apply(EditorAction::Insert(stash.into())).unwrap();
    }
    a.input.apply(EditorAction::HistoryPrevious).unwrap();
    if let Some(edit) = edit {
        a.input.apply(EditorAction::Insert(edit.into())).unwrap();
    }
    a
}

/// (stash, edit, newest-first history, notice)
type SaveCase<'a> = (&'a str, Option<&'a str>, &'a [&'a str], Option<&'a str>);

#[test]
fn replacing_the_composer_saves_every_typed_text_for_palette_and_help_paths() {
    // (stash, edit, newest-first history before any local submission, notice)
    let cases: [SaveCase; 4] = [
        (
            "real draft",
            None,
            &["real draft", "old submission"],
            Some("Draft saved"),
        ),
        (
            "real draft",
            Some(" v2"),
            &["real draft", "old submission v2", "old submission"],
            Some("Draft and edited entry saved"),
        ),
        (
            "",
            Some(" v2"),
            &["old submission v2", "old submission"],
            Some("Edited entry saved"),
        ),
        ("", None, &["old submission"], None),
    ];
    for path in ["Start $debate", "/who", "help"] {
        for (stash, edit, history, notice) in cases {
            let mut a = recalled(stash, edit);
            if path == "help" {
                a.help = Some(HelpState::new(HelpContext::Debate));
            } else {
                open(&mut a);
                query(&mut a, path);
            }
            a.notice = None;
            press(&mut a, KeyCode::Enter);
            match notice {
                Some(text) => assert!(
                    a.notice.as_deref().is_some_and(|n| n.contains(text)),
                    "{path} {stash:?} {edit:?}: {:?}",
                    a.notice
                ),
                None => assert!(a.notice.is_none(), "{path}: {:?}", a.notice),
            }
            let mut seen = history_newest_first(&mut a);
            if path == "/who" {
                assert_eq!(seen.remove(0), "/who");
            }
            assert_eq!(seen, history, "{path} {stash:?} {edit:?}");
        }
    }
}

fn pending_plan(a: &mut App) {
    use squad_protocol::*;
    a.session.snapshot.preflights = vec![PendingPreflight::Debate(DebatePreflight {
        judge_only: false,
        debate_id: DebateId::new(),
        plan_id: PlanId::new(),
        expires_at: std::time::SystemTime::now().into(),
        estimate: DebateEstimate {
            estimated_usd: 1.0,
            reserved_usd: 1.0,
            remaining_usd: 10.0,
            model_calls: 1,
        },
        judge_model: None,
        warning: None,
        confirmation_required: true,
        debaters: [Nick::new("a").unwrap(), Nick::new("b").unwrap()],
        rounds: 1,
        judge_requested: true,
        opening_round_required: true,
    })];
}

#[test]
fn pending_plan_or_ack_blocks_every_palette_insert_and_local_without_touching_draft() {
    for plan in [false, true] {
        let mut a = recalled_draft();
        if plan {
            pending_plan(&mut a);
        } else {
            a.awaiting_ack = true;
        }
        let p = Palette::from_app(&a);
        for e in p
            .entries
            .iter()
            .filter(|e| matches!(e.effect, Effect::Insert(_) | Effect::Local(_)))
        {
            assert!(e.unavailable.is_some(), "{}", e.title);
        }
        open(&mut a);
        query(&mut a, "Start $debate");
        press(&mut a, KeyCode::Enter);
        assert_eq!(a.input.text(), "old submission");
        assert!(a.palette.as_ref().unwrap().notice.is_some());
        a.input.restore_draft();
        assert_eq!(a.input.text(), "real draft");
        assert!(a.pending.is_none());
    }
}

#[test]
fn confirm_help_labels_q_as_cancel_and_q_cancels_plan() {
    let b = bindings::BINDINGS
        .iter()
        .find(|b| b.context == Some(HelpContext::Confirm) && b.key == "q")
        .unwrap();
    assert_eq!(b.description, "Cancel plan");
    let mut a = app();
    pending_plan(&mut a);
    press(&mut a, KeyCode::Char('q'));
    assert!(matches!(
        a.pending,
        Some(squad_protocol::Request::DebateCancel { .. })
    ));
}

#[test]
fn palette_clears_background_and_snapshot() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let area = Rect::new(0, 0, 80, 24);
    let mut buf = Buffer::empty(area);
    for cell in &mut buf.content {
        cell.set_symbol("X");
    }
    squad_tui::widgets::palette::render(&Palette::from_app(&app()), area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), " ");
    let screen = (0..24)
        .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    insta::assert_snapshot!("palette_80x24", screen);
}
