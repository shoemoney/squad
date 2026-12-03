//! Exact first replies retained by the beta demo's mode_repairs table.
//! The recording did not retain final repaired replies or finish reasons.
use serde_json::Value;
use squad_core::router::blow_it_up::validate_output;
use squad_protocol::WorkKind;
fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "fixtures/attack-demo-beta/rejected-replies.json"
    ))
    .unwrap()
}
fn target(case: &Value) -> &'static str {
    match case["targetFile"].as_str().unwrap() {
        "a-target.txt" => include_str!("fixtures/attack-demo-beta/a-target.txt"),
        "b-target.txt" => include_str!("fixtures/attack-demo-beta/b-target.txt"),
        _ => panic!("unknown fixture target"),
    }
}
#[test]
fn recorded_markdown_only_attack_quotes_keep_real_evidence() {
    for (session, run, member) in [
        ("a", 2, "super"),
        ("a", 2, "ultra"),
        ("b", 1, "super"),
        ("b", 2, "super"),
        ("b", 2, "nano"),
    ] {
        let case = cases()
            .into_iter()
            .find(|case| {
                case["session"] == session && case["run"] == run && case["member"] == member
            })
            .unwrap();
        let reply: Value = serde_json::from_str(case["reply"].as_str().unwrap()).unwrap();
        assert!(
            validate_output(
                &WorkKind::BlowItUpAttack,
                &serde_json::json!({"target":target(&case)}),
                &reply
            )
            .is_ok(),
            "recorded {session} reply only omits Markdown emphasis/code delimiters; every quotation must still map to contiguous original source evidence"
        );
    }
}
#[test]
fn recorded_invented_sample_and_paraphrased_attack_quotes_stay_rejected() {
    for case in cases().into_iter().filter(|case| {
        (case["member"] == "nano" && !(case["session"] == "b" && case["run"] == 2))
            || (case["session"] == "b" && case["run"] == 2 && case["member"] == "ultra")
            || (case["session"] == "a" && case["run"] == 1 && case["member"] == "super")
    }) {
        let reply: Value = serde_json::from_str(case["reply"].as_str().unwrap()).unwrap();
        assert!(
            validate_output(
                &WorkKind::BlowItUpAttack,
                &serde_json::json!({"target":target(&case)}),
                &reply
            )
            .is_err(),
            "invented, paraphrased and empty evidence must remain invalid: {} run {} {}",
            case["session"],
            case["run"],
            case["member"]
        );
    }
}
