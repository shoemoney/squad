//! Human money rounding belongs to display; raw quote authority stays exact.
#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{ColorTier, Palette, TerminalCaps},
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
    widgets::budget,
};
use std::{path::PathBuf, time::Duration};

#[derive(Clone, Copy)]
struct PriceCase {
    estimated: f64,
    reserved: f64,
    remaining: f64,
    shown: [&'static str; 3],
}
const CASES: [PriceCase; 5] = [
    PriceCase {
        estimated: 0.003412345,
        reserved: 0.004999,
        remaining: 0.004999,
        shown: ["$0.0034", "$0.004999", "$0.004999"],
    },
    PriceCase {
        estimated: 0.004999,
        reserved: 0.004999,
        remaining: 0.004999,
        shown: ["$0.004999", "$0.004999", "$0.004999"],
    },
    PriceCase {
        estimated: 0.34,
        reserved: 1.240001,
        remaining: 2.329999,
        shown: ["$0.34", "$1.25", "$2.32"],
    },
    PriceCase {
        estimated: 0.000001,
        reserved: 0.000001,
        remaining: 0.001,
        shown: ["$0.000001", "$0.000001", "$0.0010"],
    },
    PriceCase {
        estimated: 0.0034,
        reserved: 0.004999,
        remaining: 0.004999,
        shown: ["$0.0034", "$0.004999", "$0.004999"],
    },
];
impl PriceCase {
    fn estimate(self) -> DebateEstimate {
        DebateEstimate {
            estimated_usd: self.estimated,
            reserved_usd: self.reserved,
            remaining_usd: self.remaining,
            model_calls: 9,
        }
    }
}
fn app(size: (u16, u16)) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.confirmation_limit_usd = 2.;
    app.session.snapshot.context.roster = (0..4)
        .map(|index| format!("member{index}").parse().unwrap())
        .collect();
    app
}
fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn buffer_text(buffer: &Buffer, width: u16) -> String {
    buffer
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn draw(app: &mut App, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    buffer_text(terminal.backend().buffer(), size.0)
}
fn price_tokens(screen: &str) -> Vec<String> {
    // Compare full tokens, not prefixes: $0.340000 must not satisfy $0.34.
    screen
        .split_whitespace()
        .filter_map(|token| {
            let start = token.find('$')?;
            let tail = &token[start..];
            let end = tail
                .char_indices()
                .skip(1)
                .find(|(_, ch)| !ch.is_ascii_digit() && *ch != '.')
                .map_or(tail.len(), |(index, _)| index);
            Some(tail[..end].trim_end_matches('.').to_owned())
        })
        .collect()
}
fn assert_prices(screen: &str, expected: &[&str]) {
    assert!(
        !screen.contains("Window too small"),
        "supported quote must fit: {screen}"
    );
    let actual = price_tokens(screen);
    for expected in expected {
        assert!(
            actual.iter().any(|price| price == expected),
            "complete price {expected} missing from {actual:?}: {screen}"
        );
    }
    for obsolete in ["$0.340000", "$0.001000"] {
        assert!(
            !actual.iter().any(|price| price == obsolete),
            "noncanonical human price {obsolete}: {screen}"
        );
    }
}
fn plan(case: PriceCase, guided: bool) -> PendingPreflight {
    let settings = if guided {
        let first = if case.estimated == 0.34 {
            0.340001
        } else {
            case.estimated
        };
        // Five independently bounded stages, with a truthful summed full path.
        serde_json::json!({"worstCaseUsd":case.reserved,"guidedChain":{
            "stages":[
                {"stage":"tournament","firstPassBoundUsd":first,"reservedUsd":case.reserved,"unavailable":null},
                {"stage":"attack","firstPassBoundUsd":0.000001,"reservedUsd":0.000001,"unavailable":null},
                {"stage":"patch","firstPassBoundUsd":0.000001,"reservedUsd":0.000001,"unavailable":null},
                {"stage":"nancy","firstPassBoundUsd":0.000001,"reservedUsd":0.000001,"unavailable":null},
                {"stage":"prd","firstPassBoundUsd":0.000001,"reservedUsd":0.000001,"unavailable":null}],
            "reservedUsd":case.reserved + 0.000004,"remainingUsd":case.remaining,
            "affordable":case.reserved + 0.000004 <= case.remaining,
            "nextStageAffordable":true,"method":"Offline bounded stage fixture."}})
    } else {
        serde_json::json!({"worstCaseUsd":case.reserved})
    };
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: case.estimate(),
        participants: ["member0", "member1", "member2"]
            .map(|nick| nick.parse().unwrap())
            .into(),
        confirmation_required: true,
        warning: None,
        settings,
    })
}
fn admission_frames(size: (u16, u16), guided: bool) {
    for case in CASES {
        let mut app = app(size);
        app.guided.enabled = guided;
        let plan = plan(case, guided);
        let PendingPreflight::Contest(frozen) = &plan else {
            unreachable!()
        };
        let identity = frozen.plan_id;
        app.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan.clone(),
            cursor: Cursor::new(1).unwrap(),
        });
        key(&mut app, KeyCode::Char(if guided { '3' } else { 'y' }));
        assert!(
            app.pending.is_none(),
            "undrawn quote must not gain authority"
        );
        let screen = draw(&mut app, size);
        let expected = if guided && case.estimated == 0.34 {
            ["$0.34", "$1.240001", "$2.329999"]
        } else {
            case.shown
        };
        assert_prices(&screen, &expected);
        if guided && case.estimated == 0.34 {
            assert!(
                screen.contains("Tournament: Likely $0.34; at most $1.240001"),
                "headline and matching stage ceiling must share the same token: {screen}"
            );
        }
        if guided {
            assert!(
                screen.contains("Planned full-attempt bounds: upper limits, not charges."),
                "{screen}"
            );
            if case.estimated == 0.34 {
                assert!(
                    screen.contains("tournament: first-pass bound $0.35; all attempts $1.240001"),
                    "both stage BOUNDS round up, unlike likely cost: {screen}"
                );
            }
        }
        assert_eq!(
            app.cost_review(),
            Some(&plan),
            "display must preserve every raw plan field"
        );
        key(&mut app, KeyCode::Char(if guided { '3' } else { 'y' }));
        assert!(
            matches!(app.pending, Some(Request::ContestConfirm { plan_id, .. }) if plan_id == identity),
            "drawn quote approval changed plan identity: {:?}",
            app.pending
        );
    }
}
fn quoted_followup(size: (u16, u16), case: PriceCase) -> (App, FollowupQuoteAuthority) {
    let mut app = app(size);
    app.session.snapshot.models = (0..4)
        .map(|index| Actor::Member(format!("member{index}").parse().unwrap()))
        .chain(std::iter::once(Actor::Judge))
        .map(|nick| Model {
            nick,
            requested_slug: "fixture/member".parse().unwrap(),
            resolved_slug: "fixture/member".parse().unwrap(),
            roster_order: Some(0),
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
            resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
        })
        .collect();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Offline money fixture".into(),
        rematch_prompt: "Offline money fixture".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("member0".into()),
        members: (0..4).map(|index| format!("member{index}")).collect(),
        saved: Some(SavedResult {
            path: PathBuf::from("human-money-followup.md"),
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
        panic!("explicit saved-result action must request a read-only quote")
    };
    let authority = FollowupQuoteAuthority {
        tournament: None,
        quote_request_id: request_id,
        fingerprint: "ab".repeat(32),
        disclosure: None,
    };
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(authority.clone()),
        estimate: case.estimate(),
    }));
    (app, authority)
}
fn followup_frames(size: (u16, u16)) {
    for case in CASES {
        let (mut app, authority) = quoted_followup(size, case);
        if case.shown[0] == "$0.34" {
            assert!(
                app.now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .title
                    .iter()
                    .any(|line| line.contains("Likely $0.34; at most $1.25")),
                "ordinary whole-cent copy must satisfy the original stage-admission contract"
            );
        }
        key(&mut app, KeyCode::Char('y'));
        assert!(app.pending.is_none(), "undrawn follow-up must not approve");
        let screen = draw(&mut app, size);
        assert_prices(&screen, &case.shown);
        assert_eq!(
            app.now_what.quoted_cost.as_ref(),
            Some(&case.estimate()),
            "display must retain the exact raw estimate"
        );
        key(&mut app, KeyCode::Char('y'));
        assert!(
            matches!(&app.pending, Some(Request::FollowupApprove { quote_request_id, fingerprint, .. })
            if *quote_request_id == authority.quote_request_id && *fingerprint == authority.fingerprint),
            "formatting must preserve received quote identity: {:?}",
            app.pending
        );
    }
}
fn budget_frames(size: (u16, u16)) {
    for (view, expected) in [
        (
            budget::DailySpendView {
                actual: Some(14_999),
                pending: Some(1),
                max: Some(14_999),
                ..Default::default()
            },
            vec!["$0.015", "$0.000001", "$0.00"],
        ),
        (
            budget::DailySpendView {
                actual: Some(14_999),
                pending: Some(14_999),
                max: Some(30_000),
                ..Default::default()
            },
            vec!["$0.014999", "$0.03", "$0.000002"],
        ),
        (
            budget::DailySpendView {
                actual: Some(340_000),
                pending: Some(1_240_001),
                max: Some(3_910_000),
                ..Default::default()
            },
            vec!["$0.34", "$1.25", "$3.91", "$2.32"],
        ),
        (
            budget::DailySpendView {
                actual: Some(1),
                pending: Some(4_999),
                max: Some(9_999),
                ..Default::default()
            },
            vec!["$0.000001", "$0.004999", "$0.009999"],
        ),
        (
            budget::DailySpendView {
                actual: Some(0),
                pending: Some(1_000),
                max: Some(2_000),
                ..Default::default()
            },
            vec!["$0.00", "$0.0010", "$0.0020"],
        ),
    ] {
        let frozen = view.clone();
        let mut buffer = Buffer::empty(Rect::new(0, 0, size.0, size.1));
        budget::render(
            &view,
            buffer.area,
            &mut buffer,
            &Palette::new(ColorTier::NoColor),
        );
        assert_prices(&buffer_text(&buffer, size.0), &expected);
        assert_eq!(
            view, frozen,
            "formatting must not alter ledger microdollars"
        );
    }
}
#[test]
fn native_human_money_80x24() {
    admission_frames((80, 24), false);
}
#[test]
fn native_human_money_120x36() {
    admission_frames((120, 36), false);
}
#[test]
fn guided_human_money_80x24() {
    admission_frames((80, 24), true);
}
#[test]
fn guided_human_money_120x36() {
    admission_frames((120, 36), true);
}
#[test]
fn followup_human_money_80x24() {
    followup_frames((80, 24));
}
#[test]
fn followup_human_money_120x36() {
    followup_frames((120, 36));
}
#[test]
fn budget_human_money_80x24() {
    budget_frames((80, 24));
}
#[test]
fn budget_human_money_120x36() {
    budget_frames((120, 36));
}

