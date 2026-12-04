//! Durable queues and frozen executable boundaries.
use crate::{
    Result, StoreError,
    error::{decode, encode, invalid},
};
use rusqlite::{Connection, OptionalExtension, params};
use squad_protocol::*;
/// Invalid legacy metadata is live; valid JSON follows the core replacedBy rule.
const NOT_REPLACED_SQL: &str = "(CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL";
/// The reader and schema-28 unique index use the same live tournament seat rule.
pub fn live_tournament_slot(
    db: &Connection,
    contest: ContestId,
    round: u32,
    replay: u8,
    target: &Target,
) -> Result<bool> {
    Ok(db.query_row(&format!("SELECT EXISTS(SELECT 1 FROM work WHERE contest_id=? AND round=? AND replay=? AND target=? AND kind='reply' AND debate_id IS NULL AND {NOT_REPLACED_SQL})"),
        params![contest.to_string(),round,replay,target.to_string()],|row|row.get(0))?)
}

pub fn insert(
    db: &Connection,
    work: &Work,
    binding: &ExecutorBinding,
    held: Option<ContestId>,
) -> Result<()> {
    work.validate()
        .map_err(|_| invalid("Invalid executable work"))?;
    if work.kind == WorkKind::JudgeTournament
        || (work.kind == WorkKind::Reply && work.round.is_some())
    {
        crate::tournaments::validate_execution(db, work)?;
        if work.kind == WorkKind::Reply
            && live_tournament_slot(
                db,
                work.contest_id.ok_or(StoreError::Unavailable)?,
                work.round.ok_or(StoreError::Unavailable)?,
                work.replay.ok_or(StoreError::Unavailable)?,
                &work.target,
            )?
        {
            return Err(invalid("Tournament seat already has a live reply"));
        }
    }
    if let Some(step) = work.step_id {
        let assignment: String = db.query_row(
            "SELECT assignment_json FROM contest_assignments WHERE step_id=? AND target=?",
            params![step.to_string(), work.target.to_string()],
            |r| r.get(0),
        )?;
        let owner = owner(work)?;
        work.validate_assignment(&owner, &decode(assignment)?)
            .map_err(|_| invalid("Invalid frozen assignment"))?;
    }
    if !owner(work)?.owns(work) {
        return Err(invalid("Work context is not owned by executor"));
    }
    if let Some(step) = work.step_id {
        crate::contest_steps::validate_step(
            db,
            work.contest_id.ok_or_else(|| invalid("Missing contest"))?,
            step,
        )?;
    }
    if let Some(debate) = work.debate_id {
        let state = crate::contests::debate(db, debate)?;
        work.validate_round_bound(state.total_rounds)
            .map_err(|_| invalid("Work exceeds admitted round limit"))?;
        if work.kind == WorkKind::JudgeRound
            && (!state.judge_requested || work.case_id != state.case_id)
        {
            return Err(invalid("Round judge does not match admitted case"));
        }
        if work.kind == WorkKind::DebateTurn {
            if !state
                .debaters
                .iter()
                .any(|n| work.target == Target::Member(n.clone()))
            {
                return Err(invalid("Work target is not a debater"));
            }
            let duplicate:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE debate_id=? AND round=? AND target=? AND kind='debate.turn' AND (CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL)",params![debate.to_string(),work.round,work.target.to_string()],|r|r.get(0))?;
            if duplicate {
                return Err(invalid("Debate slot already allocated"));
            }
        }
    }
    if work.kind != WorkKind::Reply || work.step_id.is_some() {
        let boundary: i64 = db.query_row(
            "SELECT COALESCE(MAX(pos),0) FROM history WHERE context_id=?",
            [&work.context_id.0],
            |r| r.get(0),
        )?;
        if work.history_through.get() > boundary {
            return Err(invalid("Execution boundary is not retained history"));
        }
    }
    let kind = serde_json::to_value(&work.kind)?;
    let seq: i64 = db.query_row(
        "SELECT seq FROM events WHERE id=?",
        [work.trigger_event_id.to_string()],
        |r| r.get(0),
    )?;
    let epoch: i64 = db.query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))?;
    let mut meta = serde_json::json!({"work":work,"binding":binding});
    let previous = predecessor_metadata(db, work.work_id)?;
    if previous.is_none()
        && let Some(contest) = work.contest_id
    {
        let raw: Option<String> = db.query_row(
            "SELECT plan_json FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |r| r.get(0),
        )?;
        if let Some(raw) = raw {
            let value: serde_json::Value = decode(raw)?;
            let frozen_share = value
                .get("settings")
                .or_else(|| value.get("base").and_then(|b| b.get("settings")))
                .and_then(|s| s.get("attemptShares"))
                .and_then(|s| {
                    let target = match &work.target {
                        Target::Member(n) => n.as_str(),
                        Target::Judge => "judge",
                    };
                    s.get(format!("{}:{target}", kind.as_str().unwrap_or_default()))
                        .or_else(|| s.get(kind.as_str().unwrap_or_default()))
                })
                .and_then(|n| n.as_i64())
                .filter(|n| *n > 0);
            let (plan_id, reserved, calls) = if work.kind.grill_composition().is_some() {
                let plan: ContestPreflight = serde_json::from_value(value)?;
                (
                    plan.plan_id,
                    plan.estimate.reserved_usd,
                    crate::grill::setup(db, contest)?
                        .setup
                        .normal_calls()
                        .saturating_mul(2),
                )
            } else if work.kind.is_probe() {
                let plan: ProbePreflight = serde_json::from_value(value)?;
                (
                    plan.base.plan_id,
                    plan.base.estimate.reserved_usd,
                    plan.reserved_attempts,
                )
            } else if value.get("kind").and_then(|v| v.as_str()) == Some("survey") {
                let plan: ContestPreflight = serde_json::from_value(value)?;
                let attempts = plan.settings["reservedAttempts"]
                    .as_u64()
                    .ok_or_else(|| invalid("Missing survey attempt bound"))?;
                (
                    plan.plan_id,
                    plan.estimate.reserved_usd,
                    u32::try_from(attempts).map_err(|_| invalid("Invalid survey attempts"))?,
                )
            } else if work.kind.is_crosscheck() {
                let plan: CrosscheckPreflight = serde_json::from_value(value)?;
                (
                    plan.base.plan_id,
                    plan.base.estimate.reserved_usd,
                    plan.reserved_attempts,
                )
            } else if work.kind.census_composition().is_some() {
                let plan: ContestPreflight = serde_json::from_value(value)?;
                let setup = crate::census::setup(db, contest)?;
                (
                    plan.plan_id,
                    plan.estimate.reserved_usd,
                    plan.settings
                        .get("reservedCalls")
                        .map(|value| {
                            value
                                .as_u64()
                                .and_then(|v| u32::try_from(v).ok())
                                .filter(|n| *n > 0)
                                .ok_or_else(|| invalid("Invalid saved Census call count"))
                        })
                        .transpose()?
                        .unwrap_or_else(|| setup.reserved_calls()),
                )
            } else if work.kind.new_mode_kind().is_some() {
                let plan: ContestPreflight = serde_json::from_value(value)?;
                if Some(plan.kind) != work.kind.new_mode_kind() {
                    return Err(invalid("Work does not match frozen contest plan"));
                }
                let attempts = plan.settings["reservedAttempts"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| *n > 0)
                    .ok_or_else(|| invalid("Missing mode attempt bound"))?;
                (plan.plan_id, plan.estimate.reserved_usd, attempts)
            } else if value.get("base").is_some() {
                let p: TournamentPreflight = serde_json::from_value(value)?;
                (
                    p.base.plan_id,
                    p.base.estimate.reserved_usd,
                    (2..=p
                        .total_rounds
                        .checked_add(1)
                        .filter(|r| *r <= 12)
                        .ok_or_else(|| invalid("Invalid stored tournament round count"))?)
                        .try_fold(0u32, |sum, n| sum.checked_add(2 * (2 * n + 3)))
                        .ok_or_else(|| invalid("Tournament call count overflow"))?,
                )
            } else {
                let p: DebatePreflight = serde_json::from_value(value)?;
                (p.plan_id, p.estimate.reserved_usd, p.reserved_calls())
            };
            let total = crate::accounting::reservation_micros(reserved)
                .map_err(|_| invalid("Invalid plan reservation"))?;
            if calls == 0 {
                return Err(invalid("Missing plan call reservation"));
            }
            let debate_quote = debate_attempt_quote(db, work)?;
            if debate_quote
                .as_ref()
                .is_some_and(|quote| quote.plan_id != plan_id)
            {
                return Err(invalid(
                    "Frozen Debate quote does not match the approved plan",
                ));
            }
            let share = debate_quote
                .map(|quote| quote.amount_micros)
                .or(frozen_share)
                .unwrap_or(total / i64::from(calls));
            meta["planId"] = serde_json::json!(plan_id);
            meta["attemptReservationMicros"] = serde_json::json!(share);
        }
    }
    freeze_selected_price_class(db, work, binding, &mut meta)?;
    db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,history_through,epoch,runnable,held_by_contest_id,scheduling_meta,contest_id,debate_id,round,replay,case_id,prompt_ref,max_output_tokens,step_id) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'queued',?21,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",params![work.work_id.to_string(),kind.as_str(),work.target.to_string(),work.context_id.0,seq,work.trigger_event_id.to_string(),work.message_id.to_string(),work.in_reply_to_message_id.map(|id|id.to_string()),epoch,held.is_none(),held.map(|id|id.to_string()),encode(&meta)?,work.contest_id.map(|id|id.to_string()),work.debate_id.map(|id|id.to_string()),work.round,work.replay,work.case_id.map(|id|id.to_string()),work.prompt_ref.as_ref().map(encode).transpose()?,work.max_output_tokens,work.step_id.map(|id|id.to_string()),if work.kind!=WorkKind::Reply || work.step_id.is_some() {Some(work.history_through.get())}else{None}])?;
    crate::prompt_provenance::record(db, work, binding)?;
    Ok(())
}
/// One immutable Debate invocation, priced from the accepted engine quote.
/// First and repair attempts retain their own allowances; averaging the whole
/// debate loses the larger final judge's authorization.
pub(crate) struct DebateAttemptQuote {
    pub plan_id: PlanId,
    pub amount_micros: i64,
    pub input_bound: u64,
}

