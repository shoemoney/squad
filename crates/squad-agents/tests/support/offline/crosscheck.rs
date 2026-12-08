// Response contracts taken from squad-core/tests/crosscheck_room.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        use serde_json::json;
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let prompt = body["messages"][1]["content"].as_str().unwrap();
        let data: serde_json::Value = prompt
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .find(|v| v.get("task").is_some())
            .unwrap();
        let result = match data["task"].as_str().unwrap() {
            "extract_goal" => {
                json!({"goal":"Keep the service available","constraints":[],"uncertainties":[]})
            }
            "inventory" => {
                json!({"items":(0..3).map(|i|json!({"localId":format!("local{i}"),"item":format!("{} case {}", squad_protocol::human::humanize(data["lens"].as_str().unwrap_or("coverage")), i + 1),"rationale":"An explicit obligation"})).collect::<Vec<_>>()})
            }
            "normalize_inventory" => {
                let items=data["inventories"].as_array().unwrap().iter().enumerate().flat_map(|(i,inv)|inv[2]["items"].as_array().unwrap().iter().enumerate().map(move |(j,item)|json!({"id":format!("n{i}-{j}"),"lens":inv[1],"item":item["item"],"sourceItemIds":[{"inventoryEventId":inv[0],"localId":item["localId"]}]}))).collect::<Vec<_>>();
                let typed =
                    serde_json::from_value::<Vec<squad_protocol::CrosscheckNormalizedItem>>(json!(
                        items
                    ))
                    .unwrap();
                let keys = squad_core::orchestrator::crosscheck::candidates(&typed)
                    .unwrap()
                    .into_iter()
                    .map(|(k, _)| k)
                    .collect::<Vec<_>>();
                json!({"items":items,"priorityOrder":keys})
            }
            "review" => {
                json!({"cells":data["cells"].as_array().unwrap().iter().map(|c|json!({"cellId":c["cellId"],"status":"gap","citation":null,"reason":"Missing handling","proposedFix":"Add a concrete control"})).collect::<Vec<_>>()})
            }
            "audit" => {
                json!({"audits":data["samples"].as_array().unwrap().iter().map(|c|json!({"cellId":c["cellId"],"verdict":"upheld","reason":"Supported","citation":null})).collect::<Vec<_>>(),"missedCase":{"case":"An additional scenario","reason":"Independent test","proposedFix":"Add coverage"}})
            }
            "rule" => {
                json!({"cells":data["grid"]["cells"].as_array().unwrap().iter().map(|c|json!({"cellId":c["cellId"],"status":"gap","citation":null,"reason":"Missing handling","proposedFix":"Add a concrete control"})).collect::<Vec<_>>(),"additions":data["audits"].as_array().unwrap().iter().map(|a|json!({"auditWorkId":a["workId"],"decision":{"kind":"rejected"},"reason":"Already represented"})).collect::<Vec<_>>(),"residualRisks":[]})
            }
            other => panic!("unknown {other}"),
        };
        structured_judge(result)
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
