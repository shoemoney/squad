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
                && frame.contains("help")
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
        let frame: String = terminal.backend().buffer().content[80 * 15..80 * 19]
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            frame.contains("Next:")
                && frame.contains(if notice.is_none() {
                    "Write @all"
                } else {
                    "Read the error"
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
fn dead_end_missing_key_and_locked_screens_offer_next_action() {
    use squad_tui::screens;
    for missing in [true, false] {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                let area = f.area();
                if missing {
                    screens::missing_key(area, f.buffer_mut(), std::path::Path::new("/tmp/config"));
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
            frame.contains("Next:")
                && frame.to_lowercase().contains("exit")
                && frame.contains("help")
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
            frame.contains("Next:") && frame.contains("Read the error"),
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
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.open_sessions();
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
        text.contains("Esc / q close")
            && text.contains("No saved sessions")
            && text.contains("Ctrl+C exit")
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.session_picker.is_none() && !app.quit);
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
            assert!(
                text.contains("r Retry check") && text.contains("q Quit") && text.contains("Help")
            );
            assert_eq!(text.contains("c Continue"), can_continue);
            assert!(text.contains("rate limited") && text.contains("timed out"));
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
            text.contains("Retry scan") && text.contains("q Quit") && text.contains("Esc Back")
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
