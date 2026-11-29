// Response contracts taken from squad-core/tests/census_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        if body["response_format"]["json_schema"]["name"] != "census_response" {
            return streaming("ordinary response", "stop");
        }
        let material = extract_data(text);
        let output = if text.contains("Hunt independently") {
            serde_json::json!({"gaps":[{"localId":"one","omission":"No backup process","consequence":"Data may be lost"}]})
        } else if text.contains("Merge the independent findings") {
            serde_json::json!({"ledger":[{"id":"gap","omission":"No backup process","consequence":"Data may be lost","lenses":["failure modes"],"sourceFindIds":material["sourceIds"]}]})
        } else if text.contains("Independently rate") {
            let covered = material["plan"].as_str().unwrap().contains("back up daily");
            let additions = if material["plan"].as_str().unwrap().contains("ADDITION_TEST") {
                vec![
                    serde_json::json!({"localId":"extra","omission":"No sunset process","consequence":"Unbounded operating costs","lens":"the day after success"}),
                ]
            } else {
                vec![]
            };
            serde_json::json!({"ratings":material["ledger"].as_array().unwrap().iter().map(|g|serde_json::json!({"gapId":g["id"],"rating":if covered{"covered"}else{"real"},"reason":"Evidence","citation":if covered{serde_json::json!({"location":"plan","quote":"back up daily"})}else{serde_json::Value::Null}})).collect::<Vec<_>>(),"additions":additions})
        } else if text.contains("Finalize the ledger") {
            let outcomes = material["outcomes"].as_array().unwrap();
            let additions = if material["additionIds"].as_array().unwrap().is_empty() {
                vec![]
            } else {
                vec![
                    serde_json::json!({"id":"addition","omission":"No sunset process","consequence":"Unbounded operating costs","sourceAdditionIds":material["additionIds"]}),
                ]
            };
            serde_json::json!({"confirmed":outcomes.iter().filter(|g|matches!(g["disposition"].as_str(),Some("confirmed"|"unresolved"))).map(|g|serde_json::json!({"gapId":g["gap"]["id"],"priority":"Prevent permanent loss"})).collect::<Vec<_>>(),"covered":outcomes.iter().filter(|g|g["disposition"]=="covered").map(|g|g["gap"]["id"].clone()).collect::<Vec<_>>(),"trivial":outcomes.iter().filter(|g|g["disposition"]=="trivial").map(|g|g["gap"]["id"].clone()).collect::<Vec<_>>(),"additions":additions})
        } else {
            return streaming("ordinary response", "stop");
        };
        if text.contains("FENCED_REPLIES") {
            // Live: Opus 5.5 without response_format wrapped its JSON in a ```json fence.
            return streaming(&format!("```json\n{output}\n```"), "stop");
        }
        streaming(&output.to_string(), "stop")
    }
}

fn extract_data(text: &str) -> serde_json::Value {
    for (i, c) in text.char_indices() {
        if c == '{' {
            let mut stream =
                serde_json::Deserializer::from_str(&text[i..]).into_iter::<serde_json::Value>();
            if let Some(Ok(v)) = stream.next()
                && v.get("plan").is_some()
            {
                return v;
            }
        }
    }
    panic!("No mode data in prompt: {text}")
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
