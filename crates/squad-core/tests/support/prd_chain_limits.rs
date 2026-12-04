//! Request and elapsed limits through the actual PRD router/transport harness.
use super::*;

fn make_free(h: &Harness) {
    h.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
}
fn budget(h: &Harness) -> Value {
    h.store.call(|db| {
        let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE scope_key LIKE 'chain.limits:%' ORDER BY rowid LIMIT 1",[],|r|r.get(0))?;
        Ok(serde_json::from_str(&raw)?)
    }).unwrap()
}
fn change_budget(h: &Harness, edit: impl FnOnce(&mut Value) + Send + 'static) {
    h.store.call(move |db| {
        let (owner,key,raw):(String,String,String)=db.query_row("SELECT contest_id,scope_key,map_json FROM contest_private_maps WHERE scope_key LIKE 'chain.limits:%' ORDER BY rowid LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        let mut value:Value=serde_json::from_str(&raw)?;
        edit(&mut value);
        db.execute("UPDATE contest_private_maps SET map_json=? WHERE contest_id=? AND scope_key=?",rusqlite::params![value.to_string(),owner,key])?;
        Ok(())
    }).unwrap();
}
fn tick(h: &Harness) {
    h.router.lock().unwrap().drive_contests().unwrap();
}
fn renew(h: &Harness) {
    let before = budget(h);
    let question: EventId = serde_json::from_value(before["question"].clone()).unwrap();
    let result = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::ExtendChainBudget {
                request_id: EventId::new(),
                question,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let after = budget(h);
    assert_eq!(after["requests"], before["requests"]);
    assert_eq!(
        after["maximum"].as_u64(),
        Some(before["requests"].as_u64().unwrap() + 100)
    );
    assert_eq!(after["stopped"], json!(false));
    assert_eq!(after["started"], before["started"]);
}
fn assert_stopped(h: &Harness, contest: ContestId) -> Value {
    assert_eq!(budget(h)["stopped"], json!(true));
    h.store.call(move |db| {
        let checkpoint:Value=squad_store::bass_ackwards_prd::get(db,contest,"stage_recovery")?;
        for seat in checkpoint["seats"].as_array().unwrap() {
            assert_eq!(seat["failed_models"],json!([]),"resource limits cannot exhaust a model");
        }
        let notice:String=db.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code') LIKE 'CHAIN_LIMIT_REACHED:%' ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
        for label in ["[r]","[v]","[q/Esc]","recommended","chosen price class"] {assert!(notice.contains(label),"missing {label}: {notice}");}
        Ok(checkpoint)
    }).unwrap()
}
fn source(h: &Harness, f: &Fixture, contest: ContestId) -> SavedFollowup {
    let question=h.store.call(move |db| {
        let raw:String=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[contest.to_string()],|r|r.get(0))?;
        Ok(raw.parse::<EventId>().unwrap())
    }).unwrap();
    SavedFollowup {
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
    }
}
fn retry(h: &Harness, source: SavedFollowup) {
    let result = h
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
        !matches!(result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
}

#[prd_async_test]
async fn prd_chain_request_ceiling_denies_next_post_and_explicitly_resumes_saved_seats() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    make_free(&h);
    h.send("@all $bass_ackwards_prd bounded chain request ceiling status page");
    tick(&h);
    h.pump_until(Some(BassAckwardsPrdStatus::DefiningDone))
        .await;
    h.advance_once();
    change_budget(&h, |b| b["requests"] = json!(99));
    let original = h.assigned_work();
    h.execute_work(original["member0"]).await;
    assert_eq!(budget(&h)["requests"], json!(100));
    let sibling = saved_done_siblings(&h, vec![original["member0"]]);
    let calls = f.fake.captured_bodies().await.len();
    let denied = h.execute_work_result(original["member1"]).await;
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "ceiling denies the actual next POST"
    );
    assert!(
        matches!(
            denied,
            Err(squad_agents::agents::ExecutionError::Reader(
                ReaderError::StaleWork
            ))
        ),
        "expected durable cancellation: {denied:?}"
    );
    let denied_work = original["member1"];
    h.store.call(move |db| {
        assert_eq!(squad_store::work::record(db,denied_work)?.unwrap().status,WorkStatus::Cancelled);
        let (cost,unknown):(i64,i64)=db.query_row("SELECT COALESCE(SUM(settled_cost_micros),0),COALESCE(SUM(unresolved),0) FROM attempts WHERE work_id=?",[denied_work.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
        let held:i64=db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",[denied_work.to_string()],|r|r.get(0))?;
        assert_eq!((cost,unknown,held),(0,0,0),"a denied POST has no cost or unresolved provider receipt");
        Ok(())
    }).unwrap();
    let old = h.state().contest_id;
    let checkpoint = assert_stopped(&h, old);
    assert_eq!(checkpoint["accepted"].as_array().unwrap().len(), 1);
    let retained = source(&h, &f, old);
    renew(&h);
    tick(&h);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "renewal is resource consent, not a retry"
    );
    assert_eq!(saved_done_siblings(&h, vec![original["member0"]]), sibling);
    retry(&h, retained);
    h.advance_once();
    let resumed = h.assigned_work();
    for i in 1..3 {
        let wid = resumed[&format!("member{i}")];
        h.store
            .call(move |db| {
                let (_, binding) = squad_store::work::template(db, wid)?.unwrap();
                assert_eq!(binding.model.to_string(), format!("fixture/member{i}"));
                let price: String = db.query_row(
                    "SELECT pricing_json FROM catalog WHERE slug=?",
                    [binding.model.to_string()],
                    |r| r.get(0),
                )?;
                assert_eq!(
                    serde_json::from_str::<Value>(&price)?,
                    json!({"prompt":"0","completion":"0"})
                );
                Ok(())
            })
            .unwrap();
        h.execute_work(wid).await;
    }
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls + 2,
        "only unfinished seats are recomputed"
    );
    assert_eq!(budget(&h)["requests"], json!(102));
    assert_eq!(saved_done_siblings(&h, vec![original["member0"]]), sibling);
    f.assert_ledger();
}

