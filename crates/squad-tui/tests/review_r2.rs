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
        assert!(
            HelpState::human_prompt(&pending).contains(&footer),
            "{kind:?}"
        );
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
