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
                assert_eq!(
                    bass_ackwards_prd::prose_words(&reply),
                    if index == 2 { 767 } else { 1059 },
                    "the exact retained reply must reproduce its recorded word-budget rejection"
                );
            }
            Err(_) => assert_eq!(
                case["finishReason"], "length",
                "only the captured truncated fallback is incomplete JSON"
            ),
        }
    }
}

#[test]
fn captured_c_trees_assemble_with_every_original_source_and_dependency() {
    use squad_protocol::bass_ackwards_prd::*;
    let data: Value =
        serde_json::from_str(include_str!("fixtures/prd-demo-c/input-1.json")).unwrap();
    let done: BassAckwardsPrdDone = serde_json::from_value(data["done"].clone()).unwrap();
    let doc =
        squad_core::orchestrator::bass_ackwards_prd::assemble_trees(&data["trees"], &done).unwrap();
    validate_output(
        &WorkKind::BassAckwardsPrdMerge,
        &data,
        &serde_json::to_value(&doc).unwrap(),
    )
    .unwrap();
    let referenced = doc
        .lines()
        .iter()
        .flat_map(|line| line.sources.iter().cloned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        referenced,
        data["sourceIds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap().to_owned())
            .collect()
    );
    for tree in data["trees"].as_array().unwrap() {
        for node in tree["tree"]["nodes"].as_array().unwrap() {
            let id = node["nodeId"].as_str().unwrap();
            let line = doc
                .lines()
                .into_iter()
                .find(|line| line.sources.iter().any(|source| source == id))
                .unwrap();
            assert_eq!(line.text, node["deliverable"].as_str().unwrap());
            if let Some(parent) = node["parent"].as_str() {
                let parent = doc
                    .lines()
                    .into_iter()
                    .find(|line| line.sources.iter().any(|source| source == parent))
                    .unwrap();
                assert!(parent.depends_on.contains(&line.local_id));
            }
        }
    }
}
