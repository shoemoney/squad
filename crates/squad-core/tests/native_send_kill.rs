//! Kill the real owned SQLite writer between each native-send durable write.
use futures::StreamExt;
use rusqlite::{
    Connection, TransactionBehavior,
    trace::{TraceEvent, TraceEventCodes},
};
use serde_json::{Value, json};
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient};
use squad_core::admission::*;
use squad_protocol::*;
use squad_store::{Store, accounting};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const DB_ENV: &str = "SQUAD_NATIVE_SEND_KILL_DB";

fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    }
}
fn request() -> ChatRequest {
    ChatRequest {
        model: "fixture/native".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "one exact generation".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 4096,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::OrdinaryReply,
    }
}

fn fixture(path: &Path) -> (Store, ExecutionGrant) {
    let store = Store::open(path).unwrap();
    let id = EventId::new();
    store
        .commit(
            id,
            "native-kill-fixture".into(),
            id.to_string(),
            move |tx, group| {
                group.push(
                    tx,
                    ProducerEnvelope {
                        base: EnvelopeBase {
                            version: 1,
                            id,
                            room_id: MainRoom::Main,
                            correlation_id: id,
                            causation_id: None,
                            sender: Actor::Me,
                            recipients: vec![Recipient::Member("native".parse().unwrap())],
                            created_at: group.accepted_at,
                        },
                        content: EnvelopePayload::UserMessage(UserMessage {
                            input: UserMessageInput {
                                message_id: id.to_string().parse().unwrap(),
                                text: Text::new("@native one exact generation").unwrap(),
                                quote: None,
                                reply_to: None,
                                tournament_entry_tokens: None,
                            },
                            body: "one exact generation".into(),
                            resolved_quotes: vec![],
                            debate_id: None,
                            case_id: None,
                            contest_id: None,
                        }),
                    },
                )?;
                Ok(group.accepted(id))
            },
        )
        .unwrap();
    let grant = store.call(move |db| {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('fixture/native',65536,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]','2026-12-04T00:00:00Z')", [])?;
        let source = squad_store::events::by_id(db, id)?.unwrap();
        let context = ContextId("native".into());
        let projection = squad_store::history::attributed(&source, context.clone(), "native-kill", HistoryRole::User, None, "one exact generation".into())?;
        let boundary = squad_store::history::project(db, &projection)?.unwrap();
        let nick: MemberNick = "native".parse().unwrap();
        let work = Work { work_id: WorkId::new(), message_id: MessageId::new(), in_reply_to_message_id: Some(id.to_string().parse().unwrap()), kind: WorkKind::Reply, target: Target::Member(nick.clone()), context_id: context, trigger_event_id: id, history_through: boundary, attempt: 1, debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None, max_output_tokens: Some(16), contest_id: None, step_id: None };
        let binding = ExecutorBinding { model: Text::diagnostic("fixture/native"), effort: ReasoningEffort::Low };
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        squad_store::work::insert(&tx, &work, &binding, None)?;
        let grant = squad_store::leases::claim(&tx, work.work_id, &ExecutorKey::Member(nick), chrono::Utc::now(), None)?.unwrap();
        tx.commit()?;
        Ok(grant)
    }).unwrap();
    (store, grant)
}

fn prepare(store: &Store, grant: ExecutionGrant) -> ExecutionGrant {
    store
        .call(move |db| {
            let mut grant = grant;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            let input = squad_agents::context::estimate_request(&request());
            prepare_native_generation_in(
                &tx,
                &mut grant,
                chrono::Utc::now(),
                &day,
                Some(input),
                1_000_000,
            )?;
            tx.commit()?;
            Ok(grant)
        })
        .unwrap()
}
fn admit(store: &Store, grant: ExecutionGrant) -> NativeSendGrant {
    store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
            let decision = decide_native_send_in(&tx, &mut run, &grant, request(), &policy(), None);
            let NativeSendDecision::Run(send) = decision else {
                panic!("native admission: {decision:?}")
            };
            tx.commit()?;
            Ok(send)
        })
        .unwrap()
}

