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
                    "stopped" => "Review partial",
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
        EscapeAction::Stop
    );
    assert_eq!(app.escape_action(Duration::from_secs(1)).hint(), "Esc stop");
    app.escape(Duration::from_secs(1));
    assert!(app.pending.is_some());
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
fn expired_confirmation_hint_matches_rearming_escape() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.stop_confirmation = Some(Duration::from_secs(2));
    app.notice = Some("Press Esc again".into());
    assert_eq!(app.escape_action(Duration::from_secs(3)).hint(), "");
    app.escape(Duration::from_secs(3));
    assert!(app.pending.is_none());
    assert_eq!(app.escape_action(Duration::from_secs(3)).hint(), "Esc stop");
}
