use super::*;
use rusqlite::{Connection, OptionalExtension};
use squad_agents::resolver::ResolutionSnapshot;
use squad_core::{
    bus::InProcessBus,
    room::{RoomError, RoomRuntime, RuntimeLauncher},
};
use squad_store::Store;
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

const ROOT_ENV: &str = "SQUAD_PAID_TOURNAMENT_KILL_ROOT";
const BASE_ENV: &str = "SQUAD_PAID_TOURNAMENT_KILL_BASE";
const CUT_ENV: &str = "SQUAD_PAID_TOURNAMENT_KILL_CUT";
const PROVIDER_ID: &str = "paid-round-two-survives-process-death";

fn child_config(root: &Path) -> SquadConfig {
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.join("data")),
        working_dir: root.into(),
        config_dir: None,
        default_data_dir: root.join("data"),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
    )
    .unwrap();
    config.agents = (0..6)
        .map(|i| config::AgentConfig {
            nick: nick(&format!("member{i}")),
            model: if i == 0 {
                "fixture/member0:free".into()
            } else {
                format!("fixture/member{i}")
            },
            persona: format!("PERSONA_{i}"),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 20.;
    config.budget.debate_confirm_usd = 10.;
    config.ping.enabled = false;
    config
}

struct BeforeRoundTwo(PathBuf);
impl RuntimeLauncher for BeforeRoundTwo {
    fn recover_on_open_mode(
        &self,
        store: &Store,
        mode: OpenMode,
        now: DateTime,
    ) -> Result<(), RoomError> {
        squad_core::room::default_launcher().recover_on_open_mode(store, mode, now)
    }
    fn start_with_mode(
        &self,
        config: &SquadConfig,
        store: Store,
        bus: InProcessBus,
        client: OpenRouterClient,
        resolution: ResolutionSnapshot,
        mode: OpenMode,
    ) -> Result<Box<dyn RoomRuntime>, RoomError> {
        let path = self.0.clone();
        store.call(move |db| {
            db.trace_v2(rusqlite::trace::TraceEventCodes::SQLITE_TRACE_PROFILE,
                Some(move |event: rusqlite::trace::TraceEvent<'_>| {
                    let rusqlite::trace::TraceEvent::Profile(statement, _) = event else { return; };
                    if !statement.sql().trim().eq_ignore_ascii_case("COMMIT") { return; }
                    let read = Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
                    let ready: bool = read.query_row(
                        "SELECT EXISTS(SELECT 1 FROM work w WHERE w.kind='reply' AND w.target='member0'
                         AND w.round=2 AND w.attempt=1 AND w.status='running'
                         AND NOT EXISTS(SELECT 1 FROM attempts a WHERE a.work_id=w.work_id)
                         AND NOT EXISTS(SELECT 1 FROM admission_starts s WHERE s.generation_work_id=w.work_id))",
                        [], |row| row.get(0),
                    ).unwrap();
                    if ready { std::process::exit(73); }
                }))?;
            Ok(())
        })?;
        squad_core::room::default_launcher()
            .start_with_mode(config, store, bus, client, resolution, mode)
    }
}

