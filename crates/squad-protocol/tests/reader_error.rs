use serde::Deserialize;
use squad_protocol::*;

#[test]
fn submission_rejected_roundtrips_without_altering_the_payload() {
    let error = ErrorPayload {
        code: ErrorCode::INTERNAL_ERROR,
        text: Text::new("Original rejection").unwrap(),
        retryable: false,
        related_event_id: Some(EventId::new()),
        work_id: Some(WorkId::new()),
        debate_id: None,
        case_id: None,
        earliest_cursor: None,
        retry_action: None,
        contest_id: None,
        provider_status: None,
        provider_message: None,
        recovery: Some(RecoveryDecision {
            details: serde_json::json!({"reason":"domain"}),
            options: vec![RecoveryOption {
                entry_tokens: None,
                key: "1".into(),
                label: "Stop (recommended)".into(),
                selected: true,
                action: RecoveryAction::Cancel,
                draft: None,
            }],
        }),
    };
    let original = ReaderError::SubmissionRejected {
        error: Box::new(error),
    };
    let wire = serde_json::to_value(&original).unwrap();
    assert_eq!(
        serde_json::from_value::<ReaderError>(wire.clone()).unwrap(),
        original
    );
    #[allow(dead_code)]
    #[derive(Debug, Deserialize)]
    #[serde(rename_all_fields = "camelCase")]
    enum OlderReaderError {
        Forbidden,
        NotFound,
        NotRunnable,
        StaleWork,
        StoreUnavailable { message: String },
    }
    let old_error = serde_json::from_value::<OlderReaderError>(wire).unwrap_err();
    assert!(old_error.to_string().contains("unknown variant"));
    let old = serde_json::json!({"StoreUnavailable":{"message":"disk offline"}});
    assert!(matches!(
        serde_json::from_value::<ReaderError>(old).unwrap(),
        ReaderError::StoreUnavailable { .. }
    ));
}
