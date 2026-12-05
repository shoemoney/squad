//! Saved-result prices must be visible and intentional before FollowupApprove.
#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};
use std::{path::PathBuf, time::Duration};

fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn quoted_action(
    width: u16,
    height: u16,
    limit: f64,
    estimated: f64,
    disclosure: Option<String>,
    action: Action,
) -> (App, FollowupQuoteAuthority) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.guided.screen = None;
    app.confirmation_limit_usd = limit;
    app.session.snapshot.context.roster = (0..4)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let model = Model {
        nick: Actor::Member("member0".parse().unwrap()),
        requested_slug: "fixture/member0".parse().unwrap(),
        resolved_slug: "fixture/member0".parse().unwrap(),
        roster_order: Some(0),
        context_length: 1_000_000,
        pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
        resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    };
    app.session.snapshot.models = (0..4)
        .map(|i| Actor::Member(format!("member{i}").parse().unwrap()))
        .chain(std::iter::once(Actor::Judge))
        .map(|nick| Model {
            nick,
            ..model.clone()
        })
        .collect();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Design an offline marketplace".into(),
        rematch_prompt: "Design an offline marketplace".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("member0".into()),
        members: (0..4).map(|i| format!("member{i}")).collect(),
        saved: Some(SavedResult {
            path: PathBuf::from("quoted-followup-fixture.md"),
            markdown: "Use a bounded queue.".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let action_key = app
        .now_what
        .menu
        .as_ref()
        .unwrap()
        .options
        .iter()
        .find(|option| option.action == action)
        .unwrap()
        .key;
    key(&mut app, KeyCode::Char(action_key));
    let Some(Request::FollowupQuote { request_id, .. }) = app.pending.take() else {
        panic!(
            "explicit saved-result BlowUp must request a read-only quote: {:?}",
            app.pending
        );
    };
    let authority = FollowupQuoteAuthority {
        quote_request_id: request_id,
        fingerprint: "ab".repeat(32),
        disclosure,
        tournament: (action == Action::Rematch).then_some(TournamentQuoteConfirmation {
            worst_case_usd: 9.0,
            confirmation_required: false,
        }),
    };
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(authority.clone()),
        estimate: DebateEstimate {
            estimated_usd: estimated,
            reserved_usd: if action == Action::Rematch {
                3.5246
            } else {
                1.25
            },
            remaining_usd: if action == Action::Rematch { 12.0 } else { 6.0 },
            model_calls: 9,
        },
    }));
    assert_eq!(app.now_what.confirmation, Some(action));
    assert!(app.pending.is_none());
    app.handle(Event::Resize(width, height), Duration::ZERO);
    (app, authority)
}
fn draw(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn is_approval(app: &App) -> bool {
    matches!(
        app.pending,
        Some(Request::FollowupApprove { .. } | Request::FollowupStart { .. })
    )
}

fn recovery_fixture(
    size: (u16, u16),
    shared: bool,
    printed: &str,
    selected: bool,
    limit: f64,
    known: bool,
) -> (App, FollowupQuoteAuthority, SavedFollowup) {
    recovery_fixture_for(
        size,
        shared,
        printed,
        selected,
        limit,
        known,
        Action::BlowUp,
    )
}

#[allow(clippy::too_many_arguments)]
fn recovery_fixture_for(
    size: (u16, u16),
    shared: bool,
    printed: &str,
    selected: bool,
    limit: f64,
    known: bool,
    action: Action,
) -> (App, FollowupQuoteAuthority, SavedFollowup) {
    let (mut app, authority) = quoted_action(
        size.0,
        size.1,
        limit,
        if action == Action::Rematch { 2.35 } else { 0.5 },
        None,
        action,
    );
    let source = squad_tui::followup_sources::source(
        app.now_what.result.as_ref().unwrap(),
        action,
        &app.session.snapshot.context,
    )
    .unwrap();
    let draft = serde_json::to_string(&source).unwrap();
    let mut options = vec![
        RecoveryOption {
            entry_tokens: None,
            key: printed.into(),
            label: if action == Action::Rematch {
                "Run the quoted rematch".into()
            } else {
                "Run the quoted step · at most $1.25".into()
            },
            selected,
            action: RecoveryAction::Submit,
            draft: Some(draft),
        },
        RecoveryOption {
            entry_tokens: None,
            key: "m".into(),
            label: "Choose different models".into(),
            selected: false,
            action: RecoveryAction::Models,
            draft: None,
        },
        RecoveryOption {
            entry_tokens: None,
            key: "q".into(),
            label: "Back to the saved result".into(),
            selected: !selected,
            action: RecoveryAction::Cancel,
            draft: None,
        },
    ];
    if shared {
        options.insert(
            2,
            RecoveryOption {
                entry_tokens: None,
                key: "e".into(),
                label: "Edit the brief".into(),
                selected: false,
                action: RecoveryAction::Edit,
                draft: None,
            },
        );
        options.insert(
            3,
            RecoveryOption {
                entry_tokens: None,
                key: "f".into(),
                label: "Choose free models".into(),
                selected: false,
                action: RecoveryAction::Models,
                draft: None,
            },
        );
    }
    let mut error = squad_core::router::error(
        ErrorCode::DAILY_MAX_REACHED,
        "This requested step cannot fit; choose a quoted alternative.",
    );
    error.recovery = Some(RecoveryDecision {
        options,
        details: serde_json::json!({"preStart":true,"budget":true,"savedFollowup":true,"stageQuoteApprovals":{(printed):authority.clone()}}),
    });
    app.session.error_payload = Some(error);
    app.now_what.menu = None;
    app.now_what.confirmation = None;
    if !known {
        app.now_what.quoted_cost = None;
    }
    (app, authority, source)
}
fn send(app: &mut App, code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) {
    app.handle(
        Event::Key(KeyEvent::new_with_kind(code, modifiers, kind)),
        Duration::ZERO,
    );
}
fn matches_authority(
    app: &App,
    authority: &FollowupQuoteAuthority,
    source: &SavedFollowup,
) -> bool {
    matches!(&app.pending,Some(Request::FollowupApprove{quote_request_id,fingerprint,source:received,..}) if *quote_request_id==authority.quote_request_id&&*fingerprint==authority.fingerprint&&received==source)
}
fn recovery_modifiers(size: (u16, u16)) {
    for shared in [false, true] {
        for selected in [false, true] {
            for focus in [false, true] {
                for (code, mods, kind) in [
                    (KeyCode::Enter, KeyModifiers::SHIFT, KeyEventKind::Press),
                    (KeyCode::Enter, KeyModifiers::CONTROL, KeyEventKind::Press),
                    (KeyCode::Enter, KeyModifiers::ALT, KeyEventKind::Press),
                    (KeyCode::Enter, KeyModifiers::SUPER, KeyEventKind::Press),
                    (KeyCode::Enter, KeyModifiers::META, KeyEventKind::Press),
                    (KeyCode::Enter, KeyModifiers::HYPER, KeyEventKind::Press),
                    (
                        KeyCode::Char('r'),
                        KeyModifiers::CONTROL,
                        KeyEventKind::Press,
                    ),
                    (KeyCode::Char('r'), KeyModifiers::SHIFT, KeyEventKind::Press),
                    (KeyCode::Char('r'), KeyModifiers::NONE, KeyEventKind::Repeat),
                    (
                        KeyCode::Char('r'),
                        KeyModifiers::NONE,
                        KeyEventKind::Release,
                    ),
                    (KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Repeat),
                ] {
                    let (mut app, _, _) = recovery_fixture(size, shared, "r", selected, 2., true);
                    app.focus_input = focus;
                    draw(&mut app, size.0, size.1);
                    send(&mut app, code, mods, kind);
                    assert!(
                        !is_approval(&app),
                        "shared={shared}/selected={selected}/focus={focus}/{code:?}/{mods:?}/{kind:?} spent"
                    );
                }
            }
        }
    }
}
fn recovery_printed_key(size: (u16, u16)) {
    for shared in [false, true] {
        for selected in [false, true] {
            for printed in ["r", "1"] {
                let (mut app, authority, source) =
                    recovery_fixture(size, shared, printed, selected, 0.01, false);
                let screen = draw(&mut app, size.0, size.1);
                assert!(
                    screen.contains("Run the quoted step"),
                    "printed action lost: {screen}"
                );
                send(
                    &mut app,
                    KeyCode::Char(printed.chars().next().unwrap()),
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                );
                assert!(
                    matches_authority(&app, &authority, &source),
                    "printed {printed} must retain exact frozen authority: {:?}",
                    app.pending
                );
                if printed == "r" {
                    let (mut app, _, _) =
                        recovery_fixture(size, shared, printed, selected, 2., true);
                    draw(&mut app, size.0, size.1);
                    send(
                        &mut app,
                        KeyCode::Char('1'),
                        KeyModifiers::NONE,
                        KeyEventKind::Press,
                    );
                    assert!(
                        !is_approval(&app),
                        "unprinted ordinal1 approved paid letter row"
                    );
                }
            }
        }
    }
}
fn recovery_safe_enter(size: (u16, u16)) {
    for shared in [false, true] {
        for known in [false, true] {
            for limit in [0., 0.01, 2.] {
                let (mut app, authority, source) =
                    recovery_fixture(size, shared, "r", true, limit, known);
                app.expire(Duration::ZERO);
                let screen = draw(&mut app, size.0, size.1);
                let allowed = known && limit == 2.;
                let decision = squad_tui::recovery::decision(&app).unwrap();
                if !allowed {
                    assert!(
                        decision
                            .options
                            .iter()
                            .find(|o| o.selected)
                            .is_some_and(|o| o.action == RecoveryAction::Cancel),
                        "unknown/above quote must preselect safeBack: {screen}"
                    );
                    assert!(
                        screen.contains("Enter Back"),
                        "footer must disclose safe Enter: {screen}"
                    );
                    assert!(
                        screen.contains("Esc cancel"),
                        "complete exit key must fit: {screen}"
                    );
                }
                send(
                    &mut app,
                    KeyCode::Enter,
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                );
                assert_eq!(
                    matches_authority(&app, &authority, &source),
                    allowed,
                    "known={known}/limit={limit}/shared={shared}: {:?}",
                    app.pending
                );
            }
        }
    }
}
#[test]
fn recovery_paid_modifiers_80x24() {
    recovery_modifiers((80, 24));
}
#[test]
fn recovery_paid_modifiers_120x36() {
    recovery_modifiers((120, 36));
}
#[test]
fn recovery_paid_printed_keys_80x24() {
    recovery_printed_key((80, 24));
}
#[test]
fn recovery_paid_printed_keys_120x36() {
    recovery_printed_key((120, 36));
}
#[test]
fn recovery_paid_safe_enter_80x24() {
    recovery_safe_enter((80, 24));
}
#[test]
fn recovery_paid_safe_enter_120x36() {
    recovery_safe_enter((120, 36));
}

fn stale_authority(size: (u16, u16)) {
    for shared in [false, true] {
        let (mut app, _, _) = recovery_fixture(size, shared, "r", true, 2., true);
        let replacement = FollowupQuoteAuthority {
            tournament: None,
            quote_request_id: EventId::new(),
            fingerprint: "cd".repeat(32),
            disclosure: None,
        };
        app.session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details["stageQuoteApprovals"]["r"] = serde_json::to_value(replacement).unwrap();
        app.expire(Duration::ZERO);
        draw(&mut app, size.0, size.1);
        send(
            &mut app,
            KeyCode::Enter,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        );
        assert!(
            !is_approval(&app),
            "same source cannot reuse a different frozen quote's allowance"
        );
    }
}
fn verified_free_enter(size: (u16, u16)) {
    for known_free in [false, true] {
        let (mut app, _, _) = recovery_fixture(size, false, "r", true, 0., false);
        for model in &mut app.session.snapshot.models {
            model.pricing = if known_free {
                serde_json::json!({"prompt":"0","completion":"0"})
            } else {
                serde_json::json!({"prompt":null,"completion":null})
            };
        }
        app.session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .details["stageQuoteApprovals"] = serde_json::json!({});
        let option = &mut app
            .session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .options[0];
        option.draft = Some("@all @peers $tournament A verified-free entry repair".into());
        option.entry_tokens = Some(5888);
        app.expire(Duration::ZERO);
        draw(&mut app, size.0, size.1);
        send(
            &mut app,
            KeyCode::Enter,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        );
        if known_free {
            assert!(
                matches!(
                    app.pending,
                    Some(Request::UserMessage {
                        preconfirmed: false,
                        ..
                    })
                ),
                "the resolved free direct repair remains unapproved review navigation"
            );
        } else {
            assert!(
                app.pending.is_none(),
                "unknown execution class must keep Back, not guess paid/free"
            );
            assert!(app.readiness_admission.pending.is_none());
        }
    }
}
#[test]
fn recovery_stale_authority_80x24() {
    stale_authority((80, 24));
}
#[test]
fn recovery_stale_authority_120x36() {
    stale_authority((120, 36));
}
#[test]
fn recovery_verified_free_enter_80x24() {
    verified_free_enter((80, 24));
}
#[test]
fn recovery_verified_free_enter_120x36() {
    verified_free_enter((120, 36));
}

fn free_room_cannot_price_saved_source(size: (u16, u16)) {
    let (mut app, _, mut source) = recovery_fixture(size, false, "r", true, 2., true);
    for model in &mut app.session.snapshot.models {
        model.pricing = serde_json::json!({"prompt":"0","completion":"0"});
    }
    // The JSON recovery names a model absent from the entirely free CURRENT
    // room. Current roster metadata cannot price this independent saved recipe.
    source
        .participants
        .push("outside_paid_member".parse().unwrap());
    let decision = app
        .session
        .error_payload
        .as_mut()
        .unwrap()
        .recovery
        .as_mut()
        .unwrap();
    decision.options[0].draft = Some(serde_json::to_string(&source).unwrap());
    decision.details["stageQuoteApprovals"] = serde_json::json!({});
    assert!(app.free_room());
    app.expire(Duration::ZERO);
    draw(&mut app, size.0, size.1);
    send(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    );
    assert!(
        !is_approval(&app),
        "free current room cannot authorize an unpriced saved-source override"
    );
}
fn missing_authority_only_navigates(size: (u16, u16)) {
    let (mut app, _, source) = recovery_fixture(size, false, "r", true, 2., true);
    app.session
        .error_payload
        .as_mut()
        .unwrap()
        .recovery
        .as_mut()
        .unwrap()
        .details["stageQuoteApprovals"] = serde_json::json!({});
    app.expire(Duration::ZERO);
    draw(&mut app, size.0, size.1);
    send(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    );
    assert!(
        matches!(&app.pending, Some(Request::FollowupStart { source: actual, .. }) if actual == &source),
        "without attached authority Enter only requests fresh Core admission; it never sends FollowupApprove"
    );
}
#[test]
fn free_room_saved_override_80x24() {
    free_room_cannot_price_saved_source((80, 24));
}
#[test]
fn free_room_saved_override_120x36() {
    free_room_cannot_price_saved_source((120, 36));
}
#[test]
fn recovery_missing_authority_80x24() {
    missing_authority_only_navigates((80, 24));
}
#[test]
fn recovery_missing_authority_120x36() {
    missing_authority_only_navigates((120, 36));
}

fn unsafe_default_recommendation(size: (u16, u16)) {
    for shared in [false, true] {
        let (mut app, authority, _) = recovery_fixture(size, shared, "r", true, 0.01, false);
        let recovery = app
            .session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap();
        recovery.options[0].label.push_str(" (recommended)");
        let stored_events = app.session.snapshot.events.clone();
        let stored_authority = recovery.details["stageQuoteApprovals"].clone();
        app.expire(Duration::ZERO);
        let screen = draw(&mut app, size.0, size.1);
        let recovery = squad_tui::recovery::decision(&app).unwrap();
        let selected = recovery
            .options
            .iter()
            .find(|option| option.selected)
            .unwrap();
        assert_eq!(selected.action, RecoveryAction::Cancel);
        assert!(
            selected.label.contains("(recommended)"),
            "selected Back needs recommendation: {screen}"
        );
        assert_eq!(
            recovery
                .options
                .iter()
                .map(|option| option.label.matches("(recommended)").count())
                .sum::<usize>(),
            1,
            "exactly one recommendation must follow the safe preselection: {screen}"
        );
        assert!(
            !recovery.options[0].label.contains("(recommended)"),
            "unsafe Run cannot remain recommended: {screen}"
        );
        assert!(
            screen.contains("Back to the saved result (recommended)"),
            "visible row must match selected Back: {screen}"
        );
        assert_eq!(recovery.details["stageQuoteApprovals"], stored_authority);
        assert_eq!(app.session.snapshot.events, stored_events);
        assert!(app.pending.is_none());
        // The marker change must not rewrite the frozen quote or its next
        // explicit printed approval path.
        send(
            &mut app,
            KeyCode::Char('r'),
            KeyModifiers::NONE,
            KeyEventKind::Press,
        );
        assert!(
            matches!(&app.pending,Some(Request::FollowupApprove {quote_request_id,fingerprint,..})
            if *quote_request_id==authority.quote_request_id && *fingerprint==authority.fingerprint)
        );
    }
}
#[test]
fn recovery_safe_recommendation_80x24() {
    unsafe_default_recommendation((80, 24));
}
#[test]
fn recovery_safe_recommendation_120x36() {
    unsafe_default_recommendation((120, 36));
}

#[test]
fn tournament_rematch_enter_respects_the_ceiling() {
    for explicit in [false, true] {
        let (mut app, authority) = quoted_action(120, 36, 4.0, 2.35, None, Action::Rematch);
        let source = squad_tui::followup_sources::source(
            app.now_what.result.as_ref().unwrap(),
            Action::Rematch,
            &app.session.snapshot.context,
        )
        .unwrap();
        let screen = draw(&mut app, 120, 36);
        key(
            &mut app,
            if explicit {
                KeyCode::Char('y')
            } else {
                KeyCode::Enter
            },
        );
        if explicit {
            assert!(matches_authority(&app, &authority, &source));
        } else {
            assert!(app.pending.is_none(), "{:?}", app.pending);
            assert!(
                screen.contains("Back to the result · free (recommended)"),
                "{screen}"
            );
        }
        assert!(screen.contains("at most $9.00"), "{screen}");
    }
}

#[test]
fn tournament_recovery_enter_respects_the_ceiling() {
    for size in [(80, 24), (120, 36)] {
        for shared in [false, true] {
            for explicit in [false, true] {
                let (mut app, authority, source) =
                    recovery_fixture_for(size, shared, "1", true, 4.0, true, Action::Rematch);
                if explicit {
                    // The option key can approve only a quote visible in this frame.
                    key(&mut app, KeyCode::Char('1'));
                    assert!(app.pending.is_none());
                }
                let first = draw(&mut app, size.0, size.1);
                assert!(
                    first.contains("Back to the saved result (recommended)"),
                    "{first}"
                );
                if explicit && shared && !first.contains("at most $9.00") {
                    key(&mut app, KeyCode::Char('1'));
                    assert!(app.pending.is_none());
                    key(&mut app, KeyCode::Tab);
                }
                if explicit || !shared {
                    let screen = draw(&mut app, size.0, size.1);
                    assert!(screen.contains("at most $9.00"), "{screen}");
                }
                key(
                    &mut app,
                    if explicit {
                        KeyCode::Char('1')
                    } else {
                        KeyCode::Enter
                    },
                );
                if explicit {
                    assert!(
                        matches_authority(&app, &authority, &source),
                        "{:?}",
                        app.pending
                    );
                } else {
                    assert!(app.pending.is_none(), "{:?}", app.pending);
                }
            }
        }
    }
}
