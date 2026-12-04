//! Actual scheduler coverage for an account refusal with no provider reset.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Default)]
struct AllQuotaAnswers {
    seen: Arc<Mutex<BTreeSet<String>>>,
    accepted_sibling: bool,
}
impl Respond for AllQuotaAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let model = body["model"].as_str().unwrap();
        let first = self.seen.lock().unwrap().insert(model.into());
        if first && !(self.accepted_sibling && model == "fixture/member3") {
            // Deliberately NO reset header or metadata: identity comes from the
            // documented daily-limit marker, not from a usable reset clock.
            return ResponseTemplate::new(429)
                .set_body_json(json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"headers":{"X-RateLimit-Remaining":"0"}}}}))
                .set_delay(Duration::from_millis(250));
        }
        let answer = json!({"items":[{"localId":"a","test":"Public page is reachable","verifiedBy":"HTTP request"},{"localId":"b","test":"Alerts reach operators","verifiedBy":"Simulated outage"},{"localId":"c","test":"History persists","verifiedBy":"Restart test"}]});
        raw_sse(format!(
            "{}{}data: [DONE]\r\n\r\n",
            event(
                json!({"id":GENERATION,"model":model,"choices":[{"index":0,"delta":{"content":answer.to_string()},"finish_reason":"stop"}]})
            ),
            event(
                json!({"choices":[],"usage":{"prompt_tokens":11,"completion_tokens":17,"total_tokens":28,"cost":0.000007}})
            )
        ))
    }
}

#[prd_async_test]
async fn all_prd_seats_no_reset_quota_pause_and_resume_same_bindings_once() {
    all_quota_pause(false).await;
}

#[prd_async_test]
async fn no_reset_quota_preserves_completed_prd_sibling_bytes_and_billing() {
    all_quota_pause(true).await;
}

