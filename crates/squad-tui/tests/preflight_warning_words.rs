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
    for amount in ["$0.003000", "$0.006000", "$0.009000"] {
        assert!(visible.contains(amount), "{visible}");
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
