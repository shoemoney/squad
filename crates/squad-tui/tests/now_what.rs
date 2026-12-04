#[path = "support/saved_followups.rs"]
mod saved_followups;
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
    ResultPlan {repeat:None,chain:None,id:ContestId::new(),kind,question:"Design an offline marketplace".into(),rematch_prompt:"Design an offline marketplace".into(),rematch_command:None,plan:Some("Use a bounded queue".into()),action:None,champion:Some("member0".into()),members:(0..4).map(|i|format!("member{i}")).collect(),saved:Some(SavedResult{path:PathBuf::from("shoe-marketplace-plan.md"),markdown:"Use a bounded queue. @member3 can document `$tournament`.\n```rust\nlet capacity = 10;\n```\n".into(),acknowledgement:"saved".into()}),root:None,findings:None,status,error:None,can_save:true}
}
fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}
// Recovery remains available, but exercising it is an explicit choice.
fn recovery_row(menu: &Menu<Action>, action: Action) -> &OptionRow<Action> {
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
    let (index, row) = menu
        .options
        .iter()
        .enumerate()
        .find(|(_, row)| row.action == action)
        .unwrap();
    assert!(
        !menu.unavailable.contains_key(&index),
        "{action:?} must remain available"
    );
    row
}
fn choose_recovery(app: &mut App, action: Action) {
    let letter = recovery_row(app.now_what.menu.as_ref().unwrap(), action).key;
    app.handle(key(KeyCode::Char(letter)), std::time::Duration::ZERO);
}
fn catalog(template: Model) -> Vec<Model> {
    (0..4)
        .map(|i| Actor::Member(format!("member{i}").parse().unwrap()))
        .chain(std::iter::once(Actor::Judge))
        .map(|nick| Model {
            nick,
            ..template.clone()
        })
        .collect()
}
fn complete_cost_quote(app: &mut App) -> FollowupQuoteAuthority {
    let Some(Request::FollowupQuote { request_id, .. }) = app.pending.take() else {
        panic!("expected an authoritative stage quote")
    };
    let authority = FollowupQuoteAuthority {
        quote_request_id: request_id,
        fingerprint: "ab".repeat(32),
        disclosure: None,
    };
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(authority.clone()),
        estimate: DebateEstimate {
            estimated_usd: 0.5,
            reserved_usd: 1.25,
            remaining_usd: 6.,
            model_calls: 9,
        },
    }));
    authority
}

fn assert_menu_selection_is_visible(menu: &Menu<Action>) {
    let shortcut = format!("[{}]", menu.options[menu.selected].key);
    for expert in [false, true] {
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        menu.render(
            area,
            &mut buffer,
            &squad_tui::theme::Theme::new(ColorTier::NoColor),
            expert,
        );
        let rows = buffer
            .content
            .chunks(80)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        assert!(
            rows.iter()
                .any(|row| row.trim_start().starts_with('>') && row.contains(&shortcut)),
            "selected {shortcut} is hidden: {}",
            rows.join("\n")
        );
    }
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
fn review_results_default_to_read_with_their_own_trail_and_failure_recovery() {
    for kind in [
        ContestKind::Forecast,
        ContestKind::Negotiate,
        ContestKind::Decide,
        ContestKind::Rank,
        ContestKind::Survey,
        ContestKind::Probe,
        ContestKind::Crosscheck,
        ContestKind::Census,
        ContestKind::Readback,
        ContestKind::Tune,
        ContestKind::Debugging,
        ContestKind::Trace,
    ] {
        for status in [LifecycleStatus::Complete, LifecycleStatus::Failed] {
            let mut app = app();
            let mut result = plan(kind, status);
            if status == LifecycleStatus::Failed {
                result.error = Some(format!(
                    "{}Retry failed jobs and retain all accepted results.",
                    "The provider could not finish this request. ".repeat(100)
                ));
            }
            saved_followups::attach(&mut app, &mut result);
            app.now_what.result = Some(result);
            app.rebuild_now_what();
            let menu = app.now_what.menu.as_ref().unwrap();
            let selected = &menu.options[menu.selected];
            if status == LifecycleStatus::Complete {
                assert_eq!(selected.action, Action::Read, "{kind:?}");
                assert!(
                    menu.trail
                        .as_deref()
                        .unwrap()
                        .contains(&squad_protocol::human::label(&kind))
                );
                assert!(!menu.trail.as_deref().unwrap().contains("Tournament"));
                assert!(!menu.title.join(" ").contains("no unresolved findings"));
                app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
                assert!(app.now_what.reading);
                assert!(
                    app.pending.is_none(),
                    "reading must not start provider work"
                );
            } else {
                assert_ne!(
                    selected.action,
                    Action::Read,
                    "failure must lead with recovery"
                );
                assert_eq!(selected.key, 'r');
                let full_error = app.now_what.result.as_ref().unwrap().error.clone().unwrap();
                for expert in [false, true] {
                    let area = Rect::new(0, 0, 80, 24);
                    let mut buffer = Buffer::empty(area);
                    menu.render(
                        area,
                        &mut buffer,
                        &squad_tui::theme::Theme::new(ColorTier::NoColor),
                        expert,
                    );
                    let frame = buffer
                        .content
                        .chunks(80)
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    assert!(frame.contains("[r]"), "recovery disappeared: {frame}");
                    assert!(
                        frame.contains("[e]") || frame.contains("Read full error: e."),
                        "error details disappeared: {frame}"
                    );
                    assert!(
                        frame.contains("[q]") || frame.contains("Esc"),
                        "exit disappeared: {frame}"
                    );
                }
                app.handle(key(KeyCode::Char('e')), std::time::Duration::ZERO);
                assert!(app.transient.as_deref().unwrap().contains(&full_error));
                assert!(app.pending.is_none());
                app.handle(key(KeyCode::F(1)), std::time::Duration::ZERO);
                assert_eq!(
                    app.help.as_ref().unwrap().display_context(),
                    squad_tui::help::HelpContext::StatusDetails
                );
                app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
                assert!(app.transient.as_deref().unwrap().contains(&full_error));
                app.handle(key(KeyCode::Down), std::time::Duration::ZERO);
                assert!(app.status_scroll > 0);
                app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
                assert!(app.transient.is_none());
                let menu = app.now_what.menu.as_ref().unwrap();
                assert_eq!(menu.options[menu.selected].key, 'e');
                assert_menu_selection_is_visible(menu);
            }
        }
    }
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
        {
            let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
            saved_followups::attach(&mut app, &mut fixture_result);
            app.now_what.result = Some(fixture_result);
        }
        app.rebuild_now_what();
        let selected = app.now_what.menu.as_ref().unwrap().options.len() - 1;
        app.now_what.menu.as_mut().unwrap().selected = selected;
        assert_eq!(
            app.help_context(),
            squad_tui::help::HelpContext::GuidedMenus
        );
        app.handle(key(code), std::time::Duration::ZERO);
        assert_eq!(app.now_what.menu.is_some(), code == KeyCode::F(1));
        assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
        if code == KeyCode::F(1) {
            assert_eq!(
                app.help.as_ref().unwrap().context,
                squad_tui::help::HelpContext::GuidedMenus
            );
            app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
            assert!(app.help.is_none());
            assert_eq!(app.now_what.menu.as_ref().unwrap().selected, selected);
            assert!(app.pending.is_none());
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
        saved_followups::attach(&mut app, &mut result);
        let request = followup_request(&result, action, &app.session.snapshot.context).unwrap();
        let Request::FollowupStart { source, .. } = &request else {
            panic!("stored reference request")
        };
        assert!(serde_json::to_vec(&request).unwrap().len() < 4096);
        assert!(
            !serde_json::to_string(&request)
                .unwrap()
                .contains("bounded queue")
        );
        let material = resolve_saved_followup(source, |id| {
            app.session
                .snapshot
                .events
                .iter()
                .find(|e| e.base.id == id)
                .map(|e| e.content.clone())
        })
        .unwrap()
        .material(source.mode, source.summary);
        assert!(material.contains(&result.question));
        assert!(material.contains(result.plan.as_ref().unwrap()));
        assert!(!material.contains("EARLIER_PRIVATE_TURN"));
    }
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
    app.session.snapshot.models = catalog(model());
    app.rebuild_now_what();
    assert!(
        app.now_what.menu.as_ref().unwrap().options[0]
            .price
            .as_deref()
            .unwrap()
            .starts_with("quote at start")
    );
    for option in &app.now_what.menu.as_ref().unwrap().options {
        if let Some(price) = &option.price {
            assert!(
                !price.contains('$'),
                "{} shows a numeric price before its material quote: {price}",
                option.label
            );
        }
    }
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    complete_cost_quote(&mut app);
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .iter()
            .any(|line| line.contains("Likely $0.50; at most $1.25"))
    );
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
                {
                    let mut fixture_result = plan(kind, status);
                    saved_followups::attach(&mut app, &mut fixture_result);
                    app.now_what.result = Some(fixture_result);
                }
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
    app.session.snapshot.models = catalog(free);
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        fixture_result.plan = Some("Queue".into());
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    let patch = menu
        .options
        .iter()
        .position(|o| o.action == Action::Patch)
        .unwrap();
    assert!(menu.unavailable[&patch].contains("findings"));
    assert!(
        menu.options
            .iter()
            .filter_map(|o| o.price.as_deref())
            .all(|p| p == "free")
    );
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: None,
        estimate: DebateEstimate {
            estimated_usd: 0.0,
            reserved_usd: 0.0,
            remaining_usd: 5.0,
            model_calls: 9,
        },
    }));
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options[0].label, "Run this step");
    assert_eq!(menu.options[0].price.as_deref(), Some("free"));
    assert!(!menu.compact().contains("free · free"));
    assert!(menu.title.iter().any(|line| line.contains("word count: 1")));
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
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options[menu.selected].action, Action::Save);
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
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
    assert!(text.contains("[q] →  Keep what exists and stop"));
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
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
    app.rebuild_now_what();
    app.session
        .snapshot
        .events
        .push(saved_followups::committed(EnvelopePayload::ContestReport(
            ContestReport {
                contest_id: id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"body":"A newly forged plan"}),
            },
        )));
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
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|o| o.action == Action::Patch)
            .is_some_and(|i| app
                .now_what
                .menu
                .as_ref()
                .unwrap()
                .unavailable
                .contains_key(&i))
    );
}

#[test]
fn shared_guidance_setting_controls_result_menus_and_leave_destination() {
    for expert in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut app = app();
        app.configure_guidance(root.path(), Some(!expert));
        app.open_start_menu();
        {
            let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
            saved_followups::attach(&mut app, &mut fixture_result);
            app.now_what.result = Some(fixture_result);
        }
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
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
    {
        let mut fixture_result = result;
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
    app.session.snapshot.models = catalog(model());
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
    app.rebuild_now_what();
    let estimate = app.now_what.menu.as_ref().unwrap().options[0].price.clone();
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.compact().contains("[y]Calculating price"));
    assert!(!menu.compact().contains("Run this step"));
    assert!(menu.unavailable.contains_key(&0));
    assert_eq!(menu.options[0].price, estimate);
    assert!(matches!(app.pending, Some(Request::FollowupQuote { .. })));
    app.handle(key(KeyCode::Char('y')), std::time::Duration::ZERO);
    assert!(matches!(app.pending, Some(Request::FollowupQuote { .. })));
    let quoted = complete_cost_quote(&mut app);
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.compact().contains("[y]Run this step"));
    assert!(!menu.unavailable.contains_key(&0));
    assert_eq!(menu.options[0].price.as_deref(), Some("at most $1.25"));
    assert!(app.pending.is_none());
    app.handle(key(KeyCode::Char('y')), std::time::Duration::ZERO);
    let Some(Request::FollowupApprove {
        quote_request_id,
        fingerprint,
        ..
    }) = &app.pending
    else {
        panic!("Run this step must approve the exact authoritative quote")
    };
    assert_eq!(*quote_request_id, quoted.quote_request_id);
    assert_eq!(*fingerprint, quoted.fingerprint);
}

#[path = "support/nancy_view.rs"]
mod nancy_view;

#[test]
fn nancy_is_live_in_both_result_menu_and_break_door() {
    let mut app = app();
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
fn nancy_patch_targets_revised_plan_and_remains_listed_without_findings() {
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
        {
            let mut fixture_result = result;
            saved_followups::attach(&mut app, &mut fixture_result);
            app.now_what.result = Some(fixture_result);
        }
        app.rebuild_now_what();
        let Some(ContestState::NegativeNancy(state)) = app.session.contests[&id].state.clone()
        else {
            panic!("Nancy state")
        };
        app.session.snapshot.events.push(saved_followups::committed(
            EnvelopePayload::NegativeNancyState(state),
        ));
        app.finish_now_what_save(id, Ok(saved));
        let result = app.now_what.result.as_ref().unwrap();
        assert_eq!(
            result.plan.as_deref(),
            Some("Authenticate requests; stage release; monitor capacity.")
        );
        assert_eq!(result.findings.is_some(), survivors);
        let menu = app.now_what.menu.as_ref().unwrap();
        assert!(menu.title.iter().any(|line| line.starts_with(if survivors {
            "1 failure reason remains. Review the findings"
        } else {
            "0 failure reasons remain. The revision addressed"
        })));
        assert_eq!(menu.options[menu.selected].action, Action::Prd);
        assert!(
            app.now_what
                .menu
                .as_ref()
                .unwrap()
                .options
                .iter()
                .any(|o| o.action == Action::Patch)
        );
        if survivors {
            let request =
                followup_request(result, Action::Patch, &app.session.snapshot.context).unwrap();
            let Request::FollowupStart { source, .. } = request else {
                panic!("stored patch")
            };
            assert_eq!(source.mode, FollowupMode::Patch);
            assert!(source.plan.is_some());
            assert!(
                !serde_json::to_string(&source)
                    .unwrap()
                    .contains("ORIGINAL_PLAN_BEFORE_NANCY")
            );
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
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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
fn startup_defers_paid_prices_until_material_admission() {
    for free in [false, true] {
        let mut app = app();
        let mut selected = model();
        if free {
            selected.pricing = serde_json::json!({"prompt":"0","completion":"0"});
        }
        app.session.snapshot.models = catalog(selected);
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
                "Who takes part in Tournament? · free"
            } else {
                "Who takes part in Tournament? · priced when you start"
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
    {
        let mut fixture_result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut fixture_result);
        app.now_what.result = Some(fixture_result);
    }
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

#[test]
fn oversized_plan_keeps_choices_and_recovery_changes_input_before_retry() {
    let mut app = app();
    let mut r = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    r.plan = Some(vec!["large"; 5000].join(" "));
    saved_followups::attach(&mut app, &mut r);
    let mut small = model();
    small.context_length = 1000;
    app.session.snapshot.models = vec![small];
    app.now_what.result = Some(r);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(
        menu.options.iter().map(|o| o.key).collect::<Vec<_>>(),
        ['b', 'n', 'p', 'g', 'f', 'r', 'a', 'w', 'v', 'q']
    );
    // Local byte checks cannot validate the actual PRD/Nancy prompts. The
    // planner quote owns context, roster minimum and budget checks together.
    app.handle(key(KeyCode::Char('b')), std::time::Duration::ZERO);
    assert!(matches!(
        app.pending.take(),
        Some(Request::FollowupQuote { .. })
    ));
    let mut failure = ErrorPayload {
        code: ErrorCode::CONTEXT_TOO_LARGE,
        text: Text::new("The saved material does not fit").unwrap(),
        retryable: false,
        related_event_id: None,
        work_id: None,
        debate_id: None,
        case_id: None,
        earliest_cursor: None,
        retry_action: None,
        contest_id: None,
        provider_status: None,
        provider_message: None,
        recovery: Some(RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "1".into(),
                    label: "Run without member0 — unavailable: member minimum".into(),
                    selected: false,
                    action: RecoveryAction::Submit,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "2".into(),
                    label: "Use an extractive summary (partial coverage)".into(),
                    selected: true,
                    action: RecoveryAction::Submit,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "q".into(),
                    label: "Back to the result".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                },
            ],
            details: serde_json::json!({"preStart":true,"savedFollowup":true,"disabled":{"0":"member minimum"}}),
        }),
    };
    let mut source = squad_tui::followup_sources::source(
        app.now_what.result.as_ref().unwrap(),
        Action::BlowUp,
        &app.session.snapshot.context,
    )
    .unwrap();
    source.summary = true;
    failure.recovery.as_mut().unwrap().options[1].draft =
        Some(serde_json::to_string(&source).unwrap());
    app.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error: failure,
    });
    app.handle(key(KeyCode::Char('1')), std::time::Duration::ZERO);
    assert!(app.pending.is_none(), "disabled keys must not submit");
    app.handle(key(KeyCode::Down), std::time::Duration::ZERO);
    // Select the planner's recommended option explicitly after probing a
    // disabled key. A fresh menu's Enter default is tested below.
    app.handle(key(KeyCode::Char('2')), std::time::Duration::ZERO);
    assert!(matches!(
        app.pending,
        Some(Request::FollowupStart {
            source: SavedFollowup { summary: true, .. },
            ..
        })
    ));
}

