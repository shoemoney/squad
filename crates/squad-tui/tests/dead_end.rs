use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{self, DeadEnd},
};
use std::time::Duration;
#[test]
fn dead_end_recovery_states_render_with_help_and_exit() {
    for &state in DeadEnd::ALL {
        let n = help::next_action(state);
        assert!(!n.message.is_empty());
        for (key, _) in n.keys {
            assert!(help::bindings::parse(key).is_some());
        }
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                use ratatui::widgets::{Paragraph, Widget};
                Paragraph::new(help::next_action_line(state))
                    .wrap(ratatui::widgets::Wrap { trim: false })
                    .render(f.area(), f.buffer_mut());
            })
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Next:")
                && frame.to_lowercase().contains("help")
                && frame.to_lowercase().contains("exit")
        );
    }
}
#[test]
fn dead_end_room_empty_error_cap_unknown_render_real_footer() {
    for notice in [
        None,
        Some("Request failed"),
        Some("Daily cap refused"),
        Some("Unknown command"),
    ] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        app.session.last_error = notice.map(str::to_owned);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let frame: String = terminal.backend().buffer().content[..]
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Next:")
                && frame.contains(if notice.is_none() {
                    "Write @all"
                } else {
                    "Esc closes"
                }),
            "{notice:?}"
        );
    }
}

#[test]
fn dead_end_terminal_and_offline_states_render_real_room() {
    use squad_protocol::*;
    use squad_tui::session::ContestView;
    for status in ["stopped", "failed", "offline"] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        if status == "offline" {
            app.session.snapshot.participants.push(Presence {
                nick: MemberNick::new("grok").unwrap(),
                status: PresenceStatus::Offline,
                work_id: None,
                queue_depth: 0,
                error_code: None,
                observed_at: "2026-11-29T00:00:00Z".parse().unwrap(),
            });
        } else {
            let id = ContestId::new();
            app.session.contests.insert(
                id,
                ContestView {
                    state: Some(ContestState::Generic(GenericContestState {
                        contest_id: id,
                        kind: ContestKind::Crosscheck,
                        state_version: 1,
                        status: Text::new(status).unwrap(),
                        step_id: None,
                        artifact_event_ids: vec![],
                        terminal_reason: None,
                    })),
                    ..Default::default()
                },
            );
        }
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Next:")
                && frame.contains(match status {
                    "stopped" => "Use /save when partial results exist",
                    "failed" => "Inspect failed",
                    _ => "Check model",
                }),
            "{status}: {frame}"
        );
    }
}

#[test]
fn dead_end_setup_key_and_locked_screens_offer_next_action() {
    use squad_tui::screens;
    for missing in [true, false] {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                let area = f.area();
                if missing {
                    squad_tui::wizard::render_key(area, f.buffer_mut(), 0, "");
                } else {
                    screens::room_locked(area, f.buffer_mut(), 42);
                }
            })
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            (missing || frame.contains("Next:"))
                && if missing {
                    frame.contains("Esc") && frame.to_lowercase().contains("quit")
                } else {
                    frame.to_lowercase().contains("exit")
                }
                && frame.to_lowercase().contains("help")
        );
    }
}

#[test]
fn dead_end_every_protocol_error_has_visible_recovery() {
    let schema = squad_protocol::validation::schema::<squad_protocol::ErrorCode>();
    for code in schema["enum"].as_array().unwrap() {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        app.session.last_error = Some(code.as_str().unwrap().into());
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Next:") && frame.contains("Esc closes"),
            "{code}"
        );
    }
}

#[test]
fn escape_hints_follow_the_handler() {
    use squad_tui::app::EscapeAction;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    assert_eq!(app.escape_action(Duration::ZERO).hint(), "");
    app.notice = Some("problem".into());
    assert_eq!(app.escape_action(Duration::ZERO).hint(), "Esc close");
    app.escape(Duration::ZERO);
    assert!(app.notice.is_none());
    app.escape(Duration::ZERO);
    assert_eq!(
        app.escape_action(Duration::from_secs(1)),
        EscapeAction::Wait
    );
    assert_eq!(app.escape_action(Duration::from_secs(1)).hint(), "");
    app.escape(Duration::from_secs(1));
    assert!(app.pending.is_none());
}

