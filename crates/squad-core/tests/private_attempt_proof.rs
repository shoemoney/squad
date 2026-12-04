//! Raw rejected provider output is private attempt evidence, never public usage.
use squad_core::{
    export::{self, ExportSource},
    router::{Router, envelope},
};
use squad_protocol::*;
use squad_store::{Store, commit::commit};
use std::{collections::BTreeMap, path::PathBuf};

const CANARY: &str = "PRIVATE_REJECTED_OUTPUT_CANARY_51";
const MODE_CANARY: &str = "PRIVATE_MODE_REPAIR_CANARY_71";
const JUDGE_CANARY: &str = "PRIVATE_JUDGE_REPAIR_CANARY_83";
const MODEL: &str = "fixture/private-proof-judge";
struct Fixture {
    _dir: tempfile::TempDir,
    path: PathBuf,
    store: Store,
    work: WorkId,
    account_events: Vec<CommittedEnvelope>,
    grant: ExecutionGrant,
    record: UsageRecord,
}
fn fixture(content: String, terminal_error: String) -> Fixture {
    fixture_cost(content, terminal_error, 0.0)
}
fn fixture_cost(content: String, terminal_error: String, cost: f64) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("squad.db");
    let store = Store::open(&path).unwrap();
    let work=store.call(|db| {
        let request=EventId::new();let mut work_id=None;
        commit(db,request,"native private judge fixture",&request.to_string(),|tx,group| {
            tx.execute("INSERT INTO catalog VALUES (?,131072,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",rusqlite::params![MODEL,group.accepted_at.to_rfc3339()])?;
            let source=group.push(tx,envelope(request,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FIXTURE").unwrap(),text:Text::new("Public question for judge").unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:None})))?;
            let source=squad_store::events::at(tx,source.get())?;
            let case=CaseId::new();let context=ContextId(format!("judge:{case}"));
            let boundary=squad_store::history::project(tx,&squad_store::history::attributed(&source,context.clone(),"judge-proof",HistoryRole::User,None,"Public question for judge".into())?)?.unwrap();
            let work=Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:None,kind:WorkKind::Judge,target:Target::Judge,context_id:context,trigger_event_id:source.base.id,history_through:boundary,attempt:1,debate_id:None,round:None,replay:None,case_id:Some(case),prompt_ref:None,max_output_tokens:Some(128),contest_id:None,step_id:None};
            let opened=CaseOpened {case_id:case,judge_invocation_id:EventId::new(),work_id:Some(work.work_id),judge_model:Text::new(MODEL).unwrap(),material:CaseMaterial::Standalone {messages:vec![ResolvedQuote {event_id:source.base.id,author:Actor::System,text:"Public question for judge".into()}],question:Text::new("Public question for judge").unwrap()},debate_id:None,contest_id:None};
            let seq=group.push(tx,envelope(request,Actor::System,vec![Recipient::Me],EnvelopePayload::CaseOpened(opened.clone())))?;
            squad_store::cases::open(tx,&opened,seq)?;
            squad_store::work::insert(tx,&work,&ExecutorBinding {model:Text::new(MODEL).unwrap(),effort:ReasoningEffort::High},None)?;
            work_id=Some(work.work_id);Ok(group.accepted(request))
        })?;Ok(work_id.unwrap())
    }).unwrap();
    let grant = store
        .call(move |db| {
            let owner =
                squad_store::work::owner(&squad_store::work::template(db, work)?.unwrap().0)?;
            let now = chrono::Utc::now();
            let grant = squad_store::leases::claim(db, work, &owner, now, None)?.unwrap();
            squad_store::accounting::start(
                db,
                &grant,
                now,
                &chrono::Local::now().format("%Y-%m-%d").to_string(),
                1_000_000,
            )?;
            Ok(grant)
        })
        .unwrap();
    let mut router = Router::new(
        store.clone(),
        vec!["alice".parse().unwrap()],
        BTreeMap::from([("judge".into(), grant.binding.clone())]),
        1_000_000,
    )
    .unwrap();
    // This is the real completed provider proof for an invalid judge response,
    // not an accepted CaseRuling. An Account transaction must preserve it only
    // privately so the following bounded schema repair can inspect it.
    assert!(serde_json::from_str::<serde_json::Value>(&content).is_err());
    let record = UsageRecord {
        work_id: work,
        attempt: grant.work.attempt,
        target: grant.work.target.clone(),
        context_id: grant.work.context_id.clone(),
        provider_request_id: Some("fixture-private-proof-id".into()),
        model: grant.binding.model.clone(),
        started_at: chrono::Utc::now(),
        ended_at: Some(chrono::Utc::now()),
        outcome: UsageOutcome::Completed,
        usage: Some(Usage {
            input_tokens: 12,
            output_tokens: 8,
            cost_usd: Some(cost),
        }),
        estimated_cost_usd: None,
        debate_id: None,
        case_id: grant.work.case_id,
        contest_id: None,
        response_model: Some(grant.binding.model.clone()),
        day: chrono::Local::now().format("%Y-%m-%d").to_string(),
        provider_metadata: BTreeMap::from([
            (
                "providerResult".into(),
                serde_json::json!({"content":content,"finishReason":"stop"}),
            ),
            (
                "providerTerminalResponse".into(),
                serde_json::json!({"error":terminal_error,"status":400,"kind":"bad_request"}),
            ),
        ]),
    };
    // A prior paid receipt establishes an unambiguous correction baseline.
    if cost > 0.0 {
        let mut preliminary = record.clone();
        preliminary.usage.as_mut().unwrap().cost_usd = Some(0.01);
        preliminary.provider_metadata.clear();
        let owner = squad_store::work::owner(&grant.work).unwrap();
        router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: preliminary,
                })),
                Some(owner),
            )
            .unwrap();
        store.call(move |db| {
            let proof: Option<String> = db.query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=?", [work.to_string()], |r| r.get(0))?;
            assert!(proof.is_none(), "preliminary billing has no private response proof");
            Ok(())
        }).unwrap();
    }
    let owner = squad_store::work::owner(&grant.work).unwrap();
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: record.clone(),
            })),
            Some(owner),
        )
        .unwrap();
    assert!(matches!(outcome.result, RequestResult::Accepted { .. }));
    Fixture {
        _dir: dir,
        path,
        store,
        work,
        account_events: outcome.events,
        grant,
        record,
    }
}
fn short() -> Fixture {
    fixture(
        format!("{CANARY}: invalid rejected judge JSON"),
        format!("{CANARY}: private terminal error"),
    )
}
fn assert_private_exit(value: &str) {
    for canary in [CANARY, MODE_CANARY, JUDGE_CANARY] {
        assert!(
            !value.contains(canary),
            "raw private judge proof escaped: {value}"
        );
    }
    assert!(
        !value.contains("privateAttemptResults"),
        "private storage key is not public projection data"
    );
    assert!(
        !value.contains("providerResult"),
        "raw result proof key must not be a public usage field"
    );
    assert!(
        !value.contains("providerTerminalResponse"),
        "raw terminal proof key must not be a public usage field"
    );
}

