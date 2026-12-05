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

#[test]
fn shareable_report_requires_an_owned_work_and_attempt_to_keep_a_specific_cause() {
    use std::collections::BTreeMap;
    let work = WorkId::new().to_string();
    let mut causes = BTreeMap::new();
    let mut report = String::new();
    for (attempt, seconds) in [(1, 90), (2, 180)] {
        causes.insert(
            (work.clone(), attempt),
            PublicCause::Timeout {
                phase: TimeoutPhase::FirstOutput,
                seconds,
            },
        );
        report.push_str(&format!("## Call failure details · alpha · attempt {attempt}\n\nPRIVATE_PROVIDER_BODY\nReference: {work}\ndetails: PROVIDER_TIMEOUT\n\n"));
    }
    let public = public_failure::shareable_report_with_causes(&report, &causes);
    assert!(public.contains("90 seconds"));
    assert!(public.contains("180 seconds"));
    assert!(!public.contains("PRIVATE_PROVIDER_BODY"));
    assert_eq!(public.matches("Cost unknown:").count(), 2);
    let legacy = public_failure::shareable_report(&report);
    assert!(!legacy.contains("PRIVATE_PROVIDER_BODY"));
    assert!(!legacy.contains("90 seconds"));
    let mut unmatched = BTreeMap::new();
    unmatched.insert(
        (work, 3),
        PublicCause::source("This belongs to another attempt."),
    );
    assert!(
        !public_failure::shareable_report_with_causes(&report, &unmatched)
            .contains("another attempt")
    );
}

#[test]
fn json_string_diagnostics_cannot_claim_a_source_owned_public_cause() {
    let diagnostic = serde_json::json!({
        "code":"PROVIDER_ERROR","providerStatus":400,"text":"PRIVATE_PROVIDER_BODY",
        "publicCause":{"class":"source","text":"PRIVATE_PROVIDER_BODY"}
    })
    .to_string();
    for raw in [
        diagnostic.clone(),
        serde_json::json!({"error":diagnostic}).to_string(),
    ] {
        let mut record = serde_json::json!({"error":raw});
        public_failure::sanitize_value(&mut record);
        assert!(
            !record.to_string().contains("PRIVATE_PROVIDER_BODY"),
            "{record}"
        );
    }
}

#[test]
fn unstructured_json_error_bodies_are_private_with_or_without_string_encoding() {
    for diagnostic in [
        serde_json::json!({"code":400,"message":"PRIVATE_PROVIDER_BODY"}),
        serde_json::json!({"error":{"message":"PRIVATE_PROVIDER_BODY"}}),
        serde_json::json!(["PRIVATE_PROVIDER_BODY"]),
    ] {
        for raw in [
            diagnostic.clone(),
            serde_json::Value::String(diagnostic.to_string()),
        ] {
            let mut record = serde_json::json!({"error":raw});
            public_failure::sanitize_value(&mut record);
            assert!(
                !record.to_string().contains("PRIVATE_PROVIDER_BODY"),
                "{record}"
            );
            assert!(record.to_string().contains("Recommended"), "{record}");
        }
    }
}

#[test]
fn absent_error_flags_are_not_rewritten_as_failures() {
    for absent in [
        serde_json::Value::Null,
        serde_json::json!(false),
        serde_json::json!(0),
    ] {
        let mut record = serde_json::json!({"error":absent});
        public_failure::sanitize_value(&mut record);
        assert_eq!(record["error"], absent);
    }
}

#[test]
fn object_wrappers_keep_the_recognized_family_without_trusting_body_claims() {
    let mut value = serde_json::json!({"error":{"error":{"code":"PROVIDER_TIMEOUT","message":"PRIVATE_PROVIDER_BODY","publicCause":{"class":"source","text":"PRIVATE_PROVIDER_BODY"}}}});
    public_failure::sanitize_value(&mut value);
    assert_eq!(value["error"]["code"], "PROVIDER_TIMEOUT");
    assert!(
        value["error"]["text"]
            .as_str()
            .unwrap()
            .contains("timed out")
    );
    assert!(!value.to_string().contains("PRIVATE_PROVIDER_BODY"));
}

