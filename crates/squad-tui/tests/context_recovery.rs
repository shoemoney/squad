#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, recovery};
use std::time::Duration;
fn resolved_models(roster: &[MemberNick], paid: Option<bool>) -> Vec<Model> {
    roster
        .iter()
        .cloned()
        .map(Actor::Member)
        .chain(std::iter::once(Actor::Judge))
        .enumerate()
        .map(|(i, nick)| Model {
            requested_slug: Text::new(format!("fixture/{nick}")).unwrap(),
            resolved_slug: Text::new(format!("fixture/{nick}")).unwrap(),
            roster_order: Some(i as u32),
            nick,
            context_length: 131072,
            pricing: match paid {
                Some(true) => serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
                Some(false) => serde_json::json!({"prompt":"0","completion":"0"}),
                None => serde_json::json!({"prompt":null,"completion":null}),
            },
            resolved_at: "2026-12-04T00:00:00Z".parse().unwrap(),
        })
        .collect()
}
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    // Explicit five-seat paid fixture, matching the computed recovery label.
    // App starts unconfigured; no default roster/pricing is inferred here.
    app.session.snapshot.context.roster = ["alice", "bob", "carol", "dave", "erin"]
        .map(|nick| nick.parse().unwrap())
        .into();
    app.session.snapshot.models = resolved_models(&app.session.snapshot.context.roster, Some(true));
    let mut error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "mistralai/extremely-long-model-name-with-a-version-and-suffix cannot fit its peer ballot. Context 131072 tokens; bound 167664; over by 36592. Bound uses UTF-8 bytes plus framing, not tokenizer counts.",
    );
    error.recovery.as_mut().unwrap().options.insert(
        0,
        RecoveryOption {
            entry_tokens: Some(5888),
            key: "1".into(),
            label: "Shorter plans for all five entrants (5888 tokens, about 2944 words)".into(),
            selected: true,
            action: RecoveryAction::Submit,
            draft: Some("@all @peers $tournament Design a bridge".into()),
        },
    );
    error.recovery.as_mut().unwrap().options[1].key = "2".into();
    error.recovery.as_mut().unwrap().options[1].selected = false;
    app.session.last_error = Some(error.text.to_string());
    app.session.error_payload = Some(error);
    app
}
#[test]
fn decision_at_80_columns_preserves_long_names_options_and_exit() {
    let mut app = app();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let text = terminal
        .backend()
        .buffer()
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
    assert!(text.contains("suffix"));
    assert!(text.contains("> 1. Shorter plans"));
    assert!(text.contains("2. Choose different models"));
    assert!(text.contains("Esc. Cancel"));
    assert!(text.contains("Ctrl+C stop work / quit (draft asks)"));
    insta::assert_snapshot!(text);
}
#[test]
fn models_cancel_navigation_and_default_enter_are_real_actions() {
    let mut cancel = app();
    assert!(recovery::key(
        &mut cancel,
        &KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)
    ));
    assert!(recovery::decision(&cancel).is_none());
    assert!(!cancel.quit && cancel.pending.is_none());
    let mut models = app();
    assert!(recovery::key(
        &mut models,
        &KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE)
    ));
    assert!(models.picker_requested && models.quit);
    let mut nav = app();
    recovery::ensure_decision(&mut nav);
    assert_eq!(
        recovery::decision(&nav)
            .unwrap()
            .options
            .iter()
            .find(|row| row.selected)
            .unwrap()
            .action,
        RecoveryAction::Submit
    );
    // This resolved fixture defaults to review navigation; Models is next.
    recovery::key(&mut nav, &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    recovery::key(&mut nav, &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(nav.picker_requested && nav.quit);
}
#[test]
fn every_prestart_refusal_has_contextual_recovery_and_a_selected_way_forward() {
    use squad_tui::help::{DeadEnd, classify_error};
    for code in [
        ErrorCode::CONTEXT_TOO_LARGE,
        ErrorCode::DAILY_MAX_REACHED,
        ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED,
        ErrorCode::GRILL_PARTICIPANTS_REQUIRED,
        ErrorCode::CENSUS_PARTICIPANTS_REQUIRED,
        ErrorCode::CROSSCHECK_PARTICIPANTS_REQUIRED,
        ErrorCode::SURVEY_PARTICIPANTS_REQUIRED,
        ErrorCode::PROBE_PARTICIPANTS_REQUIRED,
        ErrorCode::MODEL_UNAVAILABLE,
        ErrorCode::COST_UNKNOWN,
        ErrorCode::RATE_LIMITED,
    ] {
        let error = squad_core::router::error(code, "Specific numeric details belong here");
        assert_ne!(classify_error(&error), DeadEnd::Error, "{code:?}");
        let choices = error.recovery.unwrap();
        assert_eq!(choices.options.iter().filter(|o| o.selected).count(), 1);
        assert!(
            choices
                .options
                .iter()
                .any(|o| o.selected && o.action != RecoveryAction::Cancel),
            "{code:?}: {choices:?}"
        );
        assert!(
            choices
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Cancel)
        );
        assert!(
            choices
                .options
                .iter()
                .all(|o| !o.key.is_empty() && !o.label.is_empty())
        );
    }
}

