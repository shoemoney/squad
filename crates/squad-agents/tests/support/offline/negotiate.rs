// Response contracts taken from squad-core/tests/negotiate_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Happy,
    Deal,
    MoveAbandon,
    TransportRetry,
    PartialMaps,
    BriefRepair,
    WalkAway,
    Abandon,
    MapQuorum,
    BriefFail,
    PlaybookFail,
    Repair,
    NoPackages,
    InterruptedMap,
    InterruptedJudge,
}

pub struct Answers {
    scenario: Scenario,
    report_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

fn authorized(user: &str) -> serde_json::Value {
    let start = user.find("Authorized input: ").unwrap() + "Authorized input: ".len();
    serde_json::Deserializer::from_str(&user[start..])
        .into_iter::<serde_json::Value>()
        .next()
        .unwrap()
        .unwrap()
}

fn map() -> serde_json::Value {
    serde_json::json!({"ourInterests":["Reliable delivery"],"ourBatna":"PRIVATE_BATNA_42","counterpartInterests":[{"text":"Steady cash","basis":"inferred"}],"counterpartBatna":"Other buyers","zopa":[{"issue":"price","ourLimit":"PRIVATE_LIMIT_17","theirLikelyLimit":"unknown"}],"tactics":["Ask first"]})
}

fn brief(n: usize) -> serde_json::Value {
    serde_json::json!({"strategySheet":"STRATEGY_ONLY protect fallback","publicScenario":"Public supplier delivery negotiation","counterpartBriefs":(0..n).map(|i|serde_json::json!({"persona":format!("SECRET_BRIEF_{i}"),"priorities":["Cash"],"reservations":[{"issue":"price","limit":"100"}],"hiddenConstraint":format!("HIDDEN_CONSTRAINT_{i}"),"walkAwayRule":"Below 100"})).collect::<Vec<_>>(),"assumptionsToConfirm":["Cash pressure is inferred"]})
}

fn playbook(n: usize) -> serde_json::Value {
    serde_json::json!({"opening":"Ask about priorities","anchors":["Predictable delivery"],"concessionLadder":[{"give":"Earlier payment","onlyFor":"Delivery guarantee"}],"objections":[{"objection":"Too low","response":"Trade timing"}],"walkAwayLine":"Prefer fallback","zopaMap":[{"issue":"price","ourLimit":"PRIVATE_LIMIT_17","theirModelledLimit":"100","overlap":"unknown"}],"questionsToAsk":["What timing helps?"],"tableNotes":(1..=n).map(|i|serde_json::json!({"table":i,"leftOnTable":"Timing","unrealisticConcessions":[]})).collect::<Vec<_>>(),"dependsOnAssumptions":["Cash pressure is inferred"]})
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        let d = authorized(user);
        let stage = if d.get("tables").is_some() {
            "playbook"
        } else if d.get("maps").is_some() {
            "brief"
        } else if d.get("hiddenBrief").is_some() {
            "counter"
        } else if d.get("table").is_some() {
            "move"
        } else if d.get("strategySheet").is_some() {
            "package"
        } else {
            "map"
        };
        if matches!(self.scenario, Scenario::TransportRetry)
            && stage == "counter"
            && self
                .report_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                == 0
        {
            return ResponseTemplate::new(503);
        }
        if matches!(self.scenario, Scenario::BriefRepair)
            && stage == "brief"
            && self
                .report_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                == 0
        {
            return streaming("{}", "stop");
        }
        if (matches!(self.scenario, Scenario::MoveAbandon) && stage == "move")
            || (matches!(self.scenario, Scenario::PartialMaps)
                && stage == "map"
                && !body["model"].as_str().unwrap().ends_with(['0', '1']))
        {
            return streaming("{}", "stop");
        }
        if (matches!(self.scenario, Scenario::MapQuorum)
            && stage == "map"
            && !body["model"].as_str().unwrap().ends_with('0'))
            || (matches!(self.scenario, Scenario::Abandon) && stage == "counter")
            || (matches!(self.scenario, Scenario::BriefFail) && stage == "brief")
            || (matches!(
                self.scenario,
                Scenario::PlaybookFail | Scenario::InterruptedJudge
            ) && stage == "playbook")
            || (matches!(self.scenario, Scenario::NoPackages) && stage == "package")
            || (matches!(self.scenario, Scenario::InterruptedMap) && stage == "map")
        {
            return streaming("{}", "stop");
        }
        if matches!(self.scenario, Scenario::Repair)
            && stage == "move"
            && self
                .report_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                == 0
        {
            return streaming("{}", "stop");
        }
        let value = match stage {
            "map" => map(),
            "brief" => brief(d["tableCount"].as_u64().unwrap() as usize),
            "package" => {
                serde_json::json!({"opener":"Ask for schedule","gives":["Payment timing"],"gets":["Delivery reliability"],"walkAway":"Prefer fallback"})
            }
            "move" => {
                serde_json::json!({"message":format!("TABLE_{}_ONLY round {}",d["table"],d["round"]),"offer":"100 on delivery"})
            }
            "counter" => {
                serde_json::json!({"message":"Discuss delivery","response":if matches!(self.scenario,Scenario::WalkAway){"walk_away"}else if matches!(self.scenario,Scenario::Deal){"accept"}else{"counter"},"counterOffer":"110 on delivery","violatedInterest":null})
            }
            "playbook" => playbook(d["tableCount"].as_u64().unwrap() as usize),
            _ => unreachable!(),
        };
        streaming(&value.to_string(), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self {
            scenario: Scenario::Happy,
            report_calls: Default::default(),
        }
    }
}