#[test]
fn private_attempt_proof_public_snapshot_excludes_rejected_raw_text() {
    let f = short();
    let public = f
        .store
        .call(|db| {
            squad_core::state::snapshot(
                db,
                &["alice".parse().unwrap()],
                &BTreeMap::new(),
                &chrono::Local::now().format("%Y-%m-%d").to_string(),
                1_000_000,
            )
        })
        .unwrap();
    assert_private_exit(&serde_json::to_string(&public).unwrap());
    let snapshot = ExportSource::snapshot(&f.store).unwrap();
    assert_private_exit(&serde_json::to_string(&snapshot.events).unwrap());
}

#[test]
fn private_attempt_proof_committed_feed_and_reopened_replay_exclude_rejected_raw_text() {
    let Fixture {
        _dir,
        path,
        store,
        account_events,
        ..
    } = short();
    assert_private_exit(&serde_json::to_string(&account_events).unwrap());
    drop(store);
    let reopened = Store::open(&path).unwrap();
    let replay = reopened
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    assert_private_exit(&serde_json::to_string(&replay).unwrap());
    assert!(
        replay
            .iter()
            .any(|e| matches!(e.content, EnvelopePayload::UsageRecord(_))),
        "public accounting remains observable"
    );
}

#[test]
fn private_attempt_proof_full_room_markdown_excludes_rejected_raw_text() {
    let f = short();
    let markdown = export::export(&f.store, ExportScope::Room, None).unwrap();
    assert_private_exit(&markdown);
    let offline = export::export(
        &export::StoreExportSource::new(&f.path),
        ExportScope::Room,
        None,
    )
    .unwrap();
    assert_private_exit(&offline);
}