#[test]
fn model_selection_retains_the_draft_and_review_allowance_across_room_restart() {
    use squad_tui::{room_adapter::RoomDraft, widgets::input::EditorAction};
    let mut before = app();
    let raw = "@all @peers $tournament Design a bridge";
    before
        .input
        .apply(EditorAction::Insert(raw.into()))
        .unwrap();
    before.quotes.ids.push(EventId::new());
    recovery::key(
        &mut before,
        &KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE),
    );
    let draft = RoomDraft::capture(&before);
    let mut after = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    after.session.snapshot.context.roster = ["a", "b", "c"].map(|n| n.parse().unwrap()).into();
    after.session.snapshot.models =
        resolved_models(&after.session.snapshot.context.roster, Some(true));
    draft.restore(&mut after);
    assert_eq!(after.input.text(), raw);
    assert_eq!(after.quotes.ids, before.quotes.ids);
    // Tournament input does not consume quote metadata; use the preserved draft
    // on the restored roster and verify it requests a fresh review allowance.
    after.quotes.ids.clear();
    after.refresh_preview();
    after.submit();
    let Some(Request::UserMessage { input, .. }) = after.pending else {
        panic!("restored draft did not submit");
    };
    assert_eq!(input.tournament_entry_tokens, Some(8192));
}

#[test]
fn an_explicit_models_command_is_not_reopened_as_a_draft() {
    use squad_tui::{room_adapter::RoomDraft, widgets::input::EditorAction};
    let mut before = app();
    before
        .input
        .apply(EditorAction::Insert("/models".into()))
        .unwrap();
    let draft = RoomDraft::capture(&before);
    let mut after = app();
    draft.restore(&mut after);
    assert!(after.input.text().is_empty());
}

#[test]
fn help_can_open_and_return_to_the_refusal_decision() {
    use crossterm::event::Event;
    let mut app = app();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.help.is_some());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let text = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(!text.contains("Request cannot start as configured"));
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.help.is_none());
    assert!(recovery::decision(&app).is_some());
}

#[test]
fn rejected_debate_planning_with_a_contest_id_still_gets_a_decision() {
    let mut app = app();
    let error = app.session.error_payload.as_mut().unwrap();
    error.contest_id = Some(ContestId::new());
    assert!(recovery::decision(&app).is_none());
    app.session
        .error_payload
        .as_mut()
        .unwrap()
        .recovery
        .as_mut()
        .unwrap()
        .details = serde_json::json!({"preStart":true});
    assert!(recovery::decision(&app).is_some());
}

#[test]
fn guided_refusal_uses_shared_choices_and_cancel_keeps_original_material() {
    use squad_tui::guided::{Door, Screen};
    for edit in [false, true] {
        let mut app = app();
        app.session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .options
            .push(RecoveryOption {
                entry_tokens: None,
                key: "e".into(),
                label: "Edit the question".into(),
                selected: false,
                action: RecoveryAction::Edit,
                draft: None,
            });
        app.guided.admission_origin = Some((
            Door::Build,
            "$tournament".into(),
            "ORIGINAL_GUIDED_MATERIAL".into(),
            "@all".into(),
        ));
        app.input
            .apply(squad_tui::widgets::input::EditorAction::Insert(
                "@all $tournament GENERATED_COMMAND".into(),
            ))
            .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(text.contains("Ways forward"));
        assert!(text.contains("Cancel"));
        let decision = app
            .session
            .error_payload
            .as_ref()
            .unwrap()
            .recovery
            .as_ref()
            .unwrap();
        let key = if edit {
            KeyCode::Char(
                decision
                    .options
                    .iter()
                    .find(|o| o.action == RecoveryAction::Edit)
                    .unwrap()
                    .key
                    .chars()
                    .next()
                    .unwrap(),
            )
        } else {
            KeyCode::Esc
        };
        assert!(recovery::key(
            &mut app,
            &KeyEvent::new(key, KeyModifiers::NONE)
        ));
        assert_eq!(app.input.text(), "ORIGINAL_GUIDED_MATERIAL");
        assert!(app.pending.is_none());
        assert!(app.session.error_payload.is_none());
        if edit {
            assert_eq!(
                app.guided.screen,
                Some(Screen::Input(Door::Build, "$tournament".into()))
            );
        } else {
            assert_eq!(app.guided.screen, Some(Screen::Modes(Door::Build)));
        }
    }
}

