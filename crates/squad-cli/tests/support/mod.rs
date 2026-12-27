//! A fake OpenRouter on loopback: a model list with prices, and streaming chat replies.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

pub const NAMES: [&str; 13] = [
    "Product summary",
    "Decisions made",
    "Scope",
    "Users and key scenarios",
    "Functional requirements",
    "Non-functional requirements",
    "Technical design",
    "Phases and milestones",
    "Definition of done",
    "Testing plan",
    "Release and operations",
    "Risks",
    "Ready-to-code checklist",
];

/// A PRD with all 13 sections, padded to roughly `words` words.
pub fn full_prd(title: &str, words: usize) -> String {
    let mut text = format!("# {title}\n\n");
    for (i, name) in NAMES.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n", i + 1));
        text.push_str(&format!("{title} section {} body. ", i + 1));
        text.push_str(&"word ".repeat(words / 13));
        text.push_str("\n\n");
    }
    text
}

/// The same PRD without sections 12 and 13.
pub fn short_prd(title: &str, words: usize) -> String {
    let full = full_prd(title, words);
    full.split("## 12.").next().unwrap().to_owned()
}

#[derive(Clone, Debug)]
pub enum Reply {
    /// Stream this text, then finish.
    Text(String),
    /// Answer with this HTTP status and an error body.
    Status(u16),
    /// Stream this text, then say nothing more and keep the connection open.
    Stall(String),
    /// Send part of an answer and drop the connection.
    Cut(String),
    /// Stream this reasoning first, then this text, then finish.
    Thinking(String, String),
    /// Stream a little text, then an OpenRouter error object in the middle of the stream.
    MidError(String, Value),
    /// Answer with this HTTP status and this error body.
    Http(u16, Value),
    /// Answer with this HTTP status, error body and a `Retry-After` of this many seconds.
    HttpAfter(u16, Value, u64),
    /// The first `n` requests get the first reply, every later one the second.
    FailThen(Box<Reply>, usize, Box<Reply>),
}

pub struct Behavior {
    pub reply: Reply,
    pub delay_ms: u64,
    pub cost: Option<f64>,
    pub hits: usize,
}

/// An answer chosen by what the prompt says, ahead of the per-model behaviour.
pub struct Rule {
    pub model: Option<String>,
    pub marker: String,
    pub behavior: Behavior,
}

#[derive(Default)]
struct State {
    bodies: Mutex<Vec<Value>>,
    behaviors: Mutex<HashMap<String, Behavior>>,
    repair: Mutex<Option<Reply>>,
    rules: Mutex<Vec<Rule>>,
    in_flight: AtomicUsize,
    peak: AtomicUsize,
    listing: Mutex<Value>,
    listed: AtomicUsize,
}

pub struct OfflineServer {
    pub base_url: String,
    state: Arc<State>,
}

pub fn price_entry(id: &str, prompt: &str, completion: &str) -> Value {
    json!({
        "id": id, "context_length": 1_000_000,
        "pricing": {"prompt": prompt, "completion": completion},
        "top_provider": {"context_length": 1_000_000, "max_completion_tokens": 128000},
        "supported_parameters": ["max_tokens", "reasoning"],
    })
}

