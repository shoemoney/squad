//! Last outbound protocol-message boundary, shared by stdio and HTTP.
use super::backend::Backend;
use rmcp::{
    RoleServer,
    model::{ClientJsonRpcMessage, ServerJsonRpcMessage},
    transport::Transport,
};
use std::sync::Arc;

pub(super) const MAX_WIRE_BYTES: usize = 128 * 1024;
fn filter(message: ServerJsonRpcMessage, backend: &Backend) -> Option<ServerJsonRpcMessage> {
    let value = filter_value(
        serde_json::to_value(message).expect("protocol serializes"),
        backend,
    );
    if value.is_null() {
        return None;
    }
    let message = serde_json::from_value(value).unwrap_or_else(|_| {
        let error = serde_json::json!({"jsonrpc":"2.0","id":null,"error":{
            "code":-32603,"message":"Cannot encode scrubbed protocol response"
        }});
        serde_json::from_value(error).expect("constant protocol error")
    });
    Some(message)
}

fn filter_value(mut value: serde_json::Value, backend: &Backend) -> serde_json::Value {
    use serde_json::json;
    backend.scrub_wire_value(&mut value);
    // Reserve space for stdio newline and HTTP SSE framing, and include the
    // complete RPC ID, task envelope, errors and notification metadata.
    if serde_json::to_vec(&value).expect("JSON serializes").len() <= MAX_WIRE_BYTES - 4096 {
        return value;
    }
    if value.pointer("/result/isError") == Some(&json!(true))
        && value
            .pointer("/result/content")
            .is_some_and(serde_json::Value::is_array)
        && value
            .get("id")
            .is_some_and(|id| id.to_string().len() <= 512)
    {
        let diagnostic = json!({"code":"WIRE_MESSAGE_TOO_LARGE",
            "message":"Tool error exceeded the outbound message limit; diagnostic text omitted.",
            "fix":"Use documented argument types and sizes. Read retained results rather than repeating generation."});
        let mut result = json!({"isError":true,"content":[{"type":"text","text":diagnostic.to_string()}],"structuredContent":diagnostic});
        if value.pointer("/result/resultType") == Some(&json!("complete")) {
            result["resultType"] = json!("complete");
        }
        return json!({"jsonrpc":"2.0","id":value["id"],"result":result});
    }
    let error = json!({"code":-32600,"message":"WIRE_MESSAGE_TOO_LARGE: protocol envelope exceeds the outbound limit. Use shorter request IDs/progress metadata. Recover saved results by run/task ID or server report; do not repeat generation to read a result."});
    if value.get("id").is_some() {
        let id = value
            .get("id")
            .filter(|id| id.to_string().len() <= 512)
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        json!({"jsonrpc":"2.0","id":id,"error":error})
    } else {
        // A notification has no response ID. Suppress oversized metadata rather
        // than invent a logging notification/capability or send an unsolicited error.
        serde_json::Value::Null
    }
}

// Inspect only the retained prefix. Returning early from a visitor leaves the
// truncated remainder unparsed; the small already-decoded ID is still usable.
pub(super) fn oversized_bytes(prefix: &[u8]) -> Vec<u8> {
    use serde::Deserializer;
    use serde::de::{MapAccess, Visitor};
    struct Header {
        id: Option<serde_json::Value>,
        tool: bool,
    }
    struct Inspect<'a>(&'a mut Header);
    impl<'de> Visitor<'de> for Inspect<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("RPC header")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
            while let Some(key) = map.next_key::<String>()? {
                match key.as_str() {
                    "id" => {
                        // Preserve the fact that this is a response even when
                        // the retained prefix ends inside its oversized ID.
                        self.0.id = Some(serde_json::Value::Null);
                        self.0.id = Some(map.next_value()?);
                    }
                    "result" => {
                        self.0.tool = true;
                        return Ok(());
                    }
                    "method" => return Ok(()),
                    _ => {
                        map.next_value::<serde::de::IgnoredAny>()?;
                    }
                }
            }
            Ok(())
        }
    }
    let mut header = Header {
        id: None,
        tool: false,
    };
    let _ = serde_json::Deserializer::from_slice(prefix).deserialize_map(Inspect(&mut header));
    let Some(id) = header.id else {
        return Vec::new();
    };
    let id = if id.to_string().len() <= 512 {
        id
    } else {
        serde_json::Value::Null
    };
    let diagnostic = serde_json::json!({"code":"WIRE_MESSAGE_TOO_LARGE","message":"WIRE_MESSAGE_TOO_LARGE: outbound frame exceeded the buffering limit; use shorter arguments or read retained chunks. Do not repeat generation to recover results."});
    let value = if header.tool {
        serde_json::json!({"jsonrpc":"2.0","id":id,"result":{"isError":true,"content":[{"type":"text","text":diagnostic.to_string()}],"structuredContent":diagnostic}})
    } else {
        serde_json::json!({"jsonrpc":"2.0","id":id,"error":{"code":-32600,"message":diagnostic["message"]}})
    };
    serde_json::to_vec(&value).expect("constant response serializes")
}

pub(super) fn json_bytes(bytes: &[u8], backend: &Backend) -> Vec<u8> {
    match serde_json::from_slice(bytes) {
        Ok(value) => {
            let value = filter_value(value, backend);
            if value.is_null() {
                Vec::new()
            } else {
                serde_json::to_vec(&value).expect("JSON serializes")
            }
        }
        Err(_) => {
            let text = backend.scrub_wire_text(&String::from_utf8_lossy(bytes));
            if text.len() <= MAX_WIRE_BYTES - 4096 {
                text.into_bytes()
            } else {
                b"WIRE_MESSAGE_TOO_LARGE".to_vec()
            }
        }
    }
}

