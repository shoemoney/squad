#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::*;
use squad_tui::{
    fx::ColorTier,
    theme::Theme,
    widgets::preflight::{PreflightView, render_themed_with_limit},
};
const RAW: &str = "Expected cost is a forecast. Reservations grow before bounded calls; the tournament can stop at the daily cap. Room history is frozen when you submit the brief.";
fn contract(size: (u16, u16)) {
    let view = PreflightView {
        pending: false,
        plan: PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::Tournament,
            plan_id: PlanId::new(),
            expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.003,
                reserved_usd: 0.006,
                remaining_usd: 0.009,
                model_calls: 3,
            },
            participants: ["alpha", "beta", "gamma"]
                .map(|n| n.parse().unwrap())
                .into(),
            confirmation_required: true,
            warning: Some(Text::new(RAW).unwrap()),
            settings: serde_json::json!({}),
        }),
    };
    let area = Rect::new(0, 0, size.0, size.1);
    let mut buffer = Buffer::empty(area);
    assert!(render_themed_with_limit(
        &view,
        "",
        area,
        &mut buffer,
        &Theme::new(ColorTier::NoColor),
        true,
        2.
    ));
    let visible = buffer
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let normalized = visible
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(!normalized.contains("daily cap"), "{visible}");
    assert!(
        normalized.contains("tournament can stop at the session limit"),
        "{visible}"
    );
    for amount in ["$0.0030", "$0.0060", "$0.0090"] {
        assert!(human_price::contains(&visible, amount), "{visible}");
    }
    let PendingPreflight::Contest(plan) = &view.plan else {
        unreachable!()
    };
    assert_eq!(
        plan.warning.as_ref().unwrap().as_str(),
        RAW,
        "stored evidence remains compatible"
    );
}
#[test]
fn warning_scope_80x24() {
    contract((80, 24));
}
#[test]
fn warning_scope_120x36() {
    contract((120, 36));
}

// Core preserves this diagnostic in the frozen plan. Its key advice is not a
// TUI contract: Enter also depends on the current confirmation allowance.
const CHANGED_FACT: &str = "The approval fingerprint does not match the authoritative quote.";
const CHANGED_WARNING: &str = "The approval fingerprint does not match the authoritative quote. Review this current frozen plan; Enter confirms, Esc cancels.";

fn changed_stage_contract(
    size: (u16, u16),
    limit: f64,
    requires_confirmation: bool,
    enter_runs: bool,
) {
    let view = PreflightView {
        pending: false,
        plan: PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::Tournament,
            plan_id: PlanId::new(),
            expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.003,
                reserved_usd: 0.006,
                remaining_usd: 0.009,
                model_calls: 3,
            },
            participants: ["alpha", "beta", "gamma"]
                .map(|n| n.parse().unwrap())
                .into(),
            confirmation_required: requires_confirmation,
            warning: Some(Text::new(CHANGED_WARNING).unwrap()),
            settings: serde_json::json!({}),
        }),
    };
    assert_eq!(view.enter_runs(limit), enter_runs);
    // The plain rendering is also used to build the aligned warning table.
    let plain = view.text();
    assert!(!plain.contains("Enter confirms"), "{plain}");
    assert!(plain.contains(CHANGED_FACT), "{plain}");
    let area = Rect::new(0, 0, size.0, size.1);
    let mut buffer = Buffer::empty(area);
    assert!(render_themed_with_limit(
        &view,
        "",
        area,
        &mut buffer,
        &Theme::new(ColorTier::NoColor),
        view.enter_runs(limit),
        limit,
    ));
    let visible = buffer
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let normalized = visible
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(!normalized.contains("Enter confirms"), "{visible}");
    assert!(normalized.contains(CHANGED_FACT), "{visible}");
    if enter_runs {
        assert!(visible.contains("Enter/Y: Run (recommended)"), "{visible}");
        assert!(!visible.contains("Enter: Back"), "{visible}");
    } else {
        assert!(visible.contains("Enter: Back (recommended)"), "{visible}");
        assert!(visible.contains("Y Run"), "{visible}");
        assert!(!visible.contains("Enter/Y: Run"), "{visible}");
    }
    let PendingPreflight::Contest(plan) = &view.plan else {
        unreachable!()
    };
    assert_eq!(plan.warning.as_ref().unwrap().as_str(), CHANGED_WARNING);
}

#[test]
fn changed_stage_inside_limit_80x24() {
    changed_stage_contract((80, 24), 0.01, false, true);
    changed_stage_contract((80, 24), 0.01, true, false);
}
#[test]
fn changed_stage_inside_limit_120x36() {
    changed_stage_contract((120, 36), 0.01, false, true);
    changed_stage_contract((120, 36), 0.01, true, false);
}
#[test]
fn changed_stage_above_limit_80x24() {
    changed_stage_contract((80, 24), 0.001, false, false);
}
#[test]
fn changed_stage_above_limit_120x36() {
    changed_stage_contract((120, 36), 0.001, false, false);
}
#[test]
fn changed_stage_without_limit_80x24() {
    changed_stage_contract((80, 24), 0.0, false, false);
}
#[test]
fn changed_stage_without_limit_120x36() {
    changed_stage_contract((120, 36), 0.0, false, false);
}