#[test]
fn one_to_one_actions_use_only_their_recipient_for_context_and_price() {
    let mut app = app();
    let mut r = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    r.findings = Some("Resolve the queue risk".into());
    saved_followups::attach(&mut app, &mut r);
    let mut champion = model();
    champion.context_length = 1_000_000;
    champion.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    let mut other = model();
    other.nick = Actor::Member("member1".parse().unwrap());
    other.context_length = 1;
    app.session.snapshot.models = vec![champion, other];
    app.now_what.result = Some(r);
    app.rebuild_now_what();
    for action in [Action::Ask, Action::Patch] {
        let (source, _) = app
            .followup_preview(app.now_what.result.as_ref().unwrap(), action)
            .unwrap();
        assert_eq!(
            source.participants,
            vec!["member0".parse::<MemberNick>().unwrap()]
        );
        let menu = app.now_what.menu.as_ref().unwrap();
        let index = menu
            .options
            .iter()
            .position(|o| o.action == action)
            .unwrap();
        assert!(!menu.unavailable.contains_key(&index));
        assert_eq!(menu.options[index].price.as_deref(), Some("free"));
    }
    app.now_what.result.as_mut().unwrap().champion = Some("removed".into());
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    let ask = menu
        .options
        .iter()
        .position(|o| o.action == Action::Ask)
        .unwrap();
    assert!(menu.unavailable[&ask].contains("not seated"));
    app.handle(key(KeyCode::Char('a')), std::time::Duration::ZERO);
    assert!(
        app.pending.is_none(),
        "never silently use another member for Ask the champion"
    );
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
fn saving_menus_keep_options_visible_but_wait_until_followups_are_ready() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    let mut saved = result.saved.take().unwrap();
    let directory = tempfile::tempdir().unwrap();
    saved.path = directory.path().join("saved-plan.md");
    let id = result.id;
    app.now_what.result = Some(result);
    app.now_what.saving = true;
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options.len(), 9);
    for (index, option) in menu.options.iter().enumerate() {
        assert_eq!(
            menu.unavailable.contains_key(&index),
            option.action != Action::Leave
        );
    }
    assert!(menu.compact().contains("[w]"));
    assert!(menu.title.iter().any(|line| line == "Saving result"));
    assert!(menu.title.iter().all(|line| !line.ends_with('…')));
    app.handle(key(KeyCode::Char('w')), std::time::Duration::ZERO);
    assert!(app.pending.is_none());
    assert!(app.now_what.confirmation.is_none());
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("Saving result"))
    );
    std::fs::write(&saved.path, &saved.markdown).unwrap();
    app.finish_now_what_save(id, Ok(saved));
    assert!(
        app.notice.is_none(),
        "a completed save must not leave a stale waiting notice"
    );
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.options.iter().any(|row| row.action == Action::Prd));
    app.handle(key(KeyCode::Char('w')), std::time::Duration::ZERO);
    assert_eq!(app.now_what.confirmation, Some(Action::Prd));
}

#[test]
fn icons_and_expert_choices_preserve_unavailable_style_and_reason() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_mut().unwrap();
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        Choice::Pending
    );
    assert!(menu.full_list);
    assert!(!menu.icons.is_empty());
    let patch = menu
        .options
        .iter()
        .position(|o| o.action == Action::Patch)
        .unwrap();
    assert!(menu.unavailable[&patch].contains("No surviving findings"));
    let theme = squad_tui::theme::Theme::new(ColorTier::TrueColor);
    let area = Rect::new(0, 0, 80, 24);
    for expert in [false, true] {
        menu.selected = 0;
        let mut buffer = Buffer::empty(area);
        menu.render(area, &mut buffer, &theme, expert);
        let row = buffer
            .content
            .chunks(80)
            .find(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .contains("[p]")
            })
            .expect("unavailable choice stays visible");
        let text = row.iter().map(|c| c.symbol()).collect::<String>();
        let x = text.find("[p]").unwrap();
        let quiet = theme.quiet_chrome();
        assert_eq!(row[x].fg, quiet.fg.unwrap_or(ratatui::style::Color::Reset));
        assert!(row[x].modifier.contains(quiet.add_modifier));
        menu.selected = patch;
        let mut buffer = Buffer::empty(area);
        menu.render(area, &mut buffer, &theme, expert);
        let text = buffer
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            text.contains("Unavailable: No surviving findings"),
            "{text}"
        );
        assert!(text.contains("[q]/Esc"), "{text}");
    }
}

#[test]
fn restored_result_keeps_startup_choices_from_covering_its_keys() {
    let mut app = app();
    let mut result = plan(ContestKind::Forge, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    // Match startup: restore the authoritative saved result, then offer startup
    // only if nothing already owns the decision surface.
    app.restore_now_what();
    app.open_start_menu();
    assert!(app.now_what.menu.is_some());
    assert!(
        app.guided.screen.is_none(),
        "startup must not cover a restored menu while its keys still dispatch"
    );
    app.handle(key(KeyCode::Char('w')), std::time::Duration::ZERO);
    assert_eq!(app.now_what.confirmation, Some(Action::Prd));
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    app.handle(key(KeyCode::Char('q')), std::time::Duration::ZERO);
    assert!(app.now_what.menu.is_none());
    assert_eq!(app.guided.screen, Some(squad_tui::guided::Screen::Start));
}

#[test]
fn every_result_kind_has_identical_visible_actions_in_both_forms_at_both_sizes() {
    let kinds = [
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
        ContestKind::Forge,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Rank,
        ContestKind::Debate,
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ];
    for kind in kinds {
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::CompleteWithOpenItems,
            LifecycleStatus::Failed,
            LifecycleStatus::Cancelled,
            LifecycleStatus::Stopped,
        ] {
            for (width, height) in [(80, 24), (140, 42)] {
                let mut app = app();
                let mut result = plan(kind, status);
                saved_followups::attach(&mut app, &mut result);
                app.now_what.result = Some(result);
                app.rebuild_now_what();
                app.handle(key(KeyCode::Tab), std::time::Duration::ZERO);
                assert!(app.now_what.menu.as_ref().unwrap().full_list);
                let expected: std::collections::BTreeSet<char> = app
                    .now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .options
                    .iter()
                    .map(|o| o.key)
                    .collect();
                let mut forms = vec![];
                for expert in [false, true] {
                    app.guided.enabled = !expert;
                    let mut term =
                        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height))
                            .unwrap();
                    term.draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
                        .unwrap();
                    let text = term
                        .backend()
                        .buffer()
                        .content
                        .chunks(width as usize)
                        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    let visible: std::collections::BTreeSet<char> = expected
                        .iter()
                        .copied()
                        .filter(|key| text.contains(&format!("[{key}]")))
                        .collect();
                    assert_eq!(
                        visible, expected,
                        "{kind:?} {status:?} {width} expert={expert}\n{text}"
                    );
                    assert_eq!(text.matches("Ctrl+C quit").count(), 1, "{text}");
                    assert!(
                        !text.contains("Working") && !text.contains("/export"),
                        "{text}"
                    );
                    forms.push(visible);
                }
                assert_eq!(forms[0], forms[1]);
            }
        }
    }
}

#[test]
fn suggested_path_follows_findings_then_patch_nancy_and_build_spec() {
    for (kind, action, remaining, suggested) in [
        (ContestKind::Tournament, None, false, Action::BlowUp),
        (ContestKind::BlowItUp, None, true, Action::Patch),
        (ContestKind::NegativeNancy, None, true, Action::Prd),
        (
            ContestKind::Tournament,
            Some(Action::Patch),
            false,
            Action::Nancy,
        ),
        (ContestKind::NegativeNancy, None, false, Action::Prd),
    ] {
        let mut app = app();
        let mut result = plan(kind, LifecycleStatus::Complete);
        result.action = action;
        if remaining {
            result.findings = Some("A missing bound".into());
        }
        saved_followups::attach(&mut app, &mut result);
        if remaining {
            result
                .chain
                .as_mut()
                .unwrap()
                .findings
                .push(squad_tui::plan_chain::ChainFinding {
                    id: "F1".into(),
                    source: PathBuf::from("saved-findings.md"),
                    detail: "A missing bound".into(),
                    fixed: false,
                    handling: String::new(),
                });
        }
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options[menu.selected].action, suggested);
        assert!(!menu.unavailable.contains_key(&menu.selected));
        if kind == ContestKind::Tournament && action.is_none() {
            assert!(menu.trail.as_ref().unwrap().contains("Negative Nancy"));
        } else {
            let label = if action == Some(Action::Patch) {
                "Patch"
            } else {
                squad_tui::help::topic(squad_tui::help::kind_context(kind)).title
            };
            assert_eq!(menu.trail.as_deref(), Some(format!("[{label}]").as_str()));
        }

        if kind == ContestKind::BlowItUp {
            assert!(!menu.options.iter().any(|o| o.action == Action::BlowUp));
            assert!(menu.options.iter().any(|o| o.label == "Blow it up again"));
        }
    }
}

#[test]
fn read_result_is_local_scrollable_and_returns_without_losing_choices() {
    let mut app = app();
    let mut result = plan(ContestKind::NegativeNancy, LifecycleStatus::Complete);
    result.saved.as_mut().unwrap().markdown = (0..100).map(|n| format!("Line {n}\n\n")).collect();
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
    let selected = app.now_what.menu.as_ref().unwrap().selected;
    assert_eq!(
        app.now_what.menu.as_ref().unwrap().options[selected].action,
        Action::Read
    );
    assert!(app.now_what.reading);
    assert!(app.now_what.pending_request.is_none());
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    term.draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
        .unwrap();
    app.handle(key(KeyCode::Down), std::time::Duration::ZERO);
    assert_eq!(app.now_what.read_scroll, 1);
    app.handle(key(KeyCode::End), std::time::Duration::ZERO);
    let end = app.now_what.read_scroll;
    assert_eq!(end, 100 - app.now_what.reader_height);
    app.handle(key(KeyCode::PageDown), std::time::Duration::ZERO);
    assert_eq!(app.now_what.read_scroll, end);
    app.handle(key(KeyCode::Home), std::time::Duration::ZERO);
    assert_eq!(app.now_what.read_scroll, 0);
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('G'), KeyModifiers::SHIFT)),
        std::time::Duration::ZERO,
    );
    assert_eq!(app.now_what.read_scroll, end);
    app.handle(key(KeyCode::Char('g')), std::time::Duration::ZERO);
    assert_eq!(app.now_what.read_scroll, 0);
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(!app.now_what.reading);
    assert_eq!(app.now_what.menu.as_ref().unwrap().selected, selected);
    app.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
    assert!(app.now_what.reading);
    let palette = squad_tui::palette::Palette::from_app(&app);
    let entry = palette
        .entries
        .iter()
        .find(|entry| entry.title == "Write or revise the PRD in a result menu")
        .unwrap();
    app.run_palette_entry(entry, std::time::Duration::ZERO)
        .unwrap();
    assert!(
        app.pending.is_none(),
        "the reader cannot approve provider work"
    );
    assert!(
        !app.now_what.reading,
        "the palette's next decision must replace the reader"
    );
}

#[test]
fn failed_reply_and_revision_keep_by_default_and_name_explicit_retry_in_both_forms() {
    for action in [Action::Ask, Action::Patch] {
        let mut app = app();
        let mut result = plan(ContestKind::Tournament, LifecycleStatus::Failed);
        result.action = Some(action);
        result.findings = Some("A remaining finding".into());
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options[menu.selected].action, Action::Leave);
        let retry = menu.options.iter().find(|row| row.key == 'r').unwrap();
        let expected = if action == Action::Patch {
            "Try again with Member1"
        } else {
            "Try again with Member0"
        };
        assert_eq!(retry.label, expected);
        assert!(menu.compact().contains("Keep what exists"));
        if action == Action::Patch {
            let source = squad_tui::followup_sources::source(
                app.now_what.result.as_ref().unwrap(),
                action,
                &app.session.snapshot.context,
            )
            .unwrap();
            assert_eq!(source.leader.as_ref().unwrap().as_str(), "member1");
        }
    }
}

