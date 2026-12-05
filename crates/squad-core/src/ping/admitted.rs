use super::*;
use crate::admission::*;
use squad_agents::openrouter::ProbeRequest;
use squad_protocol::{
    AdmissionPriceClass, AdmissionQuoteView, EventId, QuestionPreflight, QuestionReviewReason,
};
use squad_store::StoreError;
use std::collections::BTreeMap;

pub(crate) struct Sweep {
    id: String,
    run_id: EventId,
    policy: AdmissionPolicy,
    calls: BTreeMap<String, DispatchContract>,
    results: Vec<PingResult>,
}

pub(crate) enum Outcome {
    Review(QuestionPreflight, Sweep),
    Complete(PingReport),
}

fn refusal(reason: Refusal) -> RoomError {
    RoomError::new(reason.public_code(), reason.message())
}

fn rejected(reason: Refusal) -> StoreError {
    let error = refusal(reason);
    StoreError::Domain(error.code, reason.message())
}

pub(crate) async fn start(
    client: &OpenRouterClient,
    config: &SquadConfig,
    snapshot: &ResolutionSnapshot,
    store: &Store,
    force: bool,
) -> Result<Outcome, RoomError> {
    let run_id = EventId::new();
    let id = format!("room-ping:{run_id}");
    let policy = AdmissionPolicy {
        daily_limit_micros: squad_store::accounting::reported_micros(config.budget.daily_max_usd)
            .map_err(|_| refusal(Refusal::InvalidAmount))?
            .try_into()
            .map_err(|_| refusal(Refusal::InvalidAmount))?,
        confirmation_threshold_micros: config.budget.ordinary_confirm_micros,
        force_review: false,
    };
    let cache = open_ping_cache(config)?;
    let endpoint = cache_scope(config);
    let now = chrono::Utc::now();
    let mut probes = BTreeMap::new();
    let mut results = Vec::new();
    for seat in snapshot
        .members
        .iter()
        .chain(std::iter::once(&snapshot.judge))
    {
        let mut result = PingResult {
            nick: seat.nick.clone(),
            model: seat
                .model
                .as_ref()
                .map_or_else(|| seat.configured.clone(), |model| model.id.clone()),
            free: seat.free,
            price_known: seat.model.is_some(),
            ok: false,
            detail: "No priced model available. Refresh the catalog or choose another model."
                .into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
            readiness: None,
        };
        if let Some(model) = &seat.model {
            let cached = if force {
                None
            } else {
                cache.cached(&endpoint, &model.id)?
            };
            if let Some((at, content)) = cached.filter(|(at, _)| {
                now.timestamp()
                    .checked_sub(*at)
                    .is_some_and(|age| age >= 0 && (age as u64) < config.ping.cache_ttl_seconds)
            }) {
                let age = (now.timestamp() - at) as u64;
                result.ok = true;
                result.detail = format!("ok (checked {} min ago)", age / 60);
                result.cached_age_seconds = Some(age);
                result.response = Some(config.openrouter_api_key.redact(&content));
            } else if !probes.contains_key(&model.id) {
                let tokens =
                    (if model.supports_reasoning() { 2048 } else { 16 }).min(model.output_limit);
                let request =
                    ProbeRequest::ping(&model.id, tokens, model.lowest_reasoning_effort())
                        .map_err(|_| refusal(Refusal::InvalidQuote))?;
                probes.insert(model.id.clone(), request);
            }
        }
        results.push(result);
    }
    let job_id = id.clone();
    let calls = store.call(move |db| {
        probes
            .into_iter()
            .map(|(model, request)| {
                DispatchContract::build_nonstream(
                    db,
                    NonstreamSpec {
                        job_id: job_id.clone(),
                        scope: model.clone(),
                        request,
                    },
                )
                .map(|contract| (model, contract))
                .map_err(rejected)
            })
            .collect::<squad_store::Result<BTreeMap<_, _>>>()
    })?;
    let sweep = Sweep {
        id,
        run_id,
        policy,
        calls,
        results,
    };
    if sweep.calls.is_empty() {
        return Ok(Outcome::Complete(sweep.report()));
    }
    match sweep.admit(store, None)? {
        AdmissionDecision::Run(_) => sweep.execute(client, config, store).await,
        AdmissionDecision::Refuse(reason) => sweep.requote(store, reason),
        AdmissionDecision::NeedsApproval { review, reason } => Ok(sweep.review(review, reason)),
    }
}

