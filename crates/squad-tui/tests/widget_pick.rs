use squad_tui::widgets::pick::*;

#[test]
fn restore_from_protocol_preserves_order_answers_and_authoritative_eligibility() {
    use squad_protocol::{
        ContestAnswer, ContestId, ContestKind, ContestSelectionState, ContestSelectionStatus,
        MemberNick, MessageId,
    };
    let nick = |n: &str| MemberNick::new(n).unwrap();
    let mut state = ContestSelectionState {
        contest_id: ContestId::new(),
        kind: ContestKind::Grill,
        state: ContestSelectionStatus::AwaitingPick,
        state_version: 7,
        question_message_id: MessageId::new(),
        addressed: vec![nick("grok"), nick("gemini")],
        // Completion order differs from roster order, and only gemini is eligible.
        answers: vec![
            ContestAnswer {
                nick: nick("gemini"),
                message_id: MessageId::new(),
                text: "Rollback".into(),
            },
            ContestAnswer {
                nick: nick("grok"),
                message_id: MessageId::new(),
                text: "Verify".into(),
            },
        ],
        required_picks: 1,
    };
    let eligible = vec!["gemini".into()];
    let v = PickView::from_selection(&state, &eligible, "Ship?").unwrap();
    assert!(v.restored);
    assert_eq!(v.status, PickStatus::Pending);
    assert_eq!(v.candidates[0].nick, "grok");
    assert!(!v.candidates[0].eligible);
    assert!(v.candidates[1].eligible);
    assert_eq!(v.candidates[0].answer, "Verify");
    state.state = ContestSelectionStatus::Stopped;
    let v = PickView::from_selection(&state, &eligible, "Ship?").unwrap();
    assert_eq!(v.status, PickStatus::Cancelled);
    assert_eq!(v.candidates[1].answer, "Rollback");
    state.kind = ContestKind::Tournament;
    assert!(PickView::from_selection(&state, &eligible, "Ship?").is_none());
}
