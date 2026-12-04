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
    assert!(
        palette
            .entries
            .iter()
            .any(|e| e.title == "Help" && e.key == "F1")
    );
    assert!(!palette.entries.iter().any(|e| e.key == "F1 / ?"));
    for b in bindings::BINDINGS.iter().filter(|b| {
        !matches!(b.action, Action::Palette | Action::Setup)
            && !(b.action == Action::Help && b.key == "?")
            && b.code != KeyCode::Null
            && b.context.is_none_or(|c| c == app.help_context())
    }) {
        assert!(
            palette
                .entries
                .iter()
                .any(|e| e.key == b.key || e.key.split('/').any(|key| key.trim() == b.key))
        );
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
        let action = if app
            .palette
            .as_ref()
            .unwrap()
            .selected_entry()
            .unwrap()
            .unavailable
            .is_some()
        {
            "Enter why unavailable"
        } else {
            "Enter selected available row"
        };
        assert!(text.contains(action));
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

fn with_kitty(kitty: bool) -> App {
    let mut a = app();
    a.input_events = squad_tui::input_events::InputEvents { kitty };
    a
}

fn with_history(mut a: App) -> App {
    a.input
        .apply(EditorAction::Insert("older submission".into()))
        .unwrap();
    a.input.accept_submission();
    a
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
        "Ctrl+A",
        "Shift+Tab",
    ] {
        for unavailable in availability(&a, key) {
            assert!(unavailable.is_none(), "{key}: {unavailable:?}");
        }
    }
}

#[test]
fn history_keys_are_available_only_when_they_would_recall_something() {
    let empty = app();
    assert!(availability(&empty, "Alt+Up").iter().all(Option::is_some));
    assert!(availability(&empty, "Alt+Down").iter().all(Option::is_some));
    let mut a = with_history(app());
    assert!(availability(&a, "Alt+Up").iter().all(Option::is_none));
    assert!(availability(&a, "Alt+Down").iter().all(Option::is_some));
    a.input.apply(EditorAction::HistoryPrevious).unwrap();
    assert!(
        availability(&a, "Alt+Down").iter().all(Option::is_none),
        "a recalled entry has a newer neighbour: the stashed draft"
    );
    assert!(
        availability(&a, "Alt+Up").iter().all(Option::is_some),
        "already at the oldest entry"
    );
}

#[test]
fn shift_enter_is_a_newline_only_with_kitty_or_in_search() {
    // Without the kitty protocol Shift+Enter is a plain Enter, which submits.
    let plain = with_kitty(false);
    let reasons = availability(&plain, "Shift+Enter");
    assert!(reasons.iter().all(Option::is_some), "{reasons:?}");
    assert!(
        reasons.iter().flatten().any(|r| r.contains("Ctrl+J")),
        "{reasons:?}"
    );
    let kitty = with_kitty(true);
    assert!(
        availability(&kitty, "Shift+Enter")
            .iter()
            .all(Option::is_none)
    );
    let mut search = with_kitty(false);
    app_key(&mut search, KeyCode::Char('f'), KeyModifiers::CONTROL);
    assert!(search.search_open);
    assert!(
        availability(&search, "Shift+Enter")
            .iter()
            .all(Option::is_none)
    );
}

fn app_key(a: &mut App, code: KeyCode, mods: KeyModifiers) {
    a.handle(Event::Key(KeyEvent::new(code, mods)), Duration::ZERO);
}

#[test]
fn composer_editing_keys_are_unavailable_where_pressing_them_does_nothing() {
    // Always listed; usable only while an editor has the keyboard.
    let global = ["Ctrl+U", "Tab", "Ctrl+W", "Ctrl+K", "Ctrl+E"];
    // Listed only in the composer context.
    let contextual = ["Ctrl+J", "Ctrl+A", "Alt+Enter", "Shift+Tab", "Shift+Left"];
    let still_work = ["Ctrl+L", "Up", "Down", "Esc", "Ctrl+F", "Ctrl+C"];
    let composer = app();
    assert!(composer.composer_active());
    for key in global.into_iter().chain(contextual) {
        assert!(
            availability(&composer, key).iter().all(Option::is_none),
            "{key} works in the composer"
        );
    }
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
                listed(surface, key).is_empty(),
                "{key} is a composer-context entry and is not listed here"
            );
        }
    }
    for key in still_work {
        for unavailable in availability(&transcript, key) {
            assert!(unavailable.is_none(), "{key}: {unavailable:?}");
        }
    }
}

