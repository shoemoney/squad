//! Recovery of execution ownership. Run under the sole writer's transaction.
use crate::{Result, error::invalid};
use rusqlite::{Connection, params};
use squad_protocol::*;

/// Startup invalidates every previous owner. Periodic scans invalidate expired leases.
/// The durable start ledger, rather than a delivered wakeup, consumes an ordinal.
pub fn recover(db: &Connection, startup: bool, now: DateTime) -> Result<Vec<WorkId>> {
    recover_matching(db, startup, now, None)
}
/// Recover one assignment without disturbing other live executors.
pub fn recover_work(db: &Connection, id: WorkId, now: DateTime) -> Result<Vec<WorkId>> {
    recover_matching(db, false, now, Some(id))
}
fn recover_matching(
    db: &Connection,
    startup: bool,
    now: DateTime,
    only: Option<WorkId>,
) -> Result<Vec<WorkId>> {
    let mut query = db.prepare("SELECT work_id FROM work WHERE status='running' AND (?1 OR lease_until<=?2 OR execution_deadline<=?2) AND (?3 IS NULL OR work_id=?3) ORDER BY trigger_event_seq,rowid")?;
    let ids = query
        .query_map(
            params![startup, now.to_rfc3339(), only.map(|id| id.to_string())],
            |r| r.get::<_, String>(0),
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut recovered = Vec::new();
    for id in ids {
        // The shared scan can run before the Grill driver. Preserve the cause
        // before clearing its attempt deadline, so an exhausted turn is still
        // reported as a timeout whichever recovery path wins the race.
        let work_id = id
            .parse()
            .map_err(|_| invalid("Invalid stored work identity"))?;
        let record = crate::work::record(db, work_id)?.ok_or(crate::StoreError::Unavailable)?;
        if crate::accounting::generation_zero_exhausted(db, work_id)? {
            // The physical history closes this sequence even when the process
            // died before the executor published its terminal WorkState.
            crate::accounting::release_unstarted_work(db, work_id)?;
            let mut error = serde_json::to_value(ErrorPayload {
                code: ErrorCode::RATE_LIMITED,
                text: Text::diagnostic(
                    "The provider rejected all four sends without a charge. Wait and retry (recommended), choose another model, or cancel.",
                ),
                retryable: true,
                work_id: Some(work_id),
                contest_id: record.executable.as_ref().and_then(|work| work.contest_id),
                debate_id: None,
                case_id: None,
                related_event_id: None,
                earliest_cursor: None,
                retry_action: Some(RetryAction {
                    kind: RetryKind::Retry,
                    work_id,
                }),
                provider_status: Some(429),
                provider_message: None,
                recovery: None,
            })?;
            // Retain an already saved provider diagnosis if the terminal writer
            // reached that step before it lost ownership.
            if let Some(saved) = &record.error {
                error = serde_json::to_value(saved)?;
            }
            db.execute(
                "UPDATE work SET attempt=attempt-1,status='failed',runnable=0,lease_owner=NULL,
                 lease_until=NULL,lease_fence=lease_fence+1,provider_may_have_started=0,error_json=?
                 WHERE work_id=?",
                params![serde_json::to_string(&error)?, id],
            )?;
            recovered.push(work_id);
            continue;
        }
        let managed_unsent =
            crate::accounting::generation_can_recover(db, work_id, record.attempt, true)?;
        let known_native_failure =
            crate::accounting::generation_has_definite_end(db, work_id, record.attempt)?;
        // A prepared native attempt is ledgered before any provider I/O.
        // Exclude that proof here so every uncertainty path sees it as unsent.
        let started = !managed_unsent && db.query_row(
            "SELECT provider_may_have_started=1 OR EXISTS(SELECT 1 FROM attempts WHERE attempts.work_id=work.work_id AND attempts.attempt=work.attempt) FROM work WHERE work_id=?",
            [&id], |r| r.get::<_, bool>(0),
        )?;
        if record.kind.grill_composition().is_some()
            && started
            && (record.deadline.is_some_and(|deadline| now >= deadline)
                || record.lease_until.is_some_and(|lease| now >= lease))
        {
            let failure = ErrorPayload {
                code: ErrorCode::PROVIDER_TIMEOUT,
                text: Text::new("Grill attempt deadline or lease expired").expect("literal"),
                retryable: false,
                work_id: Some(work_id),
                contest_id: record.executable.as_ref().and_then(|work| work.contest_id),
                debate_id: None,
                case_id: None,
                related_event_id: None,
                earliest_cursor: None,
                retry_action: None,
                provider_status: None,
                provider_message: None,
                recovery: None,
            };
            db.execute(
                "UPDATE work SET error_json=? WHERE work_id=?",
                params![serde_json::to_string(&failure)?, id],
            )?;
        }
        // Admission is a durable uncertainty boundary, not evidence of a
        // recoverable provider result. Never silently submit this work again.
        let known_local_result: bool = known_native_failure || db.query_row(
            "SELECT EXISTS(SELECT 1 FROM judge_repairs WHERE work_id=?1 AND attempt=?2) OR EXISTS(SELECT 1 FROM mode_repairs WHERE work_id=?1 AND attempt=?2)",
            params![id,record.attempt.saturating_add(1)], |r|r.get(0),
        )?;
        if started && !known_local_result {
            let mut failure = ErrorPayload {
                // Preserve a known elapsed execution deadline independently
                // of the missing result. Recovery still never resubmits it.
                code: if record.deadline.is_some_and(|deadline| now >= deadline) {
                    ErrorCode::PROVIDER_TIMEOUT
                } else {
                    ErrorCode::PROVIDER_ERROR
                },
                text: Text::diagnostic(
                    "This request durably started, but no local result was committed before its owner stopped. Its result and possible charge are unknown. It will not be submitted again automatically; saved answers and unresolved charges are retained. Waiting can resolve billing; it cannot retrieve the lost answer. To start again, Stop this saved run, choose models, then submit a fresh request for price review.",
                ),
                retryable: false,
                work_id: Some(work_id),
                contest_id: record.executable.as_ref().and_then(|work| work.contest_id),
                debate_id: record.executable.as_ref().and_then(|work| work.debate_id),
                case_id: record.executable.as_ref().and_then(|work| work.case_id),
                related_event_id: None,
                earliest_cursor: None,
                retry_action: None,
                provider_status: None,
                provider_message: None,
                recovery: None,
            };
            failure.recovery = Some(RecoveryDecision {
                options: vec![
                    RecoveryOption { entry_tokens: None, key: "Enter".into(), label: "Keep saved results; return without another request (recommended, $0 new spend)".into(), selected: true, action: RecoveryAction::Cancel, draft: None },
                    RecoveryOption { entry_tokens: None, key: "m".into(), label: "After Stop: choose models, then submit a fresh request for price review".into(), selected: false, action: RecoveryAction::Models, draft: None },
                    RecoveryOption { entry_tokens: None, key: "s".into(), label: "Stop this saved run; keep answers and charges".into(), selected: false, action: RecoveryAction::Submit, draft: Some("/stop".into()) },
                ], details: serde_json::json!({"resultUnknown":true,"automaticResubmission":false}),
            });
            db.execute("UPDATE work SET status='failed',runnable=0,lease_owner=NULL,lease_until=NULL,lease_fence=lease_fence+1,execution_deadline=NULL,error_json=?,scheduling_meta=json_set(scheduling_meta,'$.resultUnknown',json('true')) WHERE work_id=?", params![serde_json::to_string(&failure)?,id])?;
            if let Some(contest) = failure.contest_id {
                db.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) SELECT contest_id,'resultUnknown',?1 FROM contests WHERE contest_id=?2 AND kind!='tournament' ON CONFLICT(contest_id,scope_key) DO NOTHING",params![serde_json::json!({"workId":work_id,"error":failure,"newProviderStartsPaused":true}).to_string(),contest.to_string()])?;
            }
            crate::accounting::release_unstarted_work(db, work_id)?;
            recovered.push(work_id);
            continue;
        }
        // An attempt row is conservative evidence even if an interrupted older
        // implementation failed to persist its convenience flag.
        db.execute("UPDATE work SET attempt=attempt-CASE WHEN ?2 OR (provider_may_have_started=0 AND NOT EXISTS(SELECT 1 FROM attempts WHERE attempts.work_id=work.work_id AND attempts.attempt=work.attempt)) THEN 1 ELSE 0 END, status='queued',lease_owner=NULL,lease_until=NULL,lease_fence=lease_fence+1,provider_may_have_started=0,execution_deadline=CASE WHEN ?2 OR ?3 THEN execution_deadline WHEN kind LIKE 'probe.%' OR kind LIKE 'grill.%' OR kind IN ('tune.cases','tune.freeze','tune.execute','tune.score','tune.mutate','bass_ackwards_prd.done','bass_ackwards_prd.freeze','bass_ackwards_prd.tree','bass_ackwards_prd.merge','bass_ackwards_prd.review','bass_ackwards_prd.revise','bass_ackwards_prd.must_have','bass_ackwards_prd.finalize','bass_ackwards_prd.apply','forge.draft','forge.rank','forge.fuse','forge.judge','forecast.frame','forecast.estimate','forecast.revise','forecast.cruxes','decide.options','decide.shortlist','decide.criteria','decide.freeze','decide.score','decide.explain','negotiate.map','negotiate.brief','negotiate.package','negotiate.move','negotiate.counter','negotiate.playbook','blow_it_up.attack','negative_nancy.attack','negative_nancy.revision','blow_it_up.challenge','blow_it_up.rule','readback.interpret','readback.diff','readback.rewrite','debug.hypothesize','debug.merge','debug.test','debug.select','debug.report','trace.extract','trace.merge','trace.verify','trace.assemble','rank.compare','rank.explain') THEN NULL ELSE execution_deadline END WHERE work_id=?1", params![id,managed_unsent,known_native_failure])?;
        if !managed_unsent {
            crate::accounting::release_unstarted_lease(
                db,
                id.parse()
                    .map_err(|_| invalid("Invalid stored work identity"))?,
            )?;
        }
        recovered.push(
            id.parse()
                .map_err(|_| invalid("Invalid stored work identity"))?,
        );
    }
    Ok(recovered)
}

