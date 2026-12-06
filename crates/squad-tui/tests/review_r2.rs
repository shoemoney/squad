use squad_protocol::*;
use squad_tui::pause;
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
