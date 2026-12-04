//! Saved-result prices must be visible and intentional before FollowupApprove.
#[path = "support/quota_fixture.rs"]
mod quota_fixture;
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
fn quoted(width: u16, height: u16, limit: f64, estimated: f64) -> (App, FollowupQuoteAuthority) {
    quoted_with_disclosure(width, height, limit, estimated, None)
}
fn quoted_with_disclosure(
    width: u16,
    height: u16,
    limit: f64,
    estimated: f64,
    disclosure: Option<String>,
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
        .find(|option| option.action == Action::BlowUp)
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
    };
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(authority.clone()),
        estimate: DebateEstimate {
            estimated_usd: estimated,
            reserved_usd: 1.25,
            remaining_usd: 6.,
            model_calls: 9,
        },
    }));
    assert_eq!(app.now_what.confirmation, Some(Action::BlowUp));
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
fn guided_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.3498,
            reserved_usd: 3.5246,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn send(app: &mut App, code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) {
    app.handle(
        Event::Key(KeyEvent::new_with_kind(code, modifiers, kind)),
        Duration::ZERO,
    );
}
fn modifier_sets() -> Vec<KeyModifiers> {
    let flags = [
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::SUPER,
        KeyModifiers::HYPER,
        KeyModifiers::META,
    ];
    (0..64)
        .map(|mask| {
            flags
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .fold(KeyModifiers::NONE, |set, (_, flag)| set | *flag)
        })
        .collect()
}
fn native(size: (u16, u16)) -> (App, PlanId) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.guided.enabled = false;
    app.confirmation_limit_usd = 3.;
    let mut plan = guided_plan();
    let PendingPreflight::Contest(p) = &mut plan else {
        unreachable!()
    };
    p.settings = serde_json::json!({});
    let id = p.plan_id;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: plan,
        cursor: Cursor::new(1).unwrap(),
    });
    (app, id)
}
fn guided(size: (u16, u16)) -> (App, PlanId) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.guided.enabled = true;
    app.confirmation_limit_usd = 3.;
    let plan = guided_plan();
    let PendingPreflight::Contest(p) = &plan else {
        unreachable!()
    };
    let id = p.plan_id;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: plan,
        cursor: Cursor::new(1).unwrap(),
    });
    (app, id)
}
fn confirms(app: &App, id: PlanId) -> bool {
    matches!(app.pending,Some(Request::ContestConfirm{plan_id,..}) if plan_id==id)
}
fn saved_digit_never_spends(size: (u16, u16)) {
    for limit in [0.01, 2.] {
        let (mut app, authority) = quoted(size.0, size.1, limit, 0.5);
        draw(&mut app, size.0, size.1);
        send(
            &mut app,
            KeyCode::Char('1'),
            KeyModifiers::NONE,
            KeyEventKind::Press,
        );
        assert!(
            !is_approval(&app),
            "generic digit1 spent quote {} above/inside limit {limit}",
            authority.quote_request_id
        );
    }
    let (mut app, authority) = quoted(size.0, size.1, 2., 0.5);
    draw(&mut app, size.0, size.1);
    send(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    );
    assert!(
        matches!(&app.pending,Some(Request::FollowupApprove{quote_request_id,fingerprint,..}) if *quote_request_id==authority.quote_request_id&&*fingerprint==authority.fingerprint),
        "ordinary within-limit Enter remains allowed"
    );
}
fn native_modified_enter(size: (u16, u16)) {
    for modifiers in modifier_sets().into_iter().filter(|m| !m.is_empty()) {
        let (mut app, id) = native(size);
        draw(&mut app, size.0, size.1);
        send(&mut app, KeyCode::Enter, modifiers, KeyEventKind::Press);
        assert!(
            !confirms(&app, id),
            "modified Enter {modifiers:?} spent native plan"
        );
    }
    let (mut app, id) = native(size);
    draw(&mut app, size.0, size.1);
    send(
        &mut app,
        KeyCode::Enter,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    );
    assert!(
        confirms(&app, id),
        "plain within-limit Enter remains allowed"
    );
}
fn letter_matrix(size: (u16, u16), saved: bool) {
    for code in [KeyCode::Char('y'), KeyCode::Char('Y')] {
        for modifiers in modifier_sets() {
            let allowed = modifiers.is_empty() || modifiers == KeyModifiers::SHIFT;
            if saved {
                let (mut app, authority) = quoted(size.0, size.1, 0.01, 0.5);
                draw(&mut app, size.0, size.1);
                send(&mut app, code, modifiers, KeyEventKind::Press);
                assert_eq!(is_approval(&app), allowed, "saved {code:?}/{modifiers:?}");
                if allowed {
                    assert!(
                        matches!(&app.pending,Some(Request::FollowupApprove{quote_request_id,fingerprint,..}) if *quote_request_id==authority.quote_request_id&&*fingerprint==authority.fingerprint)
                    );
                }
            } else {
                let (mut app, id) = native(size);
                draw(&mut app, size.0, size.1);
                send(&mut app, code, modifiers, KeyEventKind::Press);
                assert_eq!(confirms(&app, id), allowed, "native {code:?}/{modifiers:?}");
            }
        }
        for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
            if saved {
                let (mut app, authority) = quoted(size.0, size.1, 0.01, 0.5);
                send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Press);
                assert!(!is_approval(&app));
                draw(&mut app, size.0, size.1);
                send(&mut app, code, KeyModifiers::NONE, kind);
                assert!(
                    !is_approval(&app),
                    "{kind:?} after quote draw must require a fresh Press"
                );
                send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Press);
                assert!(
                    matches!(&app.pending,Some(Request::FollowupApprove{quote_request_id,fingerprint,..}) if *quote_request_id==authority.quote_request_id&&*fingerprint==authority.fingerprint)
                );
            }
            let (mut app, id) = native(size);
            draw(&mut app, size.0, size.1);
            send(&mut app, code, KeyModifiers::NONE, kind);
            assert!(!confirms(&app, id));
        }
    }
}
fn guided_matrix(size: (u16, u16)) {
    for code in [
        KeyCode::Char('t'),
        KeyCode::Char('T'),
        KeyCode::Char('3'),
        KeyCode::Char(' '),
        KeyCode::Tab,
    ] {
        for modifiers in modifier_sets() {
            let letter = matches!(code, KeyCode::Char('t' | 'T'));
            let allowed = (letter && (modifiers.is_empty() || modifiers == KeyModifiers::SHIFT))
                || (code == KeyCode::Char('3') && modifiers.is_empty());
            let (mut app, id) = guided(size);
            let screen = draw(&mut app, size.0, size.1);
            assert!(
                screen.contains("t/T"),
                "advertised letter forms must agree: {screen}"
            );
            send(&mut app, code, modifiers, KeyEventKind::Press);
            assert_eq!(confirms(&app, id), allowed, "guided {code:?}/{modifiers:?}");
        }
        for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
            let (mut app, id) = guided(size);
            send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Press);
            assert!(!confirms(&app, id));
            draw(&mut app, size.0, size.1);
            send(&mut app, code, KeyModifiers::NONE, kind);
            assert!(
                !confirms(&app, id),
                "guided {kind:?} after draw must not approve"
            );
        }
    }
    for modifiers in [KeyModifiers::NONE, KeyModifiers::SHIFT] {
        let (mut app, _) = guided(size);
        draw(&mut app, size.0, size.1);
        send(&mut app, KeyCode::Char('?'), modifiers, KeyEventKind::Press);
        assert!(app.help.is_some(), "guided ? {modifiers:?} must open Help");
        assert!(app.pending.is_none());
    }
}
#[test]
fn saved_digit_never_spends_80x24() {
    saved_digit_never_spends((80, 24));
}
#[test]
fn saved_digit_never_spends_120x36() {
    saved_digit_never_spends((120, 36));
}
#[test]
fn native_modified_enter_80x24() {
    native_modified_enter((80, 24));
}
#[test]
fn native_modified_enter_120x36() {
    native_modified_enter((120, 36));
}
#[test]
fn saved_letter_matrix_80x24() {
    letter_matrix((80, 24), true);
}
#[test]
fn saved_letter_matrix_120x36() {
    letter_matrix((120, 36), true);
}
#[test]
fn native_letter_matrix_80x24() {
    letter_matrix((80, 24), false);
}
#[test]
fn native_letter_matrix_120x36() {
    letter_matrix((120, 36), false);
}
#[test]
fn guided_key_matrix_80x24() {
    guided_matrix((80, 24));
}
#[test]
fn guided_key_matrix_120x36() {
    guided_matrix((120, 36));
}

