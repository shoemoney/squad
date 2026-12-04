use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    guided::{Door, Screen},
};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.snapshot.context.roster = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    app.open_start_menu();
    app
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn paste(app: &mut App, text: &str) {
    app.handle(Event::Paste(text.into()), Duration::ZERO);
}
fn frame(app: &mut App, w: u16, h: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    term.backend()
        .buffer()
        .content
        .chunks(w as usize)
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn doors_build_parser_checked_contest_requests() {
    for (door, expected, input) in [
        ('p', "tournament", "Propose a service"),
        (
            'b',
            "blow_it_up",
            "All requests are accepted without authentication.",
        ),
    ] {
        let mut a = app();
        key(&mut a, KeyCode::Char(door));
        key(&mut a, KeyCode::Enter);
        paste(&mut a, input);
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.guided.screen, Some(Screen::Participants(..))));
        key(&mut a, KeyCode::Enter);
        assert!(a.guided.screen.is_none());
        assert!(a.pending.is_some(), "{} {:?}", expected, a.notice);
        assert!(
            matches!(&a.pending,Some(Request::UserMessage{input,..}) if input.text.as_str().contains(expected))
        );
    }
}

#[test]
fn pasted_cr_material_keeps_negotiate_sections_separate_through_admission() {
    for material in [
        "Our goal\r--\rTheir position",
        "Our goal\r\n--\rTheir position",
    ] {
        let mut a = app();
        a.guided.screen = Some(Screen::Input(Door::Build, "$negotiate".into()));
        paste(&mut a, material);
        assert_eq!(a.input.text(), "Our goal\n--\nTheir position");
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.guided.screen, Some(Screen::Participants(..))));
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(&a.pending, Some(Request::UserMessage { input, .. })
            if input.text.as_str().contains("Our goal\n--\nTheir position"))
        );
    }
}
#[test]
fn crosscheck_guidance_preserves_plan_then_goal_at_admission() {
    for width in [80, 120] {
        let mut a = app();
        a.guided.screen = Some(Screen::Input(Door::Break, "$crosscheck".into()));
        let shown = frame(&mut a, width, 24);
        let plan_hint = shown.find("Plan to audit").expect("plan hint is visible");
        let goal_hint = shown.find("your goal").expect("goal hint is visible");
        assert!(plan_hint < goal_hint, "{shown}");
        paste(
            &mut a,
            "Retry failed requests twice.\n--\nKeep latency under one second.",
        );
        key(&mut a, KeyCode::Enter);
        assert!(matches!(a.guided.screen, Some(Screen::Participants(..))));
        key(&mut a, KeyCode::Enter);
        let Some(Request::UserMessage {
            parsed:
                squad_protocol::parser::ParsedInput::Crosscheck {
                    plan: squad_protocol::parser::PlanSource::Pasted { text },
                    goal_constraints: Some(goal),
                    ..
                },
            ..
        }) = a.pending
        else {
            panic!("Crosscheck request missing");
        };
        assert_eq!(text.as_str(), "Retry failed requests twice.");
        assert_eq!(goal.as_str(), "Keep latency under one second.");
    }
}

