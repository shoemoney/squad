//! Preflight display: authoritative call counts per mode, confirmation bound to
//! the plan identity, post-pick context and status restoration.
#[path = "support/human_price.rs"]
mod human_price;
use serde_json::json;
use squad_protocol::*;
use squad_tui::{
    actions,
    widgets::preflight::{PostPick, PreflightView, restored_status},
};

fn nicks(n: usize) -> Vec<MemberNick> {
    (0..n)
        .map(|i| Nick::new(&format!("m{i}")).unwrap())
        .collect()
}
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
fn contest(kind: ContestKind, n: usize, calls: u32, settings: serde_json::Value) -> PreflightView {
    PreflightView {
        pending: false,
        plan: PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind,
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: estimate(calls),
            participants: nicks(n),
            confirmation_required: true,
            warning: None,
            settings,
        }),
    }
}

// Formulas from the README table, local to the test so the widget never needs them.
fn debate_calls(r: u32, opening: bool, judge: bool) -> u32 {
    2 * (r + u32::from(opening)) + if judge { r + 1 } else { 0 }
}

#[test]
fn debate_shows_core_count_with_round_scoring_per_configured_round() {
    for (r, opening, judge) in [
        (3, false, true),
        (3, true, true),
        (2, true, false),
        (5, false, false),
    ] {
        let calls = debate_calls(r, opening, judge);
        let text = debate(r, judge, opening, false, calls).text();
        assert!(text.contains(&format!("{calls} calls")), "{text}");
        if judge {
            assert!(
                text.contains(&format!("{r} round-scoring judge calls")),
                "{text}"
            );
            assert!(text.contains("1 final judging call"));
        } else {
            assert!(text.contains("no judge calls"));
        }
        assert!(text.contains("grok vs gemini"));
        assert!(text.contains(&format!("{r} rounds")));
        assert!(text.contains(&format!("opening {opening}")));
    }
}

#[test]
fn judge_only_preflight_has_no_round_scoring() {
    let text = debate(3, true, false, true, 1).text();
    assert!(text.contains("judge only"));
    assert!(text.contains("1 calls"));
    assert!(!text.contains("round-scoring judge calls"));
}

#[test]
fn tournament_shows_k_plus_down_to_two_answers_and_k_minus_one_judges() {
    for k in 2..=6u32 {
        let answers: u32 = (2..=k).sum();
        let total = answers + (k - 1);
        assert_eq!(total, (2..=k).map(|n| n + 1).sum::<u32>());
        let text = contest(ContestKind::Tournament, k as usize, total, json!({})).text();
        assert!(text.contains(&format!("{total} calls")));
        assert!(
            text.contains(&format!("{answers} answer calls · {} judge calls", k - 1)),
            "{text}"
        );
    }
}

#[test]
fn grill_shows_rounds_times_two_grillers_plus_one() {
    let (r, g) = (3u32, 3u32);
    let text = contest(
        ContestKind::Grill,
        (g + 1) as usize,
        r * (2 * g + 1),
        json!({"totalRounds": r}),
    )
    .text();
    assert!(text.contains("21 calls"));
    assert!(text.contains("3 rounds × (3 grillers × 2 + 1) calls"));
    assert!(text.contains("leader m0"));
}

#[test]
fn census_shows_passes_and_reserved_attempts() {
    let (p, m) = (2u32, 4u32);
    let text = contest(
        ContestKind::Census,
        m as usize,
        p * (2 * m + 2),
        json!({"passes": p, "reservedCalls": p * (4 * m + 6)}),
    )
    .text();
    assert!(text.contains("20 calls"));
    assert!(text.contains("2 passes"));
    assert!(text.contains("44 reserved attempts"));
    assert!(text.contains("2 passes × (4 members × 2 + 2) calls"));
}

#[test]
fn crosscheck_shows_optional_extraction_call() {
    let m = 3u32;
    for extraction in [false, true] {
        let calls = 2 * m + 4 + u32::from(extraction);
        let text = contest(
            ContestKind::Crosscheck,
            m as usize,
            calls,
            json!({"extractionRequired": extraction}),
        )
        .text();
        assert!(text.contains(&format!("{calls} calls")));
        assert!(
            text.contains(if extraction {
                "extraction call included"
            } else {
                "extraction call not needed"
            }),
            "{text}"
        );
    }
}

