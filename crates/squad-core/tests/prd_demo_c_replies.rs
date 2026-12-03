use serde_json::Value;
use squad_protocol::{WorkKind, bass_ackwards_prd};
#[test]
fn recorded_c_merge_failures_preserve_actual_diagnostics_and_limits() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/prd-demo-c/merge-replies.json")).unwrap();
    assert_eq!(cases.len(), 4);
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(case["wordLimit"], 600);
        assert_eq!(case["visibleTokens"], 2048);
        let data: Value = serde_json::from_str(match case["inputFile"].as_str().unwrap() {
            "input-1.json" => include_str!("fixtures/prd-demo-c/input-1.json"),
            "input-2.json" => include_str!("fixtures/prd-demo-c/input-2.json"),
            _ => panic!("unknown input"),
        })
        .unwrap();
        assert_eq!(data["trees"].as_array().unwrap().len(), 3);
        match serde_json::from_str::<Value>(case["reply"].as_str().unwrap()) {
            Ok(reply) if index == 0 => assert!(
                bass_ackwards_prd::validate_output(&WorkKind::BassAckwardsPrdMerge, &data, &reply)
                    .unwrap_err()
                    .message
                    .contains("provenance")
            ),
            Ok(reply) => {
                bass_ackwards_prd::validate_output(&WorkKind::BassAckwardsPrdMerge, &data, &reply)
                    .unwrap();
                assert!(
                    bass_ackwards_prd::prose_words(&reply) > 600,
                    "the recorded complete response exceeded the actual budget"
                );
            }
            Err(_) => assert_eq!(
                case["finishReason"], "length",
                "only the captured truncated fallback is incomplete JSON"
            ),
        }
    }
}
