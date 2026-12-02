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
    Some(structured_judge(
        json!({"ranking":data["entries"].as_array()?.iter().map(|e|json!({"label":e["label"],"score":if scenario == "chaos-chain" && e.to_string().contains("CHAOS_PREFERRED_PLAN") {10}else{8},"critique":"Strong proposal; add measurable validation."})).collect::<Vec<_>>()}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chaos_preference_survives_blind_label_permutation() {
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
            let reply = respond(&request, "chaos-chain").unwrap();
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
            for row in ranking["ranking"].as_array().unwrap() {
                assert_eq!(row["score"], if row["label"] == preferred { 10 } else { 8 });
            }
        }
    }
}