/// Only unfinished, eligible work is a wakeup candidate. Held and terminal work
/// stays stored, including exhausted judge work awaiting its owning outcome policy.
pub fn eligible(db: &Connection) -> Result<Vec<WorkRecord>> {
    eligible_at(db, chrono::Utc::now())
}
pub fn eligible_at(db: &Connection, now: DateTime) -> Result<Vec<WorkRecord>> {
    let mut query = db.prepare("SELECT work_id FROM work WHERE status IN ('queued','running') AND runnable=1 AND held_by_contest_id IS NULL AND epoch=(SELECT epoch FROM room_meta) AND (execution_deadline IS NULL OR execution_deadline>?1) ORDER BY trigger_event_seq,rowid")?;
    let ids = query
        .query_map([now.to_rfc3339()], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    // Most rooms have no quota barrier. Retain the original queue-read path
    // instead of decoding every work template and checking it a second time.
    let available = if crate::free_quota::active(db, now)?.is_none() {
        ids
    } else {
        let mut available = Vec::new();
        for id in ids {
            let work_id = id
                .parse()
                .map_err(|_| invalid("Invalid stored work identity"))?;
            if let Some((work, binding)) = crate::work::template(db, work_id)?
                && (crate::free_quota::paid_binding(db, work.contest_id, binding.model.as_str())?
                    .is_some()
                    || !crate::free_quota::blocked(db, binding.model.as_str(), now)?)
            {
                available.push(id);
            }
        }
        available
    };
    available
        .into_iter()
        .map(|id| {
            crate::work::record(
                db,
                id.parse()
                    .map_err(|_| invalid("Invalid stored work identity"))?,
            )?
            .ok_or(crate::StoreError::Unavailable)
        })
        .collect::<Result<Vec<_>>>()
        .map(|records| {
            records
                .into_iter()
                .filter(|record| {
                    record.status == WorkStatus::Running
                        || record.attempt < u32::from(constants::attempt_limit(&record.kind))
                })
                .collect()
        })
}

/// Single lease authority for interactive and invocation-scoped dispatch.
pub fn claim(
    db: &Connection,
    id: WorkId,
    key: &ExecutorKey,
    now: DateTime,
    scope: Option<&[WorkId]>,
) -> Result<Option<ExecutionGrant>> {
    if scope.is_some_and(|scope| !scope.contains(&id)) {
        return Ok(None);
    }
    let Some((mut work, mut binding)) = crate::work::template(db, id)? else {
        return Ok(None);
    };
    if let Some(model) =
        crate::free_quota::paid_binding(db, work.contest_id, binding.model.as_str())?
    {
        let approved = work
            .contest_id
            .map(|contest| {
                crate::free_quota::approved_paid_binding(db, contest, binding.model.as_str())
            })
            .transpose()?
            .flatten();
        binding.model = Text::diagnostic(model);
        if let Some(approval) = approved {
            db.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.binding.model',?,'$.selectedPriceClass','paid','$.quotaPaidApproval',json(?)) WHERE work_id=?",
                params![binding.model.as_str(),serde_json::to_string(&approval)?,id.to_string()],
            )?;
        } else {
            db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.binding.model',?) WHERE work_id=?", params![binding.model.as_str(), id.to_string()])?;
        }
    }
    if crate::free_quota::blocked(db, binding.model.as_str(), now)? {
        return Ok(None);
    }
    if !key.owns(&work) {
        return Err(crate::StoreError::Domain(
            ErrorCode::PRODUCER_FORBIDDEN,
            "Executor does not own work",
        ));
    }
    let scope = scope.map(serde_json::to_string).transpose()?;
    let boundary: i64 = db.query_row(
        "SELECT COALESCE(MAX(pos),0) FROM history WHERE context_id=?",
        [&work.context_id.0],
        |r| r.get(0),
    )?;
    if boundary == 0 {
        return Ok(None);
    }
    let lease = now
        .checked_add_signed(chrono::Duration::milliseconds(
            constants::WORK_LEASE_MS as i64,
        ))
        .ok_or_else(|| crate::error::invalid("Lease timestamp overflow"))?;
    let execution_deadline = if work.kind.is_probe()
        || work.kind.grill_composition().is_some()
        || work.kind.new_mode_kind().is_some()
    {
        let deadline = now
            .checked_add_signed(chrono::Duration::milliseconds(
                if work.kind == WorkKind::ProbeReport || work.kind.new_mode_judge() {
                    constants::FINAL_JUDGE_DEADLINE_MS
                } else if work.kind == WorkKind::NegativeNancyRevision {
                    // A whole-plan rewrite is given time in proportion to its allowance.
                    constants::entry_generation_timeout_ms(
                        work.max_output_tokens
                            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
                    )
                } else {
                    constants::DEBATE_TURN_DEADLINE_MS
                } as i64,
            ))
            .ok_or_else(|| invalid("Execution deadline timestamp overflow"))?;
        Some(deadline)
    } else {
        None
    };

    let changed=db.execute("UPDATE work SET status='running',attempt=attempt+1,provider_may_have_started=0,history_through=COALESCE(history_through,?1),lease_owner=?2,lease_fence=lease_fence+1,lease_until=?3 WHERE work_id=?4 AND status='queued' AND runnable=1 AND held_by_contest_id IS NULL AND epoch=(SELECT epoch FROM room_meta) AND (execution_deadline IS NULL OR execution_deadline>?5) AND attempt<?7 AND NOT EXISTS(SELECT 1 FROM work prior WHERE (?6 IS NULL OR prior.work_id IN (SELECT value FROM json_each(?6))) AND json_type(prior.scheduling_meta,'$.openModeDormant') IS NULL AND prior.context_id=work.context_id AND prior.runnable=1 AND prior.held_by_contest_id IS NULL AND prior.status IN ('queued','running') AND (prior.trigger_event_seq<work.trigger_event_seq OR (prior.trigger_event_seq=work.trigger_event_seq AND prior.rowid<work.rowid)))",params![boundary,serde_json::to_string(key)?,lease.to_rfc3339(),id.to_string(),now.to_rfc3339(),scope,constants::attempt_limit(&work.kind)])?;
    if changed == 0 {
        return Ok(None);
    }
    if let Some(deadline) = execution_deadline {
        db.execute(
            r#"UPDATE work SET execution_deadline=? WHERE work_id=?
               AND (execution_deadline IS NULL OR
                    json_type(scheduling_meta,'$.nativeGenerations."' || attempt || '"') IS NULL)"#,
            params![deadline.to_rfc3339(), id.to_string()],
        )?;
    }
    let (attempt,pos,fence,epoch,deadline):(u32,i64,i64,i64,Option<String>)=db.query_row("SELECT attempt,history_through,lease_fence,epoch,execution_deadline FROM work WHERE work_id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    work.attempt = attempt;
    work.history_through = HistoryPosition::new(pos).map_err(invalid)?;
    Ok(Some(ExecutionGrant {
        price_ceiling: None,
        binding,
        work,
        owner: key.clone(),
        fence: u64::try_from(fence).map_err(|_| invalid("Negative stored lease fence"))?,
        epoch: u64::try_from(epoch).map_err(|_| invalid("Negative stored epoch"))?,
        lease_until: lease,
        deadline: deadline
            .map(|s| s.parse().map_err(|_| invalid("Invalid stored deadline")))
            .transpose()?,
    }))
}