#[test]
fn survey_distinguishes_new_and_existing_answers() {
    let m = 3u32;
    let new = contest(
        ContestKind::Survey,
        m as usize,
        3 * m + 2,
        json!({"collect": ["m0","m1","m2"]}),
    )
    .text();
    assert!(
        new.contains("11 calls") && new.contains("collecting 3 new answers"),
        "{new}"
    );
    let existing = contest(
        ContestKind::Survey,
        m as usize,
        2 * m + 2,
        json!({"collect": []}),
    )
    .text();
    assert!(
        existing.contains("8 calls") && existing.contains("using existing answers"),
        "{existing}"
    );
}

#[test]
fn probe_shows_adjusted_participant_count_and_estimate() {
    let m = 4u32;
    let text = contest(ContestKind::Probe, m as usize, 3 * m / 2 + 1, json!({})).text();
    assert!(text.contains("7 calls"));
    assert!(text.contains("4 participants after adjustment"));
    assert!(
        human_price::contains(&text, "estimate $0.12")
            && human_price::contains(&text, "remaining $20.00")
    );
}

#[test]
fn controls_bind_to_plan_identity_and_pending_state_blocks_them() {
    let view = debate(3, true, false, false, 10);
    assert!(
        view.text()
            .ends_with("▶ [Enter: Back (recommended)] · Y Run · Esc/n/q Back")
    );
    let Request::DebateConfirm { plan_id, .. } = actions::preflight(&view.plan, true) else {
        panic!()
    };
    assert_eq!(plan_id, contest_plan_id(&view.plan));
    assert!(matches!(
        actions::preflight(&view.plan, false),
        Request::DebateCancel { plan_id: p, .. } if p == contest_plan_id(&view.plan)
    ));
    let mut pending = view.clone();
    pending.pending = true;
    assert!(pending.text().ends_with("Waiting for acknowledgement…"));
    let mut auto = contest(ContestKind::Probe, 2, 4, json!({}));
    if let PendingPreflight::Contest(p) = &mut auto.plan {
        p.confirmation_required = false;
    }
    assert!(auto.text().ends_with("Core auto-confirmed"));
}

#[test]
fn post_pick_shows_selected_sources_default_judging_and_excluded_billing() {
    let view = debate(3, true, false, false, 10);
    let debate_pick = PostPick {
        picked: vec!["grok".into(), "gemini".into()],
        grill: false,
        judge_default: true,
        billed_collection_answers: 4,
    };
    let text = view.text_with(Some(&debate_pick));
    assert!(text.contains("Solutions from grok and gemini"));
    assert!(text.contains("Judging requested by default"));
    assert!(text.contains("4 collection answers already billed · excluded from this estimate"));
    let grill = PostPick {
        picked: vec!["claude".into()],
        grill: true,
        judge_default: false,
        billed_collection_answers: 0,
    };
    let text = contest(ContestKind::Grill, 3, 9, json!({"totalRounds": 2})).text_with(Some(&grill));
    assert!(text.contains("Grill leader claude"));
    assert!(!text.contains("excluded from this estimate"));
}

#[test]
fn cancel_and_expiry_restore_prior_status_but_confirmation_does_not() {
    assert_eq!(
        restored_status(&PreflightStatus::Cancelled, "Debate idle"),
        Some("Debate idle")
    );
    assert_eq!(
        restored_status(&PreflightStatus::Expired, "Debate idle"),
        Some("Debate idle")
    );
    assert_eq!(
        restored_status(&PreflightStatus::Confirmed, "Debate idle"),
        None
    );
    assert_eq!(
        restored_status(&PreflightStatus::Rejected, "Debate idle"),
        None
    );
}

