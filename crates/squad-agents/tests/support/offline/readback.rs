// Response contracts taken from squad-core/tests/readback_workflows.rs.
#![allow(dead_code, unused_imports)]
use super::*;
use squad_protocol::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
pub struct Answers;

fn ledger(spec: &str) -> serde_json::Value {
    serde_json::json!({"entries":if spec.contains("CONVERGE") || spec.contains("for thirty days"){vec![]}else{vec![serde_json::json!({"entryId":"retention","passage":"The service retains records.","question":"For how long?","readings":[{"readingId":"a","text":"Retain for thirty days","sourceLabels":["Reader 1"]},{"readingId":"b","text":"Retain forever","sourceLabels":["Reader 2"]}],"behaviourChange":"Records expire or persist"}),serde_json::json!({"entryId":"backups","passage":"The operator deletes backups.","question":"When?","readings":[{"readingId":"a","text":"Delete daily","sourceLabels":["Reader 1"]},{"readingId":"b","text":"Delete on request","sourceLabels":["Reader 2"]}],"behaviourChange":"Backup lifetime differs"}),serde_json::json!({"entryId":"retries","passage":"The client retries requests.","question":"Who initiates retries?","readings":[{"readingId":"a","text":"Retry automatically","sourceLabels":["Reader 1"]},{"readingId":"b","text":"Retry only on request","sourceLabels":["Reader 2"]}],"behaviourChange":"Duplicate side effects may be automatic or manually initiated"})]}})
}

impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();

        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract(text);
        let spec = data["spec"].as_str().unwrap();
        if text.contains("Read this spec independently")
            && (spec.contains("SKIP_ONE") && body["model"] == "fixture/member5"
                || spec.contains("QUORUM") && body["model"] != "fixture/member0")
        {
            return ResponseTemplate::new(503);
        }
        let output = if text.contains("Read this spec independently") {
            if spec.contains("FAIL_MEMBERS")
                || spec.contains("REPAIR_MEMBER") && !text.contains("failed validation")
            {
                serde_json::json!({"wrong":"shape"})
            } else {
                serde_json::json!({"build":"Implement retention","behaviours":[{"localId":"one","situation":"A record is saved","behaviour":"Keep it","specQuote":if spec.contains("for thirty days"){"The service retains records for thirty days."}else{"The service retains records."}}],"edgeCases":[],"assumptions":[]})
            }
        } else if text.contains("Compare the labelled") {
            let mut value = ledger(spec);
            if let Some(entries) = value["entries"].as_array_mut() {
                entries.retain(|entry| spec.contains(entry["passage"].as_str().unwrap_or("")));
            }
            if spec.contains("CAP_LEDGER") {
                value["entries"] = serde_json::Value::Array(
                    (0..12)
                        .map(|i| {
                            let mut entry = value["entries"][0].clone();
                            entry["entryId"] = serde_json::json!(format!("entry{i}"));
                            entry
                        })
                        .collect(),
                );
            }
            if spec.contains("FAIL_JUDGE") {
                return streaming("{}", "stop");
            }
            if spec.contains("REPAIR_DIFF") && !text.contains("failed validation") {
                value["entries"][0]["passage"] =
                    serde_json::json!("Invented passage with no source");
            }
            value
        } else {
            let changes=data["choices"].as_object().unwrap().keys().map(|key|{
 let e=data["ledger"]["entries"].as_array().unwrap().iter().find(|e|e["entryId"].as_str()==Some(key)).unwrap();
 serde_json::json!({"entryId":key,"before":e["passage"],"after":rewrite_sentence(key, data["choices"][key].as_str().unwrap())})}).collect::<Vec<_>>();
            let mut rewritten = spec.to_owned();
            for c in &changes {
                rewritten = rewritten.replacen(
                    c["before"].as_str().unwrap(),
                    c["after"].as_str().unwrap(),
                    1,
                );
            }
            if spec.contains("FAIL_REWRITE")
                || spec.contains("REPAIR_REWRITE") && !text.contains("failed validation")
            {
                rewritten = rewritten.replace(
                    "The operator deletes backups.",
                    "The operator always keeps backups.",
                );
            }
            serde_json::json!({"spec":rewritten,"changes":changes})
        };
        streaming(&output.to_string(), "stop")
    }
}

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
    panic!("No input: {text}")
}

impl Default for Answers {
    fn default() -> Self {
        Self
    }
}

fn rewrite_sentence(entry: &str, reading: &str) -> String {
    match (entry, reading) {
        ("retention", "Retain for thirty days") => "The service retains records for thirty days.",
        ("retention", "Retain forever") => "The service retains records forever.",
        ("backups", "Delete daily") => "The operator deletes backups daily.",
        ("backups", "Delete on request") => "The operator deletes backups on request.",
        ("retries", "Retry automatically") => "The client retries requests automatically.",
        ("retries", "Retry only on request") => "The client retries requests only on request.",
        _ => reading,
    }
    .into()
}

#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn rewrites_preserve_each_selected_meaning() {
        assert_eq!(
            rewrite_sentence("retention", "Retain for thirty days"),
            "The service retains records for thirty days."
        );
        assert_eq!(
            rewrite_sentence("backups", "Delete daily"),
            "The operator deletes backups daily."
        );
        assert_eq!(
            rewrite_sentence("retries", "Retry only on request"),
            "The client retries requests only on request."
        );
        assert_eq!(
            rewrite_sentence("retention", "Keep records until explicitly removed"),
            "Keep records until explicitly removed"
        );
    }
}