impl OfflineServer {
    /// Serve a listing that prices every id at $1/M in and $4/M out.
    pub async fn start(ids: &[&str]) -> Self {
        let state = Arc::new(State::default());
        *state.listing.lock().unwrap() = json!({
            "data": ids.iter().map(|id| price_entry(id, "0.000001", "0.000004")).collect::<Vec<_>>()
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = state.clone();
        tokio::spawn(async move {
            loop {
                let Ok((socket, _)) = listener.accept().await else {
                    break;
                };
                let state = shared.clone();
                tokio::spawn(async move { serve(socket, state).await });
            }
        });
        Self {
            base_url: format!("http://127.0.0.1:{port}/api/v1/"),
            state,
        }
    }
    pub fn set_listing(&self, listing: Value) {
        *self.state.listing.lock().unwrap() = listing;
    }
    /// How often the model listing was read: once for every pricing session.
    pub fn listing_requests(&self) -> usize {
        self.state.listed.load(std::sync::atomic::Ordering::SeqCst)
    }
    pub fn behave(&self, model: &str, reply: Reply, delay_ms: u64, cost: Option<f64>) {
        self.state.behaviors.lock().unwrap().insert(
            model.to_owned(),
            Behavior {
                reply,
                delay_ms,
                cost,
                hits: 0,
            },
        );
    }
    /// Answer any request (to `model`, or any model) whose user message contains `marker`.
    pub fn answer_when(&self, model: Option<&str>, marker: &str, reply: Reply, cost: Option<f64>) {
        self.state.rules.lock().unwrap().push(Rule {
            model: model.map(str::to_owned),
            marker: marker.to_owned(),
            behavior: Behavior {
                reply,
                delay_ms: 0,
                cost,
                hits: 0,
            },
        });
    }
    /// What a format-repair call (to any model) answers.
    pub fn repair_with(&self, reply: Reply) {
        *self.state.repair.lock().unwrap() = Some(reply);
    }
    pub fn chat_bodies(&self) -> Vec<Value> {
        self.state.bodies.lock().unwrap().clone()
    }
    pub fn chat_requests(&self, model: &str) -> usize {
        self.chat_bodies()
            .iter()
            .filter(|b| b["model"] == model)
            .count()
    }
    pub fn peak_concurrency(&self) -> usize {
        self.state.peak.load(Ordering::SeqCst)
    }
}

async fn serve(mut socket: tokio::net::TcpStream, state: Arc<State>) {
    let mut data = Vec::new();
    let mut chunk = [0u8; 8192];
    let (head_end, length) = loop {
        let Ok(n) = socket.read(&mut chunk).await else {
            return;
        };
        if n == 0 {
            return;
        }
        data.extend_from_slice(&chunk[..n]);
        if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&data[..pos]).to_lowercase();
            let length = head
                .lines()
                .find_map(|l| {
                    l.strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            break (pos + 4, length);
        }
    };
    while data.len() < head_end + length {
        let Ok(n) = socket.read(&mut chunk).await else {
            return;
        };
        if n == 0 {
            break;
        }
        data.extend_from_slice(&chunk[..n]);
    }
    let head = String::from_utf8_lossy(&data[..head_end]).to_string();
    let first = head.lines().next().unwrap_or("").to_owned();
    if first.starts_with("GET") && first.contains("/models") {
        state
            .listed
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let body = state.listing.lock().unwrap().to_string();
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(reply.as_bytes()).await;
        return;
    }
    let body: Value =
        serde_json::from_slice(&data[head_end..head_end + length]).unwrap_or(Value::Null);
    let model = body["model"].as_str().unwrap_or("").to_owned();
    let user = body["messages"]
        .as_array()
        .and_then(|m| m.last())
        .map(|m| match &m["content"] {
            Value::String(text) => text.clone(),
            // Screenshots make the user message a list of parts: match on its text parts.
            Value::Array(parts) => parts
                .iter()
                .filter_map(|p| p["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        })
        .unwrap_or_default();
    state.bodies.lock().unwrap().push(body);
    let now = state.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
    state.peak.fetch_max(now, Ordering::SeqCst);
    let ruled = {
        let mut rules = state.rules.lock().unwrap();
        rules
            .iter_mut()
            .find(|r| user.contains(&r.marker) && r.model.as_deref().is_none_or(|m| m == model))
            .map(|r| {
                let hit = r.behavior.hits;
                r.behavior.hits += 1;
                (
                    resolve(&r.behavior.reply, hit),
                    r.behavior.delay_ms,
                    r.behavior.cost,
                )
            })
    };
    let (reply, delay, cost) = if let Some(ruled) = ruled {
        ruled
    } else if user.starts_with("The PRD below must use exactly") {
        let reply = state
            .repair
            .lock()
            .unwrap()
            .clone()
            .unwrap_or(Reply::Text(full_prd("Repaired", 130)));
        (reply, 0, Some(0.0001))
    } else {
        match state.behaviors.lock().unwrap().get_mut(&model) {
            Some(b) => {
                let hit = b.hits;
                b.hits += 1;
                (resolve(&b.reply, hit), b.delay_ms, b.cost)
            }
            None => (Reply::Text(full_prd(&model, 260)), 0, Some(0.01)),
        }
    };
    if delay > 0 {
        tokio::time::sleep(Duration::from_millis(delay)).await;
    }
    let cut = matches!(reply, Reply::Cut(_));
    let reply_after = match &reply {
        Reply::HttpAfter(_, _, secs) => Some(*secs),
        _ => None,
    };
    match reply {
        Reply::FailThen(..) => unreachable!("resolved above"),
        Reply::Http(code, error) | Reply::HttpAfter(code, error, _) => {
            let body = json!({ "error": error }).to_string();
            let after = match &reply_after {
                Some(secs) => format!("retry-after: {secs}\r\n"),
                None => String::new(),
            };
            let reply = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\n{after}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(reply.as_bytes()).await;
        }
        Reply::Thinking(reasoning, text) => {
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = socket.write_all(head.as_bytes()).await;
            let event = |v: Value| format!("data: {v}\n\n");
            let mut out = String::new();
            for part in reasoning.split_inclusive(' ') {
                out.push_str(&event(json!({"choices":[{"delta":{"reasoning":part}}]})));
            }
            out.push_str(&event(json!({"choices":[{"delta":{"content":text}}]})));
            let _ = socket.write_all(out.as_bytes()).await;
            let _ = reply_tail(&mut socket, cost).await;
        }
        Reply::MidError(text, error) => {
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = socket.write_all(head.as_bytes()).await;
            let out = format!(
                "data: {}\n\ndata: {}\n\n",
                json!({"choices":[{"delta":{"content":text}}]}),
                json!({"error": error})
            );
            let _ = socket.write_all(out.as_bytes()).await;
        }
        Reply::Stall(text) => {
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let out = format!(
                "{head}data: {}\n\n",
                json!({"choices":[{"delta":{"content":text}}]})
            );
            let _ = socket.write_all(out.as_bytes()).await;
            tokio::time::sleep(Duration::from_secs(600)).await;
        }
        Reply::Status(code) => {
            let body = json!({"error":{"message":"fixture failure"}}).to_string();
            let reply = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(reply.as_bytes()).await;
        }
        Reply::Text(text) | Reply::Cut(text) => {
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = socket.write_all(head.as_bytes()).await;
            let event = |v: Value| format!("data: {v}\n\n");
            let mut out = String::from(": OPENROUTER PROCESSING\n\n");
            let mid = text.len() / 2;
            let mid = (0..=mid)
                .rev()
                .find(|i| text.is_char_boundary(*i))
                .unwrap_or(0);
            out.push_str(&event(
                json!({"model":"vendor/served","choices":[{"delta":{"content":&text[..mid]}}]}),
            ));
            out.push_str(&event(
                json!({"choices":[{"delta":{"content":&text[mid..]}}]}),
            ));
            let _ = socket.write_all(out.as_bytes()).await;
            if !cut {
                let _ = reply_tail(&mut socket, cost).await;
            }
        }
    }
    state.in_flight.fetch_sub(1, Ordering::SeqCst);
}
fn resolve(reply: &Reply, hit: usize) -> Reply {
    match reply {
        Reply::FailThen(first, n, then) => resolve(if hit < *n { first } else { then }, hit),
        other => other.clone(),
    }
}
async fn reply_tail(socket: &mut tokio::net::TcpStream, cost: Option<f64>) -> std::io::Result<()> {
    let mut usage = json!({"prompt_tokens": 100, "completion_tokens": 200});
    if let Some(c) = cost {
        usage["cost"] = json!(c);
    }
    let tail = format!(
        "data: {}\n\ndata: [DONE]\n\n",
        json!({"choices":[{"delta":{},"finish_reason":"stop"}],"usage":usage})
    );
    socket.write_all(tail.as_bytes()).await
}

pub fn temp_cwd() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    (dir, path)
}

/// Golden files captured with the same offline harness against unmodified main.
pub fn golden(name: &str, value: serde_json::Value) {
    let actual = serde_json::to_string_pretty(&value).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("tests/fixtures/golden/{name}.json"));
    assert_eq!(actual, std::fs::read_to_string(path).unwrap(), "{name}");
}
