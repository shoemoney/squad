//! Price both phases before question-first collection can allocate ordinary work.
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
use std::collections::BTreeMap;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Pending {
    #[serde(rename = "questionFirstQuote")]
    question_first_quote: bool,
    original_id: EventId,
    input: UserMessageInput,
    parsed: ParsedInput,
    fresh: bool,
    #[serde(default)]
    resume_existing: bool,
    #[serde(default)]
    collection_bindings: Option<BTreeMap<String, ExecutorBinding>>,
    bindings: BTreeMap<String, ExecutorBinding>,
}

pub(super) fn is_quote(tx: &Transaction<'_>, contest: ContestId) -> Result<bool> {
    Ok(tx.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND json_extract(pending_request_json,'$.questionFirstQuote')=1)", [contest.to_string()], |r| r.get(0))?)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prepare(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    input: UserMessageInput,
    parsed: ParsedInput,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
    threshold: f64,
    preconfirmed: bool,
    fresh: bool,
    resume: Option<ContestId>,
) -> Result<RequestResult> {
    let ParsedInput::QuestionFirst {
        mode,
        candidates,
        rounds,
        ..
    } = &parsed
    else {
        return Err(stale());
    };
    if tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1 AND contest_id<>?)",
        [resume.map(|c| c.to_string()).unwrap_or_default()],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(StoreError::Domain(
            ErrorCode::DEBATE_BUSY,
            "A contest is already running. Stop it before starting another.",
        ));
    }
    let collection_bindings = if let Some(contest) = resume {
        let saved = legacy_bindings(tx, contest, bindings)?;
        // The speculative native Grill quote must ignore only this held collection.
        tx.execute("UPDATE contests SET pending_request_json=json_set(pending_request_json,'$.questionFirstQuote',1) WHERE contest_id=?",[contest.to_string()])?;
        Some(saved)
    } else {
        None
    };
    let quote = super::question_first_quote::build(
        tx,
        &input,
        &parsed,
        bindings,
        config,
        fresh,
        collection_bindings.as_ref(),
    )?;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let within_limit = match squad_store::accounting::admit(
        tx,
        &day,
        squad_store::accounting::reservation_micros(quote.estimate.reserved_usd).map_err(|_| {
            StoreError::Domain(
                ErrorCode::COST_UNKNOWN,
                "Question-first cost cannot be represented safely. Choose other models or cancel.",
            )
        })?,
        max,
    ) {
        Ok(()) => true,
        Err(e) if resume.is_some() && e.domain_code() == Some(ErrorCode::DAILY_MAX_REACHED) => {
            false
        }
        Err(e) => return Err(e),
    };
    let spend = squad_store::accounting::daily(tx, &day)?;
    let contest = resume.unwrap_or_default();
    let kind = if *mode == parser::QuestionFirstMode::Grill {
        ContestKind::Grill
    } else {
        ContestKind::Debate
    };
    let plan=ContestPreflight {
        contest_id:contest,kind,plan_id:PlanId::new(),
        expires_at:g.accepted_at+chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64),
        estimate:DebateEstimate {remaining_usd:max.saturating_sub(spend.spent_micros).saturating_sub(spend.reserved_micros) as f64/1e6,..quote.estimate},
        participants:candidates.clone(),confirmation_required:!within_limit || quote.estimate.estimated_usd>threshold,
        warning:Some(Text::new("Includes first answers from every addressed member plus the selected contest. After you choose participants, their actual contest price is checked again before contest work starts.").expect("literal")),
        settings:serde_json::json!({"questionFirst":true,"rounds":rounds,"collectionEstimate":quote.collection,"contestEstimate":quote.contest}),
    };
    let state = if resume.is_some() {
        let raw: String = tx.query_row(
            "SELECT state_json FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |r| r.get(0),
        )?;
        serde_json::from_str(&raw)?
    } else {
        ContestSelectionState {
            contest_id: contest,
            kind,
            state: ContestSelectionStatus::CollectingAnswers,
            state_version: 1,
            question_message_id: input.message_id,
            addressed: candidates.clone(),
            answers: vec![],
            required_picks: if kind == ContestKind::Grill { 1 } else { 2 },
        }
    };
    let pending = Pending {
        question_first_quote: true,
        original_id: id,
        input,
        parsed,
        fresh,
        resume_existing: resume.is_some(),
        collection_bindings,
        bindings: bindings.clone(),
    };
    if resume.is_some() {
        tx.execute("UPDATE contests SET pending_request_json=?,plan_id=?,plan_json=?,expires_at=? WHERE contest_id=?",params![serde_json::to_string(&pending)?,plan.plan_id.to_string(),serde_json::to_string(&PendingPreflight::Contest(plan.clone()))?,plan.expires_at.to_rfc3339(),contest.to_string()])?;
    } else {
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,pending_request_json,plan_id,plan_json,expires_at) VALUES (?, ?,(SELECT epoch FROM room_meta),1,?,1,?,?,?,?)",params![contest.to_string(),kind.as_str(),serde_json::to_string(&state)?,serde_json::to_string(&pending)?,plan.plan_id.to_string(),serde_json::to_string(&PendingPreflight::Contest(plan.clone()))?,plan.expires_at.to_rfc3339()])?;
    }
    let seq = publish(tx, g, id, &plan, preconfirmed, false)?;
    if preconfirmed || !plan.confirmation_required {
        return resolve(
            tx,
            g,
            id,
            contest,
            plan.plan_id,
            false,
            false,
            bindings,
            config,
            max,
            if preconfirmed {
                Confirmation::Preconfirmed
            } else {
                Confirmation::Automatic
            },
        );
    }
    Ok(RequestResult::PendingConfirmation {
        request_id: id,
        preflight: PendingPreflight::Contest(plan),
        cursor: seq,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    plan_id: PlanId,
    cancel: bool,
    expire: bool,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
    confirmation: Confirmation,
) -> Result<RequestResult> {
    let row: Option<(Option<String>, String, bool)> = tx
        .query_row(
            "SELECT plan_json,pending_request_json,active FROM contests WHERE contest_id=?",
            params![contest.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (raw, pending, active) = row.ok_or_else(stale)?;
    let raw = raw.filter(|_| active).ok_or_else(stale)?;
    let PendingPreflight::Contest(plan) = serde_json::from_str(&raw)? else {
        return Err(stale());
    };
    let pending: Pending = serde_json::from_str(&pending)?;
    if plan.plan_id != plan_id {
        // A timer or another client may have renewed this review already.
        // Old approval never executes work: return the current typed figure.
        if g.accepted_at >= plan.expires_at {
            return renew(tx, g, id, &plan, &pending, bindings, config, max, "expired");
        }
        let cursor = publish(tx, g, id, &plan, false, true)?;
        return Ok(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: PendingPreflight::Contest(plan),
            cursor,
        });
    }

    if expire && g.accepted_at < plan.expires_at {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "This question-first quote has not expired. Confirm it or cancel.",
        ));
    }
    if !cancel && (expire || g.accepted_at >= plan.expires_at) {
        return renew(tx, g, id, &plan, &pending, bindings, config, max, "expired");
    }
    let (status, failure) = if cancel {
        (PreflightStatus::Cancelled, None)
    } else if pending.bindings != *bindings {
        return renew(
            tx,
            g,
            id,
            &plan,
            &pending,
            bindings,
            config,
            max,
            "models changed",
        );
    } else {
        // Automatic admission uses the quote built in this transaction.
        let repriced = if confirmation == Confirmation::Explicit {
            super::question_first_quote::build(
                tx,
                &pending.input,
                &pending.parsed,
                bindings,
                config,
                pending.fresh,
                pending.collection_bindings.as_ref(),
            )?
            .estimate
        } else {
            plan.estimate.clone()
        };
        if repriced.reserved_usd > plan.estimate.reserved_usd
            || repriced.estimated_usd > plan.estimate.estimated_usd
        {
            return renew(
                tx,
                g,
                id,
                &plan,
                &pending,
                bindings,
                config,
                max,
                "price increased",
            );
        }
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        match squad_store::accounting::admit(
            tx,
            &day,
            squad_store::accounting::reservation_micros(repriced.reserved_usd)
                .map_err(|_| stale())?,
            max,
        ) {
            Ok(()) => (PreflightStatus::Confirmed, None),
            Err(e) if e.domain_code() == Some(ErrorCode::DAILY_MAX_REACHED) => (
                PreflightStatus::Rejected,
                Some(super::error(
                    ErrorCode::DAILY_MAX_REACHED,
                    "The complete question-first job no longer fits the remaining daily limit. Review spending, submit a smaller question, or cancel.",
                )),
            ),
            Err(e) => return Err(e),
        }
    };
    if status == PreflightStatus::Confirmed {
        // Keep the original question/event identity. Confirmation has its own receipt.
        if pending.resume_existing {
            tx.execute("UPDATE work SET held_by_contest_id=NULL WHERE held_by_contest_id=? AND contest_id=? AND status='queued'",params![contest.to_string(),contest.to_string()])?;
            tx.execute("UPDATE contests SET pending_request_json=json_object('rounds',json_extract(pending_request_json,'$.parsed.rounds'),'questionFirstAccepted',1),plan_id=NULL,plan_json=NULL,expires_at=NULL WHERE contest_id=?",[contest.to_string()])?;
            super::picks::refresh(tx, g, id)?;
        } else {
            super::picks::collect(
                tx,
                g,
                pending.original_id,
                pending.input,
                pending.parsed,
                bindings,
                pending.fresh,
                contest,
            )?;
        }
    } else {
        let mut q = tx.prepare(
            "SELECT work_id FROM work WHERE contest_id=? AND status IN ('queued','running')",
        )?;
        let ids = q
            .query_map([contest.to_string()], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(q);
        super::stop::cancel_work(tx, g, id, ids)?;
        let raw: String = tx.query_row(
            "SELECT state_json FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |r| r.get(0),
        )?;
        let mut state: ContestSelectionState = serde_json::from_str(&raw)?;
        state.state = ContestSelectionStatus::Stopped;
        state.state_version = state.state_version.saturating_add(1);
        tx.execute("UPDATE contests SET active=0,state_json=?,state_version=?,plan_json=NULL,expires_at=NULL WHERE contest_id=?",params![serde_json::to_string(&state)?,i64::try_from(state.state_version).map_err(|_|stale())?,contest.to_string()])?;
        let seq = g.push(
            tx,
            super::envelope(
                id,
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::ContestState(ContestState::Selection(state)),
            ),
        )?;
        squad_store::contests::associate(tx, contest, plan.kind, seq)?;
    }
    let seq = g.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: contest,
                plan_id,
                status: status.clone(),
                confirmation: (status == PreflightStatus::Confirmed).then_some(confirmation),
                error: failure.clone(),
            }),
        ),
    )?;
    squad_store::contests::associate(tx, contest, plan.kind, seq)?;
    if let Some(error) = failure {
        Ok(RequestResult::Rejected {
            request_id: id,
            error,
        })
    } else {
        Ok(g.accepted(id))
    }
}
fn stale() -> StoreError {
    StoreError::Domain(
        ErrorCode::CONTEST_PLAN_STALE,
        "This quote is no longer awaiting confirmation. Review the current replacement quote, or cancel the current contest.",
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn cancel(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    contest: ContestId,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
) -> Result<RequestResult> {
    let raw: String = tx
        .query_row(
            "SELECT plan_id FROM contests WHERE contest_id=? AND active=1",
            [contest.to_string()],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(stale)?;
    resolve(
        tx,
        g,
        id,
        contest,
        raw.parse().map_err(|_| stale())?,
        true,
        false,
        bindings,
        config,
        max,
        Confirmation::Explicit,
    )
}

/// Renew expired reviews before native engines inspect their pending work.
/// This commits no provider work and never changes another mode's plan.
pub(crate) fn expire_pending(
    router: &super::Router,
) -> Result<Vec<squad_store::commit::CommitOutcome>> {
    let now = chrono::Utc::now().to_rfc3339();
    let pending=router.store.call(move |db| {
        let mut q=db.prepare("SELECT contest_id,plan_id FROM contests WHERE active=1 AND json_extract(pending_request_json,'$.questionFirstQuote')=1 AND expires_at<=?")?;
        Ok(q.query_map([now],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    let mut outcomes = Vec::new();
    for (contest, plan) in pending {
        let contest: ContestId = contest.parse().map_err(|_| stale())?;
        let plan: PlanId = plan.parse().map_err(|_| stale())?;
        let id = EventId::new();
        let digest = squad_store::commit::digest(&("question-first-expiry", contest, plan))?;
        let bindings = router.engine_bindings();
        let config = router.engine_config.clone();
        let max = router.daily_max;
        outcomes.push(router.store.commit(id,"question-first-expiry".into(),digest,move |tx,g| {
            let active:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND plan_id=? AND active=1 AND json_extract(pending_request_json,'$.questionFirstQuote')=1)",params![contest.to_string(),plan.to_string()],|r|r.get(0))?;
            if !active {return Ok(g.accepted(id));}
            resolve(tx,g,id,contest,plan,false,true,&bindings,config.as_ref(),max,Confirmation::Automatic)
        })?);
    }
    Ok(outcomes)
}

/// Publish the same review carrier and labelled choices for initial and renewed quotes.
fn publish(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    plan: &ContestPreflight,
    preconfirmed: bool,
    replacement: bool,
) -> Result<Cursor> {
    let payload = if plan.kind == ContestKind::Debate {
        EnvelopePayload::SystemNotice(SystemNotice {
            code:Text::new(if replacement {"QUESTION_FIRST_QUOTE_REPLACED"}else{"QUESTION_FIRST_QUOTE"}).expect("literal"),
            text:Text::new(format!("Question-first Debate: first answers from {} members plus the selected contest. Estimated ${:.6}; maximum ${:.6}. {} {}",plan.participants.len(),plan.estimate.estimated_usd,plan.estimate.reserved_usd,plan.warning.as_ref().map(Text::as_str).unwrap_or_default(),if !preconfirmed && plan.confirmation_required {"Nothing starts before approval. [n] Cancel (recommended); [y] approve the quoted job."}else{"Within the accepted limits; starting collection."})).map_err(|_|StoreError::Unavailable)?,
            work_id:None,debate_id:None,case_id:None,contest_id:Some(plan.contest_id),
        })
    } else {
        EnvelopePayload::ContestPreflight(plan.clone())
    };
    let seq = g.push(
        tx,
        super::envelope(id, Actor::System, vec![Recipient::Me], payload),
    )?;
    squad_store::contests::associate(tx, plan.contest_id, plan.kind, seq)?;
    Ok(seq)
}

#[allow(clippy::too_many_arguments)]
fn renew(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    old: &ContestPreflight,
    pending: &Pending,
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: Option<&SquadConfig>,
    max: i64,
    change: &str,
) -> Result<RequestResult> {
    let quote = super::question_first_quote::build(
        tx,
        &pending.input,
        &pending.parsed,
        bindings,
        config,
        pending.fresh,
        pending.collection_bindings.as_ref(),
    )?;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let spend = squad_store::accounting::daily(tx, &day)?;
    let plan=ContestPreflight {
        plan_id:PlanId::new(),expires_at:g.accepted_at+chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64),
        estimate:DebateEstimate {remaining_usd:max.saturating_sub(spend.spent_micros).saturating_sub(spend.reserved_micros) as f64/1e6,..quote.estimate},
        confirmation_required:true,
        warning:Some(Text::new(format!("Previous quote {change}. Expected cost changed from ${:.6} to ${:.6}; maximum from ${:.6} to ${:.6}. Includes first answers and the selected contest. Review this replacement before starting. [Enter/n/Esc] Back (recommended); [y] approve this new figure only.",old.estimate.estimated_usd,quote.estimate.estimated_usd,old.estimate.reserved_usd,quote.estimate.reserved_usd)).map_err(|_|StoreError::Unavailable)?),
        settings:serde_json::json!({"questionFirst":true,"rounds":old.settings.get("rounds"),"collectionEstimate":quote.collection,"contestEstimate":quote.contest}),
        ..old.clone()
    };
    let mut pending = pending.clone();
    pending.bindings = bindings.clone();
    tx.execute("UPDATE contests SET plan_id=?,plan_json=?,expires_at=?,pending_request_json=? WHERE contest_id=? AND plan_id=? AND active=1",params![plan.plan_id.to_string(),serde_json::to_string(&PendingPreflight::Contest(plan.clone()))?,plan.expires_at.to_rfc3339(),serde_json::to_string(&pending)?,plan.contest_id.to_string(),old.plan_id.to_string()])?;
    let seq = g.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                contest_id: old.contest_id,
                plan_id: old.plan_id,
                status: if change == "expired" {
                    PreflightStatus::Expired
                } else {
                    PreflightStatus::Rejected
                },
                confirmation: None,
                error: None,
            }),
        ),
    )?;
    squad_store::contests::associate(tx, old.contest_id, old.kind, seq)?;
    let cursor = publish(tx, g, id, &plan, false, true)?;
    Ok(RequestResult::PendingConfirmation {
        request_id: id,
        preflight: PendingPreflight::Contest(plan),
        cursor,
    })
}

/// Fence old unquoted collection before recovery can expose a single eligible work.
/// Confirmed pre-fix-of-this-migration jobs are recognized by their durable receipt.
pub(super) fn hold_legacy(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch("UPDATE work SET held_by_contest_id=contest_id WHERE status IN ('queued','running') AND contest_id IN (SELECT contest_id FROM contests c WHERE active=1 AND json_extract(state_json,'$.state')='COLLECTING_ANSWERS' AND COALESCE(json_extract(pending_request_json,'$.questionFirstAccepted'),0)=0 AND COALESCE(json_extract(pending_request_json,'$.questionFirstQuote'),0)=0 AND NOT EXISTS(SELECT 1 FROM contest_events ce JOIN events e ON e.seq=ce.event_seq WHERE ce.contest_id=c.contest_id AND e.kind='contest.preflight.result' AND json_extract(e.payload,'$.status')='confirmed'));")?;
    Ok(())
}

/// Replace the old basis with a whole-job review without duplicating work/history.
pub(crate) fn recover_legacy(
    router: &super::Router,
) -> Result<Vec<squad_store::commit::CommitOutcome>> {
    let ids=router.store.call(|db| {
        let mut q=db.prepare("SELECT DISTINCT c.contest_id FROM contests c JOIN work w ON w.contest_id=c.contest_id WHERE c.active=1 AND json_extract(c.state_json,'$.state')='COLLECTING_ANSWERS' AND COALESCE(json_extract(c.pending_request_json,'$.questionFirstQuote'),0)=0 AND COALESCE(json_extract(c.pending_request_json,'$.questionFirstAccepted'),0)=0 AND w.held_by_contest_id=c.contest_id AND w.status IN ('queued','running')")?;
        Ok(q.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    let mut outcomes = Vec::new();
    for raw in ids {
        let contest: ContestId = raw.parse().map_err(|_| stale())?;
        let bindings = router.engine_bindings();
        let config = router.engine_config.clone();
        let max = router.daily_max;
        let threshold = router.confirmation_threshold;
        let id = EventId::new();
        let digest = squad_store::commit::digest(&("question-first-upgrade", contest))?;
        outcomes.push(router.store.commit(id,"question-first-upgrade".into(),digest,move |tx,g| {
            let raw:String=tx.query_row("SELECT state_json FROM contests WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
            let state:ContestSelectionState=serde_json::from_str(&raw)?;
            let seq:i64=tx.query_row("SELECT e.seq FROM events e JOIN contest_events ce ON ce.event_seq=e.seq WHERE ce.contest_id=? AND e.kind='user.message' ORDER BY e.seq LIMIT 1",[contest.to_string()],|r|r.get(0))?;
            let source=squad_store::events::at(tx,seq)?;
            let EnvelopePayload::UserMessage(message)=source.content else{return Err(stale())};
            let rounds:u8=tx.query_row("SELECT json_extract(pending_request_json,'$.rounds') FROM contests WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
            let parsed=ParsedInput::QuestionFirst {
                input:parser::ConversationalInput {raw:message.input.text.to_string(),quote:message.input.quote.clone().unwrap_or_default(),variable_updates:vec![]},
                mode:if state.kind==ContestKind::Grill {parser::QuestionFirstMode::Grill}else{parser::QuestionFirstMode::Debate},
                candidates:state.addressed,question:message.body,rounds,judge_requested:true,
            };
            let fresh=super::fresh::enabled(tx,contest)?;
            prepare(tx,g,source.base.id,message.input,parsed,&bindings,config.as_ref(),max,threshold,false,fresh,Some(contest))
        })?);
    }
    Ok(outcomes)
}

/// Collection keeps its saved models; the future selected contest uses current bindings.
fn legacy_bindings(
    tx: &Transaction<'_>,
    contest: ContestId,
    current: &BTreeMap<String, ExecutorBinding>,
) -> Result<BTreeMap<String, ExecutorBinding>> {
    let mut saved = current.clone();
    let mut q = tx.prepare("SELECT work_id FROM work WHERE contest_id=? AND status='queued'")?;
    for work_id in q.query_map([contest.to_string()], |r| r.get::<_, String>(0))? {
        let (work, binding) =
            squad_store::work::template(tx, work_id?.parse().map_err(|_| stale())?)?
                .ok_or_else(stale)?;
        saved.insert(work.target.to_string(), binding);
    }
    Ok(saved)
}