#[test]
fn malformed_public_cause_fields_cannot_be_a_diagnostic_side_channel() {
    for claim in [
        serde_json::json!({"class":"unknown","raw":"PRIVATE_PROVIDER_BODY"}),
        serde_json::json!("PRIVATE_PROVIDER_BODY"),
        serde_json::json!({"class":"provider","code":"PROVIDER_ERROR","status":400,"raw":"PRIVATE_PROVIDER_BODY"}),
    ] {
        let mut value = serde_json::json!({"error":{"code":"PROVIDER_ERROR","text":"PRIVATE_PROVIDER_BODY","publicCause":claim}});
        public_failure::sanitize_value(&mut value);
        assert!(
            !value.to_string().contains("PRIVATE_PROVIDER_BODY"),
            "{value}"
        );
    }
}

#[test]
fn private_unsent_words_cannot_erase_a_started_requests_charge_uncertainty() {
    for status in [None, Some(500)] {
        let mut value = serde_json::json!({"error":{"code":"PROVIDER_ERROR","text":public_failure::NOT_SENT,"providerMessage":public_failure::NOT_SENT,"providerStatus":status}});
        public_failure::sanitize_value(&mut value);
        let text = value["error"]["text"].as_str().unwrap();
        assert!(text.contains("Cost unknown:"), "{text}");
        assert!(!text.contains("no provider charge is possible"), "{text}");
    }
    for status in [None, Some(500)] {
        let mut value = serde_json::json!({"error":{"code":"PROVIDER_ERROR","text":"legacy diagnostic","providerStatus":status,"publicCause":{"class":"source","text":public_failure::NOT_SENT}}});
        public_failure::sanitize_value(&mut value);
        let text = value["error"]["text"].as_str().unwrap();
        assert!(!text.contains("no provider charge is possible"), "{text}");
        assert!(text.contains("Cost unknown:"), "{text}");
    }
}

#[test]
fn successful_event_answer_with_chat_example_survives_failure_projection() {
    let answer = r#"Example: {"model":"demo","messages":[{"role":"user","content":"hello"}]}"#;
    let mut record = serde_json::json!({"type":"event","event":{"kind":"message.final","payload":{"content":answer}}});
    let original = record.clone();
    public_failure::sanitize_cli_record(&mut record);
    assert_eq!(record, original);
    let mut record = serde_json::json!({"type":"result","data":{"model":"demo","messages":[{"role":"user","content":answer}]}});
    let original = record.clone();
    public_failure::sanitize_cli_record(&mut record);
    assert_eq!(record, original);
}

#[test]
fn invalid_error_references_are_not_exported() {
    let mut record = serde_json::json!({"error":{"code":"PROVIDER_ERROR","text":"private","workId":"/tmp/synthetic-private-path"}});
    public_failure::sanitize_value(&mut record);
    assert!(!record.to_string().contains("synthetic-private-path"));
}

#[test]
fn legacy_cost_prose_cannot_claim_the_dispatch_or_receipt_state() {
    let mut value =
        serde_json::json!({"error":{"code":"COST_UNKNOWN","text":"The final receipt is pending"}});
    public_failure::sanitize_cli_record(&mut value);
    let text = value["error"]["text"].as_str().unwrap();
    assert!(text.contains("Required cost information is unavailable"));
    assert!(!text.contains("this call has no final receipt"));
}

#[test]
fn lookalike_answer_envelopes_cannot_hide_nested_failure_diagnostics() {
    let canary = "synthetic-review-canary-93821";
    let record = serde_json::json!({
        "metadata": {"kind":"message.final","payload":{
            "error":{"code":"PROVIDER_ERROR","text":format!("Bearer {canary}")}
        }}
    });
    for project in [
        public_failure::sanitize_value,
        public_failure::sanitize_cli_record,
    ] {
        let mut projected = record.clone();
        project(&mut projected);
        assert!(!projected.to_string().contains(canary));
    }
}

