use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{ColorTier, TerminalCaps, ThemeMode},
    now_what::{Action, ResultPlan, followup_request},
    save::SavedResult,
    session::LifecycleStatus,
    widgets::menu::{Choice, Menu, OptionRow},
};
use std::path::PathBuf;
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.session.snapshot.context.roster = (0..4)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    app
}
fn plan(kind: ContestKind, status: LifecycleStatus) -> ResultPlan {
    ResultPlan {chain:None,id:ContestId::new(),kind,question:"Design an offline marketplace".into(),rematch_prompt:"Design an offline marketplace".into(),rematch_command:None,plan:Some("Use a bounded queue".into()),action:None,champion:Some("member0".into()),members:(0..4).map(|i|format!("member{i}")).collect(),saved:Some(SavedResult{path:PathBuf::from("shoe-marketplace-plan.md"),markdown:"Use a bounded queue. @member3 can document `$tournament`.\n```rust\nlet capacity = 10;\n```\n".into(),acknowledgement:"saved".into()}),root:None,findings:None,status,error:None,can_save:true}
}
fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}
#[test]
fn menu_keys_preselection_and_escape_exit() {
    let mut menu = Menu::new(
        vec!["Pick".into()],
        vec![
            OptionRow {
                key: 'b',
                label: "Build".into(),
                compact_label: None,
                description: "Build".into(),
                price: Some("free".into()),
                action: 1,
            },
            OptionRow {
                key: 'q',
                label: "Quit".into(),
                compact_label: None,
                description: "Leave".into(),
                price: None,
                action: 2,
            },
        ],
        1,
    );
    assert_eq!(menu.selected, 0);
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)),
        Choice::Pending
    );
    assert_eq!(menu.selected, 1);
    menu.key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Choice::Selected(1)
    );
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE)),
        Choice::Selected(2)
    );
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE)),
        Choice::Selected(1)
    );
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Choice::Selected(2)
    );
}
#[test]
fn help_coverage_commands_and_palette_leave_the_menu_without_losing_result() {
    for code in [
        KeyCode::Char('$'),
        KeyCode::Char('@'),
        KeyCode::Char('/'),
        KeyCode::F(1),
    ] {
        let mut app = app();
        app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
        app.rebuild_now_what();
        assert_eq!(
            app.help_context(),
            squad_tui::help::HelpContext::GuidedMenus
        );
        app.handle(key(code), std::time::Duration::ZERO);
        assert!(app.now_what.menu.is_none());
        assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
        if code == KeyCode::F(1) {
            assert_eq!(
                app.help.as_ref().unwrap().context,
                squad_tui::help::HelpContext::GuidedMenus
            );
        } else {
            assert!(app.input.text().contains(match code {
                KeyCode::Char(c) => c,
                _ => unreachable!(),
            }));
        }
    }
}
#[test]
fn followups_have_only_the_saved_material_and_original_question() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    result.findings = Some("Missing queue limit".into());
    for action in [
        Action::BlowUp,
        Action::Forge,
        Action::Prd,
        Action::Ask,
        Action::Patch,
    ] {
        let request = followup_request(&result, action, &app.session.snapshot.context).unwrap();
        let Request::FreshMessage { input, parsed } = request else {
            panic!("expected fresh request")
        };
        let body = match parsed {
            ParsedInput::Message { body, .. } => body,
            ParsedInput::BlowItUp {
                source: parser::PlanSource::Pasted { text },
                ..
            } => text,
            ParsedInput::Forge { brief, .. } => brief,
            ParsedInput::BassAckwardsPrd { end_result, .. } => end_result,
            _ => panic!("wrong mode"),
        };
        assert!(body.contains(&result.question), "{action:?}: {body}");
        if action != Action::Patch {
            assert!(
                body.contains(result.saved.as_ref().unwrap().markdown.trim_end()),
                "{action:?}: {body}"
            );
        }
        assert!(!input.text.as_str().contains("EARLIER_PRIVATE_TURN"));
    }
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|o| o.action == Action::Patch)
    );
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|o| o.action == Action::Nancy)
    );
}
#[test]
fn cost_is_visible_before_a_paid_followup_and_confirmation_can_back_out() {
    let mut app = app();
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.session.snapshot.models = vec![model()];
    app.rebuild_now_what();
    assert!(
        app.now_what.menu.as_ref().unwrap().options[0]
            .price
            .as_deref()
            .unwrap()
            .starts_with("~$")
    );
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(app.pending.is_none());
    assert_eq!(app.now_what.confirmation, Some(Action::BlowUp));
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(app.pending.is_none());
    assert!(!app.quit);
    assert!(app.now_what.confirmation.is_none());
}
fn model() -> Model {
    Model {
        nick: Actor::Member("member0".parse().unwrap()),
        requested_slug: "fixture/member0".parse().unwrap(),
        resolved_slug: "fixture/member0".parse().unwrap(),
        roster_order: Some(0),
        context_length: 1000000,
        pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
        resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    }
}
#[test]
fn menu_snapshots_all_themes_sizes_and_end_states() {
    for (width, height) in [(80, 24), (140, 42)] {
        for (mode, tier, name) in [
            (ThemeMode::Dark, ColorTier::TrueColor, "dark"),
            (ThemeMode::Light, ColorTier::TrueColor, "light"),
            (ThemeMode::Dark, ColorTier::NoColor, "mono"),
        ] {
            for (kind, status, label, expert) in [
                (
                    ContestKind::Tournament,
                    LifecycleStatus::Complete,
                    "tournament",
                    false,
                ),
                (
                    ContestKind::Debate,
                    LifecycleStatus::Complete,
                    "debate",
                    false,
                ),
                (
                    ContestKind::Tournament,
                    LifecycleStatus::Failed,
                    "failed",
                    false,
                ),
                (
                    ContestKind::Tournament,
                    LifecycleStatus::Complete,
                    "expert",
                    true,
                ),
            ] {
                let mut app = app();
                app.now_what.result = Some(plan(kind, status));
                app.rebuild_now_what();
                let theme = squad_tui::theme::Theme::with_mode(tier, mode);
                let area = Rect::new(0, 0, width, height);
                let mut buffer = Buffer::empty(area);
                app.now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .render(area, &mut buffer, &theme, expert);
                let text = (0..height)
                    .map(|y| {
                        (0..width)
                            .map(|x| buffer[(x, y)].symbol())
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(text.contains("[q]"), "exit clipped: {text}");
                if !expert {
                    assert!(
                        text.contains("normal prompt; result kept"),
                        "hint clipped: {text}"
                    );
                }
                insta::assert_snapshot!(format!("now_what_{label}_{name}_{width}x{height}"), text);
            }
        }
    }
}

#[test]
fn reusable_input_step_has_visible_continue_and_back_controls() {
    use squad_tui::widgets::menu::Step;
    let mut step = Step::Input {
        title: "Ask the champion".into(),
        value: String::new(),
        accept: 1,
        cancel: 2,
    };
    step.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    assert!(matches!(&step,Step::Input{value,..} if value=="x"));
    assert_eq!(
        step.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Choice::Selected(1)
    );
    assert_eq!(
        step.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Choice::Selected(2)
    );
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    step.render(
        buffer.area,
        &mut buffer,
        &squad_tui::theme::Theme::new(ColorTier::NoColor),
        false,
    );
    let text = buffer
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(text.contains("[Enter] Continue") && text.contains("[Esc] Back"));
}

#[test]
fn free_rooms_label_followups_free_and_patch_requires_findings() {
    let mut app = app();
    let mut free = model();
    free.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    app.session.snapshot.models = vec![free];
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(!menu.options.iter().any(|o| o.action == Action::Patch));
    assert!(
        menu.options
            .iter()
            .filter_map(|o| o.price.as_deref())
            .all(|p| p == "free")
    );
}

#[test]
fn failed_champion_save_retries_the_exact_job_without_a_contest_lifecycle() {
    use squad_tui::save::{SaveJob, SaveSource};
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    result.action = Some(Action::Patch);
    result.saved = None;
    result.error = Some("Destination unavailable".into());
    result.root = Some(PathBuf::from("/tmp/original-plan.md"));
    let id = result.id;
    let job = SaveJob {
        request_id: EventId::new(),
        source: SaveSource::Text("Patched plan".into()),
        mode: "message".into(),
        kind: None,
        prompt: result.question.clone(),
        explicit: Some(PathBuf::from("/tmp/original-plan-patched.md")),
        cwd: PathBuf::from("/tmp"),
        meta: Default::default(),
    };
    app.now_what.retry_save = Some((id, job.clone()));
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Char('s')), std::time::Duration::ZERO);
    let (saved_id, retry) = app
        .prepare_now_what()
        .expect("retry must not depend on latest_lifecycle");
    assert_eq!(saved_id, id);
    assert_eq!(retry.explicit, job.explicit);
    assert_eq!(
        app.now_what.result.as_ref().unwrap().root.as_deref(),
        Some(std::path::Path::new("/tmp/original-plan.md"))
    );
    app.finish_now_what_save(id, Err("Still unavailable".into()));
    assert!(app.now_what.menu.is_some());
    assert!(app.now_what.retry_save.is_some());
}