fn five_stage_sum(size: (u16, u16)) {
    let case = PriceCase {
        estimated: 0.01,
        reserved: 0.010001,
        remaining: 1.,
        shown: ["$0.01", "$0.02", "$1.00"],
    };
    let mut frozen = plan(case, true);
    let PendingPreflight::Contest(ref mut p) = frozen else {
        unreachable!()
    };
    let stages = ["tournament","attack","patch","nancy","prd"].map(|stage| serde_json::json!({"stage":stage,"firstPassBoundUsd":0.010001,"reservedUsd":0.010001,"unavailable":null}));
    p.settings["guidedChain"]["stages"] = serde_json::json!(stages);
    p.settings["guidedChain"]["reservedUsd"] = serde_json::json!(0.050005);
    p.settings["guidedChain"]["remainingUsd"] = serde_json::json!(1.);
    p.settings["guidedChain"]["affordable"] = serde_json::json!(true);
    let mut app = app(size);
    app.guided.enabled = true;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: frozen.clone(),
        cursor: Cursor::new(1).unwrap(),
    });
    let screen = draw(&mut app, size);
    assert!(screen.contains("full path at most $0.050005"), "{screen}");
    for stage in ["tournament", "attack", "patch", "nancy", "prd"] {
        assert!(
            screen
                .lines()
                .any(|line| line.contains(&format!("{stage}:"))
                    && line.contains("first-pass bound $0.010001; all attempts $0.010001")),
            "{screen}"
        );
    }
    assert_eq!(app.cost_review(), Some(&frozen));
    assert!(app.pending.is_none());
}
#[test]
fn guided_stage_parts_add_up_80x24() {
    five_stage_sum((80, 24));
}
#[test]
fn guided_stage_parts_add_up_120x36() {
    five_stage_sum((120, 36));
}

