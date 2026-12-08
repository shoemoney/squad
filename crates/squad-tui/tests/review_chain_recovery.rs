#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_core::ping::readiness::{Check, Readiness, VERSION};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};
use std::time::Duration;

fn fixture(dir: &std::path::Path) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.configure_guidance(dir, None);
    app.session.snapshot.context.roster = ["bad", "a", "b"].map(|n| n.parse().unwrap()).into();
    app.session.snapshot.models = ["bad", "a", "b"].map(|n| serde_json::from_value(serde_json::json!({"nick":n,"requestedSlug":format!("fixture/{n}"),"resolvedSlug":format!("fixture/{n}"),"contextLength":1000000,"pricing":{"prompt":"0","completion":"0"},"resolvedAt":"2026-12-01T00:00:00Z"})).unwrap()).into();
    app.session.snapshot.models.push(
        serde_json::from_value(serde_json::json!({
            "nick":"judge", "requestedSlug":"fixture/judge", "resolvedSlug":"fixture/judge",
            "contextLength":1000000, "pricing":{"prompt":"0","completion":"0"},
            "resolvedAt":"2026-12-01T00:00:00Z"
        }))
        .unwrap(),
    );
    app.readiness_admission.checks.insert(
        "fixture/bad".into(),
        Check {
            status: Readiness::NotReady,
            reason: "Invalid ballot".into(),
            catalog_version: VERSION.into(),
            checked_at: 1,
        },
    );
    let path = dir.join("plan.md");
    std::fs::write(&path, "Bounded queue").unwrap();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Design a queue".into(),
        rematch_prompt: "Design a queue".into(),
        rematch_command: None,
        plan: Some("Bounded queue".into()),
        action: None,
        champion: Some("bad".into()),
        members: vec!["bad".into(), "a".into(), "b".into()],
        saved: Some(SavedResult {
            path: path.clone(),
            markdown: "Bounded queue".into(),
            acknowledgement: "saved".into(),
        }),
        root: Some(path),
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn prepare_recovery(app: &mut App, mode: FollowupMode) -> SavedFollowup {
    let source = SavedFollowup {
        mode,
        question: EventId::new(),
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: ["bad", "a", "b"].map(|n| n.parse().unwrap()).into(),
        leader: Some("bad".parse().unwrap()),
        summary: true,
        prd_staged: false,
        prd_free_roster: false,
    };
    app.now_what.blocked_action = Some(if mode == FollowupMode::Patch {
        Action::Patch
    } else {
        Action::Prd
    });
    let mut error =
        squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, "Use the checked summary");
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "1".into(),
                label: "Use summary".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: Some(serde_json::to_string(&source).unwrap()),
                entry_tokens: None,
            },
            RecoveryOption {
                key: "q".into(),
                label: "Back".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: serde_json::json!({"savedFollowup":true,"preStart":true}),
    });
    app.session.error_payload = Some(error);
    source
}
fn recover(app: &mut App, mode: FollowupMode) {
    prepare_recovery(app, mode);
    // Review10 row1: Patch resolves to ordinary reply work with no priced
    // confirmation gate. Its printed key is the explicit choice; PRD Enter
    // only navigates to readiness and its subsequent priced stage review.
    press(
        app,
        if mode == FollowupMode::Patch {
            KeyCode::Char('1')
        } else {
            KeyCode::Enter
        },
    );
}
#[test]
fn saved_recovery_uses_shared_readiness_and_tracks_patch_reply() {
    for mode in [FollowupMode::Patch, FollowupMode::Prd] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = fixture(dir.path());
        recover(&mut app, mode);
        assert!(app.pending.is_none(), "recovery must pass readiness");
        assert!(app.readiness_admission.pending.is_some());
        press(&mut app, KeyCode::Char('r'));
        let Some(Request::FollowupStart { request_id, .. }) = app.pending else {
            panic!("run anyway submits")
        };
        assert!(app.awaiting_ack, "shared queue owns acknowledgement state");
        if mode == FollowupMode::Patch {
            assert_eq!(
                app.now_what.pending_reply,
                Some((request_id.to_string().parse().unwrap(), request_id))
            );
        }
    }
}
#[test]
fn cancelled_readiness_clears_durable_followup_and_restores_result_choices() {
    for cancel in [
        KeyCode::Esc,
        KeyCode::Char('q'),
        KeyCode::Char('c'),
        KeyCode::Enter,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = fixture(dir.path());
        let original = app.now_what.result.as_ref().unwrap().id;
        recover(&mut app, FollowupMode::Patch);
        app.readiness_admission.selected = 2;
        press(&mut app, cancel);
        assert!(app.pending.is_none());
        assert!(app.now_what.lineage.is_none());
        assert!(app.now_what.pending_reply.is_none());
        assert!(app.now_what.pending_request.is_none());
        assert!(
            app.now_what.menu.is_some(),
            "cancel returns to labelled result choices"
        );
        assert_eq!(app.now_what.result.as_ref().unwrap().id, original);
        let mut resumed = fixture(dir.path());
        resumed.configure_plan_chains(dir.path());
        assert!(resumed.now_what.pending_request.is_none());
        assert!(resumed.now_what.pending_reply.is_none());
        assert!(resumed.now_what.lineage.is_none());
    }
}

