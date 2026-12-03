use super::*;
pub(super) fn respond(v: &Value, scenario: &str) -> Option<ResponseTemplate> {
    let prompt = v["messages"].as_array()?.last()?["content"].as_str()?;
    let raw = prompt
        .split("Tournament prompt and anonymized answers, supplied as evidence:")
        .nth(1)?
        .trim_start();
    let data = serde_json::Deserializer::from_str(raw)
        .into_iter::<Value>()
        .next()?
        .ok()?;
    if scenario == "peer-jury" && prompt.contains("You are a peer voter.") {
        if data["round"] == 1 && v["model"] == "fixture/member0" {
            return Some(streaming("{invalid ballot", "stop"));
        }
        if data["round"] == 2 && v["model"] == "fixture/member1" {
            return Some(provider_error(503));
        }
    }
    let mut entries = data["entries"].as_array()?.iter().collect::<Vec<_>>();
    if scenario == "patch-five-failover" {
        // Stable complete rankings retain the existing physical-binding order
        // across elimination rounds without relying on randomized blind labels.
        entries.sort_by_key(|entry| {
            let answer = entry["answer"].as_str().unwrap_or("");
            (0..5)
                .find(|i| answer.contains(&format!("PATCH_ORDER_{i}")))
                .unwrap_or(5)
        });
    }
    if matches!(
        scenario,
        "chaos-chain" | "chaos-chain-paid" | "chain-paid-8192" | "run13-patch-cycle"
    ) {
        // Ranking order, not the optional score, chooses the winner.
        entries.sort_by_key(|entry| !entry.to_string().contains("CHAOS_PREFERRED_PLAN"));
    }
    Some(structured_judge(
        json!({"ranking":entries.into_iter().map(|e|json!({"label":e["label"],"score":if matches!(scenario, "chaos-chain" | "chaos-chain-paid" | "chain-paid-8192" | "run13-patch-cycle") && e.to_string().contains("CHAOS_PREFERRED_PLAN") {10}else{8},"critique":"Strong proposal; add measurable validation."})).collect::<Vec<_>>()}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chaos_answer_targets_cover_ordinary_and_round_prompts() {
        for scenario in ["chaos-chain", "chaos-chain-paid"] {
            for prompt in [
                "Design a bounded queue",
                "Design a bounded queue; round metadata only",
            ] {
                let contracts = Contracts::default();
                for model in ["fixture/member3", "perplexity/sonar-pro-search"] {
                    let request =
                        json!({"model":model,"messages":[{"role":"user","content":prompt}]});
                    let reply =
                        answer(&serde_json::to_vec(&request).unwrap(), &contracts, scenario);
                    if model == "fixture/member3" {
                        assert!(reply.body.contains("CHAOS_PREFERRED_PLAN"));
                    } else {
                        assert_eq!(reply.status, 503);
                    }
                }
            }
        }
    }
    #[test]
    fn chaos_preference_survives_blind_label_permutation() {
        for scenario in ["chaos-chain", "chaos-chain-paid"] {
            for preferred in ["A", "B"] {
                let entries = json!([
                    {"label":"A","answer":if preferred=="A" {"CHAOS_PREFERRED_PLAN"} else {"ordinary plan"}},
                    {"label":"B","answer":if preferred=="B" {"CHAOS_PREFERRED_PLAN"} else {"ordinary plan"}}
                ]);
                let prompt = format!(
                    "Tournament prompt and anonymized answers, supplied as evidence: {}",
                    json!({"entries":entries,"round":1})
                );
                let request = json!({"model":"fixture/member1","messages":[{"content":prompt}]});
                let reply = respond(&request, scenario).unwrap();
                let content = reply
                    .body
                    .lines()
                    .filter_map(|line| line.strip_prefix("data: "))
                    .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                    .filter_map(|value| {
                        value["choices"][0]["delta"]["content"]
                            .as_str()
                            .map(str::to_owned)
                    })
                    .collect::<String>();
                let ranking: Value = serde_json::from_str(&content).unwrap();
                assert_eq!(ranking["ranking"][0]["label"], preferred);
                for row in ranking["ranking"].as_array().unwrap() {
                    assert_eq!(row["score"], if row["label"] == preferred { 10 } else { 8 });
                }
            }
        }
    }
}