pub(crate) fn debate_attempt_quote(
    db: &Connection,
    work: &Work,
) -> Result<Option<DebateAttemptQuote>> {
    if !matches!(
        work.kind,
        WorkKind::DebateTurn | WorkKind::JudgeRound | WorkKind::Judge
    ) || work.debate_id.is_none()
        || work.debate_id != work.contest_id
    {
        return Ok(None);
    }
    let raw: Option<String> = db.query_row(
        "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='engine.plan'",
        [work.contest_id.map(|id|id.to_string())], |r|r.get(0),
    ).optional()?;
    let Some(raw) = raw else {
        return Ok(None);
    };
    #[derive(serde::Deserialize)]
    struct Call {
        kind: WorkKind,
        round: Option<u32>,
        actor: Target,
        input_tokens: u64,
        visible_tokens: u32,
        reasoning_tokens: u32,
        attempts: u32,
        estimated_usd: f64,
    }
    #[derive(serde::Deserialize)]
    struct Model {
        nick: Option<MemberNick>,
        input_usd_per_million: f64,
        output_usd_per_million: f64,
        #[serde(default)]
        fixed_usd_per_call: f64,
    }
    #[derive(serde::Deserialize)]
    struct Quote {
        preflight: DebatePreflight,
        calls: Vec<Call>,
        members: Vec<Model>,
        judge: Option<Model>,
    }
    let quote: Quote = decode(raw)?;
    let mut matching = quote
        .calls
        .iter()
        .filter(|c| c.kind == work.kind && c.round == work.round && c.actor == work.target);
    let call = matching
        .next()
        .ok_or_else(|| invalid("Missing frozen Debate invocation"))?;
    if matching.next().is_some() || work.attempt.max(1) > call.attempts {
        return Err(invalid("Ambiguous or exhausted frozen Debate invocation"));
    }
    let price = |call: &Call, repair: bool| -> Result<(i64, u64)> {
        let model = match &call.actor {
            Target::Judge => quote.judge.as_ref(),
            Target::Member(nick) => quote.members.iter().find(|m| m.nick.as_ref() == Some(nick)),
        }
        .ok_or_else(|| invalid("Missing frozen Debate model prices"))?;
        if ![
            model.input_usd_per_million,
            model.output_usd_per_million,
            model.fixed_usd_per_call,
            call.estimated_usd,
        ]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0)
        {
            return Err(invalid("Invalid frozen Debate prices"));
        }
        let repair = repair && call.kind != WorkKind::DebateTurn;
        let input_bound = call
            .input_tokens
            .checked_add(if repair {
                u64::from(call.visible_tokens)
            } else {
                0
            })
            .ok_or_else(|| invalid("Frozen Debate input bound overflow"))?;
        let usd = if repair {
            (input_bound as f64 * model.input_usd_per_million
                + (u64::from(call.visible_tokens) + u64::from(call.reasoning_tokens)) as f64
                    * model.output_usd_per_million)
                / 1_000_000.0
                + model.fixed_usd_per_call
        } else {
            call.estimated_usd
        };
        let amount_micros = crate::accounting::reservation_micros(usd)
            .map_err(|_| invalid("Invalid frozen Debate attempt amount"))?;
        Ok((amount_micros, input_bound))
    };
    let mut total = 0i64;
    for invocation in &quote.calls {
        let first = price(invocation, false)?.0;
        let repairs = price(invocation, true)?
            .0
            .checked_mul(i64::from(
                invocation
                    .attempts
                    .checked_sub(1)
                    .ok_or_else(|| invalid("Invalid frozen Debate attempt count"))?,
            ))
            .ok_or_else(|| invalid("Frozen Debate amount overflow"))?;
        total = total
            .checked_add(first)
            .and_then(|v| v.checked_add(repairs))
            .ok_or_else(|| invalid("Frozen Debate amount overflow"))?;
    }
    let approved: String = db.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=?",
        [work.contest_id.map(|id| id.to_string())],
        |r| r.get(0),
    )?;
    let approved: DebatePreflight = decode(approved)?;
    let approved_micros = crate::accounting::reservation_micros(approved.estimate.reserved_usd)
        .map_err(|_| invalid("Invalid approved Debate amount"))?;
    if approved.plan_id != quote.preflight.plan_id || total > approved_micros {
        return Err(crate::StoreError::Domain(
            ErrorCode::COST_UNKNOWN,
            "The saved Debate quote does not cover its per-attempt amounts. Review a fresh quote (recommended), choose different models, or cancel; no provider call was started.",
        ));
    }
    let (amount_micros, input_bound) = price(call, work.attempt > 1)?;
    Ok(Some(DebateAttemptQuote {
        plan_id: quote.preflight.plan_id,
        amount_micros,
        input_bound,
    }))
}

