mod support;
use squad_protocol::*;
use std::time::Duration;
use support::{fake_openrouter::*, *};

// Keep the original completion requirement and ten-second allowance. Capture a
// failed state once, before the eventual timeout can hide its first cause.
async fn until_judge_completed_with_diagnostics(f: &Fixture, id: WorkId, label: &'static str) {
    let mut printed = false;
    let result = squad_test_support::timeout(Duration::from_secs(10), "mod.rs::until", async {
        loop {
            let status = f.status(id);
            if status == WorkStatus::Completed {
                break;
            }
            if !printed && matches!(status, WorkStatus::Failed | WorkStatus::Cancelled) {
                judge_retry_diagnostic(f, id, label, "first terminal failure").await;
                printed = true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    if result.is_err() && !printed {
        judge_retry_diagnostic(f, id, label, "completion timeout").await;
    }
    result.unwrap();
}

async fn judge_retry_diagnostic(f: &Fixture, id: WorkId, label: &str, reason: &str) {
    let durable = f.store.call(|db| {
        let tx = db.transaction()?;
        let mut saved = serde_json::Map::new();
        for (name, sql) in [
            ("attempts", "SELECT * FROM attempts ORDER BY rowid"),
            ("work", "SELECT work_id,kind,target,attempt,status,error_json,scheduling_meta FROM work ORDER BY rowid"),
            ("judge_repairs", "SELECT * FROM judge_repairs ORDER BY rowid"),
            ("mode_repairs", "SELECT * FROM mode_repairs ORDER BY rowid"),
            ("reservations", "SELECT * FROM reservations ORDER BY rowid"),
            ("spend_daily", "SELECT * FROM spend_daily ORDER BY rowid"),
            ("admission_runs", "SELECT * FROM admission_runs ORDER BY rowid"),
            ("admission_jobs", "SELECT * FROM admission_jobs ORDER BY rowid"),
            ("admission_approvals", "SELECT * FROM admission_approvals ORDER BY rowid"),
            ("admission_starts", "SELECT * FROM admission_starts ORDER BY rowid"),
            ("public_work_and_errors", "SELECT seq,kind,payload FROM events WHERE kind='error' OR kind LIKE 'work%' ORDER BY seq"),
        ] {
            let mut query = tx.prepare(sql)?;
            let columns: Vec<String> = query.column_names().map(str::to_owned).collect();
            let rows = query.query_map([], |row| {
                let mut object = serde_json::Map::new();
                for (i, column) in columns.iter().enumerate() {
                    use rusqlite::types::ValueRef;
                    let value = match row.get_ref(i)? {
                        ValueRef::Null => serde_json::Value::Null,
                        ValueRef::Integer(n) => n.into(),
                        ValueRef::Real(n) => serde_json::json!(n),
                        ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned().into(),
                        ValueRef::Blob(bytes) => serde_json::json!(bytes),
                    };
                    object.insert(column.clone(), value);
                }
                Ok(serde_json::Value::Object(object))
            })?.collect::<Result<Vec<_>, _>>()?;
            saved.insert(name.to_owned(), rows.into());
        }
        Ok(serde_json::Value::Object(saved))
    }).unwrap();
    let http: Vec<_> = f
        .fake
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, request)| {
            serde_json::json!({
                "request":index+1,
                "method":request.method.as_str(),
                "url":request.url.as_str(),
                "body":serde_json::from_slice::<serde_json::Value>(&request.body)
                    .unwrap_or_else(|_| String::from_utf8_lossy(&request.body).into_owned().into()),
            })
        })
        .collect();
    eprintln!("JUDGE_RETRY_DIAGNOSTIC {}", serde_json::to_string_pretty(&serde_json::json!({
        "test":label,
        "reason":reason,
        "workId":id.to_string(),
        "expectedCompletionPosts":3,
        "scriptedResponses":["HTTP 429 Retry-After: 0","HTTP 429 Retry-After: 0","HTTP 200 valid judge response"],
        "durable":durable,
        "httpSequence":http,
    })).unwrap());
}

// Inspect the store at HTTP acceptance: a successful final state alone must
// not hide a second POST that raced ahead of its previous rejection commit.
async fn traced_judge_rejections(
    f: &Fixture,
    id: WorkId,
    responses: Vec<wiremock::ResponseTemplate>,
) {
    #[derive(Clone)]
    struct Responses {
        store: squad_store::Store,
        id: WorkId,
        next: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        responses: Vec<wiremock::ResponseTemplate>,
    }
    impl wiremock::Respond for Responses {
        fn respond(&self, _: &wiremock::Request) -> wiremock::ResponseTemplate {
            let index = self.next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            assert!(
                index < self.responses.len(),
                "judge may not buy an extra physical request"
            );
            let id = self.id;
            self.store.call(move |db| {
                let attempt: u32 = db.query_row(
                    "SELECT attempt FROM work WHERE work_id=?",
                    [id.to_string()], |r| r.get(0),
                )?;
                assert_eq!(attempt, 1, "throttling keeps one logical generation");
                let sends: (i64, i64) = db.query_row(
                    "SELECT count(*), coalesce(sum(state='settled' AND outcome_status=429 AND settled_cost_micros=0 AND generation_no_charge=1 AND provider_request_id IS NULL),0) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=?",
                    rusqlite::params![id.to_string(), attempt], |r| Ok((r.get(0)?,r.get(1)?)),
                )?;
                assert_eq!(sends, (index as i64 + 1, index as i64),
                    "every earlier rejection is durably settled before accepting the next POST");
                let ordinal: i64 = db.query_row(
                    "SELECT max(attempt_no) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=?",
                    rusqlite::params![id.to_string(), attempt], |r| r.get(0),
                )?;
                assert_eq!(ordinal, index as i64 + 1);
                Ok(())
            }).unwrap();
            self.responses[index].clone()
        }
    }
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path("/api/v1/chat/completions"))
        .respond_with(Responses {
            store: f.store.clone(),
            id,
            next: Default::default(),
            responses,
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
}

#[tokio::test]
async fn fresh_cases_have_two_messages_no_personas_or_foreign_material_and_high_effort() {
    let f = Fixture::new(2, 20_000_000).await;
    f.fake
        .completions(vec![free_form_case("ruling A"), free_form_case("ruling B")])
        .await;
    let (a, _) = f.standalone("A_CANARY");
    let (b, _) = f.standalone("B_CANARY");
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(a) == WorkStatus::Completed && f.status(b) == WorkStatus::Completed)
        .await;
    assert_eq!(f.counts().2, 90);
    for body in f.fake.captured_bodies().await {
        assert_eq!(body["messages"].as_array().unwrap().len(), 2);
        assert_eq!(body["messages"][1]["name"], "squad");
        assert_eq!(body["reasoning"]["max_tokens"], 8192);
        let text = body.to_string();
        assert_ne!(text.contains("A_CANARY"), text.contains("B_CANARY"));
        assert!(!text.contains("PERSONA_"));
    }
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn invalid_round_repair_is_private_and_next_attempt_is_a_distinct_charge() {
    let f = Fixture::new(2, 20_000_000).await;
    f.fake
        .completions(vec![
            streaming("PRIVATE_REJECTED_OUTPUT", "stop"),
            tied_round_score("member0", "member1"),
        ])
        .await;
    let (id, case) = f.round_case();
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(id) == WorkStatus::Completed).await;
    assert_eq!(f.counts(), (0, 2, 90));
    let requests = f.fake.captured_bodies().await;
    assert_eq!(requests.len(), 2);
    assert!(!requests[0].to_string().contains("PRIVATE_REJECTED_OUTPUT"));
    assert!(requests[1].to_string().contains("PRIVATE_REJECTED_OUTPUT"));
    for body in requests {
        assert_eq!(body["reasoning"]["max_tokens"], 1024);
        assert_eq!(body["messages"].as_array().unwrap().len(), 2);
    }
    let repair = f
        .store
        .call(move |db| squad_store::judge_repairs::get(db, id, 2, case))
        .unwrap()
        .unwrap();
    assert_eq!(repair.rejected_output, "PRIVATE_REJECTED_OUTPUT");
    assert_eq!(
        f.store
            .call(|db| Ok(db.query_row(
                "SELECT COUNT(*) FROM history WHERE instr(content,'PRIVATE_REJECTED_OUTPUT')>0",
                [],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        0
    );

    let proof_work = id;
    let private_proof: String = f
        .store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=?",
                [proof_work.to_string()],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert!(
        private_proof.contains("PRIVATE_REJECTED_OUTPUT"),
        "private durable result proof is retained for repair/recovery"
    );
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    assert!(
        !serde_json::to_string(&events)
            .unwrap()
            .contains("PRIVATE_REJECTED_OUTPUT")
    );
    let error = f
        .store
        .call(move |db| Ok(squad_store::work::record(db, id)?.unwrap().error))
        .unwrap();
    assert!(error.is_none());
    assert_eq!(
        f.store
            .call(|db| Ok(db.query_row(
                "SELECT COUNT(*) FROM history WHERE content LIKE '%PRIVATE_REJECTED_OUTPUT%'",
                [],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        0
    );
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn judges_retry_rate_limits_and_cancel_queued_and_active_calls() {
    let f = Fixture::new(2, 20_000_000).await;
    let (id, _) = f.standalone("rate");
    traced_judge_rejections(
        &f,
        id,
        vec![
            rate_limited("0"),
            rate_limited("0"),
            free_form_case("Recovered ruling"),
        ],
    )
    .await;
    let runtime = f.start(OpenMode::Interactive);
    until_judge_completed_with_diagnostics(
        &f,
        id,
        "judges_retry_rate_limits_and_cancel_queued_and_active_calls",
    )
    .await;
    assert_eq!(f.fake.captured_bodies().await.len(), 3);
    runtime.shutdown().await.unwrap();

    let f = Fixture::new(2, 20_000_000).await;
    f.fake
        .completions(vec![delayed(Duration::from_secs(3))])
        .await;
    let (active, _) = f.round_case();
    let (queued, _) = f.standalone("queued");
    let mut runtime = f.start(OpenMode::OneShot);
    runtime.ready().await.unwrap();
    runtime.wake(&[active]);
    f.until(|| f.counts().1 == 1).await;
    squad_test_support::timeout(
        Duration::from_secs(3),
        "agents_judge.rs::judges_retry_rate_limits_and_cancel_queued_and_active_calls",
        async {
            while f.fake.captured_bodies().await.is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    f.bus
        .send(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    f.until(|| {
        f.status(active) == WorkStatus::Cancelled && f.status(queued) == WorkStatus::Cancelled
    })
    .await;
    runtime.shutdown().await.unwrap();
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    assert_eq!(f.counts().1, 1);
}

#[tokio::test]
async fn round_exhaustion_is_unscored_and_daily_limit_can_refuse_only_the_repair_call() {
    for (limit, expected_attempts) in [(20_000_000, 2), (45, 1)] {
        let mut f = Fixture::new(2, limit).await;
        f.use_paid_prices();
        pin_saved_catalog_pricing(&mut f);
        f.fake
            .completions(vec![malformed_round_score(), malformed_round_score()])
            .await;
        let (id, _) = f.round_case();
        let runtime = f.start(OpenMode::Interactive);
        f.until(|| f.status(id) == WorkStatus::Failed).await;
        assert_eq!(f.counts().1, expected_attempts);
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            expected_attempts as usize
        );
        let scores = f
            .store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT COUNT(*) FROM round_scores WHERE scores_json IS NULL",
                    [],
                    |r| r.get::<_, i64>(0),
                )?)
            })
            .unwrap();
        assert_eq!(scores, i64::from(expected_attempts == 2));
        runtime.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn stale_round_results_are_rejected_and_late_accounting_remains_payable() {
    let f = Fixture::new(2, 20_000_000).await;
    let (id, case) = f.round_case();
    let owner = ExecutorKey::Case(case);
    let grant = f.claim(id, owner.clone()).await;
    f.bus
        .send(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    let submit = f.bus.executor_submit(owner);
    let work = &grant.work;
    let result = ExecutorRequest::Result {
        work_id: id,
        attempt: work.attempt,
        fence: grant.fence,
        epoch: grant.epoch,
        output: EnvelopePayload::DebateRoundScore(DebateRoundScore {
            debate_id: work.debate_id.unwrap(),
            case_id: case,
            round: 1,
            scores: Some(std::collections::BTreeMap::from([
                (
                    nick("member0"),
                    RoundScore {
                        score: 7,
                        reason: "good".into(),
                    },
                ),
                (
                    nick("member1"),
                    RoundScore {
                        score: 7,
                        reason: "good".into(),
                    },
                ),
            ])),
            tally: std::collections::BTreeMap::new(),
            reason: None,
        }),
    };
    assert!(
        matches!(submit.submit(result).await,RequestResult::Rejected{error,..} if error.code == ErrorCode::STALE_WORK_ATTEMPT)
    );
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(0.000045))
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    assert_eq!(f.counts().2, 45);
}

#[tokio::test]
async fn repairs_survive_recovery_and_round_boundaries_remain_frozen() {
    let f = Fixture::new(2, 20_000_000).await;
    let (id, case) = f.round_case();
    let grant = f.claim(id, ExecutorKey::Case(case)).await;
    let mut error = squad_core::router::error(
        ErrorCode::JUDGE_INVALID_VERDICT,
        "Judge output failed validation",
    );
    error.work_id = Some(id);
    error.case_id = Some(case);
    error.debate_id = grant.work.debate_id;
    error.contest_id = grant.work.contest_id;
    let repair = JudgeRepairData {
        attempt: 2,
        rejected_output: "RECOVERED_PRIVATE_REPAIR".into(),
        validation_errors: vec!["invalid JSON".into()],
    };
    assert!(matches!(
        f.bus
            .executor_submit(grant.owner.clone())
            .submit(ExecutorRequest::Failed {
                work_id: id,
                attempt: 1,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: Some(repair)
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            let tx = db.transaction()?;
            let source = squad_store::events::by_id(&tx, grant.work.trigger_event_id)?.unwrap();
            squad_store::history::project(
                &tx,
                &squad_store::history::attributed(
                    &source,
                    grant.work.context_id.clone(),
                    "late.case.material",
                    HistoryRole::User,
                    None,
                    "LATE_FUTURE_CANARY".into(),
                )
                .unwrap(),
            )?;
            tx.execute("UPDATE room_meta SET epoch=epoch+1", [])?;
            tx.execute("UPDATE cases SET epoch=(SELECT epoch FROM room_meta)", [])?;
            tx.execute(
                "UPDATE contests SET epoch=(SELECT epoch FROM room_meta)",
                [],
            )?;
            tx.execute(
                "UPDATE work SET epoch=(SELECT epoch FROM room_meta),lease_fence=lease_fence+1",
                [],
            )?;
            tx.commit()?;
            Ok(())
        })
        .unwrap();
    let foreign = squad_store::readers::ScopedReaders::new(
        f.store.clone(),
        ExecutorKey::Case(CaseId::new()),
        2,
    );
    assert_eq!(
        foreign.repair_for_attempt(id, 1).await.unwrap_err(),
        ReaderError::Forbidden
    );
    f.fake
        .completions(vec![tied_round_score("member0", "member1")])
        .await;
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(id) == WorkStatus::Completed).await;
    let requests = f.fake.captured_bodies().await;
    assert_eq!(requests.len(), 1);
    assert!(requests[0].to_string().contains("RECOVERED_PRIVATE_REPAIR"));
    assert!(!requests[0].to_string().contains("LATE_FUTURE_CANARY"));
    assert_eq!(f.counts().1, 2);
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn final_and_round_deadlines_are_terminal_without_hidden_retries() {
    for round in [true, false] {
        let f = Fixture::new(2, 20_000_000).await;
        f.fake
            .completions(vec![delayed(Duration::from_secs(300))])
            .await;
        let (id, _) = if round {
            f.round_case()
        } else {
            f.standalone("deadline")
        };
        let runtime = f.start(OpenMode::Interactive);
        squad_test_support::timeout(
            Duration::from_secs(3),
            "agents_judge.rs::final_and_round_deadlines_are_terminal_without_hidden_retries",
            async {
                while f.fake.captured_bodies().await.is_empty() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            },
        )
        .await
        .unwrap();
        tokio::time::pause();
        let millis = if round {
            constants::ROUND_JUDGE_DEADLINE_MS
        } else {
            constants::FINAL_JUDGE_DEADLINE_MS
        };
        tokio::time::advance(Duration::from_millis(millis + 1)).await;
        tokio::time::resume();
        f.until(|| f.status(id) == WorkStatus::Failed).await;
        assert_eq!(f.fake.captured_bodies().await.len(), 1);
        let error = f
            .store
            .call(move |db| Ok(squad_store::work::record(db, id)?.unwrap().error.unwrap()))
            .unwrap();
        assert_eq!(error.code, ErrorCode::PROVIDER_TIMEOUT);
        runtime.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn judge_throttling_stops_after_four_physical_sends_in_one_generation() {
    let f = Fixture::new(2, 20_000_000).await;
    let (id, _) = f.standalone("exhaust physical throttle budget");
    traced_judge_rejections(
        &f,
        id,
        (0..4)
            .map(|_| {
                wiremock::ResponseTemplate::new(429)
                    .insert_header("Retry-After", "0")
                    .set_body_json(
                        serde_json::json!({"error":{"code":429,"message":"rate limited"}}),
                    )
            })
            .collect(),
    )
    .await;
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(id) == WorkStatus::Failed).await;
    runtime.shutdown().await.unwrap();
    assert_eq!(f.fake.captured_bodies().await.len(), 4);
    f.store.call(move |db| {
        let generations: i64 = db.query_row(
            "SELECT count(*) FROM attempts WHERE work_id=?", [id.to_string()], |r|r.get(0),
        )?;
        assert_eq!(generations, 1);
        let sends: i64 = db.query_row(
            "SELECT count(*) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=1 AND state='settled' AND outcome_status=429 AND settled_cost_micros=0 AND generation_no_charge=1",
            [id.to_string()], |r|r.get(0),
        )?;
        assert_eq!(sends, 4);
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn final_debate_verdict_survives_two_rate_limits() {
    let f = Fixture::new(2, 20_000_000).await;
    let (id, _) = f.final_case();
    traced_judge_rejections(
        &f,
        id,
        vec![
            rate_limited("0"),
            rate_limited("0"),
            structured_judge(valid_verdict()),
        ],
    )
    .await;
    let runtime = f.start(OpenMode::Interactive);
    until_judge_completed_with_diagnostics(&f, id, "final_debate_verdict_survives_two_rate_limits")
        .await;
    assert_eq!(f.fake.captured_bodies().await.len(), 3);
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    assert!(
        events
            .iter()
            .any(|event| matches!(event.content, EnvelopePayload::Verdict(_)))
    );
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn structured_capable_round_judge_prices_and_sends_plain_wire_request() {
    let mut f = Fixture::new(2, 20_000_000).await;
    f.use_paid_prices();
    enable_structured_catalog(&f);
    pin_saved_catalog_pricing(&mut f);
    f.fake
        .completions(vec![tied_round_score("member0", "member1")])
        .await;
    let (id, _) = f.round_case();
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| matches!(f.status(id), WorkStatus::Completed | WorkStatus::Failed))
        .await;
    let requests = f.fake.captured_bodies().await;
    let record = f
        .store
        .call(move |db| squad_store::work::record(db, id))
        .unwrap()
        .unwrap();
    assert_eq!(
        record.status,
        WorkStatus::Completed,
        "error={:?}; POSTs={}",
        record.error,
        requests.len()
    );
    assert_eq!(requests.len(), 1);
    assert!(requests[0].get("response_format").is_none());
    let paid_send = f
        .store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM admission_starts
                 WHERE generation_work_id=? AND amount_micros>0 AND state='settled'",
                [id.to_string()],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(paid_send, 1);
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn round_judge_without_quoted_capability_gets_a_typed_refusal_before_send() {
    let mut f = Fixture::new(2, 20_000_000).await;
    f.use_paid_prices();
    enable_structured_catalog(&f);
    let disable = |model: &mut squad_agents::resolver::Model| {
        model.supported_parameters.retain(|p| p == "reasoning");
    };
    disable(f.snapshot.judge.model.as_mut().unwrap());
    for model in f.snapshot.catalog.models.values_mut() {
        disable(model);
    }
    let (id, _) = f.round_case();
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(id) == WorkStatus::Failed).await;
    let error = f
        .store
        .call(move |db| Ok(squad_store::work::record(db, id)?.unwrap().error.unwrap()))
        .unwrap();
    assert_eq!(error.code, ErrorCode::INVALID_REFERENCE);
    assert!(error.text.as_str().contains("quote does not cover"));
    assert!(
        error
            .recovery
            .unwrap()
            .options
            .iter()
            .any(|option| option.selected)
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    runtime.shutdown().await.unwrap();
}

fn enable_structured_catalog(f: &Fixture) {
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET supported_params_json='[\"reasoning\",\"response_format\",\"structured_outputs\"]'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
}

fn pin_saved_catalog_pricing(f: &mut Fixture) {
    let pricing: serde_json::Value = f
        .store
        .call(|db| {
            let pricing: String =
                db.query_row("SELECT pricing_json FROM catalog", [], |row| row.get(0))?;
            Ok(serde_json::from_str(&pricing)?)
        })
        .unwrap();
    for model in f.snapshot.catalog.models.values_mut().chain(
        f.snapshot
            .members
            .iter_mut()
            .chain([&mut f.snapshot.judge])
            .filter_map(|seat| seat.model.as_mut()),
    ) {
        model.pricing.clone_from(&pricing);
    }
}
