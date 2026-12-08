// Response contracts taken from squad-core/tests/probe_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Happy,
    Distinct,
    SlowReport,
    SlowOneProposal,
    SkippedSlowReport,
    MemberFailure,
    AllFail,
    ReportRepair,
    ReportExhaustion,
    SlowPropose,
    SlowPrediction,
}

pub struct Answers {
    scenario: Scenario,
    report_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

// Picker journeys use real catalog slugs as well as numbered fixture members.
// Preserve the numbered answers and give every other slug a stable valid one.
fn model_index(model: &str) -> usize {
    model
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .map(|index| index as usize % 6)
        .unwrap_or_else(|| {
            model
                .bytes()
                .fold(0, |index, byte| (index * 31 + usize::from(byte)) % 6)
        })
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        let input = user
            .char_indices()
            .filter(|(_, c)| *c == '{')
            .find_map(|(i, _)| {
                serde_json::Deserializer::from_str(&user[i..])
                    .into_iter::<serde_json::Value>()
                    .next()
                    .and_then(Result::ok)
                    .filter(|v| v.get("stage").is_some())
            });
        let Some(input) = input else {
            return streaming("ordinary answer", "stop");
        };
        let stage = input["stage"].as_str().unwrap();
        if matches!(self.scenario, Scenario::AllFail)
            || (matches!(
                self.scenario,
                Scenario::MemberFailure | Scenario::SkippedSlowReport
            ) && body["model"] == "fixture/member0")
        {
            return ResponseTemplate::new(500)
                .set_body_json(serde_json::json!({"error":{"message":"upstream exploded"}}));
        }
        if stage == "report" {
            let count = self
                .report_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if matches!(self.scenario, Scenario::ReportExhaustion)
                || (matches!(self.scenario, Scenario::ReportRepair) && count == 0)
            {
                return streaming("{\"winner\":\"invented\"}", "stop");
            }
        }
        let value = match stage {
            "propose" if user.contains("propose one explanation") => {
                serde_json::json!({"explanation":(["Loose connector","Dry bearing","Resonant cover","A vibrating cable","A noisy regulator","An unstable sensor"][model_index(body["model"].as_str().unwrap())]),"keyAssumption":"The component can move","limitations":["Unverified"]})
            }
            "propose" => {
                serde_json::json!({"check":"Read the light","procedure":"Observe without touching","measurement":"Light color","outcomes":[{"id":"red","description":"Red light"},{"id":"green","description":"Green light"}],"effort":"One minute","safetyNotes":["Do not open the case"]})
            }
            "predict" if matches!(self.scenario, Scenario::Distinct) => {
                let index = model_index(body["model"].as_str().unwrap());
                serde_json::json!({"predictions":input["checks"].as_array().unwrap().iter().map(|c|{let ids=c["data"]["outcomes"].as_array().unwrap().iter().enumerate().filter(|(i,_)|match index/2 {0=>*i==0,1=>*i==1,_=>true}).map(|(_,v)|v["id"].clone()).collect::<Vec<_>>();serde_json::json!({"checkId":c["id"],"predictable":true,"expectedOutcomeIds":ids,"expectedObservation":"Record indicator color","reason":"Hypothesis predicts these outcomes"})}).collect::<Vec<_>>()})
            }
            "predict" => {
                serde_json::json!({"predictions":input["checks"].as_array().unwrap().iter().map(|c|serde_json::json!({"checkId":c["id"],"predictable":false,"expectedOutcomeIds":[],"expectedObservation":null,"reason":"The light cannot diagnose the connector"})).collect::<Vec<_>>()})
            }
            "report" if matches!(self.scenario, Scenario::Distinct) => {
                distinguishing_report(&input["material"])
            }
            "report" => {
                let m = &input["material"];
                let remaining = m["explanations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v["id"].clone())
                    .collect::<Vec<_>>();
                let groups = if remaining.len() > 1 {
                    vec![
                        serde_json::json!({"explanations":remaining,"reason":"Available checks cannot separate unknown predictions"}),
                    ]
                } else {
                    vec![]
                };
                serde_json::json!({"decisionTree":{"root":"root","nodes":{"root":{"kind":"leaf","remaining":remaining,"nextAction":"Reopen diagnostic brief; predictions cannot distinguish explanations","reassess":true}}},"predictionMatrix":m["predictionMatrix"],"discardedChecks":m["checks"].as_array().unwrap().iter().map(|c|serde_json::json!({"checkId":c["id"],"reason":"No distinguishing predictions"})).collect::<Vec<_>>(),"inseparableGroups":groups,"limitations":["No checks performed"]})
            }
            _ => panic!("unknown probe input"),
        };
        let response = streaming(&value.to_string(), "stop");
        if (matches!(self.scenario, Scenario::SlowPropose) && stage == "propose")
            || (matches!(self.scenario, Scenario::SlowPrediction) && stage == "predict")
            || (matches!(
                self.scenario,
                Scenario::SlowReport | Scenario::SkippedSlowReport
            ) && stage == "report")
            || (matches!(self.scenario, Scenario::SlowOneProposal)
                && stage == "propose"
                && body["model"] == "fixture/member0")
        {
            response.set_delay(Duration::from_secs(2))
        } else {
            response
        }
    }
}

fn distinguishing_report(m: &serde_json::Value) -> serde_json::Value {
    let all = m["explanations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].clone())
        .collect::<Vec<_>>();
    let checks = m["checks"].as_array().unwrap();
    let check = &checks[0];
    let rows = m["predictionMatrix"].as_object().unwrap();
    let ids = all
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect::<Vec<_>>();
    let mut groups = vec![];
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            if rows[*a] == rows[*b] {
                groups.push(serde_json::json!({"explanations":[a,b],"reason":"Identical locked predictions"}));
            }
        }
    }
    let compatible = |outcome: &serde_json::Value| {
        all.iter()
            .filter(|id| {
                rows[id.as_str().unwrap()]["predictions"][0]["expectedOutcomeIds"]
                    .as_array()
                    .unwrap()
                    .contains(outcome)
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let a = &check["data"]["outcomes"][0]["id"];
    let b = &check["data"]["outcomes"][1]["id"];
    serde_json::json!({"decisionTree":{"root":"root","nodes":{"root":{"kind":"check","checkId":check["id"],"measurement":check["data"]["measurement"],"branches":{a.as_str().unwrap():"a",b.as_str().unwrap():"b"},"unexpected":"unexpected"},"a":{"kind":"leaf","remaining":compatible(a),"nextAction":"Review remaining possibilities","reassess":false},"b":{"kind":"leaf","remaining":compatible(b),"nextAction":"Review remaining possibilities","reassess":false},"unexpected":{"kind":"leaf","remaining":all,"nextAction":"Reopen diagnostic brief","reassess":true}}},"predictionMatrix":m["predictionMatrix"],"discardedChecks":checks[1..].iter().map(|c|serde_json::json!({"checkId":c["id"],"reason":"Redundant with first check"})).collect::<Vec<_>>(),"inseparableGroups":groups,"limitations":["Human must perform checks"]})
}

impl Default for Answers {
    fn default() -> Self {
        Self {
            scenario: Scenario::Happy,
            report_calls: Default::default(),
        }
    }
}
