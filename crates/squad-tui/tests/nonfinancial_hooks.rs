use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, recovery};
use std::time::Duration;
fn app(size: (u16, u16)) -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    a.guided.screen = None;
    a.tips_enabled = false;
    a.session.snapshot.context.roster = vec!["alpha".parse().unwrap(), "beta".parse().unwrap()];
    a
}
fn key(a: &mut App, code: KeyCode) {
    a.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|r| {
            r.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn pick(size: (u16, u16)) -> App {
    let mut a = app(size);
    let id = ContestId::new();
    a.session.snapshot.context.pending_pick = Some(parser::PendingPick {
        contest_id: id,
        mode: parser::QuestionFirstMode::Debate,
        eligible: a.session.snapshot.context.roster.clone(),
    });
    a.session.snapshot.context.active_contest =
        Some(ContestState::Selection(ContestSelectionState {
            contest_id: id,
            kind: ContestKind::Debate,
            state: ContestSelectionStatus::AwaitingPick,
            state_version: 1,
            question_message_id: MessageId::new(),
            addressed: a.session.snapshot.context.roster.clone(),
            answers: vec![],
            required_picks: 2,
        }));
    a
}
#[test]
fn awaited_pick_escape_stops_once_after_upper_help_closes() {
    let mut failures = Vec::new();
    for size in [(80, 24), (120, 36)] {
        let mut a = pick(size);
        let screen = draw(&mut a, size);
        assert!(screen.contains("Pick:"), "{screen}");
        assert!(
            screen.contains("Esc") && screen.contains("stop"),
            "{screen}"
        );
        key(&mut a, KeyCode::F(1));
        let screen = draw(&mut a, size);
        assert!(screen.contains("Help"), "{screen}");
        key(&mut a, KeyCode::Esc);
        assert!(a.help.is_none() && a.pending.is_none());
        let _ = draw(&mut a, size);
        key(&mut a, KeyCode::Esc);
        if !matches!(a.pending, Some(Request::Stop { .. })) {
            failures.push(format!(
                "{size:?}: Esc did not Stop selection: {:?}",
                a.pending
            ));
        }
        assert!(
            a.stop_confirmation.is_none(),
            "selection must not arm ordinary stop"
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn recovery_plain_and_shared_keep_one_computed_recommendation() {
    let mut failures = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for shared in [false, true] {
            let mut a = app(size);
            let mut e = squad_core::router::error(
                ErrorCode::CONTEXT_TOO_LARGE,
                "Keep the saved request while choosing a repair.",
            );
            let count = if shared { 5 } else { 3 };
            let options = (0..count)
                .map(|i| RecoveryOption {
                    key: if i == count - 1 {
                        "q".into()
                    } else {
                        (i + 1).to_string()
                    },
                    label: if i == 0 {
                        "Repair retained input (recommended)".into()
                    } else if i == count - 1 {
                        "Leave; keep draft".into()
                    } else {
                        format!("Repair {i}")
                    },
                    selected: i == 0,
                    action: if i == count - 1 {
                        RecoveryAction::Cancel
                    } else {
                        RecoveryAction::Edit
                    },
                    draft: None,
                    entry_tokens: None,
                })
                .collect();
            e.recovery = Some(RecoveryDecision {
                options,
                details: serde_json::json!({}),
            });
            a.session.error_payload = Some(e);
            recovery::ensure_decision(&mut a);
            let original = recovery::decision(&a).unwrap().details["recommendedIndex"].clone();
            if original != serde_json::json!(0) {
                failures.push(format!("{size:?} shared={shared}: no computed index"));
            }
            let initial = draw(&mut a, size);
            if initial.matches("(recommended)").count() != 1 {
                failures.push(format!(
                    "{size:?} shared={shared}: initial duplicate recommendation: {initial}"
                ));
            }
            key(&mut a, KeyCode::Down);
            let screen = draw(&mut a, size);
            assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
            assert!(screen.contains("Repair retained input"), "{screen}");
            assert_eq!(
                recovery::decision(&a).unwrap().details["recommendedIndex"],
                original
            );
            if shared && a.recovery_menu_view.as_ref().unwrap().1.recommended != Some(0) {
                failures.push(format!(
                    "{size:?}: shared menu lost computed recommendation"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn completion_footer_tracks_prefix_exact_and_tab_intent() {
    let mut failures = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for (token, tab, accepts) in [
            ("@al", false, true),
            ("@alpha", false, false),
            ("@alpha", true, true),
        ] {
            let mut a = app(size);
            a.handle(Event::Paste(token.into()), Duration::ZERO);
            if tab {
                key(&mut a, KeyCode::Tab);
            }
            assert!(a.completion_open);
            let screen = draw(&mut a, size);
            let expected = if accepts {
                "Enter accept"
            } else {
                "Enter send"
            };
            if !screen.contains(expected)
                || !screen.contains("Tab accept")
                || !screen.contains("Esc close")
            {
                failures.push(format!(
                    "{size:?}, {token}, tab={tab}: missing {expected}/Tab/Esc"
                ));
            }
            insta::assert_snapshot!(
                format!(
                    "completion_{}_{}_{}x{}",
                    if token == "@al" { "prefix" } else { "exact" },
                    if tab { "tabbed" } else { "typed" },
                    size.0,
                    size.1
                ),
                screen
            );
            let mut tab_app = app(size);
            tab_app.handle(Event::Paste(token.into()), Duration::ZERO);
            key(&mut tab_app, KeyCode::Tab);
            key(&mut tab_app, KeyCode::Tab);
            assert_eq!(tab_app.input.text(), "@alpha ");
            assert!(tab_app.pending.is_none());
            key(&mut a, KeyCode::Enter);
            if accepts {
                assert!(a.pending.is_none());
                assert_eq!(a.input.text(), "@alpha ");
            } else {
                assert!(!a.completion_open);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn stored_recovery_recommendation_wins_over_disabled_legacy_label() {
    let mut failures = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for shared in [false, true] {
            let mut a = app(size);
            let count = if shared { 5 } else { 3 };
            let options = (0..count)
                .map(|i| RecoveryOption {
                    key: if i == count - 1 {
                        "q".into()
                    } else {
                        (i + 1).to_string()
                    },
                    label: match i {
                        0 => "Old repair (recommended)".into(),
                        1 => "Keep the saved draft".into(),
                        _ => format!("Choice {i}"),
                    },
                    selected: i == 1,
                    action: if i == count - 1 {
                        RecoveryAction::Cancel
                    } else {
                        RecoveryAction::Edit
                    },
                    draft: None,
                    entry_tokens: None,
                })
                .collect();
            let mut error =
                squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, "Keep the existing input.");
            error.recovery = Some(RecoveryDecision {
                options,
                details: serde_json::json!({"recommendedIndex":1,"disabled":{"0":"This repair is unavailable."}}),
            });
            a.session.error_payload = Some(error);
            recovery::ensure_decision(&mut a);
            let frame = draw(&mut a, size);
            if frame.matches("(recommended)").count() != 1
                || !frame.lines().any(|line| {
                    line.contains("Keep the saved draft") && line.contains("(recommended)")
                })
                || frame.contains("Old repair (recommended)")
            {
                failures.push(format!("{size:?} shared={shared}: {frame}"));
            }
            assert_eq!(
                recovery::decision(&a).unwrap().details["recommendedIndex"],
                1
            );
            assert!(a.pending.is_none());
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn guided_and_rename_editors_are_real_text_focus_at_both_sizes() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app(size);
        for screen in [
            squad_tui::guided::Screen::Input(squad_tui::guided::Door::Build, "$tournament".into()),
            squad_tui::guided::Screen::Participants(
                squad_tui::guided::Door::Build,
                "$tournament".into(),
                "retained brief".into(),
            ),
        ] {
            a.guided.screen = Some(screen);
            let _ = draw(&mut a, size);
            assert!(a.text_entry_focused());
            assert!(a.pending.is_none());
        }
        a.guided.screen = None;
        a.session_picker = Some(Default::default());
        a.session_picker.as_mut().unwrap().edit = squad_tui::session_picker::PickerEdit::Rename {
            text: "retained name".into(),
            cursor: 0,
        };
        let _ = draw(&mut a, size);
        assert!(a.text_entry_focused());
        a.session_picker.as_mut().unwrap().edit = squad_tui::session_picker::PickerEdit::Delete {
            choice: 0,
            files: String::new(),
        };
        let _ = draw(&mut a, size);
        assert!(!a.text_entry_focused());
        assert!(a.pending.is_none());
    }
}

#[test]
fn blocked_carried_enter_explains_the_current_nonfinancial_choice() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app(size);
        a.attach_input();
        a.guided.screen = Some(squad_tui::guided::Screen::Start);
        let _ = draw(&mut a, size);
        a.input_frame_shown();
        key(&mut a, KeyCode::Enter);
        assert!(matches!(
            a.guided.screen,
            Some(squad_tui::guided::Screen::Modes(_))
        ));
        let _ = draw(&mut a, size);
        a.input_frame_shown();
        key(&mut a, KeyCode::Enter);
        let screen = draw(&mut a, size);
        assert!(screen.contains("Choose how to build"), "{screen}");
        assert!(screen.contains("Fresh choice key required"), "{screen}");
        assert!(a.pending.is_none());
    }
}