#[test]
fn exported_bearer_example_keeps_json_delimiters() {
    for original in [
        r#"{"Authorization": "Bearer fixture-token-137"}"#,
        r#"{"Authorization":"Bearer fixture-token-137"}"#,
        r#"["sk-fixture-first-137","sk-fixture-second-137"]"#,
        r#"{"Authorization":"Bearer fixture-token-137","key":"sk-fixture-extra-137"}"#,
    ] {
        let projected = public_failure::redact_credentials(original);
        assert!(!projected.contains("fixture-"));
        assert_eq!(public_failure::redact_credentials(&projected), projected);
        let parsed: serde_json::Value = serde_json::from_str(&projected).unwrap();
        if parsed.is_array() {
            assert_eq!(parsed, serde_json::json!(["[REDACTED]", "[REDACTED]"]));
        } else {
            assert_eq!(parsed["Authorization"], "Bearer [REDACTED]");
        }
    }
}

#[test]
fn bearer_redaction_preserves_boundaries_and_punctuation() {
    for (input, expected) in [
        (
            "Authorization: Bearer fixture",
            "Authorization: Bearer [REDACTED]",
        ),
        (
            r#"{"Authorization":"Bearer fixture"}"#,
            r#"{"Authorization":"Bearer [REDACTED]"}"#,
        ),
        ("Bearer \"fixture\"", "Bearer \"[REDACTED]\""),
        ("Bearer (fixture)", "Bearer ([REDACTED])"),
        ("Bearer [fixture]", "Bearer [[REDACTED]]"),
        ("Bearer {fixture}", "Bearer {[REDACTED]}"),
        ("Bearer 'fixture'", "Bearer '[REDACTED]'"),
        ("Bearer `fixture`", "Bearer `[REDACTED]`"),
        ("Bearer aZ09._~+/-==,", "Bearer [REDACTED],"),
        (
            "Authorization:\nBEARER\n  fixture\r\n",
            "Authorization:\nBEARER\n  [REDACTED]\r\n",
        ),
        ("**Bearer** tok", "**Bearer** [REDACTED]"),
        ("__Bearer__ tok", "__Bearer__ [REDACTED]"),
        ("Bearer: tok", "Bearer: [REDACTED]"),
        ("`Bearer` tok", "`Bearer` [REDACTED]"),
        (
            "Authorization:Bearer tok",
            "Authorization:Bearer [REDACTED]",
        ),
        ("Bearer:       tok", "Bearer:       [REDACTED]"),
        ("Bearer:        tok", "Bearer: [REDACTED]"),
        ("Bearer         fixture", "Bearer [REDACTED]"),
        ("Bearer        fixture", "Bearer        [REDACTED]"),
        ("Bearer ~~fixture", "Bearer [REDACTED]"),
        ("~~Bearer~~ fixture", "~~Bearer~~ [REDACTED]"),
        (
            "role-bearer permissions are inherited",
            "role-bearer permissions are inherited",
        ),
        ("Bearer", "Bearer"),
        ("a/bearer/path prose", "a/bearer/path prose"),
        (
            "role/bearer permissions are inherited",
            "role/bearer permissions are inherited",
        ),
        ("unbearer fixture", "unbearer fixture"),
        ("1Bearer fixture", "1Bearer fixture"),
        ("Bearer [REDACTED]fixture", "Bearer [REDACTED]"),
    ] {
        let once = public_failure::redact_credentials(input);
        assert_eq!(once, expected, "input: {input:?}");
        assert_eq!(public_failure::redact_credentials(&once), once);
    }
}

#[test]
fn bearer_redaction_bounds_hostile_separator_runs() {
    let canary = "fixture-canary-9";
    for filler in [" ", "\t \n", "* ", "**", "\" "] {
        let hostile = format!("Bearer{}{canary} tail", filler.repeat(1 << 20));
        let projected = public_failure::redact_credentials(&hostile);
        assert!(projected.len() < 64, "{} bytes", projected.len());
        assert!(!projected.contains(canary));
        assert!(projected.ends_with("[REDACTED] tail"));
        assert_eq!(public_failure::redact_credentials(&projected), projected);
    }
    let spaces = format!("Bearer{}{canary}", " ".repeat(1 << 20));
    assert_eq!(
        public_failure::redact_credentials(&spaces),
        "Bearer [REDACTED]"
    );
}