#[test]
fn every_mode_appears_once_and_can_submit_valid_input() {
    let build = squad_tui::guided::modes(Door::Build);
    let break_modes = squad_tui::guided::modes(Door::Break);
    assert_eq!(
        build.len() + break_modes.len(),
        19,
        "doors list canonical modes once; aliases stay available in completion"
    );
    assert!(
        squad_tui::typeahead::MODES
            .iter()
            .any(|(m, _)| *m == "$why_it_fails")
    );
    assert!(!break_modes.iter().any(|(m, _)| *m == "$why_it_fails"));
    assert!(build.iter().any(|(m, _)| *m == "$census"));
    for (m, _) in squad_tui::typeahead::MODES {
        let mut a = app();
        let d = squad_tui::guided::door(m);
        a.guided.screen = Some(Screen::Input(d, (*m).into()));
        let input = match *m {
            "$trace" => "Retention\n--\nRecords are retained for thirty days.",
            "$crosscheck" => "Maintain service\n--\nKeep the service available; no extra staff.",
            "$rank" => "user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
            "$tune" => "PROMPT answer clearly\n--\nprovide helpful concise answers",
            "$negotiate" => "Reliable delivery -- Supplier needs cash",
            _ => "Build a database service",
        };
        paste(&mut a, input);
        key(&mut a, KeyCode::Enter);
        key(&mut a, KeyCode::Enter);
        assert!(a.pending.is_some(), "{m}: {:?}", a.notice);
    }
}
#[test]
fn back_and_escape_at_each_step_and_normal_command_escape() {
    for door in ['p', 'b'] {
        let mut a = app();
        key(&mut a, KeyCode::Char(door));
        key(&mut a, KeyCode::Enter);
        paste(&mut a, "A plan");
        key(&mut a, KeyCode::Enter);
        key(&mut a, KeyCode::Esc);
        assert!(matches!(a.guided.screen, Some(Screen::Input(..))));
        assert!(!a.input.text().is_empty());
        key(&mut a, KeyCode::Esc);
        assert!(matches!(a.guided.screen, Some(Screen::Modes(..))));
        key(&mut a, KeyCode::Char('q'));
        assert_eq!(a.guided.screen, Some(Screen::Start));
        key(&mut a, KeyCode::Esc);
        assert!(a.guided.screen.is_none());
        assert!(a.pending.is_none());
    }
    for screen in [
        Screen::Start,
        Screen::Modes(Door::Build),
        Screen::Input(Door::Build, "$tournament".into()),
        Screen::Participants(Door::Break, "$blow_it_up".into(), "A plan".into()),
        Screen::Offer,
    ] {
        for escape in [KeyCode::Char('$'), KeyCode::Char('@'), KeyCode::F(1)] {
            let mut a = app();
            a.guided.screen = Some(screen.clone());
            key(&mut a, escape);
            assert!(a.pending.is_none());
            if escape == KeyCode::F(1) {
                assert_eq!(a.guided.screen.as_ref(), Some(&screen));
                assert!(a.help.is_some());
                key(&mut a, KeyCode::Esc);
                assert!(a.help.is_none() && a.pending.is_none());
                assert_eq!(a.guided.screen.as_ref(), Some(&screen));
            } else {
                assert!(a.guided.screen.is_none(), "{screen:?} {escape:?}");
            }
            assert!(a.pending.is_none());
        }
        let mut a = app();
        a.guided.screen = Some(screen.clone());
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert_eq!(a.guided.screen, Some(screen));
        assert!(a.palette.is_some());
    }
}
#[test]
fn expert_toggle_palette_and_persistence_and_flags() {
    let root = tempfile::tempdir().unwrap();
    let mut a = app();
    a.configure_guidance(root.path(), None);
    a.open_start_menu();
    let binding = squad_tui::palette::Palette::from_app(&a)
        .entries
        .into_iter()
        .find(|e| e.description.contains("expert / guided"))
        .unwrap();
    a.run_palette_entry(&binding, Duration::ZERO).unwrap();
    assert!(!a.guided_menus_enabled());
    assert!(frame(&mut a, 80, 24).contains(squad_tui::guided::COMPACT));
    key(&mut a, KeyCode::Char('c'));
    assert!(!frame(&mut a, 80, 24).contains("Ask everyone:"));
    let mut next = app();
    next.configure_guidance(root.path(), None);
    assert!(!next.guided_menus_enabled());
    next.configure_guidance(root.path(), Some(true));
    assert!(next.guided_menus_enabled());
    next.configure_guidance(root.path(), Some(false));
    next.open_start_menu();
    assert!(!next.guided_menus_enabled());
    key(&mut next, KeyCode::Char('p'));
    assert!(matches!(
        next.guided.screen,
        Some(Screen::Modes(Door::Build))
    ));
}
fn complete(a: &mut App, id: ContestId) {
    a.session.contests.insert(
        id,
        squad_tui::session::ContestView {
            state: Some(ContestState::Generic(GenericContestState {
                contest_id: id,
                kind: ContestKind::Crosscheck,
                state_version: 1,
                status: Text::new("COMPLETE").unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            })),
            ..Default::default()
        },
    );
    a.track_completed_contests();
}
#[test]
fn offer_after_three_successes_once_for_every_answer_and_reopen() {
    for answer in [
        KeyCode::Char('y'),
        KeyCode::Char('n'),
        KeyCode::Char('d'),
        KeyCode::Esc,
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut a = app();
        a.configure_guidance(root.path(), None);
        for _ in 0..2 {
            complete(&mut a, ContestId::new());
            assert_ne!(a.guided.screen, Some(Screen::Offer));
        }
        complete(&mut a, ContestId::new());
        assert_eq!(a.guided.screen, Some(Screen::Offer));
        let ids = a.guided.completed.clone();
        a.track_completed_contests();
        assert_eq!(a.guided.completed, ids);
        key(&mut a, answer);
        assert!(a.guided.answered_offer);
        complete(&mut a, ContestId::new());
        assert_eq!(
            a.guided.screen,
            if answer == KeyCode::Char('y') {
                None
            } else {
                Some(Screen::Start)
            }
        );
        let mut b = app();
        b.configure_guidance(root.path(), None);
        b.track_completed_contests();
        assert_ne!(b.guided.screen, Some(Screen::Offer));
        assert_eq!(b.guided_menus_enabled(), answer != KeyCode::Char('y'));
    }
}
#[test]
fn input_file_and_invalid_path_recovery_and_participant_selection() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("plan.md");
    std::fs::write(&path, "All requests are accepted.").unwrap();
    let mut a = app();
    a.guided.screen = Some(Screen::Input(Door::Break, "$blow_it_up".into()));
    paste(&mut a, "file:/does-not-exist");
    key(&mut a, KeyCode::Enter);
    assert!(a.notice.as_ref().unwrap().contains("Esc goes back"));
    assert!(a.pending.is_none());
    assert!(frame(&mut a, 80, 24).contains("Cannot inspect that file."));
    a.input.save_for_replacement();
    paste(&mut a, &format!("file:{}", path.display()));
    key(&mut a, KeyCode::Enter);
    paste(&mut a, "alpha beta gamma");
    key(&mut a, KeyCode::Enter);
    assert!(a.pending.is_some());
    assert!(
        matches!(&a.pending,Some(Request::UserMessage{input,..}) if input.text.as_str().starts_with("@alpha @beta @gamma $blow_it_up\nAll requests"))
    );
}
#[test]
fn snapshots_every_screen_size_and_theme() {
    let screens = [
        ("start", Screen::Start),
        ("build", Screen::Modes(Door::Build)),
        ("break", Screen::Modes(Door::Break)),
        ("input", Screen::Input(Door::Build, "$tournament".into())),
        (
            "participants",
            Screen::Participants(Door::Build, "$tournament".into(), "A plan".into()),
        ),
        ("offer", Screen::Offer),
    ];
    for theme in ["dark", "light", "mono"] {
        for (w, h) in [(80, 24), (140, 42)] {
            for (name, screen) in &screens {
                let mut a = app();
                a.theme = squad_tui::theme::Theme::with_mode(
                    if theme == "mono" {
                        squad_tui::fx::ColorTier::NoColor
                    } else {
                        squad_tui::fx::ColorTier::TrueColor
                    },
                    match theme {
                        "light" => squad_tui::fx::ThemeMode::Light,
                        "mono" => squad_tui::fx::ThemeMode::Mono,
                        _ => squad_tui::fx::ThemeMode::Dark,
                    },
                );
                a.guided.screen = Some(screen.clone());
                let text = frame(&mut a, w, h);
                assert!(text.contains("Ctrl+G: expert/guided"), "{theme} {w} {name}");
                insta::assert_snapshot!(format!("guided_{name}_{theme}_{w}x{h}"), text);
            }
            let mut a = app();
            a.guided.enabled = false;
            insta::assert_snapshot!(
                format!("guided_expert_{theme}_{w}x{h}"),
                frame(&mut a, w, h)
            );
        }
    }
}

#[test]
fn new_sessions_share_menu_preferences_and_pending_work_skips_start() {
    let root = tempfile::tempdir().unwrap();
    let first = root
        .path()
        .join("sessions")
        .join(EventId::new().to_string());
    let second = root
        .path()
        .join("sessions")
        .join(EventId::new().to_string());
    let mut a = app();
    a.configure_guidance(&first, None);
    a.toggle_guidance();
    let mut b = app();
    b.configure_guidance(&second, None);
    assert!(!b.guided_menus_enabled());
    b.guided.screen = None;
    b.session.snapshot.participants.push(Presence {
        nick: "alpha".parse().unwrap(),
        status: PresenceStatus::Thinking,
        work_id: None,
        queue_depth: 1,
        error_code: None,
        observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    });
    b.open_start_menu();
    assert!(b.guided.screen.is_none());
}

#[test]
fn resumed_history_keeps_start_choices_compact_and_new_work_dismisses_them() {
    let mut a = app();
    a.session.restored_messages = Some(3);
    let text = frame(&mut a, 80, 24);
    assert!(text.contains(squad_tui::guided::COMPACT));
    assert!(!text.contains("What are you here to do?"));
    a.session.snapshot.participants.push(Presence {
        nick: "alpha".parse().unwrap(),
        status: PresenceStatus::Thinking,
        work_id: None,
        queue_depth: 0,
        error_code: None,
        observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    });
    a.track_completed_contests();
    assert!(a.guided.screen.is_none());
}

#[test]
fn process_overrides_do_not_change_the_saved_mode_when_counting_contests() {
    for saved in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let mut a = app();
        a.configure_guidance(root.path(), None);
        if !saved {
            a.toggle_guidance();
        }
        let mut b = app();
        b.configure_guidance(root.path(), Some(!saved));
        complete(&mut b, ContestId::new());
        let mut c = app();
        c.configure_guidance(root.path(), None);
        assert_eq!(c.guided_menus_enabled(), saved);
        assert_eq!(c.guided.completed.len(), 1);
    }
}

#[test]
fn expert_toggle_answers_an_open_expert_offer() {
    let mut a = app();
    for _ in 0..3 {
        complete(&mut a, ContestId::new());
    }
    assert_eq!(a.guided.screen, Some(Screen::Offer));
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(!a.guided_menus_enabled());
    assert!(a.guided.answered_offer);
    assert!(a.guided.screen.is_none());
}

