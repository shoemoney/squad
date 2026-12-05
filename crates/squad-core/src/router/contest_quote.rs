//! Exact, read-only previews for tool-run contests.
use super::*;
use crate::router::prepared_action::{PreparedAction, prepare_action};
use rusqlite::{Connection, Transaction};
use squad_store::commit::CommitGroup;
use std::collections::VecDeque;

/// A receipt belongs to one open room and one exact canonical preflight.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestRunQuote {
    pub receipt_id: EventId,
    pub run_id: EventId,
    pub contest_id: ContestId,
    pub kind: ContestKind,
    pub maximum_micros: u64,
    pub participants: Vec<MemberNick>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voting_calls: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub honorary_judge_attempts_only_if_needed: Option<u64>,
    pub expires_at: DateTime,
}

pub(crate) struct ContestApproval {
    pub(crate) view: ContestRunQuote,
    prepared: PreparedAction,
    plan: String,
}

#[derive(Default)]
pub(crate) struct ContestQuotes(VecDeque<ContestApproval>);

impl ContestQuotes {
    pub(crate) fn insert(&mut self, approval: ContestApproval) {
        let now = chrono::Utc::now();
        self.0.retain(|quote| quote.view.expires_at > now);
        if self.0.len() == 256 {
            self.0.pop_front();
        }
        self.0.push_back(approval);
    }

    pub(crate) fn take(
        &mut self,
        receipt: EventId,
        run: Option<EventId>,
    ) -> Option<ContestApproval> {
        let index = self.0.iter().position(|quote| {
            quote.view.receipt_id == receipt && run.is_none_or(|id| quote.view.run_id == id)
        })?;
        self.0.remove(index)
    }
}

fn stale() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "The contest quote changed, expired, or was already used. [r] Request a new quote (recommended); [Esc] Cancel.",
    )
}

pub(crate) fn supports(request: &Request) -> bool {
    matches!(
        request,
        Request::ContestPreview {
            parsed: ParsedInput::Tournament { .. }
                | ParsedInput::NegativeNancy { .. }
                | ParsedInput::BlowItUp { .. }
                | ParsedInput::Forge { .. }
                | ParsedInput::Crosscheck { .. },
            ..
        } | Request::GrillPlanPreview { .. }
    )
}

fn maximum(plan: &ContestPreflight) -> Result<i64> {
    let usd = match plan.settings.get("worstCaseUsd") {
        Some(value) => value.as_f64().ok_or_else(stale)?,
        None if plan.kind == ContestKind::Tournament => return Err(stale()),
        None => plan.estimate.reserved_usd,
    };
    squad_store::accounting::reported_micros(usd).map_err(|_| stale())
}

fn pending(result: &RequestResult) -> Result<&ContestPreflight> {
    match result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } => Ok(plan),
        RequestResult::Rejected { error, .. } => Err(StoreError::Refusal(Box::new(error.clone()))),
        _ => Err(stale()),
    }
}

impl ContestApproval {
    pub(crate) fn prepare(
        source: &Connection,
        config: &SquadConfig,
        request: Request,
        ceiling_micros: Option<u64>,
    ) -> Result<Self> {
        if !supports(&request) {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_COMMAND,
                "This request has no supported contest quote. [r] Choose Tournament, Crosscheck, Grill, Nancy, Blow It Up, or Forge (recommended); [Esc] Cancel.",
            ));
        }
        let prepared = prepare_action(source, config, request)?;
        let plan = pending(prepared.canonical_planning_result())?;
        let maximum_micros = u64::try_from(maximum(plan)?).map_err(|_| stale())?;
        if ceiling_micros.is_some_and(|ceiling| maximum_micros > ceiling) {
            return Err(StoreError::DomainOwned(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                format!(
                    "The whole-run quote is ${:.6} and exceeds the caller ceiling. [r] Choose a smaller review (recommended); [Esc] Cancel.",
                    maximum_micros as f64 / 1e6,
                ),
            ));
        }
        Ok(Self {
            view: ContestRunQuote {
                receipt_id: EventId::new(),
                run_id: request_id(prepared.action()),
                kind: plan.kind,
                contest_id: plan.contest_id,
                maximum_micros,
                participants: plan.participants.clone(),
                voting_calls: plan.settings["votingCalls"].as_u64(),
                honorary_judge_attempts_only_if_needed: plan.settings["honoraryJudgeReservedCalls"]
                    .as_u64(),
                expires_at: plan.expires_at,
            },
            plan: super::stage_approval::plan_digest(plan)?,
            prepared,
        })
    }

    pub(crate) fn request(&self) -> &Request {
        self.prepared.action()
    }

    pub(super) fn validate(
        &self,
        tx: &Transaction<'_>,
        group: &CommitGroup,
        config: Option<&SquadConfig>,
    ) -> Result<()> {
        if group.accepted_at >= self.view.expires_at {
            return Err(stale());
        }
        self.prepared
            .validate_current(tx, config.ok_or_else(stale)?)
    }

    pub(super) fn finish(
        &self,
        tx: &Transaction<'_>,
        group: &mut CommitGroup,
        id: EventId,
        result: RequestResult,
        daily_max: i64,
    ) -> Result<RequestResult> {
        let plan = pending(&result)?;
        let bound = maximum(plan)?;
        if plan.kind != self.view.kind
            || (plan.kind == ContestKind::Tournament && plan.contest_id != self.view.contest_id)
            || u64::try_from(bound).ok() != Some(self.view.maximum_micros)
            || super::stage_approval::plan_digest(plan)? != self.plan
        {
            return Err(stale());
        }
        let day = group
            .accepted_at
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        squad_store::accounting::admit(tx, &day, bound, daily_max)?;
        let (contest, plan_id) = (plan.contest_id, plan.plan_id);
        // The planner may display a buffered rolling hold. This receipt
        // instead funds its already-priced whole-run maximum before dispatch.
        let (reserve_field, cap_field) =
            if matches!(plan.kind, ContestKind::Tournament | ContestKind::Crosscheck) {
                (
                    "$.base.estimate.reservedUsd",
                    "$.base.settings.remainingBudgetCapMicros",
                )
            } else {
                (
                    "$.estimate.reservedUsd",
                    "$.settings.remainingBudgetCapMicros",
                )
            };
        let changed = tx.execute(
            "UPDATE contests SET plan_json=json_set(plan_json,?1,?2,?3,?4)
             WHERE contest_id=?5 AND plan_id=?6",
            rusqlite::params![
                reserve_field,
                bound as f64 / 1e6,
                cap_field,
                bound,
                contest.to_string(),
                plan_id.to_string()
            ],
        )?;
        if changed != 1 {
            return Err(stale());
        }
        match plan.kind {
            ContestKind::Tournament => {
                super::tournaments::resolve(tx, group, id, contest, plan_id, false, daily_max)
            }
            ContestKind::Grill => {
                super::grill::resolve(tx, group, id, contest, plan_id, false, daily_max)
            }
            ContestKind::Crosscheck
            | ContestKind::Forge
            | ContestKind::NegativeNancy
            | ContestKind::BlowItUp => {
                super::preflight::resolve(tx, group, id, contest, plan_id, false)
            }
            _ => Err(stale()),
        }
    }
}