#[test]
fn zero_cost_debate_preflight_reads_free_at_zero_or_positive_paid_cap() {
    for remaining in [0.0, 150.0] {
        let mut view = debate(10, true, true, false, 33);
        let PendingPreflight::Debate(plan) = &mut view.plan else {
            unreachable!()
        };
        plan.estimate = DebateEstimate {
            estimated_usd: 0.0,
            reserved_usd: 0.0,
            remaining_usd: remaining,
            model_calls: 33,
        };
        assert!(view.text().contains("33 calls · Free"));
        assert!(!view.text().contains('$'));
        for (width, height) in [(80, 24), (140, 42)] {
            let mut b =
                ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height));
            squad_tui::widgets::preflight::render(&view, b.area, &mut b);
            let frame: String = b.content.iter().map(|c| c.symbol()).collect();
            assert!(frame.contains("Free"), "{frame}");
            assert!(!frame.contains('$'), "{frame}");
        }
    }
}

#[test]
fn confirmation_policy_inside_above_and_without_limit_at_both_sizes() {
    use squad_tui::{
        fx::{ColorTier, ThemeMode},
        theme::Theme,
    };
    let view = debate(3, true, false, false, 10);
    for (width, height) in [(80, 24), (120, 36)] {
        for (limit, run) in [(1.0, true), (0.01, false), (0.0, false), (f64::NAN, false)] {
            assert_eq!(view.enter_runs(limit), run);
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            squad_tui::widgets::preflight::render_themed_with_limit(
                &view,
                "",
                area,
                &mut buffer,
                &Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono),
                run,
                limit,
            );
            let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
            assert!(
                text.contains(if run {
                    "Run (recommended)"
                } else {
                    "Back (recommended)"
                }),
                "{text}"
            );
            assert!(text.contains("Esc"), "{text}");
        }
    }
}

#[test]
fn over_limit_review_explains_y_and_keeps_enter_as_editing() {
    let view = debate(3, true, false, false, 10);
    assert_eq!(
        view.approval_reason(0.000001),
        "Y approval needed: above your $0.000001 contest confirmation limit (SQUAD_DEBATE_CONFIRM_USD)."
    );
    assert!(view.text().contains("Enter: Back (recommended)"));
    for context in [
        squad_tui::help::HelpContext::Confirm,
        squad_tui::help::HelpContext::FollowupConfirm,
    ] {
        assert_eq!(
            squad_tui::help::topic(context)
                .summary
                .matches(
                    "Enter runs only when the worst-case ceiling is within your confirmation limit"
                )
                .count(),
            1
        );
    }
}

#[test]
fn default_tournament_quote_names_the_field_and_separates_honorary_attempts() {
    let view = contest(
        ContestKind::Tournament,
        4,
        21,
        json!({
            "jury": "peers",
            "defaultField": {"selected": 4, "available": 6},
            "votingCalls": 12,
            "honoraryJudgeReservedCalls": 9,
            "worstCaseUsd": 58.25
        }),
    );
    let mut ceiling_review = view.clone();
    let PendingPreflight::Contest(plan) = &mut ceiling_review.plan else {
        unreachable!()
    };
    plan.estimate.estimated_usd = 0.20;
    plan.estimate.reserved_usd = 0.35;
    plan.settings["worstCaseUsd"] = json!(1.25);
    assert!(
        !ceiling_review.enter_runs(1.25),
        "an explicit Tournament review requires Y"
    );
    assert!(
        !view.enter_runs(58.25),
        "the original review also requires Y"
    );
    let PendingPreflight::Contest(plan) = &mut ceiling_review.plan else {
        unreachable!()
    };
    plan.confirmation_required = false;
    assert!(!ceiling_review.enter_runs(0.50));
    assert!(ceiling_review.enter_runs(1.25));
    for invalid in [serde_json::Value::Null, json!("1.25"), json!(-1.25)] {
        let PendingPreflight::Contest(plan) = &mut ceiling_review.plan else {
            unreachable!()
        };
        plan.settings["worstCaseUsd"] = invalid;
        assert!(!ceiling_review.enter_runs(0.50));
    }
    let PendingPreflight::Contest(plan) = &mut ceiling_review.plan else {
        unreachable!()
    };
    plan.settings
        .as_object_mut()
        .unwrap()
        .remove("worstCaseUsd");
    plan.confirmation_required = true;
    assert!(!ceiling_review.enter_runs(0.50));
    let area = ratatui::layout::Rect::new(0, 0, 80, 24);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    squad_tui::widgets::preflight::render_with_source(&view, "", area, &mut buffer);
    let screen = buffer
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    for expected in [
        "m0 vs m1 vs m2 vs m3",
        "12 voting calls",
        "only if needed",
        "9 reserved attempts",
        "first 4 of your 6 members",
        "$58.2500",
        "4 models (selected)",
        "All 6 models",
        "Choose…",
        "Back",
    ] {
        assert!(screen.contains(expected), "{expected}: {screen}");
    }
}

