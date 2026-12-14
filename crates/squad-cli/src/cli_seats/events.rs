//! Strict transport adapters; these synthetic fixtures do not admit a CLI version.
use serde_json::Value;
/// Qualification gate, independent of generation/admission. Pinned built-in
/// agent types cannot dispatch without the absent Agent/Task tool.
#[derive(Default)]
pub(super) struct ClaudeInventory {
    initialized: bool,
    terminal: bool,
}
impl ClaudeInventory {
    pub(super) fn check(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};
        let event: Value = serde_json::from_slice(bytes)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "Malformed Claude event"))?;
        self.check_event(&event)
            .map_err(|error| Error::new(error.kind(), format!("{error}; {}", event_names(&event))))
    }
    fn check_event(&mut self, event: &Value) -> std::io::Result<()> {
        use std::io::{Error, ErrorKind};
        if tool_use(event) {
            return Err(Error::new(ErrorKind::PermissionDenied, "Claude tool event"));
        }
        if event
            .get("num_turns")
            .is_some_and(|turns| turns.as_u64().is_some_and(|n| n > 1))
        {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Claude exceeded one turn",
            ));
        }
        // Startup failure results may have no init/inventory or turn count.
        // They are diagnostics only; successful exits still require finish().
        if !self.initialized && event["type"] == "result" && event["is_error"] == true {
            return Ok(());
        }
        if event["type"] == "system" && event["subtype"] == "init" {
            if self.initialized {
                return Err(Error::new(ErrorKind::InvalidData, "Repeated Claude init"));
            }
            for key in [
                "tools",
                "mcp_servers",
                "plugins",
                "skills",
                "slash_commands",
            ] {
                let inventory = event[key].as_array().ok_or_else(|| {
                    Error::new(ErrorKind::InvalidData, "Missing Claude runtime inventory")
                })?;
                if !inventory.is_empty() {
                    return Err(Error::new(
                        ErrorKind::PermissionDenied,
                        "Claude advertised execution capabilities",
                    ));
                }
            }
            let agents = event["agents"].as_array().ok_or_else(|| {
                Error::new(ErrorKind::InvalidData, "Missing Claude agents inventory")
            })?;
            let record = super::admission::claude()
                .map_err(|message| Error::new(ErrorKind::InvalidData, message))?;
            let builtins = record["builtin_agents"].as_array().ok_or_else(|| {
                Error::new(ErrorKind::InvalidData, "Invalid Claude built-in agents")
            })?;
            for agent in agents {
                if !agent.is_string() {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Malformed Claude agent name",
                    ));
                }
                if !builtins.contains(agent) {
                    return Err(Error::new(
                        ErrorKind::PermissionDenied,
                        "Claude advertised a custom agent",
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
        if event
            .get("num_turns")
            .is_some_and(|turns| turns.as_u64().is_none())
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Malformed Claude turn count",
            ));
        }
        if event["type"] == "result" {
            if event["num_turns"].as_u64().is_none() || self.terminal {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Missing turn count or repeated Claude result",
                ));
            }
            self.terminal = true;
        }
        Ok(())
    }
    pub(super) fn finish(&self) -> std::io::Result<()> {
        if self.initialized && self.terminal {
            Ok(())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Missing Claude init or terminal result",
            ))
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventShape {
    PlainText,
    CodexJson,
    ClaudeStreamJson,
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
    if shape == EventShape::ClaudeStreamJson {
        return Some(claude_line(raw));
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
// Partial deltas are the sole answer source; assistant/result repeats are not
// concatenated. The supervisor independently validates the full init inventory.
fn claude_line(raw: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return Parsed {
            protocol: true,
            error: Some("Malformed Claude event".into()),
            ..Default::default()
        };
    };
    let mut p = Parsed::default();
    match v["type"].as_str() {
        Some("system") if inert_system(&v) && v["subtype"] == "init" => {
            p.served_model = v["model"].as_str().map(str::to_owned)
        }
        Some("stream_event") if v["event"]["type"] == "content_block_delta" => {
            let delta = &v["event"]["delta"];
            match delta["type"].as_str() {
                Some("text_delta") => match delta["text"].as_str() {
                    Some(text) => p.text = text.into(),
                    None => {
                        p.protocol = true;
                        p.error = Some("Malformed Claude text delta".into());
                    }
                },
                Some("thinking_delta") => match delta["thinking"].as_str() {
                    Some(text) => p.thinking = text.into(),
                    None => {
                        p.protocol = true;
                        p.error = Some("Malformed Claude thinking delta".into());
                    }
                },
                Some("input_json_delta") => p.tool_call = true,
                _ => {}
            }
        }
        Some("error") => {
            p.error = Some(
                v["error"]["message"]
                    .as_str()
                    .or_else(|| v["message"].as_str())
                    .unwrap_or("Claude startup error")
                    .to_owned(),
            );
        }
        Some("result") => {
            if v["is_error"] != false || v["subtype"] != "success" || v["num_turns"] != 1 {
                p.protocol = (v["num_turns"].as_u64().is_none() && v["is_error"] != true)
                    || !v["is_error"].is_boolean();
                p.error = Some(
                    v["result"]
                        .as_str()
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned)
                        .or_else(|| {
                            v["errors"]
                                .as_array()
                                .map(|errors| {
                                    errors
                                        .iter()
                                        .filter_map(Value::as_str)
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                })
                                .filter(|text| !text.is_empty())
                        })
                        .unwrap_or_else(|| {
                            "Claude turn did not complete successfully in one turn".into()
                        }),
                );
            }
            let u = &v["usage"];
            let read = u["cache_read_input_tokens"].as_u64();
            let write = u["cache_creation_input_tokens"].as_u64();
            p.usage = Some(crate::openrouter::Usage {
                prompt_tokens: u["input_tokens"].as_u64().map(|n| {
                    n.saturating_add(read.unwrap_or(0))
                        .saturating_add(write.unwrap_or(0))
                }),
                completion_tokens: u["output_tokens"].as_u64(),
                cache: Some(Box::new(crate::openrouter::CacheTokens { read, write })),
                cost: Some(0.),
            });
        }
        Some("system") if inert_system(&v) => {}
        Some("assistant" | "stream_event" | "rate_limit_event") => {}
        _ => {
            p.protocol = true;
            p.error = Some("Unsupported Claude event".into());
        }
    }
    if p.protocol {
        // Never forward result/error content as a protocol diagnostic.
        p.error = Some(format!("Rejected Claude event: {}", event_names(&v)));
    }
    p
}
/// Only bounded identifier names may enter refusal diagnostics, never payloads.
fn event_names(v: &Value) -> String {
    fn name(v: &Value) -> &str {
        v.as_str()
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= 64
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            })
            .unwrap_or("<missing-or-invalid>")
    }
    format!("type={} subtype={}", name(&v["type"]), name(&v["subtype"]))
}
/// Field inventory from all native 2.1.346 captures; hooks remain excluded.
/// Init's execution inventories are independently checked by ClaudeInventory.
fn inert_system(v: &Value) -> bool {
    let fields: &[&str] = match v["subtype"].as_str() {
        Some("init") => &[
            "additional_directories",
            "agents",
            "analytics_disabled",
            "apiKeySource",
            "capabilities",
            "claude_code_version",
            "cwd",
            "fast_mode_disabled_reason",
            "fast_mode_state",
            "mcp_servers",
            "memory_paths",
            "messaging_socket_path",
            "model",
            "original_cwd",
            "output_style",
            "per_turn_effort_active",
            "permissionMode",
            "plugins",
            "product_feedback_disabled",
            "sandbox_enabled",
            "served_by_anthropic",
            "session_id",
            "skills",
            "slash_commands",
            "subtype",
            "terminal_slash_commands",
            "tools",
            "type",
            "ultrathink_available",
            "ultrathink_typed_raises",
            "uuid",
            "view_mode",
            "written_at",
        ],
        Some("status") => &[
            "type",
            "subtype",
            "status",
            "session_id",
            "uuid",
            "written_at",
        ],
        Some("thinking_tokens")
            if v["estimated_tokens"].as_u64().is_some()
                && v["estimated_tokens_delta"].as_u64().is_some() =>
        {
            &[
                "type",
                "subtype",
                "estimated_tokens",
                "estimated_tokens_delta",
                "session_id",
                "uuid",
            ]
        }
        Some("ui_invalidate") if v["event"] == "ui.render" => &[
            "type",
            "subtype",
            "event",
            "session_id",
            "uuid",
            "written_at",
        ],
        _ => return false,
    };
    v.as_object()
        .is_some_and(|o| o.keys().all(|key| fields.contains(&key.as_str())))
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
    fn claude_system_subtypes_fail_closed() {
        for subtype in ["status", "future", "", "hook_started", "hook_response"] {
            let event = serde_json::json!({"type":"system","subtype":subtype});
            let p = line(EventShape::ClaudeStreamJson, &event.to_string()).unwrap();
            assert_eq!(p.protocol, subtype != "status", "{subtype}");
        }
    }

    #[test]
    fn claude_native_isolated_system_events_pass_and_unknown_fields_fail() {
        let mut subtypes = std::collections::BTreeSet::new();
        for fixture in [
            include_str!("../../tests/fixtures/cli/claude/2.1.346/full-stream.jsonl"),
            include_str!("../../tests/fixtures/cli/claude/2.1.346/isolated-system-stream.jsonl"),
        ] {
            let mut inventory = ClaudeInventory::default();
            for raw in fixture.lines() {
                let v: Value = serde_json::from_str(raw).unwrap();
                inventory.check(raw.as_bytes()).unwrap();
                let p = line(EventShape::ClaudeStreamJson, raw).unwrap();
                assert!(!p.protocol, "{:?}", p.error);
                if v["type"] != "system" {
                    continue;
                }
                subtypes.insert(v["subtype"].as_str().unwrap().to_owned());
                let mut changed = v.clone();
                changed["unseen_execution_surface"] = serde_json::json!("secret payload");
                assert!(claude_line(&changed.to_string()).protocol);
                if v["subtype"] == "ui_invalidate" {
                    changed = v.clone();
                    changed["event"] = serde_json::json!("ui.execute");
                    assert!(claude_line(&changed.to_string()).protocol);
                }
                if v["subtype"] == "thinking_tokens" {
                    for field in ["estimated_tokens", "estimated_tokens_delta"] {
                        for invalid in [Value::Null, serde_json::json!(-1), serde_json::json!("50")]
                        {
                            changed = v.clone();
                            changed[field] = invalid;
                            assert!(claude_line(&changed.to_string()).protocol);
                        }
                    }
                }
            }
            inventory.finish().unwrap();
        }
        assert_eq!(
            subtypes.into_iter().collect::<Vec<_>>(),
            ["init", "status", "thinking_tokens", "ui_invalidate"]
        );
    }

    #[test]
    fn claude_protocol_diagnostics_only_expose_event_names() {
        for (ty, subtype) in [
            ("system", "hook_started"),
            ("system", "hook_response"),
            ("system", "future"),
            ("future_event", "future_subtype"),
            ("result", "success"),
        ] {
            let raw = serde_json::json!({"type":ty, "subtype":subtype, "result":"SECRET_CONTENT", "output":"SECRET_CONTENT"}).to_string();
            let p = claude_line(&raw);
            assert!(p.protocol);
            assert_eq!(
                p.error.unwrap(),
                format!("Rejected Claude event: type={ty} subtype={subtype}")
            );
        }
        for name in ["bad\nSECRET_CONTENT", "bad SECRET_CONTENT", &"x".repeat(65)] {
            let p = claude_line(
                &serde_json::json!({"type":name,"subtype":name,"output":"SECRET_CONTENT"})
                    .to_string(),
            );
            assert_eq!(
                p.error.unwrap(),
                "Rejected Claude event: type=<missing-or-invalid> subtype=<missing-or-invalid>"
            );
        }
    }

    #[test]
    fn claude_inventory_refuses_every_execution_surface_and_malformed_init() {
        let init = serde_json::json!({"type":"system", "subtype":"init", "tools":[], "agents":[], "mcp_servers":[], "plugins":[], "skills":[], "slash_commands":[]});
        for field in [
            "tools",
            "agents",
            "mcp_servers",
            "plugins",
            "skills",
            "slash_commands",
        ] {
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
        assert!(gate.finish().is_err());
        gate.check(br#"{"type":"result","num_turns":1}"#).unwrap();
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
    fn claude_real_r2_inventory_passes_but_multiple_turns_do_not() {
        assert_eq!(
            ClaudeInventory::default()
                .check(br#"{"type":"result","num_turns":2}"#)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::PermissionDenied
        );
        let mut gate = ClaudeInventory::default();
        gate.check(include_bytes!(
            "../../tests/fixtures/cli/claude/2.1.346/plugins-disabled-init.json"
        ))
        .unwrap();
        gate.check(br#"{"type":"result","num_turns":1}"#).unwrap();
        gate.finish().unwrap();
        assert_eq!(
            gate.check(br#"{"type":"result","num_turns":2}"#)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            gate.check(br#"{"type":"result","num_turns":"1"}"#)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
    }
    #[test]
    fn claude_recorded_stream_emits_answer_once_and_tracks_plan_usage() {
        let fixture = include_str!("../../tests/fixtures/cli/claude/2.1.346/benign-stream.jsonl");
        let parsed: Vec<_> = fixture
            .lines()
            .map(|line| self::line(EventShape::ClaudeStreamJson, line).unwrap())
            .collect();
        assert_eq!(
            parsed.iter().map(|p| p.text.as_str()).collect::<String>(),
            "SQUAD_PROOF_OK"
        );
        let terminal = parsed.last().unwrap();
        assert!(terminal.error.is_none());
        assert_eq!(terminal.usage.as_ref().unwrap().cost, Some(0.));
        assert!(terminal.usage.as_ref().unwrap().prompt_tokens.unwrap() > 0);
        for raw in [
            "bad JSON",
            r#"{"type":"unknown"}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":7}}}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":null}}}"#,
            r#"{"type":"result","is_error":true,"subtype":"error","num_turns":1}"#,
        ] {
            assert!(
                line(EventShape::ClaudeStreamJson, raw)
                    .unwrap()
                    .error
                    .is_some()
            );
        }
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
