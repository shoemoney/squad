use squad_cli::failure::{
    FailureCause, PrivateClass, PrivateDiagnostic, PublicCause, PublicPhrase, render_cause,
    render_public,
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
fn public_cause_preserves_only_closed_source_facts() {
    let cause = PublicCause::fixed(PublicPhrase::Fullscreen);
    let text = render_public(ErrorCode::INVALID_COMMAND, &cause);
    assert!(text.contains("Full-screen UI unavailable"));
    assert!(text.contains("1. Recommended") && text.contains("3. Exit"));
    let session = squad_cli::sessions::Session {
        id: "01900000-0000-7000-8000-000000000001".into(),
        data_dir: "/outside/PRIVATE_PATH".into(),
        notices: vec![],
    };
    let text = render_public(
        ErrorCode::SESSION_NOT_FOUND,
        &PublicCause::session(&session, PublicPhrase::DamagedSession),
    );
    assert!(text.contains(&session.id));
    assert!(!text.contains("PRIVATE_PATH"));
}
#[test]
fn structured_http_status_is_public_without_provider_body() {
    let text = render_public(ErrorCode::PROVIDER_ERROR, &PublicCause::http(401));
    assert!(
        text.contains("HTTP 401") && text.contains("Cost unknown"),
        "{text}"
    );
    assert!(!text.contains("No work started"));
}

#[test]
fn private_diagnostics_cannot_select_a_public_diagnosis() {
    for diagnostic in [
        "TOKIO_WORKER_THREADS private-canary",
        "HTTP 401 private-canary",
        "Session private-canary store is damaged",
        r#"{"error":{"code":"CONFIG_INVALID","text":"private-canary"}}"#,
    ] {
        let text = render_cause(
            ErrorCode::PROVIDER_ERROR,
            FailureCause::Private(PrivateDiagnostic {
                class: PrivateClass::ProviderResponse,
                diagnostic,
            }),
        );
        assert!(!text.contains("private-canary"));
        assert!(!text.contains("TOKIO_WORKER_THREADS"));
    }
}
