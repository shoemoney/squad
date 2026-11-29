// Response contracts taken from squad-core/tests/forge_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Happy,
    NoFusions,
    DraftQuorum,
    BallotQuorum,
    JudgeFail,
    RepairFusion,
    OneFusion,
    Original,
    InterruptedDraft,
    InterruptedJudge,
    SlowDraft,
    SlowRank,
    SlowFuse,
    SlowJudge,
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

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        let d = authorized(user);
        let stage = if d.get("candidates").is_some() {
            "judge"
        } else if d.get("maxWords").is_some() {
            "fuse"
        } else if d.get("drafts").is_some() {
            "rank"
        } else {
            "draft"
        };
        if matches!(self.scenario, Scenario::InterruptedJudge) && stage == "judge" {
            return ResponseTemplate::new(500);
        }
        if (matches!(self.scenario, Scenario::InterruptedDraft) && stage == "draft")
            || (matches!(self.scenario, Scenario::NoFusions) && stage == "fuse")
            || (matches!(self.scenario, Scenario::DraftQuorum)
                && stage == "draft"
                && !body["model"].as_str().unwrap().ends_with(['0', '1']))
            || (matches!(self.scenario, Scenario::BallotQuorum)
                && stage == "rank"
                && !body["model"].as_str().unwrap().ends_with('0'))
            || (matches!(self.scenario, Scenario::JudgeFail) && stage == "judge")
        {
            return streaming("{}", "stop");
        }
        let value = match stage {
            "draft" => {
                serde_json::json!({"body":format!("Deliverable {} with a careful useful sentence and a final recommendation.",body["model"].as_str().unwrap().chars().last().unwrap())})
            }
            "rank" => {
                let labels = d["labels"].as_array().unwrap();
                serde_json::json!({"ranking":labels,"notes":labels.iter().map(|l|serde_json::json!({"label":l,"steal":"Clear opening","fatalFlaw":null})).collect::<Vec<_>>()})
            }
            "fuse" => {
                let count = self
                    .report_calls
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let over = (matches!(self.scenario, Scenario::RepairFusion) && count == 0)
                    || (matches!(self.scenario, Scenario::OneFusion) && count.is_multiple_of(2));
                serde_json::json!({"body":if over{"too long ".repeat(100)}else{"Fused deliverable with the best opening.".into()},"provenance":[{"element":"Opening","sourceLabels":[d["labels"][0]]}],"handledFlaws":[]})
            }
            "judge" => {
                let mut labels = d["labels"].as_array().unwrap().clone();
                if matches!(self.scenario, Scenario::Original) {
                    let original = d["candidates"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .find(|(_, b)| b.as_str().unwrap().starts_with("Deliverable"))
                        .unwrap()
                        .0;
                    labels.sort_by_key(|l| l.as_str() != Some(original));
                } else {
                    let fusion = d["candidates"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .find(|(_, b)| b.as_str().unwrap().starts_with("Fused"))
                        .unwrap()
                        .0;
                    labels.sort_by_key(|l| l.as_str() != Some(fusion));
                }
                serde_json::json!({"ranking":labels,"reasons":labels.iter().map(|l|serde_json::json!({"label":l,"reason":"Coherent and direct"})).collect::<Vec<_>>(),"seamIssues":[]})
            }
            _ => unreachable!(),
        };
        let result = streaming(&value.to_string(), "stop");
        if matches!(
            (self.scenario, stage),
            (Scenario::SlowDraft, "draft")
                | (Scenario::SlowRank, "rank")
                | (Scenario::SlowFuse, "fuse")
                | (Scenario::SlowJudge, "judge")
        ) {
            result.set_delay(Duration::from_millis(600))
        } else {
            result
        }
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