#[test]
fn failed_champion_reply_has_failure_wording_and_retries_the_same_action() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Failed);
    result.action = Some(Action::Ask);
    result.saved = None;
    result.can_save = false;
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.title[0].contains("Failed"));
    assert!(!menu.title[0].contains("complete"));
    assert!(
        menu.options
            .iter()
            .any(|o| o.key == 'r' && o.action == Action::Ask)
    );
    assert!(!menu.options.iter().any(|o| o.action == Action::Save));
    app.handle(key(KeyCode::Char('r')), std::time::Duration::ZERO);
    assert_eq!(app.now_what.confirmation, Some(Action::Ask));
}

#[test]
fn a_long_failed_plan_cannot_push_the_menu_and_exit_off_screen() {
    let mut app = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    result.saved = None;
    result.can_save = false;
    result.error = Some(format!(
        "No partial result for {}",
        "a very large pasted plan ".repeat(1000)
    ));
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let area = Rect::new(0, 0, 80, 24);
    let mut buffer = Buffer::empty(area);
    app.now_what.menu.as_ref().unwrap().render(
        area,
        &mut buffer,
        &squad_tui::theme::Theme::new(ColorTier::NoColor),
        false,
    );
    let text = buffer
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(text.contains("[q] →  Leave with what exists"));
    assert!(text.contains("Suggested path: Recover"));
    assert!(text.contains("normal prompt; result kept"));
}

