use squad_agents::openrouter::{EmptyResponseKind, TransportError};
use squad_protocol::{PublicCause, TimeoutPhase};

#[test]
fn transport_causes_keep_status_and_durations_without_provider_bodies() {
    let raw = "PRIVATE_PROVIDER_BODY sk-or-v1-0123456789abcdef0123456789abcdef";
    let error = TransportError::HttpMessage {
        status: 401,
        message: raw.into(),
    };
    assert!(matches!(
        error.public_cause(),
        PublicCause::Provider {
            status: Some(401),
            ..
        }
    ));
    assert!(error.public_cause().sentence().contains("Key rejected"));
    assert!(
        !serde_json::to_string(&error.public_cause())
            .unwrap()
            .contains("PRIVATE_PROVIDER_BODY")
    );
    let timeout = TransportError::FirstTokenTimeout { seconds: 90 };
    assert!(matches!(
        timeout.public_cause(),
        PublicCause::Timeout {
            phase: TimeoutPhase::FirstOutput,
            seconds: 90
        }
    ));
    assert!(timeout.public_cause().sentence().contains("90 seconds"));
    assert!(matches!(
        TransportError::RateLimitDeadline { seconds: 60 }.public_cause(),
        PublicCause::Cooldown { seconds: 60 }
    ));
}

#[test]
fn empty_answer_causes_preserve_the_known_difference_without_model_text() {
    let reasoning = TransportError::EmptyResponse(EmptyResponseKind::ReasoningOnly).public_cause();
    let truncated = TransportError::EmptyResponse(EmptyResponseKind::Truncated).public_cause();
    assert!(
        reasoning
            .sentence()
            .contains("reasoning without a visible answer")
    );
    assert!(truncated.sentence().contains("output limit"));
    assert_ne!(reasoning, truncated);
}
