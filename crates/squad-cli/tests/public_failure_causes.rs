use squad_cli::failure::{
    FailureCause, PrivateClass, PrivateDiagnostic, PublicCause, render_cause, render_public,
};
use squad_protocol::ErrorCode;
fn assert_private(class: PrivateClass, canary: &str) {
    let result = render_cause(
        ErrorCode::PROVIDER_ERROR,
        FailureCause::Private(PrivateDiagnostic {
            class,
            diagnostic: canary,
        }),
    );
    assert!(!result.contains(canary), "{result}");
    assert!(
        result.contains("Recommended")
            && result.contains("2.")
            && result.contains("3.")
            && result.contains("Cost unknown"),
        "{result}"
    );
}
#[test]
fn provider_response_body_is_private() {
    assert_private(PrivateClass::ProviderResponse, "PROVIDER-BODY-CANARY-739");
}
#[test]
fn model_output_is_private() {
    assert_private(PrivateClass::ModelOutput, "MODEL-OUTPUT-CANARY-684");
}
#[test]
fn key_material_is_private() {
    assert_private(
        PrivateClass::KeyMaterial,
        "arbitrary-key-material-canary-326",
    );
}
#[test]
fn validator_rejected_reply_is_private() {
    assert_private(PrivateClass::RejectedReply, "REJECTED-REPLY-CANARY-478");
}
#[test]
fn public_cause_preserves_source_facts_and_redacts_keys() {
    let cause = PublicCause::local(
        "Full-screen UI unavailable. unknown-shell; TOKIO_WORKER_THREADS must be a positive integer; finite nonnegative USD. Session 01900000-0000-7000-8000-000000000001. Review choices (recommended): squad theme list. sk-or-v1-PRIVATE-KEY-597",
    );
    let text = render_public(ErrorCode::INVALID_COMMAND, &cause);
    for fact in [
        "Full-screen UI unavailable",
        "unknown-shell",
        "TOKIO_WORKER_THREADS must be a positive integer",
        "finite nonnegative",
        "01900000-0000-7000-8000-000000000001",
        "Review choices (recommended): squad theme list.",
    ] {
        assert!(text.contains(fact), "{text}");
    }
    assert!(!text.contains("PRIVATE-KEY-597"));
    assert!(text.contains("1. Recommended") && text.contains("3. Exit"));
}
#[test]
fn structured_http_status_is_public_without_provider_body() {
    let text = render_public(
        ErrorCode::PROVIDER_ERROR,
        &PublicCause::http(401, "OpenRouter rejected this key."),
    );
    assert!(
        text.contains("HTTP 401") && text.contains("Cost unknown"),
        "{text}"
    );
    assert!(!text.contains("No work started"));
}

#[test]
fn harmless_sk_substring_is_not_key_material() {
    for value in [
        "flask-configuration-value",
        "İflask-configuration-value",
        "漢字desk-configuration-value",
    ] {
        let text = render_public(ErrorCode::INVALID_COMMAND, &PublicCause::local(value));
        assert!(text.contains(value), "{text}");
    }
}
