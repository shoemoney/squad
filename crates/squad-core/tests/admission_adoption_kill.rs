//! Process-termination proof for every native admission adoption write.
//! Hooks use SQLite tracing on the actual owned connection, not simulated grants.
mod support;

use futures::StreamExt;
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient};
use squad_core::admission::{
    AdmissionDecision, AdmissionOwner, AdmissionPolicy, AdmissionRequest, DispatchContract,
    DispatchSpec, JobContract, RunBudget, RunPermit, decide_admission,
};
use squad_protocol::*;
use squad_store::accounting;
use support::*;
use tokio_util::sync::CancellationToken;

fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    }
}

async fn claim_without_start(f: &Fixture, work: WorkId, member: &str) -> ExecutionGrant {
    let result = f
        .bus
        .executor_submit(ExecutorKey::Member(nick(member)))
        .submit(ExecutorRequest::Claim { work_id: work })
        .await;
    let RequestResult::Internal(InternalResult::Claimed(grant)) = result else {
        panic!("claim native queued work without starting it: {result:?}");
    };
    grant
}

fn dispatch_spec(db: &rusqlite::Connection, grant: &ExecutionGrant, scope: String) -> DispatchSpec {
    let (context, max_output, supported): (i64, Option<i64>, String) = db
        .query_row(
            "SELECT context_length,max_output,supported_params_json FROM catalog WHERE slug=?",
            [grant.binding.model.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let supported: Vec<String> = serde_json::from_str(&supported).unwrap();
    DispatchSpec {
        job_id: grant.work.work_id.to_string(),
        scope,
        request: ChatRequest {
            model: grant.binding.model.to_string(),
            messages: vec![ChatMessage {
                role: "user".into(),
                name: None,
                content: "Bridge this exact paid request into its native attempt hold.".into(),
            }],
            visible_ceiling: 16,
            published_output_limit: u32::try_from(max_output.unwrap_or(context).min(context))
                .unwrap(),
            supports_reasoning: supported.iter().any(|value| value == "reasoning"),
            supports_structured_output: supported.iter().any(|value| value == "response_format")
                && supported.iter().any(|value| value == "structured_outputs"),
            reasoning_effort: grant.binding.effort,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::OrdinaryReply,
        },
    }
}

fn funded_invocation(f: &Fixture, grant: &ExecutionGrant, scope: String) -> (RunPermit, i64) {
    let grant = grant.clone();
    f.store
        .call(move |db| {
            let dispatch = DispatchContract::build(db, dispatch_spec(db, &grant, scope)).unwrap();
            let amount = i64::try_from(dispatch.quote().upper_bound_micros()).unwrap();
            assert!(
                amount > 0,
                "the bridge fixture must fund a genuinely paid bound"
            );
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            let mut run =
                RunBudget::open(db, &format!("bridge:{}", grant.work.work_id), Some(10_000))
                    .unwrap();
            let p = policy();
            let request =
                AdmissionRequest::Job(JobContract::build(vec![dispatch.clone()]).unwrap());
            let AdmissionDecision::NeedsApproval { review, .. } =
                decide_admission(db, &mut run, request, &p, None)
            else {
                panic!("a positive job above the zero threshold requires review");
            };
            assert_eq!(accounting::daily(db, &day)?.reserved_micros, 0);
            let token = review.accept(db).unwrap();
            let request =
                AdmissionRequest::Job(JobContract::build(vec![dispatch.clone()]).unwrap());
            let AdmissionDecision::Run(funding) =
                decide_admission(db, &mut run, request, &p, Some(token))
            else {
                panic!("accepted exact job must fund its one hold");
            };
            drop(funding);
            assert_eq!(accounting::daily(db, &day)?.reserved_micros, amount);
            let AdmissionDecision::Run(permit) = decide_admission(
                db,
                &mut run,
                AdmissionRequest::Invocation(dispatch),
                &p,
                None,
            ) else {
                panic!("the invocation transfers the already funded job hold");
            };
            let daily = accounting::daily(db, &day)?;
            assert_eq!(
                (
                    daily.spent_micros,
                    daily.reserved_micros,
                    daily.unknown_calls
                ),
                (0, amount, 0)
            );
            let native_starts: i64 =
                db.query_row("SELECT COUNT(*) FROM attempts", [], |row| row.get(0))?;
            let native_holds: i64 = db.query_row(
                "SELECT COUNT(*) FROM reservations WHERE attempt IS NOT NULL",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(
                (native_starts, native_holds),
                (0, 0),
                "funding is not a native provider start"
            );
            Ok((permit, amount))
        })
        .unwrap()
}

fn canonical_scope(grant: &ExecutionGrant) -> String {
    format!("work:{}:attempt:{}", grant.work.work_id, grant.work.attempt)
}

#[tokio::test]
async fn adoption_kill_child() {
    let Some(path) = std::env::var_os("SQUAD_ADOPTION_KILL_DB") else {
        return;
    };
    let stage = std::env::var("SQUAD_ADOPTION_KILL_STAGE").unwrap();
    let f = Fixture::new(1, 1_000_000).await;
    f.use_paid_prices();
    let work = f
        .send("@member0 actual leased adoption kill boundary")
        .await[0];
    let grant = claim_without_start(&f, work, "member0").await;
    let (permit, amount) = funded_invocation(&f, &grant, canonical_scope(&grant));
    assert!(amount > 0);
    let bound = permit.bind_work(grant).unwrap();
    // Copy the fully checkpointed native fixture into the parent's durable
    // directory. All grant/lease/template facts are genuine unchanged rows.
    f.store.close();
    std::fs::copy(f.dir.path().join("room.sqlite"), &path).unwrap();
    std::fs::remove_dir_all(f.dir.path()).unwrap();
    let store = squad_store::Store::open(&path).unwrap();
    let stage_for_trace = stage.clone();
    store
        .call(move |db| {
            use rusqlite::trace::{TraceEvent, TraceEventCodes};
            db.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT | TraceEventCodes::SQLITE_TRACE_PROFILE,
                Some(move |event: TraceEvent<'_>| {
                    let (sql, profile) = match event {
                        TraceEvent::Stmt(_, sql) => (sql.to_string(), false),
                        TraceEvent::Profile(statement, _) => (statement.sql().into_owned(), true),
                        _ => return,
                    };
                    let stop = if profile {
                        stage_for_trace == "after_commit"
                            && sql.trim().eq_ignore_ascii_case("COMMIT")
                    } else {
                        match stage_for_trace.as_str() {
                            "before_attempt" => sql.starts_with("INSERT INTO attempts("),
                            "after_attempt" => sql.starts_with("INSERT INTO reservations("),
                            "after_reservation" => {
                                sql.starts_with("UPDATE work SET provider_may_have_started=1")
                            }
                            "after_work" => sql.starts_with("UPDATE admission_starts SET work_id="),
                            "adopt_complete" => {
                                sql.starts_with("INSERT OR IGNORE INTO spend_daily VALUES")
                            }
                            "after_unknown" => {
                                sql.starts_with("UPDATE admission_starts SET state='sending'")
                            }
                            "before_commit" => sql.trim().eq_ignore_ascii_case("COMMIT"),
                            _ => false,
                        }
                    };
                    if stop {
                        std::process::exit(73);
                    }
                }),
            )?;
            Ok(())
        })
        .unwrap();
    let owner = AdmissionOwner::new(store, policy());
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
    let stream = bound
        .start_provider(&owner, &client, CancellationToken::new())
        .unwrap();
    let _ = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        stream.collect::<Vec<_>>(),
    )
    .await;
    panic!("actual SQL checkpoint {stage} was never reached");
}

