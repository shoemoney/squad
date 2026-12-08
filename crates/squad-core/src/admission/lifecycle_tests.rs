use super::*;

fn database(state: &str) -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute("INSERT INTO admission_runs VALUES('run',100,10)", [])
        .unwrap();
    db.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day) VALUES('run','job','q','{}',10,4,4,'paid',1,'2026-12-04')", []).unwrap();
    db.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at,sent_at) VALUES('start','run','job','scope','q',6,'2026-12-04',?,'2026-12-04T00:00:00Z',CASE WHEN ?='prepared' THEN NULL ELSE '2026-12-04T00:00:01Z' END)", params![state,state]).unwrap();
    db.execute(
        "INSERT INTO spend_daily VALUES('2026-12-04',0,10,?)",
        [i64::from(state != "prepared")],
    )
    .unwrap();
    db
}
fn balances(db: &Connection) -> (i64, i64, i64, i64, i64, i64) {
    db.query_row("SELECT d.spent_micros,d.reserved_micros,d.unknown_calls,r.debited_micros,j.remaining_micros,j.held_micros FROM spend_daily d,admission_runs r,admission_jobs j", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap()
}
fn receipt(cost: i64, fingerprint: &str) -> ProviderReceipt {
    ProviderReceipt {
        cost_micros: cost,
        cost_usd: cost as f64 / 1e6,
        input_tokens: None,
        output_tokens: None,
        fingerprint: fingerprint.into(),
        provider_request_id: Some("generation".into()),
    }
}
#[test]
fn abandon_prepared_releases_cash_but_restores_authorized_scope() {
    let mut db = database("prepared");
    assert!(abandon_prepared(&mut db, "start").unwrap());
    assert_eq!(balances(&db), (0, 4, 0, 4, 10, 4));
    assert!(!abandon_prepared(&mut db, "start").unwrap());
    db.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at) VALUES('replacement','run','job','scope','q',6,'2026-12-04','prepared','2026-12-04T01:00:00Z')", []).unwrap();
    assert!(
        db.execute(
            "UPDATE admission_starts SET start_id='start' WHERE start_id='replacement'",
            []
        )
        .is_err()
    );
}
#[test]
fn sending_cannot_be_abandoned_and_restore_never_produces_send_authority() {
    let mut db = database("sending");
    assert!(abandon_prepared(&mut db, "start").is_err());
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(recovery[0].choices.len(), 3);
    assert_eq!(recovery[0].recommended, RecoveryChoice::Reconcile);
    assert_eq!(balances(&db), (0, 6, 1, 6, 4, 0));
    assert_eq!(
        db.query_row("SELECT state FROM admission_starts", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "unknown"
    );
    assert_eq!(restore_admission(&mut db).unwrap().len(), 1);
    assert_eq!(balances(&db), (0, 6, 1, 6, 4, 0));
}
#[test]
fn receipt_settles_once_after_retirement_and_unordered_lower_cost_cannot_refund() {
    let mut db = database("unknown");
    db.execute(
        "UPDATE session_lifecycle SET deleted=1 WHERE singleton=1",
        [],
    )
    .unwrap();
    assert!(
        settle(&mut db, "start", &receipt(3, "first"))
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (3, 4, 0, 7, 4, 4));
    assert!(
        !settle(&mut db, "start", &receipt(3, "first"))
            .unwrap()
            .changed
    );
    assert!(
        !settle(&mut db, "start", &receipt(2, "lower"))
            .unwrap()
            .changed
    );
    assert!(
        settle(&mut db, "start", &receipt(8, "higher"))
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (8, 4, 0, 12, 4, 4));
}
#[test]
fn unknown_grace_and_explicit_estimate_remain_distinct_from_actual() {
    let mut db = database("unknown");
    let now = chrono::DateTime::parse_from_rfc3339("2026-12-04T00:04:59Z")
        .unwrap()
        .timestamp();
    assert!(finalize_unknown(&mut db, "start", now, EstimateDecision::AfterGrace).is_err());
    assert!(
        finalize_unknown(
            &mut db,
            "start",
            now,
            EstimateDecision::CountReservedEstimate
        )
        .unwrap()
        .changed
    );
    assert_eq!(balances(&db), (6, 4, 0, 10, 4, 4));
    assert_eq!(
        db.query_row("SELECT estimated FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(
        settle(&mut db, "start", &receipt(2, "actual"))
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (2, 4, 0, 6, 4, 4));
    assert_eq!(
        db.query_row("SELECT estimated FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}
#[test]
fn outer_transaction_rollback_reverts_every_lifecycle_write() {
    let mut db = database("unknown");
    {
        let tx = db.transaction().unwrap();
        settle_in(&tx, "start", &receipt(3, "actual")).unwrap();
    }
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    assert_eq!(
        db.query_row("SELECT state FROM admission_starts", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "unknown"
    );
}
#[test]
fn abandon_job_only_releases_unsent_exposure() {
    let mut db = database("unknown");
    abandon_job(&mut db, "run", "job").unwrap();
    assert_eq!(balances(&db), (0, 6, 1, 6, 4, 0));
    let mut db = database("prepared");
    abandon_job(&mut db, "run", "job").unwrap();
    assert_eq!(balances(&db), (0, 0, 0, 0, 10, 0));
}

// This helper exits from inside a SQLite transaction without Rust destructors.
// The parent runs it in a separate test executable process for each write edge.
#[test]
fn lifecycle_kill_child() {
    let Ok(path) = std::env::var("SQUAD_LIFECYCLE_KILL_DB") else {
        return;
    };
    let mut db = Connection::open(&path).unwrap();
    match std::env::var("SQUAD_LIFECYCLE_KILL_OP").unwrap().as_str() {
        "settle" => {
            settle(&mut db, "start", &receipt(3, "actual")).unwrap();
        }
        "contest-trim" => {
            use rusqlite::trace::{TraceEvent, TraceEventCodes};
            use std::sync::{Arc, Mutex};
            let trace = Arc::new(Mutex::new(Vec::new()));
            let recorded = Arc::clone(&trace);
            let cut = std::env::var("SQUAD_LIFECYCLE_SQL_WRITE")
                .ok()
                .map(|value| value.parse::<usize>().unwrap());
            db.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(move |event: TraceEvent<'_>| {
                    if let TraceEvent::Stmt(_, sql) = event {
                        let sql = sql.trim_start();
                        if ["INSERT ", "UPDATE ", "DELETE "]
                            .iter()
                            .any(|prefix| sql.starts_with(prefix))
                        {
                            let mut writes = recorded.lock().unwrap();
                            writes.push(sql.to_owned());
                            if cut == Some(writes.len()) {
                                std::process::exit(73);
                            }
                        }
                    }
                }),
            )
            .unwrap();
            settle(&mut db, "send-5", &receipt(45, "send-5")).unwrap();
            assert!(cut.is_none(), "selected SQL write was never reached");
            std::fs::write(
                std::path::Path::new(&path).with_extension("writes"),
                serde_json::to_vec(&*trace.lock().unwrap()).unwrap(),
            )
            .unwrap();
            return;
        }
        "abandon" => {
            abandon_prepared(&mut db, "start").unwrap();
        }
        "restore" => {
            restore_admission(&mut db).unwrap();
        }
        "provider-id" | "provider-id-linked" => {
            record_provider_id(&mut db, "start", "generation").unwrap();
        }
        "mark-unknown" | "mark-unknown-linked" => {
            mark_unknown(&mut db, "start", Some("generation")).unwrap();
        }
        "unsent" | "unsent-linked" => {
            abandon_proven_unsent(&mut db, "start").unwrap();
        }
        _ => panic!("unknown child operation"),
    }
    panic!("kill checkpoint was not reached");
}
#[test]
fn process_exit_between_each_write_reopens_with_all_old_or_all_new_state() {
    for (operation, state, stages, expected) in [
        (
            "settle",
            "unknown",
            vec!["daily", "run", "start", "before_commit", "after_commit"],
            (3, 4, 0, 7, 4, 4),
        ),
        (
            "abandon",
            "prepared",
            vec![
                "daily",
                "run",
                "job",
                "start",
                "before_commit",
                "after_commit",
            ],
            (0, 4, 0, 4, 10, 4),
        ),
        (
            "restore",
            "sending",
            vec![
                "daily",
                "run",
                "job",
                "start",
                "before_commit",
                "after_commit",
            ],
            (0, 6, 1, 6, 4, 0),
        ),
    ] {
        for stage in stages {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("killed.sqlite");
            let db = database(state);
            let old = balances(&db);
            db.execute("VACUUM INTO ?", [path.to_str().unwrap()])
                .unwrap();
            drop(db);
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "admission::lifecycle::tests::lifecycle_kill_child",
                    "--exact",
                    "--nocapture",
                ])
                .env("SQUAD_LIFECYCLE_KILL_DB", &path)
                .env("SQUAD_LIFECYCLE_KILL_OP", operation)
                .env("SQUAD_ADMISSION_KILL_AT", format!("lifecycle.{stage}"))
                .output()
                .unwrap();
            assert_eq!(
                result.status.code(),
                Some(73),
                "{operation}/{stage}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let reopened = Connection::open(&path).unwrap();
            assert_eq!(
                balances(&reopened),
                if stage == "after_commit" {
                    expected
                } else {
                    old
                },
                "{operation}/{stage}"
            );
            let saved_state: String = reopened
                .query_row(
                    "SELECT state FROM admission_starts WHERE start_id='start'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(
                saved_state,
                if stage == "after_commit" {
                    match operation {
                        "settle" => "settled",
                        "abandon" => "abandoned",
                        _ => "unknown",
                    }
                } else {
                    state
                },
                "state {operation}/{stage}"
            );
        }
    }
}
#[test]
fn five_minute_grace_expires_and_prepared_rows_never_count_as_unknown() {
    let mut db = database("unknown");
    let now = chrono::DateTime::parse_from_rfc3339("2026-12-04T00:05:01Z")
        .unwrap()
        .timestamp();
    assert!(
        finalize_unknown(&mut db, "start", now, EstimateDecision::AfterGrace)
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (6, 4, 0, 10, 4, 4));
    let mut db = database("prepared");
    assert!(
        finalize_unknown(
            &mut db,
            "start",
            now,
            EstimateDecision::CountReservedEstimate
        )
        .is_err()
    );
    assert!(settle(&mut db, "start", &receipt(1, "invalid")).is_err());
    assert_eq!(balances(&db), (0, 10, 0, 10, 4, 4));
}

#[test]
fn unknown_lookup_identity_is_durable_without_a_second_unknown_count() {
    let mut db = database("sending");
    mark_unknown(&mut db, "start", Some("generation")).unwrap();
    mark_unknown(&mut db, "start", Some("generation")).unwrap();
    assert!(mark_unknown(&mut db, "start", Some("foreign")).is_err());
    let rows = unknown_recovery(&db).unwrap();
    assert_eq!(rows[0].provider_request_id.as_deref(), Some("generation"));
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
}

#[test]
fn receipt_cost_without_counters_is_authoritative_and_local_times_do_not_identify_it() {
    use squad_protocol::*;
    let mut record = UsageRecord {
        provider_metadata: Default::default(),
        work_id: WorkId::new(),
        attempt: 1,
        target: Target::Member("member".parse().unwrap()),
        context_id: ContextId("fixture".into()),
        provider_request_id: Some("generation".into()),
        model: Text::new("vendor/model").unwrap(),
        started_at: chrono::Utc::now(),
        ended_at: None,
        outcome: UsageOutcome::Completed,
        usage: None,
        estimated_cost_usd: Some(0.7),
        debate_id: None,
        case_id: None,
        contest_id: None,
        response_model: None,
        day: "2026-12-04".into(),
    };
    assert!(ProviderReceipt::from_record(&record).unwrap().is_none());
    record.provider_metadata.insert(
        billing::AUTHORITATIVE_COST_KEY.into(),
        serde_json::json!(0.000003),
    );
    let first = ProviderReceipt::from_record(&record).unwrap().unwrap();
    assert_eq!(first.cost_micros(), 3);
    let native = squad_agents::openrouter::Usage {
        prompt_tokens: None,
        completion_tokens: None,
        total_tokens: None,
        cost: Some(0.000003),
        completion_tokens_details: None,
        prompt_tokens_details: None,
    };
    assert_eq!(
        first.fingerprint,
        ProviderReceipt::from_usage(Some("generation"), &native)
            .unwrap()
            .unwrap()
            .fingerprint
    );
    assert!(record.usage.is_none());
    record.started_at += chrono::Duration::days(1);
    record.ended_at = Some(chrono::Utc::now());
    record.day = "2026-12-05".into();
    assert_eq!(
        first.fingerprint,
        ProviderReceipt::from_record(&record)
            .unwrap()
            .unwrap()
            .fingerprint
    );
}

#[test]
fn provider_usage_factory_preserves_partial_counters_and_rejects_missing_cost() {
    let mut usage = squad_agents::openrouter::Usage {
        prompt_tokens: Some(7),
        completion_tokens: None,
        total_tokens: None,
        cost: Some(0.000003),
        completion_tokens_details: None,
        prompt_tokens_details: None,
    };
    let partial = ProviderReceipt::from_usage(Some("generation"), &usage)
        .unwrap()
        .unwrap();
    assert_eq!(partial.cost_micros(), 3);
    usage.completion_tokens = Some(0);
    let zero = ProviderReceipt::from_usage(Some("generation"), &usage)
        .unwrap()
        .unwrap();
    assert_ne!(partial.fingerprint, zero.fingerprint);
    assert_eq!(
        zero.fingerprint,
        ProviderReceipt::from_evidence(Some("generation"), 0.000003, Some(7), Some(0))
            .unwrap()
            .fingerprint
    );
    for invalid in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-0.1)] {
        usage.cost = invalid;
        assert!(
            ProviderReceipt::from_usage(Some("generation"), &usage)
                .unwrap()
                .is_none()
        );
    }
}

fn linked_database() -> (Connection, squad_protocol::WorkId) {
    use squad_protocol::*;
    let db = database("unknown");
    let work = WorkId::new();
    let target = Target::Member("member".parse().unwrap()).to_string();
    db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved) VALUES(?,1,1,?,'fixture','vendor/model','2026-12-04','2026-12-04T00:00:01Z','unknown',1)",params![work.to_string(),target]).unwrap();
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,attempt,unresolved,amount_usd,amount_micros,day) VALUES(?,1,?,1,1,0.000006,6,'2026-12-04')",params![format!("attempt:{work}:1"),work.to_string()]).unwrap();
    db.execute(
        "UPDATE admission_starts SET work_id=?,attempt=1 WHERE start_id='start'",
        [work.to_string()],
    )
    .unwrap();
    (db, work)
}
#[test]
fn linked_receipt_uses_one_standard_ledger_even_after_work_deletion() {
    let (mut db, work) = linked_database();
    db.execute("UPDATE session_lifecycle SET deleted=1", [])
        .unwrap();
    assert!(
        settle(&mut db, "start", &receipt(3, "actual"))
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (3, 4, 0, 7, 4, 4));
    let native: (i64, i64) = db
        .query_row(
            "SELECT settled_cost_micros,unresolved FROM attempts WHERE work_id=?",
            [work.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(native, (3, 0));
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM reservations", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert!(
        !settle(&mut db, "start", &receipt(3, "actual"))
            .unwrap()
            .changed
    );
    assert!(
        !settle(&mut db, "start", &receipt(2, "lower-unordered"))
            .unwrap()
            .changed
    );
    assert_eq!(balances(&db), (3, 4, 0, 7, 4, 4));
}
#[test]
fn linked_estimate_and_late_actual_update_both_ledgers_once() {
    let (mut db, _) = linked_database();
    finalize_unknown(&mut db, "start", 0, EstimateDecision::CountReservedEstimate).unwrap();
    assert_eq!(balances(&db), (6, 4, 0, 10, 4, 4));
    assert_eq!(
        db.query_row("SELECT reported_cost_micros FROM attempts", [], |r| r
            .get::<_, Option<i64>>(0))
            .unwrap(),
        None
    );
    settle(&mut db, "start", &receipt(2, "actual")).unwrap();
    assert_eq!(balances(&db), (2, 4, 0, 6, 4, 4));
    assert_eq!(
        db.query_row("SELECT estimated FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}
#[test]
fn provider_id_is_durable_while_sending_without_changing_state_or_count() {
    let mut db = database("sending");
    record_provider_id(&mut db, "start", "generation").unwrap();
    assert_eq!(
        db.query_row("SELECT state FROM admission_starts", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "sending"
    );
    assert_eq!(
        unknown_recovery(&db).unwrap()[0]
            .provider_request_id
            .as_deref(),
        Some("generation")
    );
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
}

#[test]
fn proven_unsent_releases_sending_hold_and_reopens_scope_exactly_once() {
    let mut db = database("sending");
    assert!(abandon_proven_unsent(&mut db, "start").unwrap());
    assert_eq!(balances(&db), (0, 4, 0, 4, 10, 4));
    assert!(!abandon_proven_unsent(&mut db, "start").unwrap());
    db.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at) VALUES('new','run','job','scope','q',6,'2026-12-04','prepared','2026-12-04T00:00:00Z')",[]).unwrap();
}
#[test]
fn proven_unsent_refuses_provider_evidence_and_unknown_outcomes() {
    let mut db = database("sending");
    record_provider_id(&mut db, "start", "generation").unwrap();
    assert!(abandon_proven_unsent(&mut db, "start").is_err());
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    let mut db = database("unknown");
    assert!(abandon_proven_unsent(&mut db, "start").is_err());
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
}
#[test]
fn proven_unsent_linked_attempt_releases_one_standard_hold_without_unknown_leak() {
    let (mut db, _) = linked_database();
    db.execute("UPDATE admission_starts SET state='sending'", [])
        .unwrap();
    assert!(abandon_proven_unsent(&mut db, "start").unwrap());
    assert_eq!(balances(&db), (0, 4, 0, 4, 10, 4));
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM reservations", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

fn rate_rejection(raw: &str) -> squad_agents::openrouter::TransportError {
    squad_agents::openrouter::TransportError::Failure {
        kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
        status: Some(429),
        message: "fixture rate limited".into(),
        raw: raw.into(),
    }
}
#[tokio::test]
async fn explicit_structured_http_rejection_settles_zero_and_retains_outcome_history() {
    let proof = authentic_http_proof().await;
    let (mut db, _) = linked_database();
    db.execute("UPDATE admission_starts SET state='sending'", [])
        .unwrap();
    let rejected = rate_rejection(r#"{"error":{"code":429,"message":"Rate limited"}}"#);
    assert!(
        record_http_rejection(&mut db, "start", &rejected, false, Some(&proof))
            .unwrap()
            .retry_safe
    );
    assert_eq!(balances(&db), (0, 4, 0, 4, 4, 4));
    let history:(i64,String,bool,String)=db.query_row("SELECT outcome_status,outcome_reason,outcome_at IS NOT NULL,state FROM admission_starts",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
    assert_eq!(history, (429, "RateLimited".into(), true, "settled".into()));
    assert_eq!(
        db.query_row("SELECT outcome FROM attempts", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "failed"
    );
    record_http_rejection(&mut db, "start", &rejected, false, Some(&proof)).unwrap();
    assert_eq!(balances(&db), (0, 4, 0, 4, 4, 4));
}
#[test]
fn malformed_id_usage_and_server_rejections_keep_unknown_exposure() {
    for raw in [
        "Rate limited",
        r#"{"error":{"message":"Rate limited"},"id":"generation"}"#,
        r#"{"error":{"message":"Rate limited","metadata":{"usage":{}}}}"#,
        r#"{"error":{"message":"Rate limited","cost":0}}"#,
    ] {
        let mut db = database("sending");
        assert!(
            !record_http_rejection(&mut db, "start", &rate_rejection(raw), false, None)
                .unwrap()
                .retry_safe
        );
        assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    }
    let mut db = database("sending");
    let mut error = rate_rejection(r#"{"error":{"message":"unavailable"}}"#);
    if let squad_agents::openrouter::TransportError::Failure { status, kind, .. } = &mut error {
        *status = Some(503);
        *kind = squad_agents::openrouter::ProviderFailureKind::Server;
    }
    assert!(
        !record_http_rejection(&mut db, "start", &error, false, None)
            .unwrap()
            .retry_safe
    );
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    let mut db = database("sending");
    assert!(
        !record_http_rejection(
            &mut db,
            "start",
            &rate_rejection(r#"{"error":{"message":"Rate limited"}}"#),
            true,
            None,
        )
        .unwrap()
        .retry_safe
    );
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
}
#[tokio::test]
async fn rejection_history_and_finances_rollback_together_and_never_replace_actual_cost() {
    let proof = authentic_http_proof().await;
    let mut db = database("sending");
    let error = rate_rejection(r#"{"error":{"message":"Rate limited"}}"#);
    {
        let tx = db.transaction().unwrap();
        record_http_rejection_in(&tx, "start", &error, false, Some(&proof), false).unwrap();
    }
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    assert_eq!(
        db.query_row("SELECT outcome_status FROM admission_starts", [], |r| {
            r.get::<_, Option<i64>>(0)
        })
        .unwrap(),
        None
    );
    settle(&mut db, "start", &receipt(3, "actual")).unwrap();
    assert!(
        record_http_rejection(&mut db, "start", &error, false, Some(&proof))
            .unwrap()
            .retry_safe
    );
    assert_eq!(balances(&db), (3, 4, 0, 7, 4, 4));
}

#[tokio::test]
async fn complete_http_429_needs_no_message_or_error_object_to_settle_zero() {
    use squad_agents::openrouter::{ProviderFailureKind, TransportError};
    for (status, body, known_zero) in [
        (429, r#"{"error":{"code":429}}"#, true),
        (429, r#"{"error":{"code":429,"message":""}}"#, true),
        (429, "{}", true),
        (429, "", true),
        (429, r#"{"error":{"code":429},"id":"generation"}"#, false),
        (429, r#"{"error":{"code":429},"usage":{}}"#, false),
        (429, r#"{"error":{"code":429"#, false),
        (400, "{}", false),
        (503, "{}", false),
    ] {
        let proof = authentic_http_proof_for(status, body).await;
        let kind = match status {
            429 => ProviderFailureKind::RateLimited,
            400 => ProviderFailureKind::BadRequest,
            _ => ProviderFailureKind::Server,
        };
        let rejected = TransportError::Failure {
            kind,
            status: Some(status),
            message: String::new(),
            raw: body.into(),
        };
        let mut db = database("sending");
        let accepted =
            record_http_rejection(&mut db, "start", &rejected, false, Some(&proof)).unwrap();
        assert_eq!(
            accepted.retry_safe, known_zero,
            "HTTP {status} body {body:?}"
        );
        let state: String = db
            .query_row("SELECT state FROM admission_starts", [], |row| row.get(0))
            .unwrap();
        assert_eq!(state, if known_zero { "settled" } else { "unknown" });
    }
}

#[tokio::test]
async fn upstream_pool_429_without_free_authority_keeps_charge_unresolved() {
    use squad_agents::openrouter::{ProviderFailureKind, TransportError};

    let raw = r#"{"error":{"code":429,"message":"Provider returned error","metadata":{"is_byok":false,"limit_source":"upstream_provider_shared_pool","provider_error_code":"tpm_rate_limit_exceeded","provider_name":"Baidu","raw":"Model temporarily rate-limited upstream. Please retry shortly."}}}"#;
    let proof = authentic_http_proof_for(429, raw).await;
    let rejected = TransportError::Failure {
        kind: ProviderFailureKind::RateLimited,
        status: Some(429),
        message: "Provider returned error".into(),
        raw: raw.into(),
    };
    let mut db = database("sending");
    let settlement =
        record_http_rejection(&mut db, "start", &rejected, false, Some(&proof)).unwrap();
    assert!(!settlement.retry_safe);
    let row = db
        .query_row(
            "SELECT state,outcome_status,generation_no_charge FROM admission_starts",
            [],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, u16>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(row, ("unknown".into(), 429, false));
}

#[tokio::test]
async fn upstream_pool_429_on_a_zero_priced_wire_settles_zero_instead_of_staying_unknown() {
    use squad_agents::openrouter::{ProviderFailureKind, TransportError};

    let raw = r#"{"error":{"code":429,"message":"Provider returned error","metadata":{"is_byok":false,"limit_source":"upstream_provider_shared_pool","provider_name":"Baidu","raw":"Model temporarily rate-limited upstream. Please retry shortly."}}}"#;
    let proof = authentic_http_proof_for(429, raw).await;
    let rejected = TransportError::Failure {
        kind: ProviderFailureKind::RateLimited,
        status: Some(429),
        message: "Provider returned error".into(),
        raw: raw.into(),
    };
    let mut db = database("sending");
    let tx = db.transaction().unwrap();
    let settlement =
        record_http_rejection_in(&tx, "start", &rejected, false, Some(&proof), true).unwrap();
    tx.commit().unwrap();
    assert!(settlement.retry_safe);
    let state: String = db
        .query_row("SELECT state FROM admission_starts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(state, "settled");
}

async fn authentic_http_proof() -> squad_agents::openrouter::HttpRejectionProof {
    authentic_http_proof_for(429, r#"{"error":{"code":429,"message":"Rate limited"}}"#).await
}

async fn authentic_http_proof_for(
    status: u16,
    body: &str,
) -> squad_agents::openrouter::HttpRejectionProof {
    use squad_agents::openrouter::*;
    use std::sync::{Arc, Mutex};
    struct Capture(Mutex<Option<HttpRejectionProof>>);
    impl ProviderAdmission for Capture {
        fn before_send(&self, _: &serde_json::Value) -> Result<(), TransportError> {
            Ok(())
        }
        fn observe_http_rejection(&self, proof: &HttpRejectionProof) -> Result<(), TransportError> {
            *self.0.lock().unwrap() = Some(proof.clone());
            Ok(())
        }
    }
    let server = wiremock::MockServer::start().await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .respond_with(wiremock::ResponseTemplate::new(status).set_body_string(body))
        .mount(&server)
        .await;
    let capture = Arc::new(Capture(Mutex::new(None)));
    let client = OpenRouterClient::new(&format!("{}/api/v1", server.uri()), "fixture-key")
        .unwrap()
        .with_admission_gate(capture.clone());
    let request = ChatRequest {
        model: "vendor/model".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "fixture".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 4096,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: squad_protocol::ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::DebateTurn),
    };
    use futures::StreamExt;
    client
        .stream(request, tokio_util::sync::CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    capture
        .0
        .lock()
        .unwrap()
        .take()
        .expect("actual HTTP response must create sealed proof")
}

#[test]
fn third_revision_standalone_wrong_receipt_cannot_clear_another_calls_exposure() {
    let mut db = database("unknown");
    record_provider_id(&mut db, "start", "generation-B").unwrap();
    let usage = squad_agents::openrouter::Usage {
        prompt_tokens: Some(1),
        completion_tokens: Some(1),
        total_tokens: Some(2),
        cost: Some(0.0),
        completion_tokens_details: None,
        prompt_tokens_details: None,
    };
    let wrong = ProviderReceipt::from_usage(Some("generation-A"), &usage)
        .unwrap()
        .unwrap();
    assert_eq!(
        settle(&mut db, "start", &wrong),
        Err(Refusal::ReceiptMismatch)
    );
    assert_eq!(balances(&db), (0, 10, 1, 10, 4, 4));
    assert_eq!(
        unknown_recovery(&db).unwrap()[0]
            .provider_request_id
            .as_deref(),
        Some("generation-B")
    );
    let unidentified = ProviderReceipt::from_usage(None, &usage).unwrap().unwrap();
    assert!(settle(&mut db, "start", &unidentified).is_err());
    let matching = ProviderReceipt::from_usage(Some("generation-B"), &usage)
        .unwrap()
        .unwrap();
    settle(&mut db, "start", &matching).unwrap();
    assert_eq!(balances(&db), (0, 4, 0, 4, 4, 4));
}

#[test]
fn provider_identity_unknown_and_unsent_process_kills_preserve_atomic_exposure() {
    for (operation, stages) in [
        (
            "provider-id",
            vec![
                "provider_id_start",
                "provider_id_attempt",
                "provider_id",
                "before_commit",
                "after_commit",
            ],
        ),
        (
            "provider-id-linked",
            vec![
                "provider_id_start",
                "provider_id_attempt",
                "provider_id",
                "before_commit",
                "after_commit",
            ],
        ),
        (
            "mark-unknown",
            vec![
                "provider_id_start",
                "provider_id_attempt",
                "provider_id",
                "start",
                "before_commit",
                "after_commit",
            ],
        ),
        (
            "mark-unknown-linked",
            vec![
                "provider_id_start",
                "provider_id_attempt",
                "provider_id",
                "start",
                "before_commit",
                "after_commit",
            ],
        ),
        (
            "unsent",
            vec![
                "unsent_link",
                "daily",
                "unsent_unknown",
                "unsent_prepared",
                "run",
                "job",
                "start",
                "before_commit",
                "after_commit",
            ],
        ),
        (
            "unsent-linked",
            vec![
                "unsent_reservation",
                "unsent_attempt",
                "unsent_work",
                "unsent_link",
                "daily",
                "unsent_unknown",
                "unsent_prepared",
                "run",
                "job",
                "start",
                "before_commit",
                "after_commit",
            ],
        ),
    ] {
        for stage in stages {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("killed.sqlite");
            let linked = operation.ends_with("-linked");
            let db = if linked {
                let (db, _) = linked_database();
                db.execute("UPDATE admission_starts SET state='sending'", [])
                    .unwrap();
                db
            } else {
                database("sending")
            };
            let before = lifecycle_snapshot(&db);
            db.execute("VACUUM INTO ?", [path.to_str().unwrap()])
                .unwrap();
            drop(db);
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "admission::lifecycle::tests::lifecycle_kill_child",
                    "--exact",
                    "--nocapture",
                ])
                .env("SQUAD_LIFECYCLE_KILL_DB", &path)
                .env("SQUAD_LIFECYCLE_KILL_OP", operation)
                .env("SQUAD_ADMISSION_KILL_AT", format!("lifecycle.{stage}"))
                .output()
                .unwrap();
            assert_eq!(
                result.status.code(),
                Some(73),
                "{operation}/{stage}: {} {}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let mut reopened = Connection::open(&path).unwrap();
            if stage != "after_commit" {
                assert_eq!(
                    lifecycle_snapshot(&reopened),
                    before,
                    "partial write {operation}/{stage}"
                );
            } else if operation.starts_with("unsent") {
                assert_eq!(balances(&reopened), (0, 4, 0, 4, 10, 4));
                assert_eq!(
                    reopened
                        .query_row("SELECT state FROM admission_starts", [], |r| r
                            .get::<_, String>(0))
                        .unwrap(),
                    "abandoned"
                );
                assert_eq!(
                    reopened
                        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
                        .unwrap(),
                    0
                );
                assert_eq!(
                    reopened
                        .query_row("SELECT COUNT(*) FROM reservations", [], |r| r
                            .get::<_, i64>(0))
                        .unwrap(),
                    0
                );
            } else {
                assert_eq!(balances(&reopened), (0, 10, 1, 10, 4, 4));
                assert_eq!(
                    unknown_recovery(&reopened).unwrap()[0]
                        .provider_request_id
                        .as_deref(),
                    Some("generation")
                );
                if linked {
                    assert_eq!(
                        reopened
                            .query_row("SELECT provider_request_id FROM attempts", [], |r| r
                                .get::<_, Option<String>>(0))
                            .unwrap()
                            .as_deref(),
                        Some("generation")
                    );
                }
                let state: String = reopened
                    .query_row("SELECT state FROM admission_starts", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(
                    state,
                    if operation.starts_with("mark-") {
                        "unknown"
                    } else {
                        "sending"
                    }
                );
            }
            let recovery = restore_admission(&mut reopened).unwrap();
            assert_eq!(
                recovery.len(),
                usize::from(!(stage == "after_commit" && operation.starts_with("unsent")))
            );
            assert_eq!(balances(&reopened).2, recovery.len() as i64);
            // Restoration returns only choices and preserves any possibly sent
            // amount; no provider client or reconstructible permit is involved.
        }
    }
}
fn lifecycle_snapshot(db: &Connection) -> String {
    let mut tables = Vec::new();
    for table in [
        "admission_starts",
        "admission_jobs",
        "admission_runs",
        "attempts",
        "reservations",
        "spend_daily",
    ] {
        let mut statement = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = statement.column_count();
        let rows = statement
            .query_map([], |row| {
                Ok((0..columns)
                    .map(|column| format!("{:?}", row.get_ref(column).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        tables.push(rows);
    }
    format!("{tables:?}")
}

#[test]
fn native_receipts_trim_the_contest_pool_in_the_settlement_transaction() {
    const DAY: &str = "2026-12-04";
    for (cap, first, last, prior_zero) in [
        (64_000_i64, 45, 45, false),
        (240, 45, 45, false),
        (240, 45, 1, false),
        (64_000, 7, 7, true),
    ] {
        let revocable = cap == 240 && last == 1;
        let both_sent = cap == 240 && !revocable;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("contest-receipts.sqlite");
        let mut db = Connection::open(&path).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let (contest, plan) = contest_receipt_fixture(&db, cap, prior_zero, revocable);
        if both_sent {
            db.execute(
                "UPDATE admission_starts SET state='sending',sent_at=prepared_at
                 WHERE start_id IN ('send-5','send-6')",
                [],
            )
            .unwrap();
        }

        for (start, charge, spent, calls) in [
            (
                "send-5",
                first,
                180 + first,
                if prior_zero || revocable { 0 } else { 1 },
            ),
            ("send-6", last, 180 + first + last, 0),
        ] {
            let tx = db.transaction().unwrap();
            settle_in(&tx, start, &receipt(charge, start)).unwrap();
            let daily = squad_store::accounting::daily(&tx, DAY).unwrap();
            assert_eq!(daily.spent_micros, spent);
            assert_eq!(daily.unknown_calls, calls);
            assert_eq!(
                daily.reserved_micros,
                if cap == 240 {
                    i64::from(calls) * 19
                } else {
                    cap - spent
                }
            );
            let remainder: i64 = tx
                .query_row("SELECT amount_micros FROM reservations", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(
                remainder,
                if cap == 240 {
                    0
                } else {
                    cap - spent - i64::from(calls) * 19
                }
            );
            assert_eq!(
                squad_store::accounting::refresh_capped_plan_pool(
                    &tx, contest, plan, DAY, 1_000_000,
                )
                .unwrap(),
                remainder,
            );
            let recorded: Vec<(String, String)> =
                {
                    let mut rows = tx.prepare(
                    "SELECT json_extract(map_json,'$.code'),json_extract(map_json,'$.startId')
                     FROM contest_private_maps WHERE contest_id=?",
                ).unwrap();
                    rows.query_map([contest.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
                        .unwrap()
                        .collect::<rusqlite::Result<_>>()
                        .unwrap()
                };
            assert_eq!(
                recorded,
                if cap == 240 {
                    vec![("COST_EXCEEDED_APPROVAL".to_owned(), "send-5".to_owned())]
                } else {
                    vec![]
                }
            );
            tx.commit().unwrap();
            if both_sent && start == "send-5" {
                drop(db);
                db = Connection::open(&path).unwrap();
                assert_eq!(restore_admission(&mut db).unwrap().len(), 1);
                let reopened = squad_store::accounting::daily(&db, DAY).unwrap();
                assert_eq!((reopened.spent_micros, reopened.reserved_micros), (225, 19));
            }
            if revocable {
                let state: String = db
                    .query_row(
                        "SELECT state FROM admission_starts WHERE start_id='send-6'",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                assert_eq!(state, "abandoned");
                assert_eq!(
                    squad_store::accounting::daily(&db, DAY)
                        .unwrap()
                        .spent_micros
                        + squad_store::accounting::daily(&db, DAY)
                            .unwrap()
                            .reserved_micros,
                    225
                );
                break;
            }
        }
        if revocable {
            continue;
        }
        assert!(
            !settle(&mut db, "send-6", &receipt(last, "send-6"))
                .unwrap()
                .changed
        );
        assert_eq!(
            squad_store::accounting::daily(&db, DAY)
                .unwrap()
                .spent_micros,
            180 + first + last
        );
    }
}

fn contest_receipt_fixture(
    db: &Connection,
    cap: i64,
    prior_zero: bool,
    revocable: bool,
) -> (squad_protocol::ContestId, squad_protocol::PlanId) {
    const DAY: &str = "2026-12-04";
    let unknown = if prior_zero {
        0
    } else if revocable {
        1
    } else {
        2
    };
    let funded = if prior_zero { 180 } else { 218 };
    let contest = squad_protocol::ContestId::new();
    let plan = squad_protocol::PlanId::new();
    db.execute(
            "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json)
             VALUES(?,'tournament',1,1,'{}',1,?,?)",
            params![contest.to_string(), plan.to_string(),
                serde_json::json!({"base":{"settings":{"remainingBudgetCapMicros":cap}}}).to_string()],
        ).unwrap();
    db.execute("INSERT INTO admission_runs VALUES('run',NULL,?)", [funded])
        .unwrap();
    db.execute(
        "INSERT INTO spend_daily VALUES(?,180,?,?)",
        params![DAY, cap - 180, unknown],
    )
    .unwrap();
    db.execute(
            "INSERT INTO reservations(reservation_id,day,amount_usd,amount_micros,unresolved,contest_id,plan_id,epoch)
             VALUES(?,?,?,?,0,?,?,1)",
            params![format!("plan:{plan}"), DAY, (cap-funded) as f64 / 1e6, cap-funded, contest.to_string(), plan.to_string()],
        ).unwrap();
    for (index, (bound, settled)) in [
        (0, Some(0)),
        (18, Some(45)),
        (18, Some(45)),
        (18, Some(45)),
        (17, Some(45)),
        (19, prior_zero.then_some(0)),
        (19, prior_zero.then_some(0)),
    ]
    .into_iter()
    .enumerate()
    {
        let work = squad_protocol::WorkId::new().to_string();
        let start = format!("send-{index}");
        let prepared = revocable && index == 6;
        let state = if prepared {
            db.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day) VALUES('run','job','quote','{}',19,0,0,'paid',1,?)",[DAY]).unwrap();
            "prepared"
        } else if settled.is_some() {
            "settled"
        } else {
            "unknown"
        };
        db.execute(
                "INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,
                  unresolved,contest_id,reported_cost_micros,settled_cost_micros)
                 VALUES(?,1,1,'alice','alice','test/model',?,'2026-12-04T00:00:00Z','unknown',?,?,?,?)",
                params![work,DAY,state=="unknown",contest.to_string(),settled,settled],
            ).unwrap();
        db.execute(
                "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,
                 state,prepared_at,generation_work_id,generation_attempt,settled_cost_micros,provider_request_id)
                 VALUES(?,'run','job',?,'quote',?,? ,?,'2026-12-04T00:00:00Z',?,1,?,?)",
                params![start,start,if prior_zero && index>=5 {220}else{bound},DAY,state,work,settled,(!prepared).then_some("generation")],
            ).unwrap();
    }

    (contest, plan)
}

fn traceable_contest_settlement(db: &Connection) {
    let (contest, plan) = contest_receipt_fixture(db, 240, false, true);
    let trigger = squad_protocol::EventId::new();
    db.execute(
        "INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,
             recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size)
         VALUES(1,?,'main',1,1,'user.message',?,'me','[\"alice\"]','{}',
             '2026-12-04T00:00:00Z','2026-12-04T00:00:00Z',1,0,1)",
        params![trigger.to_string(), trigger.to_string()],
    )
    .unwrap();
    let work: String = db
        .query_row(
            "SELECT generation_work_id FROM admission_starts WHERE start_id='send-6'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let owner =
        squad_protocol::ExecutorKey::Member(squad_protocol::MemberNick::new("alice").unwrap());
    let metadata = serde_json::json!({"nativeGenerations":{"1":{
        "version":1,"fence":1,"epoch":1,"owner":owner,"model":"test/model",
        "day":"2026-12-04","boundMicros":20,"choice":"paid",
        "terminal":false,"activeStart":"send-6","pending":null,"returned":[]
    }}});
    db.execute(
        "INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,
            message_id,in_reply_to_message_id,history_through,attempt,status,epoch,scheduling_meta,contest_id)
         VALUES(?,'reply','alice','alice',1,?,?,?,1,1,'queued',1,?,?)",
        params![work, trigger.to_string(), squad_protocol::MessageId::new().to_string(),
            squad_protocol::MessageId::new().to_string(), metadata.to_string(), contest.to_string()],
    ).unwrap();
    db.execute(
        "UPDATE reservations SET amount_micros=21,amount_usd=0.000021 WHERE reservation_id=?",
        [format!("plan:{plan}")],
    )
    .unwrap();
    db.execute(
        "INSERT INTO reservations(reservation_id,day,amount_usd,amount_micros,unresolved,
            work_id,attempt,contest_id,plan_id,epoch)
         VALUES(?,'2026-12-04',0.000001,1,0,?,1,?,?,1)",
        params![
            format!("attempt:{work}:1"),
            work,
            contest.to_string(),
            plan.to_string()
        ],
    )
    .unwrap();
}

#[test]
fn contest_receipt_pool_latch_and_unsent_revocation_share_one_commit() {
    let launch = |path: &std::path::Path, write: Option<usize>, stage: Option<&str>| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "admission::lifecycle::tests::lifecycle_kill_child",
                "--nocapture",
            ])
            .env("SQUAD_LIFECYCLE_KILL_DB", path)
            .env("SQUAD_LIFECYCLE_KILL_OP", "contest-trim");
        if let Some(write) = write {
            command.env("SQUAD_LIFECYCLE_SQL_WRITE", write.to_string());
        }
        if let Some(stage) = stage {
            command.env("SQUAD_ADMISSION_KILL_AT", format!("lifecycle.{stage}"));
        }
        command.output().unwrap()
    };
    let baseline = tempfile::tempdir().unwrap();
    let path = baseline.path().join("contest-trim.sqlite");
    let mut db = Connection::open(&path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    traceable_contest_settlement(&db);
    drop(db);
    let output = launch(&path, None, None);
    assert!(output.status.success(), "{output:?}");
    let writes: Vec<String> =
        serde_json::from_slice(&std::fs::read(path.with_extension("writes")).unwrap()).unwrap();
    for needle in [
        "UPDATE attempts",
        "INSERT INTO contest_private_maps",
        "state='abandoned'",
        "UPDATE reservations SET amount_micros=0",
    ] {
        assert!(
            writes.iter().any(|sql| sql.contains(needle)),
            "{needle}: {writes:?}"
        );
    }
    for (write, stage) in (1..=writes.len())
        .map(|n| (Some(n), None))
        .chain([(None, Some("before_commit")), (None, Some("after_commit"))])
    {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("contest-trim.sqlite");
        let mut db = Connection::open(&path).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        traceable_contest_settlement(&db);
        let before = lifecycle_snapshot(&db);
        drop(db);
        let output = launch(&path, write, stage);
        assert_eq!(
            output.status.code(),
            Some(73),
            "{write:?}/{stage:?}: {output:?}"
        );
        let committed = stage == Some("after_commit");
        let db = Connection::open(&path).unwrap();
        if !committed {
            assert_eq!(lifecycle_snapshot(&db), before);
        }
        drop(db);
        for _ in 0..2 {
            let mut db = Connection::open(&path).unwrap();
            restore_admission(&mut db).unwrap();
            let latch: i64 = db.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key='billing.approval.exceeded'",
                [], |r| r.get(0),
            ).unwrap();
            let spend = squad_store::accounting::daily(&db, "2026-12-04").unwrap();
            assert_eq!(
                (spend.spent_micros, spend.reserved_micros, latch),
                if committed { (225, 0, 1) } else { (180, 40, 0) }
            );
            let wire: String = db
                .query_row(
                    "SELECT state FROM admission_starts WHERE start_id='send-6'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(wire, "abandoned");
        }
    }
}

#[test]
fn daily_limited_pool_does_not_latch_an_approval_after_a_late_correction() {
    const FIRST: &str = "2026-12-04";
    const TIGHT: &str = "2026-12-05";
    const NEXT: &str = "2026-12-06";
    const LIMIT: i64 = 100_000;
    let mut db = Connection::open_in_memory().unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    let (contest, plan) = contest_receipt_fixture(&db, 64_000, true, false);
    db.execute(
        "INSERT INTO spend_daily VALUES(?, ?, 0, 0)",
        params![TIGHT, LIMIT - 10],
    )
    .unwrap();

    let tx = db.transaction().unwrap();
    assert_eq!(
        squad_store::accounting::refresh_capped_plan_pool(&tx, contest, plan, TIGHT, LIMIT)
            .unwrap(),
        10
    );
    settle_in(&tx, "send-5", &receipt(45, "send-5")).unwrap();
    let earlier = squad_store::accounting::daily(&tx, FIRST).unwrap();
    let tight = squad_store::accounting::daily(&tx, TIGHT).unwrap();
    assert_eq!(
        (
            earlier.spent_micros,
            earlier.reserved_micros,
            earlier.unknown_calls
        ),
        (225, 0, 0)
    );
    assert_eq!(
        (
            tight.spent_micros,
            tight.reserved_micros,
            tight.unknown_calls
        ),
        (LIMIT - 10, 0, 0)
    );
    let latched: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key='billing.approval.exceeded')",
        [contest.to_string()], |row| row.get(0),
    ).unwrap();
    assert!(
        !latched,
        "a daily funding shortfall cannot consume the unused approval"
    );
    let daily_error = squad_store::accounting::admit(&tx, TIGHT, 19, LIMIT).unwrap_err();
    assert_eq!(
        daily_error.domain_code(),
        Some(squad_protocol::ErrorCode::DAILY_MAX_REACHED)
    );
    assert_eq!(
        squad_store::accounting::refresh_capped_plan_pool(&tx, contest, plan, NEXT, LIMIT).unwrap(),
        64_000 - 225
    );
    tx.commit().unwrap();
}