fn partial_stage_mapping(size: (u16, u16)) {
    let case = PriceCase {
        estimated: 0.34,
        reserved: 1.,
        remaining: 4.,
        shown: ["$0.34", "$1.00", "$4.00"],
    };
    let mut frozen = plan(case, true);
    let PendingPreflight::Contest(ref mut p) = frozen else {
        unreachable!()
    };
    p.settings["guidedChain"]["stages"] = serde_json::json!([
        {"stage":"tournament","firstPassBoundUsd":null,"reservedUsd":null,"unavailable":"No quote"},
        {"stage":"attack","firstPassBoundUsd":1.,"reservedUsd":1.,"unavailable":null},
        {"stage":"patch","firstPassBoundUsd":2.,"reservedUsd":2.,"unavailable":null}]);
    p.settings["guidedChain"]["reservedUsd"] = serde_json::json!(3.);
    let mut app = app(size);
    app.guided.enabled = true;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: frozen.clone(),
        cursor: Cursor::new(1).unwrap(),
    });
    let screen = draw(&mut app, size);
    assert!(screen.contains("tournament: cannot quote"), "{screen}");
    assert!(
        screen.contains("attack: first-pass bound $1.00; all attempts $1.00"),
        "{screen}"
    );
    assert!(
        screen.contains("patch: first-pass bound $2.00; all attempts $2.00"),
        "{screen}"
    );
    assert_eq!(app.cost_review(), Some(&frozen));
}
#[test]
fn unavailable_stage_keeps_price_identity_80x24() {
    partial_stage_mapping((80, 24));
}
#[test]
fn unavailable_stage_keeps_price_identity_120x36() {
    partial_stage_mapping((120, 36));
}

