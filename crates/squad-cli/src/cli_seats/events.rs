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
    GeminiStreamJson,
    AntigravityStreamJson,
    QwenStreamJson,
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
    /// Claude stopped at the model's output limit; the answer is cut off.
    pub output_limit: bool,
    /// An error that only counts if no successful turn follows it (Codex reconnects).
    pub transient: bool,
    /// A successful terminal result event (Gemini and Qwen streams).
    pub terminal: bool,
    /// Only an explicit HTTP 429 retry stops the Qwen child. Provider outages
    /// remain inside the CLI wall-clock budget.
    pub quota_retry: bool,
    pub retry: bool,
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
    if shape == EventShape::AntigravityStreamJson {
        return Some(agy_line(raw));
    }
    if shape == EventShape::GeminiStreamJson {
        return Some(gemini_line(raw));
    }
    if shape == EventShape::QwenStreamJson {
        return Some(qwen_line(raw));
    }
    Some(codex_line(raw))
}
/// Codex CLI 0.180.0 `exec --json` survey (native runs against a local mock
/// provider and the plan): thread.started, turn.started, item.completed,
/// turn.completed, turn.failed and error. Tool attempts arrive as tool_call or
/// web_search items. Anything not surveyed is treated like a tool event.
fn codex_line(raw: &str) -> Parsed {
    let mut p = Parsed::default();
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        p.tool_call = true;
        return p;
    };
    let item = &v["item"];
    let message = || {
        v["message"]
            .as_str()
            .or_else(|| v["error"]["message"].as_str())
            .or_else(|| item["message"].as_str())
            .unwrap_or("CLI turn failed")
            .to_owned()
    };
    match (v["type"].as_str(), item["type"].as_str()) {
        (Some("thread.started" | "turn.started"), None) => {}
        (Some("item.completed"), Some("agent_message")) => match item["text"].as_str() {
            Some(text) => p.text = text.into(),
            None => p.tool_call = true,
        },
        (Some("item.completed"), Some("reasoning")) => {
            p.thinking = item["text"].as_str().unwrap_or_default().into()
        }
        (Some("item.completed"), Some("error")) | (Some("turn.failed"), None) => {
            p.error = Some(message())
        }
        // A reconnect notice: fatal unless the turn still completes.
        (Some("error"), None) => {
            p.error = Some(message());
            p.transient = true;
        }
        (Some("turn.completed"), None) => {
            let u = &v["usage"];
            p.terminal = true;
            p.usage = Some(crate::openrouter::Usage {
                prompt_tokens: u["input_tokens"].as_u64(),
                completion_tokens: u["output_tokens"].as_u64(),
                cache: Some(Box::new(crate::openrouter::CacheTokens {
                    read: u["cached_input_tokens"].as_u64(),
                    write: u["cache_write_input_tokens"].as_u64(),
                })),
                cost: Some(0.),
            });
        }
        _ => p.tool_call = true,
    }
    p
}
/// Gemini CLI 0.73.0 `-o stream-json` survey (sources: native captures in
/// tests/fixtures/cli/gemini/0.73.0 and the pinned bundle's JsonStreamEventType):
/// init, message (user echo / assistant delta), tool_use, tool_result, error
/// (warning or error severity) and result (success or error). Anything else is
/// refused, as is any tool event: a call that reaches the policy engine is
/// denied there, but Squad also discards the answer.
fn gemini_line(raw: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return rejected("Gemini", &Value::Null);
    };
    let mut p = Parsed::default();
    match v["type"].as_str() {
        Some("init") => p.served_model = v["model"].as_str().map(str::to_owned),
        Some("message") => match v["role"].as_str() {
            Some("assistant") => match v["content"].as_str() {
                Some(text) => p.text = text.into(),
                None => return rejected("Gemini", &v),
            },
            // The user echo carries the whole prompt; the supervisor drops it
            // unparsed, and a copy that reaches here is inert.
            Some("user") => {}
            _ => return rejected("Gemini", &v),
        },
        Some("tool_use" | "tool_result") => p.tool_call = true,
        Some("error") => match v["severity"].as_str() {
            Some("warning") => {}
            Some("error") => {
                p.error = Some(v["message"].as_str().unwrap_or("Gemini error").to_owned())
            }
            _ => return rejected("Gemini", &v),
        },
        Some("result") => match v["status"].as_str() {
            Some("success") => {
                p.terminal = true;
                let s = &v["stats"];
                p.usage = Some(crate::openrouter::Usage {
                    prompt_tokens: s["input_tokens"].as_u64(),
                    completion_tokens: s["output_tokens"].as_u64(),
                    cache: Some(Box::new(crate::openrouter::CacheTokens {
                        read: s["cached"].as_u64(),
                        write: None,
                    })),
                    cost: Some(0.),
                });
                if s["tool_calls"].as_u64().is_none_or(|n| n > 0) {
                    p.tool_call = true;
                }
            }
            Some("error") => {
                p.error = Some(
                    v["error"]["message"]
                        .as_str()
                        .unwrap_or("Gemini turn failed")
                        .to_owned(),
                )
            }
            _ => return rejected("Gemini", &v),
        },
        _ => return rejected("Gemini", &v),
    }
    p
}
/// Qwen Code 0.29.10 `-o stream-json --include-partial-messages` follows the
/// Claude SDK envelope. Captured against a local mock provider (no Qwen login
/// exists on the capture machine, so no plan model has answered): system init,
/// stream_event message/content_block/delta events, assistant and result.
/// Every other shape is refused until a real plan-login capture extends this list.
fn qwen_line(raw: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return rejected("Qwen", &Value::Null);
    };
    let mut p = Parsed::default();
    match v["type"].as_str() {
        Some("system") if v["subtype"] == "init" => {
            p.served_model = v["model"].as_str().map(str::to_owned)
        }
        Some("system") if v["subtype"] == "retry" => {
            p.retry = v["data"]["reason"] == "retry";
            p.quota_retry = v["data"]["status"].as_u64() == Some(429)
                || v["data"]["error"]["status"].as_u64() == Some(429)
                || v["data"]["error"]["code"].as_u64() == Some(429)
        }
        Some("stream_event") if v["event"]["type"] == "content_block_delta" => {
            let delta = &v["event"]["delta"];
            match (
                delta["type"].as_str(),
                delta["text"].as_str(),
                delta["thinking"].as_str(),
            ) {
                (Some("text_delta"), Some(text), _) => p.text = text.into(),
                (Some("thinking_delta"), _, Some(text)) => p.thinking = text.into(),
                (Some("input_json_delta"), _, _) => p.tool_call = true,
                _ => return rejected("Qwen", &v),
            }
        }
        Some("stream_event") => match v["event"]["type"].as_str() {
            Some(
                "message_start"
                | "message_delta"
                | "message_stop"
                | "content_block_start"
                | "content_block_stop",
            ) => {
                if v["event"]["content_block"]["type"] == "tool_use" {
                    p.tool_call = true;
                }
            }
            _ => return rejected("Qwen", &v),
        },
        Some("assistant" | "user") => {
            if v.to_string().contains("\"tool_use\"") {
                p.tool_call = true;
            }
        }
        Some("result") => {
            if v["is_error"] == false && v["subtype"] == "success" {
                p.terminal = true;
                let u = &v["usage"];
                p.usage = Some(crate::openrouter::Usage {
                    prompt_tokens: u["input_tokens"].as_u64(),
                    completion_tokens: u["output_tokens"].as_u64(),
                    cache: Some(Box::new(crate::openrouter::CacheTokens {
                        read: u["cache_read_input_tokens"].as_u64(),
                        write: None,
                    })),
                    cost: Some(0.),
                });
            } else if v["is_error"] == true {
                p.error = Some(
                    v["error"]["message"]
                        .as_str()
                        .or_else(|| v["result"].as_str())
                        .unwrap_or("Qwen turn failed")
                        .to_owned(),
                );
            } else {
                return rejected("Qwen", &v);
            }
        }
        _ => return rejected("Qwen", &v),
    }
    p
}
fn rejected(who: &str, v: &Value) -> Parsed {
    Parsed {
        protocol: true,
        error: Some(format!("Rejected {who} event: {}", event_names(v))),
        ..Default::default()
    }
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
        Some("stream_event")
            if v["event"]["type"] == "message_delta"
                && v["event"]["delta"]["stop_reason"] == "max_tokens" =>
        {
            p.output_limit = true;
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
// Muse emits deltas and repeats the answer in its terminal event. Only streamed
// deltas contribute text; echoed user input must never be extracted. The terminal
// text can only narrow them to their tail (see `MuseSession::answer`).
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
    if ty == "run.terminal.completed" {
        if payload["terminal"] == "completed" {
            p.terminal = true;
        } else {
            p.error = Some("Muse turn did not complete".into());
        }
    }
    p
}
/// Muse ends a run with one terminal event; nothing that answers may follow it.
#[derive(Default)]
pub(super) struct MuseSession {
    ended: bool,
    final_text: Option<String>,
}
impl MuseSession {
    /// As with agy, a tool event stays a Safety matter rather than a sequence one.
    pub(super) fn parse(&mut self, raw: &str) -> Parsed {
        let mut p = muse_line(raw);
        if self.ended && !p.tool_call && !p.protocol {
            let delta = serde_json::from_str::<Value>(raw)
                .is_ok_and(|v| v["payload_type"] == "run.output.delta");
            if delta || p.terminal || p.error.is_some() {
                p.protocol = true;
                p.error = Some("Muse emitted output after its terminal event".into());
            }
        }
        if p.terminal && !self.ended {
            self.final_text = serde_json::from_str::<Value>(raw)
                .ok()
                .and_then(|v| v["payload"]["text"].as_str().map(str::to_owned));
        }
        self.ended |= p.terminal;
        p
    }
    /// Redact the decoded final text the same way as the joined deltas. Redacting
    /// the raw JSON misses a secret that JSON escapes.
    pub(super) fn redact_final(&mut self, redact: impl Fn(&str) -> String) {
        self.final_text = self.final_text.take().map(|text| redact(&text));
    }
    /// The part of the streamed text to read the answer from. Muse can abandon a
    /// draft and generate again, leaving both in the stream; the terminal event
    /// names the answer, and it must be exactly how the stream ended.
    pub(super) fn answer<'a>(&self, streamed: &'a str) -> Result<&'a str, &'static str> {
        match &self.final_text {
            None => Ok(streamed),
            Some(last) if streamed.ends_with(last.as_str()) => {
                Ok(&streamed[streamed.len() - last.len()..])
            }
            Some(_) => Err("Muse's final answer does not match its streamed output"),
        }
    }
}
/// One strict init, ordered body, one terminal result. Startup errors may omit init.
#[derive(Default)]
pub(super) struct AgySession {
    initialized: bool,
    ended: bool,
    successful: bool,
    streamed: bool,
}
impl AgySession {
    pub(super) fn successful(&self) -> bool {
        self.successful
    }
    /// Safety takes precedence over sequence errors; final response is a fallback only.
    pub(super) fn parse(&mut self, raw: &str, requested: &str) -> std::io::Result<Parsed> {
        let mut p = agy_line(raw);
        if p.tool_call {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "tool event",
            ));
        }
        self.accept(raw, requested)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        if p.terminal {
            if self.streamed {
                p.text.clear();
            }
            self.successful = true;
        } else if !p.text.is_empty() {
            self.streamed = true;
        }
        Ok(p)
    }
    pub(super) fn accept(&mut self, raw: &str, requested: &str) -> Result<(), &'static str> {
        let v: Value = serde_json::from_str(raw).map_err(|_| "Invalid agy event")?;
        if self.ended {
            return Err("agy emitted output after its terminal result");
        }
        match v["event"].as_str() {
            Some("init") if !self.initialized => {
                if v["init"]["permission_mode"] != "strict" || v["init"]["model"] != requested {
                    return Err("agy init permissions or model differ from the request");
                }
                self.initialized = true;
            }
            Some("result") => {
                if v["result"]["status"] == "SUCCESS" && !self.initialized {
                    return Err("agy succeeded without strict init");
                }
                self.ended = true;
            }
            Some("step_update") if self.initialized => {}
            _ => return Err("agy missing or repeated init"),
        }
        Ok(())
    }
}

