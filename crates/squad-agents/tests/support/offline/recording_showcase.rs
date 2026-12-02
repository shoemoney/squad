//! Synthetic job-queue scenario for v0.8.0 README recordings. No remote calls.
use super::*;
const PLANS: [&str; 3] = [
    "## LedgerQueue: durable jobs\n- Commit jobs to Postgres before acknowledging enqueue.\n- Claim work with SKIP LOCKED and a 30-second lease.\n- Retry expired leases after a worker crash.\n- Acknowledge only after the handler commits its result.\n- Require an idempotency key for each external side effect.\n- Keep retries bounded; send poison jobs to a dead-letter queue.",
    "## JournalQueue: replay a local log\n- Append each job to a checksummed write-ahead log.\n- Flush the log before accepting the job.\n- Replay unacknowledged jobs after a process crash.\n- Checkpoint completed offsets every minute.\n- Retry failures with exponential backoff.\n- A lost disk still loses the only copy of the queue.",
    "## MemoryQueue: snapshot the backlog\n- Store pending jobs in an in-memory FIFO.\n- Write a snapshot every ten seconds.\n- Restore the latest snapshot after a crash.\n- Start four workers and retry failed handlers.\n- Remove jobs as soon as a worker claims them.\n- Crashes can lose claimed jobs and recent enqueues.",
];
const CRITIQUES: [&str; 3] = [
    "Durable claims and replay; stale workers still need fencing.",
    "Log survives process failure, but a lost disk loses all jobs.",
    "Snapshot gaps and delete-on-claim lose accepted jobs.",
];
const TITLES: [&str; 3] = [
    "Stale worker can commit twice",
    "Poison jobs exhaust capacity",
    "Single database is a failure domain",
];
const FIXES: [&str; 3] = [
    "Fence writes with a monotonically increasing lease token.",
    "Cap retries at five and enforce a bounded dead-letter queue.",
    "Document the recovery-point objective and test failover.",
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
            (
                "Restart test",
                "Crash the handler five times; verify quarantine",
            ),
            (r#"\"serves\":[\"D2\"]"#, r#"\"serves\":[\"D2\",\"D3\"]"#),
            (
                "A hosted public page with alerts.",
                "Durable jobs, fenced leases and bounded retries. Failover remains an open release risk.",
            ),
            (
                "Public page is reachable",
                "Acknowledged jobs survive a worker crash",
            ),
            (
                "Outage alerts reach operators",
                "Stale lease tokens cannot commit results",
            ),
            (
                "History persists after restart",
                "Poison jobs stop after five retries",
            ),
            ("HTTP request", "Kill worker after durable enqueue"),
            ("Simulated outage", "Expire lease then attempt stale write"),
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
        return Some(reply);
    }
    let member = v["model"]
        .as_str()?
        .strip_prefix("fixture/member")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0)
        .min(2);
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
                "## LedgerQueue: fenced and bounded\n- Commit jobs before acknowledging enqueue.\n- Fence result writes with a monotonic lease token.\n- Reject writes from expired workers.\n- Retry at most five times; quarantine poison jobs.\n- Bound the dead-letter queue and alert its operator.\n- Still open: database failover has not been tested.\n\n{dispositions}"
            ),
            "stop",
        ));
    }
    if let Some(d) = data(last, "Authorized input: ") {
        if last.starts_with("Negative Nancy:") || last.starts_with("Rewrite the WHOLE") {
            let output = if last.starts_with("Rewrite") {
                json!({"plan":"## Crash-safe job queue\nUse durable Postgres jobs, fenced leases, idempotency keys and bounded retries.\nTest failover before production; one database remains a shared risk.","dispositions":d["reasons"].as_array()?.iter().map(|r|json!({"reasonId":r["reasonId"],"addressed":true,"why":"Fencing, retry caps and a release failover test are explicit."})).collect::<Vec<_>>()})
            } else {
                json!({"reasons":[{"title":"Failover can replay acknowledged work","evidence":"No failover drill proves the recovery-point objective.","severity":"high","duplicateOf":null},{"title":"Side effects need idempotency","evidence":"A crashed handler can be retried after its external write.","severity":"high","duplicateOf":null}],"offTask":null})
            };
            return Some(streaming(&output.to_string(), "stop"));
        }
        if d.get("lens").is_some() {
            return Some(streaming(&json!({"vectors":(0..2).map(|offset| { let i=(member+offset)%3;json!({"localId":format!("v{i}"),"title":TITLES[i],"targetQuote":d["target"].as_str().unwrap_or("").chars().take(90).collect::<String>(),"exploit":CRITIQUES[i],"severity":"high","likelihood":"likely","blastRadius":"Accepted jobs and external side effects","diversity":offset>0}) }).collect::<Vec<_>>()} ).to_string(),"stop"));
        }
        if d.get("tallies").is_some() {
            return Some(streaming(&json!({"findings":(0..3).map(|i|json!({"findingId":format!("f{}",i+1),"title":TITLES[i],"sourceVectorIds":d["vectors"].as_array().unwrap().iter().filter(|x|x["title"]==TITLES[i]).map(|x|x["vectorId"].clone()).collect::<Vec<_>>(),"severity":"high","likelihood":"likely","exploit":CRITIQUES[i],"blastRadius":"Accepted jobs","mitigation":FIXES[i],"rebuttalStatus":"survived","residual":"Requires a crash-injection test.","challengeRejection":null})).collect::<Vec<_>>(),"killedNotes":[]}).to_string(),"stop"));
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
