// Response contracts taken from squad-core/tests/survey_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn task_data(body: &serde_json::Value) -> serde_json::Value {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .flat_map(|m| m["content"].as_str().unwrap().lines())
        .filter_map(|s| serde_json::from_str::<serde_json::Value>(s).ok())
        .find(|v| v.get("answers").is_some() || v.get("claims").is_some() || v.get("map").is_some())
        .unwrap()
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        use serde_json::json;
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"].to_string();
        let value = if text.contains("extract atomic claims") {
            let d = task_data(&body);
            json!({"claims":[{"id":"c1","claim":"Testing catches regressions.","sourceAnswerIds":[d["answers"][0]["messageId"].clone()]}]})
        } else if text.contains("independent claim vote")
            || text.contains("reconsider selected claims")
        {
            let second = text.contains("reconsider selected claims");
            let d = task_data(&body);
            json!({"votes":d["claims"].as_array().unwrap().iter().map(|c| {let mut b=json!({"claimId":c["claimId"],"vote":"AGREE","reason":"Tests detect changed behavior.","confidence":4});if second {b["changeEvidence"]=json!("A controlled counterexample");}b}).collect::<Vec<_>>()})
        } else if text.contains("write the human's claim map") {
            let d = task_data(&body);
            let entries = |band: &str| {
                d["map"].as_array().unwrap().iter().filter(|m|m["bands"].as_array().unwrap().contains(&json!(band))).map(|m|json!({"claimId":m["claimId"],"explanation":"Recorded votes support this classification.","settlingQuestion":"What reproducible test would distinguish the positions?"})).collect::<Vec<_>>()
            };
            json!({"consensus":entries("consensus"),"contested":entries("contested"),"loneInsights":entries("loneInsights"),"loneDissents":entries("loneDissents"),"rejectedOutliers":entries("rejectedOutliers"),"limitations":"Models share blind spots; missing answers, votes and revotes remain missing."})
        } else {
            return streaming("Testing catches regressions. PRIVATE_WHOLE_ANSWER", "stop");
        };
        structured_judge(value)
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