fn guided_requires_new_press(size: (u16, u16)) {
    for code in [KeyCode::Char('t'), KeyCode::Char('3')] {
        let (mut app, id) = guided(size);
        send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Press);
        assert!(!confirms(&app, id), "undrawn Press cannot approve");
        draw(&mut app, size.0, size.1);
        send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Repeat);
        assert!(
            !confirms(&app, id),
            "held key became authority after the quote drew"
        );
        send(&mut app, code, KeyModifiers::NONE, KeyEventKind::Press);
        assert!(
            confirms(&app, id),
            "fresh deliberate Press must still approve exact plan"
        );
    }
}
fn guided_shift_help(size: (u16, u16)) {
    for modifiers in [KeyModifiers::NONE, KeyModifiers::SHIFT] {
        let (mut app, _) = guided(size);
        draw(&mut app, size.0, size.1);
        send(&mut app, KeyCode::Char('?'), modifiers, KeyEventKind::Press);
        assert!(
            app.help.is_some(),
            "?/{modifiers:?} must open guided review help"
        );
        assert!(app.pending.is_none());
    }
}
#[test]
fn guided_fresh_press_80x24() {
    guided_requires_new_press((80, 24));
}
#[test]
fn guided_fresh_press_120x36() {
    guided_requires_new_press((120, 36));
}
#[test]
fn guided_shift_help_80x24() {
    guided_shift_help((80, 24));
}
#[test]
fn guided_shift_help_120x36() {
    guided_shift_help((120, 36));
}
fn owned_recovery_fixture(
    size: (u16, u16),
    shared: bool,
    printed: &str,
    selected: bool,
    limit: f64,
    known: bool,
) -> (App, FollowupQuoteAuthority, SavedFollowup) {
    let (mut app, authority) = quoted(size.0, size.1, limit, 0.5);
    let source = squad_tui::followup_sources::source(
        app.now_what.result.as_ref().unwrap(),
        Action::BlowUp,
        &app.session.snapshot.context,
    )
    .unwrap();
    let draft = serde_json::to_string(&source).unwrap();
    let mut options = vec![
        RecoveryOption {
            entry_tokens: None,
            key: printed.into(),
            label: "Run the quoted step · at most $1.25".into(),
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
fn unchanged_modified_enter(size: (u16, u16), surface: &str) {
    for focus in [false, true] {
        for modifiers in modifier_sets().into_iter().filter(|mods| !mods.is_empty()) {
            let (mut app, identity, authority, source, quota_id) = match surface {
                "native" => {
                    let (app, id) = native(size);
                    (app, Some(id), None, None, None)
                }
                "guided" => {
                    let (app, id) = guided(size);
                    (app, Some(id), None, None, None)
                }
                "saved" => {
                    let (app, auth) = quoted(size.0, size.1, 0.01, 0.5);
                    (app, None, Some(auth), None, None)
                }
                "recovery" => {
                    let (app, auth, source) =
                        owned_recovery_fixture(size, false, "r", true, 2., true);
                    (app, None, Some(auth), Some(source), None)
                }
                "quota" => {
                    let mut app = quota_fixture::app(4_102_444_800_000);
                    app.viewport_size = size.into();
                    let id = quota_fixture::quote(&mut app);
                    (app, None, None, None, Some(id))
                }
                _ => unreachable!(),
            };
            app.focus_input = focus;
            let before = draw(&mut app, size.0, size.1);
            let input = app.input.text().to_owned();
            let quote = app.session.snapshot.preflights.clone();
            let error = app.session.error_payload.clone();
            let notice = app.notice.clone();
            send(&mut app, KeyCode::Enter, modifiers, KeyEventKind::Press);
            assert!(
                app.pending.is_none(),
                "{surface}/{focus}/{modifiers:?} requested work"
            );
            assert_eq!(
                app.input.text(),
                input,
                "modified Enter edited behind {surface}"
            );
            assert_eq!(
                app.session.snapshot.preflights, quote,
                "modified Enter changed {surface} quote"
            );
            assert_eq!(
                app.session.error_payload, error,
                "modified Enter changed {surface} error/default"
            );
            assert_eq!(
                app.notice, notice,
                "modified Enter changed {surface} notice"
            );
            assert_eq!(
                app.focus_input, focus,
                "modified Enter moved focus behind {surface}"
            );
            let after = draw(&mut app, size.0, size.1);
            assert_eq!(
                after, before,
                "modified Enter changed {surface} frame at{size:?}/{modifiers:?}"
            );
            let explicit = match surface {
                "guided" => 't',
                "quota" => 'c',
                "recovery" => 'r',
                _ => 'y',
            };
            send(
                &mut app,
                KeyCode::Char(explicit),
                KeyModifiers::NONE,
                KeyEventKind::Press,
            );
            match surface {
                "native" | "guided" => assert!(
                    confirms(&app, identity.unwrap()),
                    "fresh printed approval lost after modified Enter"
                ),
                "saved" | "recovery" => {
                    let auth = authority.unwrap();
                    assert!(
                        matches!(&app.pending,Some(Request::FollowupApprove{quote_request_id,fingerprint,source:received,..})
                if *quote_request_id==auth.quote_request_id&&*fingerprint==auth.fingerprint&&source.as_ref().is_none_or(|source|source==received))
                    );
                }
                "quota" => assert!(
                    matches!(app.pending,Some(Request::FreeQuotaPaid{quote_id:Some(id),..}) if Some(id)==quota_id)
                ),
                _ => unreachable!(),
            }
        }
    }
}
#[test]
fn native_modified_enter_is_inert_80x24() {
    unchanged_modified_enter((80, 24), "native");
}
#[test]
fn native_modified_enter_is_inert_120x36() {
    unchanged_modified_enter((120, 36), "native");
}
#[test]
fn saved_modified_enter_is_inert_80x24() {
    unchanged_modified_enter((80, 24), "saved");
}
#[test]
fn saved_modified_enter_is_inert_120x36() {
    unchanged_modified_enter((120, 36), "saved");
}
#[test]
fn guided_modified_enter_is_inert_80x24() {
    unchanged_modified_enter((80, 24), "guided");
}
#[test]
fn guided_modified_enter_is_inert_120x36() {
    unchanged_modified_enter((120, 36), "guided");
}
#[test]
fn recovery_modified_enter_is_inert_80x24() {
    unchanged_modified_enter((80, 24), "recovery");
}
#[test]
fn recovery_modified_enter_is_inert_120x36() {
    unchanged_modified_enter((120, 36), "recovery");
}
#[test]
fn quota_modified_enter_is_inert_80x24() {
    unchanged_modified_enter((80, 24), "quota");
}
#[test]
fn quota_modified_enter_is_inert_120x36() {
    unchanged_modified_enter((120, 36), "quota");
}

fn stale_native_flags(size: (u16, u16)) {
    for flag in ["actions", "search", "participants"] {
        for focus in [false, true] {
            for modifiers in modifier_sets().into_iter().filter(|m| !m.is_empty()) {
                let (mut app, id) = native(size);
                app.focus_input = focus;
                if flag == "actions" {
                    app.action_menu = true;
                } else if flag == "search" {
                    app.search_open = true;
                } else {
                    app.participant_details = true;
                }
                let before = draw(&mut app, size.0, size.1);
                assert!(
                    before.contains("Preflight"),
                    "this control must prove the quote really paints above {flag}: {before}"
                );
                let input = app.input.text().to_owned();
                let error = app.session.error_payload.clone();
                let notice = app.notice.clone();
                send(&mut app, KeyCode::Enter, modifiers, KeyEventKind::Press);
                assert!(app.pending.is_none());
                assert_eq!(app.input.text(), input);
                assert_eq!(app.session.error_payload, error);
                assert_eq!(app.notice, notice);
                assert_eq!(app.focus_input, focus);
                assert_eq!(app.action_menu, flag == "actions");
                assert_eq!(app.search_open, flag == "search");
                assert_eq!(app.participant_details, flag == "participants");
                assert_eq!(
                    draw(&mut app, size.0, size.1),
                    before,
                    "stale {flag} exempted visible native quote"
                );
                // Remove the deliberately stale room flags only after their inertness
                // assertion; unchanged explicit native approval still targets its plan.
                app.action_menu = false;
                app.search_open = false;
                app.participant_details = false;
                draw(&mut app, size.0, size.1);
                send(
                    &mut app,
                    KeyCode::Char('y'),
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                );
                assert!(confirms(&app, id));
            }
        }
    }
}
fn calculating_quote(
    width: u16,
    height: u16,
    limit: f64,
    _estimated: f64,
    disclosure: Option<String>,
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
        .find(|option| option.action == Action::BlowUp)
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
    };
    assert_eq!(app.now_what.confirmation, Some(Action::BlowUp));
    assert!(app.pending.is_none());
    app.handle(Event::Resize(width, height), Duration::ZERO);
    (app, authority)
}
fn calculating_modified_enter(size: (u16, u16)) {
    for focus in [false, true] {
        for modifiers in modifier_sets().into_iter().filter(|m| !m.is_empty()) {
            let (mut app, authority) = calculating_quote(size.0, size.1, 0.01, 0.5, None);
            app.focus_input = focus;
            assert!(app.now_what.quote_pending && app.now_what.quoted_cost.is_none());
            let before = draw(&mut app, size.0, size.1);
            assert!(before.contains("Calculating price"), "{before}");
            let input = app.input.text().to_owned();
            let error = app.session.error_payload.clone();
            let notice = app.notice.clone();
            send(&mut app, KeyCode::Enter, modifiers, KeyEventKind::Press);
            assert!(app.pending.is_none());
            assert_eq!(app.input.text(), input);
            assert_eq!(app.session.error_payload, error);
            assert_eq!(app.notice, notice);
            assert_eq!(app.focus_input, focus);
            assert!(app.now_what.quote_pending);
            assert_eq!(
                draw(&mut app, size.0, size.1),
                before,
                "modified Enter changed calculating paid choice"
            );
            app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                approval: Some(authority.clone()),
                estimate: DebateEstimate {
                    estimated_usd: 0.5,
                    reserved_usd: 1.25,
                    remaining_usd: 6.,
                    model_calls: 9,
                },
            }));
            draw(&mut app, size.0, size.1);
            send(
                &mut app,
                KeyCode::Char('y'),
                KeyModifiers::NONE,
                KeyEventKind::Press,
            );
            assert!(
                matches!(&app.pending,Some(Request::FollowupApprove {quote_request_id,fingerprint,..}) if *quote_request_id==authority.quote_request_id&&*fingerprint==authority.fingerprint)
            );
        }
    }
}
#[test]
fn native_stale_room_flags_80x24() {
    stale_native_flags((80, 24));
}
#[test]
fn native_stale_room_flags_120x36() {
    stale_native_flags((120, 36));
}
#[test]
fn calculating_modified_enter_is_inert_80x24() {
    calculating_modified_enter((80, 24));
}
#[test]
fn calculating_modified_enter_is_inert_120x36() {
    calculating_modified_enter((120, 36));
}