#[test]
fn expert_offer_waits_for_ordinary_replies_to_finish() {
    let mut a = app();
    a.session.snapshot.participants.push(Presence {
        nick: "alpha".parse().unwrap(),
        status: PresenceStatus::Thinking,
        work_id: None,
        queue_depth: 0,
        error_code: None,
        observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    });
    for _ in 0..3 {
        complete(&mut a, ContestId::new());
    }
    assert!(a.guided.screen.is_none());
    a.session.snapshot.participants[0].status = PresenceStatus::Idle;
    a.track_completed_contests();
    assert_eq!(a.guided.screen, Some(Screen::Offer));
}

#[test]
fn back_from_long_material_keeps_mode_choices_and_exit_visible_at_eighty_columns() {
    let mut a = app();
    key(&mut a, KeyCode::Char('p'));
    key(&mut a, KeyCode::Enter);
    let material = "A paragraph of the plan.\n".repeat(30);
    paste(&mut a, &material);
    key(&mut a, KeyCode::Esc);
    let text = frame(&mut a, 80, 24);
    assert!(
        text.contains("Census") && text.contains("0/[q] Back") && text.contains("normal prompt")
    );
    assert_eq!(a.input.text(), material);
    key(&mut a, KeyCode::Enter);
    assert!(matches!(a.guided.screen, Some(Screen::Input(..))));
    assert_eq!(a.input.text(), material);
    assert!(a.pending.is_none());
}

#[test]
fn expert_offer_defaults_to_keep_guidance_and_explains_the_change() {
    let mut a = app();
    for _ in 0..3 {
        complete(&mut a, ContestId::new());
    }
    assert_eq!(a.guided.screen, Some(Screen::Offer));
    assert_eq!(a.guided.selected, 1);
    let text = frame(&mut a, 80, 24);
    assert!(text.contains("Keep guidance"));
    assert!(text.contains("one-line shortcuts") && text.contains("Ctrl+G brings guidance back"));
    key(&mut a, KeyCode::Down);
    assert_eq!(a.guided.selected, 2);
    a.track_completed_contests();
    assert_eq!(
        a.guided.selected, 2,
        "refresh must preserve the open offer selection"
    );
    key(&mut a, KeyCode::Up);
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(a.guided_menus_enabled());
    assert!(a.guided.answered_offer);
}

#[test]
fn guided_participants_use_display_names_and_numbers_resolve_to_roster_members() {
    let mut a = app();
    a.session.snapshot.context.roster = ["gemma_26b", "openai", "super"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    a.guided.screen = Some(Screen::Participants(
        Door::Build,
        "$tournament".into(),
        "Build a queue service".into(),
    ));
    let text = frame(&mut a, 80, 24);
    assert!(text.contains("[1] Gemma 26B") && text.contains("[2] OpenAI"));
    assert!(!text.contains("gemma_26b"));
    paste(&mut a, "1 2 3");
    key(&mut a, KeyCode::Enter);
    assert!(
        matches!(&a.pending, Some(Request::UserMessage { input, .. })
        if input.text.as_str().starts_with("@gemma_26b @openai @super $tournament"))
    );
}

/// Enumerate the guided offline journey states, including every canonical mode.
fn keyboard_journey() -> Vec<Screen> {
    let mut states = vec![Screen::Start, Screen::Offer];
    for door in [Door::Build, Door::Break] {
        states.push(Screen::Modes(door));
        for (mode, _) in squad_tui::guided::modes(door) {
            states.push(Screen::Input(door, mode.into()));
            states.push(Screen::Participants(
                door,
                mode.into(),
                "Retained plan".into(),
            ));
        }
    }
    states
}

#[test]
fn keyboard_contract_at_every_guided_journey_step() {
    for screen in keyboard_journey() {
        for code in [
            KeyCode::Esc,
            KeyCode::Char('q'),
            KeyCode::Char('c'),
            KeyCode::Char('?'),
            KeyCode::F(1),
        ] {
            let mut a = app();
            a.guided.screen = Some(screen.clone());
            let editing = matches!(screen, Screen::Input(..) | Screen::Participants(..));
            let selected = if matches!(screen, Screen::Modes(_)) {
                1
            } else {
                0
            };
            a.guided.selected = selected;
            assert_eq!(a.composer_active(), editing, "{screen:?}");
            if code == KeyCode::Char('?') {
                let visible = frame(&mut a, 80, 24);
                assert_eq!(
                    visible.contains("F1/? help"),
                    !editing,
                    "{screen:?}: {visible}"
                );
            }
            let modifiers = if code == KeyCode::Char('c') {
                KeyModifiers::CONTROL
            } else {
                KeyModifiers::NONE
            };
            a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
            match code {
                KeyCode::Esc => {
                    assert!(!a.quit, "Esc never quits {screen:?}");
                    match &screen {
                        Screen::Modes(_) => assert_eq!(a.guided.screen, Some(Screen::Start)),
                        Screen::Input(d, _) => assert_eq!(a.guided.screen, Some(Screen::Modes(*d))),
                        Screen::Participants(d, m, _) => {
                            assert_eq!(a.guided.screen, Some(Screen::Input(*d, m.clone())))
                        }
                        _ => (),
                    }
                }
                KeyCode::Char('q') if editing => {
                    assert_eq!(a.input.text(), "q", "{screen:?}");
                    assert!(!a.quit);
                }
                KeyCode::Char('q') if screen == Screen::Start => assert!(a.quit),
                KeyCode::Char('q') if matches!(screen, Screen::Modes(_)) => {
                    assert_eq!(a.guided.screen, Some(Screen::Start));
                    assert!(!a.quit);
                }
                KeyCode::Char('c') => {
                    if matches!(screen, Screen::Participants(..)) {
                        assert!(
                            a.quit_confirmation && !a.quit,
                            "material is unsaved {screen:?}"
                        );
                    } else {
                        assert!(a.quit, "idle Ctrl+C {screen:?}");
                    }
                }
                KeyCode::Char('?') if editing => {
                    assert!(a.help.is_none());
                    assert_eq!(a.input.text(), "?");
                }
                KeyCode::F(1) | KeyCode::Char('?') => {
                    assert!(a.help.is_some(), "{screen:?} {code:?}");
                    assert!(!a.composer_active());
                    assert_eq!(a.guided.screen, Some(screen.clone()));
                    key(&mut a, KeyCode::Esc);
                    assert!(a.help.is_none());
                    assert_eq!(a.guided.screen, Some(screen.clone()));
                    assert_eq!(a.guided.selected, selected);
                    assert_eq!(a.composer_active(), editing);
                }
                _ => (),
            }
        }
    }
}

#[test]
fn keyboard_contract_draft_quit_is_safe_and_back_restores_selected_rows() {
    let mut a = app();
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.guided.screen, Some(Screen::Modes(Door::Break)));
    key(&mut a, KeyCode::Down);
    let selected = a.guided.selected;
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.guided.selected, selected);
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.guided.selected, 1);
    key(&mut a, KeyCode::Esc);
    paste(&mut a, "Unsaved question");
    for safe in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('n')] {
        a.interrupt();
        assert!(a.quit_confirmation && !a.quit);
        key(&mut a, safe);
        assert!(!a.quit_confirmation && !a.quit);
        assert_eq!(a.input.text(), "Unsaved question");
    }
    a.interrupt();
    key(&mut a, KeyCode::Char('y'));
    assert!(a.quit);
}