impl Sweep {
    fn review(self, review: ReviewQuote, reason: ApprovalReason) -> Outcome {
        let view = QuestionPreflight {
            run_id: self.run_id,
            receipt_id: review.receipt_id().to_owned(),
            quote: AdmissionQuoteView {
                fingerprint: review.quote().fingerprint().to_owned(),
                upper_bound_micros: review.quote().upper_bound_micros(),
                price_class: match review.quote().price_class() {
                    PriceClass::Paid => AdmissionPriceClass::Paid,
                    PriceClass::Free => AdmissionPriceClass::Free,
                },
            },
            work_ids: vec![],
            expires_at: chrono::Utc::now()
                + chrono::Duration::milliseconds(
                    squad_protocol::constants::PREFLIGHT_EXPIRY_MS as i64,
                ),
            reason: match reason {
                ApprovalReason::AboveThreshold => QuestionReviewReason::AboveThreshold,
                ApprovalReason::PriceClassChange => QuestionReviewReason::PriceClassChange,
                ApprovalReason::ChangedQuote => QuestionReviewReason::Changed,
                ApprovalReason::ForcedReview => QuestionReviewReason::Requested,
            },
        };
        Outcome::Review(view, self)
    }

    fn budget_id(&self) -> String {
        format!("room-ping:{}", self.run_id)
    }

    fn requote(mut self, store: &Store, cause: Refusal) -> Result<Outcome, RoomError> {
        if !matches!(
            cause,
            Refusal::ApprovalRequired | Refusal::CallerCeilingExceeded
        ) {
            return Err(refusal(cause));
        }
        let previous_run = self.budget_id();
        let job = self.id.clone();
        let remaining = std::mem::take(&mut self.calls);
        self.calls = store.call(move |db| {
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            tx.execute(
                "DELETE FROM admission_approvals WHERE run_id=? AND job_id=? AND accepted=0 AND consumed=0",
                rusqlite::params![previous_run, job],
            )?;
            let refreshed = remaining.into_iter()
                .map(|(model, call)| Ok((model, call.rebuild(&tx).map_err(rejected)?)))
                .collect::<squad_store::Result<BTreeMap<_, _>>>()?;
            tx.commit()?;
            Ok(refreshed)
        })?;
        // The old run keeps its immutable ceiling and any spend already incurred.
        // Review only unsent probes in a new run, including when the price fell.
        self.run_id = EventId::new();
        self.policy.force_review = true;
        match self.admit(store, None)? {
            AdmissionDecision::NeedsApproval { review, .. } => {
                Ok(self.review(review, ApprovalReason::ChangedQuote))
            }
            AdmissionDecision::Refuse(reason) => Err(refusal(reason)),
            AdmissionDecision::Run(_) => Err(refusal(Refusal::InvalidQuote)),
        }
    }

    fn admit(
        &self,
        store: &Store,
        receipt: Option<String>,
    ) -> Result<AdmissionDecision, RoomError> {
        let job = JobContract::build(self.calls.values().cloned().collect()).map_err(refusal)?;
        let bound = job.quote().upper_bound_micros();
        let id = self.budget_id();
        let policy = self.policy.clone();
        Ok(store.call(move |db| {
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let mut run = RunBudget::open_in(&tx, &id, Some(bound)).map_err(rejected)?;
            let had_receipt = receipt.is_some();
            let token = receipt
                .map(|receipt| lookup_review(&tx, &receipt)?.accept(&tx))
                .transpose()
                .map_err(rejected)?;
            let decision =
                decide_admission_in(&tx, &mut run, AdmissionRequest::Job(job), &policy, token);
            if matches!(decision, AdmissionDecision::Run(_))
                || (matches!(decision, AdmissionDecision::NeedsApproval { .. }) && !had_receipt)
            {
                tx.commit()?;
            }
            Ok(decision)
        })?)
    }

