//! Price both phases before question-first collection can allocate ordinary work.
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
use std::collections::BTreeMap;

#[derive(serde::Serialize, serde::Deserialize)]
struct Pending {
    #[serde(rename = "questionFirstQuote")]
    question_first_quote: bool,
    original_id: EventId,
    input: UserMessageInput,
    parsed: ParsedInput,
    fresh: bool,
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
        "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(StoreError::Domain(
            ErrorCode::DEBATE_BUSY,
            "A contest is already running. Stop it before starting another.",
        ));
    }
    let quote = super::question_first_quote::build(tx, &input, &parsed, bindings, config, fresh)?;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    squad_store::accounting::admit(
        tx,
        &day,
        squad_store::accounting::reservation_micros(quote.estimate.reserved_usd).map_err(|_| {
            StoreError::Domain(
                ErrorCode::COST_UNKNOWN,
                "Question-first cost cannot be represented safely. Choose other models or cancel.",
            )
        })?,
        max,
    )?;
    let spend = squad_store::accounting::daily(tx, &day)?;
    let contest = ContestId::new();
    let kind = if *mode == parser::QuestionFirstMode::Grill {
        ContestKind::Grill
    } else {
        ContestKind::Debate
    };
    let plan=ContestPreflight {
        contest_id:contest,kind,plan_id:PlanId::new(),
        expires_at:g.accepted_at+chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64),
        estimate:DebateEstimate {remaining_usd:max.saturating_sub(spend.spent_micros).saturating_sub(spend.reserved_micros) as f64/1e6,..quote.estimate},
        participants:candidates.clone(),confirmation_required:quote.estimate.estimated_usd>threshold,
        warning:Some(Text::new("Includes first answers from every addressed member plus the selected contest. After you choose participants, their actual contest price is checked again before contest work starts.").expect("literal")),
        settings:serde_json::json!({"questionFirst":true,"rounds":rounds,"collectionEstimate":quote.collection,"contestEstimate":quote.contest}),
    };
    let state = ContestSelectionState {
        contest_id: contest,
        kind,
        state: ContestSelectionStatus::CollectingAnswers,
        state_version: 1,
        question_message_id: input.message_id,
        addressed: candidates.clone(),
        answers: vec![],
        required_picks: if kind == ContestKind::Grill { 1 } else { 2 },
    };
    let pending = Pending {
        question_first_quote: true,
        original_id: id,
        input,
        parsed,
        fresh,
        bindings: bindings.clone(),
    };
    tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,pending_request_json,plan_id,plan_json,expires_at) VALUES (?, ?,(SELECT epoch FROM room_meta),1,?,1,?,?,?,?)",params![contest.to_string(),kind.as_str(),serde_json::to_string(&state)?,serde_json::to_string(&pending)?,plan.plan_id.to_string(),serde_json::to_string(&PendingPreflight::Contest(plan.clone()))?,plan.expires_at.to_rfc3339()])?;
    // The durable Debate preflight carrier is reserved for a selected pair.
    // The whole-job review uses the existing typed result/snapshot carrier and
    // a price notice; no native Debate protocol invariant is relaxed.
    let payload = if kind == ContestKind::Debate {
        EnvelopePayload::SystemNotice(SystemNotice {
            code:Text::new("QUESTION_FIRST_QUOTE").expect("literal"),
            text:Text::new(format!("Question-first Debate: first answers from {} members plus the selected contest. Estimated ${:.6}; maximum ${:.6}. {}",plan.participants.len(),plan.estimate.estimated_usd,plan.estimate.reserved_usd,
                if !preconfirmed && plan.confirmation_required {"Nothing starts before approval. [n] Cancel (recommended); [y] approve the quoted job."} else {"Within the accepted limits; starting collection."})).map_err(|_|StoreError::Unavailable)?,
            work_id:None,debate_id:None,case_id:None,contest_id:Some(contest),
        })
    } else {
        EnvelopePayload::ContestPreflight(plan.clone())
    };
    let seq = g.push(
        tx,
        super::envelope(id, Actor::System, vec![Recipient::Me], payload),
    )?;
    squad_store::contests::associate(tx, contest, kind, seq)?;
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
    let row:Option<(Option<String>,String,bool)>=tx.query_row("SELECT plan_json,pending_request_json,active FROM contests WHERE contest_id=? AND plan_id=?",params![contest.to_string(),plan_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
    let (raw, pending, active) = row.ok_or_else(stale)?;
    let raw = raw.filter(|_| active).ok_or_else(stale)?;
    let PendingPreflight::Contest(plan) = serde_json::from_str(&raw)? else {
        return Err(stale());
    };
    let pending: Pending = serde_json::from_str(&pending)?;
    if expire && g.accepted_at < plan.expires_at {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "This question-first quote has not expired. Confirm it or cancel.",
        ));
    }
    let (status, failure) = if cancel {
        (PreflightStatus::Cancelled, None)
    } else if expire || g.accepted_at >= plan.expires_at {
        (
            PreflightStatus::Expired,
            Some(super::error(
                ErrorCode::CONTEST_PLAN_EXPIRED,
                "Question-first quote expired. Submit the question again for a fresh price, or cancel.",
            )),
        )
    } else if pending.bindings != *bindings {
        (
            PreflightStatus::Rejected,
            Some(super::error(
                ErrorCode::CONTEST_PLAN_STALE,
                "Models changed after this quote. Submit the question again to review its new price, or cancel.",
            )),
        )
    } else {
        // Automatic admission uses the quote just built in this transaction.
        // Explicit approval is a later transaction and must recheck its price.
        let repriced = if confirmation == Confirmation::Explicit {
            super::question_first_quote::build(
                tx,
                &pending.input,
                &pending.parsed,
                bindings,
                config,
                pending.fresh,
            )?
            .estimate
        } else {
            plan.estimate.clone()
        };
        if repriced.reserved_usd > plan.estimate.reserved_usd + 1e-9 {
            (
                PreflightStatus::Rejected,
                Some(super::error(
                    ErrorCode::CONTEST_PLAN_STALE,
                    "The question-first bound increased. Submit the question again to review its new price, or cancel.",
                )),
            )
        } else {
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            match squad_store::accounting::admit(
                tx,
                &day,
                squad_store::accounting::reservation_micros(repriced.reserved_usd).map_err(|_| StoreError::Domain(ErrorCode::COST_UNKNOWN,"Question-first cost cannot be represented safely. Choose other models or cancel."))?,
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
        }
    };
    if status == PreflightStatus::Confirmed {
        // Keep the original question/event identity. Confirmation has its own receipt.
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
    } else {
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
        "Question-first quote is no longer awaiting confirmation. Submit the question again for a fresh price, or cancel.",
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

/// Retire expired reviews before native engines inspect their pending work.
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
