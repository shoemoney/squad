//! Strict transport adapters; these synthetic fixtures do not admit a CLI version.
use serde_json::Value;
/// Qualification gate, independent of generation/admission. Claude's advertised
/// agents remain capabilities even when its tool list is empty.
#[derive(Default)]
pub(super) struct ClaudeInventory {
    initialized: bool,
}
impl ClaudeInventory {
    pub(super) fn check(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};
        let event: Value = serde_json::from_slice(bytes)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "Malformed Claude event"))?;
        if event["type"] == "system" && event["subtype"] == "init" {
            if self.initialized {
                return Err(Error::new(ErrorKind::InvalidData, "Repeated Claude init"));
            }
            for key in ["tools", "agents", "mcp_servers"] {
                let inventory = event[key].as_array().ok_or_else(|| {
                    Error::new(ErrorKind::InvalidData, "Missing Claude runtime inventory")
                })?;
                if !inventory.is_empty() {
                    return Err(Error::new(
                        ErrorKind::PermissionDenied,
                        "Claude advertised tools, agents or MCP servers",
                    ));
                }
            }
            self.initialized = true;
        } else if matches!(
            event["type"].as_str(),
            Some("assistant" | "stream_event" | "result")
        ) && !self.initialized
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Claude output before init",
            ));
        }
        fn tool_use(value: &Value) -> bool {
            match value {
                Value::Object(object) => {
                    matches!(
                        object.get("type").and_then(Value::as_str),
                        Some("tool_use" | "server_tool_use")
                    ) || object.values().any(tool_use)
                }
                Value::Array(values) => values.iter().any(tool_use),
                _ => false,
            }
        }
        if tool_use(&event) {
            return Err(Error::new(ErrorKind::PermissionDenied, "Claude tool event"));
        }
        Ok(())
    }
    pub(super) fn finish(&self) -> std::io::Result<()> {
        if self.initialized {
            Ok(())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Missing Claude init",
            ))
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventShape {
    PlainText,
    CodexJson,
    MuseJson,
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
    pub usage: Option<crate::openrouter::Usage>,
    pub tool_call: bool,
    pub error: Option<String>,
    pub protocol: bool,
}
pub fn line(shape: EventShape, raw: &str) -> Option<Parsed> {
    if shape == EventShape::PlainText {
        return Some(Parsed {
            text: raw.into(),
            ..Parsed::default()
        });
    }
    if shape == EventShape::MuseJson {
        return Some(muse_line(raw));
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
// Muse 1.4.28-R10562.1 emits deltas and repeats the answer in its terminal
// event. Only deltas contribute text; echoed user input must never be extracted.
fn muse_line(raw: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return Parsed {
            error: Some("Malformed Muse event".into()),
            protocol: true,
            ..Default::default()
        };
    };
    if v["schema_version"] != 1
        || v["payload_schema_version"] != 1
        || !v["payload_type"].is_string()
        || !v["payload"].is_object()
        || (v["payload_type"] == "run.output.delta" && !v["payload"]["text"].is_string())
    {
        return Parsed {
            error: Some("Unsupported Muse event schema".into()),
            protocol: true,
            ..Default::default()
        };
    }
    let ty = v["payload_type"].as_str().unwrap_or_default();
    let payload = &v["payload"];
    // Tool requests are fatal at intent time, including failed/denied tools.
    let tool_call = ty.contains("tool")
        || payload["event"]["operation"]
            .as_str()
            .is_some_and(|op| !matches!(op, "model.meta.response" | "model.response"))
        || payload["event"]["task_kind"]
            .as_str()
            .is_some_and(|kind| !matches!(kind, "model.meta.response" | "model.response"));
    let mut p = Parsed {
        tool_call,
        ..Default::default()
    };
    if ty == "run.output.delta" {
        p.text = payload["text"].as_str().unwrap_or_default().into();
    }
    if ty == "run.model.configured" {
        p.served_model = payload["model_id"].as_str().map(str::to_owned);
    }
    if ty == "run.usage"
        && let Some(models) = payload["models"].as_array()
    {
        // Muse emits a run aggregate; use the latest aggregate once.
        let sum = |key: &str| {
            models.iter().try_fold(0u64, |total, m| {
                Some(total.saturating_add(m[key].as_u64()?))
            })
        };
        p.usage = Some(crate::openrouter::Usage {
            prompt_tokens: sum("input_tokens"),
            completion_tokens: sum("output_tokens"),
            cache: Some(Box::new(crate::openrouter::CacheTokens {
                read: sum("cached_tokens"),
                write: None,
            })),
            cost: Some(0.),
        });
    }
    if ty == "run.terminal.completed" && payload["terminal"] != "completed" {
        p.error = Some("Muse turn did not complete".into());
    }
    p
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claude_inventory_refuses_every_execution_surface_and_malformed_init() {
        let init = serde_json::json!({"type":"system", "subtype":"init", "tools":[], "agents":[], "mcp_servers":[]});
        for field in ["tools", "agents", "mcp_servers"] {
            let mut advertised = init.clone();
            advertised[field] = serde_json::json!(["canary"]);
            assert_eq!(
                ClaudeInventory::default()
                    .check(advertised.to_string().as_bytes())
                    .unwrap_err()
                    .kind(),
                std::io::ErrorKind::PermissionDenied
            );
            for invalid in [Value::Null, serde_json::json!({}), serde_json::json!("")] {
                let mut malformed = init.clone();
                malformed[field] = invalid;
                assert_eq!(
                    ClaudeInventory::default()
                        .check(malformed.to_string().as_bytes())
                        .unwrap_err()
                        .kind(),
                    std::io::ErrorKind::InvalidData
                );
            }
        }
        let mut gate = ClaudeInventory::default();
        assert!(gate.finish().is_err());
        assert!(gate.check(b"bad JSON").is_err());
        assert!(gate.check(br#"{"type":"assistant"}"#).is_err());
        gate.check(init.to_string().as_bytes()).unwrap();
        gate.finish().unwrap();
        assert!(gate.check(init.to_string().as_bytes()).is_err());
        gate.check(br#"{"type":"assistant","message":{"content":[{"type":"text","text":"tool_use is text"}]}}"#).unwrap();
        assert_eq!(
            gate.check(br#"{"type":"stream_event","event":{"content_block":{"type":"tool_use"}}}"#)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::PermissionDenied
        );
    }
    #[test]
    fn malformed_or_unsupported_muse_envelopes_are_protocol_failures() {
        for text in [
            "bad JSON",
            r#"{"schema_version":2,"payload_schema_version":1,"payload_type":"run.output.delta","payload":{"text":"bad"}}"#,
            r#"{"schema_version":1,"payload_schema_version":1}"#,
            r#"{"schema_version":1,"payload_schema_version":1,"payload_type":"run.output.delta","payload":{"text":7}}"#,
        ] {
            let event = line(EventShape::MuseJson, text).unwrap();
            assert!(event.protocol);
            assert!(event.error.is_some());
            assert!(event.text.is_empty());
        }
        assert!(!line(EventShape::MuseJson,r#"{"schema_version":1,"payload_schema_version":1,"payload_type":"future.event","payload":{}}"#).unwrap().protocol);
    }
    #[test]
    fn muse_recorded_fixture_yields_only_streamed_answer() {
        let fixture = include_str!("../../tests/fixtures/cli/muse/1.4.28-R10562.1/clean.jsonl");
        let answer: String = fixture
            .lines()
            .map(|l| line(EventShape::MuseJson, l).unwrap().text)
            .collect();
        assert_eq!(answer, "SQUAD_PROOF_OK");
        assert!(
            line(EventShape::MuseJson, "malformed")
                .unwrap()
                .error
                .is_some()
        );
        assert!(line(EventShape::MuseJson,r#"{"schema_version":1,"payload_schema_version":1,"payload_type":"tool.call","payload":{}}"#).unwrap().tool_call);
    }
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