    pub(crate) async fn approve(
        self,
        view: QuestionPreflight,
        client: &OpenRouterClient,
        config: &SquadConfig,
        store: &Store,
    ) -> Result<Outcome, RoomError> {
        if view.expires_at <= chrono::Utc::now() {
            return Err(refusal(Refusal::InvalidQuote));
        }
        match self.admit(store, Some(view.receipt_id))? {
            AdmissionDecision::Run(_) => self.execute(client, config, store).await,
            AdmissionDecision::Refuse(reason) => self.requote(store, reason),
            AdmissionDecision::NeedsApproval { .. } => {
                self.requote(store, Refusal::ApprovalRequired)
            }
        }
    }

    fn report(self) -> PingReport {
        let notice = self
            .results
            .iter()
            .any(|result| result.free)
            .then(|| FREE_NOTICE.into());
        PingReport {
            models: self.results,
            notice,
        }
    }

    async fn execute(
        mut self,
        client: &OpenRouterClient,
        config: &SquadConfig,
        store: &Store,
    ) -> Result<Outcome, RoomError> {
        let result = self.send(client, config, store).await;
        let run = self.budget_id();
        let job = self.id.clone();
        store.call(move |db| abandon_job(db, &run, &job).map_err(rejected))?;
        match result? {
            Some(reason) => self.requote(store, reason),
            None => Ok(Outcome::Complete(self.report())),
        }
    }

    async fn send(
        &mut self,
        client: &OpenRouterClient,
        config: &SquadConfig,
        store: &Store,
    ) -> Result<Option<Refusal>, RoomError> {
        let cache = open_ping_cache(config)?;
        let endpoint = cache_scope(config);
        let owner = AdmissionOwner::new(store.clone(), self.policy.clone());
        while let Some((model, call)) = self.calls.pop_first() {
            let id = self.budget_id();
            let policy = self.policy.clone();
            let invocation = call.clone();
            let permit = store.call(move |db| {
                let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let mut run = RunBudget::resume_in(&tx, &id).map_err(rejected)?;
                let permit = match decide_admission_in(
                    &tx,
                    &mut run,
                    AdmissionRequest::Invocation(invocation),
                    &policy,
                    None,
                ) {
                    AdmissionDecision::Run(permit) => permit,
                    AdmissionDecision::Refuse(reason) => return Ok(Err(reason)),
                    AdmissionDecision::NeedsApproval { .. } => {
                        return Ok(Err(Refusal::ApprovalRequired));
                    }
                };
                tx.commit()?;
                Ok(Ok(permit))
            })?;
            let permit = match permit {
                Ok(permit) => permit,
                Err(reason) => {
                    self.calls.insert(model, call);
                    return Ok(Some(reason));
                }
            };
            let started = Instant::now();
            let response = permit
                .start_nonstreaming(
                    &owner,
                    client,
                    tokio_util::sync::CancellationToken::new(),
                    Duration::from_secs(config.ping.timeout_seconds),
                )
                .await;
            let response = match response {
                Err(ProviderStartError::Admission(reason)) => {
                    self.calls.insert(model, call);
                    return Ok(Some(reason));
                }
                Err(ProviderStartError::AdmissionReview { .. }) => {
                    self.calls.insert(model, call);
                    return Ok(Some(Refusal::ApprovalRequired));
                }
                Err(ProviderStartError::Transport(error)) => Err(error),
                Ok(response) => Ok(response),
            };
            let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let visible = response
                .as_ref()
                .ok()
                .and_then(visible_content)
                .map(|content| config.openrouter_api_key.redact(content));
            if let Some(content) = &visible {
                cache.save(&endpoint, &model, chrono::Utc::now().timestamp(), content)?;
            }
            for result in self
                .results
                .iter_mut()
                .filter(|result| result.model == model)
            {
                result.latency_ms = latency_ms;
                result.ok = visible.is_some();
                result.response = visible.clone();
                result.detail = match &response {
                    Ok(_) if result.ok => format!("ok ({latency_ms} ms)"),
                    Ok(_) => "bad response (empty answer); retry or choose another model".into(),
                    Err(error) => reason(error),
                };
            }
        }
        Ok(None)
    }
}
