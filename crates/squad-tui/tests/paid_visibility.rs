#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, widgets::preflight::PreflightView};
fn estimate(calls: u32) -> DebateEstimate {
    DebateEstimate {
        estimated_usd: 0.1234,
        reserved_usd: 0.5,
        remaining_usd: 20.0,
        model_calls: calls,
    }
}
fn debate(rounds: u32, judge: bool, opening: bool, judge_only: bool, calls: u32) -> PreflightView {
    PreflightView {
        pending: false,
        plan: PendingPreflight::Debate(DebatePreflight {
            judge_only,
            debate_id: DebateId::new(),
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: estimate(calls),
            judge_model: judge.then(|| "judge/model".into()),
            warning: None,
            confirmation_required: true,
            debaters: [Nick::new("grok").unwrap(), Nick::new("gemini").unwrap()],
            rounds,
            judge_requested: judge,
            opening_round_required: opening,
        }),
    }
}

fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, std::time::Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn paid(size: (u16, u16)) -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    a.guided.screen = None;
    a.confirmation_limit_usd = 1.0;
    a.session
        .snapshot
        .preflights
        .push(debate(3, true, false, false, 10).plan);
    a
}
fn key(a: &mut App, code: KeyCode) {
    a.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        std::time::Duration::ZERO,
    );
}
#[test]
fn invisible_preflight_never_approves_at_report_sizes() {
    for size in [(60, 20), (80, 15), (40, 24), (60, 10), (80, 10)] {
        let mut a = paid(size);
        let visible = draw(&mut a, size);
        insta::assert_snapshot!(format!("hidden_preflight_{}x{}", size.0, size.1), visible);
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none(), "{size:?}: {:?}, {visible}", a.pending);
        key(&mut a, KeyCode::Esc);
        assert!(
            matches!(a.pending, Some(Request::DebateCancel { .. })),
            "safe cancellation must remain available"
        );
    }
}
#[test]
fn latest_price_needs_a_draw_after_resize_or_new_plan() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none(), "unseen initial price approved");
        draw(&mut a, size);
        a.handle(Event::Resize(size.0, size.1 + 1), std::time::Duration::ZERO);
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none(), "resize must retire display receipt");
        draw(&mut a, (size.0, size.1 + 1));
        a.session.snapshot.preflights = vec![debate(3, true, false, false, 10).plan];
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none(), "new price needs its own draw");
        draw(&mut a, (size.0, size.1 + 1));
        key(&mut a, KeyCode::Char('y'));
        assert!(matches!(a.pending, Some(Request::DebateConfirm { .. })));
    }
}
#[test]
fn supported_preflight_keeps_all_price_fields_before_long_roster_and_draft() {
    for size in [(80, 24), (80, 25), (120, 36)] {
        let mut a = paid(size);
        a.input
            .apply(squad_tui::widgets::input::EditorAction::Insert(
                "retained draft line\n".repeat(20),
            ))
            .unwrap();
        let mut p = debate(3, true, false, false, 10).plan;
        if let PendingPreflight::Debate(plan) = &mut p {
            plan.debaters = [
                "a".repeat(32).parse().unwrap(),
                "b".repeat(32).parse().unwrap(),
            ];
        }
        // Twelve maximum-length valid unique names put Cost outside the old transcript allocation.
        let PendingPreflight::Debate(base) = p else {
            unreachable!()
        };
        a.session.snapshot.preflights = vec![PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind: ContestKind::Census,
            plan_id: base.plan_id,
            expires_at: base.expires_at,
            estimate: base.estimate,
            participants: (0..12)
                .map(|i| format!("m{i:031}").parse().unwrap())
                .collect(),
            confirmation_required: true,
            warning: None,
            settings: serde_json::json!({"passes":2,"reservedCalls":20}),
        })];
        let visible = draw(&mut a, size);
        for field in ["estimate $0.12", "reserve $0.50", "remaining $20.00"] {
            assert!(
                human_price::contains(&visible, field),
                "{size:?} missing {field}: {visible}"
            );
        }
        insta::assert_snapshot!(format!("long_roster_price_{}x{}", size.0, size.1), visible);
        key(&mut a, KeyCode::Char('y'));
        assert!(matches!(a.pending, Some(Request::ContestConfirm { .. })));
    }
}
#[test]
fn oversized_money_is_refused_without_a_partial_number() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        let PendingPreflight::Debate(plan) = &mut a.session.snapshot.preflights[0] else {
            unreachable!()
        };
        plan.estimate.estimated_usd = 1e120;
        plan.estimate.reserved_usd = 1e121;
        plan.estimate.remaining_usd = 1e122;
        let visible = draw(&mut a, size);
        assert!(
            visible.contains("needs") && !visible.contains("estimate $"),
            "{visible}"
        );
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none(), "partial price approved");
    }
}
#[test]
fn dismissing_a_covering_recovery_still_needs_the_price_redrawn() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        a.session.error_payload = Some(squad_core::router::error(
            ErrorCode::CONTEXT_TOO_LARGE,
            "A covering refusal",
        ));
        let visible = draw(&mut a, size);
        assert!(!visible.contains("estimate $"), "fixture must cover price");
        key(&mut a, KeyCode::Esc);
        key(&mut a, KeyCode::Char('y'));
        assert!(
            a.pending.is_none(),
            "a covered price was approved without redraw: {:?}",
            a.pending
        );
        draw(&mut a, size);
        key(&mut a, KeyCode::Char('y'));
        assert!(matches!(a.pending, Some(Request::DebateConfirm { .. })));
    }
}
#[test]
fn hidden_preflight_enter_chooses_safe_back() {
    for size in [(60, 20), (80, 15), (40, 24)] {
        let mut a = paid(size);
        draw(&mut a, size);
        key(&mut a, KeyCode::Enter);
        assert!(
            matches!(a.pending, Some(Request::DebateCancel { .. })),
            "{size:?}: {:?}",
            a.pending
        );
    }
}
#[test]
fn a_long_confirmation_limit_is_not_split_mid_number() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        a.confirmation_limit_usd = 1e120;
        let PendingPreflight::Debate(plan) = &mut a.session.snapshot.preflights[0] else {
            unreachable!()
        };
        plan.estimate.estimated_usd = 1e121;
        plan.estimate.reserved_usd = 1e122;
        plan.estimate.remaining_usd = 1e123;
        let visible = draw(&mut a, size);
        assert!(
            visible.contains("needs"),
            "a long monetary threshold must require adequate width: {visible}"
        );
        key(&mut a, KeyCode::Char('y'));
        assert!(a.pending.is_none());
    }
}
#[test]
fn preflight_uses_its_actual_padded_width_for_money_tokens() {
    let mut a = paid((80, 24));
    let PendingPreflight::Debate(plan) = &mut a.session.snapshot.preflights[0] else {
        unreachable!()
    };
    plan.estimate.estimated_usd = 1e55;
    plan.estimate.reserved_usd = 1e56;
    plan.estimate.remaining_usd = 1e57;
    // This huge fixture is an integral dollar value; its canonical token has two decimals.
    let amount = format!("${:.2}", plan.estimate.remaining_usd);
    let visible = draw(&mut a, (80, 24));
    assert!(
        visible.contains("needs") || human_price::contains(&visible, &amount),
        "money split inside padded value column: {visible}"
    );
    if visible.contains("needs") {
        let width: u16 = visible
            .split("needs ")
            .nth(1)
            .unwrap()
            .split('×')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        a.handle(Event::Resize(width, 24), std::time::Duration::ZERO);
        let visible = draw(&mut a, (width, 24));
        assert!(
            human_price::contains(&visible, &amount),
            "advertised width must show full token: {visible}"
        );
        key(&mut a, KeyCode::Char('y'));
        assert!(matches!(a.pending, Some(Request::DebateConfirm { .. })));
    }
}

