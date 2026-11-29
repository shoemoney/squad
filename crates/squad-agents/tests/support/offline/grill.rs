// Response contracts taken from squad-core/tests/grill_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    SlowAnswer,
    Happy,
    Pass,
    InvalidQuestion,
    LeaderFailure,
    SlowQuestion,
}

pub struct Answers {
    scenario: Scenario,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        if user.contains("questioning leader") {
            let count = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return match self.scenario {
                Scenario::Pass => streaming("PASS", "stop"),
                Scenario::InvalidQuestion => streaming(" PASS ", "stop"),
                Scenario::SlowQuestion => {
                    streaming("PASS", "stop").set_delay(Duration::from_secs(2))
                }
                _ => streaming(
                    &serde_json::json!({"questions":[format!("How does mechanism {count} work?")]})
                        .to_string(),
                    "stop",
                ),
            };
        }
        if user.contains("Answer every question") {
            let answer = if matches!(self.scenario, Scenario::LeaderFailure) {
                streaming("{}", "stop")
            } else {
                streaming(
                    r#"{"answers":[{"questionIndex":0,"answer":"Use a bounded queue.","planChanges":"Add backpressure."}]}"#,
                    "stop",
                )
            };
            return if matches!(self.scenario, Scenario::SlowAnswer) {
                answer.set_delay(Duration::from_secs(1))
            } else {
                answer
            };
        }
        if user.contains("Return only the complete revised plan") {
            return streaming(
                "A complete revised plan with bounded queues and backpressure.",
                "stop",
            );
        }
        streaming("Initial plan with one writer and a bounded queue.", "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self {
            scenario: Scenario::Happy,
            calls: Default::default(),
        }
    }
}
