mod support;
use serde_json::json;
use squad_cli::{failure, output::Output};
use squad_protocol::ErrorCode;

const PRIVATE: &str = "sk-or-v1-0123456789abcdef0123456789abcdef";

#[test]
fn errors_and_event_errors_share_the_boundary_in_text_and_json() {
    for json_output in [false, true] {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let raw = format!("provider rejected: {PRIVATE}; request body: do not reveal");
        let mut output = Output {
            quiet: false,
            json: json_output,
            stdout: &mut stdout,
            stderr: &mut stderr,
        };
        output
            .error(None, ErrorCode::PROVIDER_ERROR, &raw, false)
            .unwrap();
        output.event(&support::event(1, "error", json!({"code":"PROVIDER_NETWORK_ERROR","text":raw,"retryable":true,"providerMessage":PRIVATE,"recovery":{"options":[],"details":{"body":PRIVATE}}}))).unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap()
        );
        assert!(!text.contains(PRIVATE), "{text}");
        assert!(!text.contains("do not reveal"), "{text}");
        assert!(text.contains("Recommended"), "{text}");
        assert!(text.contains("Exit"), "{text}");
        assert!(text.contains("Cost unknown"), "{text}");
        assert!(text.contains("openrouter.ai/activity"), "{text}");
    }
}

#[tokio::test]
async fn setup_distinguishes_unauthorized_and_forbidden_without_echoing_bodies() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    for (status, expected) in [(401, failure::KEY_REFUSED), (403, failure::ACCESS_REFUSED)] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(status).set_body_string(PRIVATE))
            .mount(&server)
            .await;
        let message = squad_cli::wizard::validate_key(&format!("{}/", server.uri()), PRIVATE)
            .await
            .unwrap_err();
        assert!(message.contains(expected), "{message}");
        assert!(message.contains("Recommended"));
        assert!(message.contains("3. Exit"));
        assert!(!message.contains(PRIVATE));
        if status == 403 {
            assert!(!message.contains("Replace or correct the key"));
        }
    }
    let malformed = squad_cli::wizard::validate_key("http://127.0.0.1:1/", "bad key")
        .await
        .unwrap_err();
    assert!(malformed.contains("invalid format"), "{malformed}");
}

#[tokio::test]
async fn doctor_forbidden_access_does_not_tell_people_to_replace_the_key() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(403).set_body_string(PRIVATE))
        .mount(&server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("OPENROUTER_API_KEY", PRIVATE)
        .env("OPENROUTER_BASE_URL", format!("{}/", server.uri()))
        .current_dir(root.path())
        .args(["doctor", "--online"])
        .output()
        .await
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains(failure::ACCESS_REFUSED), "{text}");
    assert!(!text.contains("replace OPENROUTER_API_KEY"), "{text}");
    assert!(!text.contains(PRIVATE));
}

#[test]
fn startup_model_check_failure_is_translated_instead_of_printing_report_json() {
    let report = json!({"models":[], "notice":null}).to_string();
    let text = failure::render(ErrorCode::MODEL_UNAVAILABLE, &report);
    assert!(text.starts_with(failure::NO_MODELS));
    assert!(text.contains("squad setup"));
    assert!(text.contains("squad doctor --online"));
    assert!(text.contains("3. Exit"));
    assert!(!text.contains("models\""));
}

#[test]
fn input_failures_from_ingestion_are_translated_before_work_starts() {
    let root = tempfile::tempdir().unwrap();
    for (name, content, expected) in [
        ("empty", vec![], "no text"),
        ("binary", vec![255], "UTF-8"),
        ("large", vec![b'x'; 1_048_577], "1 MiB"),
    ] {
        let path = root.path().join(name);
        std::fs::write(&path, content).unwrap();
        let raw = squad_cli::material::read("", Some(&path)).unwrap_err();
        let text = failure::render(ErrorCode::INTERNAL_ERROR, &raw);
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("Recommended"));
    }
    let raw = squad_cli::material::read("", Some(&root.path().join("missing"))).unwrap_err();
    assert!(failure::render(ErrorCode::INTERNAL_ERROR, &raw).contains("could not be read"));
}

#[test]
fn partial_startup_check_does_not_claim_that_no_models_answered() {
    let report = json!({"models":[{"nick":"member","model":"fixture/model","free":true,"ok":true,"detail":"ok","response":null,"latencyMs":1,"cachedAgeSeconds":null}],"notice":null}).to_string();
    let text = failure::render(ErrorCode::MODEL_UNAVAILABLE, &report);
    assert!(text.starts_with("Some model checks failed"), "{text}");
    assert!(!text.contains(failure::NO_MODELS));
}

#[test]
fn refusal_retains_action_types_but_never_echoes_private_drafts_or_details() {
    let mut error = squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, PRIVATE);
    let recovery = error.recovery.as_mut().unwrap();
    recovery.details = json!({"body":PRIVATE});
    recovery.options[0].label = PRIVATE.into();
    recovery.options[0].draft = Some(PRIVATE.into());
    for json_output in [false, true] {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        Output {
            quiet: false,
            json: json_output,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .refusal(support::ID.parse().unwrap(), &error, PRIVATE)
        .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap()
        );
        assert!(!text.contains(PRIVATE), "{text}");
        assert!(text.contains("Recommended"));
        assert!(text.contains("no new provider charge"));
        if json_output {
            let record: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                record["error"]["recovery"]["options"][0]["action"],
                "models"
            );
        }
    }
}