#[tokio::test]
async fn paid_tournament_process_cut_child() {
    let Some(root) = std::env::var_os(ROOT_ENV) else {
        return;
    };
    let config = child_config(Path::new(&root));
    let base = std::env::var(BASE_ENV).unwrap();
    let client = OpenRouterClient::new(&base, "fake-key").unwrap();
    let room = if std::env::var(CUT_ENV).as_deref() == Ok("before-send") {
        RoomHandle::open_with_launcher(
            config.clone(),
            "main",
            OpenMode::Interactive,
            client,
            &BeforeRoundTwo(config.data_dir.join("squad.db")),
        )
        .await
        .unwrap()
    } else {
        RoomHandle::open_with_client(config.clone(), "main", OpenMode::Interactive, client)
            .await
            .unwrap()
    };
    let result = room
        .submit(request(
            &config,
            "@member0 @member1 @member2 $tournament Design a bridge",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let db = Connection::open(config.data_dir.join("squad.db")).unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    let (contest, held) = loop {
        let row: Option<(String,String)> = db.query_row(
            "SELECT contest_id,work_id FROM work WHERE target='member0' AND round=1 AND status='queued'
             AND json_extract(scheduling_meta,'$.quotaAutomaticHold')=true", [],
            |row| Ok((row.get(0)?,row.get(1)?)),
        ).optional().unwrap();
        if let Some(row) = row {
            break row;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "quota hold was not saved"
        );
        tokio::task::yield_now().await;
    };
    let select = |quote_id| Request::FreeQuotaPaidFor {
        request_id: EventId::new(),
        quote_id,
        contest_id: Some(contest.parse().unwrap()),
        work_id: Some(held.parse().unwrap()),
    };
    let preview = room.submit(select(None)).await;
    assert!(
        matches!(preview, RequestResult::Accepted { .. }),
        "{preview:?}"
    );
    let quote: String = db
        .query_row(
            "SELECT json_extract(map_json,'$.quoteId') FROM contest_private_maps
         WHERE scope_key LIKE 'quota.paid.quote:%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let approved = room.submit(select(Some(quote.parse().unwrap()))).await;
    assert!(
        matches!(approved, RequestResult::Accepted { .. }),
        "{approved:?}"
    );
    std::future::pending::<()>().await;
}

struct HeldWire {
    base: String,
    finish: Arc<AtomicBool>,
    round_two_posts: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}
impl Drop for HeldWire {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn chunk(socket: &mut TcpStream, text: &str) {
    socket
        .write_all(format!("{:x}\r\n{text}\r\n", text.len()).as_bytes())
        .await
        .unwrap();
}
impl HeldWire {
    async fn start(upstream: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/api/v1/", listener.local_addr().unwrap());
        let upstream = upstream
            .strip_prefix("http://")
            .unwrap()
            .split('/')
            .next()
            .unwrap()
            .to_owned();
        let finish = Arc::new(AtomicBool::new(false));
        let posts = Arc::new(AtomicUsize::new(0));
        let allow_finish = finish.clone();
        let count = posts.clone();
        let task = tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let upstream = upstream.clone();
                let finish = allow_finish.clone();
                let posts = count.clone();
                tokio::spawn(async move {
                    let mut bytes = Vec::new();
                    let boundary = loop {
                        let mut buffer = [0u8; 4096];
                        let n = socket.read(&mut buffer).await.unwrap();
                        if n == 0 {
                            return;
                        }
                        bytes.extend_from_slice(&buffer[..n]);
                        if let Some(end) = bytes.windows(4).position(|p| p == b"\r\n\r\n") {
                            let headers =
                                String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
                            let size = headers
                                .lines()
                                .find_map(|line| {
                                    line.strip_prefix("content-length:")
                                        .and_then(|value| value.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if bytes.len() >= end + 4 + size {
                                break end;
                            }
                        }
                    };
                    let body: serde_json::Value =
                        serde_json::from_slice(&bytes[boundary + 4..]).unwrap_or_default();
                    let held = body["model"] == "fixture/member0"
                        && body["messages"].to_string().contains("entering round 2");
                    if !held {
                        let mut remote = TcpStream::connect(&upstream).await.unwrap();
                        let mut request = bytes[..boundary].to_vec();
                        request.extend_from_slice(b"\r\nConnection: close\r\n\r\n");
                        request.extend_from_slice(&bytes[boundary + 4..]);
                        remote.write_all(&request).await.unwrap();
                        let _ = tokio::io::copy(&mut remote, &mut socket).await;
                        return;
                    }
                    posts.fetch_add(1, Ordering::SeqCst);
                    socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.unwrap();
                    chunk(
                        &mut socket,
                        &event(
                            serde_json::json!({"id":PROVIDER_ID,"model":"fixture/member0",
                        "choices":[{"index":0,"delta":{"content":""},"finish_reason":null}]}),
                        ),
                    )
                    .await;
                    if !finish.load(Ordering::SeqCst) {
                        let mut byte = [0];
                        let _ = socket.read(&mut byte).await;
                        return;
                    }
                    chunk(&mut socket, &event(serde_json::json!({"id":PROVIDER_ID,"model":"fixture/member0",
                        "choices":[{"index":0,"delta":{"content":"A durable improved bridge answer."},"finish_reason":"stop"}],
                        "usage":{"prompt_tokens":18,"completion_tokens":1,"cost":0.000045}}))).await;
                    chunk(&mut socket, "data: [DONE]\n\n").await;
                    let _ = socket.write_all(b"0\r\n\r\n").await;
                });
            }
        });
        Self {
            base,
            finish,
            round_two_posts: posts,
            task,
        }
    }
}

struct CutChild(Child);
impl Drop for CutChild {
    fn drop(&mut self) {
        if self.0.try_wait().is_ok_and(|status| status.is_none()) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
fn spawn(root: &Path, base: &str, cut: &str) -> CutChild {
    CutChild(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "paid_tournament_kill::paid_tournament_process_cut_child",
                "--nocapture",
            ])
            .env(ROOT_ENV, root)
            .env(BASE_ENV, base)
            .env(CUT_ENV, cut)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    )
}
fn first_round(db: &Connection) -> Vec<String> {
    let mut query = db.prepare("SELECT payload FROM events WHERE kind IN ('tournament.entry','tournament.ranking','tournament.result') AND json_extract(payload,'$.round')=1 ORDER BY seq").unwrap();
    query
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}
fn approved_cap(db: &Connection) -> i64 {
    db.query_row("SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros') FROM contests WHERE kind='tournament'", [], |row| row.get(0)).unwrap()
}
fn assert_money(db: &Connection, cap: i64, counted_estimate: i64) {
    tournament_fixture::ledger::assert_ledger(db, counted_estimate);
    let (spent, reserved): (i64,i64) = db.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily", [], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert!(
        spent + reserved <= cap,
        "spent {spent} + reserved {reserved} exceeds {cap}"
    );
    assert_eq!(db.query_row("SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%' AND json_extract(map_json,'$.used')=true", [], |r| r.get::<_,i64>(0)).unwrap(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn converted_paid_later_round_survives_real_process_death_without_resend() {
    for before_send in [false, true] {
        let mut f = Fixture::new().await;
        f.config = child_config(f._dir.path());
        f.fake.server.reset().await;
        let models = (0..6).map(|i|format!("fixture/member{i}"))
            .chain(["fixture/member0:free".into(), "fixture/judge".into()]).map(|id| {
                let price = if id.ends_with(":free") { "0" } else { "0.000000001" };
                serde_json::json!({"id":id,"context_length":1_000_000,"top_provider":{"max_completion_tokens":65536},
                    "supported_parameters":["reasoning"],"pricing":{"prompt":price,"completion":price}})
            }).collect::<Vec<_>>();
        f.fake.catalog(serde_json::json!({"data":models})).await;
        let database = f.config.data_dir.join("squad.db");
        let db_path = database.clone();
        Mock::given(method("POST")).and(path("/api/v1/chat/completions")).respond_with(move |req:&HttpRequest| {
            let body:serde_json::Value = serde_json::from_slice(&req.body).unwrap();
            let db = Connection::open(&db_path).unwrap();
            db.busy_timeout(Duration::from_secs(1)).unwrap();
            if body["model"] == "fixture/member0:free" {
                assert_eq!(db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticReplacements',2) WHERE target='member0' AND kind='reply' AND round=1 AND status='running'", []).unwrap(),1);
                let reset=(chrono::Utc::now()+chrono::Duration::hours(1)).timestamp_millis();
                return ResponseTemplate::new(429).insert_header("x-ratelimit-reset",reset.to_string().as_str())
                    .set_body_json(serde_json::json!({"error":{"code":429,"message":"free-models-per-day"}}));
            }
            let round = if body["model"] == "fixture/judge" {
                db.query_row("SELECT MAX(round) FROM work WHERE kind='judge.tournament' AND status='running'", [], |row| row.get::<_, Option<u32>>(0)).unwrap()
            } else { None };
            if round == Some(1) {
                let mut q=db.prepare("SELECT label,nick FROM tournament_labels WHERE round=1 ORDER BY (nick='member0') DESC,nick").unwrap();
                let ranking=q.query_map([],|r|Ok(serde_json::json!({"label":r.get::<_,String>(0)?,"score":if r.get::<_,String>(1)?=="member0"{10}else{7},"critique":"Supported proposal"}))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
                return structured_judge(serde_json::json!({"ranking":ranking}));
            }
            Answers.respond(req)
        }).mount(&f.fake.server).await;
        let panel = HeldWire::start(&f.fake.base_url()).await;
        let mut child = spawn(
            f._dir.path(),
            &panel.base,
            if before_send {
                "before-send"
            } else {
                "after-id"
            },
        );
        let end = tokio::time::Instant::now() + Duration::from_secs(15);
        loop {
            if before_send {
                if let Some(status) = child.0.try_wait().unwrap() {
                    assert_eq!(status.code(), Some(73));
                    break;
                }
            } else if let Ok(db) = Connection::open(&database)
                && db
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM admission_starts s
                     JOIN work w ON w.work_id=s.generation_work_id
                     WHERE w.target='member0' AND w.round=2
                       AND s.provider_request_id=? AND s.sent_at IS NOT NULL)",
                        [PROVIDER_ID],
                        |row| row.get::<_, bool>(0),
                    )
                    .unwrap_or(false)
            {
                child.0.kill().unwrap();
                child.0.wait().unwrap();
                break;
            }
            assert!(
                tokio::time::Instant::now() < end,
                "later-round cut boundary was not reached"
            );
            tokio::task::yield_now().await;
        }
        let db = Connection::open(&database).unwrap();
        let work: String = db
            .query_row(
                "SELECT work_id FROM work WHERE target='member0' AND round=2 AND kind='reply'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let old_entries = first_round(&db);
        assert!(!old_entries.is_empty());
        let cap = approved_cap(&db);
        assert!(cap > 0);
        assert_money(&db, cap, 0);
        let paid_quote:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",[],|r|r.get(0)).unwrap();
        if before_send {
            assert_eq!(panel.round_two_posts.load(Ordering::SeqCst), 0);
            assert!(
                db.query_row(
                    "SELECT status='running' AND attempt=1 AND provider_may_have_started=0
                 AND NOT EXISTS(SELECT 1 FROM attempts WHERE work_id=work.work_id)
                 FROM work WHERE work_id=?",
                    [&work],
                    |row| row.get::<_, bool>(0),
                )
                .unwrap(),
                "the child died after claim and before native preparation"
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=?",
                    [&work],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                0
            );
            panel.finish.store(true, Ordering::SeqCst);
            let room = RoomHandle::open_with_client(
                f.config.clone(),
                "main",
                OpenMode::Interactive,
                OpenRouterClient::new(&panel.base, "fake-key").unwrap(),
            )
            .await
            .unwrap();
            f.wait(|| f.count("tournament.champion") == 1).await;
            room.shutdown().await.unwrap();
            assert_eq!(panel.round_two_posts.load(Ordering::SeqCst), 1);
        } else {
            assert_eq!(panel.round_two_posts.load(Ordering::SeqCst), 1);
            let room = RoomHandle::open_with_client(
                f.config.clone(),
                "main",
                OpenMode::Interactive,
                OpenRouterClient::new(&panel.base, "fake-key").unwrap(),
            )
            .await
            .unwrap();
            let (status, runnable, raw): (String, bool, String) = db
                .query_row(
                    "SELECT status,runnable,error_json FROM work WHERE work_id=?",
                    [&work],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .unwrap();
            assert_eq!((status, runnable), ("failed".into(), false));
            let failure: ErrorPayload = serde_json::from_str(&raw).unwrap();
            assert!(
                failure
                    .recovery
                    .as_ref()
                    .is_some_and(|r| r.details["resultUnknown"] == true)
            );
            room.shutdown().await.unwrap();
            let physical:String=db.query_row("SELECT start_id FROM admission_starts WHERE generation_work_id=? AND provider_request_id=?",rusqlite::params![work,PROVIDER_ID],|r|r.get(0)).unwrap();
            let amount: i64 = db
                .query_row(
                    "SELECT amount_micros FROM admission_starts WHERE start_id=?",
                    [&physical],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(amount > 0);
            assert_money(&db, cap, 0);
            let mut db = Connection::open(&database).unwrap();
            squad_core::admission::finalize_unknown(
                &mut db,
                &physical,
                chrono::Utc::now().timestamp(),
                squad_core::admission::EstimateDecision::CountReservedEstimate,
            )
            .unwrap();
            assert_money(&db, cap, amount);
            let room = RoomHandle::open_with_client(
                f.config.clone(),
                "main",
                OpenMode::Interactive,
                OpenRouterClient::new(&panel.base, "fake-key").unwrap(),
            )
            .await
            .unwrap();
            assert_eq!(panel.round_two_posts.load(Ordering::SeqCst), 1);
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [&work],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
            assert!(db.query_row("SELECT reported_cost_micros IS NULL AND settled_cost_micros=? FROM attempts WHERE work_id=?",rusqlite::params![amount,work],|r|r.get::<_,bool>(0)).unwrap());
            room.shutdown().await.unwrap();
            let store = Store::open(&database).unwrap();
            let work_id: WorkId = work.parse().unwrap();
            let (template, binding) = store
                .call(move |db| Ok(squad_store::work::template(db, work_id)?.unwrap()))
                .unwrap();
            let owner = squad_store::work::owner(&template).unwrap();
            let (epoch, started_at, day): (i64, String, String) = db
                .query_row(
                    "SELECT epoch,started_at,day FROM attempts WHERE work_id=? AND attempt=1",
                    [&work],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .unwrap();
            let receipt = UsageRecord {
                provider_metadata: BTreeMap::from([(
                    billing::NATIVE_SEND_START_ID_KEY.into(),
                    serde_json::json!(physical),
                )]),
                work_id,
                attempt: 1,
                target: template.target.clone(),
                context_id: template.context_id.clone(),
                provider_request_id: Some(PROVIDER_ID.into()),
                response_model: Some(Text::diagnostic("fixture/member0")),
                model: binding.model,
                started_at: started_at.parse().unwrap(),
                ended_at: Some(chrono::Utc::now()),
                outcome: UsageOutcome::Failed,
                usage: Some(Usage {
                    input_tokens: 18,
                    output_tokens: 1,
                    cost_usd: Some(0.000045),
                }),
                estimated_cost_usd: None,
                debate_id: template.debate_id,
                case_id: template.case_id,
                contest_id: template.contest_id,
                day,
            };
            for _ in 0..2 {
                squad_core::router::executor::account(
                    &store,
                    owner.clone(),
                    u64::try_from(epoch).unwrap(),
                    receipt.clone(),
                    20_000_000,
                )
                .unwrap();
            }
            assert_eq!(db.query_row("SELECT provider_request_id,settled_cost_micros,estimated FROM admission_starts WHERE start_id=?", [&physical], |row| Ok((row.get::<_,String>(0)?,row.get::<_,i64>(1)?,row.get::<_,bool>(2)?))).unwrap(), (PROVIDER_ID.into(),45,false));
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [&work],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
            assert_eq!(panel.round_two_posts.load(Ordering::SeqCst), 1);
            assert_money(&db, cap, 0);
            drop(store);
        }
        assert_eq!(first_round(&db), old_entries);
        assert_eq!(db.query_row("SELECT map_json FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",[],|r|r.get::<_,String>(0)).unwrap(),paid_quote);
        assert_money(&db, cap, 0);
    }
}