#[test]
fn palette_is_visible_above_a_guided_refusal_and_closes_back_to_choices() {
    use crossterm::event::Event;
    let mut app = app();
    app.guided.admission_origin = Some((
        squad_tui::guided::Door::Build,
        "$tournament".into(),
        "KEEP_MATERIAL".into(),
        "@all".into(),
    ));
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
        Duration::ZERO,
    );
    assert!(app.palette.is_some());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
        .unwrap();
    let text = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(
        text.contains("Commands") && text.contains("Filter:"),
        "{text}"
    );
    assert!(
        !text.contains("Request cannot start as configured"),
        "refusal must not cover palette"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(app.palette.is_none());
    assert!(recovery::decision(&app).is_some());
    assert!(
        app.guided
            .admission_origin
            .as_ref()
            .unwrap()
            .2
            .contains("KEEP_MATERIAL")
    );
}

#[test]
fn command_and_member_completion_leave_refusal_with_material_and_draft_intact() {
    use crossterm::event::Event;
    for marker in ['$', '@'] {
        let mut app = app();
        app.session.snapshot.context.roster =
            vec!["member0".parse().unwrap(), "member1".parse().unwrap()];
        app.session.snapshot.models =
            resolved_models(&app.session.snapshot.context.roster, Some(true));
        app.guided.admission_origin = Some((
            squad_tui::guided::Door::Build,
            "$tournament".into(),
            "KEEP_MATERIAL\nwith Unicode e\u{301}".into(),
            "@all".into(),
        ));
        app.input
            .apply(squad_tui::widgets::input::EditorAction::Insert(
                "@all $tournament GENERATED_DRAFT".into(),
            ))
            .unwrap();
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(marker), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(app.session.error_payload.is_none());
        assert!(app.guided.screen.is_none());
        assert!(app.pending.is_none());
        assert!(
            app.input
                .text()
                .contains("KEEP_MATERIAL\nwith Unicode e\u{301}")
        );
        assert!(app.completion_open, "{marker}: {}", app.input.text());
        if marker == '$' {
            assert!(app.input.text().starts_with("@all $ "));
        } else {
            assert!(app.input.text().starts_with("@ $tournament "));
        }
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(!text.contains("Request cannot start as configured"));
        app.input
            .apply(squad_tui::widgets::input::EditorAction::HistoryPrevious)
            .unwrap();
        assert_eq!(app.input.text(), "@all $tournament GENERATED_DRAFT");
    }
}

#[test]
fn keyboard_contract_refusal_menu_owns_focus_and_back_keys() {
    use crossterm::event::Event;
    for code in [
        KeyCode::Esc,
        KeyCode::Char('q'),
        KeyCode::Char('c'),
        KeyCode::Char('?'),
        KeyCode::F(1),
    ] {
        let mut a = app();
        recovery::ensure_decision(&mut a);
        assert!(!a.composer_active());
        let selected = recovery::decision(&a)
            .unwrap()
            .options
            .iter()
            .position(|o| o.selected);
        let modifiers = if code == KeyCode::Char('c') {
            KeyModifiers::CONTROL
        } else {
            KeyModifiers::NONE
        };
        a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
        match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                assert!(recovery::decision(&a).is_none());
                assert!(a.composer_active() && !a.quit);
            }
            KeyCode::Char('c') => assert!(a.quit),
            _ => {
                assert!(a.help.is_some() && !a.quit);
                a.handle(
                    Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
                    Duration::ZERO,
                );
                assert!(a.help.is_none());
                assert!(!a.composer_active());
                assert_eq!(
                    recovery::decision(&a)
                        .unwrap()
                        .options
                        .iter()
                        .position(|o| o.selected),
                    selected
                );
            }
        }
    }
}

#[test]
fn explicit_palette_insert_leaves_the_refusal_owner() {
    let mut a = app();
    let entry = squad_tui::palette::Palette::from_app(&a)
        .entries
        .into_iter()
        .find(|e| e.effect == squad_tui::palette::Effect::Insert("@all $forge ".into()))
        .unwrap();
    a.run_palette_entry(&entry, Duration::ZERO).unwrap();
    assert_eq!(a.input.text(), "@all $forge ");
    assert!(recovery::decision(&a).is_none());
    assert!(a.composer_active());
    assert!(a.pending.is_none());
}

