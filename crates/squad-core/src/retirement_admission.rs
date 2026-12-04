//! Single durable funding boundary for explicit retirement proof jobs.
use crate::{admission::*, room::RoomError};
use squad_agents::openrouter::{OpenRouterClient, ProbeRequest};
use squad_protocol::{ErrorCode, SquadConfig};
use squad_store::Store;

fn error(reason: Refusal) -> RoomError {
    RoomError::new(ErrorCode::CONFIG_INVALID, reason.message())
}
pub(crate) fn policy(config: &SquadConfig) -> Result<AdmissionPolicy, RoomError> {
    Ok(AdmissionPolicy {
        daily_limit_micros: ceiling_from_usd(config.budget.daily_max_usd).map_err(error)?,
        confirmation_threshold_micros: ceiling_from_usd(config.budget.debate_confirm_usd)
            .map_err(error)?,
        force_review: false,
    })
}
pub(crate) struct ProbeJob {
    store: Store,
    run: String,
    maximum: u64,
    calls: Vec<DispatchContract>,
    policy: AdmissionPolicy,
    job: String,
    pub(crate) starts: Vec<String>,
}
fn permit(decision: AdmissionDecision) -> Result<RunPermit, RoomError> {
    match decision {
        AdmissionDecision::Run(permit) => Ok(permit),
        AdmissionDecision::Refuse(reason) => Err(error(reason)),
        AdmissionDecision::NeedsApproval { review, .. } => Err(RoomError::new(
            ErrorCode::CONFIG_INVALID,
            format!(
                "Approval required for this exact proof quote; receipt {}. Review exact quote (recommended), choose cheaper/free models, or cancel.",
                review.receipt_id()
            ),
        )),
    }
}
impl ProbeJob {
    pub(crate) fn fund(
        store: Store,
        config: &SquadConfig,
        id: String,
        ceiling: f64,
        requests: Vec<ProbeRequest>,
        approval: Option<ApprovalToken>,
    ) -> Result<Self, RoomError> {
        let maximum = ceiling_from_usd(ceiling).map_err(error)?;
        let policy = policy(config)?;
        let funding_policy = policy.clone();
        let job = id.clone();
        let run_id = id.clone();
        let job_for_db = job.clone();
        let calls = store.call(move |db| {
            let result = (|| -> Result<_, RoomError> {
                let mut run = RunBudget::open(db, &id, Some(maximum)).map_err(error)?;
                let calls = requests
                    .into_iter()
                    .enumerate()
                    .map(|(n, request)| {
                        DispatchContract::build_nonstream(
                            db,
                            NonstreamSpec {
                                job_id: job_for_db.clone(),
                                scope: n.to_string(),
                                request,
                            },
                        )
                        .map_err(error)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let contract = JobContract::build(calls.clone()).map_err(error)?;
                let _funding = permit(decide_admission(
                    db,
                    &mut run,
                    AdmissionRequest::Job(contract),
                    &funding_policy,
                    approval,
                ))?;
                Ok(calls)
            })();
            Ok(result)
        })??;
        Ok(Self {
            store,
            run: run_id,
            maximum,
            calls,
            policy,
            job,
            starts: Vec::new(),
        })
    }
    pub(crate) async fn send(
        &mut self,
        index: usize,
        client: &OpenRouterClient,
    ) -> Result<serde_json::Value, RoomError> {
        let contract = self.calls[index].clone();
        // RunBudget is reloaded from durable state on every invocation; no copied balances.
        let run_id = self.run.clone();
        let policy = self.policy.clone();
        let maximum = self.maximum;
        let start = self.store.call(move |db| {
            let result = (|| {
                let mut run = RunBudget::open(db, &run_id, Some(maximum)).map_err(error)?;
                permit(decide_admission(
                    db,
                    &mut run,
                    AdmissionRequest::Invocation(contract),
                    &policy,
                    None,
                ))
            })();
            Ok(result)
        })??;
        self.starts.push(
            start
                .start_id()
                .ok_or_else(|| error(Refusal::InvalidQuote))?
                .to_owned(),
        );
        let start_id = self.starts.last().expect("recorded start").clone();
        let response = start
            .start_nonstreaming(
                &AdmissionOwner::new(self.store.clone(), self.policy.clone()),
                client,
                tokio_util::sync::CancellationToken::new(),
                std::time::Duration::from_secs(90),
            )
            .await
            .map_err(|e| RoomError::new(ErrorCode::MODEL_UNAVAILABLE, e.to_string()))?;
        let provider_id = response
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let settled = self.store.call(move |db| {
            let (state, estimated, saved): (String, bool, Option<String>) = db.query_row(
                "SELECT state,estimated,provider_request_id FROM admission_starts WHERE start_id=?",
                [start_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            Ok(state == "settled"
                && !estimated
                && provider_id.as_ref().is_some_and(|id| !id.is_empty())
                && saved == provider_id)
        })?;
        if !settled {
            return Err(RoomError::new(
                ErrorCode::MODEL_UNAVAILABLE,
                "Probe billing remains unknown. Reconcile the matching receipt (recommended), count the reserved estimate, or stop; no automatic retry.",
            ));
        }
        Ok(response)
    }
}
impl Drop for ProbeJob {
    fn drop(&mut self) {
        let run = self.run.clone();
        let job = self.job.clone();
        let starts = self.starts.clone();
        let _ = self.store.call(move |db| {
            // Only prepared starts can be released. Sending/unknown/settled
            // starts refuse abandonment and retain their durable evidence.
            for id in starts {
                let _ = abandon_prepared(db, &id);
            }
            Ok(abandon_job(db, &run, &job))
        });
    }
}
