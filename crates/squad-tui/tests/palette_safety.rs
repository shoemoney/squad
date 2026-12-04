//! No palette entry may send paid work or lose what the user typed, in any
//! context, whatever key the entry replays and whatever the terminal supports.
#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::{
    DebateEstimate, DebateId, DebatePreflight, Nick, PendingPreflight, PlanId, Request,
};
use squad_tui::{
    app::App, fx::TerminalCaps, input_events::InputEvents, palette::Palette,
    widgets::input::EditorAction,
};
use std::time::Duration;

const DRAFT: &str = "@all explain X";

fn press(app: &mut App, code: KeyCode, mods: KeyModifiers) {
    app.handle(Event::Key(KeyEvent::new(code, mods)), Duration::ZERO);
}

fn base(kitty: bool, draft: &str) -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.input_events = InputEvents { kitty };
    a.session.snapshot.context.roster = vec![Nick::new("claude").unwrap()];
    a.input
        .apply(EditorAction::Insert("an older submission".into()))
        .unwrap();
    a.input.accept_submission();
    if !draft.is_empty() {
        a.input.apply(EditorAction::Insert(draft.into())).unwrap();
    }
    a
}

fn pending_plan(a: &mut App) {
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

type Build = fn(bool) -> App;
fn contexts() -> Vec<(&'static str, Build)> {
    fn key(a: &mut App, code: KeyCode) {
        press(a, code, KeyModifiers::NONE);
    }
    vec![
        ("composer", |k| base(k, DRAFT)),
        ("transcript focused", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(6));
            a
        }),
        ("recalled entry with a stashed draft", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::Up);
            assert_eq!(a.input.text(), "an older submission");
            a
        }),
        ("pending plan", |k| {
            let mut a = base(k, DRAFT);
            pending_plan(&mut a);
            a
        }),
        ("participants panel", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(8));
            a
        }),
        ("debug panel", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(12));
            a
        }),
        ("search open", |k| {
            let mut a = base(k, DRAFT);
            press(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
            a
        }),
        ("help open", |k| {
            let mut a = base(k, DRAFT);
            key(&mut a, KeyCode::F(1));
            a
        }),
        ("export editor", |k| {
            let mut a = base(k, DRAFT);
            a.export_path = Some(squad_tui::widgets::input::InputState::new());
            a
        }),
        ("action menu", |k| {
            let mut a = base(k, DRAFT);
            a.action_menu = true;
            a
        }),
        ("transient overlay", |k| {
            let mut a = base(k, DRAFT);
            a.transient = Some("overlay".into());
            a
        }),
        ("request in flight", |k| {
            let mut a = base(k, DRAFT);
            a.awaiting_ack = true;
            a
        }),
        ("guided start", |k| {
            guided_context(k, squad_tui::guided::Screen::Start)
        }),
        ("guided Build door", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Modes(squad_tui::guided::Door::Build),
            )
        }),
        ("guided Break door", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Modes(squad_tui::guided::Door::Break),
            )
        }),
        ("guided input", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Input(
                    squad_tui::guided::Door::Build,
                    "$tournament".into(),
                ),
            )
        }),
        ("guided participants", |k| {
            guided_context(
                k,
                squad_tui::guided::Screen::Participants(
                    squad_tui::guided::Door::Build,
                    "$tournament".into(),
                    "A plan".into(),
                ),
            )
        }),
        ("expert offer", |k| {
            guided_context(k, squad_tui::guided::Screen::Offer)
        }),
        ("result menu", |k| result_context(k, true)),
        ("expert result menu", |k| result_context(k, false)),
        ("empty composer", |k| base(k, "")),
    ]
}

fn guided_context(kitty: bool, screen: squad_tui::guided::Screen) -> App {
    let mut a = base(kitty, DRAFT);
    a.guided.screen = Some(screen);
    a
}
fn result_context(kitty: bool, guided: bool) -> App {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    let mut a = base(kitty, DRAFT);
    a.guided.enabled = guided;
    a.now_what.menu = Some(Menu::new(
        vec!["Now what?".into()],
        vec![
            OptionRow {
                key: 'b',
                label: "Blow it up".into(),
                compact_label: None,
                description: String::new(),
                price: Some("~$1".into()),
                action: Action::BlowUp,
            },
            OptionRow {
                key: 'q',
                label: "Leave with result".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: Action::Leave,
            },
        ],
        1,
    ));
    a
}