pub(super) fn sse_bytes(bytes: &[u8], backend: &Backend) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes);
    let mut prefix = String::new();
    let mut data = String::new();
    for line in text.lines() {
        if let Some(line) = line.strip_prefix("data:") {
            data.push_str(line.trim_start());
        } else if !line.is_empty() && prefix.len() + line.len() < 1024 {
            prefix.push_str(&backend.scrub_wire_text(line));
            prefix.push('\n');
        }
    }
    if data.is_empty() {
        return format!("{prefix}\n").into_bytes();
    }
    let data = json_bytes(data.as_bytes(), backend);
    if data.is_empty() {
        return Vec::new();
    }
    [prefix.as_bytes(), b"data: ", &data, b"\n\n"].concat()
}

pub(super) struct Guard<T> {
    pub inner: T,
    pub backend: Arc<Backend>,
}
impl<T: Transport<RoleServer>> Transport<RoleServer> for Guard<T> {
    type Error = T::Error;
    fn send(
        &mut self,
        message: ServerJsonRpcMessage,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        let send = filter(message, &self.backend).map(|message| self.inner.send(message));
        async move {
            match send {
                Some(send) => send.await,
                None => Ok(()),
            }
        }
    }
    async fn receive(&mut self) -> Option<ClientJsonRpcMessage> {
        self.inner.receive().await
    }
    async fn close(&mut self) -> Result<(), Self::Error> {
        self.inner.close().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn oversized_rpc_id_gets_a_bounded_error_even_when_its_prefix_is_incomplete() {
        let prefix = format!(r#"{{"jsonrpc":"2.0","id":"{}"#, "x".repeat(MAX_WIRE_BYTES));
        let bytes = oversized_bytes(prefix.as_bytes());
        let response: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(response["id"], serde_json::Value::Null);
        assert_eq!(response["error"]["code"], -32600);
        assert!(
            response["error"]["message"]
                .as_str()
                .unwrap()
                .contains("WIRE_MESSAGE_TOO_LARGE")
        );
        assert!(bytes.len() < MAX_WIRE_BYTES);
    }
    #[test]
    fn oversized_notifications_are_suppressed_without_a_new_capability() {
        let backend = Backend::new(Err("fixture".into()), false);
        let value = json!({"jsonrpc":"2.0","method":"notifications/progress","params":{"progressToken":"x".repeat(MAX_WIRE_BYTES),"progress":1}});
        assert!(filter(serde_json::from_value(value.clone()).unwrap(), &backend).is_none());
        let event = format!("data: {}\n\n", value);
        assert!(sse_bytes(event.as_bytes(), &backend).is_empty());
    }
    #[test]
    fn final_protocol_cap_includes_task_payload_and_rpc_id() {
        let backend = Backend::new(Err("fixture configuration".into()), false);
        for value in [
            json!({"jsonrpc":"2.0","id":"x".repeat(MAX_WIRE_BYTES),"result":{}}),
            json!({"jsonrpc":"2.0","id":7,"result":{"resultType":"complete","taskId":"fixture-task","status":"completed","createdAt":"2030-01-01T00:00:00Z","lastUpdatedAt":"2030-01-01T00:00:00Z","ttlMs":null,"result":{"content":[{"type":"text","text":"x".repeat(MAX_WIRE_BYTES)}],"isError":false}}}),
        ] {
            let task = value.pointer("/result/taskId").is_some();
            let message = serde_json::from_value(value).unwrap();
            let original = serde_json::to_value(&message).unwrap();
            assert!(serde_json::to_vec(&original).unwrap().len() >= MAX_WIRE_BYTES);
            if task {
                assert_eq!(original["result"]["taskId"], "fixture-task");
            }
            assert!(
                serde_json::to_vec(&filter(message, &backend))
                    .unwrap()
                    .len()
                    < MAX_WIRE_BYTES
            );
        }
    }
    #[test]
    fn final_protocol_boundary_scrubs_and_bounds_sdk_errors_and_envelopes() {
        let root = tempfile::tempdir().unwrap();
        let key = format!("sk-or-v1-{}", "e".repeat(64));
        let config = squad_protocol::SquadConfig::load_with_env(
            &squad_protocol::config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &std::collections::BTreeMap::from([("OPENROUTER_API_KEY".into(), key.clone())]),
        )
        .unwrap();
        let backend = Backend::new(Ok(config), false);
        for value in [
            json!({"jsonrpc":"2.0","id":key,"result":{"content":[{"type":"text","text":format!("Invalid offset: {key}")}],"isError":true}}),
            json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"x".repeat(MAX_WIRE_BYTES)}],"isError":true}}),
            json!({"jsonrpc":"2.0","method":"notifications/progress","params":{"progressToken":key,"progress":1}}),
            json!({"jsonrpc":"2.0","id":"x".repeat(MAX_WIRE_BYTES),"error":{"code":-32602,"message":"Invalid arguments"}}),
            json!({"jsonrpc":"2.0","id":7,"result":{"resultType":"complete","taskId":"fixture-task","status":"completed","createdAt":"2030-01-01T00:00:00Z","lastUpdatedAt":"2030-01-01T00:00:00Z","ttlMs":null,"result":{"content":[{"type":"text","text":"x".repeat(MAX_WIRE_BYTES)}],"isError":false}}}),
        ] {
            let message: ServerJsonRpcMessage = serde_json::from_value(value).unwrap();
            let encoded = serde_json::to_string(&filter(message, &backend)).unwrap();
            assert!(!encoded.contains(&key));
            assert!(encoded.len() < MAX_WIRE_BYTES);
        }
    }
}