#[test]
fn keyboard_contract_overlay_focus_and_palette_filter() {
    for overlay in [
        "models", "details", "debug", "sessions", "palette", "themes", "help",
    ] {
        let mut a = app();
        a.guided.screen = None;
        paste(&mut a, "retained draft");
        match overlay {
            "models" => a.participant_details = true,
            "details" => a.transient = Some("Status details\nFixture".into()),
            "debug" => a.debug_open = true,
            "sessions" => a.session_picker = Some(Default::default()),
            "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
            "themes" => a.open_themes(),
            _ => key(&mut a, KeyCode::F(1)),
        }
        assert!(!a.composer_active(), "{overlay}");
        if overlay != "help" {
            key(&mut a, KeyCode::F(1));
            assert!(a.help.is_some(), "{overlay}");
            key(&mut a, KeyCode::Esc);
            assert!(!a.composer_active(), "{overlay} still owns focus");
        }
        key(&mut a, KeyCode::Esc);
        assert!(a.composer_active(), "{overlay} closed");
        assert_eq!(a.input.text(), "retained draft");
    }
    let mut a = app();
    a.palette = Some(squad_tui::palette::Palette::from_app(&a));
    key(&mut a, KeyCode::Char('?'));
    assert!(a.help.is_none());
    assert_eq!(a.palette.as_ref().unwrap().query, "?");
    key(&mut a, KeyCode::F(1));
    assert!(a.help.is_some());
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.palette.as_ref().unwrap().query, "?");
}

#[test]
fn keyboard_contract_interrupt_and_escape_running_contest_under_every_overlay() {
    for overlay in ["none", "help", "palette", "models", "themes"] {
        let mut a = app();
        a.guided.screen = None;
        let id = ContestId::new();
        a.session.contests.insert(
            id,
            squad_tui::session::ContestView {
                state: Some(ContestState::Generic(GenericContestState {
                    contest_id: id,
                    kind: ContestKind::Crosscheck,
                    state_version: 1,
                    status: Text::new("RUNNING").unwrap(),
                    step_id: None,
                    artifact_event_ids: vec![],
                    terminal_reason: None,
                })),
                ..Default::default()
            },
        );
        match overlay {
            "help" => key(&mut a, KeyCode::F(1)),
            "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
            "models" => a.participant_details = true,
            "themes" => a.open_themes(),
            _ => (),
        }
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert!(!a.quit && !a.quit_confirmation, "{overlay}");
        assert!(matches!(a.pending, Some(Request::Stop { .. })), "{overlay}");
        assert!(a.session.contests.contains_key(&id));
    }
    let mut a = app();
    a.guided.screen = None;
    let id = ContestId::new();
    a.session.contests.insert(
        id,
        squad_tui::session::ContestView {
            state: Some(ContestState::Generic(GenericContestState {
                contest_id: id,
                kind: ContestKind::Crosscheck,
                state_version: 1,
                status: Text::new("RUNNING").unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            })),
            ..Default::default()
        },
    );
    key(&mut a, KeyCode::Esc);
    assert!(a.stop_confirmation.is_some() && a.pending.is_none());
    key(&mut a, KeyCode::Enter);
    assert!(a.stop_confirmation.is_none() && a.pending.is_none());
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Esc);
    assert!(matches!(a.pending, Some(Request::Stop { .. })) && !a.quit);
}

#[test]
fn keyboard_contract_capture_80x24() {
    let Ok(destination) = std::env::var("SQUAD_KEYBOARD_CAPTURE_DIR") else {
        return;
    };
    let capture = |a: &mut App, name: &str| {
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
            .unwrap();
        let buffer = term.backend().buffer();
        let cells: Vec<_> = buffer
            .content
            .iter()
            .map(|c| {
                serde_json::json!({
                    "symbol":c.symbol(), "fg":format!("{:?}",c.fg), "bg":format!("{:?}",c.bg),
                    "modifiers":format!("{:?}",c.modifier)
                })
            })
            .collect();
        let root = std::path::Path::new(&destination);
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(
            root.join(format!("{name}.cells.json")),
            serde_json::to_vec(&cells).unwrap(),
        )
        .unwrap();
        std::fs::write(root.join(format!("{name}.txt")), frame(a, 80, 24)).unwrap();
    };
    let mut a = app();
    capture(&mut a, "guided-root-focus");
    key(&mut a, KeyCode::Char('p'));
    let forge = squad_tui::guided::modes(Door::Build)
        .iter()
        .position(|(mode, _)| *mode == "$forge")
        .unwrap();
    for _ in 0..forge {
        key(&mut a, KeyCode::Down);
    }
    capture(&mut a, "forge-selected");
    key(&mut a, KeyCode::Enter);
    paste(&mut a, "A retained plan");
    capture(&mut a, "forge-input-focus");
    key(&mut a, KeyCode::F(1));
    capture(&mut a, "forge-help");
    key(&mut a, KeyCode::Esc);
    capture(&mut a, "forge-input-restored");
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.guided.selected, forge);
    capture(&mut a, "forge-row-restored");
    a.session_id = Some("offline-keyboard-session".into());
    for (code, name) in [
        (KeyCode::F(7), "forge-status-drawer"),
        (KeyCode::F(8), "forge-model-drawer"),
        (KeyCode::F(12), "forge-diagnostics-drawer"),
    ] {
        key(&mut a, code);
        capture(&mut a, name);
        key(&mut a, KeyCode::Esc);
        assert_eq!(a.guided.selected, forge);
    }
    a.guided.screen = None;
    a.palette = Some(squad_tui::palette::Palette::from_app(&a));
    key(&mut a, KeyCode::Char('?'));
    capture(&mut a, "palette-question-filter");
    key(&mut a, KeyCode::F(1));
    capture(&mut a, "palette-function-help");
    key(&mut a, KeyCode::Esc);
    capture(&mut a, "palette-filter-restored");
    key(&mut a, KeyCode::Esc);
    a.interrupt();
    capture(&mut a, "draft-discard-safe-default");
}

#[test]
fn keyboard_contract_drawers_return_to_the_same_guided_row_and_step() {
    for screen in keyboard_journey() {
        for code in [KeyCode::F(8), KeyCode::F(12)] {
            let mut a = app();
            a.guided.screen = Some(screen.clone());
            a.guided.selected = 1;
            key(&mut a, code);
            assert!(!a.composer_active());
            assert_eq!(a.guided.screen, Some(screen.clone()));
            assert!(a.participant_details || a.debug_open);
            let visible = frame(&mut a, 80, 24);
            assert!(
                visible.contains(if code == KeyCode::F(8) {
                    "Model details"
                } else {
                    "Diagnostics"
                }),
                "{screen:?} {code:?}: {visible}"
            );
            key(&mut a, KeyCode::Esc);
            assert!(!a.participant_details && !a.debug_open);
            assert_eq!(a.guided.screen, Some(screen.clone()));
            assert_eq!(a.guided.selected, 1);
        }
    }
}

