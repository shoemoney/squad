use squad_protocol::*;

#[test]
fn newly_classified_provider_error_has_a_typed_public_cause_on_the_wire() {
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code":"PROVIDER_ERROR", "text":"legacy diagnostic", "retryable":false,
        "publicCause":{"class":"provider", "code":"PROVIDER_ERROR", "status":401}
    }))
    .unwrap();
    let wire = serde_json::to_value(error).unwrap();
    assert_eq!(wire["publicCause"]["class"], "provider");
    assert_eq!(wire["publicCause"]["status"], 401);
}

#[test]
fn diagnostics_do_not_become_public_by_being_deserialized_or_cloned() {
    let legacy: ErrorPayload = serde_json::from_value(
        serde_json::json!({"code":"PROVIDER_ERROR","text":"PRIVATE_BODY","retryable":false}),
    )
    .unwrap();
    assert!(legacy.public_cause().is_none());
    let typed = legacy.with_public_cause(PublicCause::Provider {
        code: ErrorCode::PROVIDER_ERROR,
        status: Some(401),
    });
    let restored: ErrorPayload =
        serde_json::from_value(serde_json::to_value(typed).unwrap()).unwrap();
    assert!(
        restored
            .public_cause()
            .unwrap()
            .sentence()
            .contains("Key rejected")
    );
    let mut shared = serde_json::to_value(restored).unwrap();
    public_failure::sanitize_value(&mut shared);
    assert!(!shared.to_string().contains("PRIVATE_BODY"));
    assert!(shared["text"].as_str().unwrap().contains("Cost unknown:"));
    assert!(shared["text"].as_str().unwrap().starts_with("Key rejected"));
}

#[test]
fn ordinary_text_keeps_its_wire_shape_and_only_errors_carry_public_metadata() {
    let text = Text::public(PublicCause::source("A fixed public cause."));
    assert_eq!(
        serde_json::to_value(&text).unwrap(),
        "A fixed public cause."
    );
    let decoded: Text = serde_json::from_str("\"A fixed public cause.\"").unwrap();
    assert!(decoded.public_cause().is_none());
}

#[test]
fn public_configuration_preserves_owned_names_without_including_key_material() {
    let cause = config::ConfigError::UnknownModel {
        variable: "SQUAD_MODEL_READER".into(),
        slug: "unknown/model".into(),
    }
    .public_cause();
    assert!(
        cause
            .sentence()
            .contains("SQUAD_MODEL_READER: unknown/model")
    );
    assert!(matches!(cause, PublicCause::Configuration { .. }));
    assert!(
        config::ConfigError::InvalidApiKey
            .public_cause()
            .sentence()
            .contains("OPENROUTER_API_KEY")
    );
}

#[test]
fn typed_duration_and_io_causes_keep_numbers_without_os_chains() {
    let duration = PublicCause::Timeout {
        phase: TimeoutPhase::FirstOutput,
        seconds: 90,
    };
    assert!(duration.sentence().contains("90 seconds"));
    let io = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "PRIVATE_BODY");
    let cause = PublicCause::LocalIo {
        operation: IoOperation::WriteResult,
        kind: IoFailure::from_io(&io),
    };
    assert!(cause.sentence().contains("permissions"));
    assert!(!cause.sentence().contains("PRIVATE_BODY"));
}

#[test]
fn public_argument_values_are_masked_in_saved_typed_fields_too() {
    for probe in [
        "sk-or-v1-0123456789abcdef0123456789abcdef",
        "Bearer private-bearer-token",
        r#"{"messages":[{"role":"user","content":"PRIVATE_REQUEST_BODY"}],"model":"private/model"}"#,
    ] {
        let cause = config::ConfigError::UnknownModel {
            variable: "SQUAD_MODEL_READER".into(),
            slug: probe.into(),
        }
        .public_cause();
        let text = serde_json::to_string(&cause).unwrap();
        assert!(!text.contains("0123456789abcdef"));
        assert!(!text.contains("private-bearer-token"));
        assert!(!text.contains("PRIVATE_REQUEST_BODY"));
    }
}