#[test]
fn selected_details_do_not_move_action_rows_and_icons_are_single_code_points() {
    let mut app = app();
    app.now_what.result = Some(plan(ContestKind::Tournament, LifecycleStatus::Complete));
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_mut().unwrap();
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        Choice::Pending
    );
    assert!(menu.full_list);
    menu.unavailable.clear();
    for (_, icon) in &menu.icons {
        assert_eq!(icon.chars().count(), 1);
    }
    let mut positions = vec![];
    for selected in [0, 1] {
        menu.selected = selected;
        menu.options[selected].description = "This selected description wraps through the spare detail area and ends with DETAIL_END.".into();
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        menu.render(
            area,
            &mut buffer,
            &squad_tui::theme::Theme::new(ColorTier::NoColor),
            false,
        );
        let rows: Vec<String> = buffer
            .content
            .chunks(80)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        assert!(rows.join("\n").contains("DETAIL_END"));
        positions.push(
            menu.options
                .iter()
                .map(|o| {
                    let needle = format!("[{}]", o.key);
                    let y = rows.iter().position(|row| row.contains(&needle)).unwrap();
                    (y, rows[y].find(&needle).unwrap())
                })
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(positions[0], positions[1]);
}

#[test]
fn deterministic_failures_select_repair_and_disable_unchanged_retry() {
    for (code, status, repair, cause) in [
        (ErrorCode::MODEL_UNAVAILABLE, None, Action::Models, "judge"),
        (
            ErrorCode::PROVIDER_ERROR,
            Some(401),
            Action::CheckKey,
            "key",
        ),
        (
            ErrorCode::CONTEXT_TOO_LARGE,
            None,
            Action::Models,
            "context",
        ),
    ] {
        let mut app = app();
        let result = plan(ContestKind::Debate, LifecycleStatus::Failed);
        app.session.error_payload = Some(
            serde_json::from_value(serde_json::json!({
                "code":code,"text":"fixture failure","retryable":false,
                "contestId":result.id,"providerStatus":status
            }))
            .unwrap(),
        );
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options[menu.selected].action, repair);
        assert!(menu.title[0].contains(cause));
        let retry = menu.options.iter().position(|o| o.key == 'r').unwrap();
        assert!(menu.unavailable[&retry].contains(cause));
        for expert in [false, true] {
            let area = Rect::new(0, 0, 140, 42);
            let mut buffer = Buffer::empty(area);
            menu.render(
                area,
                &mut buffer,
                &squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
                expert,
            );
            let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
            assert!(
                text.to_lowercase().contains(cause),
                "expert={expert}: {text}"
            );
            // Non-selected rows carry no descriptions; hover Retry to read its reason.
            let mut hovered = menu.clone();
            hovered.selected = retry;
            let mut detail = Buffer::empty(area);
            hovered.render(
                area,
                &mut detail,
                &squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark),
                expert,
            );
            let detail: String = detail.content.iter().map(|cell| cell.symbol()).collect();
            assert!(
                detail.to_lowercase().contains("unavailable:")
                    && detail.to_lowercase().contains(cause),
                "expert={expert}: {detail}"
            );
            assert!(text.contains("Ctrl+C quit"), "expert={expert}: {text}");
        }
        assert!(menu.options.iter().all(|o| o.action != Action::Save));
        assert_eq!(menu.options[menu.exit].action, Action::Leave);
        app.handle(key(KeyCode::Char('r')), std::time::Duration::ZERO);
        assert!(app.now_what.confirmation.is_none());
        assert!(app.now_what.pending_request.is_none());
        if repair == Action::CheckKey {
            app.handle(key(KeyCode::Char('c')), std::time::Duration::ZERO);
            assert!(app.transient.as_ref().unwrap().contains("squad doctor"));
            assert!(app.transient.as_ref().unwrap().contains("Ctrl+C"));
        }
    }
}

#[test]
fn failed_contest_with_saved_material_does_not_offer_save_recovery() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Failed);
    result.error = Some("The provider failed".into());
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .all(|o| o.action != Action::Save)
    );
}

#[test]
fn tenth_and_later_menu_rows_use_aligned_letter_keys_only() {
    let mut menu = Menu::new(
        vec!["Choose".into()],
        (0..12)
            .map(|i| OptionRow {
                key: char::from(b'a' + i),
                label: format!("Option {}", i + 1),
                compact_label: None,
                description: String::new(),
                price: None,
                action: i,
            })
            .collect(),
        11,
    );
    let theme = squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark);
    for grouped in [false, true] {
        for icons in [false, true] {
            menu.groups = if grouped {
                vec![(0, "Options".into())]
            } else {
                vec![]
            };
            menu.icons = if icons {
                vec![('a', "!".into())]
            } else {
                vec![]
            };
            let area = Rect::new(0, 0, 100, 30);
            let mut buffer = Buffer::empty(area);
            menu.render(area, &mut buffer, &theme, false);
            let rows: Vec<String> = (0..30)
                .map(|y| (0..100).map(|x| buffer[(x, y)].symbol()).collect())
                .collect();
            let ninth = rows.iter().find(|row| row.contains("[i]")).unwrap();
            let tenth = rows.iter().find(|row| row.contains("[j]")).unwrap();
            assert!(ninth.contains("9. [i]"));
            assert!(tenth.contains("   [j]"));
            assert!(!tenth.contains("-."));
            assert_eq!(ninth.find("[i]"), tenth.find("[j]"));
        }
    }
}

#[path = "support/visible_hints.rs"]
mod visible_hints;
#[test]
fn visible_result_menu_hints_execute_in_every_terminal_state_and_mode() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::Debate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Forge,
        ContestKind::BassAckwardsPrd,
    ] {
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::Failed,
            LifecycleStatus::Stopped,
            LifecycleStatus::Cancelled,
            LifecycleStatus::Unjudged,
            LifecycleStatus::CompleteWithOpenItems,
        ] {
            let make = || {
                let mut a = app();
                let mut r = plan(kind, status);
                r.findings = Some("Queue drops work".into());
                saved_followups::attach(&mut a, &mut r);
                a.now_what.result = Some(r);
                a.rebuild_now_what();
                a.handle(key(KeyCode::Tab), std::time::Duration::ZERO);
                assert!(a.now_what.menu.as_ref().unwrap().full_list);
                a
            };
            let a = make();
            let menu = a.now_what.menu.as_ref().unwrap();
            let mut hints = menu
                .options
                .iter()
                .enumerate()
                .filter(|(i, _)| !menu.unavailable.contains_key(i))
                .map(|(_, o)| {
                    (
                        format!("[{}]", o.key),
                        KeyCode::Char(o.key),
                        KeyModifiers::NONE,
                    )
                })
                .collect::<Vec<_>>();
            hints.extend([
                ("↓".into(), KeyCode::Down, KeyModifiers::NONE),
                ("Enter".into(), KeyCode::Enter, KeyModifiers::NONE),
                ("Esc".into(), KeyCode::Esc, KeyModifiers::NONE),
            ]);
            visible_hints::assert_visible_keys_work(make, &hints);
        }
    }
}

#[test]
fn failed_cost_quote_keeps_the_cause_and_model_repair_choices() {
    let mut app = app();
    app.session.snapshot.models = catalog(model());
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(matches!(
        app.pending.take(),
        Some(Request::FollowupQuote { .. })
    ));
    app.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error: serde_json::from_value(serde_json::json!({
            "code":ErrorCode::MODEL_UNAVAILABLE,
            "text":"No eligible judge is available for this step.","retryable":false
        }))
        .unwrap(),
    });
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(
        menu.title
            .iter()
            .any(|line| line.contains("No eligible judge"))
    );
    assert_eq!(menu.options[menu.selected].action, Action::Models);
    assert!(menu.options.iter().any(|o| o.action == Action::Models));
    assert_eq!(menu.options[menu.exit].action, Action::Back);
    assert!(
        !menu
            .options
            .iter()
            .any(|row| row.label.contains("Calculating") || row.label.contains("Run this step"))
    );
    assert!(!app.now_what.quote_pending);
    assert!(!app.quit);
}

#[test]
fn a_cancelled_cost_quotes_late_reply_cannot_edit_the_result_menu() {
    let mut app = app();
    app.session.snapshot.models = catalog(model());
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(matches!(
        app.pending.take(),
        Some(Request::FollowupQuote { .. })
    ));
    app.handle(key(KeyCode::Char('q')), std::time::Duration::ZERO);
    let before = app.now_what.menu.as_ref().unwrap().compact();
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: None,
        estimate: DebateEstimate {
            estimated_usd: 0.5,
            reserved_usd: 1.25,
            remaining_usd: 6.0,
            model_calls: 9,
        },
    }));
    assert_eq!(app.now_what.menu.as_ref().unwrap().compact(), before);
    assert!(app.pending.is_none());
    assert!(!app.now_what.quote_pending);
}

#[test]
fn prd_failures_explain_the_cause_without_reason_codes() {
    let state = ContestState::BassAckwardsPrd(BassAckwardsPrdState {
        contest_id: ContestId::new(),
        state_version: 1,
        state: BassAckwardsPrdStatus::Failed,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: Some(Text::new("no_shared_done").unwrap()),
    });
    let text = squad_tui::widgets::contest_status::terminal_lines(&state)
        .unwrap()
        .join("\n");
    assert!(
        text.contains("did not agree on completion criteria"),
        "{text}"
    );
    assert!(
        !text.contains("no_shared_done") && !text.contains("no shared done"),
        "{text}"
    );
}

#[test]
fn retry_keeps_exact_admitted_material_and_rebinds_to_the_current_roster_after_resume() {
    let mut app = app();
    let mut result = plan(ContestKind::NegativeNancy, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    let admitted =
        squad_tui::followup_sources::source(&result, Action::Nancy, &app.session.snapshot.context)
            .unwrap();
    let before = resolve_saved_followup(&admitted, |id| {
        app.session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == id)
            .map(|e| e.content.clone())
    })
    .unwrap()
    .material(admitted.mode, admitted.summary);
    result.repeat = Some(admitted.clone());
    // This is the persisted result shape, not an in-memory pending request.
    let result: ResultPlan = serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
    app.session.snapshot.context.roster = vec![
        "newalpha".parse().unwrap(),
        "newbeta".parse().unwrap(),
        "newgamma".parse().unwrap(),
    ];
    let retry = squad_tui::followup_sources::source(
        &result,
        Action::Rematch,
        &app.session.snapshot.context,
    )
    .unwrap();
    assert_eq!(retry.participants, app.session.snapshot.context.roster);
    assert_eq!(retry.leader, Some("newalpha".parse().unwrap()));
    let after = resolve_saved_followup(&retry, |id| {
        app.session
            .snapshot
            .events
            .iter()
            .find(|e| e.base.id == id)
            .map(|e| e.content.clone())
    })
    .unwrap()
    .material(retry.mode, retry.summary);
    assert_eq!(before, after);
    assert!(after.contains("Current best version:") && after.contains("Use a bounded queue"));
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Rematch).action, Action::Rematch);
    assert!(
        recovery_row(menu, Action::Rematch)
            .label
            .contains("Newalpha")
    );
    assert!(
        recovery_row(menu, Action::Rematch)
            .description
            .contains("previous member is gone; using the current room")
    );
    choose_recovery(&mut app, Action::Rematch);
    // Rematch retains the same Nancy mode, so it gets a real admission quote.
    assert!(app.now_what.confirmation.is_some() || app.pending.is_some());
    assert!(
        app.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .iter()
            .any(|line| line.contains("a previous member is gone; using the current room"))
    );
}

#[test]
fn a_disabled_menu_option_never_dispatches_on_enter_or_its_shortcut() {
    let mut menu = Menu::new(
        vec!["recover".into()],
        vec![
            OptionRow {
                key: 'x',
                label: "Run without a required member".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: 1,
            },
            OptionRow {
                key: 'u',
                label: "Use summary".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: 2,
            },
        ],
        1,
    );
    menu.unavailable.insert(0, "needs three members".into());
    menu.selected = 1;
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Choice::Selected(2)
    );
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        Choice::Pending
    );
    assert_eq!(
        menu.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Choice::Pending
    );
}

#[test]
fn backing_out_of_an_authoritative_refusal_returns_to_an_executable_default() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(matches!(
        app.pending.take(),
        Some(Request::FollowupQuote { .. })
    ));
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({
        "code":"INVALID_REFERENCE","text":"The admitted plan is unavailable","retryable":false,
        "recovery":{"options":[{"key":"q","label":"Back to the saved result","selected":true,"action":"cancel"}],"details":{"preStart":true,"savedFollowup":true}}
    })).unwrap();
    app.acknowledge(RequestResult::Rejected {
        request_id: EventId::new(),
        error,
    });
    assert!(app.now_what.menu.is_none());
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    let menu = app
        .now_what
        .menu
        .as_ref()
        .expect("Back restores the result menu");
    assert!(!menu.unavailable.contains_key(&menu.selected));
    assert_ne!(
        menu.options[menu.selected].action,
        Action::BlowUp,
        "do not default straight back into the same refusal"
    );
    assert!(app.session.error_payload.is_none());
}

#[test]
fn keyboard_contract_result_journeys_keep_menu_reader_and_selection() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::BassAckwardsPrd,
        ContestKind::Forge,
        ContestKind::Tune,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Rank,
        ContestKind::Debate,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        for status in [
            LifecycleStatus::Complete,
            LifecycleStatus::Failed,
            LifecycleStatus::Stopped,
            LifecycleStatus::Cancelled,
            LifecycleStatus::CompleteWithOpenItems,
            LifecycleStatus::Unjudged,
        ] {
            for reading in [false, true] {
                for code in [
                    KeyCode::Esc,
                    KeyCode::Char('q'),
                    KeyCode::Char('c'),
                    KeyCode::Char('?'),
                    KeyCode::F(1),
                ] {
                    let mut app = app();
                    let mut result = plan(kind, status);
                    saved_followups::attach(&mut app, &mut result);
                    app.now_what.result = Some(result);
                    app.rebuild_now_what();
                    app.now_what.reading = reading;
                    app.now_what.read_scroll = 3;
                    app.now_what.menu.as_mut().unwrap().selected = 1;
                    assert!(!app.composer_active());
                    let modifiers = if code == KeyCode::Char('c') {
                        KeyModifiers::CONTROL
                    } else {
                        KeyModifiers::NONE
                    };
                    app.handle(
                        Event::Key(KeyEvent::new(code, modifiers)),
                        std::time::Duration::ZERO,
                    );
                    match code {
                        KeyCode::Char('c') => assert!(app.quit && !app.quit_confirmation),
                        KeyCode::F(1) | KeyCode::Char('?') => {
                            assert!(app.help.is_some(), "{kind:?} {status:?} {reading}");
                            app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
                            assert!(app.help.is_none());
                            assert_eq!(app.now_what.reading, reading);
                            assert_eq!(app.now_what.read_scroll, 3);
                            assert_eq!(app.now_what.menu.as_ref().unwrap().selected, 1);
                            assert!(!app.composer_active());
                        }
                        KeyCode::Esc if reading => {
                            assert!(!app.now_what.reading && app.now_what.menu.is_some());
                            assert!(!app.quit);
                        }
                        KeyCode::Esc | KeyCode::Char('q') => assert!(!app.quit),
                        _ => unreachable!(),
                    }
                    assert!(app.now_what.result.as_ref().unwrap().saved.is_some());
                }
            }
        }
    }
}

#[test]
fn keyboard_contract_cost_dialog_returns_to_the_chosen_nondefault_action() {
    for code in [
        KeyCode::Esc,
        KeyCode::Char('q'),
        KeyCode::Char('c'),
        KeyCode::Char('?'),
        KeyCode::F(1),
    ] {
        let mut app = app();
        let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result);
        app.session.snapshot.models = catalog(model());
        app.rebuild_now_what();
        let origin = app
            .now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .position(|row| row.action == Action::Prd)
            .unwrap();
        assert_ne!(
            origin, 0,
            "the fixture must detect an incorrect default reset"
        );
        app.handle(key(KeyCode::Char('w')), std::time::Duration::ZERO);
        complete_cost_quote(&mut app);
        assert_eq!(app.now_what.confirmation, Some(Action::Prd));
        if code == KeyCode::Esc {
            capture_keyboard_dialog(&mut app, "cost-dialog-prd");
        }
        let modifiers = if code == KeyCode::Char('c') {
            KeyModifiers::CONTROL
        } else {
            KeyModifiers::NONE
        };
        app.handle(
            Event::Key(KeyEvent::new(code, modifiers)),
            std::time::Duration::ZERO,
        );
        if code == KeyCode::Char('c') {
            assert!(
                app.quit,
                "the quoted result is durable, with no local draft"
            );
            continue;
        }
        if matches!(code, KeyCode::Char('?') | KeyCode::F(1)) {
            assert!(app.help.is_some());
            app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
            assert_eq!(app.now_what.confirmation, Some(Action::Prd));
            assert_eq!(app.now_what.menu.as_ref().unwrap().selected, 0);
            app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
        }
        assert!(!app.quit && app.now_what.confirmation.is_none());
        assert_eq!(app.now_what.menu.as_ref().unwrap().selected, origin);
        assert_eq!(
            app.now_what.menu.as_ref().unwrap().options[origin].action,
            Action::Prd
        );
        assert_menu_selection_is_visible(app.now_what.menu.as_ref().unwrap());
        if code == KeyCode::Esc {
            capture_keyboard_dialog(&mut app, "cost-dialog-back-prd-selected");
        }
    }
}

