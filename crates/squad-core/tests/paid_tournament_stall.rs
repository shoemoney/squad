//! Real router/runtime regression. Every HTTP request stays on loopback.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
#[allow(dead_code)]
#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

struct StreamingPanel {
    url: String,
    cancelled: Arc<AtomicUsize>,
    started: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}
impl Drop for StreamingPanel {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn wire_chunk(socket: &mut TcpStream, text: &str) -> std::io::Result<()> {
    socket
        .write_all(format!("{:x}\r\n", text.len()).as_bytes())
        .await?;
    socket.write_all(text.as_bytes()).await?;
    socket.write_all(b"\r\n").await
}
impl StreamingPanel {
    async fn start(upstream: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/api/v1/", listener.local_addr().unwrap());
        let upstream = upstream
            .strip_prefix("http://")
            .unwrap()
            .split('/')
            .next()
            .unwrap()
            .to_owned();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let started = Arc::new(AtomicUsize::new(0));
        let failed = cancelled.clone();
        let began = started.clone();
        let barrier = Arc::new(tokio::sync::Barrier::new(3));
        let calls = Arc::new(Mutex::new(BTreeMap::<String, usize>::new()));
        let task = tokio::spawn(async move {
            let mut tasks = JoinSet::new();
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let upstream = upstream.clone();
                let failed = failed.clone();
                let began = began.clone();
                let barrier = barrier.clone();
                let calls = calls.clone();
                tasks.spawn(async move {
                    let mut bytes=Vec::new();
                    let boundary=loop {
                        let mut buf=[0;4096];
                        let Ok(n)=socket.read(&mut buf).await else {return};
                        if n==0 {return;} bytes.extend_from_slice(&buf[..n]);
                        if let Some(end)=bytes.windows(4).position(|w|w==b"\r\n\r\n") {
                            let headers=String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
                            let size=headers.lines().find_map(|s|s.strip_prefix("content-length:").and_then(|s|s.trim().parse::<usize>().ok())).unwrap_or(0);
                            if bytes.len()>=end+4+size {break end;}
                        }
                    };
                    let body=serde_json::from_slice::<serde_json::Value>(&bytes[boundary+4..]).unwrap_or_default();
                    let model=body["model"].as_str().unwrap_or("").to_owned();
                    let entrant=model.starts_with("fixture/member") && body["messages"][0]["role"]=="system";
                    let first=if entrant {let mut counts=calls.lock().unwrap();let n=counts.entry(model.clone()).or_default();*n+=1;*n==1} else {false};
                    if !first {
                        let Ok(mut remote)=TcpStream::connect(&upstream).await else {return};
                        let mut head=bytes[..boundary].to_vec();
                        head.extend_from_slice(b"\r\nConnection: close\r\n\r\n");head.extend_from_slice(&bytes[boundary+4..]);
                        if remote.write_all(&head).await.is_ok() {let _=tokio::io::copy(&mut remote,&mut socket).await;}
                        return;
                    }
                    if socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.is_err() {return;}
                    let metadata=event(serde_json::json!({"id":format!("gen-stall-{model}"),"model":model,"choices":[{"index":0,"delta":{"content":""},"finish_reason":null}]}));
                    if wire_chunk(&mut socket,&metadata).await.is_err(){return;}
                    began.fetch_add(1,Ordering::SeqCst);
                    barrier.wait().await;
                    if model.ends_with('2') {
                        // Raw answer exactly fits; the truthful cutoff warning then
                        // pushes the router's final entry over its encoded limit.
                        let limit=u64::from(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)*4;
                        let text="x".repeat(limit as usize-2);
                        let payload=stream_body_chunked(&text,"length",1024);
                        let _=wire_chunk(&mut socket,&payload).await;
                    } else {
                        let begin=event(serde_json::json!({"choices":[{"index":0,"delta":{"content":format!("STREAMING_{model}: ")},"finish_reason":null}]}));
                        if wire_chunk(&mut socket,&begin).await.is_err(){failed.fetch_add(1,Ordering::SeqCst);return;}
                        let mut probe=[0;1];
                        tokio::select! {
                            _=tokio::time::sleep(Duration::from_millis(800))=>{},
                            _=socket.read(&mut probe)=>{failed.fetch_add(1,Ordering::SeqCst);return;}
                        }
                        if wire_chunk(&mut socket,&stream_body_chunked("A complete supported bridge design.","stop",1024)).await.is_err(){failed.fetch_add(1,Ordering::SeqCst);return;}
                    }
                    let _=socket.write_all(b"0\r\n\r\n").await;
                });
            }
        });
        Self {
            url,
            cancelled,
            started,
            task,
        }
    }
}

#[tokio::test]
async fn paid_tournament_cutoff_forfeit_does_not_cancel_streaming_peers() {
    let f = Fixture::new().await;
    let panel = StreamingPanel::start(&f.fake.base_url()).await;
    let room = RoomHandle::open_with_client(
        f.config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&panel.url, "fake-key").unwrap(),
    )
    .await
    .unwrap();
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while tokio::time::Instant::now() < deadline
        && f.count("tournament.champion") == 0
        && panel.cancelled.load(Ordering::SeqCst) == 0
    {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        panel.started.load(Ordering::SeqCst),
        3,
        "all three providers must have started"
    );
    assert_eq!(
        panel.cancelled.load(Ordering::SeqCst),
        0,
        "one length cutoff must not cancel either streaming peer"
    );
    assert_eq!(
        f.count("tournament.champion"),
        1,
        "the remaining accepted answers must finish the tournament"
    );
    let db = f.db();
    let forfeits:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2' AND json_extract(payload,'$.outcome.status')='forfeit'",[],|r|r.get(0)).unwrap();
    assert_eq!(forfeits, 1, "router-generated forfeit must commit");
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    f.assert_ledger();
    room.shutdown().await.unwrap();
}