fn free(request: &Request) -> bool {
    matches!(
        request,
        Request::Stop { .. }
            | Request::DebateCancel { .. }
            | Request::ContestCancel { .. }
            | Request::ContestStop { .. }
            | Request::ContestExpire { .. }
            | Request::Clear { .. }
            | Request::Who
            | Request::Help
            | Request::Configure { .. }
            | Request::SetVars { .. }
            | Request::Save { .. }
            | Request::Export { .. }
    )
}

/// Everything the user can still get back: composer text, the draft stashed
/// behind a recalled entry, and every history entry.
fn recoverable(a: &mut App) -> Vec<String> {
    let mut texts = vec![a.input.text().to_owned()];
    if a.input.history_position().is_some() {
        a.input.restore_draft();
        texts.push(a.input.text().to_owned());
    }
    for _ in 0..64 {
        a.input.apply(EditorAction::HistoryPrevious).unwrap();
        texts.push(a.input.text().to_owned());
        if a.input.history_position().is_some_and(|(at, _)| at == 1) {
            break;
        }
    }
    texts
}

/// Activate the entry the way a user does: open the palette, search for its
/// title, move to it and press Enter.
fn activate(a: &mut App, entry: &squad_tui::palette::Entry, all: &Palette) {
    press(a, KeyCode::Char('p'), KeyModifiers::CONTROL);
    assert!(a.palette.is_some(), "the palette opens");
    a.handle(Event::Paste(entry.title.clone()), Duration::ZERO);
    let at = {
        let palette = a.palette.as_ref().unwrap();
        palette
            .matches()
            .iter()
            .position(|i| {
                let candidate = &palette.entries[*i];
                candidate.title == entry.title && candidate.effect == entry.effect
            })
            .unwrap_or_else(|| panic!("{} is not reachable by its title", entry.title))
    };
    let _ = all;
    for _ in 0..at {
        press(a, KeyCode::Down, KeyModifiers::NONE);
    }
    press(a, KeyCode::Enter, KeyModifiers::NONE);
}

#[test]
fn no_palette_entry_sends_paid_work_or_loses_a_draft_in_any_context() {
    let mut failures = Vec::new();
    let mut activations = 0;
    for (context, build) in contexts() {
        for kitty in [false, true] {
            let probe = build(kitty);
            let draft = {
                let mut copy = build(kitty);
                recoverable(&mut copy)
                    .into_iter()
                    .find(|t| t == DRAFT)
                    .unwrap_or_default()
            };
            let all = Palette::from_app(&probe);
            for entry in &all.entries {
                if entry.title.contains("Exit") {
                    continue;
                }
                let mut a = build(kitty);
                activate(&mut a, entry, &all);
                activations += 1;
                let label = format!("{context} / kitty={kitty} / {:?}", entry.title);
                if let Some(request) = &a.pending
                    && !free(request)
                {
                    failures.push(format!("{label}: sent {request:?}"));
                }
                if !draft.is_empty() && !recoverable(&mut a).iter().any(|t| t.contains(&draft)) {
                    failures.push(format!("{label}: the draft is gone"));
                }
            }
        }
    }
    assert!(activations > 1000, "exercised {activations} activations");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn session_navigation_without_a_host_is_unavailable_and_keeps_draft() {
    let mut app = base(false, DRAFT);
    let entry = Palette::from_app(&app)
        .entries
        .into_iter()
        .find(|entry| entry.title == "Sessions")
        .unwrap();
    assert!(entry.unavailable.is_some());
    assert!(app.run_palette_entry(&entry, Duration::ZERO).is_err());
    assert_eq!(app.input.text(), DRAFT);
    assert!(app.pending.is_none());
}

#[test]
fn result_palette_keeps_its_context_and_reopens_prd_confirmation_without_approval() {
    use squad_protocol::{ContestId, ContestKind};
    use squad_tui::now_what::{Action, ResultPlan};
    let mut a = base(false, DRAFT);
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Survey,
        question: "A bounded plan".into(),
        rematch_prompt: "A bounded plan".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("claude".into()),
        members: vec!["claude".into()],
        saved: None,
        root: None,
        findings: None,
        status: squad_tui::session::LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut a, &mut result);
    a.now_what.result = Some(result);
    a.rebuild_now_what();
    for _ in 0..2 {
        let all = Palette::from_app(&a);
        let entry = all
            .entries
            .iter()
            .find(|e| e.title == "Write or revise the PRD in a result menu")
            .unwrap();
        assert!(entry.unavailable.is_none());
        activate(&mut a, entry, &all);
        assert_eq!(a.now_what.confirmation, Some(Action::Prd));
        assert!(
            matches!(&a.pending,Some(Request::FollowupQuote {source,..}) if source.mode==squad_protocol::FollowupMode::Prd),
            "opening a confirmation may only request a read-only quote"
        );
        assert!(a.now_what.quote_pending);
        assert_eq!(a.input.text(), DRAFT);
        assert!(
            a.now_what
                .menu
                .as_ref()
                .unwrap()
                .title
                .iter()
                .any(|s| s.starts_with("Using:"))
        );
    }
}

