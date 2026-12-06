use squad_protocol::*;
#[test]
fn state_version_and_terminal_invariants() {
    let c = ContestId::new();
    let mut state = ForgeState {
        contest_id: c,
        state_version: 1,
        state: ForgeStatus::Drafting,
        step_id: None,
        round: 0,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    assert!(state.validate().is_ok());
    state.state = ForgeStatus::Failed;
    assert!(state.validate().is_err());
    state.terminal_reason = Some("insufficient_drafts".parse().unwrap());
    assert!(state.validate().is_ok());
    state.round = 1;
    assert!(state.validate().is_err());
}