fn draw(app: &mut App, size: (u16, u16)) -> String {
    app.expire(Duration::ZERO);
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(size.0 as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn set_paid_room(app: &mut App) {
    for model in &mut app.session.snapshot.models {
        model.pricing = serde_json::json!({"prompt":"0.000001","completion":"0.000001"});
    }
}
fn selected(app: &App) -> &RecoveryOption {
    app.session
        .error_payload
        .as_ref()
        .unwrap()
        .recovery
        .as_ref()
        .unwrap()
        .options
        .iter()
        .find(|option| option.selected)
        .unwrap()
}
fn saved_recipe_navigation(size: (u16, u16), paid: bool, attached: bool) {
    let mode = FollowupMode::Prd;
    let dir = tempfile::tempdir().unwrap();
    let mut app = fixture(dir.path());
    app.handle(Event::Resize(size.0, size.1), Duration::ZERO);
    if paid {
        set_paid_room(&mut app);
    }
    let source = prepare_recovery(&mut app, mode);
    if attached {
        app.session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details["stageQuoteApprovals"] = serde_json::json!({"1": FollowupQuoteAuthority {
            tournament: None,
            quote_request_id: EventId::new(), fingerprint: "ab".repeat(32), disclosure: None,
        }});
    }
    let before = draw(&mut app, size);
    assert_eq!(selected(&app).action, RecoveryAction::Submit, "{before}");
    assert!(before.contains("Use summary (recommended)"), "{before}");
    assert!(before.contains("Back"), "{before}");
    assert!(before.contains("Enter"), "{before}");
    // No quote authority is needed to navigate to the normal readiness /
    // quote process. It must never turn navigation into financial approval.
    assert!(app.now_what.quoted_cost.is_none());
    for (modifiers, kind) in [
        (KeyModifiers::CONTROL, KeyEventKind::Press),
        (KeyModifiers::ALT, KeyEventKind::Press),
        (KeyModifiers::SUPER, KeyEventKind::Press),
        (KeyModifiers::SHIFT, KeyEventKind::Press),
        (KeyModifiers::NONE, KeyEventKind::Repeat),
        (KeyModifiers::NONE, KeyEventKind::Release),
    ] {
        app.handle(
            Event::Key(KeyEvent::new_with_kind(KeyCode::Enter, modifiers, kind)),
            Duration::ZERO,
        );
        assert!(app.pending.is_none(), "{mode:?}, {modifiers:?}, {kind:?}");
        assert!(app.readiness_admission.pending.is_none());
        assert!(app.now_what.pending_request.is_none());
        assert_eq!(selected(&app).action, RecoveryAction::Submit);
        assert_eq!(draw(&mut app, size), before, "{modifiers:?}, {kind:?}");
    }
    press(&mut app, KeyCode::Enter);
    assert!(app.pending.is_none(), "readiness must intercept navigation");
    assert!(matches!(
        &app.readiness_admission.pending,
        Some(Request::FollowupStart { source: actual, .. }) if actual == &source
    ));
    assert!(matches!(
        &app.now_what.pending_request,
        Some(Request::FollowupStart { source: actual, .. }) if actual == &source
    ));
    let readiness = draw(&mut app, size);
    assert!(readiness.contains("Run anyway"), "{readiness}");
    press(&mut app, KeyCode::Char('r'));
    assert!(
        matches!(
            &app.pending,
            Some(Request::FollowupStart { source: actual, .. }) if actual == &source
        ),
        "navigation must request a fresh quote, never FollowupApprove"
    );
}
#[test]
fn free_saved_recipe_enter_only_navigates_80x24() {
    saved_recipe_navigation((80, 24), false, false);
}
#[test]
fn free_saved_recipe_enter_only_navigates_120x36() {
    saved_recipe_navigation((120, 36), false, false);
}
#[test]
fn paid_saved_recipe_enter_only_navigates_80x24() {
    saved_recipe_navigation((80, 24), true, false);
}
#[test]
fn paid_saved_recipe_enter_only_navigates_120x36() {
    saved_recipe_navigation((120, 36), true, false);
}
fn free_saved_recipe_in_paid_room(size: (u16, u16)) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = fixture(dir.path());
    app.handle(Event::Resize(size.0, size.1), Duration::ZERO);
    let mut source = prepare_recovery(&mut app, FollowupMode::Prd);
    source.prd_free_roster = true;
    app.session
        .error_payload
        .as_mut()
        .unwrap()
        .recovery
        .as_mut()
        .unwrap()
        .options[0]
        .draft = Some(serde_json::to_string(&source).unwrap());
    // The stored recipe promised a free roster. Resolving the same physical
    // member names to paid models must leave the explicit way out selected.
    set_paid_room(&mut app);
    let before = draw(&mut app, size);
    assert_eq!(selected(&app).action, RecoveryAction::Cancel, "{before}");
    assert!(before.contains("Back (recommended)"), "{before}");
    press(&mut app, KeyCode::Enter);
    assert!(app.pending.is_none());
    assert!(app.readiness_admission.pending.is_none());
    assert!(app.now_what.pending_request.is_none());
}
#[test]
fn free_saved_recipe_cannot_change_to_paid_on_enter_80x24() {
    free_saved_recipe_in_paid_room((80, 24));
}
#[test]
fn free_saved_recipe_cannot_change_to_paid_on_enter_120x36() {
    free_saved_recipe_in_paid_room((120, 36));
}

#[test]
fn attached_repair_quote_does_not_turn_enter_navigation_into_approval_80x24() {
    saved_recipe_navigation((80, 24), true, true);
}
#[test]
fn attached_repair_quote_does_not_turn_enter_navigation_into_approval_120x36() {
    saved_recipe_navigation((120, 36), true, true);
}

fn saved_ordinary_requires_printed_key(size: (u16, u16)) {
    for mode in [
        FollowupMode::Patch,
        FollowupMode::Ask,
        FollowupMode::RepeatOriginal,
    ] {
        for paid in [false, true] {
            for leader in [Some("bad"), Some("a"), None, Some("missing")] {
                for explicit in [false, true] {
                    let dir = tempfile::tempdir().unwrap();
                    let mut app = fixture(dir.path());
                    app.handle(Event::Resize(size.0, size.1), Duration::ZERO);
                    app.confirmation_limit_usd = 0.;
                    // No readiness warning can be mistaken for a financial
                    // gate: the ordinary-reply path has no limit review.
                    app.readiness_admission.checks.clear();
                    if paid {
                        for model in &mut app.session.snapshot.models {
                            if model.nick.to_string() == "a" {
                                model.pricing = serde_json::json!({"prompt":"0.000001","completion":"0.000001"});
                            }
                        }
                    }
                    let mut source = prepare_recovery(&mut app, mode);
                    let references = app
                        .now_what
                        .result
                        .as_ref()
                        .unwrap()
                        .chain
                        .as_ref()
                        .unwrap()
                        .references
                        .as_ref()
                        .unwrap();
                    source.question = references.question;
                    source.plan = references.plan;
                    source.final_entries = references.final_entries.clone();
                    source.participants = ["bad", "a"].map(|nick| nick.parse().unwrap()).into();
                    source.leader = leader.map(|nick| nick.parse().unwrap());
                    app.session
                        .error_payload
                        .as_mut()
                        .unwrap()
                        .recovery
                        .as_mut()
                        .unwrap()
                        .options[0]
                        .draft = Some(serde_json::to_string(&source).unwrap());
                    let before = draw(&mut app, size);
                    assert_eq!(
                        selected(&app).action,
                        RecoveryAction::Cancel,
                        "{mode:?}/{paid}/{leader:?}: ordinary and unknown saved work must require its printed key: {before}"
                    );
                    assert!(before.contains("Back (recommended)"), "{before}");
                    if explicit {
                        press(&mut app, KeyCode::Char('1'));
                        assert!(
                            matches!(&app.pending,
                            Some(Request::FollowupStart { source: actual, .. }) if actual == &source),
                            "the printed key requests this exact saved source without quote approval"
                        );
                    } else {
                        press(&mut app, KeyCode::Enter);
                        assert!(app.pending.is_none());
                        assert!(app.readiness_admission.pending.is_none());
                        assert!(app.now_what.pending_request.is_none());
                    }
                }
            }
        }
    }
}
#[test]
fn saved_patch_ask_and_unknown_repeat_require_printed_key_80x24() {
    saved_ordinary_requires_printed_key((80, 24));
}
#[test]
fn saved_patch_ask_and_unknown_repeat_require_printed_key_120x36() {
    saved_ordinary_requires_printed_key((120, 36));
}
fn saved_rematch_resolves_jury_price_class(size: (u16, u16)) {
    for (jury, paid_judge) in [
        (TournamentJury::Judge, true),
        (TournamentJury::Peers, true),
        (TournamentJury::Judge, false),
        (TournamentJury::Peers, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = fixture(dir.path());
        app.handle(Event::Resize(size.0, size.1), Duration::ZERO);
        app.readiness_admission.checks.clear();
        app.confirmation_limit_usd = 0.000001;
        if paid_judge {
            app.session
                .snapshot
                .models
                .iter_mut()
                .find(|model| model.nick == Actor::Judge)
                .unwrap()
                .pricing = serde_json::json!({"prompt":"0.000001","completion":"0.000001"});
        } else {
            // All actual execution roles are free, but an unused paid member
            // keeps the current room paid. Enter must not change that class.
            app.session
                .snapshot
                .context
                .roster
                .push("unused_paid".parse().unwrap());
            app.session.snapshot.models.push(serde_json::from_value(serde_json::json!({
                "nick":"unused_paid", "requestedSlug":"fixture/paid", "resolvedSlug":"fixture/paid",
                "contextLength":1000000, "pricing":{"prompt":"0.000001","completion":"0.000001"},
                "resolvedAt":"2026-12-01T00:00:00Z"
            })).unwrap());
        }
        assert!(!app.free_room());
        let original =
            saved_followups::committed(EnvelopePayload::TournamentSetup(TournamentSetup {
                entry_tokens: Some(1024),
                jury,
                contest_id: app.now_what.result.as_ref().unwrap().id,
                prompt_message_id: MessageId::new(),
                prompt: "Design a queue".into(),
                entrants: ["bad", "a", "b"].map(|nick| nick.parse().unwrap()).into(),
                judge_model: "fixture/judge".into(),
                total_rounds: 1,
            }));
        let mut source = prepare_recovery(&mut app, FollowupMode::TournamentRematch);
        source.question = original.base.id;
        source.leader = None;
        source.summary = false;
        app.session.snapshot.events.push(original);
        app.now_what.blocked_action = Some(Action::Rematch);
        app.session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .options[0]
            .draft = Some(serde_json::to_string(&source).unwrap());
        let before = draw(&mut app, size);
        if paid_judge {
            assert_eq!(
                selected(&app).action,
                RecoveryAction::Submit,
                "both juries can call the paid judge, preserving the paid class: {before}"
            );
            assert!(before.contains("Use summary (recommended)"), "{before}");
            press(&mut app, KeyCode::Enter);
            assert!(
                matches!(&app.pending,
                Some(Request::FollowupStart { source: actual, .. }) if actual == &source),
                "a rematch only requests its next native review, never FollowupApprove"
            );
        } else {
            assert_eq!(
                selected(&app).action,
                RecoveryAction::Cancel,
                "free entrants plus free judge would change this paid room's class: {before}"
            );
            assert!(before.contains("Back (recommended)"), "{before}");
            press(&mut app, KeyCode::Enter);
            assert!(app.pending.is_none());
            assert!(app.readiness_admission.pending.is_none());
        }
    }
}
#[test]
fn saved_rematch_includes_judge_and_fallback_price_class_80x24() {
    saved_rematch_resolves_jury_price_class((80, 24));
}
#[test]
fn saved_rematch_includes_judge_and_fallback_price_class_120x36() {
    saved_rematch_resolves_jury_price_class((120, 36));
}
