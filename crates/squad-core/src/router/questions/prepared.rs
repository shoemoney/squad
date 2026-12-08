//! Durable review for the exact funded ordinary job.
use super::*;
use crate::{
    admission::{
        AdmissionPolicy, ApprovalReason, PriceClass, Quote, Refusal, RunBudget, lookup_review,
    },
    router::{
        prepared_action::{PreparedOrdinaryDecision, prepare_action},
        request_id,
    },
};
use rusqlite::OpenFlags;
use serde::{Deserialize, Serialize};
use squad_store::commit::CommitOutcome;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedReview {
    action: Request,
    budget_run_id: String,
    review: QuestionPreflight,
}

fn refusal_payload(reason: Refusal) -> ErrorPayload {
    crate::router::error(reason.public_code(), reason.message())
}

fn deferred_refusal(id: EventId) -> RequestResult {
    let mut error = crate::router::error(
        ErrorCode::DEBATE_BUSY,
        "Some recipients are still in a contest. Wait until the contest ends, then send for one complete quote, or cancel.",
    );
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "w".into(),
                selected: true,
                label: "Wait until the contest ends, then send (recommended)".into(),
                action: RecoveryAction::Edit,
                draft: None,
                entry_tokens: None,
            },
            RecoveryOption {
                key: "Esc".into(),
                selected: false,
                label: "Cancel".into(),
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: serde_json::json!({"deferredRecipients": true}),
    });
    RequestResult::Rejected {
        request_id: id,
        error,
    }
}

fn choice(quote: &Quote) -> AdmissionQuoteView {
    AdmissionQuoteView {
        fingerprint: quote.fingerprint().to_owned(),
        upper_bound_micros: quote.upper_bound_micros(),
        price_class: match quote.price_class() {
            PriceClass::Free => AdmissionPriceClass::Free,
            PriceClass::Paid => AdmissionPriceClass::Paid,
        },
    }
}

fn reviewed_reason(reason: ApprovalReason) -> QuestionReviewReason {
    match reason {
        ApprovalReason::AboveThreshold => QuestionReviewReason::AboveThreshold,
        ApprovalReason::PriceClassChange => QuestionReviewReason::PriceClassChange,
        ApprovalReason::ForcedReview => QuestionReviewReason::Requested,
        ApprovalReason::ChangedQuote => QuestionReviewReason::Changed,
    }
}

fn stale(id: EventId, review: &QuestionPreflight, reason: QuestionReviewReason) -> RequestResult {
    stale_review(id, review.run_id, Some(&review.receipt_id), reason)
}

fn stale_review(
    id: EventId,
    run_id: EventId,
    receipt_id: Option<&str>,
    reason: QuestionReviewReason,
) -> RequestResult {
    let mut error = crate::router::error(
        ErrorCode::INVALID_STATE_TRANSITION,
        match reason {
            QuestionReviewReason::Expired => {
                "The question review expired. Get a new quote or cancel."
            }
            _ => "The question quote changed. Get a new quote or cancel.",
        },
    );
    let mut recovery = crate::admission::review_recovery(receipt_id.unwrap_or_default());
    recovery
        .options
        .retain(|option| matches!(option.key.as_str(), "r" | "Esc"));
    if let Some(option) = recovery.options.first_mut() {
        option.label = "Get a new quote (recommended)".into();
    }
    recovery.details = serde_json::json!({
        "reason": reason, "receiptId": receipt_id, "runId": run_id,
    });
    error.recovery = Some(recovery);
    RequestResult::Rejected {
        request_id: id,
        error,
    }
}