fn capture_keyboard_dialog(app: &mut App, name: &str) {
    let Ok(destination) = std::env::var("SQUAD_KEYBOARD_CAPTURE_DIR") else {
        return;
    };
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    term.draw(|f| squad_tui::ui::render(app, f, std::time::Duration::ZERO))
        .unwrap();
    let buffer = term.backend().buffer();
    let cells: Vec<_> = buffer.content.iter().map(|c| serde_json::json!({
        "symbol":c.symbol(), "fg":format!("{:?}",c.fg), "bg":format!("{:?}",c.bg), "modifiers":format!("{:?}",c.modifier)
    })).collect();
    let text = buffer
        .content
        .chunks(80)
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let root = std::path::Path::new(&destination);
    std::fs::create_dir_all(root).unwrap();
    std::fs::write(
        root.join(format!("{name}.cells.json")),
        serde_json::to_vec(&cells).unwrap(),
    )
    .unwrap();
    std::fs::write(root.join(format!("{name}.txt")), text).unwrap();
}

#[test]
fn interrupting_an_idle_cost_quote_never_stops_provider_work_or_defers_a_stop() {
    for with_draft in [false, true] {
        let mut app = app();
        app.session.snapshot.models = catalog(model());
        let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
        assert!(matches!(
            app.pending.take(),
            Some(Request::FollowupQuote { .. })
        ));
        assert!(app.now_what.quote_pending);
        // Exercise the in-flight acknowledgement state as well as a retained menu.
        app.awaiting_ack = true;
        if with_draft {
            app.input
                .apply(squad_tui::widgets::input::EditorAction::Insert(
                    "Keep draft".into(),
                ))
                .unwrap();
        }
        app.interrupt();
        assert!(app.pending.is_none(), "a quote cannot produce Stop");
        assert_eq!(app.quit, !with_draft);
        assert_eq!(app.quit_confirmation, with_draft);
        app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
            approval: None,
            estimate: DebateEstimate {
                estimated_usd: 0.0,
                reserved_usd: 0.0,
                remaining_usd: 0.0,
                model_calls: 0,
            },
        }));
        assert!(
            app.pending.is_none(),
            "late quote acknowledgement cannot produce Stop"
        );
    }
}

#[test]
fn layout_review_captures() {
    if std::env::var_os("SQUAD_KEYBOARD_CAPTURE_DIR").is_none() {
        return;
    }
    let mut a = app();
    a.session.snapshot.models = catalog(model());
    a.guided.screen = None;
    capture_keyboard_dialog(&mut a, "room");
    a.guided.screen = Some(squad_tui::guided::Screen::Start);
    capture_keyboard_dialog(&mut a, "start");
    a.guided.screen = Some(squad_tui::guided::Screen::Modes(
        squad_tui::guided::Door::Build,
    ));
    capture_keyboard_dialog(&mut a, "build");
    a.guided.screen = Some(squad_tui::guided::Screen::Modes(
        squad_tui::guided::Door::Break,
    ));
    capture_keyboard_dialog(&mut a, "break");
    let mut r = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Complete);
    saved_followups::attach(&mut a, &mut r);
    a.now_what.result = Some(r);
    a.rebuild_now_what();
    capture_keyboard_dialog(&mut a, "result");
    a.now_what.reading = true;
    capture_keyboard_dialog(&mut a, "reader");
    a.now_what.reading = false;
    a.handle(key(KeyCode::Char('b')), std::time::Duration::ZERO);
    complete_cost_quote(&mut a);
    capture_keyboard_dialog(&mut a, "paid");
}

#[test]
fn folded_result_help_lists_direct_keys_and_context_notice_wraps() {
    let mut a = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Failed);
    result.error = Some(format!(
        "The model context limit cannot fit this material. {} Choose fewer models or a shorter summary. NOTICE_END",
        "Keep the saved result. ".repeat(5)
    ));
    saved_followups::attach(&mut a, &mut result);
    a.now_what.result = Some(result);
    a.rebuild_now_what();
    let menu = a.now_what.menu.as_ref().unwrap();
    let keys: Vec<_> = menu
        .options
        .iter()
        .map(|o| format!("[{}]", o.key))
        .collect();
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    menu.render(
        buffer.area,
        &mut buffer,
        &squad_tui::theme::Theme::new(ColorTier::NoColor),
        false,
    );
    let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
    assert!(text.contains("NOTICE_END"), "{text}");
    assert!(text.contains("More actions"));
    a.handle(key(KeyCode::F(1)), std::time::Duration::ZERO);
    let help = a.help.as_ref().unwrap().notice.as_ref().unwrap();
    for offered in keys {
        assert!(help.contains(&offered), "{offered}: {help}");
    }
}

#[test]
fn historical_refused_prd_preflight_cannot_trap_saved_reader_idle_exit_or_reopen() {
    use squad_tui::fx::{FeedOrigin, FxQueue};
    for origin in [FeedOrigin::Live, FeedOrigin::Replay] {
        let mut app = app();
        let mut sequence = 0;
        let mut feed = |app: &mut App, payload: EnvelopePayload| {
            sequence += 1;
            let mut event = saved_followups::committed(payload);
            event.commit.seq = Cursor::new(sequence).unwrap();
            app.session.reduce(
                FeedItem::Committed(event),
                origin,
                std::time::Duration::ZERO,
                &mut FxQueue::new(),
            );
        };
        let refused = ContestId::new();
        let successful = ContestId::new();
        let unrelated = ContestId::new();
        let state = |contest_id, state, version| {
            EnvelopePayload::BassAckwardsPrdState(BassAckwardsPrdState {
                contest_id,
                state_version: version,
                state,
                step_id: None,
                round: 0,
                artifact_event_ids: vec![],
                terminal_reason: state.is_terminal().then(|| {
                    Text::new(if state == BassAckwardsPrdStatus::Complete {
                        "saved"
                    } else {
                        "daily_max_reached"
                    })
                    .unwrap()
                }),
            })
        };
        let preflight = |contest_id, members| ContestPreflight {
            contest_id,
            kind: ContestKind::BassAckwardsPrd,
            plan_id: PlanId::new(),
            expires_at: (std::time::SystemTime::now() + std::time::Duration::from_secs(300)).into(),
            estimate: DebateEstimate {
                estimated_usd: 1.,
                reserved_usd: 2.,
                remaining_usd: 1.,
                model_calls: 1,
            },
            participants: (0..members)
                .map(|i| format!("member{i}").parse().unwrap())
                .collect(),
            confirmation_required: true,
            warning: None,
            settings: serde_json::json!({}),
        };
        feed(
            &mut app,
            state(refused, BassAckwardsPrdStatus::Preflight, 1),
        );
        feed(
            &mut app,
            EnvelopePayload::ContestPreflight(preflight(refused, 5)),
        );
        let other = preflight(unrelated, 3);
        feed(&mut app, EnvelopePayload::ContestPreflight(other.clone()));
        // Deliberately replay the historical missing-result sequence.
        feed(&mut app, state(refused, BassAckwardsPrdStatus::Failed, 2));
        assert_eq!(app.session.snapshot.preflights.len(), 1);
        assert!(
            matches!(&app.session.snapshot.preflights[0],PendingPreflight::Contest(p) if p.contest_id==unrelated)
        );
        feed(
            &mut app,
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: unrelated,
                plan_id: other.plan_id,
                status: PreflightStatus::Cancelled,
                confirmation: None,
                error: None,
            }),
        );
        feed(
            &mut app,
            state(successful, BassAckwardsPrdStatus::Preflight, 1),
        );
        let smaller = preflight(successful, 3);
        feed(&mut app, EnvelopePayload::ContestPreflight(smaller.clone()));
        feed(
            &mut app,
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: successful,
                plan_id: smaller.plan_id,
                status: PreflightStatus::Confirmed,
                confirmation: Some(Confirmation::Automatic),
                error: None,
            }),
        );
        feed(
            &mut app,
            state(successful, BassAckwardsPrdStatus::DefiningDone, 2),
        );
        feed(
            &mut app,
            state(successful, BassAckwardsPrdStatus::Complete, 3),
        );
        assert!(app.session.snapshot.preflights.is_empty());
        assert!(app.session.snapshot.context.active_contest.is_none());
        let snapshot = app.session.snapshot.clone();
        for reopened in [false, true] {
            let mut shell =
                App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
            if reopened {
                shell.session.restore(snapshot.clone());
            } else {
                shell.session = std::mem::take(&mut app.session);
            }
            assert!(shell.session.snapshot.preflights.is_empty());
            let mut result = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Complete);
            result.id = successful;
            result.saved.as_mut().unwrap().markdown =
                "# Offline queue PRD\n\nThe queue is bounded.\n".into();
            shell.now_what.result = Some(result);
            shell.rebuild_now_what();
            shell.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
            assert!(shell.now_what.reading, "saved PRD remains reachable");
            shell.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
            assert!(!shell.now_what.reading);
            assert!(
                shell.pending.is_none(),
                "post-save navigation must not cancel the old failed PRD"
            );
            shell.interrupt();
            assert!(shell.quit, "idle Ctrl+C exits after reading the saved PRD");
            assert!(shell.pending.is_none());
        }
    }
}

#[test]
fn patch_menu_defaults_advance_failed_bindings_then_models_and_accept_rebound_nick() {
    let mut app = app();
    app.session.snapshot.context.roster.truncate(2);
    app.session.snapshot.models = (0..2)
        .map(|i| Model {
            nick: Actor::Member(format!("member{i}").parse().unwrap()),
            requested_slug: Text::new(format!("fixture/member{i}")).unwrap(),
            resolved_slug: Text::new(format!("fixture/member{i}")).unwrap(),
            roster_order: Some(i),
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
            resolved_at: std::time::SystemTime::now().into(),
        })
        .collect();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    result.action = Some(Action::Patch);
    result.saved = None;
    result.findings = Some("A queue can overflow".into());
    saved_followups::attach(&mut app, &mut result);
    let canonical =
        squad_tui::followup_sources::source(&result, Action::Patch, &app.session.snapshot.context)
            .unwrap();
    // Record the original physical authors, rather than inferring them from today's roster.
    for i in 0..2 {
        let work_id = WorkId::new();
        let mut previous = canonical.clone();
        previous.leader = Some(format!("member{i}").parse().unwrap());
        previous.participants = vec![previous.leader.clone().unwrap()];
        let request = saved_followups::committed(EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new(format!(
                    "{SAVED_FOLLOWUP_PREFIX}{}",
                    serde_json::to_string(&previous).unwrap()
                ))
                .unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "Neutral retained plan and findings".into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: None,
        }));
        let context = ContextId(format!("followup:{}:member{i}", request.base.id));
        let target = Target::Member(format!("member{i}").parse().unwrap());
        let failed = saved_followups::committed(EnvelopePayload::WorkState(WorkStateEvent {
            work_id,
            trigger_event_id: request.base.id,
            target: target.clone(),
            context_id: context.clone(),
            attempt: 2,
            status: WorkStatus::Failed,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }));
        let usage = saved_followups::committed(EnvelopePayload::UsageRecord(UsageRecord {
            provider_metadata: Default::default(),
            work_id,
            attempt: 2,
            target,
            context_id: context,
            provider_request_id: None,
            model: Text::new(format!("fixture/member{i}")).unwrap(),
            started_at: std::time::SystemTime::now().into(),
            ended_at: Some(std::time::SystemTime::now().into()),
            outcome: UsageOutcome::Failed,
            usage: None,
            estimated_cost_usd: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
            response_model: None,
            day: "2026-12-03".into(),
        }));
        app.session.snapshot.events.extend([request, failed, usage]);
        if i == 0 {
            let mut source = canonical.clone();
            app.rebind_patch_retry(&mut source).unwrap();
            assert_eq!(source.leader.unwrap().as_str(), "member1");
        }
    }
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Models).action, Action::Models);
    assert!(
        menu.options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.action == Action::Patch)
            .all(|(i, _)| menu.unavailable.contains_key(&i))
    );
    app.session.snapshot.models[0].resolved_slug = Text::new("fixture/repaired").unwrap();
    let mut source = canonical.clone();
    app.rebind_patch_retry(&mut source).unwrap();
    assert_eq!(source.leader.unwrap().as_str(), "member0");
    assert_eq!(source.question, canonical.question);
    assert_eq!(source.plan, canonical.plan);
    assert_eq!(source.findings, canonical.findings);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Patch).action, Action::Patch);
    assert!(recovery_row(menu, Action::Patch).label.contains("Member0"));
}

#[test]
fn r10_champion_menu_discloses_failed_participation_from_saved_reader() {
    for reason in ["was rate limited", "returned an unusable reply"] {
        let mut app = app();
        let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
        result.saved.as_mut().unwrap().markdown = format!(
            "# Tournament: Offline queue\n\nmember0 won the tournament. member3 {reason}; that reply did not contribute to the result.\n\n## Full result\n\nA bounded queue.\n"
        );
        app.session
            .snapshot
            .events
            .push(participation_failure(result.id, "member3"));
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        let title = menu.title.join(" ");
        assert!(
            title.contains("3/4 members without failed replies"),
            "{title}"
        );
        assert!(
            title.contains("1 with failed replies that did not contribute"),
            "{title}"
        );
        assert!(
            title.contains(reason),
            "preserve the reader's caveat: {title}"
        );
        assert_menu_selection_is_visible(menu);
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        menu.render(area, &mut buffer, &app.theme, false);
        let visible = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(visible.contains("Participation: 3/4"), "{visible}");
        let visible_words = visible.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(visible_words.contains("did not contribute"), "{visible}");
    }
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    result.saved.as_mut().unwrap().markdown = "# Tournament: Healthy\n\nmember0 won.\n\n## Full result\n\nExample text: member3 was rate limited; that reply did not contribute to the result.\n".into();
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    assert!(
        !app.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .join(" ")
            .contains("Participation:")
    );
}

#[test]
fn r10_participation_counts_distinct_members_from_reader_details() {
    let markdown = "# Tournament: Queue\n\nmember0 won. member1, member3 did not contribute; see participation details.\n\n## Full result\n\n### Participation details\n\n- member1 was rate limited; that reply did not contribute to the result.\n- member1 returned an unusable reply; that reply did not contribute to the result.\n- member3 returned an unusable reply; that reply did not contribute to the result.\n\n### Champion's final answer\n\nmember2 was rate limited is only quoted material.\n";
    let members = (0..4).map(|n| format!("member{n}")).collect::<Vec<_>>();
    let contest = ContestId::new();
    let events = vec![
        participation_failure(contest, "member1"),
        participation_failure(contest, "member1"),
        participation_failure(contest, "member3"),
    ];
    assert!(markdown.contains("member2 was rate limited is only quoted material"));
    let caveat =
        squad_core::export::result::participation_caveat(&events, contest, &members).unwrap();
    assert!(
        caveat.contains("2/4 members without failed replies"),
        "{caveat}"
    );
    assert!(caveat.contains("2 with failed replies"), "{caveat}");
}