#[test]
fn dead_end_outcome_is_cached_until_state_version_changes() {
    use squad_protocol::*;
    let id = ContestId::new();
    let mut view = squad_tui::session::ContestView {
        state: Some(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Crosscheck,
            state_version: 1,
            status: Text::new("stopped").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })),
        ..Default::default()
    };
    let first = view.outcome();
    assert!(view.outcome_cache.get().is_some());
    if let Some(ContestState::Generic(s)) = &mut view.state {
        s.status = Text::new("failed").unwrap();
    }
    assert_eq!(view.outcome(), first);
    if let Some(ContestState::Generic(s)) = &mut view.state {
        s.state_version += 1;
    }
    assert_ne!(view.outcome(), first);
}

#[test]
fn expired_idle_confirmation_does_not_offer_stop() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.stop_confirmation = Some(Duration::from_secs(2));
    app.notice = Some("Press Esc again".into());
    assert_eq!(app.escape_action(Duration::from_secs(3)).hint(), "");
    app.escape(Duration::from_secs(3));
    assert!(app.pending.is_none());
    assert_eq!(app.escape_action(Duration::from_secs(3)).hint(), "");
}

#[test]
fn typed_recovery_distinguishes_credentials_rate_provider_output_and_cost() {
    use squad_protocol::*;
    for (code, status, expected) in [
        (ErrorCode::PROVIDER_ERROR, Some(401), DeadEnd::Credentials),
        (ErrorCode::PROVIDER_ERROR, Some(403), DeadEnd::Credentials),
        (ErrorCode::RATE_LIMITED, Some(429), DeadEnd::RateLimit),
        (ErrorCode::PROVIDER_ERROR, Some(429), DeadEnd::RateLimit),
        (ErrorCode::PROVIDER_ERROR, Some(500), DeadEnd::Provider),
        (ErrorCode::PROVIDER_NETWORK_ERROR, None, DeadEnd::Provider),
        (ErrorCode::MODE_INVALID_OUTPUT, None, DeadEnd::InvalidOutput),
        (ErrorCode::COST_UNKNOWN, None, DeadEnd::Accounting),
        (ErrorCode::DAILY_MAX_REACHED, None, DeadEnd::CapRefusal),
    ] {
        let error = serde_json::from_value(serde_json::json!({"code":code,"text":"fixture","retryable":true,"providerStatus":status})).unwrap();
        assert_eq!(help::classify_error(&error), expected);
    }
}

#[test]
fn dismissed_contest_recovery_does_not_reappear() {
    use squad_protocol::*;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let id = ContestId::new();
    app.session.contests.entry(id).or_default().state =
        Some(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Forge,
            state_version: 1,
            status: Text::new("FAILED").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }));
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Failed));
    app.session.dismiss_error();
    assert_eq!(help::dead_end(&app), None);
}

#[test]
fn dead_end_accounting_is_dismissible_and_current_error_wins() {
    use squad_tui::app::EscapeAction;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.snapshot.daily_spend.unknown_calls = 1;
    app.session.snapshot.daily_spend.reserved_usd = 0.95;
    app.session.last_error = Some("Current request failed".into());
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Error));
    app.escape(Duration::ZERO);
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert_eq!(app.escape_action(Duration::ZERO), EscapeAction::Accounting);
    app.escape(Duration::ZERO);
    assert_ne!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert_eq!(app.session.snapshot.daily_spend.unknown_calls, 1);
    assert_eq!(app.session.snapshot.daily_spend.reserved_usd, 0.95);
    app.session.snapshot.daily_spend.unknown_calls = 2;
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
}