#[test]
fn guided_escape_recovery_is_dismissed_in_one_press() {
    let mut app = app();
    app.guided.admission_origin = Some((
        squad_tui::guided::Door::Build,
        "$tournament".into(),
        "Keep material".into(),
        "@all".into(),
    ));
    app.handle(
        crossterm::event::Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(recovery::decision(&app).is_none());
    assert_eq!(
        app.guided.screen,
        Some(squad_tui::guided::Screen::Modes(
            squad_tui::guided::Door::Build
        ))
    );
    assert!(!app.quit && app.pending.is_none());
}
#[test]
fn empty_recovery_controls_get_a_safe_usable_exit_without_panicking() {
    let mut app = app();
    app.session
        .error_payload
        .as_mut()
        .unwrap()
        .recovery
        .as_mut()
        .unwrap()
        .options
        .clear();
    app.guided.admission_origin = Some((
        squad_tui::guided::Door::Build,
        "$tournament".into(),
        "Keep material".into(),
        "@all".into(),
    ));
    app.handle(
        crossterm::event::Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(recovery::decision(&app).is_none());
    assert!(!app.quit && app.pending.is_none());
}

#[test]
fn shared_verified_free_entry_repair_preserves_intended_auto_confirmation() {
    for (width, height) in [(80, 24), (120, 36)] {
        let mut app = app();
        app.session.snapshot.context.roster = ["a", "b", "c"].map(|n| n.parse().unwrap()).into();
        app.session.snapshot.models =
            resolved_models(&app.session.snapshot.context.roster, Some(false));
        app.guided.enabled = true;
        app.guided.admission_origin = Some((
            squad_tui::guided::Door::Build,
            "$tournament".into(),
            "Design a bridge".into(),
            "@all @peers".into(),
        ));
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        app.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let Some(Request::UserMessage {
            input,
            preconfirmed,
            ..
        }) = app.pending
        else {
            panic!("guided recovery must submit its checked plan")
        };
        assert_eq!(input.tournament_entry_tokens, Some(5888));
        assert!(
            preconfirmed,
            "the priced recovery choice must not open another cancellation default"
        );
    }
}

#[test]
fn every_unscoped_refusal_has_an_enabled_preselected_forward_action() {
    for code in squad_tui::help::recovery::ERRORS {
        let mut a = app();
        a.session.error_payload = Some(squad_core::router::error(*code, "Fixture refusal"));
        recovery::ensure_decision(&mut a);
        let decision = recovery::decision(&a).unwrap();
        let selected: Vec<_> = decision
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| option.selected)
            .collect();
        assert_eq!(selected.len(), 1, "{code:?}");
        let (index, option) = selected[0];
        assert_ne!(
            option.action,
            RecoveryAction::Cancel,
            "{code:?}: {decision:?}"
        );
        assert!(
            decision.details["disabled"]
                .get(index.to_string())
                .is_none(),
            "{code:?}: {decision:?}"
        );
    }
}

#[test]
fn model_repair_carries_the_refused_context_requirement_across_restart() {
    let mut a = app();
    let mut error =
        squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, "Material does not fit");
    error.recovery.as_mut().unwrap().details["contextFailures"] = serde_json::json!([
        {"requiredUpperBound":200000}, {"requiredUpperBound":250000}
    ]);
    a.session.error_payload = Some(error);
    recovery::key(&mut a, &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(a.picker_requested);
    let draft = squad_tui::room_adapter::RoomDraft::capture(&a);
    assert_eq!(draft.minimum_model_context, Some(250000));
}

#[test]
fn repaired_roster_review_preselects_confirm_and_enter_submits_the_displayed_plan() {
    let mut a = app();
    a.session.dismiss_error();
    a.recovery_min_context = Some(200000);
    a.recovery_review = true;
    let plan_id = PlanId::new();
    a.session
        .snapshot
        .preflights
        .push(PendingPreflight::Debate(DebatePreflight {
            judge_only: false,
            debate_id: ContestId::new(),
            plan_id,
            expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 1.,
                reserved_usd: 2.,
                remaining_usd: 10.,
                model_calls: 2,
            },
            judge_model: None,
            warning: None,
            confirmation_required: true,
            debaters: [Nick::new("alice").unwrap(), Nick::new("bob").unwrap()],
            rounds: 1,
            judge_requested: false,
            opening_round_required: false,
        }));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(
        text.contains("▶ [Enter/Y: Run (recommended)]")
            && human_price::contains(&text, "reserve $2.00"),
        "{text}"
    );
    a.handle(
        crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(matches!(a.pending, Some(Request::DebateConfirm { plan_id: id, .. }) if id == plan_id));
    assert!(a.recovery_min_context.is_none());
    assert!(!a.recovery_review);
}

fn checked_followup_for_review(request_id: EventId, mode: FollowupMode) -> Request {
    Request::FollowupStart {
        request_id,
        source: SavedFollowup {
            mode,
            question: EventId::new(),
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
            leader: Some("a".parse().unwrap()),
            summary: true,
            prd_staged: mode == FollowupMode::Prd,
            prd_free_roster: false,
        },
    }
}

fn paid_confirmation_for_review(request_id: EventId, kind: ContestKind) -> (RequestResult, PlanId) {
    let plan_id = PlanId::new();
    (
        RequestResult::PendingConfirmation {
            request_id,
            cursor: Cursor::new(1).unwrap(),
            preflight: PendingPreflight::Contest(ContestPreflight {
                contest_id: ContestId::new(),
                kind,
                plan_id,
                expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
                estimate: DebateEstimate {
                    estimated_usd: 1.,
                    reserved_usd: 2.,
                    remaining_usd: 10.,
                    model_calls: 9,
                },
                participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
                confirmation_required: true,
                warning: None,
                settings: serde_json::json!({}),
            }),
        },
        plan_id,
    )
}

#[test]
fn matching_checked_paid_prd_confirmation_preselects_approve_and_enter_confirms() {
    let mut a = app();
    a.session.dismiss_error();
    let request_id = EventId::new();
    a.now_what.pending_request = Some(checked_followup_for_review(request_id, FollowupMode::Prd));
    let (result, plan_id) = paid_confirmation_for_review(request_id, ContestKind::BassAckwardsPrd);
    a.acknowledge(result);
    assert!(a.recovery_review);
    assert!(
        a.pending.is_none(),
        "review must not dispatch paid work automatically"
    );
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
        .unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(
        text.contains("[Enter/Y: Run (recommended)]")
            && human_price::contains(&text, "reserve $2.00"),
        "{text}"
    );
    a.handle(
        crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        matches!(a.pending, Some(Request::ContestConfirm { plan_id: id, .. }) if id == plan_id)
    );
    assert!(!a.recovery_review);
}

#[test]
fn unrelated_stale_and_native_direct_confirmations_keep_enter_to_cancel() {
    for case in [
        "stale_request",
        "different_mode",
        "different_contest",
        "native_direct",
    ] {
        let mut a = app();
        // This cancellation fixture explicitly has no automatic run allowance.
        a.confirmation_limit_usd = 0.0;
        a.session.dismiss_error();
        let request_id = EventId::new();
        let kind = if case == "different_contest" {
            ContestKind::Forge
        } else {
            ContestKind::BassAckwardsPrd
        };
        if case != "native_direct" {
            a.now_what.pending_request = Some(checked_followup_for_review(
                if case == "stale_request" {
                    EventId::new()
                } else {
                    request_id
                },
                if case == "different_mode" {
                    FollowupMode::Forge
                } else {
                    FollowupMode::Prd
                },
            ));
        }
        // A stale or differently typed PRD response must clear a prior review.
        a.recovery_review = matches!(case, "stale_request" | "different_contest");
        let (result, plan_id) = paid_confirmation_for_review(request_id, kind);
        a.acknowledge(result);
        assert!(!a.recovery_review, "{case}");
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::ContestCancel { plan_id: id, .. }) if id == plan_id),
            "{case}"
        );
    }
}