fn predecessor_metadata(db: &Connection, work: WorkId) -> Result<Option<serde_json::Value>> {
    let raw: Option<String> = db.query_row("SELECT scheduling_meta FROM work WHERE (CASE WHEN json_valid(scheduling_meta) THEN COALESCE(json_extract(scheduling_meta,'$.replacedBy'),json_extract(scheduling_meta,'$.regeneratedBy')) ELSE NULL END)=? ORDER BY trigger_event_seq DESC LIMIT 1",
        [work.to_string()], |row| row.get(0)).optional()?;
    raw.as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Into::into)
}

fn freeze_selected_price_class(
    db: &Connection,
    work: &Work,
    binding: &ExecutorBinding,
    meta: &mut serde_json::Value,
) -> Result<()> {
    let previous = predecessor_metadata(db, work.work_id)?;
    if let Some(previous) = &previous {
        // A new identity does not authorize a new quote. Preserve both present
        // fields and absence; fresh catalog/plan data cannot fill consent gaps.
        for key in [
            "planId",
            "attemptReservationMicros",
            "frozenInputBound",
            "fallbackBudgetMicros",
        ] {
            if let Some(value) = previous.get(key) {
                meta[key] = value.clone();
            }
        }
    }
    let mut class = previous.as_ref().map(|m| {
        m.get("selectedPriceClass")
            .cloned()
            .unwrap_or_else(|| serde_json::json!("legacy"))
    });
    if class.is_none()
        && let (Some(contest), Some(plan)) = (
            work.contest_id,
            meta.get("planId").and_then(serde_json::Value::as_str),
        )
    {
        let raw: Option<String> = db
            .query_row(
                "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
                params![
                    contest.to_string(),
                    format!("admission.price-classes:{plan}")
                ],
                |row| row.get(0),
            )
            .optional()?;
        class = raw
            .as_deref()
            .map(serde_json::from_str::<serde_json::Value>)
            .transpose()?
            .and_then(|m| m.get(binding.model.as_str()).cloned());
    }
    if class.is_none()
        && meta.get("planId").is_some()
        && let Some(contest) = work.contest_id
    {
        // Older plans lack the admission map. Recover their own quoted facts,
        // never turn today's catalogue price into historical paid consent.
        class = historical_plan_price_class(db, contest, binding.model.as_str())?
            .map(serde_json::Value::String)
            .or_else(|| Some(serde_json::json!("legacy")));
    }
    if class.is_none() {
        let raw: Option<String> = db
            .query_row(
                "SELECT pricing_json FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        class = raw
            .as_deref()
            .map(serde_json::from_str::<serde_json::Value>)
            .transpose()?
            .filter(|p| provider_price_ceiling(p).is_some())
            .map(|p| serde_json::json!(if pricing_is_free(&p) { "free" } else { "paid" }));
    }
    meta["selectedPriceClass"] = class.unwrap_or_else(|| serde_json::json!("unknown"));
    meta["selectedPriceModel"] = previous
        .as_ref()
        .and_then(|m| {
            m.get("selectedPriceModel")
                .or_else(|| m.get("binding").and_then(|b| b.get("model")))
        })
        .cloned()
        .unwrap_or_else(|| serde_json::json!(binding.model));
    Ok(())
}
/// Optional historical evidence for work saved before price-class metadata.
/// A zero full plan quote establishes that every planned call was free. A
/// positive/absent quote cannot establish the class of one particular member.
pub(crate) fn historical_plan_price_class(
    db: &Connection,
    contest: ContestId,
    model: &str,
) -> Result<Option<String>> {
    let raw: Option<String> = db
        .query_row(
            "SELECT plan_json FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let Some(raw) = raw else {
        return Ok(None);
    };
    let plan: serde_json::Value = decode(raw)?;
    Ok(quoted_price_class(&plan, model))
}

pub(crate) fn quoted_price_class(plan: &serde_json::Value, model: &str) -> Option<String> {
    let base = plan.get("base").unwrap_or(plan);
    if let Some(class) = base
        .pointer("/settings/selectedPriceClasses")
        .and_then(|classes| classes.get(model))
        .and_then(serde_json::Value::as_str)
        .filter(|class| matches!(*class, "free" | "paid"))
    {
        return Some(class.into());
    }
    // Debate plans retain their original FrozenModel snapshots, with the
    // serde field names of orchestrator::types::FrozenModel. A positive
    // recorded rate proves paid; free requires every recorded rate to be zero.
    if let Some(models) = base.get("resolvedModels") {
        let members = models
            .get("members")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten();
        for quoted in members.chain(models.get("judge")) {
            if quoted
                .get("resolved_slug")
                .and_then(serde_json::Value::as_str)
                != Some(model)
            {
                continue;
            }
            let rates = [
                "input_usd_per_million",
                "output_usd_per_million",
                "fixed_usd_per_call",
            ]
            .map(|field| quoted.get(field).and_then(serde_json::Value::as_f64));
            if rates
                .iter()
                .flatten()
                .any(|rate| !rate.is_finite() || *rate < 0.0)
            {
                return None;
            }
            if rates.iter().flatten().any(|rate| *rate > 0.0) {
                return Some("paid".into());
            }
            if rates.iter().all(|rate| *rate == Some(0.0)) {
                return Some("free".into());
            }
        }
    }
    let estimate = &base["estimate"];
    (estimate["estimatedUsd"].as_f64() == Some(0.0)
        && estimate["reservedUsd"].as_f64() == Some(0.0))
    .then(|| "free".into())
}

pub fn owner(work: &Work) -> Result<ExecutorKey> {
    match &work.target {
        Target::Member(n) => Ok(ExecutorKey::Member(n.clone())),
        Target::Judge => Ok(ExecutorKey::Case(
            work.case_id.ok_or_else(|| invalid("Missing case"))?,
        )),
    }
}
pub fn template(db: &Connection, id: WorkId) -> Result<Option<(Work, ExecutorBinding)>> {
    let meta: Option<String> = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    meta.map(|meta| {
        let value: serde_json::Value = decode(meta)?;
        let work: Work = serde_json::from_value(value["work"].clone())?;
        // Recovery must be able to inspect and terminalize an incomplete contract.
        // ScopedReaders validates executable work immediately before dispatch.
        Ok((work, serde_json::from_value(value["binding"].clone())?))
    })
    .transpose()
}
type RecordColumns = (
    String,
    u32,
    bool,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<String>,
);
pub fn record(db: &Connection, id: WorkId) -> Result<Option<WorkRecord>> {
    let Some((mut work, _)) = template(db, id)? else {
        return Ok(None);
    };
    let (status,attempt,runnable,boundary,lease,deadline,error):RecordColumns=db.query_row("SELECT status,attempt,runnable,history_through,lease_until,execution_deadline,error_json FROM work WHERE work_id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?;
    work.attempt = attempt;
    if let Some(pos) = boundary {
        work.history_through = HistoryPosition::new(pos).map_err(invalid)?;
    }
    Ok(Some(WorkRecord {
        work_id: id,
        message_id: work.message_id,
        in_reply_to_message_id: work.in_reply_to_message_id,
        kind: work.kind.clone(),
        target: work.target.clone(),
        context_id: work.context_id.clone(),
        status: decode(format!("\"{status}\""))?,
        attempt,
        runnable,
        executable: boundary.filter(|_| attempt > 0).map(|_| work),
        lease_until: lease.map(|s| decode(format!("\"{s}\""))).transpose()?,
        deadline: deadline.map(|s| decode(format!("\"{s}\""))).transpose()?,
        error: error.map(decode).transpose()?,
    }))
}
pub fn check_fence(
    db: &Connection,
    id: WorkId,
    key: &ExecutorKey,
    attempt: u32,
    fence: u64,
    epoch: u64,
    now: DateTime,
) -> Result<Work> {
    check_ownership(db, id, key, attempt, fence, epoch, Some(now))
}

/// Failure cannot authorize output or another call. A current owner may settle
/// its expired attempt; replacement, stop and clear still invalidate its fence.
pub fn check_failure_fence(
    db: &Connection,
    id: WorkId,
    key: &ExecutorKey,
    attempt: u32,
    fence: u64,
    epoch: u64,
) -> Result<Work> {
    check_ownership(db, id, key, attempt, fence, epoch, None)
}
fn check_ownership(
    db: &Connection,
    id: WorkId,
    key: &ExecutorKey,
    attempt: u32,
    fence: u64,
    epoch: u64,
    now: Option<DateTime>,
) -> Result<Work> {
    let (work, _) = template(db, id)?.ok_or(crate::StoreError::Domain(
        ErrorCode::STALE_WORK_ATTEMPT,
        "Stale work attempt",
    ))?;
    if !key.owns(&work) {
        return Err(crate::StoreError::Domain(
            ErrorCode::PRODUCER_FORBIDDEN,
            "Executor does not own work",
        ));
    }
    let valid:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE work_id=?1 AND status='running' AND attempt=?2 AND lease_fence=?3 AND epoch=?4 AND epoch=(SELECT epoch FROM room_meta) AND lease_owner=?5 AND (?6 IS NULL OR (lease_until>?6 AND (execution_deadline IS NULL OR execution_deadline>?6))))",params![id.to_string(),attempt,crate::error::sqlite_integer(fence)?,crate::error::sqlite_integer(epoch)?,encode(key)?,now.map(|n| n.to_rfc3339())],|r|r.get(0))?;
    if !valid {
        return Err(crate::StoreError::Domain(
            ErrorCode::STALE_WORK_ATTEMPT,
            "Stale work attempt",
        ));
    }
    let mut executable = work;
    executable.attempt = attempt;
    executable.history_through = HistoryPosition::new(db.query_row(
        "SELECT history_through FROM work WHERE work_id=?",
        [id.to_string()],
        |r| r.get(0),
    )?)
    .map_err(invalid)?;
    Ok(executable)
}
pub fn finish(db: &Connection, id: WorkId, status: WorkStatus, event: Cursor) -> Result<()> {
    let return_ordinal = matches!(status, WorkStatus::Failed | WorkStatus::Cancelled)
        && crate::accounting::generation_has_only_sealed_zeros(db, id, 1)?;
    crate::accounting::release_unstarted_work(db, id)?;
    let status = serde_json::to_value(status)?;
    if db.execute("UPDATE work SET status=?1,runnable=0,lease_fence=lease_fence+1,completed_event_seq=?2,attempt=attempt-?4,error_json=CASE WHEN ?1='completed' THEN NULL ELSE error_json END WHERE work_id=?3 AND status IN ('queued','running')",params![status.as_str(),event.get(),id.to_string(),return_ordinal])?!=1 {return Err(invalid("Work already terminal"));}
    Ok(())
}

#[cfg(test)]
mod quoted_class_tests {
    use super::*;
    #[test]
    fn mixed_legacy_debate_quotes_keep_per_model_paid_and_free_evidence() {
        let plan = serde_json::json!({"estimate":{"estimatedUsd":1.0,"reservedUsd":2.0},
            "resolvedModels":{"members":[
                {"resolved_slug":"old/free","input_usd_per_million":0.0,"output_usd_per_million":0.0,"fixed_usd_per_call":0.0},
                {"resolved_slug":"old/paid","input_usd_per_million":1.0,"output_usd_per_million":2.0,"fixed_usd_per_call":0.0}],
                "judge":{"resolved_slug":"old/judge","input_usd_per_million":0.0,"output_usd_per_million":0.0,"fixed_usd_per_call":0.01}}});
        assert_eq!(quoted_price_class(&plan, "old/free"), Some("free".into()));
        assert_eq!(quoted_price_class(&plan, "old/paid"), Some("paid".into()));
        assert_eq!(quoted_price_class(&plan, "old/judge"), Some("paid".into()));
        assert_eq!(quoted_price_class(&plan, "unquoted/model"), None);
    }
}