fn provenance_reader_frame(app: &mut App) -> String {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    term.draw(|frame| squad_tui::ui::render(app, frame, std::time::Duration::ZERO))
        .unwrap();
    term.backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

#[test]
fn saved_reader_end_hides_provenance_until_explicit_details_without_changing_export() {
    let mut app = app();
    let mut result = plan(ContestKind::Tune, LifecycleStatus::Complete);
    let source = "# Queue recommendation\n\nUse a bounded queue.\n\n## Supporting evidence\n\nThe capacity remains bounded.\n\n## Run details\n\n### How this was produced\n\n- Contest ID: `01234567-89ab-4cde-8123-456789abcdef`\n- Complete transcript and evidence: `/export tune 01234567-89ab-4cde-8123-456789abcdef`\n";
    result.saved.as_mut().unwrap().markdown = source.into();
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
    provenance_reader_frame(&mut app);
    app.handle(key(KeyCode::End), std::time::Duration::ZERO);
    let frame = provenance_reader_frame(&mut app);
    assert!(frame.contains("End of document"));
    assert!(frame.contains("Use a bounded queue."));
    assert!(frame.contains("The capacity remains bounded."));
    assert!(frame.contains("d: technical details"));
    assert!(!frame.contains("Run details"));
    assert!(!frame.contains("01234567-89ab"));
    assert!(!frame.contains("/export"));

    app.handle(
        key(squad_tui::help::bindings::RESULT_DETAILS),
        std::time::Duration::ZERO,
    );
    let frame = provenance_reader_frame(&mut app);
    assert!(app.now_what.reading_details);
    assert!(frame.contains("Technical details"));
    assert!(frame.contains("01234567-89ab-4cde-8123-456789abcdef"));
    assert!(frame.contains("/export tune"));
    assert!(frame.contains("Esc: result"));
    let retained = &app
        .now_what
        .result
        .as_ref()
        .unwrap()
        .saved
        .as_ref()
        .unwrap()
        .markdown;
    assert_eq!(retained, source);
    let mut exported = Vec::new();
    squad_tui::actions::save_export(&mut exported, retained).unwrap();
    assert_eq!(exported, source.as_bytes());
    assert!(app.pending.is_none());
    assert!(app.now_what.pending_request.is_none());
}

#[test]
fn technical_details_restore_result_scroll_help_origin_and_menu_selection() {
    let mut app = app();
    let mut result = plan(ContestKind::Tune, LifecycleStatus::Complete);
    result.saved.as_mut().unwrap().markdown = format!(
        "{}\n## Run details\n\n{}",
        (0..80)
            .map(|n| format!("Result line {n}\n\n"))
            .collect::<String>(),
        (0..70)
            .map(|n| format!("Provenance line {n}\n\n"))
            .collect::<String>()
    );
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
    let selected = app.now_what.menu.as_ref().unwrap().selected;
    provenance_reader_frame(&mut app);
    app.handle(key(KeyCode::PageDown), std::time::Duration::ZERO);
    let result_frame = provenance_reader_frame(&mut app);
    let result_scroll = app.now_what.read_scroll;
    assert!(result_scroll > 0);
    app.handle(
        key(squad_tui::help::bindings::RESULT_DETAILS),
        std::time::Duration::ZERO,
    );
    provenance_reader_frame(&mut app);
    app.handle(key(KeyCode::PageDown), std::time::Duration::ZERO);
    provenance_reader_frame(&mut app);
    let details_scroll = app.now_what.read_scroll;
    assert!(details_scroll > 0);
    app.handle(key(KeyCode::F(1)), std::time::Duration::ZERO);
    assert_eq!(
        app.help.as_ref().unwrap().opened_from(),
        squad_tui::help::HelpContext::ResultReader
    );
    // A reader action cannot pass through help or start work.
    app.handle(
        key(squad_tui::help::bindings::RESULT_DETAILS),
        std::time::Duration::ZERO,
    );
    assert!(app.now_what.reading_details);
    assert_eq!(app.now_what.read_scroll, details_scroll);
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(app.help.is_none());
    assert!(app.now_what.reading_details);
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(!app.now_what.reading_details);
    assert!(app.now_what.reading);
    assert_eq!(app.now_what.read_scroll, result_scroll);
    assert_eq!(provenance_reader_frame(&mut app), result_frame);
    app.handle(
        key(squad_tui::help::bindings::RESULT_DETAILS),
        std::time::Duration::ZERO,
    );
    provenance_reader_frame(&mut app);
    assert_eq!(app.now_what.read_scroll, details_scroll);
    app.handle(
        key(squad_tui::help::bindings::RESULT_DETAILS),
        std::time::Duration::ZERO,
    );
    provenance_reader_frame(&mut app);
    assert_eq!(app.now_what.read_scroll, result_scroll);
    app.handle(key(KeyCode::Esc), std::time::Duration::ZERO);
    assert!(!app.now_what.reading);
    assert_eq!(app.now_what.menu.as_ref().unwrap().selected, selected);
    assert!(app.pending.is_none());
    assert!(app.now_what.pending_request.is_none());
}

#[test]
fn provenance_heading_detection_preserves_fenced_literals_and_later_result_sections() {
    let literal = "# Result\n\n```markdown\n## Run details\nThis is source, not provenance.\n```\n\n~~~text\n## Run details\nAnother literal heading.\n~~~\n";
    let (body, details) = squad_tui::markdown::split_run_details(literal);
    assert_eq!(body, literal);
    assert!(details.is_none());
    let source = format!(
        "{literal}\n## Run details\n\nTechnical identifier.\n\n### Evidence export\n\nTechnical command.\n\n## Appendix\n\nKeep this readable.\n"
    );
    let (body, details) = squad_tui::markdown::split_run_details(&source);
    assert!(body.starts_with(literal));
    assert!(body.contains("## Appendix\n\nKeep this readable."));
    assert!(!body.contains("Technical identifier."));
    let details = details.unwrap();
    assert!(details.starts_with("## Run details"));
    assert!(details.contains("Technical command."));
    assert!(!details.contains("## Appendix"));

    let mut app = app();
    let mut result = plan(ContestKind::Tune, LifecycleStatus::Complete);
    result.saved.as_mut().unwrap().markdown = source;
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(key(KeyCode::Char('v')), std::time::Duration::ZERO);
    let frame = provenance_reader_frame(&mut app);
    assert!(frame.contains("## Run details"));
    assert!(frame.contains("This is source, not provenance."));
    assert!(!frame.contains("Technical identifier."));
}

#[test]
fn nested_authored_run_details_stays_in_result_before_generated_provenance() {
    let source = "# Result\n\n## Run details\n\nAuthored same-level explanation.\n\nReadable result.\n\n### Run details\n\nAuthored explanation.\n\n## Run details\n\nNative identifier and export command.\n";
    let (body, details) = squad_tui::markdown::split_run_details(source);
    assert!(body.contains("### Run details\n\nAuthored explanation."));
    assert!(body.contains("Authored same-level explanation."));
    assert!(!body.contains("Native identifier"));
    assert_eq!(
        details.unwrap(),
        "## Run details\n\nNative identifier and export command.\n"
    );
}

fn participation_failure(contest: ContestId, nick: &str) -> CommittedEnvelope {
    saved_followups::committed(EnvelopePayload::WorkState(WorkStateEvent {
        work_id: WorkId::new(),
        trigger_event_id: EventId::new(),
        target: Target::Member(nick.parse().unwrap()),
        context_id: ContextId("fixture-participation".into()),
        attempt: 2,
        status: WorkStatus::Failed,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: Some(contest),
    }))
}
#[test]
fn champion_preview_cannot_forge_participation_failures() {
    let mut app = app();
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
    result.saved.as_mut().unwrap().markdown = "# Tournament\n\nmember0 won. Champion's final answer: If member3 was rate limited, retry later.\n\n## Full result\n\nKeep the queue bounded.\n".into();
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    assert!(
        !app.now_what
            .menu
            .as_ref()
            .unwrap()
            .title
            .join(" ")
            .contains("Participation:")
    );
}

fn run13_patch_author_sequence(with_usage: bool) {
    let mut shell = app();
    shell.session.snapshot.context.roster.truncate(3);
    shell.session.snapshot.models = (0..3)
        .map(|i| Model {
            nick: Actor::Member(format!("member{i}").parse().unwrap()),
            requested_slug: Text::new(format!("fixture/member{i}")).unwrap(),
            resolved_slug: Text::new(format!("fixture/member{i}")).unwrap(),
            roster_order: Some(i),
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
            resolved_at: std::time::SystemTime::now().into(),
        })
        .collect();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    result.action = Some(Action::Patch);
    result.saved = None;
    result.findings = Some("17 retained findings".into());
    saved_followups::attach(&mut shell, &mut result);
    for event in &mut shell.session.snapshot.events {
        if let EnvelopePayload::ContestReport(report) = &mut event.content
            && report.data.get("findings").is_some()
        {
            report.data["findings"] = serde_json::json!(
                (0..17)
                    .map(|i| serde_json::json!({"finding":format!("Retained risk {i}")}))
                    .collect::<Vec<_>>()
            );
        }
    }
    let canonical = squad_tui::followup_sources::source(
        &result,
        Action::Patch,
        &shell.session.snapshot.context,
    )
    .unwrap();
    let make_request = |leader: usize| {
        let mut source = canonical.clone();
        source.leader = Some(format!("member{leader}").parse().unwrap());
        source.participants = vec![source.leader.clone().unwrap()];
        saved_followups::committed(EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new(format!(
                    "{SAVED_FOLLOWUP_PREFIX}{}",
                    serde_json::to_string(&source).unwrap()
                ))
                .unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "The same canonical plan and all17 findings".into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: None,
        }))
    };
    let append_failure = |shell: &mut App, request: EventId, author: usize| {
        let work_id = WorkId::new();
        let target = Target::Member(format!("member{author}").parse().unwrap());
        let context = ContextId(format!("followup:{request}:member{author}"));
        let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"MODE_INVALID_OUTPUT","text":"The patch was cut off after its shorter repair.","retryable":false,"workId":work_id,"recovery":{"options":[{"key":"m","label":"Choose different models","selected":true,"action":"models"}],"details":{"patchFailedModel":format!("fixture/member{author}")}}})).unwrap();
        shell
            .session
            .snapshot
            .events
            .push(saved_followups::committed(EnvelopePayload::WorkState(
                WorkStateEvent {
                    work_id,
                    trigger_event_id: request,
                    target: target.clone(),
                    context_id: context.clone(),
                    attempt: 2,
                    status: WorkStatus::Failed,
                    error: Some(error),
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                },
            )));
        if with_usage {
            shell
                .session
                .snapshot
                .events
                .push(saved_followups::committed(EnvelopePayload::UsageRecord(
                    UsageRecord {
                        provider_metadata: Default::default(),
                        work_id,
                        attempt: 2,
                        target,
                        context_id: context,
                        provider_request_id: None,
                        model: Text::new(format!("fixture/member{author}")).unwrap(),
                        started_at: std::time::SystemTime::now().into(),
                        ended_at: Some(std::time::SystemTime::now().into()),
                        outcome: UsageOutcome::Failed,
                        usage: None,
                        estimated_cost_usd: None,
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                        response_model: None,
                        day: "2026-12-03".into(),
                    },
                )));
        }
    };
    let first = make_request(0);
    let first_id = first.base.id;
    shell.session.snapshot.events.push(first);
    append_failure(&mut shell, first_id, 0);
    shell.now_what.result = Some(result.clone());
    shell.rebuild_now_what();
    let menu = shell.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Patch).action, Action::Patch);
    assert!(recovery_row(menu, Action::Patch).label.contains("Member1"));
    let retry = make_request(1);
    let retry_id = retry.base.id;
    shell.session.snapshot.events.push(retry);
    append_failure(&mut shell, retry_id, 1);
    // Recorded Run13 sequence: one automatic Deepseek replacement belongs to
    // Anthropic's retained retry request, rather than a new user request.
    append_failure(&mut shell, retry_id, 0);
    // A real automatic budget stop recommends Models while keeping a separately
    // admitted, untried explicit retry available; it does not exhaust that binding.
    let stop_reason = "Automatic Patch failover stopped: remaining replacements exceed the admitted budget or call bound. Change models; the saved plan and findings are kept. An untried explicit retry is checked separately.";
    let failed_event = shell
        .session
        .snapshot
        .events
        .iter_mut()
        .rev()
        .find(|event| matches!(event.content, EnvelopePayload::WorkState(_)))
        .unwrap();
    if let EnvelopePayload::WorkState(work) = &mut failed_event.content {
        work.error
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details["patchAutomaticStop"] = stop_reason.into();
        work.error
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details["patchAutomaticStopModels"] =
            serde_json::json!(["fixture/member0", "fixture/member1", "fixture/member2"]);
    }
    shell.rebuild_now_what();
    let menu = shell.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Models).action, Action::Models);
    assert_eq!(recovery_row(menu, Action::Models).description, stop_reason);
    assert!(
        menu.options
            .iter()
            .enumerate()
            .any(|(index, row)| row.action == Action::Patch
                && !menu.unavailable.contains_key(&index)),
        "a genuine automatic stop must not forbid an untried explicit retry"
    );
    let before_checkbox_repair = shell.session.snapshot.models.clone();
    shell.session.snapshot.models.retain(|model| {
        !matches!(&model.nick,
        Actor::Member(nick) if matches!(nick.as_str(), "member0" | "member1"))
    });
    shell.rebuild_now_what();
    let menu = shell.now_what.menu.as_ref().unwrap();
    assert_eq!(
        recovery_row(menu, Action::Patch).action,
        Action::Patch,
        "keeping seated untried bindings in checkbox repair clears the historical stop"
    );
    assert!(recovery_row(menu, Action::Patch).label.contains("Member2"));
    shell.session.snapshot.models = before_checkbox_repair;
    shell.session.snapshot.models[2].resolved_slug = Text::new("fixture/fresh_member2").unwrap();
    shell.rebuild_now_what();
    let menu = shell.now_what.menu.as_ref().unwrap();
    assert_eq!(
        recovery_row(menu, Action::Patch).action,
        Action::Patch,
        "fresh physical bindings clear the historical automatic-stop recommendation"
    );
    shell.session.snapshot.models[2].resolved_slug = Text::new("fixture/member2").unwrap();
    let failed_event = shell
        .session
        .snapshot
        .events
        .iter_mut()
        .rev()
        .find(|event| matches!(event.content, EnvelopePayload::WorkState(_)))
        .unwrap();
    if let EnvelopePayload::WorkState(work) = &mut failed_event.content {
        work.error
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details
            .as_object_mut()
            .unwrap()
            .remove("patchAutomaticStop");
    }
    // A third untried physical author remains a valid retry after both previous authors fail.
    shell.rebuild_now_what();
    let menu = shell.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Patch).action, Action::Patch);
    assert!(recovery_row(menu, Action::Patch).label.contains("Member2"));
    let third = make_request(2);
    let third_id = third.base.id;
    shell.session.snapshot.events.push(third);
    append_failure(&mut shell, third_id, 2);
    let persisted_result = serde_json::to_string(&result).unwrap();
    let persisted_events = serde_json::to_string(&shell.session.snapshot.events).unwrap();
    let mut resumed = app();
    resumed.session.snapshot.context.roster = shell.session.snapshot.context.roster.clone();
    resumed.session.snapshot.models = shell.session.snapshot.models.clone();
    resumed.session.snapshot.events = serde_json::from_str(&persisted_events).unwrap();
    resumed.now_what.result = Some(serde_json::from_str(&persisted_result).unwrap());
    resumed.rebuild_now_what();
    let menu = resumed.now_what.menu.as_ref().unwrap();
    assert_eq!(
        recovery_row(menu, Action::Models).action,
        Action::Models,
        "a retained retry must not repeat either failed physical author"
    );
    let reason = recovery_row(menu, Action::Models)
        .description
        .to_lowercase();
    assert!(
        reason.contains("failed") && reason.contains("saved"),
        "the selected model-change row must explain author exhaustion and retained evidence: {reason}"
    );
    assert!(
        menu.options
            .iter()
            .enumerate()
            .filter(|(_, row)| row.action == Action::Patch)
            .all(|(index, _)| menu.unavailable.contains_key(&index))
    );
    choose_recovery(&mut resumed, Action::Models);
    assert!(resumed.picker_requested && resumed.quit);
    let draft = squad_tui::room_adapter::RoomDraft::capture(&resumed);
    assert_eq!(
        draft.exhausted_patch_models,
        vec![
            "fixture/member0".to_owned(),
            "fixture/member1".to_owned(),
            "fixture/member2".to_owned()
        ],
        "the native model-picker restart must carry physical failed bindings"
    );
    let mut rebound = canonical.clone();
    resumed.session.snapshot.models[0].resolved_slug =
        Text::new("fixture/rebound_current_model").unwrap();
    resumed.rebind_patch_retry(&mut rebound).unwrap();
    assert_eq!(rebound.leader.unwrap().as_str(), "member0");
    assert_eq!(rebound.question, canonical.question);
    assert_eq!(rebound.plan, canonical.plan);
    assert_eq!(rebound.findings, canonical.findings);
    let (_, content) = resumed
        .followup_preview(resumed.now_what.result.as_ref().unwrap(), Action::Patch)
        .unwrap();
    assert_eq!(content.findings.len(), 17);
    assert!(content.plan.contains("bounded queue"));
}
#[test]
fn run13_patch_author_retry_and_automatic_failure_survive_resume_without_recycling() {
    run13_patch_author_sequence(true);
}
#[test]
fn run13_patch_author_failure_binding_survives_resume_without_usage_record() {
    run13_patch_author_sequence(false);
}

