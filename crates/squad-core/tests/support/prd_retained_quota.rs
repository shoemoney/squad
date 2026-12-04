//! Retained legacy merge admission must distinguish quota from model failure.
use super::quota_test_runtime as tokio;
use super::*;

#[tokio::test]
async fn quota_retained_merge_readmission_preserves_same_physical_judge() {
    retained_merge_failure(true).await;
}

#[tokio::test]
async fn quota_retained_merge_readmission_still_excludes_true_model_failure() {
    retained_merge_failure(false).await;
}

async fn retained_merge_failure(quota: bool) {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd EMPTY_ROUNDS retained quota regression status page");
    h.pump_until(Some(BassAckwardsPrdStatus::Merging)).await;
    let old = h.state().contest_id;
    let original = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::setup(db, old))
        .unwrap();
    let trees: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, old, "trees"))
        .unwrap();
    // Allocate through the actual stage driver, then commit a real fenced failure.
    let state = h.state();
    let id = EventId::new();
    h.store
        .commit(id, "fixture-merge".into(), id.to_string(), move |tx, g| {
            squad_core::router::bass_ackwards_prd::drive_move(tx, g, id, state)
        })
        .unwrap();
    let work = h.store.call(move |db| {
        let raw: String = db.query_row("SELECT work_id FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.merge' AND status='queued'", [old.to_string()], |r| r.get(0))?;
        Ok(squad_store::work::template(db, raw.parse().unwrap())?.unwrap().0)
    }).unwrap();
    let owner = ExecutorKey::Case(work.case_id.unwrap());
    let result = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                work_id: work.work_id,
            })),
            Some(owner.clone()),
        )
        .unwrap()
        .result;
    let RequestResult::Internal(InternalResult::Claimed(grant)) = result else {
        panic!("{result:?}")
    };
    squad_core::router::executor::start(
        &h.store,
        owner.clone(),
        work.work_id,
        grant.work.attempt,
        grant.fence,
        None,
        200000000,
    )
    .unwrap();
    let failure = ErrorPayload {
        code: if quota {
            ErrorCode::RATE_LIMITED
        } else {
            ErrorCode::PROVIDER_ERROR
        },
        text: Text::new(if quota {
            "Daily free quota exhausted"
        } else {
            "Model unavailable"
        })
        .unwrap(),
        retryable: false,
        work_id: Some(work.work_id),
        contest_id: Some(old),
        case_id: work.case_id,
        debate_id: work.debate_id,
        related_event_id: None,
        earliest_cursor: None,
        retry_action: None,
        provider_status: Some(if quota { 429 } else { 404 }),
        provider_message: Some(if quota {
            serde_json::json!({"error":{"message":"Daily free quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":(chrono::Utc::now()+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string()
        } else {
            "Model unavailable".into()
        }),
        recovery: None,
    };
    squad_core::router::executor::failed(
        &h.store,
        owner,
        work.work_id,
        grant.work.attempt,
        grant.fence,
        grant.epoch,
        failure,
        None,
    )
    .unwrap();
    // Old released sessions can retain a Failed merge after a quota attempt. Save
    // that legacy terminal state without replacing its actual failure receipt.
    let id = EventId::new();
    h.store
        .commit(
            id,
            "fixture-legacy-failed-merge".into(),
            id.to_string(),
            move |tx, g| {
                let mut state = squad_store::bass_ackwards_prd::state(tx, old)?;
                let version = state.state_version;
                state.state = BassAckwardsPrdStatus::Failed;
                state.state_version += 1;
                state.terminal_reason = Some(Text::new("judge_failed").unwrap());
                squad_core::router::bass_ackwards_prd::save(tx, g, id, &state, Some(version))?;
                Ok(g.accepted(id))
            },
        )
        .unwrap();
    let judge = original.models["judge"].model.to_string();
    let judge_check = judge.clone();
    let original_check = original.clone();
    h.store.call(move |db| {
        let status: String = db.query_row("SELECT status FROM work WHERE work_id=?", [work.work_id.to_string()], |r| r.get(0))?;
        assert_eq!(status, "failed", "test requires a committed failed merge attempt");
        let failed = squad_core::router::bass_ackwards_prd::retained_merge_failed_models(db, old)?;
        assert_eq!(failed.contains(&judge_check), !quota, "account allowance exhaustion must not exclude the retained physical judge; true model errors must");
        let mut same_model = original_check;
        for binding in same_model.models.values_mut() { binding.model = judge_check.parse().unwrap(); }
        assert_eq!(squad_core::router::bass_ackwards_prd::retained_merge_needs_provider(db, old, &same_model)?, quota, "quota exhaustion must not force deterministic assembly");
        Ok(())
    }).unwrap();
    let question: EventId = h.store.call(move |db| {
        let raw: String = db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1", [old.to_string()], |r| r.get(0))?;
        Ok(raw.parse().unwrap())
    }).unwrap();
    drop(h);
    let h = Harness::new(&f);
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        leader: None,
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    let started = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(started, RequestResult::Rejected { .. }),
        "retained admission: {started:?}"
    );
    let current = h.state().contest_id;
    assert_ne!(current, old);
    h.store.call(move |db| {
        let resumed = squad_store::bass_ackwards_prd::setup(db, current)?;
        assert_eq!(resumed.models["judge"].model.as_str() == judge, quota, "re-admission must keep a quota-blocked judge and replace a truly failed judge");
        assert_eq!(resumed.end_result, original.end_result);
        assert_eq!(resumed.today, original.today);
        assert_eq!(resumed.prd_words, original.prd_words);
        assert_eq!(squad_store::bass_ackwards_prd::get::<Value>(db, current, "trees")?, trees);
        assert!(!squad_store::bass_ackwards_prd::get::<bool>(db, current, "merge_assemble_only")?);
        let replayed: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE contest_id=? AND kind IN ('bass_ackwards_prd.done','bass_ackwards_prd.freeze','bass_ackwards_prd.tree')", [current.to_string()], |r| r.get(0))?;
        assert_eq!(replayed, 0);
        Ok(())
    }).unwrap();
    f.assert_ledger();
}