#[test]
fn session_picker_empty_and_listing_failure_keep_a_way_back() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for unavailable in [false, true] {
        for close in [KeyCode::Esc, KeyCode::Char('q')] {
            let mut app =
                App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
            if unavailable {
                // No navigation backend is a listing error, not proof that no
                // sessions exist. Keep its visible retry and leave controls.
                app.open_sessions();
            } else {
                app.session_picker = Some(Default::default());
            }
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
            assert!(
                text.contains("Esc / q close") && text.contains("Ctrl+C exit"),
                "{text}"
            );
            if unavailable {
                assert!(
                    text.contains("Session list unavailable") && text.contains("Enter retries"),
                    "{text}"
                );
                assert!(
                    !text.contains("No saved sessions") && !text.contains("Start work"),
                    "{text}"
                );
            } else {
                assert!(
                    text.contains("No saved sessions") && text.contains("Start work"),
                    "{text}"
                );
            }
            app.handle(
                Event::Key(KeyEvent::new(close, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(app.session_picker.is_none() && !app.quit);
        }
    }
}

#[test]
fn ping_recovery_always_names_a_way_forward_at_both_sizes() {
    for size in [(80, 24), (140, 42)] {
        for can_continue in [false, true] {
            let models = ["a", "b", "judge"]
                .into_iter()
                .map(|nick| squad_core::ping::PingResult {
                    nick: nick.into(),
                    model: format!("fixture/{nick}"),
                    free: true,
                    price_known: true,
                    ok: nick == "judge" || (can_continue && nick == "b"),
                    detail: if nick == "a" {
                        "rate limited (not a broken model); wait and retry"
                    } else {
                        "timed out; retry"
                    }
                    .into(),
                    response: None,
                    latency_ms: 15,
                    cached_age_seconds: None,
                    readiness: None,
                })
                .collect();
            let report = squad_core::ping::PingReport {
                models,
                notice: Some(squad_core::ping::FREE_NOTICE.into()),
            };
            let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| {
                    squad_tui::startup::render_ping_failure(&report, f.area(), f.buffer_mut())
                })
                .unwrap();
            let text: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                flat.contains("Enter/r Retry check")
                    && flat.contains("q Quit")
                    && flat.contains("Help")
            );
            assert!(flat.contains("> Enter/r Retry the check"));
            assert!(flat.contains("m Choose different models"));
            assert!(!text.contains("fixture/"));
            assert_eq!(
                flat.contains("c Continue without the failed ones"),
                can_continue
            );
            if !can_continue {
                assert!(!text.to_lowercase().contains("continue without"), "{text}");
                assert!(!text.contains("Have fun"), "{text}");
            }
            // Each failure is named in its own words; models that answered are not described
            // by a leftover failure sentence.
            assert!(text.contains("rate limited"));
            assert_eq!(text.contains("timed out"), !can_continue);
            assert!(!text.contains("environment file"));
        }
    }
}

#[test]
fn wizard_key_and_empty_picker_show_recovery_at_both_sizes() {
    for (width, height) in [(80, 24), (140, 42)] {
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        squad_tui::wizard::render_key(area, &mut buffer, 0, "No key saved.");
        let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(
            text.contains("Enter Check key") && text.contains("Esc Quit") && text.contains("Help")
        );
        let picker = squad_tui::wizard::Picker::new(
            vec![],
            squad_core::ping::PingReport {
                models: vec![],
                notice: None,
            },
            true,
        );
        picker.render(area, &mut buffer);
        let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(
            text.contains("Retry scan") && text.contains("q Back") && text.contains("Esc Back")
        );
    }
}

#[test]
fn room_ping_table_shows_all_thirteen_roles_and_close_control() {
    for (w, h) in [(80, 24), (140, 42)] {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(w, h)).unwrap());
        let mut rows = vec!["Model ping check".to_owned()];
        rows.extend((0..12).map(|i| {
            format!("member{i}: rate limited (not broken); wait and retry with another free model")
        }));
        rows.push("judge: ok (checked 0 min ago)".into());
        app.transient = Some(rows.join("\n"));
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("member11")
                && frame.contains("judge: ok")
                && frame.contains("Esc Close")
                && frame.contains("Help")
        );
    }
}

/// Words that belong to the code, not to the person reading the screen.
const INTERNAL: [&str; 7] = [
    "hints",
    "schema",
    "environment file",
    "env file",
    "price unresolved",
    "FREE?",
    "unresolved",
];

fn screen_text(buffer: &ratatui::buffer::Buffer) -> String {
    buffer.content.iter().map(|c| c.symbol()).collect()
}

fn result(nick: &str, free: bool, ok: bool, detail: &str) -> squad_core::ping::PingResult {
    squad_core::ping::PingResult {
        nick: nick.into(),
        model: format!("vendor/{nick}-model:free"),
        free,
        price_known: true,
        ok,
        detail: detail.into(),
        response: None,
        latency_ms: 20,
        cached_age_seconds: None,
        readiness: None,
    }
}