#[test]
fn every_stage_failure_menu_moves_forward_after_an_identical_failed_request() {
    for kind in [
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
        ContestKind::Forge,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Rank,
        ContestKind::Debate,
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        let mut app = app();
        let mut result = plan(kind, LifecycleStatus::Failed);
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result.clone());
        app.rebuild_now_what();
        result.id = ContestId::new();
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(
            menu.options[menu.selected].action,
            if matches!(
                kind,
                ContestKind::Tournament
                    | ContestKind::BlowItUp
                    | ContestKind::NegativeNancy
                    | ContestKind::BassAckwardsPrd
            ) {
                Action::Leave
            } else {
                Action::Models
            },
            "{kind:?}"
        );
        assert!(!menu.unavailable.contains_key(&menu.selected));
        assert!(
            menu.title.iter().any(|line| line.contains("same request")),
            "{kind:?}"
        );
    }
}

#[test]
fn failed_attack_keeps_by_default_and_offers_continuing_the_partial_findings() {
    let mut app = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    result.findings = Some("F1: an unauthenticated buyer can change the seller payout".into());
    saved_followups::attach(&mut app, &mut result);
    // The captured session B had one usable author: the stage quorum failed,
    // but its accepted finding remains available to Patch.
    result
        .chain
        .as_mut()
        .unwrap()
        .findings
        .push(squad_tui::plan_chain::ChainFinding {
            id: "F1".into(),
            source: PathBuf::from("partial-attack.md"),
            detail: "An unauthenticated buyer can change the seller payout".into(),
            fixed: false,
            handling: "Unruled: keep as a risk for Patch".into(),
        });
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    let row = recovery_row(menu, Action::Patch);
    assert_eq!(row.action, Action::Patch);
    assert_eq!(row.label, "Continue with the partial findings");
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
}

#[test]
fn free_retry_in_a_mixed_room_never_claims_enter_starts_paid_work() {
    let mut app = app();
    let mut models = catalog(model());
    for m in &mut models {
        if m.nick != Actor::Member("member3".parse().unwrap()) {
            m.pricing = serde_json::json!({"prompt":"0", "completion":"0"});
        }
    }
    app.session.snapshot.models = models;
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Complete);
    saved_followups::attach(&mut app, &mut result);
    let mut source =
        squad_tui::followup_sources::source(&result, Action::BlowUp, &app.session.snapshot.context)
            .unwrap();
    source.participants.truncate(3);
    result.repeat = Some(source);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.now_what_event(&key(KeyCode::Char('r')));
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options[0].price.as_deref(), Some("free"));
    assert!(!menu.options[0].label.contains("paid work"));
}

#[test]
fn failed_attack_retry_changes_saved_material_instead_of_replaying_original_setup() {
    let mut app = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    let source = squad_tui::followup_sources::source(
        &result,
        Action::Rematch,
        &app.session.snapshot.context,
    )
    .unwrap();
    assert_eq!(source.mode, FollowupMode::BlowItUp);
    assert!(source.summary, "a retry must change the failed request");
    assert!(source.plan.is_some());
    let content = resolve_saved_followup(&source, |id| {
        app.session
            .snapshot
            .events
            .iter()
            .find(|event| event.base.id == id)
            .map(|event| event.content.clone())
    })
    .unwrap();
    assert_ne!(
        content.material(source.mode, false),
        content.material(source.mode, true)
    );
    assert!(
        content
            .material(source.mode, true)
            .contains("partial coverage")
    );
}

#[test]
fn unchanged_model_repair_and_resume_cannot_reselect_the_same_failed_retry() {
    let root = tempfile::tempdir().unwrap();
    let mut app = app();
    app.configure_plan_chains(root.path());
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.repeat = Some(
        squad_tui::followup_sources::source(&result, Action::BlowUp, &app.session.snapshot.context)
            .unwrap(),
    );
    result.repeat.as_mut().unwrap().summary = true;
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Models).action, Action::Models);
    choose_recovery(&mut app, Action::Models);
    assert!(app.picker_requested);
    // Saving identical checkboxes is not a changed request. The durable choice
    // history survives restarting the process with the same persisted stage.
    let mut resumed = self::app();
    resumed.session.snapshot.events = app.session.snapshot.events.clone();
    resumed.configure_plan_chains(root.path());
    resumed.rebuild_now_what();
    let menu = resumed.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Prd).action, Action::Prd);
    assert!(
        menu.options
            .iter()
            .enumerate()
            .any(|(i, row)| row.action == Action::Rematch && menu.unavailable.contains_key(&i))
    );
}

#[test]
fn attack_warning_prose_is_not_a_usable_partial_finding() {
    let mut app = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    result.findings = Some("No usable attacks were returned. Partial report saved.".into());
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_ne!(menu.options[menu.selected].action, Action::Patch);
    assert!(
        !menu
            .options
            .iter()
            .any(|row| row.label == "Continue with the partial findings")
    );
}

#[test]
fn changing_the_physical_judge_is_a_new_recovery_request() {
    let mut app = app();
    app.session.snapshot.models = catalog(model());
    let mut result = plan(ContestKind::Tournament, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result.clone());
    app.rebuild_now_what();
    app.session
        .snapshot
        .models
        .iter_mut()
        .find(|m| m.nick == Actor::Judge)
        .unwrap()
        .resolved_slug = "fixture/replacement-judge".parse().unwrap();
    result.id = ContestId::new();
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Rematch).action, Action::Rematch);
}

#[test]
fn selecting_rematch_does_not_reset_a_stages_failure_history() {
    let mut app = app();
    let mut result = plan(ContestKind::NegativeNancy, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.action = Some(Action::Nancy);
    result.repeat = Some(
        squad_tui::followup_sources::source(&result, Action::Nancy, &app.session.snapshot.context)
            .unwrap(),
    );
    app.now_what.result = Some(result.clone());
    app.rebuild_now_what();
    result.id = ContestId::new();
    result.action = Some(Action::Rematch);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Models).action, Action::Models);
    assert!(
        menu.options
            .iter()
            .enumerate()
            .any(|(index, row)| row.action == Action::Rematch
                && menu.unavailable.contains_key(&index)),
        "the same failed request stays unavailable even though Keep is now the default"
    );
}

#[test]
fn new_physical_attack_members_get_a_changed_retry_without_recycling_failed_bindings() {
    let mut app = app();
    app.session.snapshot.models = catalog(model());
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.repeat = Some(
        squad_tui::followup_sources::source(&result, Action::BlowUp, &app.session.snapshot.context)
            .unwrap(),
    );
    result.repeat.as_mut().unwrap().summary = true;
    app.now_what.result = Some(result.clone());
    app.rebuild_now_what();
    choose_recovery(&mut app, Action::Models);
    assert!(app.picker_requested);
    let original = app.session.snapshot.models.clone();
    for model in &mut app.session.snapshot.models {
        if matches!(model.nick, Actor::Member(_)) {
            model.resolved_slug = "fixture/fresh-author".parse().unwrap();
        }
    }
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Rematch).action, Action::Rematch);
    assert!(!menu.unavailable.contains_key(&menu.selected));
    // Returning to the exact previously failed bindings is not another repair.
    app.session.snapshot.models = original;
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(recovery_row(menu, Action::Prd).action, Action::Prd);
    assert!(
        menu.options
            .iter()
            .enumerate()
            .any(|(i, row)| row.action == Action::Rematch && menu.unavailable.contains_key(&i))
    );
}

#[test]
fn editing_a_failed_stage_opens_human_material_without_dispatching_or_leaking_reference_commands() {
    let mut app = app();
    let mut result = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.repeat = Some(
        squad_tui::followup_sources::source(&result, Action::Prd, &app.session.snapshot.context)
            .unwrap(),
    );
    result.rematch_prompt = format!("{SAVED_FOLLOWUP_PREFIX}internal-reference-payload");
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.now_what_event(&key(KeyCode::Char('i')));
    assert!(app.now_what.menu.is_none() && app.focus_input);
    assert!(app.pending.is_none());
    assert!(app.input.text().starts_with("@all $bass_ackwards_prd "));
    assert!(app.input.text().contains("Use a bounded queue"));
    assert!(!app.input.text().contains(SAVED_FOLLOWUP_PREFIX));
    assert!(!app.input.text().contains("internal-reference-payload"));
    assert!(app.notice.as_deref().unwrap().contains("Enter send"));
}

#[test]
fn session_c_failed_prd_offers_a_direct_judge_only_repair() {
    let mut app = app();
    let exact = [
        ("claude", "anthropic/claude-haiku-5.5"),
        ("openai", "openai/gpt-6.1-sol"),
        ("gemini", "google/gemini-4-neon"),
        ("grok", "x-ai/grok-4.3"),
        ("deepseek", "deepseek/deepseek-v4.1-flash"),
    ];
    app.session.snapshot.context.roster = exact
        .iter()
        .map(|(nick, _)| nick.parse().unwrap())
        .collect();
    app.session.snapshot.models = exact
        .iter()
        .enumerate()
        .map(|(i, (nick, slug))| Model {
            nick: Actor::Member(nick.parse().unwrap()),
            requested_slug: slug.parse().unwrap(),
            resolved_slug: slug.parse().unwrap(),
            roster_order: Some(i as u32),
            ..model()
        })
        .chain(std::iter::once(Model {
            nick: Actor::Judge,
            requested_slug: "anthropic/claude-haiku-5.5".parse().unwrap(),
            resolved_slug: "anthropic/claude-haiku-5.5".parse().unwrap(),
            roster_order: None,
            ..model()
        }))
        .collect();
    let mut result = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Failed);
    result.members = vec!["deepseek".into(), "claude".into(), "grok".into()];
    result.error =
        Some("The judge could not finish the merge; three completed trees remain saved.".into());
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let before = app.session.snapshot.context.roster.clone();
    let menu = app.now_what.menu.as_ref().unwrap();
    let (index, row) = menu
        .options
        .iter()
        .enumerate()
        .find(|(_, row)| row.label == "Change the judge")
        .expect("a failed PRD needs a direct judge-only recovery beside model repair");
    assert!(!menu.unavailable.contains_key(&index));
    assert!(
        row.description.contains("members") && row.description.contains("keep"),
        "judge-only scope must be explicit: {}",
        row.description
    );
    let shortcut = row.key;
    assert!(
        !['j', 'k'].contains(&shortcut),
        "direct judge repair must not shadow menu movement"
    );
    app.handle(key(KeyCode::Char(shortcut)), std::time::Duration::ZERO);
    assert!(
        app.picker_requested,
        "the displayed shortcut must open judge repair"
    );
    assert_eq!(
        app.session.snapshot.context.roster, before,
        "opening judge repair must keep all five session members"
    );
    assert!(
        !app.now_what.prd_recovery.rebind_participants,
        "a judge change must preserve the three retained PRD tree participants"
    );
    assert!(
        app.pending.is_none() && app.now_what.pending_request.is_none(),
        "changing a judge must not dispatch provider work before a checked quote"
    );
}

#[test]
fn captured_c_nancy_result_and_confirmation_share_cumulative_findings_without_dropping_prior_risk()
{
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/demo-c/nancy-risk-scopes.json")).unwrap();
    let report: negative_nancy::NegativeNancyReport =
        serde_json::from_value(fixture["report"].clone()).unwrap();
    let mut chain: squad_tui::plan_chain::PlanChain =
        serde_json::from_value(fixture["chain"].clone()).unwrap();
    assert_eq!(report.finished.surviving_reasons.len(), 26);
    assert_eq!((chain.surviving(), chain.fixed()), (27, 57));
    assert_eq!(
        chain
            .findings
            .iter()
            .filter(|f| !f.fixed && f.source.to_string_lossy().contains("blown-up"))
            .count(),
        1
    );
    let nancy_path = chain
        .findings
        .iter()
        .find(|f| f.source.to_string_lossy().ends_with("-nancy.md"))
        .unwrap()
        .source
        .clone();
    let mut app = app();
    let mut result = plan(ContestKind::NegativeNancy, LifecycleStatus::Complete);
    result.action = Some(Action::Nancy);
    result.plan = Some(chain.plan.clone());
    result.findings = Some(chain.material());
    chain.files.clear(); // File-byte validation has its own tests; this is the captured typed ledger.
    result.chain = Some(chain);
    result.saved = Some(SavedResult {
        path: nancy_path,
        markdown: format!("# Negative Nancy\n\n{}\n\n## Report\n", report.summary),
        acknowledgement: "saved".into(),
    });
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let headline = app.now_what.menu.as_ref().unwrap().title.join("\n");
    assert!(
        headline.contains("27 surviving findings") && headline.contains("57 fixed"),
        "{headline}"
    );
    assert!(
        headline.contains("26") && headline.contains("earlier"),
        "scope must be explicit: {headline}"
    );
    app.now_what_event(&key(KeyCode::Char('w')));
    let confirmation = app.now_what.menu.as_ref().unwrap().title.join("\n");
    assert!(
        confirmation.contains("27 surviving findings") && confirmation.contains("57 fixed"),
        "{confirmation}"
    );
    let chain = app
        .now_what
        .result
        .as_ref()
        .unwrap()
        .chain
        .as_ref()
        .unwrap();
    assert_eq!(
        (chain.surviving(), chain.fixed()),
        (27, 57),
        "the earlier accepted risk must never be silently marked fixed"
    );
}

