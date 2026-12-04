//! An accepted finalizer stream without a terminal result cannot buy a replacement.
use super::*;

const PRIVATE_FINALIZER_REPLY: &str = "{\"decisions\":[\"PRIVATE-UNKNOWN-FINALIZER";

struct UnknownFinalizer;
impl Respond for UnknownFinalizer {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let input = extract_data(body["messages"][1]["content"].as_str().unwrap());
        if input.get("additions").is_some() {
            // The provider accepted the POST and sent visible bytes, but neither
            // a generation ID, authoritative cost nor a terminal finish marker.
            // This is transport uncertainty, not a rejected build specification.
            return raw_sse(event(json!({
                "choices":[{"index":0,"delta":{"content":PRIVATE_FINALIZER_REPLY},"finish_reason":null}]
            })));
        }
        Answers.respond(request)
    }
}

#[prd_async_test]
async fn accepted_prd_finalizer_without_saved_result_never_replaces_or_replays_after_reopen() {
    for free in [true, false] {
        unknown_finalizer(free).await;
    }
}

async fn unknown_finalizer(free: bool) {
    let mut f = Fixture::with_answers(UnknownFinalizer).await;
    f.config.agents.truncate(3);
    f.config.ping.enabled = false;
    let models = f
        .config
        .agents
        .iter()
        .map(|agent| agent.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .collect::<Vec<_>>();
    let pricing = if free {
        json!({"prompt":"0","completion":"0"})
    } else {
        json!({"prompt":"0.000001","completion":"0.000002"})
    };
    // Reopening must see the same catalog price class, including the two
    // eligible room alternatives that a timeout used to choose automatically.
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":models.iter().map(|id|json!({
            "id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},
            "supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":pricing
        })).collect::<Vec<_>>()})))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let h = Harness::new(&f);
    let catalog_prices = pricing.clone();
    h.store.call(move |db| {
        db.execute("UPDATE catalog SET pricing_json=?", [catalog_prices.to_string()])?;
        for i in 0..3 {
            db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=? ON CONFLICT(nick) DO UPDATE SET pricing_json=excluded.pricing_json", rusqlite::params![format!("member{i}"),i,format!("fixture/member{i}")])?;
        }
        let members:i64=db.query_row("SELECT COUNT(*) FROM models WHERE role='member'",[],|r|r.get(0))?;
        assert_eq!(members,3,"two alternatives are available beside any member binding");
        Ok(())
    }).unwrap();
    let input = if free {
        "@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE unknown finalizer status page"
    } else {
        "@all $bass_ackwards_prd unknown finalizer status page"
    };
    assert!(matches!(h.send(input), RequestResult::Accepted { .. }));
    h.pump_until(Some(BassAckwardsPrdStatus::Finalizing)).await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Finalizing);
    h.advance_once();
    let finalizing_state = h.state();
    let contest = finalizing_state.contest_id;
    let work = *h.assigned_work().values().next().unwrap();
    let (document, material) = retained(&h, contest, work);
    let before = f.fake.captured_bodies().await.len();
    // The runtime may return StaleWork after committing the unknown terminal
    // record; that return must never be interpreted as permission to resend.
    let _ = h.execute_work_result(work).await;
    let after = f.fake.captured_bodies().await;
    assert_eq!(after.len(), before + 1, "one accepted finalizer POST");
    let finalizers = after
        .iter()
        .filter(|body| {
            extract_data(body["messages"][1]["content"].as_str().unwrap())
                .get("additions")
                .is_some()
        })
        .count();
    assert_eq!(finalizers, 1, "no automatic alternate or format repair");
    assert_eq!(
        retained(&h, contest, work),
        (document.clone(), material.clone())
    );
    let db = f.db();
    let (status, error, meta): (String, String, String) = db
        .query_row(
            "SELECT status,error_json,scheduling_meta FROM work WHERE work_id=?",
            [work.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(status, "failed");
    let error: ErrorPayload = serde_json::from_str(&error).unwrap();
    let meta: Value = serde_json::from_str(&meta).unwrap();
    assert_eq!(meta["resultUnknown"], true);
    assert!(meta.get("replacedBy").is_none());
    assert!(!error.retryable);
    assert!(error.text.as_str().contains("unknown"), "{error:?}");
    assert!(
        error
            .text
            .as_str()
            .contains("will not be submitted again automatically"),
        "{error:?}"
    );
    let recovery = error.recovery.as_ref().expect("labelled unknown recovery");
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    let evidence = &recovery.details["prdRejectionEvidence"];
    if let Some(path) = evidence["path"].as_str() {
        assert!(
            error.text.as_str().contains(path),
            "the full cause must show where the private reply can be read"
        );
        let record: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(record["body"], PRIVATE_FINALIZER_REPLY);
    } else {
        let failure = evidence["archiveError"].as_str().expect(
            "unknown result must retain a private reply path or its explicit archive failure",
        );
        assert!(error.text.as_str().contains(failure));
    }
    assert!(
        !serde_json::to_string(&error)
            .unwrap()
            .contains("PRIVATE-UNKNOWN-FINALIZER"),
        "raw reply bytes stay out of public errors/recovery"
    );
    assert_eq!(recovery.options.len(), 3);
    let selected = recovery
        .options
        .iter()
        .filter(|row| row.selected)
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].action, RecoveryAction::Cancel);
    assert!(selected[0].label.contains("recommended"));
    assert!(
        recovery
            .options
            .iter()
            .any(|row| row.key == "s" && row.draft.as_deref() == Some("/stop"))
    );
    let (attempts, final_work): (i64, i64) = db.query_row(
        "SELECT (SELECT COUNT(*) FROM attempts WHERE work_id=?1),(SELECT COUNT(*) FROM work WHERE contest_id=?2 AND kind='bass_ackwards_prd.finalize')",
        rusqlite::params![work.to_string(),contest.to_string()],|r|Ok((r.get(0)?,r.get(1)?)),
    ).unwrap();
    assert_eq!((attempts, final_work), (1, 1));
    let (unknown, held, spent): (i64, i64, i64) = db.query_row(
        "SELECT (SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily),(SELECT COALESCE(SUM(amount_micros),0) FROM reservations),(SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily)",
        [],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    let finalizer_held: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",
            [work.to_string()],
            |r| r.get(0),
        )
        .unwrap();
    if free {
        assert_eq!((held, spent), (0, 0), "the free price class stays free");
    } else {
        assert_eq!(unknown, 1, "missing output is not evidence of a free call");
        assert!(finalizer_held > 0, "possible finalizer cost stays counted");
    }
    // A stale engine callback must not reinterpret a lost response as unusable
    // finalizer output after the authoritative shared recovery gate has paused it.
    h.advance_once();
    let after_stale_callback = h.state();
    assert_eq!(
        after_stale_callback.state,
        BassAckwardsPrdStatus::Finalizing,
        "unknown is not judge_failed or a failed build-specification decision"
    );
    assert_eq!(
        after_stale_callback.state_version,
        finalizing_state.state_version
    );
    assert_eq!(
        retained(&h, contest, work),
        (document.clone(), material.clone()),
        "a paused finalizer keeps its exact validated document and input"
    );
    assert!(
        !squad_store::bass_ackwards_prd::optional::<bool>(&db, contest, "judge_failed")
            .unwrap()
            .unwrap_or(false),
        "transport uncertainty must not mark the judge's document unusable"
    );
    let unusable_notices: i64 = db.query_row(
        "SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.code')='PRD_FINALIZATION_STOPPED'",
        [contest.to_string()], |r|r.get(0),
    ).unwrap();
    assert_eq!(
        unusable_notices, 0,
        "no bounded-invalid-output recovery menu for an unknown response"
    );
    f.assert_ledger();
    drop(db);
    drop(h);

    // Exercise real room recovery, not just a second constructor. No deadline
    // value is changed: the accepted incomplete stream is the failure fixture.
    let reopened = f.open(OpenMode::Interactive).await;
    let _ = reopened.state().await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        matches!(
            reopened.submit(request(&f.config, "/stop")).await,
            RequestResult::Accepted { .. }
        ),
        "the labelled Stop path must remain available without another provider call"
    );
    reopened.shutdown().await.unwrap();
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        after.len(),
        "reopen cannot buy another POST"
    );
    let db = f.db();
    let saved: String = db.query_row("SELECT body FROM bass_ackwards_prd_records WHERE contest_id=? AND record_key='document'", [contest.to_string()], |r|r.get(0)).unwrap();
    assert_eq!(saved, document);
    let saved_material: String = db
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE contest_id=? AND record_key=?",
            rusqlite::params![contest.to_string(), format!("work:{work}")],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(saved_material, material);
    let (remaining_attempts, remaining_held, remaining_unknown): (i64, i64, i64) = db.query_row(
        "SELECT (SELECT COUNT(*) FROM attempts WHERE work_id=?1),(SELECT COALESCE(SUM(amount_micros),0) FROM reservations),(SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily)",
        [work.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert_eq!(remaining_attempts, 1);
    assert_eq!(remaining_unknown, unknown);
    let (restored_finalizer_held, restored_spent): (i64,i64) = db.query_row(
        "SELECT (SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?1),(SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily)",
        [work.to_string()], |r|Ok((r.get(0)?,r.get(1)?)),
    ).unwrap();
    assert_eq!(
        restored_finalizer_held, finalizer_held,
        "the possibly sent attempt's cost is not refunded on reopen"
    );
    assert_eq!(
        restored_spent, spent,
        "reopen does not charge another attempt"
    );
    assert!(remaining_held >= restored_finalizer_held);
    assert!(
        remaining_held <= held,
        "recovery cannot reserve a second call"
    );
    f.assert_ledger();
}

fn retained(h: &Harness, contest: ContestId, work: WorkId) -> (String, String) {
    h.store.call(move |db| {
        let document = db.query_row("SELECT body FROM bass_ackwards_prd_records WHERE contest_id=? AND record_key='document'", [contest.to_string()], |r|r.get(0))?;
        let material = db.query_row("SELECT body FROM bass_ackwards_prd_records WHERE contest_id=? AND record_key=?",rusqlite::params![contest.to_string(),format!("work:{work}")],|r|r.get(0))?;
        Ok((document,material))
    }).unwrap()
}
