use squad_protocol::*;
use std::collections::BTreeMap;
fn key(root: &std::path::Path, value: &str) -> config::OpenRouterApiKey {
    SquadConfig::load_with_env(
        &config::LoadOptions {
            working_dir: root.into(),
            env_file: None,
            data_dir: Some(root.join("data")),
            config_dir: None,
            default_data_dir: root.join("data"),
        },
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), value.into())]),
    )
    .unwrap()
    .openrouter_api_key
}
#[test]
fn checked_key_change_reopens_only_the_failed_401_and_keeps_admission_and_receipts() {
    let root = tempfile::tempdir().unwrap();
    let old = key(root.path(), "fixture-old-credential");
    let new = key(root.path(), "fixture-replacement-credential");
    let store = squad_store::Store::open(":memory:").unwrap();
    let member = Nick::new("claude").unwrap();
    let mut router = squad_core::router::Router::new(
        store.clone(),
        vec![member.clone()],
        BTreeMap::from([(
            "claude".into(),
            ExecutorBinding {
                model: Text::new("test/model").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )]),
        0,
    )
    .unwrap();
    store.call(|db|{db.execute("INSERT INTO catalog VALUES ('test/model',131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]','2026-11-25T00:00:00Z')",[])?;Ok(())}).unwrap();
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(
        "@claude keep this question",
        &meta,
        &router.parse_context().unwrap(),
    )
    .unwrap();
    router
        .process(
            Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap(),
            None,
        )
        .unwrap();
    let work: WorkId = store
        .call(|db| Ok(db.query_row("SELECT work_id FROM work", [], |r| r.get::<_, String>(0))?))
        .unwrap()
        .parse()
        .unwrap();
    let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"HTTP 401 fixture","providerStatus":401,"retryable":false,"workId":work})).unwrap();
    let encoded = serde_json::to_string(&error).unwrap();
    store
        .call(move |db| {
            db.execute(
                "UPDATE work SET status='failed',attempt=1,error_json=?",
                [encoded],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(
        router
            .process(
                Request::Retry {
                    request_id: EventId::new(),
                    work_id: work
                },
                None
            )
            .is_err()
    );
    let previous = old.clone();
    let current = old.clone();
    assert!(
        store
            .commit(
                EventId::new(),
                "test".into(),
                "unchanged".into(),
                move |tx, group| {
                    squad_core::router::retry::authorize_key_change(
                        tx,
                        group,
                        EventId::new(),
                        work,
                        &previous,
                        &current,
                    )?;
                    Ok(group.accepted(EventId::new()))
                }
            )
            .is_err(),
        "unchanged credential cannot grant retry"
    );
    let grant = store
        .commit(
            EventId::new(),
            "test".into(),
            "changed".into(),
            move |tx, group| {
                squad_core::router::retry::authorize_key_change(
                    tx,
                    group,
                    EventId::new(),
                    work,
                    &old,
                    &new,
                )?;
                Ok(group.accepted(EventId::new()))
            },
        )
        .unwrap();
    assert!(grant.events.iter().any(|e|matches!(&e.content,EnvelopePayload::WorkState(s) if s.work_id==work && s.error.as_ref().is_some_and(|e|e.retryable))));
    let accepted = router
        .process(
            Request::Retry {
                request_id: EventId::new(),
                work_id: work,
            },
            None,
        )
        .unwrap();
    assert!(matches!(accepted.result, RequestResult::Accepted { .. }));
    let replacement: WorkId = store
        .call(|db| {
            Ok(
                db.query_row("SELECT replacement_work_id FROM superseded", [], |r| {
                    r.get::<_, String>(0)
                })?,
            )
        })
        .unwrap()
        .parse()
        .unwrap();
    let owner = ExecutorKey::Member(member.clone());
    let claimed = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                work_id: replacement,
            })),
            Some(owner.clone()),
        )
        .unwrap();
    let RequestResult::Internal(InternalResult::Claimed(grant)) = claimed.result else {
        panic!("claim replacement")
    };
    store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json='{\"prompt\":\"1\",\"completion\":\"1\"}'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let started = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
                work_id: replacement,
                attempt: grant.work.attempt,
                fence: grant.fence,
                input_tokens: Some(10),
            })),
            Some(owner),
        )
        .unwrap();
    assert!(
        matches!(started.result,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)
    );
    let attempts: i64 = store
        .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(
        attempts, 0,
        "authorization and selecting Retry do not bypass provider-start admission"
    );
    assert_eq!(router.parse_context().unwrap().roster, vec![member]);
}