fn candidates(nicks: &[(&str, bool)]) -> Vec<squad_protocol::roster::PickerCandidate> {
    nicks
        .iter()
        .enumerate()
        .map(
            |(i, (nick, free))| squad_protocol::roster::PickerCandidate {
                id: format!("vendor/{nick}-model:free"),
                nick: (*nick).into(),
                free: *free,
                note: None,
                order: i as u32,
                hidden: false,
            },
        )
        .collect()
}

#[test]
fn nothing_answered_says_so_and_offers_only_what_can_help_in_every_theme() {
    use squad_tui::fx::{ColorTier, ThemeMode};
    for (tier, mode) in [
        (ColorTier::TrueColor, ThemeMode::Dark),
        (ColorTier::TrueColor, ThemeMode::Light),
        (ColorTier::Ansi16, ThemeMode::Dark),
        (ColorTier::NoColor, ThemeMode::Mono),
    ] {
        for (width, height) in [(80, 24), (140, 42)] {
            let nicks = [("alpha", true), ("beta", true), ("gamma", false)];
            let report = squad_core::ping::PingReport {
                models: vec![
                    result(
                        "alpha",
                        true,
                        false,
                        "not found; OpenRouter has no model with this name",
                    ),
                    result(
                        "beta",
                        true,
                        false,
                        "rate limited (not a broken model); wait and retry",
                    ),
                    result("gamma", false, false, "no access; needs credits"),
                ],
                notice: None,
            };
            // A busy model can still be ticked, so this is not yet a dead end.
            let busy = squad_tui::wizard::Picker::new(candidates(&nicks), report, true);
            assert!(!busy.nothing_works());
            let report = squad_core::ping::PingReport {
                models: vec![
                    result(
                        "alpha",
                        true,
                        false,
                        "not found; OpenRouter has no model with this name",
                    ),
                    result(
                        "beta",
                        true,
                        false,
                        "not found; OpenRouter has no model with this name",
                    ),
                    result("gamma", false, false, "no access; needs credits"),
                ],
                notice: None,
            };
            let mut picker = squad_tui::wizard::Picker::new(candidates(&nicks), report, true);
            assert!(picker.nothing_works());
            let theme = squad_tui::theme::Theme::with_mode(tier, mode);
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            picker.render_themed(&theme, area, &mut buffer);
            let text = screen_text(&buffer);
            for needle in [
                "No models answered",
                "Retry scan",
                "Esc Back to change key",
                "q Back",
                "not found",
            ] {
                assert!(text.contains(needle), "{needle}: {text}");
            }
            // The normal picker's promises are gone: nothing can be saved or all-ticked.
            assert!(!text.contains("Save and open") && !text.contains("All free"));
            assert!(!text.contains("Selected 0"));
            for word in INTERNAL {
                assert!(!text.contains(word), "{word}: {text}");
            }
            assert!(!picker.valid());
            assert!(picker.message.contains("nothing to save"));
        }
    }
}

