use squad_core::orchestrator::{preflight, types::*};
use squad_protocol::*;
use squad_tui::{actions, widgets::preflight::PreflightView};

fn plan() -> DebatePlan {
    let members = ["alpha", "beta"].map(|n| FrozenModel {
        nick: Some(n.parse().unwrap()),
        resolved_slug: format!("fixture/{n}"),
        context_tokens: 1_000_000,
        fixed_usd_per_call: 0.0,
        input_usd_per_million: 1.,
        output_usd_per_million: 2.,
        reasoning_tokens: 0,
        reasoning_effort: None,
    });
    DebatePlan {
        preflight: DebatePreflight {
            judge_only: false,
            debate_id: DebateId::new(),
            plan_id: PlanId::new(),
            expires_at: "2026-11-26T01:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.,
                reserved_usd: 0.,
                remaining_usd: 20.,
                model_calls: 9,
            },
            judge_model: Some("fixture/judge".into()),
            warning: None,
            confirmation_required: false,
            debaters: ["alpha".parse().unwrap(), "beta".parse().unwrap()],
            rounds: 2,
            judge_requested: true,
            opening_round_required: true,
        },
        sources: FrozenSources {
            topic_message_id: MessageId::new(),
            topic: "Compare plans".into(),
            instruction: String::new(),
            solutions: None,
            cutoff: 0,
        },
        judge: Some(FrozenModel {
            nick: None,
            resolved_slug: "fixture/judge".into(),
            ..members[0].clone()
        }),
        members,
        prompts: FrozenPrompts {
            pack_version: "fixture".into(),
            composition_hashes: Default::default(),
            turn_words: 200,
            final_turn_words: 400,
        },
        script_version: "debate-v1".into(),
        calls: vec![],
        prior_terminal: None,
    }
}

#[test]
fn core_threshold_boundaries_and_ui_confirmation_cancel_and_expiry() {
    let now = "2026-11-26T00:00:00Z".parse().unwrap();
    let freeze = |p: &mut DebatePlan, threshold| {
        preflight::freeze(
            p,
            preflight::ContextBounds {
                members: [100, 100],
                judge: 100,
            },
            20.,
            threshold,
            now,
        )
        .unwrap()
    };
    let mut p = plan();
    freeze(&mut p, 20.);
    let estimate = p.preflight.estimate.estimated_usd;
    for (threshold, automatic) in [
        (estimate - f64::EPSILON, false),
        (estimate, true),
        (estimate + f64::EPSILON, true),
    ] {
        let outcome = freeze(&mut p, threshold);
        assert_eq!(outcome == Some(Confirmation::Automatic), automatic);
        let view = PreflightView {
            pending: false,
            plan: PendingPreflight::Debate(p.preflight.clone()),
        };
        assert_eq!(view.confirmation_required(), !automatic);
        assert!(view.text().contains("9 calls"));
        assert!(view.text().contains("opening true"));
        assert!(view.text().ends_with(if automatic {
            "Core auto-confirmed"
        } else {
            "▶ [Enter: Back (recommended)] · Y Run · Esc/n/q Back"
        }));
        let yes = actions::preflight(&view.plan, true);
        assert_eq!(
            preflight::confirmation(&p, Some(&yes), false, now, true).unwrap(),
            Some(Confirmation::Explicit)
        );
        assert_eq!(
            preflight::confirmation(&p, Some(&yes), false, p.preflight.expires_at, true),
            Err(ErrorCode::DEBATE_PLAN_EXPIRED)
        );
        assert_eq!(
            preflight::cancellation(&p, &actions::preflight(&view.plan, false)).unwrap(),
            DebateTransition::Cancel
        );
    }
}
