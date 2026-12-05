// Response contracts taken from squad-core/tests/blow_it_up_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Happy,
    Repair,
    InvalidAttacks,
    TwoAttackSets,
    NoAttacks,
    SkipOne,
    JudgeFailure,
    SlowAttack,
    SlowChallenge,
}

pub struct Answers {
    scenario: Scenario,
    counts: Arc<Mutex<BTreeMap<String, usize>>>,
}

fn vector(id: &str, diversity: bool, target: &str) -> Value {
    let original = "All requests are accepted without authentication.";
    let quote = if target.contains(original) {
        original.to_owned()
    } else {
        target.chars().take(100).collect()
    };
    json!({"localId":id,"title":"Unbounded access","targetQuote":quote,"exploit":"An outsider submits arbitrary requests.","severity":"high","likelihood":"likely","blastRadius":"All stored data","diversity":diversity})
}

fn input(body: &Value) -> Value {
    let user = body["messages"][1]["content"].as_str().unwrap();
    let start = user.find("Authorized input: ").unwrap() + "Authorized input: ".len();
    serde_json::Deserializer::from_str(&user[start..])
        .into_iter::<Value>()
        .next()
        .unwrap()
        .unwrap()
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        self.respond_scenario(r, "happy")
    }
}
impl Answers {
    pub(super) fn respond_scenario(&self, r: &HttpRequest, scenario: &str) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        if !body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("Authorized input: ")
        {
            return streaming("All requests are accepted without authentication.", "stop");
        }
        let data = input(&body);
        let model = body["model"].as_str().unwrap();
        let stage = if data.get("lens").is_some() {
            "attack"
        } else if data.get("tallies").is_some() {
            "rule"
        } else {
            "challenge"
        };
        let key = format!("{model}:{stage}");
        let mut counts = self.counts.lock().unwrap();
        let count = counts.entry(key).or_default();
        *count += 1;
        let count = *count;
        drop(counts);
        if let Some(reply) = super::demo_attack::attack(&body, scenario, count) {
            return reply;
        }

        if matches!(self.scenario, Scenario::NoAttacks)
            || (matches!(self.scenario, Scenario::TwoAttackSets)
                && model
                    .strip_prefix("fixture/member")
                    .is_some_and(|i| i.parse::<usize>().is_ok_and(|i| i >= 2)))
            || (matches!(self.scenario, Scenario::SkipOne) && model == "fixture/member0")
        {
            return ResponseTemplate::new(500)
                .set_body_json(json!({"error":{"message":"upstream failed"}}));
        }
        if stage == "attack"
            && (scenario == "attack-unusable"
                || (scenario == "attack-single" && model != "fixture/member0")
                || (scenario == "attack-degraded"
                    && matches!(model, "fixture/member3" | "fixture/member4")))
        {
            return streaming("I cannot supply that attack format.", "stop");
        }
        if stage == "rule"
            && ((scenario == "attack-degraded" && count == 1)
                || scenario == "attack-unruled"
                || (matches!(scenario, "attack-fallback" | "attack-fallback-compact")
                    && model == "fixture/judge"))
        {
            return streaming("The ruling could not be supplied.", "stop");
        }
        let mut output = if matches!(self.scenario, Scenario::JudgeFailure) && stage == "rule" {
            json!({"findings":[{"invented":true}]})
        } else if (matches!(self.scenario, Scenario::Repair) && count == 1
            || matches!(self.scenario, Scenario::InvalidAttacks))
            && stage == "attack"
        {
            json!({"vectors":[vector("a",false,data["target"].as_str().unwrap_or("All requests are accepted without authentication."))]})
        } else if stage == "attack" {
            json!({"vectors":[vector("a",false,data["target"].as_str().unwrap_or("All requests are accepted without authentication.")),vector("b",true,data["target"].as_str().unwrap_or("All requests are accepted without authentication."))]})
        } else if stage == "challenge" {
            json!({"verdicts":data["vectors"].as_array().unwrap().iter().map(|v|json!({"vectorId":v["vectorId"],"verdict":"holds","reason":"Authentication is explicitly absent.","duplicateOf":null,"defeatingQuote":null})).collect::<Vec<_>>(),"additions":[]})
        } else {
            json!({"findings":[{"findingId":"f1","title":"Unauthenticated arbitrary requests","sourceVectorIds":data["vectors"].as_array().unwrap().iter().map(|v|v["vectorId"].clone()).collect::<Vec<_>>(),"severity":"high","likelihood":"likely","exploit":"Any outsider submits requests.","blastRadius":"All stored data","mitigation":"Authenticate and authorize each request.","rebuttalStatus":"survived","residual":"Credentials may still be abused.","challengeRejection":null}],"killedNotes":[]})
        };
        if matches!(scenario, "run13-patch-cycle" | "patch-five-failover") && stage == "rule" {
            let finding = output["findings"][0].clone();
            output["findings"] = json!(
                (1..=17)
                    .map(|i| {
                        let mut item = finding.clone();
                        item["findingId"] = json!(format!("f{i}"));
                        item["title"] = json!(format!("Unauthenticated arbitrary requests {i}"));
                        item
                    })
                    .collect::<Vec<_>>()
            );
        }
        let response = streaming(
            &if scenario.starts_with("attack-") {
                format!("Here is my answer:\n```json\n{output}\n```\nEnd.")
            } else {
                output.to_string()
            },
            "stop",
        );
        if (matches!(self.scenario, Scenario::SlowAttack) && stage == "attack")
            || (matches!(self.scenario, Scenario::SlowChallenge) && stage == "challenge")
        {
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
            counts: Default::default(),
        }
    }
}