#[test]
fn first_run_screens_stay_readable_and_honest_in_mono_and_at_both_sizes() {
    use squad_tui::fx::{ColorTier, ThemeMode};
    let nicks = [("alpha", true), ("beta", true), ("gamma", false)];
    let report = squad_core::ping::PingReport {
        models: vec![
            result("alpha", true, true, "ok (20 ms)"),
            result(
                "beta",
                true,
                false,
                "not found; OpenRouter has no model with this name",
            ),
            result("gamma", false, false, "no access; needs credits"),
        ],
        notice: None,
    };
    let picker = squad_tui::wizard::Picker::new(candidates(&nicks), report, true);
    for (tier, mode) in [
        (ColorTier::NoColor, ThemeMode::Mono),
        (ColorTier::TrueColor, ThemeMode::Dark),
        (ColorTier::TrueColor, ThemeMode::Light),
    ] {
        let theme = squad_tui::theme::Theme::with_mode(tier, mode);
        for (width, height) in [(80, 24), (140, 42)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            picker.render_themed(&theme, area, &mut buffer);
            let text = screen_text(&buffer);
            // Free and paid, ok and failed are told apart by their words, never by hue.
            for needle in [
                "FREE",
                "PAID",
                "✓ answered",
                "✗ not found",
                "○ needs credits",
                "1 ticked. You can tick up to 12.",
                "Save and open",
            ] {
                assert!(
                    text.contains(needle),
                    "{needle} {mode:?} {width}x{height}: {text}"
                );
            }
            // Free models come first, then paid: never interleaved.
            assert!(text.find("alpha").unwrap() < text.find("gamma").unwrap());
            for word in INTERNAL {
                assert!(!text.contains(word), "{word}: {text}");
            }
            if tier == ColorTier::NoColor {
                assert!(
                    buffer
                        .content
                        .iter()
                        .all(|c| c.fg == ratatui::style::Color::Reset
                            && c.bg == ratatui::style::Color::Reset),
                    "mono drew colour"
                );
            }
            let mut key = ratatui::buffer::Buffer::empty(area);
            squad_tui::wizard::render_key_themed(
                &theme,
                area,
                &mut key,
                9,
                "Key rejected; create or paste another key.",
                squad_tui::wizard::Tone::Problem,
            );
            let key_text = screen_text(&key);
            assert!(key_text.contains("•••••••••") && key_text.contains("Key rejected"));
            assert!(key_text.contains("Enter Check key") && key_text.contains("Esc Quit"));
        }
    }
}

#[test]
fn saved_line_says_where_and_who_can_read_it() {
    let line = squad_tui::startup::saved_line(std::path::Path::new("/srv/squad/settings.env"));
    assert!(line.contains("settings.env") && !line.contains("/srv/squad"));
    if cfg!(unix) {
        assert!(line.contains("Only you can read it"));
    }
}

#[test]
fn first_run_screens_never_panic_in_tiny_or_odd_terminals() {
    use squad_tui::fx::{ColorTier, ThemeMode};
    let nicks = [("alpha", true), ("beta", false)];
    let report = squad_core::ping::PingReport {
        models: vec![
            result("alpha", true, true, "ok (20 ms)"),
            result("beta", false, false, "no access; needs credits"),
            result("judge", true, true, "ok (20 ms)"),
        ],
        notice: Some(squad_core::ping::FREE_NOTICE.into()),
    };
    let picker = squad_tui::wizard::Picker::new(candidates(&nicks), report.clone(), false);
    let theme = squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark);
    for (width, height) in [
        (1, 1),
        (10, 3),
        (29, 9),
        (30, 10),
        (45, 12),
        (60, 14),
        (200, 60),
    ] {
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        picker.render_themed(&theme, area, &mut buffer);
        squad_tui::wizard::render_key_themed(
            &theme,
            area,
            &mut buffer,
            400,
            "A status line that is far longer than the terminal is wide, to be wrapped.",
            squad_tui::wizard::Tone::Working,
        );
        squad_tui::startup::render_ping_failure_themed(&theme, &report, area, &mut buffer);
        squad_tui::startup::render_ping_help_themed(&theme, area, &mut buffer);
        squad_tui::startup::render_scan_help_themed(&theme, area, &mut buffer);
    }
}

#[test]
fn dead_end_guided_screens_always_show_next_back_and_exit() {
    use squad_tui::guided::{Door, Screen};
    let screens = [
        Screen::Start,
        Screen::Modes(Door::Build),
        Screen::Modes(Door::Break),
        Screen::Input(Door::Build, "$tournament".into()),
        Screen::Participants(Door::Build, "$tournament".into(), "A plan".into()),
        Screen::Offer,
    ];
    for screen in screens {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        app.guided.screen = Some(screen.clone());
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
        assert!(
            text.contains("Enter")
                && text.contains("Esc")
                && text.contains("Ctrl+G")
                && text.contains("normal prompt"),
            "{screen:?}: {text}"
        );
        app.notice = Some("Cannot open plan. Edit path; Esc back.".into());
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
        assert!(
            text.contains("Cannot open plan.") && text.contains("normal prompt"),
            "{screen:?}: {text}"
        );
    }
}

