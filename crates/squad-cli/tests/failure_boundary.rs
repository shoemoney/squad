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
    assert!(text.starts_with("The selected room has no checked member-and-judge combination."));
    assert!(text.contains("squad catalog"));
    assert!(text.contains("without checking"));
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
    assert!(failure::render(ErrorCode::INTERNAL_ERROR, &raw).contains("does not exist"));
}

#[test]
fn partial_startup_check_does_not_claim_that_no_models_answered() {
    let report = json!({"models":[{"nick":"member","model":"fixture/model","free":true,"ok":true,"detail":"ok","response":null,"latencyMs":1,"cachedAgeSeconds":null}],"notice":null}).to_string();
    let text = failure::render(ErrorCode::MODEL_UNAVAILABLE, &report);
    assert!(
        text.starts_with("The selected room has no checked member-and-judge combination."),
        "{text}"
    );
    assert!(!text.contains(failure::NO_MODELS));
}

#[test]
fn refusal_retains_action_types_but_never_echoes_private_drafts_or_details() {
    let mut error = squad_core::router::error(ErrorCode::CONTEXT_TOO_LARGE, PRIVATE);
    let recovery = error.recovery.as_mut().unwrap();
    recovery.details = json!({"body":PRIVATE});
    recovery.options[0].label = PRIVATE.into();
    recovery.options[0].draft = Some(PRIVATE.into());
    let public = squad_cli::failure::PublicCause::fixed(
        squad_cli::failure::PublicPhrase::ContestDraftReview,
    );
    for (json_output, cause) in [false, true]
        .into_iter()
        .flat_map(|json| [None, Some(&public)].map(move |cause| (json, cause)))
    {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        Output {
            quiet: false,
            json: json_output,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .refusal(support::ID.parse().unwrap(), &error, cause)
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
    assert!(text.contains("Recommended"));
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
    for (unknown, expected) in [(0, "Known cost $0.25"), (1, "Cost unknown")] {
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
        text.starts_with("The provider could not complete this reply"),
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

#[tokio::test]
async fn nested_work_error_is_private_in_normal_verbose_and_saved_records() {
    for verbose in [false, true] {
        let key = "sk-or-v1-another-credential-not-configured";
        let token = "Bearer another-private-token";
        let body = r#"{"messages":[{"role":"user","content":"PRIVATE_FULL_REQUEST_BODY"}],"model":"private/model"}"#;
        for probe in [key, token, body] {
            let event = support::event(
                1,
                "work.state",
                json!({"workId":support::ID,"triggerEventId":support::ID,"target":"alpha","contextId":"member:alpha","attempt":1,"status":"failed","error":{"code":"PROVIDER_TIMEOUT","text":probe,"providerMessage":probe,"retryable":false}}),
            );
            let room = support::FakeRoom::default();
            room.progress.set(squad_cli::room_api::Progress::Failed);
            room.emitted.borrow_mut().push(event);
            let mut args = support::args("@all inspect", true, false);
            args.verbose = verbose;
            let (_, text, stderr) = support::send(&room, &args, None).await;
            assert!(stderr.is_empty());
            let saved = tempfile::NamedTempFile::new().unwrap();
            std::fs::write(saved.path(), &text).unwrap();
            let saved_text = std::fs::read_to_string(saved.path()).unwrap();
            for private in [key, "another-private-token", "PRIVATE_FULL_REQUEST_BODY"] {
                assert!(!saved_text.contains(private), "verbose={verbose}");
            }
            assert!(text.contains("timed out"));
            assert!(text.contains(support::ID));
        }
    }
}

#[test]
fn recommendations_do_not_submit_new_paid_requests_or_restart_scans() {
    for code in [
        ErrorCode::IDEMPOTENCY_CONFLICT,
        ErrorCode::REGEN_NOT_ALLOWED,
        ErrorCode::MESSAGE_TOO_LARGE,
        ErrorCode::CONTEXT_TOO_LARGE,
        ErrorCode::DEBATE_TOPIC_MISMATCH,
    ] {
        let text = failure::render(code, "Input is empty");
        let recommendation = text
            .lines()
            .find(|line| line.starts_with("1. Recommended"))
            .unwrap();
        assert!(!recommendation.contains("squad send"), "{recommendation}");
        assert!(!recommendation.contains("send the message again"));
        assert!(!recommendation.contains("squad run plan '"));
    }
}

#[test]
fn mapped_causes_remain_distinct_and_budget_amounts_survive() {
    let cases = [
        (
            ErrorCode::INVALID_COMMAND,
            "Plan output must end in -prd.md",
            "filename must end in -prd.md",
        ),
        (
            ErrorCode::CONFIG_INVALID,
            "Cannot start async runtime: TOKIO_WORKER_THREADS must be positive",
            "TOKIO_WORKER_THREADS must be a positive",
        ),
        (
            ErrorCode::MODEL_CATALOG_UNAVAILABLE,
            "MODEL_RESOLUTION_FAILED catalog: invalid JSON",
            "returned a model catalog",
        ),
        (
            ErrorCode::INTERNAL_ERROR,
            "database is locked",
            "database is busy or locked",
        ),
    ];
    for (code, raw, cause) in cases {
        assert!(
            failure::render(code, raw)
                .lines()
                .next()
                .unwrap()
                .contains(cause)
        );
    }
    let budget = failure::render(
        ErrorCode::DAILY_MAX_REACHED,
        "This step may cost up to $4.20; $1.50 is left of today's $10.00 limit.",
    );
    for amount in ["$4.20", "$1.50", "$10.00"] {
        assert!(budget.lines().next().unwrap().contains(amount));
    }
    let context = failure::render(
        ErrorCode::CONTEXT_TOO_LARGE,
        "provider body says invalid key and whitespace",
    );
    assert!(!context.lines().next().unwrap().contains("key"));
}

#[test]
fn proof_failures_respect_receipts_and_dispatch_state() {
    use squad_agents::openrouter::TransportError as T;
    use squad_cli::failure::proof_transport_failure;
    assert!(
        proof_transport_failure(&T::RequestNotSent, None)
            .contains("no new provider charge is possible")
    );
    assert!(proof_transport_failure(&T::Deadline, None).contains("Cost unknown:"));
    let known = proof_transport_failure(&T::Disconnected, Some(0.25));
    assert!(known.contains("Known cost $0.25."));
    assert!(!known.contains("Cost unknown:"));
}

#[test]
fn startup_model_rows_preserve_the_rejected_key_cause() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    Output { quiet:false, json:true, stdout:&mut stdout, stderr:&mut stderr }
        .record(json!({"type":"startup.model_checks","models":[{"nick":"member","model":"fixture/model","free":true,"priceKnown":true,"ok":false,"detail":"no access; key rejected","response":PRIVATE,"readiness":null,"latencyMs":0,"cachedAgeSeconds":null}],"droppedMembers":[]})).unwrap();
    let text = String::from_utf8(stdout).unwrap();
    assert!(text.contains("Key rejected"), "{text}");
    assert!(text.contains("Recommended"));
    assert!(!text.contains(PRIVATE));
}

#[test]
fn executable_argument_errors_withhold_keys_and_bearers() {
    for json in [false, true] {
        for private in [
            "sk-or-v1-0123456789abcdef0123456789abcdef",
            "Bearer a-different-private-token",
        ] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_squad"));
            command
                .env_clear()
                .envs(squad_test_support::isolated_process_environment())
                .arg(private);
            if json {
                command.arg("--json");
            }
            let result = command.output().unwrap();
            assert_eq!(result.status.code(), Some(2));
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(!text.contains(private), "{text}");
            assert!(!text.contains("PRIVATE_REQUEST_BODY"));
            assert!(!text.contains("a-different-private-token"));
            assert!(text.contains("Recommended"));
            assert!(text.contains("Exit"));
        }
    }
}

#[test]
fn damaged_session_rows_have_recovery_in_human_and_json_listings() {
    let summary = squad_cli::sessions::Summary {
        diagnostic: None,
        id: support::ID.into(),
        short_id: "01900000".into(),
        last_opened: String::new(),
        opened_millis: 0,
        messages: 0,
        first_prompt: String::new(),
        name: String::new(),
        mode: String::new(),
        cost_micros: 0,
        damaged: true,
        store_path: "saved/squad.db".into(),
    };
    let human = squad_cli::sessions::render(std::slice::from_ref(&summary));
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    }
    .record(json!({"type":"sessions","sessions":[summary]}))
    .unwrap();
    for text in [human, String::from_utf8(stdout).unwrap()] {
        assert!(text.contains("Recommended"));
        assert!(text.contains("3. Exit"));
        assert!(text.contains(support::ID));
    }
    assert!(stderr.is_empty());
}

#[test]
fn real_input_failures_preserve_missing_encoding_empty_and_size_causes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("input.txt");
    let missing = squad_cli::material::read("", Some(&path)).unwrap_err();
    assert!(
        failure::render(ErrorCode::INVALID_COMMAND, &missing)
            .starts_with("The input file does not exist.")
    );
    let mut split_unicode = vec![b'x'; 1_048_575];
    split_unicode.extend_from_slice("€".as_bytes());
    for (bytes, expected) in [
        (vec![255], "not UTF-8"),
        (vec![], "contains no text"),
        (vec![b'x'; 1_048_577], "at most 1 MiB"),
        (split_unicode, "at most 1 MiB"),
    ] {
        std::fs::write(&path, bytes).unwrap();
        let error = squad_cli::material::read("", Some(&path)).unwrap_err();
        let text = failure::render(ErrorCode::INVALID_COMMAND, &error);
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("Recommended"));
        assert!(!text.contains("squad send"));
        assert!(!text.contains("database"));
    }
}