#[test]
fn rejected_checked_prd_never_arms_or_leaks_the_confirmation_default() {
    for prior_review in [false, true] {
        let mut a = app();
        a.session.dismiss_error();
        let request_id = EventId::new();
        a.now_what.pending_request =
            Some(checked_followup_for_review(request_id, FollowupMode::Prd));
        a.recovery_review = prior_review;
        a.acknowledge(RequestResult::Rejected {
            request_id,
            error: squad_core::router::error(
                ErrorCode::DAILY_MAX_REACHED,
                "Checked PRD no longer fits",
            ),
        });
        assert!(!a.recovery_review);
        assert!(a.pending.is_none());
    }
}

#[test]
fn missing_source_edit_opens_a_fresh_mode_brief_without_submitting_work() {
    let mut a = app();
    let mut error =
        squad_core::router::error(ErrorCode::INVALID_REFERENCE, "Saved plan is unavailable");
    error.recovery = Some(RecoveryDecision {
        options: vec![RecoveryOption {
            entry_tokens: None,
            key: "e".into(),
            label: "Edit a fresh brief".into(),
            selected: true,
            action: RecoveryAction::Edit,
            draft: Some(FollowupMode::Prd.editor_prefix().into()),
        }],
        details: serde_json::json!({"savedFollowup":true}),
    });
    a.session.error_payload = Some(error);
    a.quotes.ids.push(EventId::new());
    assert!(recovery::key(
        &mut a,
        &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
    ));
    assert_eq!(a.input.text(), "@all $bass_ackwards_prd ");
    assert!(a.quotes.ids.is_empty());
    assert!(a.focus_input && a.pending.is_none());
    assert!(a.session.error_payload.is_none() && a.now_what.menu.is_none());
}

