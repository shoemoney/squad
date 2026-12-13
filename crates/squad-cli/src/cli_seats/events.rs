//! Strict transport adapters; these synthetic fixtures do not admit a CLI version.
use serde_json::Value;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventShape {
    PlainText,
    CodexJson,
}
impl EventShape {
    pub fn streams(self) -> bool {
        self != Self::PlainText
    }
}
#[derive(Default, Debug)]
pub struct Parsed {
    pub text: String,
    pub thinking: String,
    pub served_model: Option<String>,
    pub tool_call: bool,
    pub error: Option<String>,
}
pub fn line(shape: EventShape, raw: &str) -> Option<Parsed> {
    if shape == EventShape::PlainText {
        return Some(Parsed {
            text: raw.into(),
            ..Parsed::default()
        });
    }
    let v: Value = serde_json::from_str(raw).ok()?;
    let ty = v["type"].as_str()?;
    let item = &v["item"];
    let item_type = item["type"].as_str().unwrap_or_default();
    let mut p = Parsed::default();
    if matches!(
        item_type,
        "command_execution" | "file_change" | "mcp_tool_call" | "web_search" | "tool_call"
    ) {
        p.tool_call = true;
    }
    if ty == "item.completed" {
        match item_type {
            "agent_message" => p.text = item["text"].as_str().unwrap_or_default().into(),
            "reasoning" => p.thinking = item["text"].as_str().unwrap_or_default().into(),
            _ => {}
        }
    }
    if matches!(ty, "error" | "turn.failed") {
        p.error = Some(
            v["message"]
                .as_str()
                .or_else(|| v["error"]["message"].as_str())
                .unwrap_or("CLI turn failed")
                .into(),
        );
    }
    Some(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codex_fixture_yields_the_answer() {
        let p = line(
            EventShape::CodexJson,
            r#"{"type":"item.completed","item":{"type":"agent_message","text":"answer"}}"#,
        )
        .unwrap();
        assert_eq!(p.text, "answer");
        assert!(line(EventShape::CodexJson, "bad").is_none());
    }
    #[test]
    fn a_tool_event_is_a_safety_failure() {
        for ty in [
            "command_execution",
            "file_change",
            "mcp_tool_call",
            "web_search",
        ] {
            assert!(
                line(
                    EventShape::CodexJson,
                    &format!(r#"{{"type":"item.started","item":{{"type":"{ty}"}}}}"#)
                )
                .unwrap()
                .tool_call
            );
        }
    }
}
