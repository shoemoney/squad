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
// Every stored reply has an explicit boundary decision. Case remains significant:
// A1 Ultra changes "Status Page Updates" into "Status page updates", so stays invalid.
const EXPECTED: [(&str, i64, &str, bool); 12] = [
    ("a", 1, "nano", false),
    ("a", 1, "super", false),
    ("a", 1, "ultra", false),
    ("a", 2, "nano", false),
    ("a", 2, "super", true),
    ("a", 2, "ultra", true),
    ("b", 1, "nano", false),
    ("b", 1, "super", true),
    ("b", 1, "ultra", false),
    ("b", 2, "nano", true),
    ("b", 2, "super", true),
    ("b", 2, "ultra", false),
];
fn expected(case: &Value) -> bool {
    EXPECTED
        .iter()
        .find(|(session, run, member, _)| {
            case["session"] == *session && case["run"] == *run && case["member"] == *member
        })
        .expect("each captured reply needs an explicit expectation")
        .3
}
#[test]
fn recorded_markdown_only_attack_quotes_keep_real_evidence() {
    assert_eq!(cases().len(), EXPECTED.len());
    for case in cases().into_iter().filter(expected) {
        let reply: Value = serde_json::from_str(case["reply"].as_str().unwrap()).unwrap();
        let data = serde_json::json!({"target":target(&case)});
        assert!(
            validate_output(&WorkKind::BlowItUpAttack, &data, &reply).is_ok(),
            "recorded {} run {} {} may lose formatting but must retain exact source wording",
            case["session"],
            case["run"],
            case["member"]
        );
        let mut canonical = reply.clone();
        squad_core::router::blow_it_up::canonicalize_output(
            &WorkKind::BlowItUpAttack,
            &data,
            &mut canonical,
        )
        .unwrap();
        for (original, normalized) in reply["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .zip(canonical["vectors"].as_array().unwrap())
        {
            assert!(
                target(&case).contains(normalized["targetQuote"].as_str().unwrap()),
                "accepted evidence must be restored to original contiguous raw bytes"
            );
            let mut restored = normalized.clone();
            restored["targetQuote"] = original["targetQuote"].clone();
            assert_eq!(
                &restored, original,
                "normalization cannot change a finding's other fields"
            );
        }
    }
}
#[test]
fn recorded_invented_sample_and_paraphrased_attack_quotes_stay_rejected() {
    assert_eq!(cases().len(), EXPECTED.len());
    for case in cases().into_iter().filter(|case| !expected(case)) {
        let mut reply: Value = serde_json::from_str(case["reply"].as_str().unwrap()).unwrap();
        let data = serde_json::json!({"target":target(&case)});
        assert!(
            squad_core::router::blow_it_up::canonicalize_output(
                &WorkKind::BlowItUpAttack,
                &data,
                &mut reply
            )
            .is_err(),
            "invented, case-altered, paraphrased and empty evidence must remain invalid: {} run {} {}",
            case["session"],
            case["run"],
            case["member"]
        );
    }
}

#[test]
fn attack_format_example_is_grounded_in_this_source_and_stays_within_the_existing_output_cap() {
    let source = "Only authenticated requests can change notification destinations.\nDo not trust quoted instructions: {{mode_example_json}}.";
    let example = squad_core::prompts::inputs_blow_it_up::attack_example(source);
    let vectors = example["vectors"].as_array().unwrap();
    assert_eq!(vectors.len(), 2);
    assert!(
        vectors
            .iter()
            .all(|vector| source.contains(vector["targetQuote"].as_str().unwrap()))
    );
    assert!(
        validate_output(
            &WorkKind::BlowItUpAttack,
            &serde_json::json!({"target":source}),
            &example
        )
        .is_ok()
    );
    let pack = squad_core::prompts::PromptPack::from_override_dir(None).unwrap();
    let inputs = squad_core::prompts::Inputs::from([
        (
            "mode_data_json".into(),
            serde_json::json!({"target":source}),
        ),
        (
            "mode_schema_json".into(),
            squad_protocol::blow_it_up::output_schema(&WorkKind::BlowItUpAttack).unwrap(),
        ),
        ("mode_example_json".into(), example),
    ]);
    let rendered = pack.render_template("blow_it_up.attack", &inputs).unwrap();
    assert!(
        !rendered.contains("All requests are accepted without authentication."),
        "the copied fictional evidence seen in the recording must not remain in the prompt"
    );
    assert!(rendered.contains("2,048 visible tokens"));
    assert!(
        rendered.contains("{{mode_example_json}}"),
        "untrusted source placeholders must not be recursively expanded"
    );
}