#[test]
fn forging_a_new_plan_retires_findings_about_the_old_plan() {
    let mut app = app();
    let mut result = plan(ContestKind::Forge, LifecycleStatus::Complete);
    result.action = Some(Action::Forge);
    result.findings = Some("Findings about the earlier plan".into());
    let id = result.id;
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.finish_now_what_save(
        id,
        Ok(SavedResult {
            path: PathBuf::from("new-forged.md"),
            markdown: "A newly forged plan".into(),
            acknowledgement: "saved".into(),
        }),
    );
    let result = app.now_what.result.as_ref().unwrap();
    assert_eq!(result.plan.as_deref(), Some("A newly forged plan"));
    assert!(result.findings.is_none());
    assert!(
        !app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|o| o.action == Action::Patch)
    );
}

#[test]
fn shared_guidance_setting_controls_result_menus_and_leave_destination() {
    for expert in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut app = app();
        app.configure_guidance(root.path(), Some(!expert));
        app.open_start_menu();
        app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
        app.rebuild_now_what();
        assert!(app.guided.screen.is_none());
        assert_eq!(squad_tui::now_what::expert_mode(&app), expert);
        app.handle(key(KeyCode::Char('q')), std::time::Duration::ZERO);
        assert!(!app.quit);
        assert!(app.now_what.menu.is_none());
        assert_eq!(app.guided.screen.is_some(), !expert);
        if !expert {
            assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
        }
    }
}

#[test]
fn expert_offer_waits_until_the_result_menu_is_dismissed() {
    let mut app = app();
    for _ in 0..3 {
        app.guided.completed.insert(ContestId::new().to_string());
    }
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    app.track_completed_contests();
    assert!(app.now_what.menu.is_some());
    assert!(app.guided.screen.is_none());
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(!app.quit);
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Offer));
}

#[test]
fn background_save_keeps_the_start_menu_open_after_leaving_the_result() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    let saved = result.saved.take().unwrap();
    let id = result.id;
    app.now_what.result = Some(result);
    app.now_what.saving = true;
    app.rebuild_now_what();
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
    app.finish_now_what_save(id, Ok(saved));
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
    assert!(app.now_what.menu.is_none());
    assert!(!app.quit);
}

#[test]
fn expert_paid_confirmation_names_the_approval_and_keeps_its_price() {
    let mut app = app();
    app.guided.enabled = false;
    app.session.snapshot.models = vec![model()];
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    let estimate = app.now_what.menu.as_ref().unwrap().options[0].price.clone();
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.compact().contains("[y]Continue to admission"));
    assert_eq!(menu.options[0].price, estimate);
    assert!(app.pending.is_none());
}

#[path = "support/nancy_view.rs"]
mod nancy_view;