#[test]
fn round_three_all_judge_failures_and_wrapped_errors_disclose_charge_uncertainty() {
    for code in [
        ErrorCode::JUDGE_INVALID_VERDICT,
        ErrorCode::JUDGE_INVALID_RANKING,
        ErrorCode::CONTEXT_TOO_LARGE,
        ErrorCode::RATE_LIMITED,
    ] {
        let error = serde_json::from_value(
            json!({"code":code,"text":"wrapped dependency: INTERNAL_BODY","retryable":false}),
        )
        .unwrap();
        let text = failure::render_payload(&error);
        assert!(text.contains("Cost unknown:"), "{text}");
        assert!(!text.contains("INTERNAL_BODY"));
    }
}
#[test]
fn internal_errors_never_claim_no_model_call_was_started() {
    // A worker fault can follow a request that reached the provider.
    let error = serde_json::from_value(
        json!({"code":ErrorCode::INTERNAL_ERROR,"text":"wrapped dependency: INTERNAL_BODY","retryable":false}),
    )
    .unwrap();
    let text = failure::render_payload(&error);
    assert!(text.contains("Cost unknown:"), "{text}");
    assert!(!text.contains("No model call was started"), "{text}");
    assert!(!text.contains("INTERNAL_BODY"));
}
#[test]
fn internal_error_after_send_with_unknown_result_shows_the_unknown_charge_line() {
    // Shape written by executor.rs live_unknown: recovery.details.resultUnknown.
    for code in [ErrorCode::INTERNAL_ERROR, ErrorCode::PROVIDER_ERROR] {
        let error = serde_json::from_value(json!({
            "code": code,
            "text": "Worker stopped. This request durably started, but no local result was committed.",
            "retryable": false,
            "recovery": {"options": [], "details": {"resultUnknown": true, "automaticResubmission": false}}
        }))
        .unwrap();
        let text = failure::render_payload(&error);
        assert!(text.contains("Cost unknown:"), "{code:?}: {text}");
        assert!(
            !text.contains("No model call was started"),
            "{code:?}: {text}"
        );
    }
}
#[test]
fn closed_room_feed_json_error_keeps_the_may_have_run_charge_warning() {
    let text = failure::render_with_session(ErrorCode::NOT_READY, "", None);
    assert!(text.contains("Cost unknown:"), "{text}");
    assert!(!text.contains("No model call was started"), "{text}");
}
#[test]
fn round_three_first_run_and_local_input_state_no_model_charge_for_this_attempt() {
    for (code, diagnostic) in [
        (
            ErrorCode::CREDENTIALS_MISSING,
            "No OpenRouter key is configured.",
        ),
        (ErrorCode::CONFIG_INVALID, "Paste a key without whitespace."),
        (ErrorCode::CONFIG_INVALID, failure::KEY_REFUSED),
        (ErrorCode::INVALID_COMMAND, "Input file does not exist"),
    ] {
        let text = failure::render(code, diagnostic);
        assert!(
            text.contains("No model call was started for this operation"),
            "{text}"
        );
    }
}
#[test]
fn round_three_panic_child() {
    if std::env::var_os("SQUAD_TEST_PRIVATE_PANIC").is_some() {
        failure::install_panic_boundary();
        panic!("INTERNAL_BODY sk-or-v1-not-a-real-key");
    }
}
#[test]
fn round_three_panic_withholds_payload_and_discloses_unknown_charges() {
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "round_three_panic_child", "--nocapture"])
        .env("SQUAD_TEST_PRIVATE_PANIC", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&result.stderr);
    assert!(!text.contains("INTERNAL_BODY"));
    assert!(text.contains("Cost unknown:"), "{text}");
}

