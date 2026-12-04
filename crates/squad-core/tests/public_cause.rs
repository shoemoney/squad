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