#[test]
fn captured_c_admission_refusal_becomes_superseded_when_a_real_recovery_is_admitted_live_and_resume()
 {
    use squad_tui::fx::{FeedOrigin, FxQueue};
    let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "fixtures/demo-c/prd-refusal-and-admission.json"
    ))
    .unwrap();
    for origin in [FeedOrigin::Live, FeedOrigin::Replay] {
        let mut app = app();
        let mut first = None;
        let mut replacement = None;
        for item in &fixtures {
            let v = item["payload"].clone();
            let payload = match item["kind"].as_str().unwrap() {
                "bass_ackwards_prd.state" => {
                    let state: BassAckwardsPrdState = serde_json::from_value(v).unwrap();
                    first.get_or_insert(state.contest_id);
                    if state.state == BassAckwardsPrdStatus::DefiningDone {
                        replacement = Some(state.contest_id);
                    }
                    EnvelopePayload::BassAckwardsPrdState(state)
                }
                "bass_ackwards_prd.setup" => {
                    EnvelopePayload::BassAckwardsPrdSetup(serde_json::from_value(v).unwrap())
                }
                "contest.preflight" => {
                    EnvelopePayload::ContestPreflight(serde_json::from_value(v).unwrap())
                }
                "contest.preflight.result" => {
                    EnvelopePayload::ContestPreflightResult(serde_json::from_value(v).unwrap())
                }
                other => panic!("unreviewed captured event {other}"),
            };
            let mut event = saved_followups::committed(payload);
            event.commit.seq = Cursor::new(item["seq"].as_i64().unwrap()).unwrap();
            app.session.reduce(
                FeedItem::Committed(event),
                origin,
                std::time::Duration::ZERO,
                &mut FxQueue::new(),
            );
        }
        let original = app.session.contest_lifecycle(first.unwrap()).unwrap();
        assert_eq!(
            original.status.label(),
            "Superseded",
            "a recovered $36.66 refusal must not remain a current failure"
        );
        let replacement = app.session.contest_lifecycle(replacement.unwrap()).unwrap();
        assert_eq!(replacement.status, LifecycleStatus::Running);
        assert!(
            original.next_actions.contains("later") && !original.next_actions.contains("Retry")
        );
    }
}

#[test]
fn a_shorter_free_attack_requires_explicit_partial_coverage_approval_and_authoritative_quote() {
    let mut app = app();
    let mut free = model();
    free.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    app.session.snapshot.models = catalog(free);
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.now_what_event(&key(KeyCode::Char('r')));
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.title.join(" ").contains("partial coverage"));
    assert!(
        matches!(&app.pending,Some(Request::FollowupQuote {source,..}) if source.mode==FollowupMode::BlowItUp && source.summary)
    );
    assert!(!menu.options[0].label.contains("paid work"));
}

#[test]
fn failed_attack_model_recovery_carries_only_actual_current_attack_bindings_without_usage() {
    let mut shell = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut shell, &mut result);
    let current = result.id;
    shell.now_what.result = Some(result);
    shell.recovery_review = true;
    for (contest, member, stage) in [
        (current, 0, "blow_it_up.attack"),
        (current, 1, "blow_it_up.attack"),
        (current, 2, "blow_it_up.challenge"),
        (ContestId::new(), 3, "blow_it_up.attack"),
    ] {
        let work_id = WorkId::new();
        let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"MODE_INVALID_OUTPUT","text":"The exact captured attack output remains unusable.","retryable":false,"workId":work_id,"contestId":contest,"recovery":{"options":[{"key":"m","label":"Choose different models","selected":true,"action":"models"}],"details":{"failedModel":format!("fixture/original-physical-{member}"),"failedStage":stage}}})).unwrap();
        shell
            .session
            .snapshot
            .events
            .push(saved_followups::committed(EnvelopePayload::WorkState(
                WorkStateEvent {
                    work_id,
                    trigger_event_id: EventId::new(),
                    target: Target::Member(format!("member{member}").parse().unwrap()),
                    context_id: ContextId(format!("fixture:{contest}:{member}")),
                    attempt: 2,
                    status: WorkStatus::Failed,
                    error: Some(error),
                    contest_id: Some(contest),
                    debate_id: None,
                    case_id: None,
                },
            )));
    }
    let draft = squad_tui::room_adapter::RoomDraft::capture(&shell);
    assert_eq!(
        draft.exhausted_patch_models,
        vec![
            "fixture/original-physical-0".to_owned(),
            "fixture/original-physical-1".to_owned()
        ],
        "member recovery must exclude actual failed attack physical bindings for this material; not a challenge failure, another contest or an inferred current nickname model"
    );
}

#[test]
fn enter_during_a_failed_stage_save_waits_instead_of_leaving_the_chain() {
    let mut app = app();
    let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.saved = None;
    let id = result.id;
    app.now_what.result = Some(result);
    app.now_what.saving = true;
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_ne!(menu.options[menu.selected].action, Action::Leave);
    assert!(menu.unavailable.contains_key(&menu.selected));
    app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
    assert!(app.now_what.menu.is_some());
    assert_eq!(app.now_what.result.as_ref().unwrap().id, id);
    assert!(app.pending.is_none());
    assert!(!app.now_what.return_to_start);
    assert!(app.notice.as_ref().unwrap().contains("Saving result"));
}

#[test]
fn every_paid_chain_stage_waits_for_numeric_likely_and_maximum_quotes_before_and_after_model_repair()
 {
    for repaired in [false, true] {
        for (kind, prior_action, action) in [
            (ContestKind::Tournament, None, Action::BlowUp),
            (ContestKind::BlowItUp, None, Action::Patch),
            (ContestKind::BlowItUp, Some(Action::Patch), Action::Nancy),
            (ContestKind::NegativeNancy, None, Action::Prd),
        ] {
            let mut app = app();
            let mut result = plan(kind, LifecycleStatus::Complete);
            result.action = prior_action;
            result.findings = Some("Resolve the queue risk".into());
            saved_followups::attach(&mut app, &mut result);
            app.now_what.result = Some(result);
            app.session.snapshot.models = catalog(model());
            if repaired {
                for (index, binding) in app.session.snapshot.models.iter_mut().enumerate() {
                    binding.requested_slug =
                        Text::new(format!("fixture/expensive-replacement-{index}")).unwrap();
                    binding.resolved_slug =
                        Text::new(format!("fixture/expensive-replacement-{index}")).unwrap();
                    binding.pricing = serde_json::json!({"prompt":"0.0001","completion":"0.0002"});
                }
            }
            app.rebuild_now_what();
            let menu = app.now_what.menu.as_mut().unwrap();
            menu.selected = menu
                .options
                .iter()
                .position(|option| option.action == action)
                .expect("the chain action must be available in the public menu");
            app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
            let Some(Request::FollowupQuote { request_id, source }) = app.pending.take() else {
                panic!(
                    "{action:?}, repaired={repaired}: every paid chain confirmation needs a fresh numeric quote; {:?}",
                    app.now_what.menu
                );
            };
            assert!(app.now_what.quote_pending);
            app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
            assert!(
                app.pending.is_none(),
                "Enter cannot dispatch while pricing {action:?}"
            );
            let (likely, maximum) = if repaired { (5.0, 12.5) } else { (0.5, 1.25) };
            app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                estimate: DebateEstimate {
                    estimated_usd: likely,
                    reserved_usd: maximum,
                    remaining_usd: 20.,
                    model_calls: 2,
                },
                approval: Some(FollowupQuoteAuthority {
                    quote_request_id: request_id,
                    fingerprint: "ab".repeat(32),
                    disclosure: None,
                }),
            }));
            assert!(!app.now_what.quote_pending);
            let menu = app.now_what.menu.as_ref().unwrap();
            let title = menu.title.join(" ");
            assert!(
                title.contains(&format!("Likely ${likely:.2}; at most ${maximum:.2}")),
                "{action:?}, repaired={repaired}: {title}"
            );
            assert!(!title.contains("priced when you start"));
            assert!(
                app.pending.is_none(),
                "receiving the numeric quote must not approve work"
            );
            app.handle(
                key(if repaired {
                    KeyCode::Char('y')
                } else {
                    KeyCode::Enter
                }),
                std::time::Duration::ZERO,
            );
            assert!(
                matches!(&app.pending,Some(Request::FollowupApprove {source:started,quote_request_id,..}) if *started==source && *quote_request_id==request_id),
                "{action:?}, repaired={repaired}: the displayed material must start only after explicit approval"
            );
            let _ = request_id;
        }
    }
}

#[test]
fn paid_patch_quote_states_how_many_bounded_alternate_authors_it_covers() {
    for authors in [1u32, 3] {
        let mut app = app();
        app.session.snapshot.models = catalog(model());
        let mut result = plan(ContestKind::BlowItUp, LifecycleStatus::Complete);
        result.findings = Some("Resolve queue admission risk".into());
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_mut().unwrap();
        menu.selected = menu
            .options
            .iter()
            .position(|option| option.action == Action::Patch)
            .unwrap();
        app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
        assert!(
            matches!(app.pending.take(),Some(Request::FollowupQuote {source,..}) if source.mode==FollowupMode::Patch)
        );
        app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
            estimate: DebateEstimate {
                estimated_usd: 0.5,
                reserved_usd: 1.25,
                remaining_usd: 5.,
                model_calls: authors * u32::from(constants::attempt_limit(&WorkKind::Reply)),
            },
            approval: None,
        }));
        let title = app.now_what.menu.as_ref().unwrap().title.join(" ");
        assert!(
            title.contains(&format!("{} alternate author", authors - 1)),
            "price confirmation must say which bounded automatic recovery allowance it includes: {title}"
        );
        assert!(
            app.pending.is_none(),
            "disclosing the allowance never approves it"
        );
    }
}

#[test]
fn followup_authorization_is_one_review_inside_and_above_the_limit() {
    for limit in [0.000001, 2.0] {
        for approve in [false, true] {
            let mut app = app();
            app.confirmation_limit_usd = limit;
            app.session.snapshot.models = catalog(model());
            let mut result = plan(ContestKind::Tournament, LifecycleStatus::Complete);
            let retained = result.id;
            saved_followups::attach(&mut app, &mut result);
            app.now_what.result = Some(result);
            app.rebuild_now_what();
            app.handle(key(KeyCode::Enter), std::time::Duration::ZERO);
            let authority = complete_cost_quote(&mut app);
            let over = limit < 0.5;
            let menu = app.now_what.menu.as_ref().unwrap();
            assert_eq!(menu.selected, usize::from(over));
            if over {
                assert!(
                    menu.title
                        .iter()
                        .any(|line| line.contains("above your $0.000001 limit"))
                );
                assert!(
                    !menu
                        .options
                        .iter()
                        .any(|row| row.label.contains("Enter starts paid"))
                );
            }
            app.handle(
                key(if approve && !over {
                    KeyCode::Enter
                } else if approve {
                    KeyCode::Char('y')
                } else if over {
                    KeyCode::Enter
                } else {
                    KeyCode::Esc
                }),
                std::time::Duration::ZERO,
            );
            if !approve {
                assert!(app.pending.is_none());
                assert_eq!(app.now_what.result.as_ref().unwrap().id, retained);
                assert!(app.now_what.menu.is_some());
                assert!(!app.input.text().contains("Saved follow-up:"));
                app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                    approval: None,
                    estimate: DebateEstimate {
                        estimated_usd: 0.5,
                        reserved_usd: 1.25,
                        remaining_usd: 6.0,
                        model_calls: 9,
                    },
                }));
                assert!(
                    app.now_what.quoted_cost.is_none(),
                    "a late quote cannot authorize a later action"
                );
                continue;
            }
            let Some(Request::FollowupApprove {
                quote_request_id,
                fingerprint,
                ..
            }) = app.pending.take()
            else {
                panic!("approved follow-up must use the core quote authority")
            };
            assert_eq!(fingerprint, authority.fingerprint);
            assert_eq!(quote_request_id, authority.quote_request_id);
            assert!(app.cost_review().is_none());
        }
    }
}

#[test]
fn fresh_grill_debate_and_forge_trails_name_the_completed_mode() {
    for kind in [ContestKind::Grill, ContestKind::Debate, ContestKind::Forge] {
        let mut app = app();
        app.now_what.result = Some(plan(kind, LifecycleStatus::Complete));
        app.rebuild_now_what();
        let trail = app.now_what.menu.as_ref().unwrap().trail.as_ref().unwrap();
        assert_eq!(
            trail,
            &format!(
                "[{}]",
                squad_tui::help::topic(squad_tui::help::kind_context(kind)).title
            )
        );
        assert!(!trail.contains("Tournament"));
    }
}

fn stopped_finalization_app(free: bool) -> App {
    let mut app = app();
    let mut template = model();
    if free {
        template.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    }
    app.session.snapshot.models = catalog(template);
    let mut result = plan(ContestKind::BassAckwardsPrd, LifecycleStatus::Failed);
    saved_followups::attach(&mut app, &mut result);
    result.repeat = Some(
        squad_tui::followup_sources::source(&result, Action::Prd, &app.session.snapshot.context)
            .unwrap(),
    );
    app.session
        .snapshot
        .events
        .push(saved_followups::committed(EnvelopePayload::SystemNotice(
            SystemNotice {
                code: "PRD_FINALIZATION_STOPPED".parse().unwrap(),
                text: "Finalization stopped; final must-have decisions are missing"
                    .parse()
                    .unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(result.id),
            },
        )));
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app
}

#[test]
fn stopped_finalization_menu_defaults_to_keep_and_free_retry_requires_explicit_choice() {
    let mut app = stopped_finalization_app(true);
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options.len(), 3);
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
    assert!(menu.options[0].label.contains("stronger free"));
    assert_eq!(menu.options[0].price.as_deref(), Some("$0"));
    assert!(menu.options[1].label.contains("paid finalization quote"));
    assert_eq!(menu.options[menu.exit].action, Action::Leave);
    assert!(menu.options[2].description.contains("missing"));
    assert_menu_selection_is_visible(menu);
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        menu.render(
            area,
            &mut buffer,
            &squad_tui::theme::Theme::new(ColorTier::NoColor),
            false,
        );
        let text = buffer
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        for label in [
            "stronger free model",
            "paid finalization quote",
            "saved partial PRD",
            "recommended",
        ] {
            assert!(text.contains(label), "{label} missing: {text}");
        }
    }
    app.now_what_event(&key(KeyCode::Char('r')));
    let Some(Request::FollowupQuote { source, .. }) = app.pending else {
        panic!("Enter may only review a free retained-stage quote");
    };
    assert_eq!(source.mode, FollowupMode::Prd);
    assert!(source.prd_free_roster);
    assert!(!app.picker_requested);
    let mut exit = stopped_finalization_app(true);
    let saved = exit
        .now_what
        .result
        .as_ref()
        .unwrap()
        .saved
        .as_ref()
        .unwrap()
        .path
        .clone();
    exit.now_what_event(&key(KeyCode::Esc));
    assert!(exit.pending.is_none());
    assert_eq!(
        exit.now_what
            .result
            .as_ref()
            .unwrap()
            .saved
            .as_ref()
            .unwrap()
            .path,
        saved
    );
}

