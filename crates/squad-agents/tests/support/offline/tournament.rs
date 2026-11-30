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
        json!({"ranking":data["entries"].as_array()?.iter().map(|e|json!({"label":e["label"],"score":8,"critique":"Strong proposal; add measurable validation."})).collect::<Vec<_>>()}),
    ))
}