#[test]
fn exhausted_model_scan_can_return_to_an_editable_retained_brief() {
    use squad_tui::{now_what::ResultPlan, room_adapter::RoomDraft, session::LifecycleStatus};
    let mut before = app();
    before.recovery_review = true;
    before.now_what.blocked_action = Some(squad_tui::now_what::Action::Prd);
    before.now_what.result = Some(ResultPlan {
        chain: None,
        repeat: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Build a bounded queue".into(),
        rematch_prompt: String::new(),
        rematch_command: None,
        plan: Some("Authenticate every submission".into()),
        action: None,
        champion: None,
        members: vec![],
        saved: None,
        root: None,
        findings: Some("Reject overload".into()),
        status: LifecycleStatus::Complete,
        error: None,
        can_save: false,
    });
    let mut draft = RoomDraft::capture(&before);
    draft.edit_after_cancelled_model_repair();
    let mut after = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    draft.restore(&mut after);
    for text in [
        "@all Build a bounded queue",
        "Authenticate every submission",
        "Reject overload",
    ] {
        assert!(after.input.text().contains(text));
    }
    assert!(after.focus_input && !after.recovery_review && after.pending.is_none());
}

#[test]
fn fitting_budget_alternative_never_claims_all_funds_are_exhausted() {
    for width in [80, 160] {
        let mut app = app();
        app.session.snapshot.context.roster = ["alice", "bob", "carol"]
            .into_iter()
            .map(|n| n.parse().unwrap())
            .collect();
        app.session.snapshot.models =
            resolved_models(&app.session.snapshot.context.roster, Some(true));
        let mut error = squad_core::router::error(
            ErrorCode::DAILY_MAX_REACHED,
            "Selected maximum $4.85; $4.37 remains of today's $5.00 limit.",
        );
        error.recovery.as_mut().unwrap().options.insert(
            0,
            RecoveryOption {
                key: "1".into(),
                label: "Run with three members (maximum $2.67)".into(),
                selected: true,
                action: RecoveryAction::Submit,
                entry_tokens: None,
                draft: Some("@all $blow_it_up Review a synthetic bridge plan".into()),
            },
        );
        for row in error.recovery.as_mut().unwrap().options.iter_mut().skip(1) {
            row.selected = false;
        }
        app.session.error_payload = Some(error);
        let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            text.contains("The selected step cannot fit the available session funds."),
            "{text}"
        );
        assert!(!text.contains("budget is exhausted"), "{text}");
        assert!(
            human_price::contains(&text, "$4.37") && human_price::contains(&text, "$2.67"),
            "{text}"
        );
        assert!(recovery::key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE)
        ));
        assert!(app.pending.is_some(), "{:?}", app.notice);
    }
}