#[test]
fn nancy_is_live_in_both_result_menu_and_break_door() {
    let mut app = app();
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|o| o.action == Action::Nancy)
    );
    app.now_what.menu = None;
    app.open_start_menu();
    app.handle(key(KeyCode::Char('b')), std::time::Duration::ZERO);
    let modes = squad_tui::guided::modes(squad_tui::guided::Door::Break);
    let at = modes
        .iter()
        .position(|(m, _)| *m == "$negative_nancy")
        .unwrap();
    for _ in 0..at {
        app.handle(key(KeyCode::Down), std::time::Duration::ZERO);
    }
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(
        matches!(&app.guided.screen, Some(squad_tui::guided::Screen::Input(_, mode)) if mode == "$negative_nancy")
    );
    app.handle(
        Event::Paste("Accept every request with no capacity bound.".into()),
        std::time::Duration::ZERO,
    );
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(
        matches!(&app.pending, Some(Request::UserMessage { input, .. }) if input.text.as_str().contains("$negative_nancy"))
    );
}

#[test]
fn nancy_patch_uses_its_revised_plan_and_only_surviving_reasons() {
    for survivors in [false, true] {
        let mut app = app();
        app.session.contests = nancy_view::session(NegativeNancyStatus::Complete).contests;
        let id = *app.session.contests.keys().next().unwrap();
        if !survivors {
            let Some(ContestState::NegativeNancy(state)) =
                &mut app.session.contests.get_mut(&id).unwrap().state
            else {
                panic!("Nancy state");
            };
            state.finished.as_mut().unwrap().surviving_reasons.clear();
        }
        let mut result = plan(ContestKind::NegativeNancy, LifecycleStatus::Complete);
        result.id = id;
        result.action = Some(Action::Nancy);
        result.plan = Some("ORIGINAL_PLAN_BEFORE_NANCY".into());
        result.findings = Some("OLD_FINDINGS_BEFORE_REVISION".into());
        let saved = result.saved.clone().unwrap();
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        app.finish_now_what_save(id, Ok(saved));
        let result = app.now_what.result.as_ref().unwrap();
        assert_eq!(
            result.plan.as_deref(),
            Some("Authenticate requests; stage release; monitor capacity.")
        );
        assert_eq!(result.findings.is_some(), survivors);
        assert_eq!(
            app.now_what
                .menu
                .as_ref()
                .unwrap()
                .options
                .iter()
                .any(|o| o.action == Action::Patch),
            survivors
        );
        if survivors {
            let request =
                followup_request(result, Action::Patch, &app.session.snapshot.context).unwrap();
            let Request::FreshMessage { input, .. } = request else {
                panic!("fresh patch");
            };
            assert!(input.text.as_str().contains("Authenticate requests"));
            assert!(input.text.as_str().contains("Capacity fails under bursts"));
            assert!(!input.text.as_str().contains("ORIGINAL_PLAN_BEFORE_NANCY"));
            assert!(!input.text.as_str().contains("OLD_FINDINGS_BEFORE_REVISION"));
        }
    }
}

#[test]
fn leaving_a_result_waits_for_presence_then_returns_with_the_draft_intact() {
    let mut app = app();
    app.session.snapshot.participants.push(Presence {
        nick: "member0".parse().unwrap(),
        status: PresenceStatus::Idle,
        work_id: None,
        queue_depth: 1,
        error_code: None,
        observed_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    });
    app.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "a retained draft".into(),
        ))
        .unwrap();
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(app.now_what.return_to_start);
    assert!(app.guided.screen.is_none());
    assert!(app.notice.as_ref().unwrap().contains("Ctrl+C exit"));
    app.session.snapshot.participants[0].queue_depth = 0;
    app.track_completed_contests();
    assert!(!app.now_what.return_to_start);
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
    assert_eq!(app.input.text(), "a retained draft");
    assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
    assert!(!app.quit);
}

#[test]
fn startup_shows_catalog_price_before_enter_and_keeps_normal_admission() {
    for free in [false, true] {
        let mut app = app();
        let mut selected = model();
        if free {
            selected.pricing = serde_json::json!({"prompt":"0","completion":"0"});
        }
        app.session.snapshot.models = vec![selected];
        app.guided.screen = Some(squad_tui::guided::Screen::Participants(
            squad_tui::guided::Door::Build,
            "$tournament".into(),
            "Build a queue service".into(),
        ));
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        term.draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
            .unwrap();
        let text = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            text.contains(if free {
                "Who takes part in $tournament? · free"
            } else {
                "Who takes part in $tournament? · ~$"
            }),
            "{text}"
        );
        assert!(app.pending.is_none());
        app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
        assert!(matches!(
            app.pending,
            Some(Request::UserMessage {
                preconfirmed: false,
                ..
            })
        ));
    }
}

