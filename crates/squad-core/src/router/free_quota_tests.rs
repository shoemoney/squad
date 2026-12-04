use super::*;

fn native_quote(
    grill: bool,
    rounds: u32,
    judge_only: bool,
    approve: bool,
    reset_expired: bool,
    start_after_approval: bool,
) {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(move |db| {
        let commit_id = EventId::new();
        squad_store::commit::commit(db, commit_id, "native-paid-quote", &commit_id.to_string(), |tx, group| {
        let contest = ContestId::new();
        let plan_id = PlanId::new();
        let estimate = DebateEstimate {
            estimated_usd: 0.0,
            reserved_usd: 0.0,
            remaining_usd: 100.0,
            model_calls: 0,
        };
        let (plan, calls) = if grill {
            let frozen = GrillPreflight {
                setup: GrillSetup {
                    contest_id: contest,
                    leader: "alice".parse().unwrap(),
                    grillers: vec!["bob".parse().unwrap(), "carol".parse().unwrap()],
                    source_message_id: MessageId::new(),
                    initial_plan: "Build a bridge".into(),
                    focus: "Check the design".into(),
                    total_rounds: rounds,
                },
                answer_words: 400,
                plan_words: 800,
            };
            frozen.setup.validate().unwrap();
            let mut settings = serde_json::to_value(&frozen)?;
            settings["attemptShares"] = serde_json::json!({"grill.question:bob": 0});
            settings["stepInputBounds"] = serde_json::json!({});
            let mut estimate = estimate;
            estimate.model_calls = frozen.setup.normal_calls();
            (serde_json::to_value(ContestPreflight {
                contest_id: contest,
                kind: ContestKind::Grill,
                plan_id,
                expires_at: group.accepted_at + chrono::Duration::minutes(5),
                estimate,
                participants: frozen.setup.participants(),
                confirmation_required: false,
                warning: None,
                settings,
            })?, u64::from(rounds) * 10)
        } else {
            let mut plan = DebatePreflight {
                judge_only,
                debate_id: DebateId::new(),
                plan_id,
                expires_at: group.accepted_at + chrono::Duration::minutes(5),
                estimate,
                judge_model: Some("fixture/model:free".into()),
                warning: None,
                confirmation_required: false,
                debaters: ["alice".parse().unwrap(), "bob".parse().unwrap()],
                rounds,
                judge_requested: true,
                opening_round_required: true,
            };
            plan.estimate.model_calls = plan.planned_calls();
            plan.validate().unwrap();
            let calls = if judge_only { 3 } else { u64::from(rounds) * 6 + 7 };
            (serde_json::to_value(plan)?, calls)
        };
        // Insert the native saved plan after allocating an ordinary queued row;
        // this test exercises quote construction, not mode execution or failover.
        let event = envelope(EventId::new(), Actor::System, vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("FIXTURE").unwrap(), text: Text::new("fixture").unwrap(),
                work_id: None, debate_id: None, case_id: None, contest_id: None,
            }));
        let trigger = event.base.id;
        let cursor = group.push(tx, event)?;
        let committed=squad_store::events::at(tx,cursor.get())?;
        squad_store::history::project(tx,&squad_store::history::attributed(&committed,ContextId("alice".into()),"fixture",HistoryRole::User,None,"Frozen admitted paid continuation material".into())?)?;
        let work = Work {
            work_id: WorkId::new(), message_id: MessageId::new(),
            in_reply_to_message_id: Some(MessageId::new()), kind: WorkKind::Reply,
            target: Target::Member("alice".parse().unwrap()), context_id: ContextId("alice".into()),
            trigger_event_id: trigger, history_through: HistoryPosition::new(1).unwrap(), attempt: 1,
            debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None,
            max_output_tokens: Some(2048), contest_id: None, step_id: None,
        };
        let binding = ExecutorBinding { model: Text::new("fixture/model:free").unwrap(), effort: ReasoningEffort::Low };
        squad_store::work::insert(tx, &work, &binding, None)?;
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES (?,?,1,1,'{}',1,?,?)",
            params![contest.to_string(), if grill { "grill" } else { "debate" }, plan_id.to_string(), plan.to_string()])?;
        let mut failure = super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":(group.accepted_at + if reset_expired { chrono::Duration::seconds(-1) } else { chrono::Duration::hours(12) }).timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET contest_id=?1,scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?1),error_json=?2 WHERE work_id=?3", params![contest.to_string(), serde_json::to_string(&failure)?, work.work_id.to_string()])?;
        for (slug, price) in [("fixture/model:free", "0"), ("fixture/model", "0.000001")] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![slug, serde_json::json!({"prompt":price,"completion":price}).to_string(), group.accepted_at.to_rfc3339()])?;
        }
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?) WHERE work_id=?",params![plan_id.to_string(),work.work_id.to_string()])?;
        // Every positive paid quote requires the selected work's own durable
        // hold, even when the account is also paused by another job.
        {
            let pool = format!("plan:{plan_id}");
            let day = group.accepted_at.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
            squad_store::accounting::reserve(tx, &pool, None, &day, 0, 100_000_000)?;
            tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?", params![contest.to_string(), plan_id.to_string(), pool])?;
            tx.execute("UPDATE work SET runnable=0,scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticHold',json('true'),'$.quotaAutomaticReplacements',3,'$.quotaFirstPauseMs',?) WHERE work_id=?", params![group.accepted_at.timestamp_millis(),work.work_id.to_string()])?;
            group.push(tx,envelope(EventId::new(),Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {
                code:Text::new("FREE_QUOTA_AUTOMATIC_LIMIT").unwrap(),text:Text::new("Saved quota hold").unwrap(),work_id:Some(work.work_id),debate_id:None,case_id:None,contest_id:Some(contest),
            })))?;
        }
        paid(tx, group, EventId::new(), None, 100_000_000)?;
        let (amount, unit): (i64, i64) = tx.query_row("SELECT json_extract(map_json,'$.amountMicros'),json_extract(map_json,'$.unitMicros') FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'", [], |r| Ok((r.get(0)?,r.get(1)?)))?;
        assert_eq!(unit, 20_000);
        assert_eq!(amount, unit * i64::try_from(calls).unwrap());
        assert!(squad_store::free_quota::paid_binding(tx, Some(contest), "fixture/model:free")?.is_none());
        if approve {
            assert!(!squad_store::work::record(tx, work.work_id)?.unwrap().runnable, "a quote does not authorize dispatch");
            let quote_id: String = tx.query_row("SELECT json_extract(map_json,'$.quoteId') FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'", [], |r|r.get(0))?;
            let quote_id = quote_id.parse().unwrap();
            assert!(paid(tx, group, EventId::new(), Some(quote_id), 1).is_err(), "current cap still bounds explicit approval");
            assert!(!squad_store::work::record(tx, work.work_id)?.unwrap().runnable);
            paid(tx, group, EventId::new(), Some(quote_id), 100_000_000)?;
            assert!(squad_store::work::record(tx, work.work_id)?.unwrap().runnable, "accepted paid quote releases the held fresh row");
            assert_eq!(squad_store::free_quota::paid_binding(tx, Some(contest), "fixture/model:free")?.as_deref(), Some("fixture/model"));
        }
        Ok(group.accepted(commit_id))
        })?;
        Ok(())
    }).unwrap();
    if start_after_approval {
        let grant = store
            .call(|db| {
                let raw: String = db.query_row("SELECT work_id FROM work", [], |r| r.get(0))?;
                squad_store::leases::claim(
                    db,
                    raw.parse().unwrap(),
                    &ExecutorKey::Member("alice".parse().unwrap()),
                    chrono::Utc::now(),
                    None,
                )
            })
            .unwrap()
            .expect("approved held work can be claimed");
        let id = grant.work.work_id;
        let result = super::super::executor::start(
            &store,
            grant.owner.clone(),
            id,
            grant.work.attempt,
            grant.fence,
            Some(32),
            100_000_000,
        )
        .unwrap();
        assert!(
            matches!(
                result.result,
                RequestResult::Internal(InternalResult::Started(_))
            ),
            "{:?}",
            result.result
        );
        super::super::executor::start(
            &store,
            grant.owner,
            id,
            grant.work.attempt,
            grant.fence,
            Some(32),
            100_000_000,
        )
        .unwrap();
        store.call(move|db|{
            assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?",[id.to_string()],|r|r.get::<_,i64>(0))?,1);
            assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='running'",[id.to_string()],|r|r.get::<_,i64>(0))?,1,"paid approval must not erase the durable held-start publication authority");
            Ok(())
        }).unwrap();
    }
}

#[test]
fn native_debate_paid_quote_uses_full_attempt_bound() {
    native_quote(false, 2, false, false, false, false);
}
#[test]
fn native_judge_only_paid_quote_uses_final_judge_bound() {
    native_quote(false, 2, true, false, false, false);
}
#[test]
fn native_grill_paid_quote_uses_full_attempt_bound() {
    native_quote(true, 2, false, false, false, false);
}

#[test]
fn quota_limits_paid_confirmation_releases_hold_only_after_quote_and_cap_check() {
    native_quote(false, 2, false, true, false, false);
}

#[test]
fn quota_limits_held_quote_remains_available_after_account_reset() {
    native_quote(false, 2, false, true, true, false);
}

#[test]
fn quota_paid_start_after_hold_publishes_one_durable_running_event() {
    native_quote(false, 2, false, true, false, true);
}
