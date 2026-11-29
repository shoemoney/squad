// Response contracts taken from squad-core/tests/rank_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn extract(text: &str) -> serde_json::Value {
    let start = text
        .find("Input:\n")
        .or_else(|| text.find("Anonymous evidence and computed result:\n"))
        .unwrap();
    let tail = &text[start..];
    let brace = tail.find('{').unwrap();
    serde_json::Deserializer::from_str(&tail[brace..])
        .into_iter::<serde_json::Value>()
        .next()
        .unwrap()
        .unwrap()["input"]
        .clone()
}

impl Respond for Answers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract(text);
        let output = if let Some(pairs) = data["pairs"].as_array() {
            serde_json::json!({"choices":pairs.iter().map(|p|serde_json::json!({"pairId":p["pairId"],"winner":"A","reason":"Greater practical impact"})).collect::<Vec<_>>()})
        } else {
            serde_json::json!({"top":data["topIds"].as_array().unwrap().iter().map(|id|serde_json::json!({"itemId":id,"why":"Supported by the pairwise comparisons"})).collect::<Vec<_>>(),"cycles":data["cycleIds"].as_array().unwrap().iter().map(|id|serde_json::json!({"cycleId":id,"reading":"Criterion conflict or noise"})).collect::<Vec<_>>(),"caveats":"Close gaps are uncertain"})
        };
        ResponseTemplate::new(200).set_body_raw(
            stream_body(&output.to_string(), "stop"),
            "text/event-stream",
        )
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
