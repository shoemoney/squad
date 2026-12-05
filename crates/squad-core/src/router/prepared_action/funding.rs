//! Materialize a complete ordinary job and its native funding together.
use super::*;
use crate::admission::{
    AdmissionDecision, AdmissionPolicy, AdmissionRequest, ApprovalReason, ApprovalToken,
    PriceClass, PriceClassChoice, Refusal, ReviewQuote, RunBudget, decide_admission_in,
};
use rusqlite::{Transaction, params};
use squad_store::commit::CommitGroup;

/// A review locates the exact whole-job quote. Only Run creates queued work.
pub enum PreparedOrdinaryDecision {
    Run(Vec<WorkId>),
    NeedsApproval {
        review: ReviewQuote,
        reason: ApprovalReason,
    },
    Refuse(Refusal),
}

impl PreparedAction {
    /// Commit canonical input when any queued replies must wait for release.
    pub(in crate::router) fn commit_ordinary_without_work(
        &self,
        tx: &Transaction<'_>,
        group: &mut CommitGroup,
        config: &SquadConfig,
    ) -> Result<()> {
        self.validate_current(tx, config)?;
        if !self.ordinary_has_no_work() {
            return Err(refuse("A send quote is required for this action"));
        }
        let after = Self::work_watermark(tx)?;
        self.materialize_ordinary(tx, group, config)?;
        if !self.materialized_immediate_work(tx, after)?.is_empty() {
            return Err(refuse(
                "The queue changed before the input was saved. [r] Retry (recommended); [Esc] Cancel.",
            ));
        }
        Ok(())
    }

    fn work_watermark(tx: &Transaction<'_>) -> Result<i64> {
        Ok(
            tx.query_row("SELECT COALESCE(MAX(rowid),0) FROM work", [], |row| {
                row.get(0)
            })?,
        )
    }

    fn materialized_immediate_work(
        &self,
        tx: &Transaction<'_>,
        after: i64,
    ) -> Result<Vec<(String, String, String)>> {
        let mut query = tx.prepare(
            "SELECT work_id,target,context_id,held_by_contest_id
             FROM work WHERE rowid>? ORDER BY rowid",
        )?;
        let rows = query
            .query_map([after], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut deferred = self.deferred.clone();
        let mut immediate = Vec::new();
        for (work, target, context, held) in rows {
            if let Some(contest) = held {
                if deferred.remove(&target).as_deref() != Some(contest.as_str()) {
                    return Err(refuse(
                        "The contest hold changed. [r] Get a new quote (recommended); [Esc] Cancel.",
                    ));
                }
            } else {
                immediate.push((work, target, context));
            }
        }
        if !deferred.is_empty() {
            return Err(refuse(
                "The contest hold changed. [r] Get a new quote (recommended); [Esc] Cancel.",
            ));
        }
        Ok(immediate)
    }

    fn materialize_ordinary(
        &self,
        tx: &Transaction<'_>,
        group: &mut CommitGroup,
        config: &SquadConfig,
    ) -> Result<()> {
        let id = super::super::request_id(&self.action);
        match self.action.clone() {
            Request::UserMessage { input, parsed, .. }
            | Request::QuestionStart { input, parsed, .. } => {
                let bindings = bindings(tx, config)?;
                let roster: Vec<_> = config.agents.iter().map(|a| a.nick.clone()).collect();
                super::super::ordinary_message(tx, group, id, input, parsed, &roster, &bindings)
            }
            Request::FreshMessage { input, parsed } => {
                if input.quote.is_some() || input.reply_to.is_some() {
                    return Err(StoreError::Domain(
                        ErrorCode::INVALID_COMMAND,
                        "Fresh follow-ups cannot reference room history",
                    ));
                }
                let bindings = bindings(tx, config)?;
                let roster: Vec<_> = config.agents.iter().map(|a| a.nick.clone()).collect();
                super::super::ordinary_message_context(
                    tx, group, id, input, parsed, &roster, &bindings, true,
                )
            }
            Request::Retry { work_id, .. } => super::super::retry::apply(tx, group, id, work_id),
            Request::Regen { message_id, .. } => {
                super::super::regen::apply(tx, group, id, message_id)
            }
            _ => Err(refuse("This action has no complete ordinary materializer")),
        }
    }

    /// Join the caller's Store commit. An error must roll that commit back,
    /// including the work and event writes. No provider is started here.
    pub fn fund_ordinary_in(
        &self,
        tx: &Transaction<'_>,
        group: &mut CommitGroup,
        run: &mut RunBudget,
        config: &SquadConfig,
        policy: &AdmissionPolicy,
        approval: Option<ApprovalToken>,
    ) -> Result<PreparedOrdinaryDecision> {
        if self.has_deferred_work() {
            return Ok(PreparedOrdinaryDecision::Refuse(Refusal::InvalidQuote));
        }
        self.fund_ordinary_immediate_in(tx, group, run, config, policy, approval)
    }

    pub(in crate::router) fn fund_ordinary_immediate_in(
        &self,
        tx: &Transaction<'_>,
        group: &mut CommitGroup,
        run: &mut RunBudget,
        config: &SquadConfig,
        policy: &AdmissionPolicy,
        approval: Option<ApprovalToken>,
    ) -> Result<PreparedOrdinaryDecision> {
        let job = self.ordinary_job(tx, config)?;
        if self
            .parent_financial_sources
            .iter()
            .any(|(parent_run, _)| parent_run != run.id())
        {
            return Ok(PreparedOrdinaryDecision::Refuse(Refusal::InvalidQuote));
        }
        let slots = self.ordinary_slots(tx)?;
        let replacement = matches!(self.action, Request::Retry { .. } | Request::Regen { .. });
        let requires_paid_consent =
            self.planned
                .iter()
                .any(|entry| match entry.selected_price_class {
                    PriceClassChoice::Free => true,
                    PriceClassChoice::Unknown => replacement,
                    PriceClassChoice::Paid => false,
                });
        let retries_unknown_result = if let Request::Retry { work_id, .. } = &self.action {
            tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM work WHERE work_id=?
                 AND json_extract(scheduling_meta,'$.resultUnknown')=1)",
                [work_id.to_string()],
                |row| row.get::<_, bool>(0),
            )?
        } else {
            false
        };
        let policy = AdmissionPolicy {
            daily_limit_micros: policy.daily_limit_micros,
            confirmation_threshold_micros: policy.confirmation_threshold_micros,
            force_review: policy.force_review
                || retries_unknown_result
                || requires_paid_consent && job.quote().price_class() == PriceClass::Paid,
        };
        match decide_admission_in(tx, run, AdmissionRequest::Job(job), &policy, approval) {
            AdmissionDecision::Run(_) => (),
            AdmissionDecision::NeedsApproval { review, reason } => {
                return Ok(PreparedOrdinaryDecision::NeedsApproval { review, reason });
            }
            AdmissionDecision::Refuse(reason) => {
                return Ok(PreparedOrdinaryDecision::Refuse(reason));
            }
        }
        let after = Self::work_watermark(tx)?;
        let id = super::super::request_id(&self.action);
        self.materialize_ordinary(tx, group, config)?;