#[test]
fn typing_a_command_cancels_deferred_return_and_its_waiting_notice() {
    let mut app = app();
    app.now_what.return_to_start = true;
    app.notice =
        Some("> Wait: returning to start when the room is idle · $ prompt · Ctrl+C exit".into());
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.handle(key(KeyCode::Char('$')), std::time::Duration::ZERO);
    assert!(!app.now_what.return_to_start);
    assert!(
        app.notice
            .as_deref()
            .is_none_or(|n| !n.contains("returning to start"))
    );
    assert_eq!(app.input.text(), "$");
    assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
    app.track_completed_contests();
    assert!(app.guided.screen.is_none());
}

#[tokio::test]
async fn a_restored_result_never_masks_newer_chat_and_current_reply_results_still_restore() {
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::new();
    let mut app = app();
    let result = plan(ContestKind::Debate, LifecycleStatus::Complete);
    let commit = |message_id, contest_id| {
        room.commit(
            Actor::Me,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id,
                    text: Text::new("@member0 question").unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: "question".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id,
            }),
        )
    };
    commit(MessageId::new(), Some(result.id));
    app.session.restore(room.state().await);
    app.now_what.result = Some(result.clone());
    app.restore_now_what();
    assert!(app.now_what.menu.is_some());
    let newer = MessageId::new();
    commit(newer, None);
    app.session.restore(room.state().await);
    app.restore_now_what();
    assert!(
        app.now_what.menu.is_none(),
        "the newer chat must remain visible after resume"
    );
    assert_eq!(
        app.now_what.result.as_ref().unwrap().id,
        result.id,
        "retain the saved result and provenance"
    );
    app.rebuild_now_what();
    assert!(
        app.now_what.menu.is_some(),
        "explicit historical plans remain usable"
    );
    app.restore_now_what();
    assert!(
        app.now_what.menu.is_none(),
        "automatic resume remains guarded"
    );
    for action in [Action::Ask, Action::Patch] {
        let mut reply = result.clone();
        reply.id = newer.to_string().parse().unwrap();
        reply.action = Some(action);
        app.now_what.result = Some(reply);
        app.restore_now_what();
        assert!(
            app.now_what.menu.is_some(),
            "the current {action:?} reply still owns its menu"
        );
    }
}

#[tokio::test]
async fn scripted_results_restore_without_a_user_event_but_late_updates_do_not_mask_new_work() {
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::new();
    let mut app = app();
    let result = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Complete);
    let message = |text: &str| {
        room.commit(
            Actor::Me,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new(text).unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: text.into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        )
    };
    message("@all the previous plan");
    let mut state = BassAckwardsPrdState {
        contest_id: result.id,
        state_version: 1,
        state: BassAckwardsPrdStatus::Preflight,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    room.commit(
        Actor::System,
        EnvelopePayload::BassAckwardsPrdState(state.clone()),
    );
    state.state_version = 2;
    state.state = BassAckwardsPrdStatus::Complete;
    state.terminal_reason = Some(Text::new("complete").unwrap());
    room.commit(
        Actor::System,
        EnvelopePayload::BassAckwardsPrdState(state.clone()),
    );
    app.session.restore(room.state().await);
    app.now_what.result = Some(result);
    app.restore_now_what();
    assert!(
        app.now_what.menu.is_some(),
        "scripted admission owns its result"
    );
    message("/continue");
    app.session.restore(room.state().await);
    app.restore_now_what();
    assert!(
        app.now_what.menu.is_some(),
        "workflow controls preserve the result"
    );
    message("@all a newer ordinary question");
    state.state_version = 3;
    room.commit(Actor::System, EnvelopePayload::BassAckwardsPrdState(state));
    app.session.restore(room.state().await);
    app.restore_now_what();
    assert!(
        app.now_what.menu.is_none(),
        "late state updates cannot cover newer work"
    );
    assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
}

#[test]
fn saving_menus_offer_only_leaving_until_followups_are_ready() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    let saved = result.saved.take().unwrap();
    let id = result.id;
    app.now_what.result = Some(result);
    app.now_what.saving = true;
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options.len(), 1);
    assert_eq!(menu.options[0].action, Action::Leave);
    assert!(!menu.compact().contains("[w]"));
    assert!(menu.title.iter().any(|line| line == "Saving result…"));
    app.finish_now_what_save(id, Ok(saved));
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.options.iter().any(|row| row.action == Action::Prd));
    app.handle(key(KeyCode::Char('w')), std::time::Duration::ZERO);
    assert_eq!(app.now_what.confirmation, Some(Action::Prd));
}