#[test]
fn private_attempt_proof_readable_save_markdown_excludes_rejected_raw_text() {
    let f = short();
    let full = export::export(&f.store, ExportScope::Room, None).unwrap();
    // This is the same public readable result renderer used by SaveSource::Export.
    let readable = export::result::render(
        &full,
        ContestKind::Debate,
        &export::result::ResultMeta::default(),
    );
    assert_private_exit(&readable);
}

#[test]
fn private_attempt_proof_is_private_utf8_bounded_and_short_proof_stays_available() {
    for (content, error) in [
        (
            format!("{CANARY}: invalid rejected judge JSON"),
            format!("{CANARY}: private terminal error"),
        ),
        (
            format!("{CANARY}{}", "🦀é".repeat(5000)),
            format!("{CANARY}{}", "界🦀".repeat(5000)),
        ),
    ] {
        let f = fixture(content.clone(), error.clone());
        let work = f.work;
        let proof=f.store.call(move |db| {
            let raw:String=db.query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=?",[work.to_string()],|r|r.get(0))?;
            Ok(serde_json::from_str::<serde_json::Value>(&raw)?)
        }).unwrap();
        let saved_content = proof["providerResult"]["content"]["prefix"]
            .as_str()
            .unwrap();
        let saved_error = proof["providerTerminalResponse"]["error"]["prefix"]
            .as_str()
            .unwrap();
        assert!(
            saved_content.len() + saved_error.len() <= 4096,
            "the per-attempt limit is total raw UTF-8 bytes, not per-field or characters"
        );
        assert!(content.starts_with(saved_content));
        assert!(error.starts_with(saved_error));
        for (name, text, retained) in [
            ("providerResult", &content, saved_content),
            ("providerTerminalResponse", &error, saved_error),
        ] {
            let field = if name == "providerResult" {
                "content"
            } else {
                "error"
            };
            assert_eq!(proof[name][field]["bytes"], text.len());
            assert_eq!(
                proof[name][field]["digest"],
                squad_store::commit::digest(text).unwrap()
            );
            assert_eq!(
                proof[name][field]["truncated"],
                retained.len() != text.len()
            );
        }
        if content.len() + error.len() <= 4096 {
            assert_eq!(saved_content, content);
            assert_eq!(saved_error, error);
        } else {
            assert!(
                proof["providerResult"]["content"]["truncated"]
                    .as_bool()
                    .unwrap()
            );
        }
    }
}

