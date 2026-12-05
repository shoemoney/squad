//! Replay exact first replies from the beta demo; original final replies/finish reasons were absent.
use super::*;
// Preserve the captured bytes while keeping replay focused on Markdown and
// evidence recovery. The ordinary streaming fixtures exercise tiny deltas.
pub(super) fn stream_capture(text: &str) -> ResponseTemplate {
    raw_sse(wire::stream_body_chunked(text, "stop", 1024))
}

pub(super) fn target(scenario: &str) -> Option<&'static str> {
    match scenario {
        scenario
            if scenario.starts_with("demo-captured-a") || scenario == "demo-captured-partial" =>
        {
            Some(include_str!(
                "../../../../squad-core/tests/fixtures/attack-demo-beta/a-target.txt"
            ))
        }
        "demo-captured-b" => Some(include_str!(
            "../../../../squad-core/tests/fixtures/attack-demo-beta/b-target.txt"
        )),
        _ => None,
    }
}
pub(super) fn attack(request: &Value, scenario: &str, count: usize) -> Option<ResponseTemplate> {
    let original = target(scenario)?;
    let prompt = request["messages"].as_array()?.get(1)?["content"].as_str()?;
    if !prompt.starts_with("Attack the supplied target") {
        return None;
    }
    let raw = prompt.split_once("Authorized input: ")?.1;
    let data = serde_json::Deserializer::from_str(raw)
        .into_iter::<Value>()
        .next()?
        .ok()?;
    let target = data["target"].as_str().unwrap();
    let index = request["model"]
        .as_str()?
        .strip_prefix("fixture/member")?
        .parse::<usize>()
        .ok()?;
    // Fresh physical bindings chosen in Models use the standard source-grounded responder.
    // Previously failed bindings never become healthy merely because Enter was repeated.
    if index >= 3 {
        return None;
    }
    if scenario.starts_with("demo-captured-a") && count > 2 {
        assert!(
            target.contains("[Context-sized extractive summary:"),
            "the first retry must really change to the canonical shorter material"
        );
        assert!(
            !target.contains(original),
            "the retry must not silently resend the full original"
        );
    } else {
        assert!(
            target.contains(original),
            "the first captured replay must retain the full original authorized evidence"
        );
    }
    let a_case = scenario.starts_with("demo-captured-a");
    let (session, run, member) = match (scenario, index) {
        (_, 0) if a_case => ("a", if count <= 2 { 1 } else { 2 }, "super"),
        (_, 1) if a_case => ("a", if count <= 2 { 1 } else { 2 }, "ultra"),
        (_, _) if a_case => ("a", if count <= 2 { 1 } else { 2 }, "nano"),
        ("demo-captured-b", 0) => ("b", 2, "super"),
        ("demo-captured-b", 1) => ("b", 2, "nano"),
        ("demo-captured-b", _) => ("b", 2, "ultra"),
        ("demo-captured-partial", 0) => ("a", 2, "super"),
        ("demo-captured-partial", 1) => ("a", 1, "ultra"),
        _ => ("a", 2, "nano"),
    };
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../squad-core/tests/fixtures/attack-demo-beta/rejected-replies.json"
    ))
    .unwrap();
    let case = cases
        .iter()
        .find(|case| case["session"] == session && case["run"] == run && case["member"] == member)
        .unwrap();
    // Synthetic stop exercises the stored complete object; it makes no claim about the missing original finish reason.
    // Invalid captured first replies are deliberately repeated for the sole repair, not invented as recorded final replies.
    Some(stream_capture(case["reply"].as_str().unwrap()))
}