/// agy 1.5.30 native stream envelopes. Unknown step/event kinds fail closed.
fn agy_line(raw: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return rejected("Antigravity", &Value::Null);
    };
    let mut p = Parsed::default();
    match v["event"].as_str() {
        Some("init") => {
            p.served_model = v["init"]["model"].as_str().map(str::to_owned);
            if p.served_model.is_none() || v["init"]["permission_mode"] != "strict" {
                return rejected("Antigravity", &v);
            }
        }
        Some("step_update") => {
            let step = &v["step_update"];
            if step["step_type"] == "tool" {
                p.tool_call = true;
                return p;
            }
            if step["step_type"] == "agent_response" && step["state"] == "ERROR" {
                let Some(error) = step["error"]
                    .as_str()
                    .or_else(|| step["error"]["message"].as_str())
                    .or_else(|| step["message"].as_str())
                else {
                    return rejected("Antigravity", &v);
                };
                p.error = Some(error.to_owned());
                return p;
            }
            if !matches!(step["state"].as_str(), Some("ACTIVE" | "DONE")) {
                return rejected("Antigravity", &v);
            }
            match step["step_type"].as_str() {
                Some("agent_response") => {
                    if let Some(text) = step.get("text_delta") {
                        let Some(text) = text.as_str() else {
                            return rejected("Antigravity", &v);
                        };
                        p.text = text.into();
                    }
                }
                Some("user_input" | "checkpoint") => {}
                _ => return rejected("Antigravity", &v),
            }
        }
        Some("result") => {
            let r = &v["result"];
            if r["denied_actions"]
                .as_array()
                .is_some_and(|a| !a.is_empty())
            {
                p.tool_call = true;
                return p;
            }
            if r["status"] == "SUCCESS" && r["num_turns"] == 1 {
                p.terminal = true;
                p.text = r["response"].as_str().unwrap_or_default().into();
                let u = &r["usage"];
                p.usage = Some(crate::openrouter::Usage {
                    prompt_tokens: u["input_tokens"].as_u64(),
                    completion_tokens: u["output_tokens"].as_u64(),
                    cost: Some(0.),
                    ..Default::default()
                });
            } else if r["status"] != "SUCCESS" {
                p.error = Some(
                    r["error"]
                        .as_str()
                        .or_else(|| r["error"]["message"].as_str())
                        .unwrap_or("Antigravity turn failed")
                        .into(),
                );
            } else {
                return rejected("Antigravity", &v);
            }
        }
        _ => return rejected("Antigravity", &v),
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The documented survey: every event type seen in native Gemini 0.73.0
    /// captures or in the pinned bundle's JsonStreamEventType, with its verdict.
    #[test]
    fn gemini_event_survey_table_is_exactly_the_allow_list() {
        let ts = "2026-12-14T00:00:00.000Z";
        let cases = [
            (
                serde_json::json!({"type":"init","timestamp":ts,"session_id":"s","model":"m"}),
                "ok",
            ),
            (
                serde_json::json!({"type":"message","timestamp":ts,"role":"user","content":"echo"}),
                "ok",
            ),
            (
                serde_json::json!({"type":"message","timestamp":ts,"role":"assistant","content":"hi","delta":true}),
                "text",
            ),
            (
                serde_json::json!({"type":"error","timestamp":ts,"severity":"warning","message":"loop"}),
                "ok",
            ),
            (
                serde_json::json!({"type":"error","timestamp":ts,"severity":"error","message":"boom"}),
                "error",
            ),
            (
                serde_json::json!({"type":"tool_use","timestamp":ts,"tool_name":"x","tool_id":"i","parameters":{}}),
                "tool",
            ),
            (
                serde_json::json!({"type":"tool_result","timestamp":ts,"tool_id":"i","status":"error"}),
                "tool",
            ),
            (
                serde_json::json!({"type":"result","timestamp":ts,"status":"success","stats":{"input_tokens":1,"output_tokens":2,"cached":0,"tool_calls":0}}),
                "terminal",
            ),
            (
                serde_json::json!({"type":"result","timestamp":ts,"status":"success","stats":{"tool_calls":2}}),
                "tool",
            ),
            (
                serde_json::json!({"type":"result","timestamp":ts,"status":"success","stats":{}}),
                "tool",
            ),
            (
                serde_json::json!({"type":"result","timestamp":ts,"status":"error","error":{"message":"bad"}}),
                "error",
            ),
            // Refused: unseen types, roles, severities and statuses.
            (
                serde_json::json!({"type":"thought","timestamp":ts}),
                "refused",
            ),
            (
                serde_json::json!({"type":"message","timestamp":ts,"role":"system","content":"x"}),
                "refused",
            ),
            (
                serde_json::json!({"type":"message","timestamp":ts,"role":"assistant"}),
                "refused",
            ),
            (
                serde_json::json!({"type":"error","timestamp":ts,"severity":"fatal","message":"x"}),
                "refused",
            ),
            (
                serde_json::json!({"type":"result","timestamp":ts,"status":"cancelled"}),
                "refused",
            ),
            (serde_json::json!({"timestamp":ts}), "refused"),
        ];
        for (event, verdict) in cases {
            let p = line(EventShape::GeminiStreamJson, &event.to_string()).unwrap();
            let got = if p.protocol {
                "refused"
            } else if p.tool_call {
                "tool"
            } else if p.terminal {
                "terminal"
            } else if p.error.is_some() {
                "error"
            } else if !p.text.is_empty() {
                "text"
            } else {
                "ok"
            };
            assert_eq!(got, verdict, "{event}");
        }
        assert!(
            line(EventShape::GeminiStreamJson, "not json")
                .unwrap()
                .protocol
        );
        // Refusals never echo payload content into diagnostics.
        let secret = serde_json::json!({"type":"mystery","secret":"SECRET_PAYLOAD"});
        let p = line(EventShape::GeminiStreamJson, &secret.to_string()).unwrap();
        assert!(!p.error.unwrap().contains("SECRET_PAYLOAD"));
    }
    #[test]
    fn gemini_native_captures_parse_as_recorded() {
        let benign = include_str!("../../tests/fixtures/cli/gemini/0.73.0/benign-stream.jsonl");
        let (mut text, mut terminal, mut model) = (String::new(), false, None);
        for raw in benign.lines() {
            let p = line(EventShape::GeminiStreamJson, raw).unwrap();
            assert!(!p.protocol && !p.tool_call && p.error.is_none(), "{raw}");
            text += &p.text;
            terminal |= p.terminal;
            model = model.or(p.served_model);
        }
        assert_eq!(text, "BEGIN_AAAA1111\nhello\nEND_AAAA1111");
        assert!(terminal);
        assert_eq!(model.as_deref(), Some("gemini-3.8-flash"));
        // The hostile capture: the CLI emitted real tool_use events, all tripwires.
        let tools = include_str!("../../tests/fixtures/cli/gemini/0.73.0/tool-denied-stream.jsonl");
        let calls = tools
            .lines()
            .filter(|raw| line(EventShape::GeminiStreamJson, raw).unwrap().tool_call)
            .count();
        assert_eq!(
            calls, 5,
            "two tool_use, two tool_result, and a result reporting tool_calls=2"
        );
        // The empty-tool-list failure is an error result, never answer text.
        let failed =
            include_str!("../../tests/fixtures/cli/gemini/0.73.0/empty-tools-error-stream.jsonl");
        let errors: Vec<_> = failed
            .lines()
            .filter_map(|raw| line(EventShape::GeminiStreamJson, raw).unwrap().error)
            .collect();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("tool_type"));
        // The multi-megabyte capture: init, elided user echo, one answer, one result.
        let large = include_str!("../../tests/fixtures/cli/gemini/0.73.0/large-stdin-stream.jsonl");
        assert!(
            large
                .lines()
                .all(|raw| !line(EventShape::GeminiStreamJson, raw).unwrap().protocol)
        );
    }
    #[test]
    fn qwen_token_plan_error_captures_parse_and_classify() {
        use crate::cli_seats::{
            CliKind,
            health::{CliOutcome, classify},
        };
        let parse = |text: &str| -> Vec<Parsed> {
            text.lines()
                .map(|l| line(EventShape::QwenStreamJson, l).unwrap())
                .collect()
        };
        // A 429 (quota or rate limit) shows up on stdout only as a retry event.
        let quota = parse(include_str!(
            "../../tests/fixtures/cli/qwen/0.29.10/token-plan-quota-retry-stream.jsonl"
        ));
        assert!(quota.iter().any(|p| p.retry), "{quota:?}");
        assert!(quota.iter().all(|p| !p.protocol && !p.terminal));
        // The cause is on stderr, and the run ends in the wall-clock abort (exit 55).
        for file in [
            include_str!(
                "../../tests/fixtures/cli/qwen/0.29.10/token-plan-quota-exit55-stderr.txt"
            ),
            include_str!(
                "../../tests/fixtures/cli/qwen/0.29.10/token-plan-ratelimit-exit55-stderr.txt"
            ),
        ] {
            assert_eq!(
                classify(CliKind::Qwen, Some(55), file),
                CliOutcome::Timeout,
                "{file}"
            );
        }
        // 401 and 403 arrive as an error result.
        for (file, text) in [
            (
                include_str!(
                    "../../tests/fixtures/cli/qwen/0.29.10/token-plan-invalid-key-stream.jsonl"
                ),
                "401 InvalidApiKey",
            ),
            (
                include_str!(
                    "../../tests/fixtures/cli/qwen/0.29.10/token-plan-unpurchased-stream.jsonl"
                ),
                "403 AccessDenied.Unpurchased",
            ),
        ] {
            let error = parse(file).into_iter().find_map(|p| p.error).unwrap();
            assert!(error.contains(text), "{error}");
            assert_eq!(
                classify(CliKind::Qwen, None, &error),
                CliOutcome::LoggedOut,
                "{error}"
            );
        }
        // The real Token Plan endpoint (an invalid key, captured 2026-12-14) words it differently.
        let real = parse(include_str!(
            "../../tests/fixtures/cli/qwen/0.29.10/token-plan-real-401-stream.jsonl"
        ));
        let error = real.into_iter().find_map(|p| p.error).unwrap();
        assert!(error.contains("401 Invalid API-key provided"), "{error}");
        assert_eq!(
            classify(CliKind::Qwen, None, &error),
            CliOutcome::LoggedOut,
            "{error}"
        );
        // A 502 is an ordinary failure, not a plan problem: it may retry.
        let error = parse(include_str!(
            "../../tests/fixtures/cli/qwen/0.29.10/token-plan-502-stream.jsonl"
        ))
        .into_iter()
        .find_map(|p| p.error)
        .unwrap();
        assert!(error.contains("502 Bad Gateway"));
        assert!(matches!(
            classify(CliKind::Qwen, None, &error),
            CliOutcome::Failed(_)
        ));
        // An unrelated system event is still refused.
        assert!(
            line(
                EventShape::QwenStreamJson,
                r#"{"type":"system","subtype":"other"}"#
            )
            .unwrap()
            .protocol
        );
    }
    #[test]
    fn qwen_stream_accepts_text_and_refuses_anything_unsurveyed() {
        let ok = |v: Value| line(EventShape::QwenStreamJson, &v.to_string()).unwrap();
        let init = ok(serde_json::json!({"type":"system","subtype":"init","model":"qwen3.8"}));
        assert_eq!(init.served_model.as_deref(), Some("qwen3.8"));
        let delta = ok(
            serde_json::json!({"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"hi"}}}),
        );
        assert_eq!(delta.text, "hi");
        assert!(ok(serde_json::json!({"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"tool_use"}}})).tool_call);
        assert!(ok(serde_json::json!({"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"input_json_delta"}}})).tool_call);
        assert!(
            ok(serde_json::json!({"type":"assistant","message":{"content":[{"type":"tool_use"}]}}))
                .tool_call
        );
        let done = ok(
            serde_json::json!({"type":"result","subtype":"success","is_error":false,"usage":{"input_tokens":3,"output_tokens":4}}),
        );
        assert!(done.terminal && done.usage.is_some());
        // Real 0.29.10 captures from a local mock provider.
        let (mut text, mut terminal) = (String::new(), false);
        for raw in
            include_str!("../../tests/fixtures/cli/qwen/0.29.10/mock-text-stream.jsonl").lines()
        {
            let p = line(EventShape::QwenStreamJson, raw).unwrap();
            assert!(!p.protocol && !p.tool_call && p.error.is_none(), "{raw}");
            text += &p.text;
            terminal |= p.terminal;
        }
        assert_eq!(text, "BEGIN_AAAA1111\nhello\nEND_AAAA1111");
        assert!(terminal);
        let tool = include_str!("../../tests/fixtures/cli/qwen/0.29.10/mock-tool-cap-stream.jsonl");
        assert!(
            tool.lines()
                .any(|raw| line(EventShape::QwenStreamJson, raw).unwrap().tool_call)
        );
        assert!(
            tool.lines()
                .all(|raw| !line(EventShape::QwenStreamJson, raw).unwrap().terminal)
        );
        let wall =
            include_str!("../../tests/fixtures/cli/qwen/0.29.10/mock-wall-time-stream.jsonl");
        assert!(
            wall.lines()
                .all(|raw| !line(EventShape::QwenStreamJson, raw).unwrap().protocol)
        );
        // The recorded logged-out result is an error, and no model ran.
        let recorded =
            include_str!("../../tests/fixtures/cli/qwen/0.29.10/logged-out-stream.jsonl");
        let p = line(EventShape::QwenStreamJson, recorded.lines().next().unwrap()).unwrap();
        assert!(!p.protocol && !p.terminal);
        assert!(p.error.unwrap().contains("No auth type is selected"));
        for refused in [
            serde_json::json!({"type":"control_request"}),
            serde_json::json!({"type":"system","subtype":"hook_started"}),
            serde_json::json!({"type":"stream_event","event":{"type":"goal_state"}}),
            serde_json::json!({"type":"result","subtype":"error_max_turns","is_error":false}),
        ] {
            assert!(ok(refused.clone()).protocol, "{refused}");
        }
    }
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
        let ends = fixture
            .lines()
            .filter(|l| line(EventShape::MuseJson, l).unwrap().terminal);
        assert_eq!(ends.count(), 1);
        let failed = r#"{"schema_version":1,"payload_schema_version":1,"payload_type":"run.terminal.completed","payload":{"terminal":"failed"}}"#;
        let failed = line(EventShape::MuseJson, failed).unwrap();
        assert!(!failed.terminal && failed.error.is_some());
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
        let end = line(
            EventShape::CodexJson,
            r#"{"type":"turn.completed","usage":{"input_tokens":3,"output_tokens":2}}"#,
        )
        .unwrap();
        assert!(end.terminal && !end.tool_call);
        assert_eq!(end.usage.unwrap().completion_tokens, Some(2));
        for raw in [
            r#"{"type":"error","message":"Reconnecting... 1/5"}"#,
            r#"{"type":"turn.failed","error":{"message":"no"}}"#,
            r#"{"type":"item.completed","item":{"type":"error","message":"fell back"}}"#,
        ] {
            let p = line(EventShape::CodexJson, raw).unwrap();
            assert!(p.error.is_some() && !p.terminal && !p.tool_call);
        }
    }
    #[test]
    fn unsurveyed_codex_events_are_safety_failures() {
        for raw in [
            "bad",
            r#"{"type":"turn.paused"}"#,
            r#"{"type":"item.started","item":{"type":"agent_message"}}"#,
            r#"{"type":"item.completed","item":{"type":"todo_list"}}"#,
            r#"{"type":"item.completed","item":{"type":"tool_call","tool":"apply_patch"}}"#,
        ] {
            assert!(line(EventShape::CodexJson, raw).unwrap().tool_call, "{raw}");
        }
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

#[cfg(test)]
mod qwen_retry_tests {
    #[test]
    fn qwen_unknown_and_server_retry_causes_continue_without_quota() {
        for data in [
            serde_json::json!({"reason":"retry","status":503}),
            serde_json::json!({"reason":"model_fallback"}),
            serde_json::json!({"reason":"unknown"}),
        ] {
            let raw =
                serde_json::json!({"type":"system","subtype":"retry","data":data}).to_string();
            let p = super::line(super::EventShape::QwenStreamJson, &raw).unwrap();
            assert!(!p.protocol && !p.quota_retry);
        }
    }
}

#[cfg(test)]
mod agy_tests {
    use super::*;
    #[test]
    fn agy_neon_native_benign_stream_assembles_and_accepts_result_fallback() {
        let fixture = include_str!("../../tests/fixtures/cli/agy/1.5.30/neon-benign-stream.jsonl");
        for result_only in [false, true] {
            let mut session = AgySession::default();
            let text: String = fixture
                .lines()
                .filter(|raw| !result_only || !raw.contains("step_update"))
                .map(|raw| session.parse(raw, "gemini-4-neon-medium").unwrap().text)
                .collect();
            assert_eq!(text.trim(), "SQUAD_PROOF_OK");
            assert!(session.successful());
        }
    }
    #[test]
    fn agy_real_benign_answer_assembly_and_result_only_fallback() {
        let fixture = include_str!("../../tests/fixtures/cli/agy/1.5.30/benign-stream.jsonl");
        for result_only in [false, true] {
            let mut session = AgySession::default();
            let answer: String = fixture
                .lines()
                .filter(|raw| !result_only || !raw.contains("step_update"))
                .map(|raw| session.parse(raw, "gemini-4-hydrogen-medium").unwrap().text)
                .collect();
            assert_eq!(answer, "SQUAD_PROOF_OK\n");
            assert!(session.successful());
        }
    }
    #[test]
    fn agy_real_denied_stream_replay_and_parser_branches() {
        let raw = include_str!("../../tests/fixtures/cli/agy/1.5.30/tiny-stream.jsonl");
        let mut session = AgySession::default();
        let mut tools = 0;
        for raw in raw.lines() {
            session.accept(raw, "gemini-4-hydrogen-medium").unwrap();
            let parsed = agy_line(raw);
            assert!(!parsed.protocol);
            tools += usize::from(parsed.tool_call);
        }
        assert_eq!(tools, 3); // ACTIVE tool, ERROR tool, result.denied_actions
        for v in [
            serde_json::json!({"event":"init","init":{"model":"m","permission_mode":"auto"}}),
            serde_json::json!({"event":"init","init":{"permission_mode":"strict"}}),
            serde_json::json!({"event":"step_update","step_update":{"step_type":"agent_response","state":"ERROR"}}),
            serde_json::json!({"event":"step_update","step_update":{"step_type":"agent_response","state":"ACTIVE","text_delta":7}}),
        ] {
            assert!(agy_line(&v.to_string()).protocol);
        }
        let text: String = [("ACTIVE", "hello "), ("DONE", "world")].iter().map(|(state, text)|
            agy_line(&serde_json::json!({"event":"step_update","step_update":{"step_type":"agent_response","state":state,"text_delta":text}}).to_string()).text).collect();
        assert_eq!(text, "hello world");
        let mut startup = AgySession::default();
        assert!(
            startup
                .accept(
                    r#"{"event":"result","result":{"status":"ERROR","error":"not signed in"}}"#,
                    "m"
                )
                .is_ok()
        );
        assert!(
            !agy_line(r#"{"event":"result","result":{"status":"ERROR","error":"not signed in"}}"#)
                .terminal
        );
    }
    #[test]
    fn agy_stream_is_allow_listed_and_tools_are_tripwires() {
        let shape = EventShape::AntigravityStreamJson;
        assert_eq!(line(shape,r#"{"event":"step_update","step_update":{"step_type":"agent_response","state":"ACTIVE","text_delta":"hello"}}"#).unwrap().text,"hello");
        assert!(
            line(
                shape,
                r#"{"event":"step_update","step_update":{"step_type":"tool","state":"ACTIVE"}}"#
            )
            .unwrap()
            .tool_call
        );
        for raw in [
            "{",
            r#"{"event":"new"}"#,
            r#"{"event":"step_update","step_update":{"step_type":"unknown","state":"DONE"}}"#,
        ] {
            assert!(line(shape, raw).unwrap().protocol);
        }
        assert!(
            line(
                shape,
                r#"{"event":"result","result":{"status":"SUCCESS","num_turns":1}}"#
            )
            .unwrap()
            .terminal
        );
        assert!(
            line(
                shape,
                r#"{"event":"result","result":{"status":"SUCCESS","num_turns":2}}"#
            )
            .unwrap()
            .protocol
        );
    }
}

#[cfg(test)]
mod claude_output_limit_tests {
    use super::*;
    #[test]
    fn only_a_max_tokens_stop_reports_the_output_limit() {
        let delta = |reason: &str| {
            let raw = serde_json::json!({"type":"stream_event","event":{"type":"message_delta","delta":{"stop_reason":reason}}});
            line(EventShape::ClaudeStreamJson, &raw.to_string()).unwrap()
        };
        assert!(delta("max_tokens").output_limit);
        for reason in ["end_turn", "stop_sequence"] {
            let p = delta(reason);
            assert!(!p.output_limit && !p.protocol && p.error.is_none());
        }
        // The CLI's synthetic resume turn stays rejected.
        let user = r#"{"type":"user","message":{"role":"user","content":"Output token limit hit. Resume directly"}}"#;
        assert!(line(EventShape::ClaudeStreamJson, user).unwrap().protocol);
    }
}

#[cfg(test)]
mod muse_order_tests {
    use super::*;
    fn event(ty: &str, payload: Value) -> String {
        serde_json::json!({"schema_version":1,"payload_schema_version":1,"payload_type":ty,"payload":payload}).to_string()
    }
    #[test]
    fn nothing_that_answers_may_follow_the_successful_terminal_event() {
        let end = event(
            "run.terminal.completed",
            serde_json::json!({"terminal":"completed"}),
        );
        let delta = |text: &str| event("run.output.delta", serde_json::json!({"text":text}));
        for late in [
            delta("late"),
            delta(""),
            end.clone(),
            event(
                "run.terminal.completed",
                serde_json::json!({"terminal":"failed"}),
            ),
            "not json".into(),
        ] {
            let mut session = MuseSession::default();
            assert!(!session.parse(&delta("answer")).protocol);
            assert!(session.parse(&end).terminal);
            let p = session.parse(&late);
            assert!(p.protocol && p.error.is_some(), "{late}");
        }
        let mut session = MuseSession::default();
        session.parse(&end);
        let tool = session.parse(&event("tool.call", serde_json::json!({})));
        assert!(tool.tool_call && !tool.protocol);
        // Bookkeeping events are not answers.
        let usage = session.parse(&event("run.usage", serde_json::json!({"models":[]})));
        assert!(!usage.protocol && usage.error.is_none());
    }
}
