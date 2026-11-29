// Response contracts taken from squad-core/tests/debugging_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn extract(text: &str) -> serde_json::Value {
    for (i, c) in text.char_indices() {
        if c == '{'
            && let Some(Ok(v)) = serde_json::Deserializer::from_str(&text[i..])
                .into_iter::<serde_json::Value>()
                .next()
            && v.get("input").is_some()
        {
            return v["input"].clone();
        }
    }
    panic!("no input");
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract(text);
        let brief = data["brief"].as_str().unwrap();
        let schema = &body["response_format"]["json_schema"]["schema"]["properties"];
        let repair = text.contains("failed validation");
        if (brief.contains("SKIP_ONE") && body["model"] == "fixture/member5"
            || brief.contains("QUORUM") && body["model"] != "fixture/member0")
            && schema.get("hypotheses").is_some()
            && schema["hypotheses"]["items"]
                .get("$ref")
                .is_some_and(|v| v.as_str().unwrap_or("").ends_with("DebuggingHypothesis"))
        {
            return ResponseTemplate::new(503);
        }
        let output = if data.get("tables").is_some() {
            if brief.contains("FAIL_JUDGE") || brief.contains("REPAIR_MERGE") && !repair {
                serde_json::json!({})
            } else {
                let tables = data["tables"].as_object().unwrap();
                serde_json::json!({"hypotheses":[{"hypothesisId":"H1","cause":"DNS failure","sources":tables.keys().map(|k|format!("{k}:one")).collect::<Vec<_>>(),"supporting":[],"contradicting":[],"priorSpread":["high"]},{"hypothesisId":"H2","cause":"Server unavailable","sources":tables.keys().map(|k|format!("{k}:two")).collect::<Vec<_>>(),"supporting":[],"contradicting":[],"priorSpread":["low"]}]})
            }
        } else if data.get("proposals").is_some() {
            let proposals: std::collections::BTreeMap<
                String,
                squad_protocol::debugging::DebuggingTestProposal,
            > = serde_json::from_value(data["proposals"].clone()).unwrap();
            let tests = squad_core::orchestrator::debugging::tests(&proposals);
            let (key, t) = tests.first_key_value().unwrap();
            let none = brief.contains("NO_SPLIT");
            serde_json::json!({"testRef":if none {None}else{Some(key)},"instruction":if none{""}else{&t.procedure},"outcomes":if none{vec![]}else{t.outcomes.iter().enumerate().map(|(i,o)|serde_json::json!({"label":format!("O{}",i+1),"description":o})).collect::<Vec<_>>()},"predictions":if none{vec![]}else{t.predictions.iter().map(|p|serde_json::json!({"hypothesisId":p.hypothesis_id,"outcome":if p.outcome.as_ref()==t.outcomes.first(){"O1"}else{"O2"}})).collect::<Vec<_>>()},"addedHypotheses":[],"notSelected":tests.keys().filter(|k|none || *k!=key).map(|k|serde_json::json!({"testRef":k,"why":"Similar test"})).collect::<Vec<_>>()})
        } else if data.get("patchAllowed").is_some() {
            serde_json::json!({"summary":"Investigated the failure","nextTest":"Check again","patch":if data["patchAllowed"]==true {Some("Correct the DNS configuration")}else{None},"patchRationale":if data["patchAllowed"]==true{"Addresses DNS"}else{"No patch: the evidence does not yet isolate a cause."},"risks":[]})
        } else if data.get("differential").is_some() {
            let ids = data["differential"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|h| h["status"] == "live")
                .map(|h| h["hypothesis"]["hypothesisId"].as_str().unwrap())
                .collect::<Vec<_>>();
            serde_json::json!({"tests":if brief.contains("NO_TESTS"){vec![]}else{vec![serde_json::json!({"localId":"test","test":"Check DNS","procedure":"Read the resolver response","effort":"minutes","safety":"read_only","outcomes":if brief.contains("THIRD_OUTCOME"){vec!["DNS fails","DNS works","Neither outcome"]}else{vec!["DNS fails","DNS works"]},"predictions":ids.iter().enumerate().map(|(i,h)|serde_json::json!({"hypothesisId":h,"outcome":if i==0 || brief.contains("NO_SPLIT"){"DNS fails"}else{"DNS works"},"cannotPredictReason":null})).collect::<Vec<_>>()})]},"newHypothesis":null})
        } else if brief.contains("REPAIR_MEMBER") && !repair || brief.contains("FAIL_MEMBERS") {
            serde_json::json!({"wrong":true})
        } else {
            serde_json::json!({"hypotheses":[{"localId":"one","cause":"DNS failure","supporting":[],"contradicting":[],"prior":"high"},{"localId":"two","cause":"Server unavailable","supporting":[],"contradicting":[],"prior":"low"}]})
        };
        streaming(&output.to_string(), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
