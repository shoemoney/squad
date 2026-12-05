// Response contracts taken from squad-core/tests/bass_ackwards_prd_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
#[path = "prd_document.rs"]
mod fixtures;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn extract_data(text: &str) -> Value {
    let (_, tail) = text.split_once("Authorized input: ").expect("input");
    let mut stream = serde_json::Deserializer::from_str(tail).into_iter::<Value>();
    stream.next().unwrap().unwrap()
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        let d = extract_data(text);
        let inline_schema = text
            .split_once("Schema: ")
            .and_then(|(_, tail)| {
                serde_json::Deserializer::from_str(tail)
                    .into_iter::<Value>()
                    .next()?
                    .ok()
            })
            .unwrap_or(Value::Null);
        let schema = body["response_format"]["json_schema"]
            .get("schema")
            .unwrap_or(&inline_schema);
        let schema = &schema["properties"];
        let mut output = if schema.get("items").is_some() {
            json!({"items":[{"localId":"a","test":"Public page is reachable","verifiedBy":"HTTP request"},{"localId":"b","test":"Outage alerts reach operators","verifiedBy":"Simulated outage"},{"localId":"c","test":"History persists after restart","verifiedBy":"Restart test"}]})
        } else if schema.get("groups").is_some() {
            let mut groups = vec![];
            for local in ["a", "b", "c"] {
                let items = d["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|i| i["ref"].as_str().unwrap().ends_with(&format!(":{local}")))
                    .collect::<Vec<_>>();
                groups.push(json!({"text":items[0]["test"],"sourceRefs":items.iter().map(|i|i["ref"].clone()).collect::<Vec<_>>()}));
            }
            if scenario_no_consensus(&d) {
                groups = d["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| json!({"text":item["test"],"sourceRefs":[item["ref"]]}))
                    .collect();
            }
            json!({"groups":groups})
        } else if schema.get("nodes").is_some() {
            fixtures::tree()
        } else if schema.get("milestones").is_some() {
            fixtures::document()
        } else if schema.get("comments").is_some() {
            json!({"build":if d["lens"]=="READBACK"{json!("Build the status page and alerts.")}else{Value::Null},"comments":[{"localId":"c","quote":"Deploy the public status page","comment":"Clarify verification","proposed":null},{"localId":"bad","quote":"This quote does not exist anywhere","comment":"Dropped","proposed":null}]})
        } else if schema.get("additions").is_some() {
            json!({"additions":[{"localId":"a","text":"Add operations guide","under":d["keys"]["milestones"][0]["key"],"dependsOn":[],"serves":["D1"],"ownerRole":"Operator","risk":"Missing documentation","why":"Make operations repeatable"}]})
        } else if schema.get("applied").is_some() {
            json!({"applied":d["notes"].as_array().unwrap().iter().map(|n|json!({"note":n["ref"],"appliedTo":[],"conflict":"This fixture records a conflict"})).collect::<Vec<_>>(),"edits":[]})
        } else {
            json!({"decisions":d["sourceIds"].as_array().unwrap().iter().map(|id|json!({"ref":id,"verdict":"reject","reason":"Already covered","appliedTo":[],"removes":[]})).collect::<Vec<_>>(),"edits":[]})
        };
        let scenario = d["endResult"].as_str().unwrap_or("");
        if scenario.contains("PRD_CONTROL_FIXTURE") && schema.get("milestones").is_some() {
            output["overview"] = json!(
                "A hosted public page with alerts. Saved\x1b]52;c;fixture\x07\x1b[31m red\x1b done."
            );
        }
        if scenario.contains("ACCEPT_PATCH") && schema.get("decisions").is_some() {
            let refs = d["sourceIds"].as_array().unwrap();
            if d.get("comments").is_some() {
                let key = &d["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"];
                output["decisions"][0] = json!({"ref":refs[0],"verdict":"accept","reason":"Clarify verification","appliedTo":[key],"removes":[]});
                output["edits"] = json!([{"op":"setText","key":key,"field":"risk","value":"Tested sparse revision"}]);
            } else {
                let mut line = d["document"]["milestones"][0]["phases"][0]["lineItems"][0].clone();
                line["key"] = Value::Null;
                line["localId"] = json!("operations-guide");
                line["text"] = json!("Publish operations guide");
                line["sources"] = json!([refs[0]]);
                output["decisions"][0] = json!({"ref":refs[0],"verdict":"accept","reason":"Document operations","appliedTo":["operations-guide"],"removes":[]});
                output["edits"] = json!([{"op":"addLine","phaseKey":d["document"]["milestones"][0]["phases"][0]["key"],"line":line}]);
            }
        }
        if scenario.contains("BROKEN_DONE") && schema.get("items").is_some() {
            output = json!({"items":[]});
        }
        if (scenario.contains("BROKEN_REVISE") || scenario.contains("TRUNCATED_REVISE"))
            && schema.get("decisions").is_some()
            && d.get("comments").is_some()
        {
            output["edits"] = json!([{"op":"setText","key":d["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"],"field":"text","value":"Unauthorized edit"}]);
        }
        if scenario.contains("EMPTY_ROUNDS") {
            if schema.get("comments").is_some() {
                output["comments"] = json!([]);
            }
            if schema.get("additions").is_some() {
                output["additions"] = json!([]);
            }
        }
        let truncated = scenario.contains("TRUNCATED_REVISE")
            && schema.get("decisions").is_some()
            && d.get("comments").is_some();
        let mut content = output.to_string();
        if scenario_no_consensus(&d)
            && body["model"] == "fixture/judge"
            && d.get("additions").is_some()
            && schema.get("decisions").is_some()
        {
            content = "Not a usable finalization".into();
        }
        if truncated {
            // Complete edits followed by a missing closing array/object: apply none.
            content.truncate(content.len() - 2);
        }
        // Streaming framing is covered by the transport suite; one chunk keeps
        // this suite focused on durable workflow transitions.
        raw_sse(format!(
            "{}{}data: [DONE]\r\n\r\n",
            event(
                json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":content},"finish_reason":if truncated {"length"} else {"stop"}}]})
            ),
            event(json!({"choices":[],"usage":usage()}))
        ))
    }
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}

fn scenario_no_consensus(d: &Value) -> bool {
    d["endResult"]
        .as_str()
        .unwrap_or("")
        .contains("NO_CONSENSUS")
}
