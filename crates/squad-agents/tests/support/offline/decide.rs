// Response contracts taken from squad-core/tests/decide_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn data(text: &str) -> serde_json::Value {
    let raw = text
        .split("Authorized input: ")
        .nth(1)
        .expect("input")
        .split("\nSchema:")
        .next()
        .unwrap();
    serde_json::from_str(raw).unwrap()
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        if body["response_format"]["json_schema"]["name"] != "decide_response" {
            return streaming("ordinary response", "stop");
        }
        let d = data(text);
        let title = if text.starts_with("Propose exactly") {
            "DecideOptionProposal"
        } else if text.starts_with("Merge duplicate") {
            "DecideShortlist"
        } else if text.starts_with("Propose one") {
            "DecideCriteria"
        } else if text.starts_with("Merge synonymous") {
            "DecideFreeze"
        } else if text.starts_with("Score every") {
            "DecideScores"
        } else {
            "DecideExplanation"
        };
        let output = match title {
            "DecideOptionProposal" => {
                serde_json::json!({"options":[{"localId":"a","name":"Build","description":"Build the service"},{"localId":"b","name":"Buy","description":"Buy the service"}]})
            }
            "DecideShortlist" => {
                serde_json::json!({"options":([("a","Build"),("b","Buy")]).iter().enumerate().map(|(i,(id,name))|serde_json::json!({"optionId":format!("o{}",i+1),"name":name,"description":"A service","sources":d["proposals"].as_array().unwrap().iter().map(|p|serde_json::json!({"memberLabel":p["memberLabel"],"localId":id})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
            }
            "DecideCriteria" => {
                serde_json::json!({"criteria":[{"localId":"a","name":"Cost","definition":"Lower cost is better","weight":60},{"localId":"b","name":"Reliability","definition":"More reliable is better","weight":40}]})
            }
            "DecideFreeze" => {
                serde_json::json!({"criteria":([("a","Cost"),("b","Reliability")]).iter().enumerate().map(|(i,(id,name))|serde_json::json!({"criterionId":format!("c{}",i+1),"name":name,"definition":"Higher scores are better","sources":d["proposals"].as_array().unwrap().iter().map(|p|serde_json::json!({"memberLabel":p["memberLabel"],"localId":id})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
            }
            "DecideScores" => {
                serde_json::json!({"cells":d["options"].as_array().unwrap().iter().flat_map(|o|d["criteria"].as_array().unwrap().iter().map(move |c|serde_json::json!({"optionId":o["optionId"],"criterionId":c["criterionId"],"score":if o["optionId"]=="o1"{8}else{5},"evidence":"Source assumptions support this score"}))).collect::<Vec<_>>()})
            }
            "DecideExplanation" => {
                serde_json::json!({"flipConditions":[],"dissents":[],"evidenceGaps":["Validate cost estimates"]})
            }
            _ => panic!("unknown schema {title}"),
        };
        streaming(&output.to_string(), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