#[test]
fn keyboard_contract_table_for_overlay_and_text_owners() {
    for owner in [
        "models", "details", "debug", "sessions", "palette", "themes", "help", "search", "export",
    ] {
        for code in [
            KeyCode::Esc,
            KeyCode::Char('q'),
            KeyCode::Char('c'),
            KeyCode::Char('?'),
            KeyCode::F(1),
        ] {
            let mut a = app();
            a.guided.screen = None;
            paste(&mut a, "retained draft");
            match owner {
                "models" => a.participant_details = true,
                "details" => a.transient = Some("Status details\nFixture".into()),
                "debug" => a.debug_open = true,
                "sessions" => a.session_picker = Some(Default::default()),
                "palette" => a.palette = Some(squad_tui::palette::Palette::from_app(&a)),
                "themes" => a.open_themes(),
                "help" => key(&mut a, KeyCode::F(1)),
                "search" => a.open_search(),
                "export" => a.export_path = Some(Default::default()),
                _ => unreachable!(),
            }
            let modifiers = if code == KeyCode::Char('c') {
                KeyModifiers::CONTROL
            } else {
                KeyModifiers::NONE
            };
            a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
            assert!(!a.quit, "{owner} {code:?}");
            assert_eq!(a.input.text(), "retained draft", "{owner} {code:?}");
            match code {
                KeyCode::Char('c') => {
                    assert!(a.quit_confirmation, "{owner}");
                    key(&mut a, KeyCode::Enter);
                    assert!(!a.quit && !a.quit_confirmation);
                }
                KeyCode::Esc => assert!(a.composer_active(), "{owner}"),
                KeyCode::Char('q' | '?') if matches!(owner, "palette" | "search" | "export") => {
                    let query = match owner {
                        "palette" => &a.palette.as_ref().unwrap().query,
                        "search" => &a.search.query,
                        _ => a.export_path.as_ref().unwrap().text(),
                    };
                    assert_eq!(query, if code == KeyCode::Char('q') { "q" } else { "?" });
                    assert!(a.help.is_none());
                }
                KeyCode::Char('q') => assert!(a.composer_active(), "{owner}"),
                KeyCode::F(1) | KeyCode::Char('?') if owner == "help" => assert!(a.help.is_none()),
                KeyCode::F(1) | KeyCode::Char('?') => {
                    assert!(a.help.is_some(), "{owner}");
                    key(&mut a, KeyCode::Esc);
                    assert!(!a.composer_active(), "{owner} restored");
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn keyboard_contract_palette_pops_back_to_its_parent_help() {
    let mut a = app();
    a.guided.screen = Some(Screen::Input(Door::Build, "$forge".into()));
    paste(&mut a, "retained plan");
    key(&mut a, KeyCode::F(1));
    let help = a.help.as_mut().unwrap();
    help.filtering = true;
    help.filter = "forge".into();
    help.scroll = 3;
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(a.palette.is_some() && a.help.is_none());
    key(&mut a, KeyCode::Char('?'));
    key(&mut a, KeyCode::F(1));
    assert!(a.help.is_some());
    key(&mut a, KeyCode::Esc);
    assert!(a.help.is_none());
    assert_eq!(a.palette.as_ref().unwrap().query, "?");
    key(&mut a, KeyCode::Esc);
    assert!(a.palette.is_none());
    let help = a.help.as_ref().unwrap();
    assert!(help.filtering);
    assert_eq!(help.filter, "forge");
    assert_eq!(help.scroll, 3);
    assert_eq!(
        a.guided.screen,
        Some(Screen::Input(Door::Build, "$forge".into()))
    );
    assert_eq!(a.input.text(), "retained plan");
}

#[test]
fn keyboard_contract_interrupt_waits_for_admission_acknowledgement() {
    let mut a = app();
    a.awaiting_ack = true;
    a.interrupt();
    assert!(!a.quit && a.pending.is_none());
    let preflight = PendingPreflight::Debate(DebatePreflight {
        judge_only: false,
        debate_id: ContestId::new(),
        plan_id: PlanId::new(),
        expires_at: "2026-12-02T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 1.,
            reserved_usd: 1.,
            remaining_usd: 10.,
            model_calls: 2,
        },
        judge_model: None,
        warning: None,
        confirmation_required: true,
        debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
        rounds: 1,
        judge_requested: false,
        opening_round_required: false,
    });
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight,
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(!a.quit);
    assert!(matches!(a.pending, Some(Request::DebateCancel { .. })));
}

#[test]
fn repeated_interrupt_does_not_bypass_cancellation() {
    let mut a = app();
    a.awaiting_ack = true;
    a.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    a.handle(
        Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
            crossterm::event::KeyEventKind::Repeat,
        )),
        Duration::ZERO,
    );
    assert!(!a.quit && a.pending.is_none());
    a.acknowledge(RequestResult::Accepted {
        request_id: EventId::new(),
        event_ids: vec![],
        cursor: None,
    });
    assert!(matches!(a.pending, Some(Request::Stop { .. })));
    a.pending = None;
    a.awaiting_ack = false;
    a.handle(
        Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
            crossterm::event::KeyEventKind::Repeat,
        )),
        Duration::ZERO,
    );
    assert!(
        !a.quit,
        "a held interrupt stays safe after cancellation settles"
    );
}

#[test]
fn status_drawer_is_visible_above_the_preserved_guided_menu() {
    let mut a = app();
    a.guided.screen = Some(Screen::Modes(Door::Build));
    a.guided.selected = 1;
    a.session_id = Some("offline-session-identity".into());
    key(&mut a, KeyCode::F(7));
    assert!(a.transient.is_some());
    assert!(frame(&mut a, 80, 24).contains("offline-session-identity"));
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.guided.screen, Some(Screen::Modes(Door::Build)));
    assert_eq!(a.guided.selected, 1);
}

#[test]
fn focus_shortcut_still_opens_the_normal_transcript_from_guided_steps() {
    for screen in keyboard_journey() {
        let mut a = app();
        a.guided.screen = Some(screen);
        let _ = a
            .input
            .apply(squad_tui::widgets::input::EditorAction::Insert(
                "Retained draft".into(),
            ));
        key(&mut a, KeyCode::F(6));
        assert!(a.guided.screen.is_none() && !a.focus_input);
        assert_eq!(a.input.text(), "Retained draft");
        assert!(!a.quit);
    }
}

#[test]
fn discard_dialog_owns_paste_and_requires_a_fresh_confirmation_press() {
    let mut a = app();
    a.guided.screen = None;
    paste(&mut a, "Retained draft");
    a.request_quit();
    paste(&mut a, "must not reach the draft");
    assert_eq!(a.input.text(), "Retained draft");
    assert!(a.quit_confirmation && !a.quit);
    a.handle(
        Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char('y'),
            KeyModifiers::NONE,
            crossterm::event::KeyEventKind::Repeat,
        )),
        Duration::ZERO,
    );
    assert!(a.quit_confirmation && !a.quit);
    key(&mut a, KeyCode::Esc);
    assert!(!a.quit_confirmation && !a.quit);
    assert_eq!(a.input.text(), "Retained draft");
}

