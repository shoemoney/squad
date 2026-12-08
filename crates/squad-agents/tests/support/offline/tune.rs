// Response contracts taken from squad-core/tests/tune_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Happy,
    Perfect,
    NoImprovement,
    HoldoutReject,
    LeakRepair,
    BadMember,
    Insufficient,
    FreezeFail,
    ScoreFail,
    ExecuteFail,
    HoldoutMissing,
    OneHoldoutMissing,
    OneBaselineMissing,
    Incomplete,
    EmptyGeneration,
    Slow,
    Pause(&'static str),
}

pub struct Answers {
    scenario: Scenario,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    executions: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    prompts: Mutex<std::collections::BTreeSet<String>>,
}

fn input_from(body: &serde_json::Value) -> Option<serde_json::Value> {
    let user = body["messages"].as_array()?.last()?["content"].as_str()?;
    user.char_indices()
        .filter(|(_, c)| *c == '{')
        .find_map(|(i, _)| {
            serde_json::Deserializer::from_str(&user[i..])
                .into_iter::<serde_json::Value>()
                .next()
                .and_then(Result::ok)
                .filter(|v| v.get("step").is_some())
        })
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        use serde_json::json;
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let Some(input) = input_from(&body) else {
            if body["messages"].as_array().unwrap().len() == 2 && self.is_execution(&body) {
                let execution = self
                    .executions
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mutation = body["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("improved");
                if self.scenario == Scenario::ExecuteFail
                    || (self.scenario == Scenario::HoldoutMissing && execution >= 12)
                    || (self.scenario == Scenario::OneHoldoutMissing
                        && (12..14).contains(&execution))
                    || (self.scenario == Scenario::OneBaselineMissing && execution < 2)
                    || (self.scenario == Scenario::Incomplete && mutation)
                {
                    return ResponseTemplate::new(500);
                }
                let improved = body["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("improved");
                let response = tune_streaming(if improved {
                    "IMPROVED output"
                } else {
                    "BASELINE output"
                });
                return if matches!(self.scenario, Scenario::Pause("execute"))
                    || (self.scenario == Scenario::Pause("holdout_execute") && execution >= 12)
                {
                    response.set_delay(Duration::from_millis(300))
                } else {
                    response
                };
            }
            let response = tune_streaming("startup answer");
            return if self.scenario == Scenario::Pause("reply") {
                response.set_delay(Duration::from_secs(2))
            } else {
                response
            };
        };
        if let Some(prompt) = input["prompt"].as_str() {
            self.prompts.lock().unwrap().insert(prompt.to_owned());
        }
        let stage = input["step"].as_str().unwrap();
        let answer = match stage {
            "cases" => {
                if self.scenario == Scenario::Insufficient
                    || (self.scenario == Scenario::BadMember && body["model"] == "fixture/member0")
                {
                    return tune_streaming("{}");
                }
                json!({"cases":[{"localId":"a","kind":"typical","input":"SECRET_CASE one two three four five six seven","expect":["SECRET_EXPECT useful answer"],"mustNot":["SECRET_FORBIDDEN fabrication"]},{"localId":"b","kind":"edge","input":"SECRET_EDGE input","expect":["SECRET_EXPECT concise"],"mustNot":[]}],"criteria":[{"localId":"r","name":"Correctness","description":"SECRET_RUBRIC correct response to every requirement"},{"localId":"s","name":"Conciseness","description":"SECRET_RUBRIC avoid padding"}]})
            }
            "freeze" => {
                if self.scenario == Scenario::FreezeFail {
                    return tune_streaming("{}");
                }
                let proposals = input["proposals"].as_array().unwrap();
                let selected: Vec<_> = proposals
                    .iter()
                    .take(3)
                    .flat_map(|p| {
                        [
                            format!("{}:a", p["label"].as_str().unwrap()),
                            format!("{}:b", p["label"].as_str().unwrap()),
                        ]
                    })
                    .collect();
                let dropped:Vec<_>=proposals.iter().skip(3).flat_map(|p|[json!({"caseRef":format!("{}:a",p["label"].as_str().unwrap()),"why":"duplicate"}),json!({"caseRef":format!("{}:b",p["label"].as_str().unwrap()),"why":"duplicate"})]).collect();
                json!({"cases":selected,"dropped":dropped,"rubric":[{"name":"Correctness","description":"SECRET_RUBRIC correct response to every requirement","sourceRefs":["P1:r"]},{"name":"Conciseness","description":"SECRET_RUBRIC avoid padding","sourceRefs":["P1:s"]}]})
            }
            "mutate" => {
                if self.scenario == Scenario::EmptyGeneration {
                    return tune_streaming("{}");
                }
                json!({"prompt":"PROMPT improved and concise; handle uncertainty.","changes":[{"what":"Add precision","why":"Avoid incomplete answers","targets":[input["digest"]["cases"][0]["caseLabel"].clone()]}]})
            }
            "score" => {
                if self.scenario == Scenario::ScoreFail {
                    return tune_streaming("{}");
                }
                let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let rows:Vec<_>=input["cases"].as_array().unwrap().iter().map(|c|{
                    let outputs:Vec<_>=c["outputs"].as_array().unwrap().iter().map(|o|{
                        let improved=o["output"].as_str().unwrap().contains("IMPROVED");let holdout=c["caseLabel"].as_str().unwrap().starts_with('H');
                        let score=if self.scenario==Scenario::Perfect || (improved&&self.scenario!=Scenario::NoImprovement&&!(holdout&&self.scenario==Scenario::HoldoutReject)){4}else{2};
                        json!({"label":o["label"],"scores":[{"criterion":"Correctness","score":score},{"criterion":"Conciseness","score":score}],"note":if self.scenario==Scenario::LeakRepair&&n==0{"SECRET_RUBRIC correct response to every requirement"}else{"Partially addresses requested behavior"}})
                    }).collect();json!({"caseLabel":c["caseLabel"],"outputs":outputs})
                }).collect();
                json!({"cases":rows})
            }
            _ => panic!("unknown stage {stage}"),
        };
        let response = tune_streaming(&answer.to_string());
        if matches!(self.scenario,Scenario::Pause(p) if p==stage)
            || (self.scenario == Scenario::Pause("holdout_score")
                && stage == "score"
                && input["cases"][0]["caseLabel"]
                    .as_str()
                    .unwrap()
                    .starts_with('H'))
        {
            response.set_delay(Duration::from_millis(300))
        } else if self.scenario == Scenario::Slow && stage == "cases" {
            response.set_delay(Duration::from_secs(2))
        } else {
            response
        }
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self {
            scenario: Scenario::Happy,
            calls: Default::default(),
            executions: Default::default(),
            prompts: Default::default(),
        }
    }
}

impl Answers {
    pub fn is_execution(&self, body: &Value) -> bool {
        let prompt = body["messages"][0]["content"].as_str().unwrap_or("");
        prompt.starts_with("PROMPT") || self.prompts.lock().unwrap().contains(prompt)
    }
}