async fn all_quota_pause(accepted_sibling: bool) {
    let mut f = Fixture::with_answers(AllQuotaAnswers {
        accepted_sibling,
        ..Default::default()
    })
    .await;
    f.config.agents.truncate(4);
    let h = Harness::new(&f);
    h.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'", [])?;
        for i in 0..4 {
            db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?",rusqlite::params![format!("member{i}"),i,format!("fixture/member{i}")])?;
        }
        Ok(())
    }).unwrap();
    h.send("@all $bass_ackwards_prd no reset account allowance status page");
    h.pump_until(Some(BassAckwardsPrdStatus::DefiningDone))
        .await;
    h.advance_once();
    let original = h.assigned_work();
    let sibling_ids = if accepted_sibling {
        vec![original["member3"]]
    } else {
        vec![]
    };
    if accepted_sibling {
        h.execute_work(original["member3"]).await;
    }
    let siblings = saved_done_siblings(&h, sibling_ids.clone());
    if accepted_sibling {
        ::tokio::join!(
            h.execute_work(original["member0"]),
            h.execute_work(original["member1"]),
            h.execute_work(original["member2"])
        );
    } else {
        ::tokio::join!(
            h.execute_work(original["member0"]),
            h.execute_work(original["member1"]),
            h.execute_work(original["member2"]),
            h.execute_work(original["member3"])
        );
    }
    let paused = h.assigned_work();
    let contest = h.state().contest_id;
    let refusals = if accepted_sibling { 3 } else { 4 };
    let original_for_db = original.clone();
    let paused_for_db = paused.clone();
    h.store.call(move |db| {
        assert!(squad_store::free_quota::active(db,chrono::Utc::now())?.is_some(),"NO-reset refusal must pause the entire account");
        assert!(squad_store::leases::eligible_at(db,chrono::Utc::now())?.is_empty(),"every free binding waits without automatic replacements");
        assert!(squad_store::bass_ackwards_prd::optional::<Value>(db,contest,"stage_recovery")?.is_none(),"quota is a resumable wait, never seat exhaustion");
        for i in 0..refusals {
            let nick = format!("member{i}");
            let wid = paused_for_db[&nick];
            assert_ne!(wid,original_for_db[&nick]);
            let (_,binding)=squad_store::work::template(db,wid)?.unwrap();
            assert_eq!(binding.model.to_string(),format!("fixture/member{i}"));
            let raw:String=db.query_row("SELECT scheduling_meta FROM work WHERE work_id=?",[wid.to_string()],|r|r.get(0))?;
            let meta:Value=serde_json::from_str(&raw)?;
            assert_eq!(meta.get("failedModels").cloned().unwrap_or(json!([])),json!([]),"every physical model remains eligible");
        }
        let (attempts,unknown,settled):(i64,i64,i64)=db.query_row("SELECT COUNT(*),SUM(unresolved),COALESCE(SUM(settled_cost_micros),0) FROM attempts",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        assert_eq!((attempts,unknown,settled),(4,refusals as i64,if accepted_sibling {7} else {0}),"unreceipted refusals remain unknown, not fabricated zero receipts");
        Ok(())
    }).unwrap();
    h.advance_once();
    assert_eq!(h.state().state, BassAckwardsPrdStatus::DefiningDone);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        4,
        "account pause sends no hidden requests"
    );
    let quota_origins = (0..refusals)
        .map(|i| original[&format!("member{i}")])
        .collect::<Vec<_>>();
    h.store
        .call(move |db| {
            for wid in quota_origins {
                let raw: String = db.query_row(
                    "SELECT error_json FROM work WHERE work_id=?",
                    [wid.to_string()],
                    |r| r.get(0),
                )?;
                let mut error: ErrorPayload = serde_json::from_str(&raw)?;
                assert!(free_quota::is_allowance_refusal(&error));
                let mut body: Value =
                    serde_json::from_str(error.provider_message.as_ref().unwrap())?;
                let meta = &mut body["error"]["metadata"];
                assert_eq!(meta["quota_reset_fallback"], json!(true));
                let received = meta["quota_received_ms"].as_i64().unwrap();
                let reset = meta["quota_reset_ms"].as_i64().unwrap();
                assert_eq!(reset - received, 3_600_000);
                let offset = reset - chrono::Utc::now().timestamp_millis() + 1000;
                meta["quota_received_ms"] = (received - offset).into();
                meta["quota_reset_ms"] = (reset - offset).into();
                error.provider_message = Some(body.to_string());
                db.execute(
                    "UPDATE work SET error_json=? WHERE work_id=?",
                    rusqlite::params![serde_json::to_string(&error)?, wid.to_string()],
                )?;
            }
            assert!(squad_store::free_quota::active(db, chrono::Utc::now())?.is_none());
            Ok(())
        })
        .unwrap();
    // Each original failure receipt has its own fallback anchor; all must expire.
    for i in 0..refusals {
        h.execute_work(paused[&format!("member{i}")]).await;
    }
    h.advance_once();
    assert_eq!(h.state().state, BassAckwardsPrdStatus::FreezingDone);
    assert_eq!(
        saved_done_siblings(&h, sibling_ids),
        siblings,
        "accepted sibling identity, attempts and bytes never change"
    );
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 4 + refusals);
    for i in 0..4 {
        let model = format!("fixture/member{i}");
        assert_eq!(
            bodies.iter().filter(|body| body["model"] == model).count(),
            if i < refusals { 2 } else { 1 }
        );
    }
    let ledger_before = h
        .store
        .call(|db| {
            Ok(db.query_row(
                "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
                [],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(
        ledger_before.0, 28,
        "four synthetic seven-microdollar receipts are billed once"
    );
    // Replay real durable receipts through the same public idempotent accounting path.
    let receipts = h
        .store
        .call(move |db| {
            let mut q =
                db.prepare("SELECT seq FROM events WHERE kind='usage.record' ORDER BY seq")?;
            let seqs = q
                .query_map([], |r| r.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut result = Vec::new();
            for seq in seqs {
                if let EnvelopePayload::UsageRecord(record) =
                    squad_store::events::at(db, seq)?.content
                {
                    let (work, _) = squad_store::work::template(db, record.work_id)?.unwrap();
                    let epoch: i64 = db.query_row(
                        "SELECT epoch FROM work WHERE work_id=?",
                        [record.work_id.to_string()],
                        |r| r.get(0),
                    )?;
                    let Target::Member(nick) = work.target else {
                        unreachable!()
                    };
                    result.push((ExecutorKey::Member(nick), epoch as u64, record));
                }
            }
            Ok(result)
        })
        .unwrap();
    for (owner, epoch, record) in receipts {
        for _ in 0..2 {
            squad_core::router::executor::account(
                &h.store,
                owner.clone(),
                epoch,
                record.clone(),
                200000000,
            )
            .unwrap();
        }
    }
    let ledger_after = h
        .store
        .call(|db| {
            Ok(db.query_row(
                "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
                [],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(
        ledger_after, ledger_before,
        "receipt replay cannot double bill or clear unknown holds"
    );
    assert_eq!(ledger_after.2, refusals as i64);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        4 + refusals,
        "billing replay cannot rerun a model"
    );
    f.assert_ledger();
}