#[test]
fn explicit_result_return_restores_guided_start_after_room_recovery() {
    let mut a = app();
    a.session.restored_messages = Some(3);
    assert!(frame(&mut a, 80, 24).contains(squad_tui::guided::COMPACT));
    a.now_what.return_to_start = true;
    a.open_start_menu();
    assert_eq!(a.session.restored_messages, Some(3));
    assert!(a.guided_menus_enabled());
    assert!(!a.now_what.return_to_start);
    let text = frame(&mut a, 80, 24);
    assert!(text.contains("What are you here to do?"));
    assert!(!text.contains(squad_tui::guided::COMPACT));
}

#[test]
fn three_member_modes_offer_the_roster_picker_and_keep_material() {
    for mode in ["$probe", "$negotiate"] {
        let mut a = app();
        a.session.snapshot.context.roster.truncate(3);
        a.guided.screen = Some(Screen::Participants(
            Door::Break,
            mode.into(),
            "Keep this brief".into(),
        ));
        let shown = frame(&mut a, 100, 30);
        assert!(shown.contains("four participating models"), "{shown}");
        assert!(shown.contains("> Enter: choose a roster"), "{shown}");
        key(&mut a, KeyCode::Enter);
        assert!(a.picker_requested && a.quit);
        assert!(a.input.text().contains("Keep this brief"));
        assert!(a.pending.is_none());
    }
}
#[test]
fn guided_documented_separator_forms_use_the_ordinary_parser() {
    for (mode, material) in [
        ("blow_it_up", "All requests are accepted.\n--\nAccess abuse"),
        (
            "blow_it_up",
            "```\nAll requests are accepted.\n--\nLiteral target line\n```\n--\nAccess abuse",
        ),
        (
            "trace",
            "When is support available?\n--\nSupport is available Monday through Friday.",
        ),
        ("trace", "When?\n--\nFirst source.\n--\nSecond source."),
        (
            "tune",
            "Answer in one concise sentence\n--\nSummarize a support ticket",
        ),
        (
            "crosscheck",
            "Launch one region first\n--\nRecover safely from outages",
        ),
        (
            "rank",
            "impact for effort\n--\nfeature A\nfeature B\nfeature C",
        ),
        ("decide", "Choose storage\n--\nSQLite\nPostgres"),
        ("negotiate", "Our side\n--\nCounterpart"),
        (
            "debug",
            "Requests stall after deployment\n--\nInspect local logs only",
        ),
        ("forge", "Write release copy\n--\nUse only supplied facts"),
        ("forecast", "Ship by 2027-01-31?\n--\nOtherwise NO"),
        ("bass_ackwards_prd", "Ship one region\n--\nPrototype only"),
        ("negative_nancy", "Ship the plan\n--\nFocus on recovery"),
    ] {
        let mut a = app();
        a.guided.screen = Some(Screen::Participants(
            Door::Break,
            format!("${mode}"),
            material.into(),
        ));
        key(&mut a, KeyCode::Enter);
        let Some(Request::UserMessage { input, .. }) = &a.pending else {
            panic!("{mode}: {:?}", a.notice);
        };
        let expected = format!("@all ${mode}\n{material}");
        assert_eq!(input.text.as_str(), expected, "{mode}");
        let meta = parser::SubmissionMeta::default();
        let parsed = parse(&expected, &meta, &a.session.snapshot.context).unwrap();
        match parsed {
            ParsedInput::BlowItUp {
                source: parser::PlanSource::Pasted { text },
                scope,
                ..
            } => {
                assert_eq!(scope.as_deref(), Some("Access abuse"));
                assert!(!text.contains("Access abuse"));
                assert!(text.contains("All requests are accepted."));
            }
            ParsedInput::Trace {
                question, sources, ..
            } => {
                assert!(!question.contains("Support is available"));
                assert_eq!(
                    sources.len(),
                    if material.contains("Second source") {
                        2
                    } else {
                        1
                    }
                );
            }
            ParsedInput::Tune { task, .. } => assert_eq!(task, "Summarize a support ticket"),
            ParsedInput::Crosscheck {
                goal_constraints, ..
            } => assert_eq!(
                goal_constraints.as_deref(),
                Some("Recover safely from outages")
            ),
            ParsedInput::Rank { items, .. } => assert_eq!(items.len(), 3),
            ParsedInput::Decide { options, .. } => assert_eq!(options, ["SQLite", "Postgres"]),
            ParsedInput::Negotiate { counterpart, .. } => {
                assert_eq!(counterpart.as_deref(), Some("Counterpart"))
            }
            ParsedInput::NegativeNancy { scope, .. } => {
                assert_eq!(scope.as_deref(), Some("Focus on recovery"))
            }
            ParsedInput::Debugging { limits, .. } => {
                assert_eq!(limits.as_deref(), Some("Inspect local logs only"))
            }
            ParsedInput::Forge { constraints, .. } => {
                assert_eq!(constraints.as_deref(), Some("Use only supplied facts"))
            }
            ParsedInput::Forecast { background, .. } => {
                assert_eq!(background.as_deref(), Some("Otherwise NO"))
            }
            ParsedInput::BassAckwardsPrd { today, .. } => {
                assert_eq!(today.as_deref(), Some("Prototype only"))
            }
            other => panic!("unexpected parsed form: {other:?}"),
        }
    }
}

fn initial_guided_preflight(kind: ContestKind) -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind,
        plan_id: PlanId::new(),
        expires_at: "2099-12-02T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.,
            reserved_usd: 0.,
            remaining_usd: 5.,
            model_calls: 3,
        },
        participants: vec![
            "alpha".parse().unwrap(),
            "beta".parse().unwrap(),
            "gamma".parse().unwrap(),
        ],
        confirmation_required: true,
        warning: Some(Text::new("Review the reduced entry ceiling before starting").unwrap()),
        settings: serde_json::json!({"entryTokens":2048}),
    })
}
fn queue_guided_initial(mode: &str, material: &str) -> (App, EventId) {
    let mut a = app();
    a.recovery_review = true;
    a.guided.screen = Some(Screen::Input(Door::Build, mode.into()));
    paste(&mut a, material);
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    let request = a
        .pending
        .take()
        .expect("guided initial request must really queue");
    let id = squad_core::router::request_id(&request);
    assert!(a.guided.admission_origin.is_some());
    (a, id)
}
#[test]
fn guided_initial_model_repair_preflight_defaults_forward_only_after_exact_request_ack() {
    for (mode, material, kind) in [
        (
            "$tournament",
            "Design a bounded service",
            ContestKind::Tournament,
        ),
        ("$forge", "Design a bounded service", ContestKind::Forge),
        (
            "$blow_it_up",
            "All requests bypass authentication.",
            ContestKind::BlowItUp,
        ),
    ] {
        let (mut a, id) = queue_guided_initial(mode, material);
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: initial_guided_preflight(kind),
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(
            a.recovery_review,
            "the matching guided initial {mode} must keep forward review"
        );
        assert!(
            a.pending.is_none(),
            "a visible review must never automatically approve work"
        );
        assert!(
            a.notice.as_deref().is_some_and(
                |notice| notice.contains("Run (recommended)") && notice.contains("Enter/y")
            ),
            "the changed guided review needs a plain reason: {:?}",
            a.notice
        );
        frame(&mut a, 80, 24);
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending, Some(Request::ContestConfirm { .. })),
            "Enter must confirm the displayed exact plan for {mode}: {:?}",
            a.pending
        );
    }
}
#[test]
fn guided_initial_review_correlation_rejects_wrong_request_wrong_kind_and_native_preflights() {
    for case in ["wrong_request", "wrong_kind", "native"] {
        let (mut a, id) = if case == "native" {
            let mut a = app();
            a.recovery_review = true;
            let id = EventId::new();
            let request = squad_tui::validation::request(
                "@all $tournament Design a bounded service",
                &Default::default(),
                &a.session.snapshot.context,
                id,
            )
            .unwrap();
            a.queue(request);
            a.pending.take();
            (a, id)
        } else {
            queue_guided_initial("$tournament", "Design a bounded service")
        };
        let request_id = if case == "wrong_request" {
            EventId::new()
        } else {
            id
        };
        let kind = if case == "wrong_kind" {
            ContestKind::Forge
        } else {
            ContestKind::Tournament
        };
        // No allowance: an unrelated review must default Back.
        a.confirmation_limit_usd = 0.0;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id,
            preflight: initial_guided_preflight(kind),
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(
            !a.recovery_review,
            "{case} cannot borrow the guided forward default"
        );
        assert!(a.pending.is_none());
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { .. })),
            "unseen unrelated/native review must retain Cancel: {case}: {:?}",
            a.pending
        );
    }
}