#[tokio::test]
async fn account_connection_and_service_failures_are_distinct_and_unbilled() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let network = squad_cli::wizard::validate_key("http://127.0.0.1:1/", PRIVATE)
        .await
        .unwrap_err();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_string("INTERNAL_BODY"))
        .mount(&server)
        .await;
    let service = squad_cli::wizard::validate_key(&format!("{}/", server.uri()), PRIVATE)
        .await
        .unwrap_err();
    assert!(network.contains("could not reach"), "{network}");
    assert!(
        service.contains("service is temporarily unavailable"),
        "{service}"
    );
    for text in [network, service] {
        assert!(text.contains("No model call was started"));
        assert!(!text.contains("INTERNAL_BODY"));
    }
}

#[test]
fn shared_money_display_never_erases_a_known_nonzero_charge() {
    assert!(
        failure::charge_text(failure::Charge::Known(0.000001)).starts_with("Known cost $0.000001.")
    );
    assert!(failure::charge_text(failure::Charge::Known(0.25)).starts_with("Known cost $0.25."));
}

#[test]
fn invalid_receipts_cannot_be_described_as_known_costs() {
    for amount in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(failure::charge_text(failure::Charge::Known(amount)).contains("Cost unknown:"));
    }
}

#[test]
fn a_safe_cause_before_a_details_line_survives_the_outer_boundary() {
    let text = failure::render(
        ErrorCode::PROVIDER_ERROR,
        "Key rejected; OpenRouter refused this key.\ndetails: HTTP 401",
    );
    assert!(
        text.starts_with("Key rejected; OpenRouter refused this key."),
        "{text}"
    );
    assert!(text.contains("Cost unknown:"));
}