#[test]
fn private_repair_tables_content_and_metadata_are_not_read_by_public_core_projections() {
    let f = short();
    let work = f.work;
    f.store
        .call(move |db| {
            let case: String = db.query_row(
                "SELECT case_id FROM work WHERE work_id=?",
                [work.to_string()],
                |r| r.get(0),
            )?;
            for (table, canary) in [
                ("judge_repairs", JUDGE_CANARY),
                ("mode_repairs", MODE_CANARY),
            ] {
                let errors =
                    serde_json::json!([format!("{canary}_VALIDATION_METADATA")]).to_string();
                if table == "judge_repairs" {
                    db.execute(
                        "INSERT INTO judge_repairs VALUES (?,2,?,?,?)",
                        rusqlite::params![work.to_string(), case, canary, errors],
                    )?;
                } else {
                    db.execute(
                        "INSERT INTO mode_repairs VALUES (?,2,?,?)",
                        rusqlite::params![work.to_string(), canary, errors],
                    )?;
                }
                let stored: (String, String) = db.query_row(
                    &format!(
                        "SELECT rejected_output,validation_errors_json FROM {table} WHERE work_id=?"
                    ),
                    [work.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                assert!(stored.0.contains(canary) && stored.1.contains(canary));
            }
            Ok(())
        })
        .unwrap();
    let project = || {
        let public = f
            .store
            .call(|db| {
                squad_core::state::snapshot(
                    db,
                    &["alice".parse().unwrap()],
                    &BTreeMap::new(),
                    &chrono::Local::now().format("%Y-%m-%d").to_string(),
                    1_000_000,
                )
            })
            .unwrap();
        let snapshot = ExportSource::snapshot(&f.store).unwrap();
        let markdown = export::export(&f.store, ExportScope::Room, None).unwrap();
        let offline = export::export(
            &export::StoreExportSource::new(&f.path),
            ExportScope::Room,
            None,
        )
        .unwrap();
        // These serialized public projections are core inputs to tool results;
        // actual MCP dispatch is covered by its owning crate, not this test.
        // Idle presence is stamped at snapshot time; it is unrelated to any
        // private-table read. Normalize only this volatile observation clock.
        let mut public = serde_json::to_value(&public).unwrap();
        for participant in public["participants"].as_array_mut().unwrap() {
            participant.as_object_mut().unwrap().remove("observedAt");
        }
        let values = [
            serde_json::to_string(&public).unwrap(),
            format!("{snapshot:?}"),
            markdown,
            offline,
        ];
        for value in &values {
            assert_private_exit(value);
        }
        values
    };
    let before = project();
    // Successful identical projections after removing both tables prove these
    // paths do not even query private repair content or its validation metadata.
    f.store
        .call(|db| {
            db.execute("DROP TABLE mode_repairs", [])?;
            db.execute("DROP TABLE judge_repairs", [])?;
            Ok(())
        })
        .unwrap();
    assert_eq!(project(), before);
}

#[test]
fn private_paid_rejected_result_settles_actual_cost_once_in_the_proof_commit() {
    let f = fixture_cost(
        format!("{CANARY}: invalid judge JSON"),
        format!("{CANARY}: validation rejected"),
        0.05,
    );
    let proof_work = f.work;
    f.store.call(move |db| {
        let proof: String = db.query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=?", [proof_work.to_string()], |r| r.get(0))?;
        assert!(proof.contains(CANARY), "actual-cost Account commits raw evidence privately before any replay");
        Ok(())
    }).unwrap();
    let grant = f.grant.clone();
    let record = f.record.clone();
    let mut router = Router::new(
        f.store.clone(),
        vec!["alice".parse().unwrap()],
        BTreeMap::from([("judge".into(), grant.binding.clone())]),
        1_000_000,
    )
    .unwrap();
    router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record,
            })),
            Some(squad_store::work::owner(&grant.work).unwrap()),
        )
        .unwrap();
    let work = f.work;
    f.store.call(move |db| {
        let (cost, unresolved): (i64, bool) = db.query_row("SELECT reported_cost_micros,unresolved FROM attempts WHERE work_id=? AND attempt=1", [work.to_string()], |r| Ok((r.get(0)?,r.get(1)?)))?;
        assert_eq!(cost, 50_000);
        assert!(!unresolved);
        let proof: String = db.query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1') FROM work WHERE work_id=?", [work.to_string()], |r|r.get(0))?;
        assert!(proof.contains(CANARY));
        let events = squad_store::events::page(db, None, usize::MAX)?;
        assert_private_exit(&serde_json::to_string(&events)?);
        assert_eq!(events.iter().filter(|event| matches!(&event.content, EnvelopePayload::SystemNotice(n) if n.code.as_str()==billing::COST_CORRECTION_NOTICE_CODE)).count(), 1);
        Ok(())
    }).unwrap();
    assert!(f.account_events.iter().any(|event| matches!(&event.content, EnvelopePayload::UsageRecord(r) if billing::reported_cost_usd(r)==Some(0.05))));
    assert!(f.account_events.iter().any(|event| matches!(&event.content, EnvelopePayload::SystemNotice(n) if n.code.as_str()==billing::COST_CORRECTION_NOTICE_CODE)));
}
