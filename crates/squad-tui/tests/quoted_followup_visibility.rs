//! Saved-result prices must be visible and intentional before FollowupApprove.
#[path = "support/human_price.rs"]
mod human_price;
#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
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
    quoted_contract(width, height, limit, estimated, disclosure, 1.25, 6.)
}
fn quoted_contract(
    width: u16,
    height: u16,
    limit: f64,
    estimated: f64,
    disclosure: Option<String>,
    ceiling: f64,
    remaining: f64,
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
            reserved_usd: ceiling,
            remaining_usd: remaining,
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
fn check_tiny(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, 2., 0.5);
    let visible = draw(&mut app, width, height);
    assert!(
        !human_price::contains(&visible, "$1.25"),
        "fixture must hide the price: {visible}"
    );
    key(&mut app, KeyCode::Char('y'));
    assert!(
        !is_approval(&app),
        "invisible saved-result quote approved at {width}x{height}: {visible}"
    );
}
#[test]
fn saved_quote_tiny_60x20() {
    check_tiny(60, 20);
}
#[test]
fn saved_quote_tiny_80x15() {
    check_tiny(80, 15);
}
#[test]
fn saved_quote_tiny_40x24() {
    check_tiny(40, 24);
}
fn check_positive(width: u16, height: u16) {
    let (mut app, authority) = quoted(width, height, 2., 0.5);
    let visible = draw(&mut app, width, height);
    for amount in ["$0.50", "$1.25", "$6.00"] {
        assert!(
            human_price::contains(&visible, amount),
            "missing {amount}: {visible}"
        );
    }
    insta::assert_snapshot!(format!("saved_quote_{width}x{height}"), visible);
    assert!(
        !visible.contains("TIP:"),
        "room text must not bleed through the quote"
    );
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(&app.pending,Some(Request::FollowupApprove { quote_request_id,fingerprint,.. }) if *quote_request_id==authority.quote_request_id && *fingerprint==authority.fingerprint)
    );
}
#[test]
fn saved_quote_visible_80x24() {
    check_positive(80, 24);
}
#[test]
fn saved_quote_visible_120x36() {
    check_positive(120, 36);
}
fn check_no_draw(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, 2., 0.5);
    key(&mut app, KeyCode::Char('y'));
    assert!(
        !is_approval(&app),
        "undrawn saved-result quote must not be approved"
    );
}
#[test]
fn saved_quote_no_draw_80x24() {
    check_no_draw(80, 24);
}
#[test]
fn saved_quote_no_draw_120x36() {
    check_no_draw(120, 36);
}
fn check_resize(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, 2., 0.5);
    draw(&mut app, width, height);
    app.handle(Event::Resize(60, 20), Duration::ZERO);
    app.handle(Event::Resize(width, height), Duration::ZERO);
    key(&mut app, KeyCode::Char('y'));
    assert!(
        !is_approval(&app),
        "resizing back must not revive a stale saved-result quote receipt"
    );
}
#[test]
fn saved_quote_resize_80x24() {
    check_resize(80, 24);
}
#[test]
fn saved_quote_resize_120x36() {
    check_resize(120, 36);
}
fn check_long_title(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, 2., 0.5);
    let menu = app.now_what.menu.as_mut().unwrap();
    let mut title = (0..60)
        .map(|i| format!("Optional saved-plan context line {i}: retained supporting evidence."))
        .collect::<Vec<_>>();
    title.extend(std::mem::take(&mut menu.title));
    menu.title = title;
    let visible = draw(&mut app, width, height);
    let full_price = ["$0.50", "$1.25", "$6.00"]
        .iter()
        .all(|amount| human_price::contains(&visible, amount));
    key(&mut app, KeyCode::Char('y'));
    assert!(
        !is_approval(&app) || full_price,
        "clipped saved-result price remains approvable: {visible}"
    );
}
#[test]
fn saved_quote_long_title_80x24() {
    check_long_title(80, 24);
}
#[test]
fn saved_quote_long_title_120x36() {
    check_long_title(120, 36);
}
fn check_zero_estimate_no_allowance(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, 0., 0.);
    let visible = draw(&mut app, width, height);
    let selected = app.now_what.menu.as_ref().unwrap().selected;
    key(&mut app, KeyCode::Enter);
    assert!(
        selected == 1 && !is_approval(&app),
        "no allowance: selected {selected}, pending {:?}; {visible}",
        app.pending
    );
}
#[test]
fn saved_quote_zero_estimate_no_allowance_80x24() {
    check_zero_estimate_no_allowance(80, 24);
}
#[test]
fn saved_quote_zero_estimate_no_allowance_120x36() {
    check_zero_estimate_no_allowance(120, 36);
}