#[path = "support/nancy_view.rs"]
mod nancy_view;
#[test]
fn dead_end_nancy_complete_failed_stopped_show_options_and_exit() {
    use squad_protocol::*;
    for status in [
        NegativeNancyStatus::Complete,
        NegativeNancyStatus::Failed,
        NegativeNancyStatus::Stopped,
    ] {
        let session = nancy_view::session(status);
        let view = &session.contests.values().next().unwrap().negative_nancy;
        let text = squad_tui::widgets::negative_nancy::render(view).join("\n");
        for option in [
            "Next:",
            "> /save",
            "/export negative_nancy",
            "Ctrl+C when idle: leave",
        ] {
            assert!(text.contains(option), "{status:?}: {text}");
        }
        assert!(!text.contains("/quit"), "{status:?}: {text}");
    }
}

#[test]
fn theme_picker_shows_keep_restore_and_exit_without_work() {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    let previous = a.theme.name().to_owned();
    a.handle(
        crossterm::event::Event::Paste("/theme".into()),
        Duration::ZERO,
    );
    a.submit();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    for label in ["Enter keep", "Esc restore previous", "Ctrl+C exit"] {
        assert!(text.contains(label), "missing {label}: {text}");
    }
    a.handle(
        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Esc,
            crossterm::event::KeyModifiers::NONE,
        )),
        Duration::ZERO,
    );
    assert_eq!(a.theme.name(), previous);
    assert!(a.theme_picker.is_none() && a.pending.is_none());
}

#[tokio::test]
async fn accounting_wait_is_only_offered_after_provider_execution_ends() {
    use squad_protocol::*;
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::default();
    let work_id = WorkId::new();
    let mut work = WorkStateEvent {
        work_id,
        trigger_event_id: EventId::new(),
        target: Target::Member("member0".parse().unwrap()),
        context_id: ContextId("main".into()),
        attempt: 1,
        status: WorkStatus::Running,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    };
    room.commit(Actor::System, EnvelopePayload::WorkState(work.clone()));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.restore(room.state().await);
    app.session.snapshot.daily_spend.unknown_calls = 1;
    assert!(app.session.execution_in_flight());
    assert_ne!(help::dead_end(&app), Some(DeadEnd::Accounting));
    let message = help::recovery_message(&app, DeadEnd::Accounting);
    assert!(message.contains("Models are working"));
    assert!(!message.contains("Wait for accounting to settle"));
    work.status = WorkStatus::Completed;
    room.commit(Actor::System, EnvelopePayload::WorkState(work));
    app.session.restore(room.state().await);
    app.session.snapshot.daily_spend.unknown_calls = 1;
    assert!(!app.session.execution_in_flight());
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert!(
        help::recovery_message(&app, DeadEnd::Accounting).contains("Wait for accounting to settle")
    );
}

#[test]
fn every_registered_phase_keeps_a_visible_exit_and_help_entry() {
    use squad_protocol::*;
    for phase in help::states::mode_phases() {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        app.session.snapshot.context.active_contest =
            Some(ContestState::Generic(GenericContestState {
                contest_id: ContestId::new(),
                kind: serde_json::from_value(serde_json::json!(help::topic(phase.context).id))
                    .unwrap(),
                state_version: 1,
                status: Text::new(&phase.wire).unwrap(),
                step_id: None,
                artifact_event_ids: vec![],
                terminal_reason: None,
            }));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Ctrl+C") && frame.contains("F1"),
            "{phase:?}: {frame}"
        );
    }
}

#[test]
fn help_index_has_a_preselected_context_answer_and_visible_exit() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    for &context in help::HelpContext::ALL {
        let mut reader = squad_tui::widgets::help::HelpState::new(context);
        reader.key(&KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(reader.selected, 0);
        assert_eq!(reader.topics().first(), Some(&context));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::widgets::help::render(&reader, f.area(), f.buffer_mut()))
            .unwrap();
        let frame: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("> What can I do here?")
                && frame.contains("Enter open topic")
                && frame.contains("Esc"),
            "{context:?}: {frame}"
        );
        reader.key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(reader.context, context);
    }
}

#[path = "support/saved_followups.rs"]
mod saved_followups;