#[derive(Default)]
struct TraceState {
    transactions: Vec<Vec<String>>,
    current: Option<usize>,
    writes: usize,
}
fn install_trace(store: &Store, path: &Path) {
    let inventory = path.with_extension("trace.json");
    let target = std::env::var("SQUAD_NATIVE_KILL_TX")
        .ok()
        .map(|s| s.parse::<usize>().unwrap());
    let boundary = std::env::var("SQUAD_NATIVE_KILL_BOUNDARY").unwrap_or_default();
    let state = Arc::new(Mutex::new(TraceState::default()));
    store
        .call(move |db| {
            db.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT | TraceEventCodes::SQLITE_TRACE_PROFILE,
                Some(move |event: TraceEvent<'_>| {
                    let (sql, profile) = match event {
                        TraceEvent::Stmt(_, sql) => (sql.to_string(), false),
                        TraceEvent::Profile(statement, _) => (statement.sql().into_owned(), true),
                        _ => return,
                    };
                    let sql = sql.trim();
                    let mut state = state.lock().unwrap();
                    if !profile && sql.to_ascii_uppercase().starts_with("BEGIN") {
                        let index = state.transactions.len();
                        state.transactions.push(Vec::new());
                        state.current = Some(index);
                        state.writes = 0;
                    }
                    let Some(index) = state.current else {
                        return;
                    };
                    let commit = sql.eq_ignore_ascii_case("COMMIT");
                    if !profile {
                        let upper = sql.to_ascii_uppercase();
                        let write = ["INSERT ", "UPDATE ", "DELETE ", "REPLACE "]
                            .iter()
                            .any(|p| upper.starts_with(p));
                        if write {
                            state.writes += 1;
                            state.transactions[index].push(sql.to_owned());
                            if target == Some(index)
                                && boundary == format!("write:{}", state.writes)
                            {
                                std::process::exit(73);
                            }
                        }
                        if commit && target == Some(index) && boundary == "before_commit" {
                            std::process::exit(73);
                        }
                    }
                    if profile && commit {
                        std::fs::write(
                            &inventory,
                            serde_json::to_vec(&state.transactions).unwrap(),
                        )
                        .unwrap();
                        if target == Some(index) && boundary == "after_commit" {
                            std::process::exit(73);
                        }
                        state.current = None;
                    }
                }),
            )?;
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn native_send_writer_kill_child() {
    let Some(path) = std::env::var_os(DB_ENV) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let operation = std::env::var("SQUAD_NATIVE_KILL_OP").unwrap();
    let (store, mut grant) = fixture(&path);
    let mut send = None;
    if operation != "prepare" {
        grant = prepare(&store, grant);
    }
    if !matches!(operation.as_str(), "prepare" | "admit") {
        send = Some(admit(&store, grant.clone()));
    }
    std::fs::write(
        path.with_extension("grant.json"),
        serde_json::to_vec(&grant).unwrap(),
    )
    .unwrap();
    install_trace(&store, &path);
    match operation.as_str() {
        "prepare" => {
            prepare(&store, grant);
        }
        "admit" => {
            drop(admit(&store, grant));
        }
        "abandon" => {
            let id = send.unwrap().start_id().to_owned();
            store
                .call(move |db| {
                    abandon_prepared(db, &id).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        "restore" => {
            store
                .call(|db| {
                    restore_admission(db).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        "send" | "zero" | "receipt" => {
            use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
            let server = MockServer::start().await;
            let response = if operation == "zero" {
                ResponseTemplate::new(429).insert_header("retry-after", "0").set_body_json(json!({"error":{"code":429,"message":"Rate limit exceeded","metadata":{"limit_source":"upstream_provider_shared_pool"}}}))
            } else {
                ResponseTemplate::new(200).insert_header("content-type", "text/event-stream").set_body_string("data: {\"id\":\"native-kill-receipt\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000007}}\n\ndata: [DONE]\n\n")
            };
            Mock::given(method("POST"))
                .respond_with(response)
                .mount(&server)
                .await;
            let owner = AdmissionOwner::new(store.clone(), policy());
            let client =
                OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
            let stream = send
                .unwrap()
                .start_provider(&owner, &client, CancellationToken::new());
            tokio::time::timeout(Duration::from_secs(10), stream.collect::<Vec<_>>())
                .await
                .unwrap();
            owner.flush_cleanup().unwrap();
        }
        _ => panic!("unknown operation {operation}"),
    }
    store
        .call(|db| {
            db.trace_v2(TraceEventCodes::empty(), None::<fn(TraceEvent<'_>)>)?;
            Ok(())
        })
        .unwrap();
    store.close();
    assert!(
        std::env::var("SQUAD_NATIVE_KILL_TX").is_err(),
        "requested SQL boundary was not reached"
    );
}

fn launch(path: &Path, operation: &str, target: Option<(usize, &str)>) -> std::process::Output {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "native_send_writer_kill_child", "--nocapture"])
        .env(DB_ENV, path)
        .env("SQUAD_NATIVE_KILL_OP", operation);
    if let Some((transaction, boundary)) = target {
        cmd.env("SQUAD_NATIVE_KILL_TX", transaction.to_string())
            .env("SQUAD_NATIVE_KILL_BOUNDARY", boundary);
    }
    cmd.output().unwrap()
}
fn select_transaction(operation: &str, transactions: &[Vec<String>]) -> usize {
    let needle = match operation {
        "prepare" => "INSERT INTO attempts(",
        "admit" => "INSERT INTO admission_jobs(",
        "send" => "UPDATE admission_starts SET state='sending'",
        "zero" => "UPDATE admission_starts SET outcome_status=",
        "receipt" => "receipt_fingerprint=COALESCE",
        "abandon" | "restore" => "state='abandoned'",
        _ => unreachable!(),
    };
    transactions
        .iter()
        .position(|statements| statements.iter().any(|sql| sql.contains(needle)))
        .unwrap_or_else(|| panic!("{operation}: no target SQL {needle:?} in {transactions:?}"))
}
fn snapshot(db: &Connection) -> Value {
    let mut tables = serde_json::Map::new();
    for table in [
        "spend_daily",
        "admission_runs",
        "admission_jobs",
        "admission_starts",
        "attempts",
        "reservations",
        "work",
    ] {
        let mut query = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = query.column_count();
        let rows = query
            .query_map([], |row| {
                Ok((0..columns)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        tables.insert(table.into(), json!(rows));
    }
    Value::Object(tables)
}

fn assert_hold_invariant(db: &Connection) {
    let mismatched: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM spend_daily d WHERE d.reserved_micros <>
           COALESCE((SELECT SUM(r.amount_micros) FROM reservations r WHERE r.day=d.day),0)
           + COALESCE((SELECT SUM(j.held_micros) FROM admission_jobs j WHERE j.day=d.day),0)
           + COALESCE((SELECT SUM(s.amount_micros) FROM admission_starts s
                       WHERE s.day=d.day AND s.state IN ('prepared','sending','unknown')),0)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        mismatched, 0,
        "each day's reserved cash has exactly one owner"
    );
}

fn verify_recovery(path: &Path, operation: &str, boundary: &str) {
    let mut db = Connection::open(path).unwrap();
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    let attempts: i64 = db
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert!(
        attempts <= 1,
        "{operation}/{boundary}: physical sends cannot create another logical generation"
    );
    let before_rows: i64 = db
        .query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_hold_invariant(&db);
    let recovery = restore_admission(&mut db).unwrap();
    assert_hold_invariant(&db);
    let first = snapshot(&db);
    let second_recovery = restore_admission(&mut db).unwrap();
    assert_eq!(
        snapshot(&db),
        first,
        "{operation}/{boundary}: recovery cannot return or spend cash twice"
    );
    assert_eq!(
        recovery
            .iter()
            .map(|r| (&r.start_id, r.reserved_micros))
            .collect::<Vec<_>>(),
        second_recovery
            .iter()
            .map(|r| (&r.start_id, r.reserved_micros))
            .collect::<Vec<_>>()
    );
    let after_rows: i64 = db
        .query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(before_rows, after_rows, "reopen cannot admit another POST");
    let (spent, reserved, unknown): (i64, i64, i64) = db.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    let (physical_unknown, unknown_cash): (i64, i64) = db.query_row("SELECT COUNT(*),COALESCE(SUM(amount_micros),0) FROM admission_starts WHERE state='unknown'", [], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(
        unknown, physical_unknown,
        "{operation}/{boundary}: one unknown per physical send"
    );
    assert_eq!(unknown, recovery.len() as i64);
    assert!(reserved >= unknown_cash && spent >= 0);
    let known_held: i64 = db.query_row(
        "SELECT (SELECT COALESCE(SUM(amount_micros),0) FROM reservations)+(SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs)",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(
        reserved,
        known_held + unknown_cash,
        "{operation}/{boundary}: every cash hold has exactly one owner"
    );
    let settled: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(settled_cost_micros),0) FROM admission_starts",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        spent, settled,
        "{operation}/{boundary}: physical receipts are counted once"
    );
    let invalid: i64 = db.query_row("SELECT COUNT(*) FROM admission_starts WHERE state NOT IN ('abandoned','unknown','settled')", [], |r|r.get(0)).unwrap();
    assert_eq!(invalid, 0);
    if matches!(operation, "admit" | "abandon" | "restore") {
        assert_eq!(
            unknown, 0,
            "prepared physical shares cannot become provider exposure"
        );
        let returned: i64 = db.query_row(
            "SELECT COUNT(*) FROM admission_starts s JOIN reservations r ON r.work_id=s.generation_work_id AND r.attempt=s.generation_attempt WHERE s.state='abandoned' AND r.amount_micros=s.amount_micros",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            returned, before_rows,
            "each prepared physical share returns its exact source cash once"
        );
    }
    if operation == "prepare" && boundary != "after_commit" {
        assert_eq!(
            (attempts, spent, reserved, unknown),
            (0, 0, 0, 0),
            "partial generation preparation must roll back every cash write"
        );
    }
    if matches!(operation, "zero" | "receipt") && boundary != "after_commit" {
        assert_eq!(
            unknown, 1,
            "uncommitted provider evidence cannot release the accepted physical request"
        );
    }
    if operation == "send" && boundary == "after_commit" {
        assert_eq!(
            unknown, 1,
            "a committed send gate remains unknown even before HTTP dispatch"
        );
    }
    if operation == "zero" && boundary == "after_commit" {
        assert_eq!((spent, unknown), (0, 0));
    }
    if operation == "receipt" && boundary == "after_commit" {
        assert_eq!((spent, unknown), (7, 0));
        let logical: (Option<i64>, bool) = db
            .query_row(
                "SELECT settled_cost_micros,unresolved FROM attempts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(logical, (Some(7), false));
    }
    if physical_unknown > 0 {
        let grant: ExecutionGrant =
            serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap())
                .unwrap();
        assert!(
            accounting::GenerationHold::load(&db, &grant, chrono::Utc::now()).is_err(),
            "a recovered unknown cannot fund a replacement physical send"
        );
    }
}

#[test]
fn every_native_send_write_is_atomic_across_real_process_termination() {
    let mut total = 0;
    for operation in [
        "prepare", "admit", "send", "zero", "abandon", "restore", "receipt",
    ] {
        let baseline = tempfile::tempdir().unwrap();
        let path = baseline.path().join("baseline.sqlite");
        let result = launch(&path, operation, None);
        assert!(
            result.status.success(),
            "baseline {operation}: {} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let transactions: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = select_transaction(operation, &transactions);
        let writes = transactions[target].len();
        assert!(writes > 0);
        let mut boundaries: Vec<_> = (1..=writes).map(|n| format!("write:{n}")).collect();
        boundaries.extend(["before_commit".into(), "after_commit".into()]);
        for boundary in boundaries {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("native-send.sqlite");
            let output = launch(&path, operation, Some((target, &boundary)));
            assert_eq!(
                output.status.code(),
                Some(73),
                "{operation}/{boundary}: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            verify_recovery(&path, operation, &boundary);
            total += 1;
        }
        println!(
            "NATIVE_SEND_KILL_COVERAGE operation={operation} writes={writes} checkpoints={}",
            writes + 2
        );
    }
    println!("NATIVE_SEND_KILL_TOTAL checkpoints={total}");
}

#[test]
fn provider_id_committed_before_process_death_never_authorizes_retry() {
    let baseline = tempfile::tempdir().unwrap();
    let path = baseline.path().join("id-baseline.sqlite");
    assert!(launch(&path, "receipt", None).status.success());
    let transactions: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let metadata = transactions
        .iter()
        .position(|writes| {
            writes
                .iter()
                .any(|sql| sql.starts_with("UPDATE admission_starts SET provider_request_id="))
        })
        .expect("provider ID is durable before the receipt");

    let interrupted = tempfile::tempdir().unwrap();
    let path = interrupted.path().join("id-kill.sqlite");
    assert_eq!(
        launch(&path, "receipt", Some((metadata, "after_commit")))
            .status
            .code(),
        Some(73)
    );
    let original: ExecutionGrant =
        serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap()).unwrap();
    let mut db = Connection::open(&path).unwrap();
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(
        recovery[0].provider_request_id.as_deref(),
        Some("native-kill-receipt")
    );
    assert_eq!(recovery[0].recommended, RecoveryChoice::Reconcile);
    assert_eq!(recovery[0].choices.len(), 3);
    assert_hold_invariant(&db);
    let estimated = finalize_unknown(
        &mut db,
        &recovery[0].start_id,
        chrono::Utc::now().timestamp(),
        EstimateDecision::CountReservedEstimate,
    )
    .unwrap();
    assert!(estimated.estimated);
    assert!(unknown_recovery(&db).unwrap().is_empty());
    assert_hold_invariant(&db);
    let tx = db.transaction().unwrap();
    let now = chrono::Utc::now();
    squad_store::leases::recover(&tx, true, now).unwrap();
    let mut next =
        squad_store::leases::claim(&tx, original.work.work_id, &original.owner, now, None)
            .unwrap()
            .unwrap();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    assert!(
        prepare_native_generation_in(
            &tx,
            &mut next,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&request())),
            1_000_000
        )
        .is_err()
    );
}

#[test]
fn expired_prepared_native_send_preserves_logical_attempt_in_either_recovery_order() {
    for leases_first in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("expired.sqlite");
        let baseline = launch(&path, "admit", None);
        assert!(baseline.status.success());
        let transactions: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = select_transaction("admit", &transactions);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("expired.sqlite");
        let killed = launch(&path, "admit", Some((target, "after_commit")));
        assert_eq!(killed.status.code(), Some(73));
        let original: ExecutionGrant =
            serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap())
                .unwrap();
        let mut db = Connection::open(&path).unwrap();
        let now = chrono::Utc::now();
        db.execute(
            "UPDATE work SET lease_until=?",
            [(now - chrono::Duration::seconds(1)).to_rfc3339()],
        )
        .unwrap();
        let tx = db.transaction().unwrap();
        if leases_first {
            squad_store::leases::recover(&tx, true, now).unwrap();
        }
        assert!(restore_admission_in(&tx).unwrap().is_empty());
        if !leases_first {
            squad_store::leases::recover(&tx, true, now).unwrap();
        }
        let mut reclaimed =
            squad_store::leases::claim(&tx, original.work.work_id, &original.owner, now, None)
                .unwrap()
                .expect("known-unsent work is reclaimable");
        assert_eq!(reclaimed.work.attempt, 1, "leases first: {leases_first}");
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        prepare_native_generation_in(
            &tx,
            &mut reclaimed,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&request())),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
        let decision = decide_native_send_in(&tx, &mut run, &reclaimed, request(), &policy(), None);
        let NativeSendDecision::Run(send) = decision else {
            panic!("{decision:?}")
        };
        assert_eq!(send.send_ordinal(), 1);
    }
}

#[path = "native_send_kill/pacing.rs"]
mod pacing;
