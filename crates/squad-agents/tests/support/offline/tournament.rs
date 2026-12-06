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