        let rows = self.materialized_immediate_work(tx, after)?;
        if rows.len() != slots.len() {
            return Err(refuse(
                "The selected work changed before funding was committed",
            ));
        }
        let mut materialized = Vec::with_capacity(rows.len());
        let mut slots = slots;
        for (work, target, context) in rows {
            let expected = slots
                .remove(&target)
                .ok_or_else(|| refuse("The selected work changed before funding was committed"))?;
            let work_id: WorkId = work.parse().map_err(|_| StoreError::Unavailable)?;
            let boundary: i64 = tx.query_row(
                "SELECT COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=?1 AND excluded=0)) FROM work WHERE work_id=?2",
                params![context, work],
                |row| row.get(0),
            )?;
            tx.execute(
                "UPDATE work SET history_through=?,scheduling_meta=json_set(scheduling_meta,'$.work.historyThrough',?) WHERE work_id=?",
                params![boundary, boundary.to_string(), work],
            )?;
            let request = super::super::ordinary_render::render(tx, config, work_id)?;
            let actual = self.scope_contracts(tx, &target, &request)?;
            let actual = scope_facts(&actual);
            if actual != expected {
                return Err(refuse(
                    "The rendered request changed. [r] Get a new quote (recommended); [Esc] Cancel.",
                ));
            }
            let paid = actual.values().any(|fact| fact["amountMicros"] != json!(0));
            let provenance = json!({"runId":run.id(),"jobId":id,"scopes":actual});
            tx.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.nativeJob',json(?),'$.selectedPriceClass',?) WHERE work_id=?",
                params![provenance.to_string(), if paid {"paid"} else {"free"}, work],
            )?;
            materialized.push(work_id);
        }
        let day = group
            .accepted_at
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        let maximum = i64::try_from(policy.daily_limit_micros)
            .map_err(|_| refuse("Invalid configured daily budget"))?;
        group.push(
            tx,
            crate::router::envelope(
                id,
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::BudgetState(squad_store::accounting::budget(tx, &day, maximum)?),
            ),
        )?;
        Ok(PreparedOrdinaryDecision::Run(materialized))
    }

    fn ordinary_slots(&self, db: &Connection) -> Result<BTreeMap<String, BTreeMap<String, Value>>> {
        self.planned
            .iter()
            .map(|entry| {
                let target = entry.work.target.to_string();
                let contracts = self.scope_contracts(db, &target, entry.request())?;
                Ok((target, scope_facts(&contracts)))
            })
            .collect()
    }
}

fn scope_facts(contracts: &[DispatchContract]) -> BTreeMap<String, Value> {
    contracts
        .iter()
        .enumerate()
        .map(|(index, contract)| {
            (
                (index + 1).to_string(),
                json!({
                    "scope":contract.scope(),
                    "fingerprint":contract.quote().fingerprint(),
                    "amountMicros":contract.quote().upper_bound_micros(),
                }),
            )
        })
        .collect()
}