fn check_explicit_quote_choice(width: u16, height: u16, limit: f64, estimated: f64) {
    let (mut app, authority) = quoted(width, height, limit, estimated);
    let visible = draw(&mut app, width, height);
    for amount in [format!("${estimated:.2}"), "$1.25".into(), "$6.00".into()] {
        assert!(
            human_price::contains(&visible, &amount),
            "missing {amount}: {visible}"
        );
    }
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(&app.pending,Some(Request::FollowupApprove { quote_request_id,fingerprint,.. }) if *quote_request_id==authority.quote_request_id && *fingerprint==authority.fingerprint)
    );
}
#[test]
fn saved_quote_above_limit_explicit_y_80x24() {
    check_explicit_quote_choice(80, 24, 0.01, 0.5);
}
#[test]
fn saved_quote_above_limit_explicit_y_120x36() {
    check_explicit_quote_choice(120, 36, 0.01, 0.5);
}
#[test]
fn saved_quote_no_allowance_explicit_y_80x24() {
    check_explicit_quote_choice(80, 24, 0., 0.);
}
#[test]
fn saved_quote_no_allowance_explicit_y_120x36() {
    check_explicit_quote_choice(120, 36, 0., 0.);
}

#[test]
fn paid_followup_owns_screen_and_keys_over_retained_start_screen() {
    for (width, height) in [(80, 24), (120, 36)] {
        let (mut app, _) = quoted(width, height, 2., 0.5);
        app.guided.screen = Some(squad_tui::guided::Screen::Start);
        let visible = draw(&mut app, width, height);
        assert!(human_price::contains(&visible, "$1.25"), "{visible}");
        key(&mut app, KeyCode::Char('y'));
        assert!(
            is_approval(&app),
            "visible follow-up must own its approval key"
        );
    }
}

#[test]
fn saved_followup_names_session_limit_and_separate_ledgers() {
    for (width, height) in [(80, 24), (120, 36)] {
        let (mut app, _) = quoted(width, height, 2., 0.5);
        let visible = draw(&mut app, width, height);
        let normalized = visible
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(normalized.contains("Session limit"), "{normalized}");
        assert!(normalized.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."),"{normalized}");
        assert!(!normalized.contains("daily spending limit"), "{normalized}");
        assert!(!normalized.contains("Remaining today"), "{normalized}");
    }
}

fn capped_scope(width: u16, height: u16) {
    let raw = "Today's remaining budget is a hard remaining-budget cap; the daily spending limit applies.";
    let (mut app, authority) = quoted_with_disclosure(width, height, 2., 0.5, Some(raw.into()));
    let visible = draw(&mut app, width, height);
    let normalized = visible
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        !normalized.contains("Today's remaining budget"),
        "{normalized}"
    );
    assert!(!normalized.contains("daily spending limit"), "{normalized}");
    assert!(
        normalized.contains("Session remaining is a hard remaining-budget cap"),
        "{normalized}"
    );
    assert!(
        normalized.contains("the session limit applies"),
        "{normalized}"
    );
    assert!(
        app.pending.is_none(),
        "displaying corrected scope cannot approve work"
    );
    key(&mut app, KeyCode::Char('y'));
    assert!(
        matches!(&app.pending,Some(Request::FollowupApprove {quote_request_id,fingerprint,..}) if *quote_request_id==authority.quote_request_id && *fingerprint==authority.fingerprint)
    );
}
#[test]
fn capped_scope_80x24() {
    capped_scope(80, 24);
}
#[test]
fn capped_scope_120x36() {
    capped_scope(120, 36);
}

