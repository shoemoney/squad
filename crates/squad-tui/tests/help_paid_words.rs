//! Paid help must use the same allowance, funds and scope policy as the footer.
#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, help::HelpContext, widgets::help::HelpState};

fn app(size: (u16, u16)) -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.screen = None;
    app.guided.enabled = false;
    app.confirmation_limit_usd = 2.;
    app
}
fn plan(owner: ContestId, likely: f64) -> ContestPreflight {
    ContestPreflight {
        contest_id: owner,
        kind: ContestKind::Tune,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: likely,
            reserved_usd: 0.75,
            remaining_usd: 10.,
            model_calls: 3,
        },
        participants: ["alpha", "beta", "gamma"]
            .map(|nick| nick.parse().unwrap())
            .into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({}),
    }
}
fn render(state: &HelpState, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::widgets::help::render(state, frame.area(), frame.buffer_mut()))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}
fn paid_words(size: (u16, u16)) {
    for (limit, estimate, reserve, remaining, runs, shown_estimate) in [
        (2., 0.000001, 0.000009, 10., true, "$0.000001"),
        (0.1, 0.5, 0.75, 10., false, "$0.50"),
        (0., 0., 0.75, 10., false, "$0.00"),
        (2., 0.5, 0.75, 0.1, false, "$0.50"),
    ] {
        let mut app = app(size);
        app.confirmation_limit_usd = limit;
        let mut pending = plan(ContestId::new(), estimate);
        pending.estimate.reserved_usd = reserve;
        pending.estimate.remaining_usd = remaining;
        app.session.snapshot.preflights = vec![PendingPreflight::Contest(pending)];
        let help = HelpState::from_app(&app, HelpContext::Confirm);
        let notice = help.notice.as_deref().unwrap();
        assert!(
            human_price::contains(notice, &format!("Expected cost: {shown_estimate}")),
            "precise cost: {notice}"
        );
        assert!(
            notice.contains("session remaining:"),
            "name remaining scope: {notice}"
        );
        assert!(notice.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."), "scope: {notice}");
        assert!(
            notice.contains("complete price on screen"),
            "visible approval prerequisite: {notice}"
        );
        assert_eq!(
            notice.contains("Run (recommended)"),
            runs,
            "exact default policy: {notice}"
        );
        assert_eq!(
            notice.contains("Back (recommended)"),
            !runs,
            "exact safe default: {notice}"
        );
        let recommendations = notice.matches("(recommended)").count();
        assert_eq!(recommendations, 1, "one recommended choice: {notice}");
        assert!(!notice.contains("daily budget"), "old scope: {notice}");
        assert!(!render(&help, size).is_empty());
    }
}
fn followup_policy(size: (u16, u16)) {
    use squad_tui::{
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    for (limit, estimated, reserved, remaining, safe) in [
        (0., 0., 0.75, 10., true),
        (2., 0.5, 0.75, 0.1, true),
        (2., 0.5, 0.75, 10., false),
    ] {
        let mut app = app(size);
        app.confirmation_limit_usd = limit;
        app.now_what.confirmation = Some(Action::BlowUp);
        app.now_what.quoted_cost = Some(DebateEstimate {
            estimated_usd: estimated,
            reserved_usd: reserved,
            remaining_usd: remaining,
            model_calls: 3,
        });
        app.now_what.menu = Some(Menu::new(
            vec!["Review next step".into()],
            vec![OptionRow {
                key: 'b',
                label: "Back".into(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: Action::Back,
            }],
            0,
        ));
        let help = HelpState::from_app(&app, HelpContext::FollowupConfirm);
        let notice = help.notice.as_deref().unwrap();
        assert_eq!(
            notice.contains("Enter goes back"),
            safe,
            "follow-up policy must match its footer: {notice}"
        );
        assert_eq!(
            notice.contains("Enter chooses the highlighted option"),
            !safe,
            "follow-up policy: {notice}"
        );
        assert!(!render(&help, size).is_empty());
    }
}
#[test]
fn paid_help_names_scope_and_exact_default_80x24() {
    paid_words((80, 24));
}
#[test]
fn paid_help_names_scope_and_exact_default_120x36() {
    paid_words((120, 36));
}
#[test]
fn followup_help_matches_allowance_and_reservation_policy_80x24() {
    followup_policy((80, 24));
}
#[test]
fn followup_help_matches_allowance_and_reservation_policy_120x36() {
    followup_policy((120, 36));
}