#[test]
fn ctrl_u_clears_the_export_path_and_tab_needs_a_suggestion() {
    let mut a = app();
    let mut editor = InputState::new();
    editor
        .apply(EditorAction::Insert("notes/out.md".into()))
        .unwrap();
    a.export_path = Some(editor);
    for unavailable in availability(&a, "Ctrl+U") {
        assert!(unavailable.is_none(), "{unavailable:?}");
    }
    app_key(&mut a, KeyCode::Char('u'), KeyModifiers::CONTROL);
    assert_eq!(a.export_path.as_ref().unwrap().text(), "");
    assert!(availability(&a, "Tab").iter().all(Option::is_some));
    a.export_alternative = Some("notes/out-2.md".into());
    assert!(availability(&a, "Tab").iter().all(Option::is_none));
    app_key(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(a.export_path.as_ref().unwrap().text(), "notes/out-2.md");
}

#[test]
fn slash_filters_topics_inside_help_and_nowhere_else() {
    let mut a = app();
    assert!(availability(&a, "/").iter().all(Option::is_some));
    press(&mut a, KeyCode::F(1));
    assert!(a.help.is_some());
    assert!(availability(&a, "/").iter().all(Option::is_none));
    app_key(&mut a, KeyCode::Char('/'), KeyModifiers::NONE);
    assert!(a.help.as_ref().unwrap().filtering, "the key really filters");
    assert!(availability(&a, "/").iter().all(Option::is_some));
}

/// Everything a swallowed key would otherwise have changed.
fn fingerprint(a: &App) -> String {
    format!(
        "{} {} {:?} {} {} {} {} {:?} {:?} {} {}",
        a.focus_input,
        a.input.text(),
        a.notice,
        a.search_open,
        a.debug_open,
        a.participant_details,
        a.action_menu,
        a.transient,
        a.msg_focus,
        a.help.is_some(),
        a.pending.is_some(),
    )
}

#[test]
fn read_only_surfaces_offer_exactly_the_keys_they_let_through() {
    type Surface = (&'static str, fn() -> App);
    let surfaces: [Surface; 5] = [
        ("pending plan", || {
            let mut a = app();
            pending_plan(&mut a);
            a
        }),
        ("debug panel", || {
            let mut a = app();
            press(&mut a, KeyCode::F(12));
            a
        }),
        ("participants panel", || {
            let mut a = app();
            press(&mut a, KeyCode::F(8));
            a
        }),
        ("action menu", || {
            let mut a = app();
            a.action_menu = true;
            a
        }),
        ("transient overlay", || {
            let mut a = app();
            a.transient = Some("overlay".into());
            a
        }),
    ];
    let keys = [
        "F6", "PgUp", "PgDn", "End", "Up", "Down", "Ctrl+F", "Ctrl+Y",
    ];
    for (name, build) in surfaces {
        let surface = build();
        assert!(surface.read_only_surface(), "{name}");
        for key in keys {
            let entries = Palette::from_app(&surface)
                .entries
                .into_iter()
                .filter(|e| e.key == key)
                .collect::<Vec<_>>();
            assert!(!entries.is_empty(), "{name}: no entry for {key}");
            for entry in entries {
                let Effect::Key(i) = entry.effect else {
                    panic!("{key} is a key entry");
                };
                let binding = &bindings::BINDINGS[i];
                let mut pressed = build();
                let before = fingerprint(&pressed);
                app_key(&mut pressed, binding.code, binding.modifiers);
                let acted = fingerprint(&pressed) != before;
                if entry.unavailable.is_none() {
                    // Offered keys must be ones the surface lets through.
                    assert!(
                        matches!((name, key), ("participants panel", "Up" | "Down")) || acted,
                        "{name}: {key} is offered but does nothing"
                    );
                } else {
                    assert!(!acted, "{name}: {key} is refused but acts");
                }
            }
        }
    }
    // The documented exceptions stay available.
    let mut participants = app();
    press(&mut participants, KeyCode::F(8));
    assert!(
        availability(&participants, "Up")
            .iter()
            .all(Option::is_none)
    );
    assert!(
        availability(&participants, "Down")
            .iter()
            .all(Option::is_none)
    );
    assert!(
        availability(&participants, "F6")
            .iter()
            .all(Option::is_some)
    );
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
fn palette_draws_only_its_own_rectangle_and_snapshot() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let area = Rect::new(0, 0, 80, 24);
    let mut buf = Buffer::empty(area);
    for cell in &mut buf.content {
        cell.set_symbol("X");
    }
    squad_tui::widgets::palette::render(&Palette::from_app(&app()), area, &mut buf);
    // What is behind the palette is left for the caller to dim; only its own rectangle is cleared.
    assert_eq!(buf[(0, 0)].symbol(), "X");
    let modal = squad_tui::widgets::palette::modal_rect(area);
    assert_eq!(buf[(modal.x, modal.y)].symbol(), "┌");
    assert_eq!(buf[(modal.x + 1, modal.y + 2)].symbol(), " ");
    let screen = (0..24)
        .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    insta::assert_snapshot!("palette_80x24", screen);
}