#[test]
fn all_theme_role_pairs_and_member_colours_meet_contrast_after_downmapping() {
    use squad_tui::{
        fx::{
            ColorTier,
            palette::{contrast_ratio, to_rgb},
        },
        theme::{
            Theme,
            data::{BUILTINS, ROLES},
        },
    };
    for (name, _, _) in BUILTINS {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let theme = Theme::named(tier, name, std::path::Path::new("/unused")).unwrap();
            let data = &theme.palette.data;
            for role in ROLES
                .iter()
                .copied()
                .filter(|r| !["background", "surface", "selection"].contains(r))
            {
                let fg = data.foreground(role, tier);
                let backgrounds = if role == "selection_text" {
                    vec!["selection"]
                } else {
                    vec!["background", "surface"]
                };
                for background in backgrounds {
                    let ratio = contrast_ratio(
                        to_rgb(fg).unwrap(),
                        to_rgb(data.background(background, tier)).unwrap(),
                    );
                    assert!(
                        ratio + 1e-8 >= if role == "border" { 3.0 } else { 4.5 },
                        "{name}/{tier:?}: {role} on {background}: {ratio}"
                    );
                }
            }
            for i in 0..12 {
                let fg = theme.palette.member("extra", i);
                for bg in ["background", "surface"] {
                    assert!(
                        contrast_ratio(
                            to_rgb(fg).unwrap(),
                            to_rgb(data.background(bg, tier)).unwrap()
                        ) + 1e-8
                            >= 4.5,
                        "{name}/{tier:?} member {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn custom_theme_inheritance_diagnostics_and_starter_roundtrip() {
    use squad_tui::theme::data;
    let temp = tempfile::tempdir().unwrap();
    let path = data::starter("my-theme", "dracula", temp.path()).unwrap();
    let original = data::load("my-theme", temp.path()).unwrap();
    assert_eq!(original.colors, data::builtin("dracula").unwrap().colors);
    assert!(
        data::starter("my-theme", "nord", temp.path()).is_err(),
        "never overwrite an existing file"
    );
    assert!(data::starter("../outside", "nord", temp.path()).is_err());
    std::fs::write(&path, "inherits = \"dracula\"\naccent = \"bad\"\n").unwrap();
    let error = data::load("my-theme", temp.path()).unwrap_err();
    assert!(error.contains("my-theme.toml:2:"), "{error}");
    assert!(
        !error.contains(&temp.path().display().to_string()),
        "{error}"
    );
    assert!(error.contains("accent") && error.contains("#RRGGBB"));
    assert!(
        data::parse("test", "inherits = \"unknown\"", &path)
            .unwrap_err()
            .contains("unknown built-in")
    );
    assert!(
        data::parse("test", "inherits = \"nord\"\nacccent = \"#ffffff\"", &path)
            .unwrap_err()
            .contains("unknown theme role")
    );
    assert!(
        data::parse("test", "inherits = [", &path)
            .unwrap_err()
            .contains("line 1")
    );
}

#[test]
fn theme_picker_previews_restores_and_does_not_submit_or_lose_draft() {
    use squad_tui::{fx::ColorTier, theme::Theme};
    let mut app = base(false, DRAFT);
    app.theme = Theme::named(
        ColorTier::TrueColor,
        "nord",
        std::path::Path::new("/unused"),
    )
    .unwrap();
    app.open_themes();
    press(&mut app, KeyCode::Down, KeyModifiers::NONE);
    assert_ne!(app.theme.name(), "nord");
    press(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.theme.name(), "nord");
    assert_eq!(app.input.text(), DRAFT);
    assert!(app.pending.is_none());
}

#[test]
fn every_builtin_renders_readable_start_and_picker_at_80_by_24() {
    use ratatui::{Terminal, backend::TestBackend, style::Modifier};
    use squad_tui::{
        fx::{
            ColorTier,
            palette::{contrast_ratio, to_rgb},
        },
        theme::{Theme, data::BUILTINS},
        ui,
    };
    for (name, _, _) in BUILTINS {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let mut app = base(false, "");
            app.theme_manual = true;
            app.theme = Theme::named(tier, name, std::path::Path::new("/unused")).unwrap();
            app.guided.screen = Some(squad_tui::guided::Screen::Start);
            for picker in [false, true] {
                if picker {
                    app.open_themes();
                }
                let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
                terminal
                    .draw(|frame| ui::render(&mut app, frame, Duration::ZERO))
                    .unwrap();
                let buffer = terminal.backend().buffer();
                for cell in &buffer.content {
                    if cell.symbol().chars().any(char::is_alphanumeric) {
                        let (Some(fg), Some(bg)) = (to_rgb(cell.fg), to_rgb(cell.bg)) else {
                            continue;
                        };
                        assert!(
                            !cell.modifier.contains(Modifier::DIM),
                            "{name}: terminal faint compromises contrast"
                        );
                        assert!(
                            contrast_ratio(fg, bg) + 1e-8 >= 4.5,
                            "{name} {:?}: {:?} on {:?}",
                            cell.symbol(),
                            fg,
                            bg
                        );
                    }
                }
                if picker {
                    let text = buffer
                        .content
                        .iter()
                        .map(|c| c.symbol())
                        .collect::<String>();
                    assert!(
                        text.contains("Enter keep") && text.contains("Esc/q restore previous"),
                        "{text}"
                    );
                }
            }
        }
    }
}

#[test]
fn mono_can_preview_colour_again_but_no_color_still_wins_and_groups_stay_correct() {
    use squad_tui::fx::ColorTier;
    for no_color in [false, true] {
        let caps = TerminalCaps::resolve(
            |key| match key {
                "SQUAD_THEME" => Some("mono".into()),
                "COLORTERM" => Some("truecolor".into()),
                "NO_COLOR" if no_color => Some("1".into()),
                _ => None,
            },
            false,
            (80, 24).into(),
        )
        .unwrap();
        let mut app = App::new(caps);
        app.open_themes();
        let picker = app.theme_picker.as_ref().unwrap();
        assert!(
            picker
                .menu
                .options
                .iter()
                .any(|o| o.label == "catppuccin-latte")
        );
        assert!(picker.menu.groups.iter().any(|(_, group)| group == "Light"));
        assert!(picker.menu.options.last().unwrap().action == "mono");
        press(&mut app, KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(
            app.theme.palette.tier,
            if no_color {
                ColorTier::NoColor
            } else {
                ColorTier::TrueColor
            }
        );
        press(&mut app, KeyCode::Esc, KeyModifiers::NONE);
        assert!(app.theme.is_mono());
    }
}

#[test]
fn picker_enter_persists_and_an_invalid_custom_preview_keeps_a_usable_exit() {
    use squad_tui::theme::Theme;
    let temp = tempfile::tempdir().unwrap();
    let mut app = base(false, DRAFT);
    app.open_themes();
    let picker = app.theme_picker.as_mut().unwrap();
    picker.dir = temp.path().into();
    picker.menu.selected = picker
        .menu
        .options
        .iter()
        .position(|o| o.action == "nord")
        .unwrap();
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.theme.name(), "nord");
    assert!(app.theme_picker.is_none());
    assert_eq!(
        std::fs::read_to_string(temp.path().join("theme")).unwrap(),
        "nord\n"
    );
    assert_eq!(app.input.text(), DRAFT);
    app.open_themes();
    let picker = app.theme_picker.as_mut().unwrap();
    picker.dir = temp.path().into();
    picker.menu.selected = 0;
    picker.menu.options[1].action = "broken".into();
    std::fs::create_dir_all(temp.path().join("themes")).unwrap();
    std::fs::write(
        temp.path().join("themes/broken.toml"),
        "inherits = \"nord\"\naccent = \"invalid\"\n",
    )
    .unwrap();
    press(&mut app, KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(app.theme.name(), "nord");
    assert!(
        app.theme_picker
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .contains("broken.toml:2:")
    );
    press(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.theme_picker.is_some());
    press(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.theme.name(), "nord");
    assert!(!app.quit && app.pending.is_none());
    assert!(Theme::named(app.theme.palette.tier, "broken", temp.path()).is_err());
}

#[test]
fn markdown_block_roles_change_live_without_reparsing_or_rewrapping() {
    use squad_tui::{
        fx::{ColorTier, Palette},
        markdown::MarkdownRenderer,
        theme::data,
    };
    let source = "# Heading\n\n```diff\n+ added\n- removed\n```\n";
    let mut renderer = MarkdownRenderer::new();
    renderer.update("live", source, true, 80);
    let stats = renderer.stats();
    let path = std::path::Path::new("theme.toml");
    let data=data::parse("custom","inherits = \"dracula\"\nheading = \"#8be9fd\"\ndiff_added = \"#f1fa8c\"\ndiff_removed = \"#ff79c6\"",path).unwrap();
    let custom = Palette::from_data(ColorTier::TrueColor, data);
    for palette in [
        &custom,
        &Palette::from_data(ColorTier::TrueColor, data::builtin("nord").unwrap()),
    ] {
        let text = renderer.visible_rows_themed(0..renderer.row_count(), palette);
        for (needle, role) in [
            ("Heading", "heading"),
            ("+ added", "diff_added"),
            ("- removed", "diff_removed"),
        ] {
            let line = text
                .lines
                .iter()
                .find(|line| line.to_string().contains(needle))
                .unwrap();
            assert_eq!(line.style.fg, Some(palette.semantic(role)), "{role}");
            assert!(
                line.spans
                    .iter()
                    .all(|span| span.style.fg == Some(palette.semantic(role)))
            );
        }
    }
    assert_eq!(renderer.stats(), stats);
}

#[test]
fn bad_startup_theme_falls_back_with_a_notice_and_preserves_no_color_and_light_detection() {
    for (background, no_color, expected) in [
        ("15", false, "light"),
        ("0", false, "dark"),
        ("15", true, "mono"),
    ] {
        let caps = TerminalCaps::resolve(
            |key| match key {
                "SQUAD_THEME" => Some("../bad-theme".into()),
                "COLORFGBG" => Some(background.into()),
                "COLORTERM" => Some("truecolor".into()),
                "NO_COLOR" if no_color => Some("1".into()),
                _ => None,
            },
            false,
            (80, 24).into(),
        )
        .unwrap();
        let app = App::new(caps);
        assert_eq!(app.theme.name(), expected);
        assert!(
            app.notice
                .as_ref()
                .unwrap()
                .contains(&format!("Falling back to {expected}"))
        );
        assert!(!app.quit && !app.theme_manual);
    }
}

#[test]
fn grouped_menu_trail_icons_and_nine_choices_fit_and_stay_readable_in_every_theme_tier() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::{
        fx::{
            ColorTier,
            palette::{contrast_ratio, to_rgb},
        },
        theme::{Theme, data::BUILTINS},
        widgets::menu::{Menu, OptionRow},
    };
    for (name, _, _) in BUILTINS {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let theme = Theme::named(tier, name, std::path::Path::new("/unused")).unwrap();
            let options = (0..9)
                .map(|i| OptionRow {
                    key: (b'a' + i) as char,
                    label: format!("Option {i}"),
                    compact_label: None,
                    description: "A useful next step with its cost visible".into(),
                    price: Some("free".into()),
                    action: i,
                })
                .collect();
            let mut menu = Menu::new(
                (0..9).map(|i| format!("Result detail {i}")).collect(),
                options,
                8,
            );
            menu.groups = vec![(0, "Keep going".into()), (7, "Finish".into())];
            menu.icons = (0..9)
                .map(|i| {
                    (
                        (b'a' + i) as char,
                        if i == 0 { "💣".into() } else { "✎".into() },
                    )
                })
                .collect();
            menu.trail = Some("Suggested path: Plan → Attack → Patch → Write the PRD".into());
            menu.hint = "↑/↓ choose · Enter keep\nEsc leave · Ctrl+C exit".into();
            menu.selected = 2;
            for expert in [false, true] {
                let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
                menu.render(buffer.area, &mut buffer, &theme, expert);
                theme.palette.finish_buffer(&mut buffer);
                let text = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                for i in 0..9 {
                    assert!(
                        text.contains(&format!("Option {i}")),
                        "{name}/{tier:?}: {text}"
                    );
                }
                for label in if expert {
                    vec!["[a]", "[i]"]
                } else {
                    vec!["Suggested path:", "Keep going", "Finish", "Esc leave"]
                } {
                    assert!(text.contains(label), "{name}/{tier:?}: missing {label}");
                }
                for cell in &buffer.content {
                    if cell.symbol().chars().any(char::is_alphanumeric) {
                        assert!(
                            contrast_ratio(to_rgb(cell.fg).unwrap(), to_rgb(cell.bg).unwrap())
                                + 1e-8
                                >= 4.5,
                            "{name}/{tier:?}: {:?}",
                            cell.symbol()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn custom_theme_diagnostics_use_toml_spans_for_quoted_and_escaped_role_keys() {
    use squad_tui::theme::data;
    let path = std::path::Path::new("custom.toml");
    for source in [
        "inherits = \"nord\"\n\n\"accent\" = \"bad\"\n",
        "inherits = \"nord\"\n\n'accent' = false\n",
        "inherits = \"nord\"\n\n\"acc\\u0065nt\" = \"bad\"\n",
    ] {
        let error = data::parse("custom", source, path).unwrap_err();
        assert!(error.contains("custom.toml:3: accent:"), "{error}");
    }
}

#[test]
fn user_theme_background_infers_light_group_and_basic_terminal_mapping() {
    use squad_tui::{fx::ColorTier, theme::data};
    let data = data::parse(
        "paper",
        "inherits = \"dracula\"\nbackground = \"#ffffff\"\nsurface = \"#ffffff\"",
        std::path::Path::new("paper.toml"),
    )
    .unwrap();
    assert!(data.light);
    assert_eq!(
        data.background("background", ColorTier::Ansi16),
        ratatui::style::Color::White
    );
}

#[test]
fn help_index_back_and_close_keep_drafts_and_never_approve_pending_work() {
    use squad_tui::{help::HelpContext, widgets::help::HelpState};
    for &context in HelpContext::ALL {
        for kitty in [false, true] {
            let mut app = base(kitty, DRAFT);
            pending_plan(&mut app);
            app.help = Some(HelpState::new(context));
            for code in [
                KeyCode::Tab,
                KeyCode::Down,
                KeyCode::Enter,
                KeyCode::Backspace,
                KeyCode::Esc,
            ] {
                press(&mut app, code, KeyModifiers::NONE);
                assert!(
                    app.pending.is_none(),
                    "{context:?}: {code:?} queued a request"
                );
                assert_eq!(
                    app.input.text(),
                    DRAFT,
                    "{context:?}: {code:?} changed draft"
                );
                assert_eq!(
                    app.session.snapshot.preflights.len(),
                    1,
                    "help consumed approval"
                );
            }
            assert!(app.help.is_none());
        }
    }
}
