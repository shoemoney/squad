#![allow(dead_code)]
#[path = "committed_progress.rs"]
mod committed_progress;
#[path = "../../../squad-agents/tests/support/fake_openrouter.rs"]
pub mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
pub const KEY: &str = "M6-SENTINEL-CREDENTIAL-NEVER-PERSIST";
pub struct Fixture {
    pub dir: tempfile::TempDir,
    pub config: SquadConfig,
    pub fake: FakeOpenRouter,
}
impl Fixture {
    pub async fn new() -> Self {
        Self::with_roster(2).await
    }
    pub async fn with_roster(count: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().join("data")),
            working_dir: dir.path().into(),
            config_dir: None,
            default_data_dir: dir.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), KEY.into())]),
        )
        .unwrap();
        config.agents = (0..count)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.ping.enabled = false;
        config.judge.model = "fixture/judge".into();
        config.budget.debate_confirm_usd = 10.;
        let fake = FakeOpenRouter::start().await;
        fake.catalog(test_catalog(&config, "0.000001", "0.000002"))
            .await;
        Self { dir, config, fake }
    }
    pub async fn replace_catalog(&self, prompt: &str, completion: &str) {
        self.fake.server.reset().await;
        self.fake
            .catalog(test_catalog(&self.config, prompt, completion))
            .await;
    }
    pub async fn open(&self, mode: OpenMode) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            mode,
            OpenRouterClient::new(&self.fake.base_url(), KEY).unwrap(),
        )
        .await
        .unwrap()
    }
    pub fn request(&self, text: &str) -> Request {
        let context = parser::ParseContext {
            roster: self.config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        let meta = parser::SubmissionMeta::default();
        Request::from_parsed(
            EventId::new(),
            parse(text, &meta, &context).unwrap(),
            &meta,
            false,
        )
        .unwrap()
    }
    pub fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    pub fn assert_daily_projection(&self, state: &squad_core::RoomState) {
        let (spent, held, unknown): (i64, i64, u32) = self.db().query_row(
            "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily WHERE day=?",
            [&state.daily_spend.day],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).unwrap();
        assert_eq!(state.daily_spend.spent_usd, spent as f64 / 1e6);
        assert_eq!(state.daily_spend.reserved_usd, held as f64 / 1e6);
        assert_eq!(state.daily_spend.unknown_calls, u64::from(unknown));
    }
    pub fn scalar(&self, sql: &str) -> i64 {
        self.db().query_row(sql, [], |r| r.get(0)).unwrap()
    }
    pub async fn wait(&self, condition: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(15),
            "m6_room.rs::wait committed progress",
            condition,
            || {},
            Duration::from_millis(10),
        )
        .await
        .expect("M6 condition timed out");
    }
    pub async fn finals(&self, count: i64) {
        self.wait(|| {
            self.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'") == count
        })
        .await;
    }
}

fn test_catalog(config: &SquadConfig, prompt: &str, completion: &str) -> serde_json::Value {
    let data = config
        .agents
        .iter()
        .map(|a| &a.model)
        .chain([&config.judge.model])
        .map(|id| {
            serde_json::json!({
                "id":id,
                "context_length":1000000,
                "top_provider":{"max_completion_tokens":65536},
                "supported_parameters":["reasoning","response_format","structured_outputs"],
                "pricing":{"prompt":prompt,"completion":completion}
            })
        })
        .collect::<Vec<_>>();
    serde_json::json!({"data":data})
}

// First chat response supplies a durable ID but holds the connection open.
// Catalog and reconciliation use the existing fake provider.
pub struct InFlightReply {
    address: std::net::SocketAddr,
    posts: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl InFlightReply {
    pub async fn start(f: &Fixture, generation_id: &str) -> Self {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::{TcpListener, TcpStream},
            task::JoinSet,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let upstream = f.fake.server.address().to_owned();
        let posts = Arc::new(AtomicUsize::new(0));
        let count = posts.clone();
        let chunk = event(serde_json::json!({
            "id": generation_id,
            "model": "fixture/member0",
            "choices":[{"index":0,"delta":{"content":"partial"},"finish_reason":null}]
        }));
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    result = listener.accept() => {
                        let (mut socket, _) = result.unwrap();
                        let chunk = chunk.clone();
                        let count = count.clone();
                        connections.spawn(async move {
                            let mut bytes = Vec::new();
                            let boundary = loop {
                                let mut buffer = [0; 4096];
                                let read = socket.read(&mut buffer).await?;
                                if read == 0 {
                                    return Ok::<_, std::io::Error>(());
                                }
                                bytes.extend_from_slice(&buffer[..read]);
                                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                                    let headers = String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
                                    let len = headers.lines().find_map(|line| {
                                        line.strip_prefix("content-length:").and_then(|size|size.trim().parse::<usize>().ok())
                                    }).unwrap_or(0);
                                    if bytes.len() >= end + 4 + len {
                                        break end;
                                    }
                                }
                            };
                            if bytes.starts_with(b"POST /api/v1/chat/completions ") {
                                if count.fetch_add(1, Ordering::SeqCst) == 0 {
                                    let response = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{chunk}\r\n",
                                        chunk.len()
                                    );
                                    socket.write_all(response.as_bytes()).await?;
                                    // A pipe close from shutdown, never a provider EOF, ends the fixture.
                                    _ = socket.read_u8().await;
                                } else {
                                    socket.write_all(b"HTTP/1.1 500 Unexpected Replay\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
                                }
                                return Ok(());
                            }
                            let mut output = TcpStream::connect(upstream).await?;
                            output.write_all(&bytes[..boundary]).await?;
                            output.write_all(b"\r\nConnection: close\r\n\r\n").await?;
                            output.write_all(&bytes[boundary + 4..]).await?;
                            tokio::io::copy(&mut output, &mut socket).await?;
                            Ok(())
                        });
                    }
                    done = connections.join_next(), if !connections.is_empty() => { _ = done; }
                }
            }
        });
        Self {
            address,
            posts,
            task,
        }
    }

    pub async fn open(&self, f: &Fixture, mode: OpenMode) -> squad_core::room::RoomHandle {
        squad_core::room::RoomHandle::open_with_client(
            f.config.clone(),
            "main",
            mode,
            squad_agents::openrouter::OpenRouterClient::new(
                &format!("http://{}/api/v1/", self.address),
                KEY,
            )
            .unwrap(),
        )
        .await
        .unwrap()
    }

    pub fn count(&self) -> usize {
        self.posts.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Drop for InFlightReply {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Interrupt only after the original physical identity is committed while its
/// stream is still sending. Reopen the same room without releasing provider EOF.
pub async fn reopen_with_interrupted_reply(
    f: &Fixture,
    generation: &str,
    input: &str,
) -> (InFlightReply, RoomHandle) {
    let provider = InFlightReply::start(f, generation).await;
    let room = provider.open(f, OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(f.request(input)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.db().query_row(
        "SELECT COUNT(*) FROM admission_starts WHERE provider_request_id=? AND state='sending' AND sent_at IS NOT NULL",
        [generation], |row| row.get::<_,i64>(0),
    ).unwrap() == 1).await;
    assert_eq!(provider.count(), 1);
    room.shutdown().await.unwrap();
    drop(room);
    let room = provider.open(f, OpenMode::Interactive).await;
    f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed' AND json_extract(error_json,'$.recovery.details.resultUnknown')=1")==1).await;
    (provider, room)
}