#[test]
fn every_native_adoption_write_is_atomic_across_process_termination() {
    for stage in [
        "before_attempt",
        "after_attempt",
        "after_reservation",
        "after_work",
        "adopt_complete",
        "after_unknown",
        "before_commit",
        "after_commit",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("killed-adoption.sqlite");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "adoption_kill_child", "--nocapture"])
            .env("SQUAD_ADOPTION_KILL_DB", &path)
            .env("SQUAD_ADOPTION_KILL_STAGE", stage)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(73),
            "{stage}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let mut db = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(
            db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok",
            "{stage}"
        );
        let (amount, state, linked, attempt, consumed): (
            i64,
            String,
            Option<String>,
            Option<i64>,
            i64,
        ) = db
            .query_row(
                "SELECT amount_micros,state,work_id,attempt,consumed FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
        assert!(amount > 0);
        let (spent, reserved, unknown): (i64, i64, i64) = db
            .query_row(
                "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        let (attempts,reservations,native_amount,work_started):(i64,i64,i64,i64)=db.query_row(
            "SELECT (SELECT COUNT(*) FROM attempts),(SELECT COUNT(*) FROM reservations WHERE attempt IS NOT NULL),(SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE attempt IS NOT NULL),(SELECT COUNT(*) FROM work WHERE provider_may_have_started=1)",[],
            |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
        let debit: i64 = db
            .query_row("SELECT debited_micros FROM admission_runs", [], |r| {
                r.get(0)
            })
            .unwrap();
        let (remaining, held): (i64, i64) = db
            .query_row(
                "SELECT remaining_micros,held_micros FROM admission_jobs",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            (spent, reserved, debit, remaining, held),
            (0, amount, amount, 0, 0),
            "{stage}: no duplicate cash exposure or partial cap debit"
        );
        if stage == "after_commit" {
            assert_eq!((state.as_str(), consumed, unknown), ("sending", 1, 1));
            assert_eq!(
                (attempts, reservations, native_amount, work_started),
                (1, 1, amount, 1)
            );
            let linked = linked.expect("complete adoption must link work");
            assert_eq!(attempt, Some(1));
            let matched:i64=db.query_row("SELECT COUNT(*) FROM attempts a JOIN reservations r ON r.work_id=a.work_id AND r.attempt=a.attempt WHERE a.work_id=? AND a.attempt=? AND a.outcome='unknown' AND a.unresolved=1 AND a.reported_cost_micros IS NULL AND r.amount_micros=?",rusqlite::params![linked,attempt,amount],|r|r.get(0)).unwrap();
            assert_eq!(
                matched, 1,
                "fully committed adoption owns one exact native hold"
            );
        } else {
            assert_eq!(
                (state.as_str(), consumed, unknown),
                ("prepared", 0, 0),
                "{stage}"
            );
            assert_eq!((linked, attempt), (None, None), "{stage}");
            assert_eq!(
                (attempts, reservations, native_amount, work_started),
                (0, 0, 0, 0),
                "{stage}: every native adoption write must roll back"
            );
        }
        let recovery = squad_core::admission::restore_admission(&mut db).unwrap();
        let after: (String, i64, i64) = db.query_row("SELECT s.state,(SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily),(SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily) FROM admission_starts s", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
        if stage == "after_commit" {
            assert_eq!(
                recovery.len(),
                1,
                "restore offers recovery, never a send permit"
            );
            assert_eq!(after, ("unknown".into(), amount, 1));
        } else {
            assert!(recovery.is_empty());
            assert_eq!(after, ("abandoned".into(), 0, 0));
        }
    }
}
