use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, widgets::preflight::PreflightView};
fn estimate(calls: u32) -> DebateEstimate {
    DebateEstimate {
        estimated_usd: 0.1234,
        reserved_usd: 0.5,
        remaining_usd: 20.0,
        model_calls: calls,
    }
}
fn debate(rounds: u32, judge: bool, opening: bool, judge_only: bool, calls: u32) -> PreflightView {
    PreflightView {
        pending: false,
        plan: PendingPreflight::Debate(DebatePreflight {
            judge_only,
            debate_id: DebateId::new(),
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: estimate(calls),
            judge_model: judge.then(|| "judge/model".into()),
            warning: None,
            confirmation_required: true,
            debaters: [Nick::new("grok").unwrap(), Nick::new("gemini").unwrap()],
            rounds,
            judge_requested: judge,
            opening_round_required: opening,
        }),
    }
}

fn contract(limit: f64, runs: bool, size: (u16, u16)) {
    for recovery in [false, true] {
        for code in [
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('n'),
            KeyCode::Char('y'),
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = None;
            app.confirmation_limit_usd = limit;
            app.recovery_review = recovery;
            let plan = debate(3, true, false, false, 10).plan;
            let identity = match &plan {
                PendingPreflight::Debate(p) => p.plan_id,
                _ => unreachable!(),
            };
            app.session.snapshot.preflights.push(plan);
            app.handle(
                Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            let approve = code == KeyCode::Char('y') || (code == KeyCode::Enter && runs);
            assert!(
                if approve {
                    matches!(app.pending,Some(Request::DebateConfirm {plan_id,..}) if plan_id==identity)
                } else {
                    matches!(app.pending,Some(Request::DebateCancel {plan_id,..}) if plan_id==identity)
                },
                "{size:?}, limit {limit}, recovery {recovery}, {code:?}: {:?}",
                app.pending
            );
        }
    }
}
#[test]
fn contract_inside_80x24() {
    contract(1.0, true, (80, 24));
}
#[test]
fn contract_inside_120x36() {
    contract(1.0, true, (120, 36));
}
#[test]
fn contract_above_80x24() {
    contract(0.01, false, (80, 24));
}
#[test]
fn contract_above_120x36() {
    contract(0.01, false, (120, 36));
}
#[test]
fn contract_no_limit_80x24() {
    contract(0.0, false, (80, 24));
}
#[test]
fn contract_no_limit_120x36() {
    contract(0.0, false, (120, 36));
}

#[test]
fn pending_confirmation_notice_agrees_with_selected_default() {
    for size in [(80, 24), (120, 36)] {
        for (limit, default) in [
            (1.0, "Run (recommended)"),
            (0.01, "Back (recommended)"),
            (0.0, "Back (recommended)"),
        ] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = None;
            app.confirmation_limit_usd = limit;
            app.acknowledge(RequestResult::PendingConfirmation {
                request_id: EventId::new(),
                preflight: debate(3, true, false, false, 10).plan,
                cursor: Cursor::new(1).unwrap(),
            });
            assert!(
                app.notice.as_deref().unwrap_or("").contains(default),
                "{size:?}, {limit}: {:?}",
                app.notice
            );
        }
    }
}

#[test]
fn preflight_enter_owns_stale_transcript_focus() {
    for size in [(80, 24), (120, 36)] {
        let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        a.guided.screen = None;
        a.confirmation_limit_usd = 2.0;
        a.session.snapshot.context.roster =
            ["grok", "gemini"].map(|nick| nick.parse().unwrap()).into();
        a.input
            .restore_submission("@grok @gemini $debate Focus-safe topic");
        a.submit();
        let request = a.pending.take().expect("submission must reach admission");
        let request_id = squad_core::router::request_id(&request);
        assert!(a.awaiting_ack);
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert!(!a.focus_input);
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id,
            preflight: debate(3, true, false, false, 10).plan,
            cursor: Cursor::new(1).unwrap(),
        });
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            std::time::Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::DebateConfirm { .. })),
            "transcript stole Enter at {size:?}"
        );
        assert!(!a.action_menu);
    }
}

#[test]
fn repeat_enter_is_inert_across_room_modal_owners() {
    use squad_tui::{palette::Palette, widgets::help::HelpState};
    for size in [(80, 24), (120, 36)] {
        for owner in [
            "preflight",
            "sessions",
            "palette",
            "help",
            "search",
            "export",
            "discard",
            "models",
            "diagnostics",
            "rename",
            "delete",
            "theme",
            "actions",
        ] {
            let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            a.guided.screen = None;
            match owner {
                "preflight" => a
                    .session
                    .snapshot
                    .preflights
                    .push(debate(3, true, false, false, 10).plan),
                "sessions" => a.session_picker = Some(Default::default()),
                "rename" | "delete" => {
                    use squad_tui::session_picker::{PickerEdit, SessionEntry, SessionPicker};
                    a.session_picker = Some(SessionPicker {
                        entries: vec![SessionEntry {
                            id: "other".into(),
                            label: "Saved session".into(),
                            unavailable: false,
                        }],
                        edit: if owner == "rename" {
                            PickerEdit::Rename {
                                text: "keep name".into(),
                                cursor: 9,
                            }
                        } else {
                            PickerEdit::Delete {
                                choice: 1,
                                files: "saved files".into(),
                            }
                        },
                        ..Default::default()
                    });
                }
                "theme" => a.open_themes(),
                "actions" => a.action_menu = true,
                "palette" => a.palette = Some(Palette::from_app(&a)),
                "help" => a.help = Some(HelpState::new(squad_tui::help::HelpContext::Composer)),
                "search" => a.open_search(),
                "export" => a.export_path = Some(Default::default()),
                "discard" => {
                    a.input.restore_submission("keep draft");
                    a.request_quit();
                }
                "models" => a.participant_details = true,
                "diagnostics" => a.debug_open = true,
                _ => unreachable!(),
            }
            let draft = a.input.text().to_owned();
            let mut key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
            key.kind = crossterm::event::KeyEventKind::Repeat;
            a.handle(Event::Key(key), std::time::Duration::ZERO);
            assert!(a.pending.is_none() && !a.quit, "{owner} at {size:?}");
            assert_eq!(a.input.text(), draft);
            assert!(
                a.switch_session.is_none()
                    && a.pending_export.is_none()
                    && a.pending_save.is_none()
            );
            if let Some(picker) = &a.session_picker {
                assert!(picker.notice.is_none());
            }
        }
    }
}
