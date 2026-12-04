use squad_protocol::*;
use squad_tui::{pause, widgets::help::HelpState};
#[test]
fn human_pause_help_and_footer_share_the_enter_action_for_every_mode() {
    for kind in [
        ContestKind::Tournament,
        ContestKind::Debate,
        ContestKind::Grill,
        ContestKind::Forge,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::Rank,
        ContestKind::Survey,
        ContestKind::Census,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Probe,
        ContestKind::Crosscheck,
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
    ] {
        let pending = parser::PendingHuman {
            contest_id: ContestId::new(),
            kind,
            state_version: 1,
            step_id: StepId::new(),
            prompt: "Review".into(),
            items: vec![],
            choices: vec![],
            outcome_labels: vec![],
            answers: Default::default(),
        };
        let context = parser::ParseContext {
            pending_human: Some(pending.clone()),
            ..Default::default()
        };
        let footer = pause::default_row(&context).unwrap();
        let help = HelpState::human_prompt(&pending);
        assert!(
            help.contains("Ctrl+C cancels this contest"),
            "{kind:?}: {help}"
        );
        assert!(
            HelpState::human_prompt(&pending).contains(&footer),
            "{kind:?}"
        );
        let card = squad_tui::widgets::human_step::lines(&pending).join("\n");
        assert!(card.contains(&footer), "{kind:?}: {card}");
    }
}

#[test]
fn census_plan_help_describes_accepting_the_plan() {
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap(),
    );
    app.session.snapshot.context.active_contest = Some(ContestState::Census(census::CensusState {
        contest_id: ContestId::new(),
        state_version: 1,
        status: census::CensusStatus::WaitingForPlan,
        pass: 1,
        plan_version: 1,
        step_id: None,
        artifact_event_ids: vec![],
        unfinished_work_ids: vec![],
        terminal_reason: None,
    }));
    let help = HelpState::from_app(&app, squad_tui::help::HelpContext::Census);
    let notice = help.notice.unwrap();
    assert!(notice.contains("Enter Accept the current plan"));
    assert!(!notice.contains("Enter waits"));
    assert!(notice.contains("/continue \"replacement plan\"") && notice.contains("/stop"));
}

#[test]
fn debug_human_card_uses_the_committed_outcome_labels_and_readback_choices() {
    let mut pending = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::Debugging,
        state_version: 1,
        step_id: StepId::new(),
        prompt: "Report the actual observation".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec!["no-output".into(), "other".into()],
        answers: Default::default(),
    };
    let card = squad_tui::widgets::human_step::lines(&pending).join("\n");
    assert!(card.contains("/answer no-output"), "{card}");
    assert!(!card.contains("/answer O1"));
    pending.kind = ContestKind::Readback;
    pending.items = vec!["Retention".into()];
    pending.choices = vec![vec!["30 days".into(), "90 days".into()]];
    let card = squad_tui::widgets::human_step::lines(&pending).join("\n");
    assert!(
        card.contains("30 days") && card.contains("90 days"),
        "{card}"
    );
}

#[test]
fn typed_review_without_payload_can_cancel_and_terminal_state_fences_stale_payload() {
    for mode in ["readback", "debug", "bass_ackwards_prd"] {
        let id = ContestId::new();
        let make_state = |status| {
            serde_json::from_value(serde_json::json!({
                "kind": mode,
                "state": { "contestId": id, "stateVersion": 1, "state": status,
                    "stepId": null, "round": 0, "artifactEventIds": [], "terminalReason": null }
            }))
            .unwrap()
        };
        let mut context = parser::ParseContext {
            active_contest: Some(make_state("AWAITING_HUMAN")),
            ..Default::default()
        };
        assert_eq!(
            pause::continuation(&context).unwrap().command,
            "/stop",
            "{mode}"
        );
        context.pending_human = Some(parser::PendingHuman {
            contest_id: id,
            kind: serde_json::from_value(serde_json::json!(mode)).unwrap(),
            state_version: 1,
            step_id: StepId::new(),
            prompt: "Review".into(),
            items: vec![],
            choices: vec![],
            outcome_labels: vec![],
            answers: Default::default(),
        });
        assert_eq!(
            pause::continuation(&context).unwrap().command,
            "/continue",
            "{mode}"
        );
        context.active_contest = Some(make_state("COMPLETE"));
        assert!(pause::continuation(&context).is_none(), "{mode}");
    }
}

#[test]
fn participant_shortage_keeps_its_specific_cancellation_reason() {
    let context = parser::ParseContext {
        pending_pick: Some(parser::PendingPick {
            contest_id: ContestId::new(),
            mode: parser::QuestionFirstMode::Debate,
            eligible: vec![],
        }),
        ..Default::default()
    };
    let row = pause::default_row(&context).unwrap();
    assert!(row.contains("not enough eligible participants"), "{row}");
    assert!(
        row.contains("recommended") && row.contains("/stop"),
        "{row}"
    );
    assert!(!row.contains("review details unavailable"));
}