#[test]
fn first_run_command_failures_end_with_copyable_setup_choices() {
    for malformed in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_squad"));
        command
            .env_clear()
            .envs(squad_test_support::isolated_process_environment())
            .env("HOME", root.path())
            .current_dir(root.path())
            .args(["send", "@all hello"]);
        if malformed {
            command.env("OPENROUTER_API_KEY", "bad key");
        }
        let output = command.output().unwrap();
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert!(
            text.contains(if malformed {
                "invalid format"
            } else {
                "No OpenRouter key is configured"
            }),
            "{text}"
        );
        assert!(text.contains("squad setup"), "{text}");
        assert!(text.contains("squad doctor"), "{text}");
        assert!(text.contains("Recommended"));
        assert!(text.contains("3. Exit"));
        assert!(!text.contains("bad key"));
    }
}

#[test]
fn unknown_future_price_is_distinct_from_a_missing_final_receipt() {
    let price = failure::render(
        ErrorCode::COST_UNKNOWN,
        "Resolved model pricing is unavailable",
    );
    assert!(price.contains("No usable price"));
    assert!(!price.contains("no final receipt"));
    let receipt = failure::render(ErrorCode::COST_UNKNOWN, "pending receipt");
    assert!(receipt.contains("Cost unknown: this call has no final receipt."));
    assert!(receipt.contains("openrouter.ai/activity"));
}

#[test]
fn setup_renders_labelled_failure_choices_on_separate_lines() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let area = Rect::new(0, 0, 80, 24);
    let mut buffer = Buffer::empty(area);
    let message = failure::render(ErrorCode::CONFIG_INVALID, failure::KEY_REFUSED);
    squad_cli::wizard::render_key(area, &mut buffer, 0, &message);
    let screen = buffer
        .content
        .chunks(80)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(screen.contains("Key rejected"), "{screen}");
    assert!(screen.contains("1. Recommended"), "{screen}");
    assert!(screen.contains("3. Exit"), "{screen}");
    assert!(screen.contains("squad setup"), "{screen}");
}

#[test]
fn startup_check_records_hide_provider_bodies_and_private_readiness_details() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    Output { quiet:false, json:true, stdout:&mut stdout, stderr:&mut stderr }
        .record(json!({"type":"startup.model_checks","models":[{"ok":false,"detail":PRIVATE,"response":PRIVATE,"readiness":{"reason":PRIVATE}}],"droppedMembers":[]})).unwrap();
    let text = String::from_utf8(stdout).unwrap();
    assert!(!text.contains(PRIVATE));
    assert!(text.contains("Some model checks failed"));
    assert!(text.contains("Recommended"));
}

#[test]
fn forfeit_diagnostics_are_translated_in_text_and_json() {
    for json_output in [false, true] {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let id = support::ID;
        let event = support::event(
            1,
            "tournament.entry",
            json!({"messageId":id,"workId":id,"triggerEventId":id,"attempt":1,"contestId":id,"round":1,"replay":0,"entrant":"alpha","outcome":{"status":"forfeit","reasonCode":"timeout","text":PRIVATE}}),
        );
        Output {
            quiet: false,
            json: json_output,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .event(&event)
        .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap()
        );
        assert!(!text.contains(PRIVATE), "{text}");
        assert!(text.contains("Recommended"));
        assert!(text.contains("Cost unknown"));
    }
}

#[test]
fn usage_records_state_whether_final_cost_is_known() {
    for (unknown, expected) in [(0, "Known cost $0.250000"), (1, "Cost unknown")] {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        Output {
            quiet: false,
            json: true,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .record(
            json!({"type":"usage.total","calls":2,"knownCostUsd":0.25,"unknownCostCalls":unknown}),
        )
        .unwrap();
        let record: serde_json::Value = serde_json::from_slice(&stdout).unwrap();
        let message = record["chargeMessage"].as_str().unwrap();
        assert!(message.contains(expected), "{message}");
        assert!(message.contains("openrouter.ai/activity"));
    }
}

#[test]
fn reflected_prompt_cannot_turn_a_provider_error_into_a_bad_key_diagnosis() {
    let text = failure::render(
        ErrorCode::PROVIDER_ERROR,
        "upstream request body says invalid key and input file is empty",
    );
    assert!(
        text.starts_with("The provider could not complete this reply."),
        "{text}"
    );
    assert!(!text.contains("key has an invalid format"));
}

#[test]
fn startup_timeout_discloses_uncertain_check_charges() {
    let report = json!({"models":[{"nick":"member","model":"fixture/model","free":false,"ok":false,"detail":"timed out","response":null,"latencyMs":1,"cachedAgeSeconds":null}],"notice":null}).to_string();
    let text = failure::render(ErrorCode::MODEL_UNAVAILABLE, &report);
    assert!(text.contains("Cost unknown"), "{text}");
    assert!(text.contains("openrouter.ai/activity"));
    assert!(!text.contains("no new provider charge"));
}

#[test]
fn configuration_repair_that_restores_defaults_is_not_a_store_failure() {
    let text = failure::render(
        ErrorCode::CONFIG_INVALID,
        "SQUAD_MODEL_MEMBER must contain a model slug. Fix: remove this setting to restore its default.",
    );
    assert!(
        text.starts_with("The configuration contains an invalid setting."),
        "{text}"
    );
    assert!(!text.contains("session data could not be accessed"));
}
