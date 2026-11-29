// Response contracts taken from squad-core/tests/forecast_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if body["response_format"]["json_schema"]["name"] != "forecast_response" {
            return streaming("ordinary response", "stop");
        }
        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract_data(text);
        let model = body["model"].as_str().unwrap();
        if (text.contains("MISS_REVISION")
            && text.contains("Revise your own")
            && model.ends_with('0'))
            || (text.contains("NO_QUORUM")
                && text.contains("Independently forecast")
                && !model.ends_with('0')
                && !model.ends_with('1'))
        {
            return ResponseTemplate::new(500);
        }
        if text.contains("INVALID_FIRST")
            && text.contains("Independently forecast")
            && model.ends_with('0')
            && !text.contains("Your previous output for")
        {
            return streaming(&serde_json::json!({"probabilityPct":0,"baseRate":{"referenceClass":"Comparable launches","ratePct":null},"factors":[{"direction":"up","text":"a"},{"direction":"down","text":"b"},{"direction":"up","text":"c"}],"rationale":"invalid endpoint"}).to_string(),"stop");
        }
        if text.contains("NO_CRUX") && text.contains("Explain disagreement") {
            return streaming("{\"probabilityPct\":50}", "stop");
        }

        let output = if text.contains("Freeze a forecast") {
            serde_json::json!({"question":data["question"],"resolutionCriteria":"Public production release","resolutionDate":"2027-12-31","resolutionSource":"Official release notes","voidRule":"Void if project ceases","forecastable":!text.contains("NOT_FORECASTABLE"),"reason":"Dated observable event"})
        } else if text.contains("Independently forecast") {
            let model = body["model"].as_str().unwrap();
            let i = model.chars().last().unwrap().to_digit(10).unwrap();
            serde_json::json!({"probabilityPct":20+i*10,"baseRate":{"referenceClass":"Comparable launches: 25 percent, 0.25, 1 in 4, 1 to 3, 1:3; member0 wrote this","ratePct":25},"factors":[{"direction":"up","text":"Team staffed"},{"direction":"down","text":"No external validation"},{"direction":"up","text":"Working prototype"}],"rationale":"Evidence is mixed"})
        } else if text.contains("Revise your own") {
            serde_json::json!({"probabilityPct":55,"changeReason":"Peer reasons persuaded me","citedLabels":data["labels"].as_array().unwrap().iter().take(1).cloned().collect::<Vec<_>>()})
        } else {
            serde_json::json!({"cruxes":[{"text":"Readiness","higherLabels":[data["labels"][0].clone()],"lowerLabels":[data["labels"][1].clone()]}],"signposts":[{"observable":"Public beta","direction":"up","byWhen":"2027-06-30"}],"sharedAssumptions":["The project continues"],"weakEvidence":["No verified reference class"]})
        };
        let response = streaming(&output.to_string(), "stop");
        if (text.contains("SLOW_FRAME") && text.contains("Freeze a forecast"))
            || (text.contains("SLOW_REVISION") && text.contains("Revise your own"))
        {
            response.set_delay(Duration::from_millis(800))
        } else {
            response
        }
    }
}

fn extract_data(text: &str) -> serde_json::Value {
    let data = text.split("Authorized input: ").nth(1).unwrap();
    let mut stream = serde_json::Deserializer::from_str(data).into_iter::<serde_json::Value>();
    stream.next().unwrap().unwrap()
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
