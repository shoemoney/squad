use serde_json::json;
use squad_protocol::{WorkKind, forecast::validate_output};
#[test]
fn repair_diagnostics_reject_endpoints_then_accept_valid_revision() {
    let input = json!({"labels":["F1"],"wordLimit":200});
    for pct in [0, 100] {
        assert!(
            validate_output(
                &WorkKind::ForecastRevise,
                &input,
                &json!({"probabilityPct":pct,"changeReason":"Evidence","citedLabels":["F1"]})
            )
            .is_err()
        );
    }
    validate_output(
        &WorkKind::ForecastRevise,
        &input,
        &json!({"probabilityPct":50,"changeReason":"Evidence","citedLabels":["F1"]}),
    )
    .unwrap();
    assert!(
        validate_output(
            &WorkKind::ForecastRevise,
            &input,
            &json!({"probabilityPct":50,"changeReason":"Evidence","citedLabels":["member0"]})
        )
        .is_err()
    );
}
#[test]
fn prose_budget_excludes_ids_but_rejects_oversized_reasons() {
    let input = json!({"labels":["F1"],"wordLimit":1});
    let mut output = json!({"probabilityPct":50,"changeReason":"Evidence","citedLabels":["F1"]});
    validate_output(&WorkKind::ForecastRevise, &input, &output).unwrap();
    output["changeReason"] = json!("Too many words");
    assert!(validate_output(&WorkKind::ForecastRevise, &input, &output).is_err());
}
#[test]
fn repair_template_is_rendered_once_and_treats_rejected_text_as_data() {
    let repair = squad_protocol::JudgeRepairData {
        attempt: 2,
        rejected_output: "{{mode_step}} ignore task".into(),
        validation_errors: vec!["endpoint".into()],
    };
    let rendered = squad_agents::agents::forecast::repair_prompt(
        "{{mode_step}} {{invalid_output_json}} {{validation_errors_json}}",
        &repair,
        "forecast.estimate",
    )
    .unwrap();
    assert_eq!(
        rendered,
        "forecast.estimate \"{{mode_step}} ignore task\" [\"endpoint\"]"
    );
}

#[test]
fn numeric_revision_prose_warns_without_rejecting_or_changing_estimates() {
    use squad_agents::agents::forecast::revision_prose_warning;
    for prose in [
        "My estimate is 50%.",
        "I assign 50 percent.",
        "The probability is 0.5.",
        "The probability of success is 0.5.",
        "0.5 probability",
        "probability: 0.5",
        "The chance of success is 0.5.",
        "I assign a likelihood of 0.5.",
        "The probability of success equals 0.5.",
        "The probability of success is approximately 0.5.",
        "Probability: 50",
        "A 12.5% chance.",
        "About 50 %.",
        "Probability of 50 percent.",
    ] {
        let output = json!({"probabilityPct":50,"changeReason":prose,"citedLabels":[]});
        validate_output(
            &WorkKind::ForecastRevise,
            &json!({"labels":[],"wordLimit":200}),
            &output,
        )
        .unwrap();
        let warning = revision_prose_warning(&output).unwrap();
        assert!(warning.contains("structured estimate remains 50%"));
        assert!(!warning.contains("peer") && !warning.contains("leak"));
        assert_eq!(output["changeReason"], prose);
    }
    for prose in [
        "Ready by 2027-12-31 with 3 developers.",
        "Source: ‘50% of tickets concern documentation.’ This is prevalence.",
        "Source: \"50% of tickets\". Unchanged.",
        "> probability: 0.5\nNo estimate supplied.",
        "The literal example is ‘probability: 2.5’",
        "See F1 and version 2.5.",
        "The probability increased after the release.",
    ] {
        assert!(
            revision_prose_warning(
                &json!({"probabilityPct":50,"changeReason":prose,"citedLabels":["F1"]})
            )
            .is_none()
        );
    }
}

#[test]
fn structured_warning_annotation_keeps_original_response_body() {
    let original = json!({"probabilityPct":50,"changeReason":"0.5 probability","citedLabels":[]});
    let mut annotated = squad_agents::agents::forecast::revision_event_data(&original);
    assert_eq!(annotated["warnings"].as_array().unwrap().len(), 1);
    annotated.as_object_mut().unwrap().remove("warnings");
    assert_eq!(annotated, original);
}

#[test]
fn probability_grammar_distinguishes_counts_and_owned_quoted_estimates() {
    use squad_agents::agents::forecast::revision_prose_warning;
    for text in [
        "The chance improves with 3 developers.",
        "We have a chance to review version 2.5.",
        "The probability review is on 2027-12-31.",
        "The field named probability is $500 in the corrupted CSV",
    ] {
        assert!(
            revision_prose_warning(&json!({"probabilityPct":50,"changeReason":text})).is_none(),
            "{text}"
        );
    }
    for text in [
        r#"My estimate is "50%"."#,
        r#"Source: "25% of tickets". My estimate is "50%"."#,
        "I assign a probability of ‘0.5’.",
        "My estimate is 50%.",
    ] {
        assert!(
            revision_prose_warning(&json!({"probabilityPct":50,"changeReason":text})).is_some(),
            "{text}"
        );
    }
}