#[test]
fn free_context_model_repair_keeps_exact_guided_entry_ceiling_review_forward() {
    let mut a = app();
    a.session.snapshot.models = a
        .session
        .snapshot
        .context
        .roster
        .iter()
        .enumerate()
        .map(|(index, nick)| Model {
            nick: Actor::Member(nick.clone()),
            requested_slug: Text::new(format!("fixture/{nick}")).unwrap(),
            resolved_slug: Text::new(format!("fixture/{nick}")).unwrap(),
            roster_order: Some(index as u32),
            context_length: 262144,
            pricing: serde_json::json!({"prompt":"0","completion":"0"}),
            resolved_at: "2026-12-03T00:00:00Z".parse().unwrap(),
        })
        .collect();
    a.recovery_review = true;
    a.recovery_entry_tokens = Some(2048);
    a.guided.screen = Some(Screen::Input(Door::Build, "$tournament".into()));
    paste(
        &mut a,
        "Design a bounded service using the repaired free roster",
    );
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    let request = a.pending.take().unwrap();
    assert!(
        matches!(&request,Request::UserMessage {input,..} if input.tournament_entry_tokens==Some(2048))
    );
    let id = squad_core::router::request_id(&request);
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: id,
        preflight: initial_guided_preflight(ContestKind::Tournament),
        cursor: Cursor::new(1).unwrap(),
    });
    assert!(
        a.recovery_review,
        "known-free context repair still needs forward explicit review"
    );
    assert!(
        a.pending.is_none(),
        "a zero-dollar preview is still a real review, not implicit approval"
    );
    frame(&mut a, 80, 24);
    key(&mut a, KeyCode::Enter);
    assert!(matches!(a.pending, Some(Request::ContestConfirm { .. })));
}

#[test]
fn guided_initial_review_correlation_is_consumed_by_the_exact_acknowledgement() {
    for accepted in [false, true] {
        let (mut a, id) = queue_guided_initial("$tournament", "Design a bounded service");
        if accepted {
            a.acknowledge(RequestResult::Accepted {
                request_id: id,
                event_ids: vec![],
                cursor: None,
            });
            assert!(!a.recovery_review);
        } else {
            a.acknowledge(RequestResult::PendingConfirmation {
                request_id: id,
                preflight: initial_guided_preflight(ContestKind::Tournament),
                cursor: Cursor::new(1).unwrap(),
            });
            assert!(a.recovery_review);
        }
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: initial_guided_preflight(ContestKind::Tournament),
            cursor: Cursor::new(2).unwrap(),
        });
        assert!(
            !a.recovery_review,
            "an already-acknowledged request cannot lend a forward default to another preflight"
        );
        assert!(a.pending.is_none());
    }
}