fn modified_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    app.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
}
fn saved_quote_explicit_y_forms(width: u16, height: u16) {
    for (code, modifiers) in [
        (KeyCode::Char('y'), KeyModifiers::NONE),
        (KeyCode::Char('Y'), KeyModifiers::NONE),
        (KeyCode::Char('Y'), KeyModifiers::SHIFT),
    ] {
        let (mut app, authority) = quoted(width, height, 0.01, 0.5);
        let screen = draw(&mut app, width, height);
        assert!(
            screen.contains("[Y] Run this step"),
            "explicit row must name advertised capital Y: {screen}"
        );
        assert!(
            screen.contains("Y Run"),
            "footer must retain explicit approval: {screen}"
        );
        assert!(screen.contains("Enter Back"), "{screen}");
        let menu = app.now_what.menu.as_ref().unwrap();
        assert_eq!(
            menu.selected, menu.exit,
            "above-limit Enter must start on safe Back"
        );
        modified_key(&mut app, code, modifiers);
        let approval = app
            .pending
            .take()
            .expect("advertised explicit Y/y must approve after draw");
        assert!(
            matches!(&approval, Request::FollowupApprove { quote_request_id, fingerprint, .. }
            if *quote_request_id == authority.quote_request_id && *fingerprint == authority.fingerprint),
            "explicit key changed frozen authority: {approval:?}"
        );
        // The first request is now owned by the dispatcher; another physical
        // key before acknowledgement must not create a second paid request.
        modified_key(&mut app, code, modifiers);
        assert!(
            app.pending.is_none(),
            "repeated approval dispatched a duplicate quote"
        );
    }
}
fn saved_quote_modified_y_rejected(width: u16, height: u16) {
    for (code, modifiers) in [
        (KeyCode::Char('y'), KeyModifiers::CONTROL),
        (KeyCode::Char('y'), KeyModifiers::ALT),
        (
            KeyCode::Char('Y'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ),
        (KeyCode::Char('Y'), KeyModifiers::ALT | KeyModifiers::SHIFT),
        (KeyCode::Char('q'), KeyModifiers::SHIFT),
        (KeyCode::Char('t'), KeyModifiers::SHIFT),
        (KeyCode::Enter, KeyModifiers::SHIFT),
    ] {
        let (mut app, _) = quoted(width, height, 0.01, 0.5);
        draw(&mut app, width, height);
        modified_key(&mut app, code, modifiers);
        assert!(
            !is_approval(&app),
            "{code:?}/{modifiers:?} unexpectedly approved: {:?}",
            app.pending
        );
        assert!(
            app.now_what.confirmation.is_some(),
            "modified unrelated key changed the paid decision"
        );
    }
    let (mut unseen, _) = quoted(width, height, 0.01, 0.5);
    modified_key(&mut unseen, KeyCode::Char('Y'), KeyModifiers::SHIFT);
    assert!(
        !is_approval(&unseen),
        "undrawn Shift+Y cannot authorize a price"
    );
    let (mut safe, _) = quoted(width, height, 0.01, 0.5);
    draw(&mut safe, width, height);
    key(&mut safe, KeyCode::Enter);
    assert!(
        !is_approval(&safe),
        "Enter remains Back above the confirmation limit"
    );
    assert!(
        safe.now_what.confirmation.is_none(),
        "Enter must leave the quote decision"
    );
}
#[test]
fn saved_quote_explicit_y_forms_80x24() {
    saved_quote_explicit_y_forms(80, 24);
}
#[test]
fn saved_quote_explicit_y_forms_120x36() {
    saved_quote_explicit_y_forms(120, 36);
}
#[test]
fn saved_quote_modified_y_rejected_80x24() {
    saved_quote_modified_y_rejected(80, 24);
}
#[test]
fn saved_quote_modified_y_rejected_120x36() {
    saved_quote_modified_y_rejected(120, 36);
}

#[test]
fn ceiling_above_threshold_defaults_back_even_when_likely_cost_is_small() {
    let mut failures = Vec::new();
    for (width, height) in [(80, 24), (120, 36)] {
        let (mut app, _) = quoted_contract(width, height, 2., 0.69, None, 6.19, 150.);
        let visible = draw(&mut app, width, height);
        for amount in ["$0.69", "$6.19", "$150.00"] {
            assert!(human_price::contains(&visible, amount), "{visible}");
        }
        let selected = app.now_what.menu.as_ref().unwrap().selected;
        if app.now_what.menu.as_ref().unwrap().options[selected].action != Action::Back {
            failures.push(format!(
                "{width}x{height}: selected Run for $6.19 ceiling above $2"
            ));
        }
        if !visible
            .lines()
            .any(|line| line.contains("Back") && line.contains("(recommended)"))
        {
            failures.push(format!("{width}x{height}: Back is not recommended"));
        }
        key(&mut app, KeyCode::Enter);
        if is_approval(&app) {
            failures.push(format!(
                "{width}x{height}: Enter approved $6.19 at $2 threshold"
            ));
        }
        let (mut explicit, authority) = quoted_contract(width, height, 2., 0.69, None, 6.19, 150.);
        let _ = draw(&mut explicit, width, height);
        key(&mut explicit, KeyCode::Char('y'));
        assert!(
            matches!(explicit.pending,Some(Request::FollowupApprove{quote_request_id,..}) if quote_request_id==authority.quote_request_id)
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn quote_acknowledgement_recomputes_one_stable_recommendation() {
    for (width, height) in [(80, 24), (120, 36)] {
        for (limit, expected) in [(2., 0), (0.01, 1)] {
            let (mut app, _) = quoted(width, height, limit, 0.5);
            assert_eq!(
                app.now_what.menu.as_ref().unwrap().recommended,
                Some(expected)
            );
            let frame = draw(&mut app, width, height);
            assert_eq!(frame.matches("(recommended)").count(), 1, "{frame}");
            key(&mut app, KeyCode::Down);
            assert_eq!(
                app.now_what.menu.as_ref().unwrap().recommended,
                Some(expected)
            );
            assert!(app.pending.is_none());
        }
    }
}