fn nonspending_recovery_over_hidden_quote(size: (u16, u16), saved: bool) {
    for focus in [false, true] {
        let mut app = if saved {
            quoted(size.0, size.1, 0.01, 0.5).0
        } else {
            native(size).0
        };
        app.focus_input = focus;
        let quote = draw(&mut app, size.0, size.1);
        assert!(
            quote.contains(if saved { "Run this step" } else { "Preflight" }),
            "the fixture must begin with an actual quote: {quote}"
        );
        if saved {
            assert!(app.now_what.confirmation.is_some() && app.now_what.menu.is_some());
        } else {
            assert!(app.cost_review().is_some());
        }
        let frozen_preflights = app.session.snapshot.preflights.clone();
        let mut error = squad_core::router::error(
            ErrorCode::INVALID_COMMAND,
            "Repair this draft before making another request.",
        );
        error.recovery = Some(RecoveryDecision {
            options: vec![
                RecoveryOption {
                    key: "e".into(),
                    label: "Edit the brief (recommended)".into(),
                    selected: true,
                    action: RecoveryAction::Edit,
                    draft: Some("Retained brief to edit".into()),
                    entry_tokens: None,
                },
                RecoveryOption {
                    key: "q".into(),
                    label: "Cancel".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                    entry_tokens: None,
                },
            ],
            details: serde_json::json!({"preStart":true}),
        });
        app.session.last_error = Some(error.text.to_string());
        app.session.error_payload = Some(error);
        let covered = draw(&mut app, size.0, size.1);
        assert!(
            covered.contains("Edit the brief (recommended)"),
            "{covered}"
        );
        assert!(covered.contains("Cancel"), "{covered}");
        assert!(
            !covered.contains("Preflight") && !covered.contains("Run this step"),
            "nonspending recovery must actually cover the quote: {covered}"
        );
        assert!(app.pending.is_none());
        send(
            &mut app,
            KeyCode::Enter,
            KeyModifiers::SHIFT,
            KeyEventKind::Press,
        );
        assert!(
            app.session.error_payload.is_none(),
            "Shift+Enter must choose the visible nonspending Edit row; hidden {} quote cannot swallow it: {covered}",
            if saved { "saved" } else { "native" }
        );
        assert!(app.session.last_error.is_none());
        assert_eq!(app.input.text(), "Retained brief to edit");
        assert!(app.focus_input);
        assert!(
            app.pending.is_none(),
            "editing must not approve or start work"
        );
        assert!(app.now_what.pending_request.is_none());
        assert_eq!(app.session.snapshot.preflights, frozen_preflights);
    }
}
#[test]
fn nonspending_recovery_over_native_quote_shift_enter_80x24() {
    nonspending_recovery_over_hidden_quote((80, 24), false);
}
#[test]
fn nonspending_recovery_over_native_quote_shift_enter_120x36() {
    nonspending_recovery_over_hidden_quote((120, 36), false);
}
#[test]
fn nonspending_recovery_over_saved_quote_shift_enter_80x24() {
    nonspending_recovery_over_hidden_quote((80, 24), true);
}
#[test]
fn nonspending_recovery_over_saved_quote_shift_enter_120x36() {
    nonspending_recovery_over_hidden_quote((120, 36), true);
}

#[test]
fn saved_quote_names_session_limit_while_calculating_and_when_ready() {
    for (width, height) in [(80, 24), (120, 36)] {
        for (mut app, _) in [
            calculating_quote(width, height, 2.0, 0.50, None),
            quoted(width, height, 2.0, 0.50),
        ] {
            let visible = draw(&mut app, width, height);
            let plain = visible
                .replace('│', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(plain.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."), "{visible}");
        }
    }
}
