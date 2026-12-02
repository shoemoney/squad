//! Synthetic job-queue scenario for v0.8.0 README recordings. No remote calls.
use super::*;
const PLANS: [&str; 3] = [
    "LedgerQueue: durable jobs\n- Save jobs before saying OK.\n- Lease work for 30 seconds.\n- Retry jobs after a worker crash.\n- Commit results before the final ACK.\n- Deduplicate external writes.\n- Quarantine after five retries.",
    "JournalQueue: local log\n- Append jobs to a checked local log.\n- Flush before saying OK.\n- Replay work after a process crash.\n- Save completed offsets each minute.\n- Back off when handlers fail.\n- A lost disk loses every job.",
    "MemoryQueue: snapshots\n- Keep jobs in memory.\n- Save a snapshot every ten seconds.\n- Restore it after a crash.\n- Run four workers.\n- Delete jobs when claimed.\n- A crash loses claimed jobs.",
];
const CRITIQUES: [&str; 3] = [
    "Stale worker can commit twice.",
    "A lost disk loses all jobs.",
    "Claimed jobs vanish after a crash.",
];
const TITLES: [&str; 3] = [
    "Stale worker can commit twice",
    "Poison jobs exhaust capacity",
    "One database can fail",
];
const FINDING_DETAILS: [&str; 3] = [
    "Stale worker can commit twice.",
    "Retries can fill the job table.",
    "One database stops every worker.",
];
const FIXES: [&str; 3] = [
    "Fence writes with a lease token.",
    "Stop after five retries; quarantine.",
    "Test failover before release.",
];
fn data(prompt: &str, marker: &str) -> Option<Value> {
    serde_json::Deserializer::from_str(prompt.split(marker).nth(1)?.trim_start())
        .into_iter::<Value>()
        .next()?
        .ok()
}
pub(super) fn respond(v: &Value) -> Option<ResponseTemplate> {
    let messages = v["messages"].as_array()?;
    let last = messages.last()?["content"].as_str()?;
    let all = messages
        .iter()
        .filter_map(|m| m["content"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if last.starts_with("You are performing one isolated backward PRD") {
        let req = HttpRequest {
            body: serde_json::to_vec(v).ok()?,
        };
        let mut reply = bass_ackwards_prd::Answers.respond(&req);
        for (from, to) in [
            ("Status page", "Crash-safe Job Queue"),
            ("Foundation", "Durable enqueue"),
            ("Alerts", "Worker recovery"),
            ("Notify operators", "Reject stale commits and bound retries"),
            ("Page available", "Durable job table available"),
            ("Delivery failure", "Poison jobs can exhaust storage"),
            ("Restart test", "retry five"),
            (r#"\"serves\":[\"D2\"]"#, r#"\"serves\":[\"D2\",\"D3\"]"#),
            (
                "A hosted public page with alerts.",
                "Save jobs. Fence writes. Bound retries.",
            ),
            ("Public page is reachable", "Accepted jobs survive a crash"),
            (
                "Outage alerts reach operators",
                "Stale leases cannot commit",
            ),
            (
                "History persists after restart",
                "Poison jobs stop after five retries",
            ),
            ("HTTP request", "crash worker"),
            ("Simulated outage", "stale write"),
            (
                "Deploy the public status page",
                "Persist jobs before acknowledging enqueue",
            ),
            (
                "Deliver outage alerts",
                "Fence writes and quarantine poison jobs",
            ),
            ("Serve status", "Recover accepted jobs"),
            ("Host outage", "Database failover is not yet tested"),
            ("Public page", "Durable job table"),
            ("Container deployment", "Fenced lease tokens"),
            ("Source control", "Bounded retry policy"),
        ] {
            reply.body = reply.body.replace(from, to);
        }
        // Change structured fixture values, then serialize both JSON layers.
        // Repeated PRD stages retain exactly one continuation line.
        fn wrap(v: &mut Value) {
            match v {
                Value::String(s) => {
                    let text = s.trim_end();
                    if [
                        "Accepted jobs survive a crash",
                        "Stale leases cannot commit",
                        "Poison jobs stop after five retries",
                    ]
                    .contains(&text)
                    {
                        *s = format!("{text}\n  ");
                    }
                }
                Value::Array(a) => a.iter_mut().for_each(wrap),
                Value::Object(o) => o.values_mut().for_each(wrap),
                _ => {}
            }
        }
        reply.body = reply
            .body
            .lines()
            .map(|line| {
                let Some(data) = line.strip_prefix("data: ") else {
                    return line.to_owned();
                };
                let Ok(mut outer) = serde_json::from_str::<Value>(data) else {
                    return line.to_owned();
                };
                if let Some(content) = outer["choices"][0]["delta"]["content"].as_str() {
                    if let Ok(mut inner) = serde_json::from_str::<Value>(content) {
                        wrap(&mut inner);
                        outer["choices"][0]["delta"]["content"] = json!(inner.to_string());
                    }
                }
                format!("data: {outer}")
            })
            .collect::<Vec<_>>()
            .join("\r\n")
            + "\r\n";
        return Some(reply);
    }
    let member = v["model"]
        .as_str()?
        .strip_prefix("fixture/member")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0)
        .min(2);
    if last.contains("Save a job safely: compare storage") {
        let choices: Vec<String> =
            serde_json::from_str(include_str!("recording_onboarding.json")).ok()?;
        let index = if v["model"].as_str()?.contains("nemotron") {
            1
        } else {
            0
        };
        return Some(streaming(&choices[index], "stop"));
    }
    if let Some(d) = data(
        last,
        "Tournament prompt and anonymized answers, supplied as evidence:",
    ) {
        let mut ranking = d["entries"]
            .as_array()?
            .iter()
            .map(|e| {
                let a = e["answer"].as_str().unwrap_or("");
                let i = if a.contains("LedgerQueue") {
                    0
                } else if a.contains("JournalQueue") {
                    1
                } else {
                    2
                };
                json!({"label":e["label"],"score":([9,8,6][i]),"critique":CRITIQUES[i]})
            })
            .collect::<Vec<_>>();
        ranking.sort_by_key(|e| std::cmp::Reverse(e["score"].as_u64().unwrap_or(0)));
        return Some(structured_judge(json!({"ranking":ranking})));
    }
    if all.contains("Rewrite the current best plan against every unresolved finding.") {
        let dispositions = all
            .split("\nSaved evidence ")
            .skip(1)
            .filter_map(|s| s.split_once('\n'))
            .filter_map(|(_, s)| squad_protocol::validation::json_object(s).ok())
            .filter_map(|d| d["id"].as_str().map(str::to_owned))
            .enumerate()
            .map(|(i, id)| {
                format!(
                    "[{id}] {}: {}",
                    if i < 2 { "fixed" } else { "accepted" },
                    FIXES[i.min(2)]
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        return Some(streaming(
            &format!(
                "LedgerQueue: fenced and bounded\n- Save jobs before saying OK.\n- Fence writes with a lease token.\n- Reject writes from expired workers.\n- Quarantine after five retries.\n- Keep the dead-letter queue bounded.\n- Open risk: failover needs a test.\n\n{dispositions}"
            ),
            "stop",
        ));
    }
    if let Some(d) = data(last, "Authorized input: ") {
        if last.starts_with("Negative Nancy:") || last.starts_with("Rewrite the WHOLE") {
            let output = if last.starts_with("Rewrite") {
                json!({"plan":"Crash-safe job queue\nSave jobs. Fence writes. Bound retries.\nTest failover before release.","dispositions":d["reasons"].as_array()?.iter().map(|r|json!({"reasonId":r["reasonId"],"addressed":true,"why":"Fencing and retry caps are explicit."})).collect::<Vec<_>>()})
            } else {
                json!({"reasons":[{"title":"Failover may replay accepted work","evidence":"No drill proves that failover is safe.","severity":"high","duplicateOf":null},{"title":"Side effects need idempotency","evidence":"A retry may repeat an external write.","severity":"high","duplicateOf":null}],"offTask":null})
            };
            return Some(streaming(&output.to_string(), "stop"));
        }
        if d.get("lens").is_some() {
            return Some(streaming(&json!({"vectors":(0..2).map(|offset| { let i=(member+offset)%3;json!({"localId":format!("v{i}"),"title":TITLES[i],"targetQuote":d["target"].as_str().unwrap_or("").chars().take(90).collect::<String>(),"exploit":FINDING_DETAILS[i],"severity":"high","likelihood":"likely","blastRadius":"Accepted jobs and external side effects","diversity":offset>0}) }).collect::<Vec<_>>()} ).to_string(),"stop"));
        }
        if d.get("tallies").is_some() {
            return Some(streaming(&json!({"findings":(0..3).map(|i|json!({"findingId":format!("f{}",i+1),"title":TITLES[i],"sourceVectorIds":d["vectors"].as_array().unwrap().iter().filter(|x|x["title"]==TITLES[i]).map(|x|x["vectorId"].clone()).collect::<Vec<_>>(),"severity":"high","likelihood":"likely","exploit":FINDING_DETAILS[i],"blastRadius":"Accepted jobs","mitigation":FIXES[i],"rebuttalStatus":"survived","residual":"Requires a crash-injection test.","challengeRejection":null})).collect::<Vec<_>>(),"killedNotes":[]}).to_string(),"stop"));
        }
        if let Some(vectors) = d["vectors"].as_array() {
            return Some(streaming(&json!({"verdicts":vectors.iter().map(|x|json!({"vectorId":x["vectorId"],"verdict":"holds","reason":"The plan does not specify this protection.","duplicateOf":null,"defeatingQuote":null})).collect::<Vec<_>>(),"additions":[]}).to_string(),"stop"));
        }
    }
    if all.contains("entering round") {
        return Some(streaming(PLANS[member], "stop"));
    }
    if all.to_lowercase().contains("prd") || all.contains("build spec") {
        return Some(streaming(
            "# Crash-safe Job Queue PRD\n\n## Goal\nNo acknowledged job is lost after a worker crash.\n\n## Requirements\n- Durable enqueue before acknowledgement.\n- Fenced leases and idempotent handlers.\n- Five retries, then a bounded dead-letter queue.\n\n## Acceptance tests\nKill a worker after its side effect; prove no duplicate commit.\n\n## Open risk\nDatabase failover remains untested; block production rollout.",
            "stop",
        ));
    }
    Some(streaming(PLANS[member], "stop"))
}