#[test]
fn unavailable_context_reason_is_complete_via_page_reading_without_losing_actions() {
    for width in [80, 160] {
        let mut app = app();
        let reason = "judge (fixture/small-window) has insufficient context: the checked request needs up to 332044 tokens; the model allows 256000 tokens. END OF REASON";
        let mut options = vec![];
        for i in 0..6 {
            options.push(serde_json::json!({
                "key":if i == 5 {"q".to_owned()} else {(i+1).to_string()},
                "label":if i==2 {format!("Run without alice — unavailable: {reason}")} else {format!("Choice {}",i+1)},
                "action":if i==5 {"cancel"} else {"edit"}, "selected":i==0
            }));
        }
        app.session.error_payload = Some(
            serde_json::from_value(serde_json::json!({
                "code":"CONTEXT_TOO_LARGE","text":"A synthetic context refusal.","retryable":false,
                "recovery":{"options":options,"details":{"preStart":true,"disabled":{"2":reason}}}
            }))
            .unwrap(),
        );
        let mut seen = String::new();
        let mut terminal = Terminal::new(TestBackend::new(width, 24)).unwrap();
        for _ in 0..10 {
            terminal
                .draw(|f| squad_tui::ui::render(&mut app, f, Duration::ZERO))
                .unwrap();
            let text = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(
                text.contains("Ctrl+C stop work / quit (draft asks)"),
                "{text}"
            );
            seen.push_str(&text);
            recovery::key(
                &mut app,
                &KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
            );
        }
        for expected in ["fixture/small-window", "332044", "256000", "END OF REASON"] {
            assert!(seen.contains(expected), "missing {expected}: {seen}");
        }
        assert!(!seen.contains("u…"));
        let original = recovery::decision(&app).unwrap().options.clone();
        recovery::key(&mut app, &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        recovery::key(&mut app, &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        assert!(recovery::decision(&app).unwrap().options[2].selected);
        recovery::key(&mut app, &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app.pending.is_none());
        assert_eq!(
            recovery::decision(&app).unwrap().options.len(),
            original.len()
        );
        recovery::key(&mut app, &KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(recovery::decision(&app).is_none());
    }
}

#[test]
fn guided_shorter_entry_repair_preserves_paid_chain_review_and_free_auto_confirmation() {
    for (width, height) in [(80, 24), (120, 36)] {
        for paid in [Some(true), Some(false), None] {
            let mut app = app();
            app.guided.enabled = true;
            app.guided.admission_origin = Some((
                squad_tui::guided::Door::Build,
                "$tournament".into(),
                "Design a bridge".into(),
                "@all @peers".into(),
            ));
            app.session.snapshot.context.roster = (0..5)
                .map(|i| format!("member{i}").parse().unwrap())
                .collect();
            app.session.snapshot.models =
                resolved_models(&app.session.snapshot.context.roster, paid);
            recovery::ensure_decision(&mut app);
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
                .unwrap();
            if paid.is_none() {
                let decision = recovery::decision(&app).unwrap();
                assert!(
                    decision
                        .options
                        .iter()
                        .any(|o| o.selected && o.action == RecoveryAction::Cancel)
                );
                recovery::key(&mut app, &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                assert!(
                    app.pending.is_none(),
                    "unknown entrant/judge prices must keep Enter safe"
                );
                continue;
            }
            assert!(recovery::key(
                &mut app,
                &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
            ));
            let Some(Request::UserMessage {
                input,
                parsed: ParsedInput::Tournament { .. },
                preconfirmed,
            }) = app.pending
            else {
                panic!("computed entry repair must queue the same tournament")
            };
            assert_eq!(input.tournament_entry_tokens, Some(5888));
            if let Some(paid) = paid {
                assert_eq!(
                    preconfirmed, !paid,
                    "repairing context cannot approve the unpaid whole-chain forecast; free repair retains its existing Enter-only path"
                );
            } else {
                assert!(
                    !preconfirmed,
                    "unknown published prices cannot be treated as free or bypass the whole-chain forecast"
                );
            }
            assert!(input.text.as_str().contains("Design a bridge"));
        }
    }
}

#[test]
fn recovery_help_owns_retained_transcript_focus() {
    use squad_tui::help::HelpContext;
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.guided.screen = None;
        a.viewport_size = size.into();
        a.focus_input = false;
        a.composed.verdict_expanded = true;
        assert!(recovery::decision(&a).is_some());
        assert_eq!(
            a.help_context(),
            HelpContext::Error,
            "retained transcript owns recovery fallback at {size:?}"
        );
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let help = a.help.as_ref().unwrap();
        assert_eq!(help.context, HelpContext::Error);
        assert_eq!(help.display_context(), HelpContext::Error);
        assert!(help.notice.as_deref().unwrap().contains("Shorter plans"));
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(screen.contains(squad_tui::help::topic(HelpContext::Error).title));
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(a.help.is_none() && recovery::decision(&a).is_some());
        assert!(!a.focus_input && a.pending.is_none());
    }
}

#[test]
fn admission_row2_changed_saved_stage_above_threshold_requires_labelled_approval() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app();
        a.guided.screen = None;
        a.session.dismiss_error();
        a.confirmation_limit_usd = 2.0;
        let id = EventId::new();
        a.now_what.pending_request = Some(checked_followup_for_review(id, FollowupMode::Prd));
        let (mut result, expected) = paid_confirmation_for_review(id, ContestKind::BassAckwardsPrd);
        let RequestResult::PendingConfirmation {
            ref mut preflight, ..
        } = result
        else {
            unreachable!()
        };
        let PendingPreflight::Contest(plan) = preflight else {
            unreachable!()
        };
        plan.estimate = DebateEstimate {
            estimated_usd: 4.68,
            reserved_usd: 10.38,
            remaining_usd: 150.,
            model_calls: 9,
        };
        a.acknowledge(result);
        assert!(a.recovery_review);
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        a.input_frame_shown();
        let visible = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            human_price::contains(&visible, "$4.68")
                && human_price::contains(&visible, "$10.38")
                && human_price::contains(&visible, "$150.00"),
            "{visible}"
        );
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending,Some(Request::ContestCancel{plan_id,..}) if plan_id==expected),
            "{size:?}: {:?}",
            a.pending
        );
    }
}

