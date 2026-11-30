// Response contracts taken from squad-core/tests/m5_debate_audit.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

impl Respond for Answers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let messages = body["messages"].to_string();
        let model = body["model"].as_str().unwrap();
        if model == "fixture/judge"
            || messages.contains("Target-round material, supplied as evidence:")
            || messages.contains("Case record, supplied as evidence:")
        {
            let prompt = body["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap();
            let marker = if messages.contains("Score round ") {
                "Target-round material, supplied as evidence:"
            } else {
                "Case record, supplied as evidence:"
            };
            let data: Value =
                serde_json::from_str(prompt.split(marker).nth(1).unwrap().trim()).unwrap();
            let nicks = data["solutions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["nick"].as_str().unwrap())
                .collect::<Vec<_>>();
            if messages.contains("Score round ") {
                let scores = nicks
                    .iter()
                    .map(|nick| {
                        (
                            nick.to_string(),
                            json!({"score":7,"reason":"PRIVATE_SCORE_REASON"}),
                        )
                    })
                    .collect::<serde_json::Map<_, _>>();
                return structured_judge(json!({"scores":scores}));
            }
            let scores = nicks
                .iter()
                .map(|nick| {
                    json!({"nick":nick,"criteria":
                (["fit","feasibility","originality","survivedAttacks"].map(|c|
                    json!({"criterionId":c,"score":5,"reasoning":"supported"})))})
                })
                .collect::<Vec<_>>();
            return structured_judge(json!({"winner":nicks[0],"scores":scores,
                "reasoning":"Tie breaker","whatToStealFromLoser":[],"tallyOverrideReason":null}));
        }
        let turn = messages.contains("round metadata only");
        if turn {
            return streaming(&format!("CURRENT_TURN_{model}"), "stop")
                .set_delay(Duration::from_millis(100));
        }
        if messages.contains("EARLIER_ORDINARY") {
            return streaming("EARLIER_ANSWER", "stop").set_delay(Duration::from_secs(1));
        }
        if model == "perplexity/sonar-pro-search" {
            return raw_sse(format!(
                "{}{}",
                event(
                    json!({"citations":["https://example.com/fixture-source"],"search_results":[{"url":"https://example.com/fixture-source","title":"Offline source"}]})
                ),
                stream_body(&format!("SOURCE_{model}"), "stop")
            ));
        }
        streaming(&format!("SOURCE_{model}"), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