#[test]
fn covered_preflight_leaves_export_filename_keys_to_visible_editor() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        a.export_path = Some(squad_tui::widgets::input::InputState::new());
        draw(&mut a, size);
        key(&mut a, KeyCode::Char('y'));
        assert_eq!(a.export_path.as_ref().unwrap().text(), "y");
        assert!(a.pending.is_none());
    }
}

#[test]
fn advertised_size_recovers_a_long_actual_confirmation_limit() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        a.confirmation_limit_usd = 1e100;
        let PendingPreflight::Debate(plan) = &mut a.session.snapshot.preflights[0] else {
            unreachable!()
        };
        plan.estimate.estimated_usd = 1e101;
        plan.estimate.reserved_usd = 1e102;
        plan.estimate.remaining_usd = 1e103;
        let mut visible = draw(&mut a, size);
        if visible.contains("needs ") {
            let dimensions = visible
                .split("needs ")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .trim_end_matches('.');
            let (width, height) = dimensions.split_once('×').unwrap();
            let width: u16 = width.parse().unwrap();
            let height: u16 = height.parse().unwrap();
            a.handle(Event::Resize(width, height), std::time::Duration::ZERO);
            visible = draw(&mut a, (width, height));
        }
        assert!(
            human_price::contains(&visible, &format!("${:.2}", 1e100)),
            "advertised size cannot recover actual-limit disclosure: {visible}"
        );
        key(&mut a, KeyCode::Char('y'));
        assert!(
            matches!(a.pending, Some(Request::DebateConfirm { .. })),
            "{visible}"
        );
    }
}

#[test]
fn submicro_confirmation_limit_uses_complete_bounded_text() {
    for size in [(80, 24), (120, 36)] {
        let mut a = paid(size);
        a.confirmation_limit_usd = 1e-100;
        let shown = draw(&mut a, size);
        assert!(shown.contains("<$0.000001"), "{shown}");
        assert!(
            shown.contains("recommended") && !shown.contains("needs "),
            "{shown}"
        );
        assert_eq!(a.confirmation_limit_usd, 1e-100);
        key(&mut a, KeyCode::Char('y'));
        assert!(
            matches!(a.pending, Some(Request::DebateConfirm { .. })),
            "{shown}"
        );
    }
}