#[test]
fn admission_row6_recovery_submit_quote_above_threshold_does_not_approve_on_enter() {
    let mut breaches = Vec::new();
    for size in [(80, 24), (120, 36)] {
        let mut a = quoted_recovery_submit_app();
        a.attach_input();
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        a.input_frame_shown();
        let visible = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            visible.contains("$0.500000") && visible.contains("$150.000000"),
            "{visible}"
        );
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        if matches!(
            a.pending,
            Some(Request::FollowupApprove { .. } | Request::FollowupStart { .. })
        ) {
            breaches.push(format!(
                "Enter approved above threshold at {size:?}: {:?}",
                a.pending
            ));
        }
    }
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}

fn quoted_recovery_submit_app() -> App {
    let mut a = app();
    a.guided.screen = None;
    a.confirmation_limit_usd = 0.01;
    let Request::FollowupStart { source, .. } =
        checked_followup_for_review(EventId::new(), FollowupMode::Prd)
    else {
        unreachable!()
    };
    let authority=FollowupQuoteAuthority{quote_request_id:EventId::new(),fingerprint:"ab".repeat(32),disclosure:Some("Quoted expected $0.500000; upper bound $1.000000; remaining $150.000000. Choose paid approval explicitly.".into())};
    let mut error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "A saved stage has a quoted repair",
    );
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "y".into(),
                label: "Run quoted repair for $0.500000".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: Some(serde_json::to_string(&source).unwrap()),
                entry_tokens: None,
            },
            RecoveryOption {
                key: "q".into(),
                label: "Leave".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: serde_json::json!({"stageQuoteApprovals":{"y":authority}}),
    });
    a.session.error_payload = Some(error);
    a
}

#[test]
fn recovery_quote_first_enter_cannot_cross_an_undrawn_receipt() {
    for size in [(80, 24), (120, 36)] {
        let mut a = quoted_recovery_submit_app();
        a.attach_input();
        let failure = a.session.error_payload.take().unwrap();
        a.session.dismiss_error();
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
            .unwrap();
        a.input_frame_shown();
        a.session.error_payload = Some(failure);
        a.handle(
            crossterm::event::Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            !matches!(
                a.pending,
                Some(Request::FollowupApprove { .. } | Request::FollowupStart { .. })
            ),
            "undrawn recovery receipt accepted first Enter at {size:?}: {:?}",
            a.pending
        );
    }
}

#[test]
fn recovery_quote_shortcuts_require_the_exact_selected_receipt_draw() {
    let mut breaches = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for shortcut in ['1', '2', 'y'] {
            let mut a = quoted_recovery_submit_app();
            a.attach_input();
            let mut failure = a.session.error_payload.take().unwrap();
            let recovery = failure.recovery.as_mut().unwrap();
            recovery.options[0].key = shortcut.to_string();
            let authority = recovery.details["stageQuoteApprovals"]["y"].clone();
            recovery.details["stageQuoteApprovals"] =
                serde_json::json!({shortcut.to_string():authority});
            a.session.dismiss_error();
            let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
                .unwrap();
            a.input_frame_shown();
            a.session.error_payload = Some(failure);
            a.handle(
                crossterm::event::Event::Key(KeyEvent::new(
                    KeyCode::Char(shortcut),
                    KeyModifiers::NONE,
                )),
                Duration::ZERO,
            );
            if a.pending.is_some() {
                breaches.push(format!("undrawn receipt accepted {shortcut} at {size:?}"));
                continue;
            }
            terminal
                .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
                .unwrap();
            a.input_frame_shown();
            a.handle(
                crossterm::event::Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(a.pending.is_none(), "Escape queued work at {size:?}");
            assert!(
                recovery::decision(&a).is_none(),
                "Escape did not leave at {size:?}"
            );
        }
    }
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}

#[test]
fn changed_recovery_authority_invalidates_the_previous_receipt_frame() {
    let mut breaches = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for code in [KeyCode::Enter, KeyCode::Char('y')] {
            let mut a = quoted_recovery_submit_app();
            a.attach_input();
            let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
            terminal
                .draw(|f| squad_tui::ui::render(&mut a, f, Duration::ZERO))
                .unwrap();
            a.input_frame_shown();
            a.session
                .error_payload
                .as_mut()
                .unwrap()
                .recovery
                .as_mut()
                .unwrap()
                .details["stageQuoteApprovals"]["y"]["fingerprint"] =
                serde_json::json!("cd".repeat(32));
            a.handle(
                crossterm::event::Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            if a.pending.is_some() {
                breaches.push(format!(
                    "old frame approved changed authority with {code:?} at {size:?}"
                ));
            }
        }
    }
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}