#[test]
fn every_supported_guided_mode_correlates_only_its_exact_initial_preflight() {
    let cases = [
        (
            "$tournament",
            ContestKind::Tournament,
            "Design a bounded service",
        ),
        (
            "$forge",
            ContestKind::Forge,
            "Write release copy\n--\nUse only supplied facts",
        ),
        ("$debate", ContestKind::Debate, "Design a bounded service"),
        (
            "$decide",
            ContestKind::Decide,
            "Choose storage\n--\nSQLite\nPostgres",
        ),
        (
            "$forecast",
            ContestKind::Forecast,
            "Ship by 2027-01-31?\n--\nOtherwise NO",
        ),
        (
            "$bass_ackwards_prd",
            ContestKind::BassAckwardsPrd,
            "Ship one region\n--\nPrototype only",
        ),
        (
            "$negotiate",
            ContestKind::Negotiate,
            "Our side\n--\nCounterpart",
        ),
        (
            "$rank",
            ContestKind::Rank,
            "impact for effort\n--\nfeature A\nfeature B\nfeature C",
        ),
        ("$survey", ContestKind::Survey, "Design a bounded service"),
        ("$census", ContestKind::Census, "Design a bounded service"),
        (
            "$blow_it_up",
            ContestKind::BlowItUp,
            "All requests are accepted.\n--\nAccess abuse",
        ),
        (
            "$negative_nancy",
            ContestKind::NegativeNancy,
            "Ship the plan\n--\nFocus on recovery",
        ),
        ("$grill", ContestKind::Grill, "Design a bounded service"),
        (
            "$debug",
            ContestKind::Debugging,
            "Requests stall after deployment\n--\nInspect local logs only",
        ),
        (
            "$trace",
            ContestKind::Trace,
            "When is support available?\n--\nSupport is available Monday through Friday.",
        ),
        ("$probe", ContestKind::Probe, "Design a bounded service"),
        (
            "$crosscheck",
            ContestKind::Crosscheck,
            "Launch one region first\n--\nRecover safely from outages",
        ),
        (
            "$readback",
            ContestKind::Readback,
            "Design a bounded service",
        ),
        (
            "$tune",
            ContestKind::Tune,
            "Answer in one concise sentence\n--\nSummarize a support ticket",
        ),
    ];
    let expected: std::collections::BTreeSet<_> = squad_tui::guided::modes(Door::Build)
        .into_iter()
        .chain(squad_tui::guided::modes(Door::Break))
        .map(|(mode, _)| mode)
        .collect();
    assert_eq!(
        cases
            .iter()
            .map(|(mode, _, _)| *mode)
            .collect::<std::collections::BTreeSet<_>>(),
        expected,
        "the review matrix must enumerate the real supported guided inventory"
    );
    for (mode, kind, material) in cases {
        let (mut guided, id) = queue_guided_initial(mode, material);
        let plan = if kind == ContestKind::Debate {
            PendingPreflight::Debate(DebatePreflight {
                judge_only: false,
                debate_id: ContestId::new(),
                plan_id: PlanId::new(),
                expires_at: "2099-12-02T00:00:00Z".parse().unwrap(),
                estimate: DebateEstimate {
                    estimated_usd: 0.,
                    reserved_usd: 0.,
                    remaining_usd: 5.,
                    model_calls: 3,
                },
                judge_model: None,
                warning: None,
                confirmation_required: true,
                debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
                rounds: 1,
                judge_requested: true,
                opening_round_required: false,
            })
        } else {
            initial_guided_preflight(kind)
        };
        guided.acknowledge(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: plan.clone(),
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(
            guided.recovery_review,
            "{mode} must retain its exact guided review"
        );
        assert!(
            guided.pending.is_none(),
            "{mode} must wait for explicit consent"
        );
        frame(&mut guided, 80, 24);
        key(&mut guided, KeyCode::Enter);
        if kind == ContestKind::Debate {
            assert!(
                matches!(guided.pending, Some(Request::DebateConfirm { .. })),
                "{mode}"
            );
        } else {
            assert!(
                matches!(guided.pending, Some(Request::ContestConfirm { .. })),
                "{mode}"
            );
        }
        let (mut wrong_id, queued) = queue_guided_initial(mode, material);
        let unrelated = EventId::new();
        assert_ne!(queued, unrelated);
        wrong_id.confirmation_limit_usd = 0.0;
        wrong_id.acknowledge(RequestResult::PendingConfirmation {
            request_id: unrelated,
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        assert!(
            !wrong_id.recovery_review,
            "{mode} must not authorize another request"
        );
        assert!(wrong_id.pending.is_none());
        key(&mut wrong_id, KeyCode::Enter);
        if kind == ContestKind::Debate {
            assert!(
                matches!(wrong_id.pending, Some(Request::DebateCancel { .. })),
                "{mode}"
            );
        } else {
            assert!(
                matches!(wrong_id.pending, Some(Request::ContestCancel { .. })),
                "{mode}"
            );
        }
    }
}

#[test]
fn resumed_compact_start_keeps_idle_exit_and_active_cancel_visible() {
    for (width, height) in [(80, 24), (100, 32), (120, 36)] {
        let mut a = app();
        a.session.restored_messages = Some(16);
        a.notice = Some(squad_tui::event_loop::THEME_HINT.into());
        let shown = frame(&mut a, width, height);
        assert!(shown.contains(squad_tui::guided::COMPACT), "{shown}");
        assert!(shown.contains("Your terminal did not report"), "{shown}");
        assert!(
            shown.contains("Ctrl+C quit"),
            "idle resumed room must retain its exit control: {shown}"
        );
        assert!(!shown.contains("Ctrl+C stop"), "{shown}");
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert!(a.quit, "the displayed idle exit must quit");
        assert!(a.pending.is_none(), "idle exit must not submit a stop");

        let mut active = app();
        active.session.restored_messages = Some(16);
        active.notice = Some(squad_tui::event_loop::THEME_HINT.into());
        active.session.snapshot.participants.push(Presence {
            nick: "alpha".parse().unwrap(),
            status: PresenceStatus::Thinking,
            work_id: Some(WorkId::new()),
            queue_depth: 1,
            error_code: None,
            observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
        });
        let shown = frame(&mut active, width, height);
        assert!(
            shown.contains("Ctrl+C stop"),
            "active resumed room must retain its cancellation control: {shown}"
        );
        assert!(!shown.contains("Ctrl+C quit"), "{shown}");
        active.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Duration::ZERO,
        );
        assert!(!active.quit, "active work must cancel before quitting");
    }
}

#[test]
fn repeat_enter_never_advances_any_guided_step() {
    for size in [(80, 24), (120, 36)] {
        for screen in keyboard_journey() {
            let mut a = app();
            a.viewport_size = size.into();
            a.guided.screen = Some(screen.clone());
            let mut repeated = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
            repeated.kind = crossterm::event::KeyEventKind::Repeat;
            a.handle(Event::Key(repeated), Duration::ZERO);
            assert_eq!(a.guided.screen, Some(screen), "{size:?}");
            assert!(a.pending.is_none());
        }
    }
}

#[test]
fn guided_repaired_three_dollar_plan_never_enters_above_two_dollar_threshold() {
    for (width, height) in [(80, 24), (120, 36)] {
        for code in [KeyCode::Enter, KeyCode::Char('y')] {
            let mut a = app();
            a.recovery_review = true;
            a.guided.screen = Some(Screen::Input(Door::Build, "$forge".into()));
            paste(&mut a, "Design a bounded service");
            frame(&mut a, width, height);
            key(&mut a, KeyCode::Enter);
            frame(&mut a, width, height);
            key(&mut a, KeyCode::Enter);
            let request = a.pending.take().expect("guided admission");
            let id = squad_core::router::request_id(&request);
            a.confirmation_limit_usd = 2.0;
            let mut plan = initial_guided_preflight(ContestKind::Forge);
            let PendingPreflight::Contest(ref mut quote) = plan else {
                unreachable!()
            };
            quote.estimate = DebateEstimate {
                estimated_usd: 3.0,
                reserved_usd: 4.0,
                remaining_usd: 150.0,
                model_calls: 3,
            };
            let expected = quote.plan_id;
            a.acknowledge(RequestResult::PendingConfirmation {
                request_id: id,
                preflight: plan,
                cursor: Cursor::new(1).unwrap(),
            });
            assert!(a.recovery_review);
            let visible = frame(&mut a, width, height);
            assert!(
                visible.contains("$3.000000")
                    && visible.contains("$4.000000")
                    && visible.contains("$150.000000"),
                "{visible}"
            );
            a.input_frame_shown();
            key(&mut a, code);
            assert!(
                if code == KeyCode::Enter {
                    matches!(a.pending,Some(Request::ContestCancel{plan_id,..}) if plan_id==expected)
                } else {
                    matches!(a.pending,Some(Request::ContestConfirm{plan_id,..}) if plan_id==expected)
                },
                "{width}x{height}: {:?}",
                a.pending
            );
        }
    }
}

#[test]
fn every_guided_default_is_marked_recommended_with_an_exit() {
    for screen in keyboard_journey() {
        let mut a = app();
        a.guided.selected = usize::from(screen == Screen::Offer);
        a.guided.screen = Some(screen.clone());
        let shown = frame(&mut a, 80, 24);
        assert!(shown.contains("recommended"), "{screen:?}: {shown}");
        assert!(
            shown.contains("Esc") && shown.contains("Ctrl+C"),
            "{screen:?}: {shown}"
        );
        assert!(shown.contains('>'), "{screen:?}: {shown}");
        if matches!(screen, Screen::Input(..)) {
            assert!(
                shown.contains("Type below"),
                "editor readiness cue missing: {screen:?}: {shown}"
            );
        }
        if matches!(screen, Screen::Start | Screen::Modes(_) | Screen::Offer) {
            assert!(
                shown.matches("(recommended)").count() == 1,
                "{screen:?}: {shown}"
            );
        }
    }
}

#[test]
fn participant_default_describes_the_entered_selection() {
    let mut a = app();
    a.guided.screen = Some(Screen::Participants(
        Door::Build,
        "$tournament".into(),
        "Plan".into(),
    ));
    paste(&mut a, "1 2 3");
    let shown = frame(&mut a, 80, 24);
    assert!(shown.contains("entered models (recommended)"), "{shown}");
    assert!(!shown.contains("Enter: everyone"), "{shown}");
}
