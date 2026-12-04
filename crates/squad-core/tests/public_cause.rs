use squad_core::room::RoomError;
use squad_protocol::*;
use squad_store::StoreError;

#[test]
fn core_errors_keep_the_typed_cause_across_the_payload_boundary() {
    let original = RoomError::public(
        ErrorCode::INVALID_COMMAND,
        "Page limit must be between 1 and 500",
    );
    let payload = original.into_payload();
    assert_eq!(
        payload.public_cause().unwrap().sentence(),
        "Page limit must be between 1 and 500"
    );
    let restored: ErrorPayload =
        serde_json::from_value(serde_json::to_value(payload).unwrap()).unwrap();
    assert_eq!(
        restored.public_cause().unwrap().sentence(),
        "Page limit must be between 1 and 500"
    );
}

#[test]
fn sql_classification_survives_without_sql_or_os_details() {
    let sql = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(5),
        Some("PRIVATE_SQL_BODY".into()),
    );
    let error = RoomError::from(StoreError::Sql(sql));
    assert!(matches!(
        error.public_cause,
        Some(PublicCause::LocalIo {
            kind: IoFailure::Busy,
            ..
        })
    ));
    let payload = error.into_payload();
    let mut value = serde_json::to_value(payload).unwrap();
    public_failure::sanitize_value(&mut value);
    assert!(!value.to_string().contains("PRIVATE_SQL_BODY"));
    assert!(
        value["text"]
            .as_str()
            .unwrap()
            .contains("holds the saved data")
    );
}

#[test]
fn export_error_is_a_source_classification_instead_of_display_parsing() {
    let error = squad_core::export::ExportError::ScopeMismatch;
    assert!(matches!(error.public_cause(), PublicCause::Source { .. }));
    assert!(
        error
            .public_cause()
            .sentence()
            .contains("does not match this export type")
    );
}

#[test]
fn schema_version_causes_survive_without_printing_the_sql_sentinel() {
    for (sentinel, expected) in [
        ("squad-newer-schema", "newer version"),
        ("squad-development-schema", "incompatible development build"),
    ] {
        let error = RoomError::from(StoreError::Sql(rusqlite::Error::InvalidParameterName(
            sentinel.into(),
        )));
        let cause = error.public_cause.unwrap().sentence();
        assert!(cause.contains(expected));
        assert!(!cause.contains(sentinel));
    }
}

#[test]
fn typed_timeout_specifics_survive_both_export_cleaning_passes() {
    use squad_core::export::{ExportSnapshot, ExportSource};
    let work = WorkId::new();
    let contest = ContestId::new();
    let event: CommittedEnvelope = serde_json::from_value(serde_json::json!({
        "version":1,"id":EventId::new(),"roomId":"main","correlationId":EventId::new(),
        "sender":"system","recipients":["me"],"createdAt":"2026-11-24T00:00:00Z",
        "seq":"1","acceptedAt":"2026-11-24T00:00:00Z","commitIndex":0,"commitSize":1,
        "kind":"work.state", "payload":{
            "workId":work,"triggerEventId":EventId::new(),"target":"alpha","contextId":"alpha",
            "attempt":1,"status":"failed","contestId":contest,
            "error":{"code":"PROVIDER_TIMEOUT","text":"PRIVATE_PROVIDER_BODY","retryable":false,
                "publicCause":{"class":"timeout","phase":"firstOutput","seconds":90}}
        }
    }))
    .unwrap();
    let snapshot = ExportSnapshot {
        events: vec![event],
        ..Default::default()
    };
    struct Source(ExportSnapshot);
    impl ExportSource for Source {
        fn snapshot(&self) -> Result<ExportSnapshot, squad_core::export::ExportError> {
            Ok(self.0.clone())
        }
    }
    for text in [
        squad_core::export::render(&snapshot, ExportScope::Room, None).unwrap(),
        squad_core::export::export(&Source(snapshot), ExportScope::Room, None).unwrap(),
    ] {
        assert!(text.contains("90 seconds"), "{text}");
        assert!(text.contains(public_failure::UNKNOWN_CHARGE), "{text}");
        assert!(!text.contains("PRIVATE_PROVIDER_BODY"));
    }
}