#[prd_async_test]
async fn prd_chain_deadline_expires_during_unstarted_wait_without_a_provider_post() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    make_free(&h);
    h.send("@all $bass_ackwards_prd bounded chain elapsed wait status page");
    tick(&h);
    h.pump_until(Some(BassAckwardsPrdStatus::DefiningDone))
        .await;
    h.advance_once();
    let old = h.state().contest_id;
    let original = h.assigned_work();
    let calls = f.fake.captured_bodies().await.len();
    change_budget(&h, |b| {
        b["deadline"] = json!(chrono::Utc::now() - chrono::Duration::seconds(1))
    });
    tick(&h);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "idle engine tick enforces elapsed ceiling without POST"
    );
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Failed);
    let checkpoint = assert_stopped(&h, old);
    assert_eq!(checkpoint["seats"].as_array().unwrap().len(), 3);
    let retained = source(&h, &f, old);
    renew(&h);
    tick(&h);
    assert_eq!(h.state().contest_id, old);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "renewal cannot dispatch or restart stopped work"
    );
    retry(&h, retained);
    h.advance_once();
    let resumed = h.assigned_work();
    for (nick, wid) in resumed {
        let old_id = original[&nick];
        h.store
            .call(move |db| {
                assert_eq!(
                    squad_store::work::template(db, wid)?.unwrap().1,
                    squad_store::work::template(db, old_id)?.unwrap().1
                );
                Ok(())
            })
            .unwrap();
        h.execute_work(wid).await;
    }
    assert_eq!(f.fake.captured_bodies().await.len(), calls + 3);
    assert_eq!(budget(&h)["requests"], json!(3));
    f.assert_ledger();
}

#[prd_async_test]
async fn prd_chain_expiry_keeps_local_partial_and_finalizer_checkpoint_without_posts() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    make_free(&h);
    h.send("@all $bass_ackwards_prd bounded chain final partial status page");
    tick(&h);
    h.pump_until(Some(BassAckwardsPrdStatus::Finalizing)).await;
    let old = h.state().contest_id;
    let calls = f.fake.captured_bodies().await.len();
    change_budget(&h, |b| {
        b["deadline"] = json!(chrono::Utc::now() - chrono::Duration::seconds(1))
    });
    tick(&h);
    h.pump().await;
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        calls,
        "local validation and saving need no provider budget"
    );
    let checkpoint = assert_stopped(&h, old);
    assert_eq!(checkpoint["stage"], json!("FINALIZING"));
    h.store
        .call(move |db| {
            assert!(
                squad_store::bass_ackwards_prd::optional::<Value>(db, old, "document")?.is_some()
            );
            let saved: Value = squad_store::bass_ackwards_prd::get(db, old, "saved")?;
            let path = saved["path"].as_str().unwrap();
            let markdown = std::fs::read_to_string(path).unwrap();
            assert!(markdown.to_lowercase().contains("incomplete prd"));
            assert!(markdown.contains("Final must-have additions were not decided or applied"));
            Ok(())
        })
        .unwrap();
    f.assert_ledger();
}