fn load(db: &Connection, run: EventId) -> Result<Option<(String, SavedReview)>> {
    let row: Option<(String, String, String)> = db
        .query_row(
            "SELECT status,request_json,expires_at FROM room_questions WHERE run_id=?",
            [run.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((status, raw, deadline)) = row else {
        return Ok(None);
    };
    let value: serde_json::Value = serde_json::from_str(&raw)?;
    if value.get("review").is_none() {
        return Ok(None); // A readable legacy pending question.
    }
    let mut saved: SavedReview = serde_json::from_value(value)?;
    saved.review.expires_at = saved
        .review
        .expires_at
        .min(deadline.parse::<DateTime>().map_err(|_| invalid())?);
    Ok(Some((status, saved)))
}

pub(crate) fn refresh_input(
    db: &Connection,
    run: EventId,
    id: EventId,
) -> Result<Option<(Request, Option<u64>)>> {
    let Some((status, saved)) = load(db, run)? else {
        return Ok(None);
    };
    if !matches!(status.as_str(), "pending_confirmation" | "expired") {
        return Ok(None);
    }
    let mut action = saved.action;
    match &mut action {
        Request::UserMessage { input, .. }
        | Request::QuestionStart { input, .. }
        | Request::FreshMessage { input, .. } => {
            input.message_id = id.to_string().parse().map_err(|_| invalid())?
        }
        Request::Retry { request_id, .. } | Request::Regen { request_id, .. } => *request_id = id,
        _ => return Ok(None),
    }
    if saved.budget_run_id != run.to_string() {
        // Inherited work resumes its existing ceiling and debit in admission.
        return Ok(Some((action, None)));
    }
    let (cap, used): (Option<i64>, i64) = db.query_row(
        "SELECT ceiling_micros,debited_micros FROM admission_runs WHERE run_id=?",
        [&saved.budget_run_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(Some((
        action,
        cap.map(|cap| cap.saturating_sub(used).max(0) as u64),
    )))
}

pub(crate) fn pending(db: &Connection, now: DateTime) -> Result<Vec<QuestionPreflight>> {
    let mut q = db.prepare(
        "SELECT json_extract(request_json,'$.review') FROM room_questions
         WHERE status IN ('pending_confirmation','expired')
           AND json_type(request_json,'$.review')='object' ORDER BY rowid",
    )?;
    q.query_map([], |row| row.get::<_, String>(0))?
        .map(|raw| {
            let mut review: QuestionPreflight = serde_json::from_str(&raw?)?;
            if review.expires_at <= now {
                review.reason = QuestionReviewReason::Expired;
            }
            Ok(review)
        })
        .collect()
}

/// Invalidate only this pending Question locator, without touching other reviews.
pub(super) fn retire_review(tx: &Transaction<'_>, run: EventId) -> Result<()> {
    tx.execute(
        "DELETE FROM admission_approvals WHERE accepted=0 AND consumed=0 AND approval_id=(
             SELECT json_extract(request_json,'$.review.receiptId') FROM room_questions
             WHERE run_id=? AND status='pending_confirmation')",
        [run.to_string()],
    )?;
    Ok(())
}

/// The runtime creates native-room only after installing the native send path.
/// The isolated planner never enters this writable flow.
pub(crate) fn process(
    store: &squad_store::Store,
    config: &SquadConfig,
    request: &Request,
    daily_max: i64,
    storage_capacity: u64,
    options: Option<crate::room::QuestionAdmissionOptions>,
) -> Result<Option<CommitOutcome>> {
    let confirm_run = match request {
        Request::QuestionConfirm {
            run_id,
            confirm: true,
            ..
        } => Some(*run_id),
        _ => None,
    };
    let ordinary = matches!(
        request,
        Request::UserMessage {
            parsed: ParsedInput::Message { .. },
            ..
        } | Request::QuestionStart {
            parsed: ParsedInput::Message { .. },
            ..
        } | Request::FreshMessage {
            parsed: ParsedInput::Message { .. },
            ..
        } | Request::Retry { .. }
            | Request::Regen { .. }
    );
    if !ordinary && confirm_run.is_none() {
        return Ok(None);
    }
    let id = request_id(request);
    let (path, cached, saved) = store.call(move |db| {
        let ready: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM admission_runs WHERE run_id='native-room')",
            [],
            |row| row.get(0),
        )?;
        let saved = confirm_run.map(|run| load(db, run)).transpose()?.flatten();
        if !ready && saved.is_none() {
            return Ok((None, false, None));
        }
        let cached: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM receipts WHERE request_id=?)",
            [id.to_string()],
            |row| row.get(0),
        )?;
        Ok((
            db.path().filter(|path| !path.is_empty()).map(str::to_owned),
            cached,
            saved,
        ))
    })?;
    let Some(path) = path else {
        if let Some(options) = options {
            let digest = squad_store::commit::digest(&(request, options))?;
            return store
                .commit(id, "me".into(), digest, move |_, _| {
                    Ok(RequestResult::Rejected {
                        request_id: id,
                        error: crate::router::error(
                            ErrorCode::NOT_READY,
                            "Exact question admission is unavailable. Reopen the room and retry.",
                        ),
                    })
                })
                .map(Some);
        }
        return Ok(None);
    };
    let digest = if let Some(options) = options {
        squad_store::commit::digest(&(request, options))?
    } else {
        squad_store::commit::digest(request)?
    };
    if cached {
        return store
            .commit(id, "me".into(), digest, |_, _| Err(StoreError::Unavailable))
            .map(Some);
    }
    if let Some(run_id) = confirm_run
        && saved.is_none()
    {
        return store
            .commit(id, "me".into(), digest, move |_, _| {
                Ok(stale_review(
                    id,
                    run_id,
                    None,
                    QuestionReviewReason::Changed,
                ))
            })
            .map(Some);
    }
    let action = saved
        .as_ref()
        .map_or_else(|| request.clone(), |(_, saved)| saved.action.clone());
    let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let prepared = prepare_action(&source, config, action.clone());
    let config = config.clone();
    let policy = AdmissionPolicy {
        daily_limit_micros: u64::try_from(daily_max).map_err(|_| invalid())?,
        confirmation_threshold_micros: config.budget.ordinary_confirm_micros,
        force_review: options
            .is_some_and(|options| options.force_review || options.replace_review.is_some()),
    };
    store.commit(id, "me".into(), digest, move |tx, group| {
        let replacing = options.and_then(|options| options.replace_review);
        if let Some(run_id) = replacing
            && !load(tx, run_id)?.is_some_and(|(status, _)| matches!(status.as_str(), "pending_confirmation" | "expired"))
        {
            return Ok(stale_review(id, run_id, None, QuestionReviewReason::Changed));
        }

        if let Some(run_id) = confirm_run {
            let Some((status, mut saved)) = load(tx, run_id)? else {
                return Ok(stale_review(id, run_id, None, QuestionReviewReason::Changed));
            };
            let expired = status == "expired" || saved.review.expires_at <= group.accepted_at;
            if expired {
                retire_review(tx, run_id)?;
                return Ok(stale(id, &saved.review, QuestionReviewReason::Expired));
            }
            if status != "pending_confirmation" {
                return Ok(stale(id, &saved.review, QuestionReviewReason::Changed));
            }
            if prepared.as_ref().is_ok_and(|plan| plan.has_deferred_work()) {
                retire_review(tx, run_id)?;
                tx.execute("UPDATE room_questions SET status='cancelled' WHERE run_id=?", [run_id.to_string()])?;
                return Ok(deferred_refusal(id));
            }
            let current = match prepared.as_ref().ok().and_then(|p| p.ordinary_immediate_quote(tx, &config).ok()) {
                Some(current) if choice(&current) == saved.review.quote => current,
                _ => {
                    retire_review(tx, run_id)?;
                    saved.review.reason = QuestionReviewReason::Changed;
                    tx.execute("UPDATE room_questions SET request_json=? WHERE run_id=?",
                        params![serde_json::to_string(&saved)?, run_id.to_string()])?;
                    return Ok(stale(id, &saved.review, QuestionReviewReason::Changed));
                }
            };
            let Ok(review) = lookup_review(tx, &saved.review.receipt_id) else {
                return Ok(stale(id, &saved.review, QuestionReviewReason::Changed));
            };
            if review.quote() != &current {
                retire_review(tx, run_id)?;
                return Ok(stale(id, &saved.review, QuestionReviewReason::Changed));
            }
            squad_store::storage::ensure_capacity(tx, storage_capacity)?;
            let approval = review.accept(tx).map_err(|_| invalid())?;
            let mut budget = RunBudget::resume_in(tx, &saved.budget_run_id).map_err(|_| invalid())?;
            return match prepared?.fund_ordinary_immediate_in(tx, group, &mut budget, &config, &policy, Some(approval))? {
                PreparedOrdinaryDecision::Run(work_ids) => {
                    saved.review.work_ids = work_ids;
                    tx.execute("UPDATE room_questions SET status='running',request_json=? WHERE run_id=?",
                        params![serde_json::to_string(&saved)?,run_id.to_string()])?;
                    Ok(group.accepted(id))
                }
                PreparedOrdinaryDecision::NeedsApproval { .. } => Err(invalid()),
                PreparedOrdinaryDecision::Refuse(reason) => Err(StoreError::Refusal(Box::new(refusal_payload(reason)))),
            };
        }
        let prepared = prepared?;
        squad_store::storage::ensure_capacity(tx, storage_capacity)?;
        if prepared.has_deferred_work() {
            return Ok(deferred_refusal(id));
        }
        if prepared.ordinary_has_no_work() {
            if let Some(run_id) = replacing {
                return Ok(stale_review(id, run_id, None, QuestionReviewReason::Changed));
            }
            prepared.commit_ordinary_without_work(tx, group, &config)?;
            return Ok(group.accepted(id));
        }
        let ceiling = options.and_then(|options| options.ceiling_micros);
        let budget = if let Some((run_id, _)) = prepared.parent_financial_sources().first() {
            match ceiling {
                Some(ceiling) => RunBudget::open_in(tx, run_id, Some(ceiling)),
                None => RunBudget::resume_in(tx, run_id),
            }
        } else {
            RunBudget::open_in(tx, &id.to_string(), ceiling)
        };
        let mut budget = match budget {
            Ok(budget) => budget,
            Err(reason) => return Ok(RequestResult::Rejected {
                request_id: id,
                error: refusal_payload(reason),
            }),
        };
        let maximum = prepared.ordinary_immediate_quote(tx, &config)?.upper_bound_micros();
        let costs = QuestionCosts {
            maximum_micros: maximum,
            expected_usd: match &action {
                Request::QuestionStart { parsed: ParsedInput::Message { body, .. }, .. } => {
                    estimate_question(tx, &prepared, body.as_str(), &config)?
                }
                _ => maximum as f64 / 1_000_000.0,
            },
        };
        match prepared.fund_ordinary_immediate_in(tx, group, &mut budget, &config, &policy, None)? {
            PreparedOrdinaryDecision::Run(_) => {
                if matches!(action, Request::QuestionStart { .. }) {
                    save_row(tx, id, &action, &prepared, costs, "running", group.accepted_at)?;
                }
                Ok(group.accepted(id))
            }
            PreparedOrdinaryDecision::Refuse(reason) => Ok(RequestResult::Rejected {
                request_id: id,
                error: refusal_payload(reason),
            }),
            PreparedOrdinaryDecision::NeedsApproval { review, reason } => {
                let expires_at = group.accepted_at
                    + chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64);
                let view = QuestionPreflight {
                    run_id: id,
                    receipt_id: review.receipt_id().to_owned(),
                    quote: choice(review.quote()),
                    work_ids: vec![],
                    expires_at,
                    reason: reviewed_reason(reason),
                };
                let saved = SavedReview { action: prepared.action().clone(), budget_run_id: budget.id().to_owned(), review: view.clone() };
                save_row(tx, id, &saved, &prepared, costs, "pending_confirmation", expires_at)?;
                if let Some(run_id) = replacing {
                    retire_review(tx, run_id)?;
                    tx.execute("UPDATE room_questions SET status='cancelled' WHERE run_id=?", [run_id.to_string()])?;
                }
                let cursor = group.push(tx, crate::router::envelope(
                    id, Actor::System, vec![Recipient::Me],
                    EnvelopePayload::SystemNotice(SystemNotice {
                        code: Text::diagnostic("QUESTION_REVIEW_REQUIRED"),
                        text: Text::diagnostic("Review the exact question quote. Approve, edit, or cancel."),
                        work_id: None,
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                    }),
                ))?;
                Ok(RequestResult::PendingConfirmation {
                    request_id:id, preflight: PendingPreflight::Question(view), cursor,
                })
            }
        }
    }).map(Some)
}

