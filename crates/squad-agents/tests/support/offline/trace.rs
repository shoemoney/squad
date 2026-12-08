// Response contracts taken from squad-core/tests/trace_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn extract(text: &str) -> serde_json::Value {
    for (i, c) in text.char_indices() {
        if c == '{' {
            let mut stream =
                serde_json::Deserializer::from_str(&text[i..]).into_iter::<serde_json::Value>();
            if let Some(Ok(v)) = stream.next()
                && v.get("input").is_some()
            {
                return v["input"].clone();
            }
        }
    }
    panic!("missing frozen input")
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();

        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract(text);
        let q = data["question"].as_str().unwrap();
        let two_claims = q.contains("SLICE-B-TWO-CLAIMS");
        let claims = [
            "Records are retained for thirty days.",
            "Backups are retained for seven days.",
        ];
        let quote = data["sources"][0]["text"]
            .as_str()
            .unwrap_or("Records are retained for thirty days.");
        let output = if text.contains("Extract claims answering") {
            if q.contains("Quorum") && body["model"] != "fixture/member0"
                || q.contains("Skip") && body["model"] == "fixture/member5"
            {
                return ResponseTemplate::new(503);
            }
            if two_claims {
                serde_json::json!({"claims":claims.iter().enumerate().map(|(i, claim)| serde_json::json!({
                    "localId":format!("L{}", i+1),"claim":claim,
                    "quotes":[{"sourceId":"S1","quote":claim}],"counterQuotes":[],"scopeNote":"Retention only"
                })).collect::<Vec<_>>()})
            } else if q.contains("Repair") && !text.contains("failed validation") {
                serde_json::json!({"wrong":true})
            } else {
                serde_json::json!({"claims":[{"localId":"L1","claim":quote,"quotes":[{"sourceId":"S1","quote":if q.contains("Fabricated"){"Synthetic unsupported quote"}else{quote}}],"counterQuotes":[],"scopeNote":"Retention only"}]})
            }
        } else if text.contains("Merge duplicate extracted") {
            if two_claims {
                serde_json::json!({"claims":claims.iter().enumerate().map(|(i, claim)| serde_json::json!({
                    "claimId":format!("C{}", i+1),"text":claim,
                    "sources":[{"memberLabel":"Reader 1","localId":format!("L{}",i+1)},
                               {"memberLabel":"Reader 2","localId":format!("L{}",i+1)}],"sharedOrigin":[]
                })).collect::<Vec<_>>()})
            } else if q.contains("Judge") {
                serde_json::json!({"claims":[{"claimId":"C1","text":"Invented claim","sources":[],"sharedOrigin":[]}]})
            } else if q.contains("Empty") {
                serde_json::json!({"claims":[]})
            } else {
                serde_json::json!({"claims":[{"claimId":"C1","text":quote,"sources":[{"memberLabel":"Reader 1","localId":"L1"},{"memberLabel":"Reader 2","localId":"L1"}],"sharedOrigin":[]}]})
            }
        } else if text.contains("Review only your assigned") {
            serde_json::json!({"verdicts":data["claims"].as_array().unwrap().iter().map(|c|serde_json::json!({"claimId":c["claimId"],"entailment":"supported","scope":"ok","qualifierQuote":null,"note":"Exact scope retained"})).collect::<Vec<_>>()})
        } else {
            if q.contains("AssembleFail") {
                return streaming(&serde_json::json!({"sections":[{"heading":"Bad brief","paragraphs":[{"text":"Invented claim","claimIds":["C999"]}]}],"disputed":[],"gaps":[]}).to_string(),"stop");
            }
            let supported = data["ledger"]["claims"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["status"] == "supported");
            if two_claims {
                serde_json::json!({"sections":[{"heading":"Source findings","paragraphs":
                    data["ledger"]["claims"].as_array().unwrap().iter().map(|claim| serde_json::json!({
                        "text":claim["text"],"claimIds":[claim["claimId"]]
                    })).collect::<Vec<_>>()
                }],"disputed":[],"gaps":[]})
            } else {
                serde_json::json!({"sections":if supported{vec![serde_json::json!({"heading":"Source findings","paragraphs":[{"text":data["ledger"]["claims"][0]["text"],"claimIds":["C1"]}]})]}else{vec![]},"disputed":[],"gaps":[]})
            }
        };
        streaming(&output.to_string(), "stop")
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}