#[test]
fn enter_policy_preserves_plan_and_rejects_pending_or_unfunded_reservations() {
    for mut view in [
        debate(3, true, false, false, 10),
        contest(ContestKind::Probe, 2, 4, json!({})),
    ] {
        let plan_id = contest_plan_id(&view.plan);
        assert!(view.enter_runs(1.0));
        assert_eq!(contest_plan_id(&view.plan), plan_id);
        assert!(
            matches!(actions::preflight(&view.plan,true), Request::DebateConfirm { plan_id: p,.. } | Request::ContestConfirm { plan_id:p,.. } if p == plan_id)
        );
        view.pending = true;
        assert!(!view.enter_runs(1.0));
        view.pending = false;
        let estimate = match &mut view.plan {
            PendingPreflight::Debate(p) => &mut p.estimate,
            PendingPreflight::Contest(p) => &mut p.estimate,
            PendingPreflight::Question(_) => panic!("expected a contest or debate plan"),
        };
        estimate.remaining_usd = 0.1;
        assert!(!view.enter_runs(1.0));
    }
}

#[test]
fn enter_policy_respects_exact_allowance_and_reservation_boundaries() {
    let mut view = debate(3, true, false, false, 10);
    assert!(view.enter_runs(0.5));
    assert!(!view.enter_runs(0.499999));
    for absent in [0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(!view.enter_runs(absent));
    }
    let PendingPreflight::Debate(plan) = &mut view.plan else {
        unreachable!()
    };
    plan.estimate.remaining_usd = plan.estimate.reserved_usd;
    assert!(view.enter_runs(0.5));
    let PendingPreflight::Debate(plan) = &mut view.plan else {
        unreachable!()
    };
    plan.estimate.remaining_usd -= 0.000001;
    assert!(!view.enter_runs(0.5));
}
#[test]
fn enter_confirmation_contract_inside_above_and_without_limit() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_tui::{app::App, fx::TerminalCaps};
    for size in [(80, 24), (120, 36)] {
        for (limit, enter_runs) in [(1.0, true), (0.01, false), (0.0, false)] {
            for code in [
                KeyCode::Enter,
                KeyCode::Esc,
                KeyCode::Char('n'),
                KeyCode::Char('y'),
            ] {
                let mut app =
                    App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
                app.guided.screen = None;
                app.confirmation_limit_usd = limit;
                app.session
                    .snapshot
                    .preflights
                    .push(debate(3, true, false, false, 10).plan);
                let mut terminal =
                    ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1))
                        .unwrap();
                terminal
                    .draw(|f| squad_tui::ui::render(&mut app, f, std::time::Duration::ZERO))
                    .unwrap();
                app.handle(
                    Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                    std::time::Duration::ZERO,
                );
                let approve = code == KeyCode::Char('y') || (code == KeyCode::Enter && enter_runs);
                assert!(
                    if approve {
                        matches!(app.pending, Some(Request::DebateConfirm { .. }))
                    } else {
                        matches!(app.pending, Some(Request::DebateCancel { .. }))
                    },
                    "{size:?}, limit {limit}, {code:?}: {:?}",
                    app.pending
                );
            }
        }
    }
}

fn contest_plan_id(plan: &squad_protocol::PendingPreflight) -> squad_protocol::PlanId {
    match plan {
        squad_protocol::PendingPreflight::Contest(plan) => plan.plan_id,
        squad_protocol::PendingPreflight::Debate(plan) => plan.plan_id,
        squad_protocol::PendingPreflight::Question(_) => {
            panic!("expected a contest or debate plan")
        }
    }
}