#[test]
fn stopped_finalization_paid_choice_requires_model_selection_then_exact_quote() {
    let mut app = stopped_finalization_app(true);
    app.now_what_event(&key(KeyCode::Char('h')));
    assert!(app.picker_requested);
    assert!(
        app.pending.is_none(),
        "the paid choice opens selection, never provider work"
    );
    assert!(app.now_what.prd_recovery.finalization_paid_quote);
    // The existing picker returns an explicitly accepted paid judge.
    app.picker_requested = false;
    app.quit = false;
    app.session
        .snapshot
        .models
        .iter_mut()
        .find(|model| model.nick == Actor::Judge)
        .unwrap()
        .pricing = serde_json::json!({"prompt":"0.001","completion":"0.002"});
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(
        menu.options[menu.selected].action,
        Action::Leave,
        "Enter never turns a formerly free default into paid work"
    );
    app.now_what_event(&key(KeyCode::Char('h')));
    let Some(Request::FollowupQuote { source, .. }) = app.pending.as_ref() else {
        panic!("an explicit paid choice still must obtain an exact quote");
    };
    assert!(!source.prd_free_roster);
    app.confirmation_limit_usd = 0.1;
    complete_cost_quote(&mut app);
    app.now_what_event(&key(KeyCode::Enter));
    assert!(
        !matches!(
            app.pending,
            Some(Request::FollowupStart { .. } | Request::FollowupApprove { .. })
        ),
        "Enter backs out of paid approval above the selected limit"
    );
}

#[test]
fn stopped_finalization_exhausted_free_bindings_recommends_saved_partial_not_paid() {
    let mut app = stopped_finalization_app(true);
    let id = app.now_what.result.as_ref().unwrap().id;
    let failed = app
        .session
        .snapshot
        .models
        .iter()
        .map(|model| model.resolved_slug.to_string())
        .collect::<Vec<_>>();
    app.session.error_payload = Some(serde_json::from_value(serde_json::json!({"code":"JUDGE_INVALID_MODE_OUTPUT","text":"Finalization failed","retryable":false,"workId":WorkId::new(),"contestId":id,"recovery":{"options":[],"details":{"failedJudgeModels":failed}}})).unwrap());
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.unavailable[&0].contains("No untried free model"));
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
    assert!(menu.options[menu.selected].label.contains("recommended"));
    app.now_what_event(&key(KeyCode::Enter));
    assert!(app.pending.is_none());
    assert!(!app.picker_requested);
}

#[test]
fn stopped_finalization_recovered_checkpoint_is_not_offered_again() {
    let mut app = stopped_finalization_app(true);
    let id = app.now_what.result.as_ref().unwrap().id;
    app.session
        .snapshot
        .events
        .push(saved_followups::committed(EnvelopePayload::SystemNotice(
            SystemNotice {
                code: "PRD_FINALIZATION_RECOVERED".parse().unwrap(),
                text: "A later retained retry completed this finalization"
                    .parse()
                    .unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(id),
            },
        )));
    app.rebuild_now_what();
    assert!(
        !app.now_what
            .menu
            .as_ref()
            .unwrap()
            .options
            .iter()
            .any(|row| row.label.contains("Retry finalization"))
    );
}

fn stopped_prd_stage_app(saved: bool) -> App {
    let mut app = stopped_finalization_app(true);
    let result = app.now_what.result.as_mut().unwrap();
    let id = result.id;
    if !saved {
        result.saved = None;
    }
    app.session.snapshot.events.retain(|event| !matches!(&event.content,
        EnvelopePayload::SystemNotice(n) if n.contest_id == Some(id) && n.code.as_str() == "PRD_FINALIZATION_STOPPED"));
    app.session.snapshot.events.push(saved_followups::committed(
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PRD_STAGE_STOPPED".parse().unwrap(),
            text: "PRD acceptance criteria stopped: shared requirements are missing. Exact step inputs and completed sibling replies are saved; later PRD stages remain unfinished.".parse().unwrap(),
            work_id: None, debate_id: None, case_id: None, contest_id: Some(id),
        }),
    ));
    app.rebuild_now_what();
    app
}

#[test]
fn retained_prd_step_menu_keeps_pre_document_inputs_and_explicit_free_quote() {
    for saved in [false, true] {
        let mut app = stopped_prd_stage_app(saved);
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options.len(), 3);
        assert_eq!(menu.options[menu.selected].action, Action::Leave);
        assert_eq!(menu.options[menu.exit].action, Action::Leave);
        assert_eq!(menu.options[0].price.as_deref(), Some("$0"));
        assert!(
            menu.options[0]
                .description
                .contains("no completed work repeats")
        );
        assert!(
            menu.title
                .join(" ")
                .contains("shared requirements are missing")
        );
        if !saved {
            assert!(menu.options[2].label.contains("saved inputs"));
            assert!(menu.options[2].description.contains("No PRD document"));
        }
        for (width, height) in [(80, 24), (120, 36)] {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            menu.render(
                area,
                &mut buffer,
                &squad_tui::theme::Theme::new(ColorTier::NoColor),
                false,
            );
            let text = buffer
                .content
                .chunks(width as usize)
                .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            for visible in ["free model", "paid PRD step quote", "stop", "recommended"] {
                assert!(text.contains(visible), "{visible}: {text}");
            }
        }
        app.now_what_event(&key(KeyCode::Char('r')));
        let Some(Request::FollowupQuote { source, .. }) = app.pending else {
            panic!("Enter must request only a checked free retained-step quote")
        };
        assert!(source.prd_free_roster);
    }
    let mut app = stopped_prd_stage_app(false);
    app.now_what_event(&key(KeyCode::Esc));
    assert!(app.pending.is_none());
    assert!(app.now_what.result.is_some());
}

#[test]
fn retained_prd_step_paid_choice_is_explicit_and_recovered_menu_retires() {
    let mut app = stopped_prd_stage_app(false);
    app.now_what_event(&key(KeyCode::Char('h')));
    assert!(app.picker_requested);
    assert!(app.pending.is_none(), "selection cannot start paid work");
    app.picker_requested = false;
    app.quit = false;
    app.session
        .snapshot
        .models
        .iter_mut()
        .find(|model| model.nick == Actor::Judge)
        .unwrap()
        .pricing = serde_json::json!({"prompt":"0.001","completion":"0.002"});
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(
        menu.options[menu.selected].action,
        Action::Leave,
        "Enter cannot cross the chosen price class"
    );
    app.now_what_event(&key(KeyCode::Char('h')));
    assert!(
        matches!(app.pending.as_ref(), Some(Request::FollowupQuote { source, .. }) if !source.prd_free_roster)
    );
    let id = app.now_what.result.as_ref().unwrap().id;
    app.session
        .snapshot
        .events
        .push(saved_followups::committed(EnvelopePayload::SystemNotice(
            SystemNotice {
                code: "PRD_STAGE_RECOVERED".parse().unwrap(),
                text: "The saved PRD step recovered".parse().unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(id),
            },
        )));
    assert!(!app.failed_prd_finalization());
}

#[test]
fn retained_prd_free_choices_use_current_seat_history_instead_of_other_phases() {
    let mut app = stopped_prd_stage_app(false);
    let id = app.now_what.result.as_ref().unwrap().id;
    app.session.snapshot.models.retain(|model| {
        matches!(&model.nick, Actor::Judge)
            || matches!(&model.nick, Actor::Member(nick) if nick.as_str() == "member0")
    });
    for (index, model) in app.session.snapshot.models.iter_mut().enumerate() {
        model.resolved_slug = format!("fixture/free{index}").parse().unwrap();
    }
    app.session.error_payload = Some(serde_json::from_value(serde_json::json!({
        "code":"JUDGE_INVALID_MODE_OUTPUT","text":"A different earlier phase failed on these models","retryable":false,
        "workId":WorkId::new(),"contestId":id,
        "recovery":{"options":[],"details":{"failedJudgeModels":["fixture/free0","fixture/free1"]}}
    })).unwrap());
    let artifact = |seats: serde_json::Value| {
        saved_followups::committed(EnvelopePayload::ContestArtifact(
        serde_json::from_value(serde_json::json!({"contestId":id,"stepId":StepId::new(),"artifactKind":"bass_ackwards_prd.recovery","sourceRefs":[],"data":{},"body":{"stage":"BUILDING_TREES","seats":seats}})).unwrap()
    ))
    };
    app.session
        .snapshot
        .events
        .push(artifact(serde_json::json!([
            {"target":"member0","failedModels":["fixture/free0"]},
            {"target":"member1","failedModels":["fixture/free1"]}
        ])));
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(
        recovery_row(menu, Action::Rematch).action,
        Action::Rematch,
        "each seat has a different eligible free model; earlier failures cannot exhaust this seat"
    );
    assert!(!menu.unavailable.contains_key(&0));
    app.session
        .snapshot
        .events
        .push(artifact(serde_json::json!([
            {"target":"member0","failedModels":["fixture/free0","fixture/free1"]}
        ])));
    app.rebuild_now_what();
    let menu = app.now_what.menu.as_ref().unwrap();
    assert_eq!(menu.options[menu.selected].action, Action::Leave);
    assert!(menu.unavailable.contains_key(&0));
}

#[test]
fn retained_human_review_restores_original_policy_even_when_every_model_is_exhausted() {
    for (free, empty_roster) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut app = stopped_finalization_app(free);
        let result = app.now_what.result.as_mut().unwrap();
        let id = result.id;
        let source = result.repeat.as_mut().unwrap();
        source.prd_free_roster = free;
        let original = source.clone();
        // A previously considered picker alternative must not replace the frozen source.
        let mut overlay = original.clone();
        overlay.prd_free_roster = !free;
        app.now_what.prd_recovery.source = Some(overlay);
        app.now_what.prd_recovery.rebind_participants = true;
        app.session.snapshot.events.push(saved_followups::committed(
            EnvelopePayload::SystemNotice(SystemNotice {
                code: "PRD_STAGE_STOPPED".parse().unwrap(),
                text: "Human review is unfinished; notes and question are saved"
                    .parse()
                    .unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(id),
            }),
        ));
        let all_models: Vec<_> = app
            .session
            .snapshot
            .models
            .iter()
            .map(|model| model.resolved_slug.to_string())
            .collect();
        app.session.snapshot.events.push(saved_followups::committed(
            EnvelopePayload::ContestArtifact(ContestArtifact {
                kind: Some(ContestKind::BassAckwardsPrd), round: None, actor: None, audience: None,
                contest_id: id, step_id: StepId::new(), work_id: None,
                artifact_kind: "bass_ackwards_prd.recovery".parse().unwrap(),
                source_refs: vec![], data: serde_json::json!({}),
                body: Some(serde_json::json!({"stage":"AWAITING_HUMAN","seats":[],"failedModels":all_models})),
            }),
        ));
        if empty_roster {
            app.session.snapshot.models.clear();
        } else {
            for model in &app.session.snapshot.models {
                app.readiness_admission.checks.insert(
                    model.resolved_slug.to_string(),
                    squad_core::ping::readiness::Check {
                        status: squad_core::ping::readiness::Readiness::NotReady,
                        reason: "All provider seat probes failed".into(),
                        catalog_version: "fixture".into(),
                        checked_at: 1,
                    },
                );
            }
        }
        let bindings = app.session.snapshot.models.clone();
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.selected, 0);
        assert_eq!(
            menu.options[0].label,
            "Restore saved human review (recommended)"
        );
        assert!(!menu.unavailable.contains_key(&0));
        assert_eq!(menu.options[menu.exit].action, Action::Leave);
        assert!(menu.title.join(" ").contains("quote and approval"));
        app.now_what_event(&key(KeyCode::Enter));
        let Some(Request::FollowupStart { source, .. }) = app.pending else {
            panic!("restore must request the exact saved checkpoint without approving any quote");
        };
        assert_eq!(source, original);
        assert_eq!(app.session.snapshot.models, bindings);
        assert!(app.readiness_admission.pending.is_none());
        assert!(!app.picker_requested);
        assert!(app.now_what.confirmation.is_none());
        assert!(app.now_what.quoted_cost.is_none());
        assert!(!app.now_what.prd_recovery.finalization_paid_quote);
    }
}

#[test]
fn review_tie_exhausted_prd_defaults_to_keep_even_with_untried_free_models() {
    for (retained, free) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut app = if retained {
            stopped_prd_stage_app(true)
        } else {
            stopped_finalization_app(free)
        };
        if !free {
            for model in &mut app.session.snapshot.models {
                model.pricing = serde_json::json!({"prompt":"0.001","completion":"0.002"});
            }
        }
        app.now_what
            .result
            .as_mut()
            .unwrap()
            .repeat
            .as_mut()
            .unwrap()
            .prd_free_roster = free;
        let original = app.now_what.result.as_ref().unwrap().repeat.clone();
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(menu.options[menu.selected].action, Action::Leave);
        assert!(
            menu.options[menu.selected]
                .label
                .contains("Keep what exists")
        );
        assert!(menu.options[menu.selected].label.contains("recommended"));
        assert!(
            menu.options
                .iter()
                .any(|row| row.key == 'r' && row.label.contains("Try again"))
        );
        assert!(
            menu.options
                .iter()
                .any(|row| row.key == 'h' && row.label.contains("paid"))
        );
        let models = app.session.snapshot.models.clone();
        app.now_what_event(&key(KeyCode::Enter));
        assert!(app.pending.is_none());
        assert!(!app.picker_requested);
        assert_eq!(app.session.snapshot.models, models);
        assert_eq!(app.now_what.result.as_ref().unwrap().repeat, original);
    }
}

#[test]
fn review_tie_exhausted_prd_counts_recorded_attempts_without_counting_receipt_replays() {
    let mut app = stopped_finalization_app(true);
    let id = app.now_what.result.as_ref().unwrap().id;
    for _ in 0..2 {
        let work = WorkId::new();
        let event=serde_json::from_value::<WorkStateEvent>(serde_json::json!({"workId":work,"triggerEventId":EventId::new(),"target":"judge","contextId":"judge","attempt":2,"status":"failed","contestId":id})).unwrap();
        for _ in 0..2 {
            app.session.snapshot.events.push(saved_followups::committed(
                EnvelopePayload::WorkState(event.clone()),
            ));
        }
    }
    app.rebuild_now_what();
    let title = app.now_what.menu.as_ref().unwrap().title.join(" ");
    assert!(
        title.contains("4 recorded work attempts") && title.contains("2 failed work items"),
        "{title}"
    );
    assert!(
        title.contains("4 model generation attempts per failed seat"),
        "{title}"
    );
}

#[test]
fn review_tie_guided_failed_stage_defaults_to_keep_without_implicit_retry() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
    ] {
        let mut app = app();
        let mut result = plan(kind, LifecycleStatus::Failed);
        saved_followups::attach(&mut app, &mut result);
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(
            menu.options[menu.selected].action,
            Action::Leave,
            "{kind:?}"
        );
        assert!(
            menu.options[menu.selected]
                .label
                .contains("Keep what exists")
        );
        assert!(menu.title.join(" ").contains("recorded work attempts"));
        assert!(
            menu.compact().contains("Try again"),
            "retry must be visible beside Keep"
        );
        app.now_what_event(&key(KeyCode::Enter));
        assert!(app.pending.is_none());
        assert!(!app.picker_requested);
    }
}