struct QuestionCosts {
    maximum_micros: u64,
    expected_usd: f64,
}

fn estimate_question(
    db: &Connection,
    prepared: &crate::router::prepared_action::PreparedAction,
    body: &str,
    config: &SquadConfig,
) -> Result<f64> {
    let mut names = Vec::new();
    let mut bindings = BTreeMap::new();
    for work in prepared.work() {
        let Target::Member(nick) = work.target() else {
            return Err(invalid());
        };
        names.push(nick.clone());
        bindings.insert(nick.to_string(), work.binding().clone());
    }
    let steps = question_steps(db, &names, body, config)?;
    super::super::expected_cost::expected(db, &bindings, &steps)
}

fn save_row(
    tx: &Transaction<'_>,
    id: EventId,
    payload: &impl Serialize,
    prepared: &crate::router::prepared_action::PreparedAction,
    costs: QuestionCosts,
    status: &str,
    expires: DateTime,
) -> Result<()> {
    let names: Vec<_> = prepared
        .work()
        .iter()
        .map(|work| work.target().to_string())
        .collect();
    let ceiling_usd = costs.maximum_micros as f64 / 1_000_000.0;
    tx.execute("INSERT INTO room_questions(run_id,request_json,participants_json,estimated_usd,worst_case_usd,status,expires_at) VALUES (?,?,?,?,?,?,?)",
        params![id.to_string(),serde_json::to_string(payload)?,serde_json::to_string(&names)?,costs.expected_usd,ceiling_usd,status,expires.to_rfc3339()])?;
    Ok(())
}