#[test]
fn every_mode_end_menu_has_a_working_default_and_labelled_escape() {
    use squad_protocol::*;
    use squad_tui::{now_what::ResultPlan, session::LifecycleStatus};
    for &context in help::HelpContext::ALL {
        if !help::costs::is_mode(context) {
            continue;
        }
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::Failed,
            LifecycleStatus::Stopped,
            LifecycleStatus::Cancelled,
        ] {
            for expert in [false, true] {
                let mut app =
                    App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
                app.guided.enabled = !expert;
                app.session.snapshot.context.roster =
                    ["member0", "member1"].map(|s| s.parse().unwrap()).to_vec();
                let mut result = ResultPlan {
                    chain: None,
                    repeat: None,
                    id: ContestId::new(),
                    kind: serde_json::from_value(serde_json::json!(help::topic(context).id))
                        .unwrap(),
                    question: "Design a backup plan".into(),
                    rematch_prompt: "Design a backup plan".into(),
                    rematch_command: None,
                    plan: Some("Keep daily backups and test restores.".into()),
                    action: None,
                    champion: None,
                    members: vec!["member0".into(), "member1".into()],
                    saved: None,
                    root: None,
                    findings: None,
                    status,
                    error: None,
                    can_save: true,
                };
                saved_followups::attach(&mut app, &mut result);
                app.now_what.result = Some(result);
                app.rebuild_now_what();
                let menu = app
                    .now_what
                    .menu
                    .as_ref()
                    .expect("end state must offer a decision");
                assert!(menu.selected < menu.options.len() && menu.exit < menu.options.len());
                assert!(
                    !menu.unavailable.contains_key(&menu.selected),
                    "{context:?} {status:?}: unavailable default"
                );
                let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
                terminal
                    .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
                    .unwrap();
                let frame: String = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect();
                assert!(
                    frame.contains("Enter") && frame.contains("Esc") && frame.contains("Ctrl+C"),
                    "{context:?} {status:?} expert={expert}: {frame}"
                );
                assert!(
                    frame.contains('>') || frame.contains('▶'),
                    "missing visible default: {context:?} {status:?}: {frame}"
                );
            }
        }
    }
}

#[test]
fn every_unscoped_error_has_a_visible_safe_default_and_help() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_protocol::*;
    let contracts: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../docs/help/state-contracts.json")).unwrap();
    for contract in contracts
        .iter()
        .filter(|row| row["key"].as_str().unwrap().starts_with("refusal/"))
    {
        let code: ErrorCode = serde_json::from_value(serde_json::json!(
            contract["key"]
                .as_str()
                .unwrap()
                .strip_prefix("refusal/")
                .unwrap()
        ))
        .unwrap();
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        let cause = help::recovery::repair(code);
        app.session.error_payload = Some(squad_core::router::error(code, cause));
        app.session.last_error = Some(cause.into());
        app.expire(Duration::ZERO);
        let decision =
            squad_tui::recovery::decision(&app).expect("unscoped errors need labelled options");
        assert_eq!(
            decision.options.iter().filter(|o| o.selected).count(),
            1,
            "{code:?}"
        );
        assert!(
            decision
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Cancel)
        );
        assert!(
            !decision
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Submit)
        );
        let selected = decision
            .options
            .iter()
            .find(|o| o.selected)
            .unwrap()
            .clone();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(
            text.contains(&format!("> {}", selected.key)),
            "default not visible for {code:?}: {text}"
        );
        assert!(
            text.contains("Esc cancel") && text.contains("Ctrl+C exit"),
            "exit not visible for {code:?}: {text}"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            app.help
                .as_ref()
                .unwrap()
                .notice
                .as_deref()
                .unwrap()
                .contains(&selected.label),
            "{code:?}"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            app.help.is_none() && app.pending.is_none(),
            "help must not activate a recovery option"
        );
    }
}

#[test]
fn an_unscoped_notice_shows_its_repair_before_asking_the_user_to_edit() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.error_payload = Some(squad_core::router::error(
        squad_protocol::ErrorCode::INVALID_COMMAND,
        "Fixture diagnostic without a repair.",
    ));
    app.expire(Duration::ZERO);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(text.contains("The command is not supported here."));
    assert!(text.find("The command").unwrap() < text.find("Fixture diagnostic").unwrap());
    assert!(text.contains("F1 help") && text.contains("Ctrl+C exit"));
}