fn threshold_relation(size: (u16, u16)) {
    let case = PriceCase {
        estimated: 0.009999,
        reserved: 0.010002,
        remaining: 1.,
        shown: ["$0.01", "$0.02", "$1.00"],
    };
    let mut app = app(size);
    app.confirmation_limit_usd = 0.010001;
    let frozen = plan(case, false);
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: frozen.clone(),
        cursor: Cursor::new(1).unwrap(),
    });
    let screen = draw(&mut app, size);
    let unbordered: String = screen
        .chars()
        .map(|ch| {
            if ('\u{2500}'..='\u{257f}').contains(&ch) {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let plain = unbordered.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        plain.contains("ceiling $0.010002 is above your $0.010001 contest confirmation limit"),
        "{screen}"
    );
    assert_eq!(app.cost_review(), Some(&frozen));
    key(&mut app, KeyCode::Enter);
    assert!(
        !matches!(app.pending, Some(Request::ContestConfirm { .. })),
        "Enter must keep its existing safe policy"
    );
}
#[test]
fn exact_threshold_relation_80x24() {
    threshold_relation((80, 24));
}
#[test]
fn exact_threshold_relation_120x36() {
    threshold_relation((120, 36));
}

fn unpriced_total_relation(size: (u16, u16)) {
    let case = PriceCase {
        estimated: 0.0034,
        reserved: 0.004999,
        remaining: 0.004999,
        shown: ["$0.0034", "$0.004999", "$0.004999"],
    };
    let mut frozen = plan(case, true);
    let PendingPreflight::Contest(ref mut p) = frozen else {
        unreachable!()
    };
    p.settings["guidedChain"]["stages"] = serde_json::json!([
        {"stage":"tournament","firstPassBoundUsd":null,"reservedUsd":null,"unavailable":"No quote"},
        {"stage":"attack","firstPassBoundUsd":0.001,"reservedUsd":0.001,"unavailable":null},
        {"stage":"patch","firstPassBoundUsd":0.003999,"reservedUsd":0.003999,"unavailable":null}]);
    p.settings["guidedChain"]["reservedUsd"] = serde_json::json!(0.004999);
    p.settings["guidedChain"]["remainingUsd"] = serde_json::json!(0.004999);
    p.settings["guidedChain"]["affordable"] = serde_json::json!(false);
    let mut app = app(size);
    app.guided.enabled = true;
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: frozen.clone(),
        cursor: Cursor::new(1).unwrap(),
    });
    let screen = draw(&mut app, size);
    let unbordered: String = screen
        .chars()
        .map(|ch| {
            if ('\u{2500}'..='\u{257f}').contains(&ch) {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let plain = unbordered.split_whitespace().collect::<Vec<_>>().join(" ");
    for sentence in [
        "Session remaining $0.004999 · full path at most $0.004999.",
        "The full path is not ready for approval; quote stages separately.",
    ] {
        assert!(plain.contains(sentence), "{screen}");
    }
    assert_eq!(app.cost_review(), Some(&frozen));
    assert!(app.pending.is_none());
}
#[test]
fn unpriced_stage_repeats_the_exact_total_80x24() {
    unpriced_total_relation((80, 24));
}
#[test]
fn unpriced_stage_repeats_the_exact_total_120x36() {
    unpriced_total_relation((120, 36));
}

fn differing_headline_is_not_replaced_by_a_forecast_stage(size: (u16, u16)) {
    let case = PriceCase {
        estimated: 0.34,
        reserved: 1.24,
        remaining: 2.329999,
        shown: ["$0.34", "$1.24", "$2.32"],
    };
    let mut frozen = plan(case, true);
    if let PendingPreflight::Contest(p) = &mut frozen {
        p.settings["guidedChain"]["stages"][0]["reservedUsd"] = serde_json::json!(0.5);
        p.settings["guidedChain"]["reservedUsd"] = serde_json::json!(0.500004);
    }
    let mut a = app(size);
    a.guided.enabled = true;
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: frozen.clone(),
        cursor: Cursor::new(1).unwrap(),
    });
    let frame = draw(&mut a, size);
    assert!(
        frame.contains("Tournament: Likely $0.34; at most $1.24"),
        "{frame}"
    );
    assert_eq!(a.cost_review(), Some(&frozen));
}
#[test]
fn differing_guided_headline_80x24() {
    differing_headline_is_not_replaced_by_a_forecast_stage((80, 24));
}
#[test]
fn differing_guided_headline_120x36() {
    differing_headline_is_not_replaced_by_a_forecast_stage((120, 36));
}
