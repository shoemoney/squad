use super::*;
use std::collections::BTreeMap;

#[tokio::test]
async fn quota_followup_ordinary_replacement_stays_in_one_shot_scope() {
    check_scope(false).await;
}

#[tokio::test]
async fn quota_followup_manual_retry_ancestry_stays_in_one_shot_scope() {
    check_scope(true).await;
}

async fn check_scope(manual_retry: bool) {
    let store = Store::open(":memory:").unwrap();
    let nick: MemberNick = "alice".parse().unwrap();
    let owner = ExecutorKey::Member(nick.clone());
    let binding = ExecutorBinding {
        model: Text::new("fixture/model:free").unwrap(),
        effort: ReasoningEffort::Low,
    };
    let mut router = crate::router::Router::new(
        store.clone(),
        vec![nick.clone()],
        BTreeMap::from([("alice".into(), binding.clone())]),
        1_000_000,
    )
    .unwrap();
    store.call(|db| {
        db.execute("INSERT INTO catalog VALUES ('fixture/model:free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]','2026-12-04T00:00:00Z')", [])?;
        Ok(())
    }).unwrap();
    let mut admitted = Vec::new();
    // Both requests are genuinely committed, but only the second belongs to this invocation.
    for text in ["@alice dormant request", "@alice admitted request"] {
        let meta = parser::SubmissionMeta::default();
        let parsed = parse(
            text,
            &meta,
            &parser::ParseContext {
                roster: vec![nick.clone()],
                ..Default::default()
            },
        )
        .unwrap();
        let request = Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap();
        let outcome = router.process(request, None).unwrap();
        assert!(
            matches!(outcome.result, RequestResult::Accepted { .. }),
            "{:?}",
            outcome.result
        );
        admitted.push(
            store
                .call(|db| {
                    let id: String = db.query_row(
                        "SELECT work_id FROM work ORDER BY rowid DESC LIMIT 1",
                        [],
                        |r| r.get(0),
                    )?;
                    Ok(id.parse::<WorkId>().unwrap())
                })
                .unwrap(),
        );
    }
    assert_eq!(admitted.len(), 2);
    let admitted_root = admitted[1];
    let mut original = admitted_root;
    if manual_retry {
        let first = claim(&store, original, &owner);
        crate::router::executor::start(
            &store,
            owner.clone(),
            original,
            first.work.attempt,
            first.fence,
            Some(32),
            1_000_000,
        )
        .unwrap();
        let mut failure = crate::router::error(ErrorCode::PROVIDER_TIMEOUT, "Ordinary timeout");
        failure.work_id = Some(original);
        crate::router::executor::failed(
            &store,
            owner.clone(),
            original,
            first.work.attempt,
            first.fence,
            first.epoch,
            failure,
            None,
        )
        .unwrap();
        let outcome = router
            .process(
                Request::Retry {
                    request_id: EventId::new(),
                    work_id: original,
                },
                None,
            )
            .unwrap();
        assert!(matches!(outcome.result, RequestResult::Accepted { .. }));
        original = outcome
            .events
            .into_iter()
            .find_map(|event| match event.content {
                EnvelopePayload::MessageSuperseded(marker) => Some(marker.replacement_work_id),
                _ => None,
            })
            .unwrap();
    }
    let grant = store
        .call({
            let owner = owner.clone();
            move |db| {
                let tx = db.transaction()?;
                let grant = squad_store::leases::claim(
                    &tx,
                    original,
                    &owner,
                    chrono::Utc::now(),
                    Some(&[original]),
                )?
                .unwrap();
                tx.commit()?;
                Ok(grant)
            }
        })
        .unwrap();
    crate::router::executor::start(
        &store,
        owner.clone(),
        original,
        grant.work.attempt,
        grant.fence,
        Some(32),
        1_000_000,
    )
    .unwrap();
    let mut failure = crate::router::error(ErrorCode::RATE_LIMITED, "Daily free quota exhausted");
    failure.work_id = Some(original);
    failure.provider_status = Some(429);
    failure.provider_message = Some(serde_json::json!({"error":{"message":"Daily free quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":(chrono::Utc::now()+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
    let outcome = crate::router::executor::failed(
        &store,
        owner.clone(),
        original,
        grant.work.attempt,
        grant.fence,
        grant.epoch,
        failure,
        None,
    )
    .unwrap();
    let queued = outcome
        .events
        .into_iter()
        .find_map(|event| match event.content {
            EnvelopePayload::WorkState(state) if state.status == WorkStatus::Queued => Some(state),
            _ => None,
        })
        .expect("real quota failure must commit a queued replacement");
    let next = queued.work_id;
    let accepted = store
        .call(move |db| admitted_queued_work(db, &[admitted_root], &queued))
        .unwrap();
    assert!(
        accepted,
        "ordinary quota descendant must extend the admitted invocation"
    );
    let dormant = admitted[0];
    store.call(move |db| {
        let state = WorkStateEvent { work_id: dormant, trigger_event_id: EventId::new(), target: Target::Member("alice".parse().unwrap()), context_id: ContextId("alice".into()), attempt: 0, status: WorkStatus::Queued, error: None, debate_id: None, case_id: None, contest_id: None };
        assert!(!admitted_queued_work(db, &[admitted_root], &state)?);
        let (_, resumed_binding) = squad_store::work::template(db, next)?.unwrap();
        assert_eq!(resumed_binding, binding);
        assert!(squad_store::free_quota::blocked(db, resumed_binding.model.as_str(), chrono::Utc::now())?);
        let tx = db.transaction()?;
        assert!(squad_store::leases::claim(&tx, next, &ExecutorKey::Member("alice".parse().unwrap()), chrono::Utc::now(), Some(&[next]))?.is_none(), "admission must not bypass the quota barrier");
        tx.commit()?;
        // Simulate reset passage without approving paid work or changing the binding.
        db.execute("UPDATE work SET error_json=json_set(error_json,'$.providerMessage',?) WHERE work_id=?", rusqlite::params![serde_json::json!({"error":{"message":"Daily free quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":(chrono::Utc::now()-chrono::Duration::hours(1)).timestamp_millis()}}}).to_string(), original.to_string()])?;
        Ok(())
    }).unwrap();
    // Exercise the production scope reader and claim wrapper, not just the admission predicate.
    let scope = contexts::Scope {
        ids: Arc::new(std::sync::Mutex::new(vec![admitted_root])),
    };
    let bus = InProcessBus::start(router).unwrap();
    let context = contexts::agent_context(
        store.clone(),
        &bus,
        owner,
        grant.epoch,
        Arc::new(NoRender),
        CancellationToken::new(),
    );
    let context = contexts::scoped(context, store.clone(), scope.clone());
    wake_scope(&scope, &tokio::sync::Notify::new(), &bus, &[nick], &[next]);
    let work = context.work.unfinished().await.unwrap();
    assert_eq!(work.len(), 1);
    assert_eq!(work[0].work_id, next);
    let claimed = context
        .submit
        .submit(ExecutorRequest::Claim { work_id: next })
        .await;
    assert!(matches!(
        claimed,
        RequestResult::Internal(InternalResult::Claimed(_))
    ));
}

struct NoRender;
impl PromptRenderer for NoRender {
    fn render(&self, _: &PromptRef, _: &BTreeMap<String, String>) -> Result<String, ReaderError> {
        unreachable!()
    }
}

fn claim(store: &Store, work_id: WorkId, owner: &ExecutorKey) -> ExecutionGrant {
    let owner = owner.clone();
    store
        .call(move |db| {
            let tx = db.transaction()?;
            let grant = squad_store::leases::claim(
                &tx,
                work_id,
                &owner,
                chrono::Utc::now(),
                Some(&[work_id]),
            )?
            .unwrap();
            tx.commit()?;
            Ok(grant)
        })
        .unwrap()
}
