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
        if model == "fixture/judge" {
            if messages.contains("Score round ") {
                return structured_judge(json!({"scores":{
                    "member0":{"score":7,"reason":"PRIVATE_SCORE_REASON"},
                    "member1":{"score":7,"reason":"PRIVATE_SCORE_REASON"}
                }}));
            }
            let scores = ["member0", "member1"].map(|nick| {
                json!({"nick":nick,"criteria":
                (["fit","feasibility","originality","survivedAttacks"].map(|c|
                    json!({"criterionId":c,"score":5,"reasoning":"supported"})))})
            });
            return structured_judge(json!({"winner":"member0","scores":scores,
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
        streaming(&format!("SOURCE_{model}"), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
