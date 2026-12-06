//! Writable owner retained by lazy provider operations through their final send.
use super::super::lifecycle;
use super::*;
use futures::Stream;
use serde_json::Value;
use squad_agents::openrouter::{
    EventStream, HttpRejectionProof, OpenRouterClient, ProviderAdmission, StreamEvent,
    TransportError, Usage,
};
use squad_protocol::ExecutionGrant;
use squad_store::Store;
use std::pin::Pin;
use std::sync::{Arc, Mutex, mpsc};
use std::task::{Context, Poll};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// An operation retains this writable owner instead of borrowing a connection
/// while returning a lazy stream. Policy changes affect the next actual send.
#[derive(Clone)]
pub struct AdmissionOwner {
    pub(super) store: Store,
    pub(super) contest_threshold_usd: Option<f64>,
    policy: Arc<Mutex<AdmissionPolicy>>,
    cleanup: Arc<Cleanup>,
    billing_day: Option<Arc<dyn Fn() -> String + Send + Sync>>,
}
enum CleanupJob {
    Scope(ScopeGuard),
    Native {
        store: Store,
        grant: Box<ExecutionGrant>,
        failed: bool,
    },
    Job {
        store: Store,
        run: String,
        job: String,
        fingerprint: String,
    },
    Barrier(mpsc::SyncSender<()>),
}
struct Cleanup {
    sender: mpsc::Sender<CleanupJob>,
}
impl Cleanup {
    fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(job) = receiver.recv() {
                match job {
                    CleanupJob::Native {store,grant,failed}=> {
                        if let Err(error)=store.call(move|db| {
                            let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                            squad_store::accounting::abandon_generation(&tx,&grant,chrono::Utc::now())?;
                            if failed {tx.execute("UPDATE attempts SET outcome='failed' WHERE work_id=? AND attempt=? AND unresolved=0 AND settled_cost_micros IS NULL",params![grant.work.work_id.to_string(),grant.work.attempt])?;}
                            tx.commit()?;Ok(())
                        }) {*store.errors().lock().unwrap_or_else(std::sync::PoisonError::into_inner)=Some(format!("Native generation cleanup failed: {error}"));}
                    }
                    CleanupJob::Scope(guard) => {
                        let _ = guard.finish(false);
                    }
                    CleanupJob::Job { store, run, job, fingerprint } => {
                        if let Err(error) = store.call(move |db| {
                            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                            let current: Option<String> = tx.query_row("SELECT fingerprint FROM admission_jobs WHERE run_id=? AND job_id=?", params![run,job], |r| r.get(0)).optional()?;
                            if current.as_deref() == Some(&fingerprint) {
                                lifecycle::abandon_job_in(&tx, &run, &job).map_err(|_| squad_store::StoreError::Unavailable)?;
                            }
                            tx.commit()?;
                            Ok(())
                        }) {
                            *store
                                .errors()
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                                Some(format!("Admission job cleanup failed: {error}"));
                        }
                    }
                    CleanupJob::Barrier(done) => {
                        let _ = done.send(());
                    }
                }
            }
        });
        Self { sender }
    }
}
fn policy_copy(p: &AdmissionPolicy) -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: p.daily_limit_micros,
        confirmation_threshold_micros: p.confirmation_threshold_micros,
        force_review: p.force_review,
    }
}
pub(super) fn refused(reason: Refusal, receipt_id: Option<String>) -> TransportError {
    let message = reason.message().into();
    match reason {
        Refusal::ContestApprovalExceeded => TransportError::ContestApprovalExceeded { message },
        _ => TransportError::AdmissionRefused {
            code: reason.public_code(),
            message,
            receipt_id,
        },
    }
}
fn accounting_failed() -> TransportError {
    TransportError::AccountingFailed {
        message: "The request may have started, but its billing evidence could not be saved. Reconcile its receipt (recommended), count its reserved maximum, or stop.".into(),
    }
}
impl AdmissionOwner {
    pub fn new(store: Store, policy: AdmissionPolicy) -> Self {
        Self {
            store,
            contest_threshold_usd: None,
            policy: Arc::new(Mutex::new(policy)),
            cleanup: Arc::new(Cleanup::new()),
            billing_day: None,
        }
    }
    pub(crate) fn with_billing_day(
        mut self,
        day: impl Fn() -> String + Send + Sync + 'static,
    ) -> Self {
        self.billing_day = Some(Arc::new(day));
        self
    }
    /// Wait until already-enqueued drop cleanup finishes. Call only outside a
    /// Store writer operation, after its transaction has committed or rolled back.
    pub fn flush_cleanup(&self) -> Result<(), Refusal> {
        let (sender, receiver) = mpsc::sync_channel(0);
        self.cleanup
            .sender
            .send(CleanupJob::Barrier(sender))
            .map_err(|_| Refusal::InvalidDailyState)?;
        receiver.recv().map_err(|_| Refusal::InvalidDailyState)
    }
    pub fn set_policy(&self, policy: AdmissionPolicy) {
        *self
            .policy
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = policy;
    }
    pub(super) fn policy_snapshot(&self) -> AdmissionPolicy {
        policy_copy(
            &self
                .policy
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }
    pub(super) fn release_native_outcome_later(&self, grant: ExecutionGrant, failed: bool) {
        if self
            .cleanup
            .sender
            .send(CleanupJob::Native {
                store: self.store.clone(),
                grant: Box::new(grant),
                failed,
            })
            .is_err()
        {
            *self.store.errors().lock().unwrap_or_else(std::sync::PoisonError::into_inner)=Some("Native generation cleanup is unavailable. [r] Reopen for recovery (recommended); [b] Reconcile billing; [Esc] Stop.".into());
        }
    }
    pub(super) fn release_job_later(&self, run: String, job: String, fingerprint: String) {
        if self
            .cleanup
            .sender
            .send(CleanupJob::Job {
                store: self.store.clone(),
                run,
                job,
                fingerprint,
            })
            .is_err()
        {
            *self.store.errors().lock().unwrap_or_else(std::sync::PoisonError::into_inner)=Some("Admission job cleanup is unavailable. Reopen for recovery, reconcile billing, or stop.".into());
        }
    }
    fn prepare(
        &self,
        mut permit: RunPermit,
    ) -> Result<(DispatchContract, Arc<SendGate>, ScopeGuard), Refusal> {
        let native = permit.native.is_some();
        let contract = *permit.contract.take().ok_or(Refusal::InvalidQuote)?;
        let status = Arc::new(Mutex::new(Observation::default()));
        let gate = Arc::new(SendGate {
            owner: self.clone(),
            id: permit.id.clone(),
            expected: Arc::new(contract.clone()),
            binding: permit.binding.take().map(|grant| Arc::new(*grant)),
            status: status.clone(),
        });
        let guard = ScopeGuard {
            store: self.store.clone(),
            id: permit.id,
            status,
            cleanup: Some(self.cleanup.clone()),
            native,
            // A zero-priced wire cannot be billed, native or not: a complete 429
            // with provider prose (setup scan seats on free models) is no charge.
            free_native: contract.catalog_priced_free(),
        };
        Ok((contract, gate, guard))
    }
    pub fn stream(
        &self,
        permit: RunPermit,
        client: &OpenRouterClient,
        cancel: CancellationToken,
    ) -> EventStream {
        self.stream_owned(permit, client, cancel, None)
    }
    pub(super) fn stream_with_native_pacing(
        &self,
        permit: RunPermit,
        client: &OpenRouterClient,
        cancel: CancellationToken,
        pacing: NativeStreamPacing,
    ) -> EventStream {
        self.stream_owned(permit, client, cancel, Some(pacing))
    }
    fn stream_owned(
        &self,
        permit: RunPermit,
        client: &OpenRouterClient,
        cancel: CancellationToken,
        pacing: Option<NativeStreamPacing>,
    ) -> EventStream {
        let deadline = permit
            .native
            .as_ref()
            .and_then(|grant| grant.deadline)
            .map(|until| {
                tokio::time::Instant::now()
                    + until
                        .signed_duration_since(chrono::Utc::now())
                        .to_std()
                        .unwrap_or_default()
            });
        let (contract, gate, guard) = match self.prepare(permit) {
            Ok(parts) => parts,
            Err(reason) => {
                return Box::pin(futures::stream::once(async move {
                    StreamEvent::AttemptFailed {
                        attempt: 0,
                        error: refused(reason, None),
                    }
                }));
            }
        };
        let limits = BTreeMap::from([(
            contract.model().to_owned(),
            contract.price_ceiling().clone(),
        )]);
        let request = match contract.into_prepared_stream() {
            Ok(request) => request,
            Err(reason) => {
                return Box::pin(futures::stream::once(async move {
                    drop(guard);
                    StreamEvent::AttemptFailed {
                        attempt: 0,
                        error: refused(reason, None),
                    }
                }));
            }
        };
        let client = client
            .clone()
            .with_price_limits(limits)
            .with_admission_gate(gate);
        let inner = if let Some(pacing) = pacing {
            client.stream_prepared_with_pacing(
                request,
                cancel,
                Some(pacing.deadline),
                pacing.strict_deadline,
                pacing.wait_credit_ms,
                pacing.send_ordinal,
            )
        } else {
            client.stream_prepared_until(request, cancel, deadline)
        };
        Box::pin(ObservedStream {
            inner,
            guard,
            ended: false,
        })
    }
    pub async fn probe(
        &self,
        permit: RunPermit,
        client: &OpenRouterClient,
        cancel: CancellationToken,
        timeout: Duration,
    ) -> Result<Value, ProviderStartError> {
        let (contract, gate, guard) = self.prepare(permit)?;
        let limits = BTreeMap::from([(
            contract.model().to_owned(),
            contract.price_ceiling().clone(),
        )]);
        let request = contract.into_nonstream_request()?;
        let reply = client
            .clone()
            .with_price_limits(limits)
            .with_admission_gate(gate)
            .probe(&request, &cancel, timeout)
            .await;
        match reply {
            Ok(value) => {
                if let Some(id) = value.get("id").and_then(Value::as_str) {
                    guard.observe_id(id)?;
                }
                if let Some(raw) = value.get("usage").filter(|v| !v.is_null()) {
                    match serde_json::from_value::<Usage>(raw.clone()) {
                        Ok(usage) => guard.observe_usage(&usage),
                        Err(_) => return Err(TransportError::MalformedEvent.into()),
                    }
                }
                guard.finish(true).map_err(ProviderStartError::Transport)?;
                Ok(value)
            }
            Err(error) => {
                let refusal = guard
                    .status
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .admission_refusal;
                guard.observe_error(&error);
                guard.finish(true).map_err(ProviderStartError::Transport)?;
                if let TransportError::AdmissionRefused {
                    receipt_id: Some(receipt_id),
                    ..
                } = error
                {
                    return Err(ProviderStartError::AdmissionReview { receipt_id });
                }
                Err(refusal.map_or_else(|| error.into(), ProviderStartError::Admission))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct NativeStreamPacing {
    pub(super) deadline: tokio::time::Instant,
    pub(super) strict_deadline: Option<tokio::time::Instant>,
    pub(super) wait_credit_ms: u64,
    pub(super) send_ordinal: u32,
}
#[derive(Default)]
struct Observation {
    sending: bool,
    finished: bool,
    provider_id: Option<String>,
    usage: Option<Usage>,
    http_proof: Option<HttpRejectionProof>,
    last_error: Option<TransportError>,
    retry_not_before_ms: Option<i64>,
    admission_refusal: Option<Refusal>,
}
struct SendGate {
    owner: AdmissionOwner,
    id: String,
    expected: Arc<DispatchContract>,
    binding: Option<Arc<ExecutionGrant>>,
    status: Arc<Mutex<Observation>>,
}
impl ProviderAdmission for SendGate {
    fn request_not_sent(&self) -> Result<(), TransportError> {
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !status.sending
            || status.finished
            || status.provider_id.is_some()
            || status.usage.is_some()
        {
            return Err(accounting_failed());
        }
        let id = self.id.clone();
        self.owner
            .store
            .call(move |db| Ok(lifecycle::abandon_proven_unsent(db, &id)))
            .map_err(|_| accounting_failed())?
            .map_err(|_| accounting_failed())?;
        status.sending = false;
        status.finished = true;
        Ok(())
    }
    fn before_send(&self, body: &Value) -> Result<(), TransportError> {
        if body != self.expected.request_body() {
            return Err(refused(Refusal::InvalidQuote, None));
        }
        self.check()
    }
    fn observe_http_rejection(&self, proof: &HttpRejectionProof) -> Result<(), TransportError> {
        self.status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .http_proof = Some(proof.clone());
        self.observe_response(proof.body())
    }
    fn observe_response(&self, body: &Value) -> Result<(), TransportError> {
        if let Some(id) = body.get("id").and_then(Value::as_str) {
            persist_id(&self.owner.store, &self.id, &self.status, id)?;
        }
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(value) = body.get("usage").filter(|v| !v.is_null()) {
            let usage = serde_json::from_value::<Usage>(value.clone())
                .map_err(|_| TransportError::MalformedEvent)?;
            status.usage = Some(usage);
        }
        Ok(())
    }
}
impl SendGate {
    fn check(&self) -> Result<(), TransportError> {
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if status.sending || status.finished {
            status.admission_refusal = Some(Refusal::InvalidQuote);
            return Err(refused(Refusal::InvalidQuote, None));
        }
        let policy = self.owner.policy.clone();
        let id = self.id.clone();
        let expected = self.expected.clone();
        let binding = self.binding.clone();
        let billing_day = self.owner.billing_day.clone();
        let decision = self
            .owner
            .store
            .call(move |db| {
                // Read after this job reaches the writer, and retain the policy
                // lock through the sent-state commit. A settings change then
                // orders before or after this actual admission, never inside it.
                let policy = policy
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(billing_day) = billing_day {
                    return Ok(send_gate_on_day(
                        db,
                        &id,
                        &expected,
                        &policy,
                        binding.as_deref(),
                        &billing_day(),
                    ));
                }
                Ok(send_gate(db, &id, &expected, &policy, binding.as_deref()))
            })
            .unwrap_or(Err(Refusal::InvalidDailyState));
        let decision = match decision {
            Ok(decision) => decision,
            Err(reason) => {
                status.admission_refusal = Some(reason);
                return Err(refused(reason, None));
            }
        };
        match decision {
            GateDecision::Allowed => {
                status.sending = true;
                Ok(())
            }
            GateDecision::Refused { reason, receipt_id } => {
                status.admission_refusal = Some(reason);
                Err(refused(reason, receipt_id))
            }
        }
    }
}
struct ScopeGuard {
    store: Store,
    id: String,
    status: Arc<Mutex<Observation>>,
    cleanup: Option<Arc<Cleanup>>,
    native: bool,
    free_native: bool,
}
fn persist_id(
    store: &Store,
    start_id: &str,
    observation: &Mutex<Observation>,
    id: &str,
) -> Result<(), TransportError> {
    if id.is_empty() {
        return Ok(());
    }
    let mut status = observation
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(saved) = &status.provider_id {
        return if saved == id {
            Ok(())
        } else {
            Err(accounting_failed())
        };
    }
    // Keep the identity in memory too, so a subsequent cancellation can persist
    // it through the ordinary unknown-outcome path if this write is interrupted.
    status.provider_id = Some(id.to_owned());
    let start_id = start_id.to_owned();
    let id = id.to_owned();
    store
        .call(move |db| Ok(lifecycle::record_provider_id(db, &start_id, &id)))
        .map_err(|_| accounting_failed())?
        .map_err(|_| accounting_failed())
}
impl ScopeGuard {
    fn observe_id(&self, id: &str) -> Result<(), TransportError> {
        persist_id(&self.store, &self.id, &self.status, id)
    }
    fn observe_error(&self, error: &TransportError) {
        self.status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .last_error = Some(error.clone());
    }
    fn observe_retry_delay(&self, delay: std::time::Duration) {
        let delay_ms = delay.as_nanos().div_ceil(1_000_000);
        // An unrepresentable cooldown must still block future sends. Round
        // the wall-clock anchor up to avoid shortening a sub-ms remainder.
        let until = chrono::Utc::now()
            .timestamp_millis()
            .saturating_add(1)
            .saturating_add(i64::try_from(delay_ms).unwrap_or(i64::MAX));
        self.status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retry_not_before_ms = Some(until);
    }
    fn observe_usage(&self, usage: &Usage) {
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Keep a real reported cost if a later counters-only frame omits it.
        let mut next = usage.clone();
        if next.cost.is_none() {
            next.cost = status.usage.as_ref().and_then(|u| u.cost);
        }
        status.usage = Some(next);
    }
    fn finish(&self, terminal: bool) -> Result<(), TransportError> {
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if status.finished {
            return Ok(());
        }
        let id = self.id.clone();
        let provider_id = status.provider_id.clone();
        let sending = status.sending;
        let receipt = if terminal
            && status
                .http_proof
                .as_ref()
                .is_none_or(HttpRejectionProof::has_complete_envelope)
        {
            status
                .usage
                .as_ref()
                .map(|usage| lifecycle::ProviderReceipt::from_usage(provider_id.as_deref(), usage))
                .transpose()
                .map_err(|_| accounting_failed())?
                .flatten()
        } else {
            None
        };
        let last_error = status.last_error.clone();
        let proof = status.http_proof.clone();
        let observed_usage = status.usage.is_some();
        let proved_no_charge =
            receipt.is_some() && status.usage.as_ref().and_then(|usage| usage.cost) == Some(0.0);
        let retry_not_before_ms = status.retry_not_before_ms;
        let definite_failure = terminal
            && last_error.as_ref().is_some_and(|error| {
                if let Some(proof) = &proof {
                    return (400..600).contains(&proof.status())
                        && proof.body_received()
                        && (!proof.may_be_gateway_failure()
                            || proved_no_charge
                            || (receipt.is_some()
                                && provider_id.as_ref().is_some_and(|id| !id.trim().is_empty())));
                }
                // A body error on an accepted response cannot establish a
                // definite failure without a durable provider generation ID.
                provider_id.is_some()
                    && matches!(
                        error,
                        TransportError::Failure { .. }
                            | TransportError::EmptyResponse(_)
                            | TransportError::Network
                            | TransportError::Disconnected
                            | TransportError::MalformedEvent
                            | TransportError::IdleTimeout
                            | TransportError::FirstTokenTimeout { .. }
                            | TransportError::Deadline
                    )
            });
        let native = self.native;
        let free_native = self.free_native;
        let result = self.store.call(move |db| {
            let operation = || -> Result<(), Refusal> {
                let tx = db
                    .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                    .map_err(|_| Refusal::InvalidDailyState)?;
                let mut native_zero_429=false;
                if !sending {
                    lifecycle::abandon_prepared_in(&tx, &id)?;
                } else {
                    if native && terminal && last_error.is_some() {
                        use squad_store::accounting::NativeFailureOutcome;
                        let outcome = if definite_failure {
                            NativeFailureOutcome::Definite
                        } else {
                            NativeFailureOutcome::Unconfirmed
                        };
                        squad_store::accounting::record_native_failure(&tx, &id, outcome)
                            .map_err(|_| Refusal::InvalidDailyState)?;
                    }
                    if let Some(receipt) = receipt.as_ref() {
                        lifecycle::settle_in(&tx, &id, receipt)?;
                    }
                    if let Some(error) = last_error {
                        let rejection = lifecycle::record_http_rejection_in(
                            &tx,
                            &id,
                            &error,
                            observed_usage,
                            proof.as_ref(),
                            free_native,
                        )?;
                        native_zero_429=rejection.retry_safe && error.http_status()==Some(429) && !observed_usage && provider_id.is_none() && receipt.is_none() && proof.as_ref().is_some_and(|p|p.is_complete() && p.status()==429);
                        if !rejection.retry_safe && receipt.is_none() {
                            lifecycle::mark_unknown_in(&tx, &id, provider_id.as_deref())?;
                        }
                    } else if receipt.is_none() {
                        lifecycle::mark_unknown_in(&tx, &id, provider_id.as_deref())?;
                    }
                }
                if native && sending {
                    if native_zero_429 {tx.execute("UPDATE admission_starts SET generation_no_charge=1 WHERE start_id=? AND state='settled' AND settled_cost_micros=0 AND estimated=0",[&id]).map_err(|_|Refusal::InvalidDailyState)?;}
                    let definite_http_rejection =
                        definite_failure && proof.as_ref().is_some_and(|p| p.body_received());
                    if (native_zero_429 || definite_http_rejection)
                        && let Some(until) = retry_not_before_ms
                    {
                        squad_store::accounting::save_native_retry_not_before(&tx, &id, until)
                            .map_err(|_| Refusal::InvalidDailyState)?;
                    }
                    checkpoint("native_send.no_charge");
                    squad_store::accounting::finish_generation_send(&tx,&id,native_zero_429).map_err(|_|Refusal::InvalidDailyState)?;
                }
                tx.commit().map_err(|_| Refusal::InvalidDailyState)?;
                Ok(())
            };
            Ok(operation())
        });
        status.finished = true;
        let outcome = match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(reason)) => Err(if sending {
                accounting_failed()
            } else {
                refused(reason, None)
            }),
            Err(_) => Err(if sending {
                accounting_failed()
            } else {
                refused(Refusal::InvalidDailyState, None)
            }),
        };
        if let Err(error) = &outcome {
            *self
                .store
                .errors()
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error.to_string());
        }
        if !sending && status.admission_refusal.is_some() {
            // The gate's refusal is authoritative. Cleanup has its own storage diagnostic.
            return Ok(());
        }
        outcome
    }
}
impl Drop for ScopeGuard {
    fn drop(&mut self) {
        if self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .finished
        {
            return;
        }
        if let Some(cleanup) = self.cleanup.take() {
            let guard = ScopeGuard {
                store: self.store.clone(),
                id: self.id.clone(),
                status: self.status.clone(),
                cleanup: None,
                native: self.native,
                free_native: self.free_native,
            };
            if cleanup.sender.send(CleanupJob::Scope(guard)).is_err() {
                *self.store.errors().lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some("Admission drop cleanup is unavailable. Reopen for recovery, reconcile billing, or stop.".into());
            }
        }
    }
}
struct ObservedStream {
    inner: EventStream,
    guard: ScopeGuard,
    ended: bool,
}
impl Stream for ObservedStream {
    type Item = StreamEvent;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.ended {
            return Poll::Ready(None);
        }
        match this.inner.as_mut().poll_next(cx) {
            Poll::Ready(Some(event)) => {
                match &event {
                    StreamEvent::Metadata {
                        generation_id: Some(id),
                        ..
                    } => {
                        if let Err(error) = this.guard.observe_id(id) {
                            let _ = this.guard.finish(false);
                            this.ended = true;
                            return Poll::Ready(Some(StreamEvent::AttemptFailed {
                                attempt: 1,
                                error,
                            }));
                        }
                    }
                    StreamEvent::Usage { usage, .. } => this.guard.observe_usage(usage),
                    StreamEvent::RetryAfter { delay } if this.guard.native => {
                        this.guard.observe_retry_delay(*delay);
                    }
                    StreamEvent::Complete { attempt } => {
                        this.ended = true;
                        if let Err(error) = this.guard.finish(true) {
                            return Poll::Ready(Some(StreamEvent::AttemptFailed {
                                attempt: *attempt,
                                error,
                            }));
                        }
                    }
                    StreamEvent::AttemptFailed { attempt, error } => {
                        this.guard.observe_error(error);
                        if let Err(error) = this.guard.finish(true) {
                            this.ended = true;
                            return Poll::Ready(Some(StreamEvent::AttemptFailed {
                                attempt: *attempt,
                                error,
                            }));
                        }
                    }
                    _ => (),
                }
                Poll::Ready(Some(event))
            }
            Poll::Ready(None) => {
                this.ended = true;
                match this.guard.finish(true) {
                    Ok(()) => Poll::Ready(None),
                    Err(error) => {
                        Poll::Ready(Some(StreamEvent::AttemptFailed { attempt: 1, error }))
                    }
                }
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

#[cfg(test)]
mod queued_policy_tests {
    use super::*;
    use futures::StreamExt;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn queued_send_observes_policy_lowered_before_actual_writer_admission() {
        let (_temp, store, permit, policy) = super::super::tests::queued_policy_fixture();
        let owner = AdmissionOwner::new(store.clone(), policy);
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("data: {\"id\":\"forbidden-old-policy-send\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.0}}\n\ndata: [DONE]\n\n"))
            .mount(&server).await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let (contract, gate, guard) = owner.prepare(permit).unwrap();
        let retained_gate = gate.clone();
        let limits = BTreeMap::from([(
            contract.model().to_owned(),
            contract.price_ceiling().clone(),
        )]);
        let inner = client
            .with_price_limits(limits)
            .with_admission_gate(gate)
            .stream_prepared(
                contract.into_prepared_stream().unwrap(),
                CancellationToken::new(),
            );
        let observed = ObservedStream {
            inner,
            guard,
            ended: false,
        };
        let (blocked_tx, blocked_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let blocked_store = store.clone();
        let blocker = std::thread::spawn(move || {
            blocked_store.call(move |_| {
                blocked_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok(())
            })
        });
        blocked_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let consumer = tokio::spawn(async move { observed.collect::<Vec<_>>().await });
        // The expected-body clone proves check() prepared its queued write.
        // The old implementation had already captured policy at this point;
        // the corrected implementation reads it inside the blocked writer.
        let until = tokio::time::Instant::now() + Duration::from_secs(5);
        while Arc::strong_count(&retained_gate.expected) < 2 && tokio::time::Instant::now() < until
        {
            tokio::task::yield_now().await;
        }
        let reached_gate = Arc::strong_count(&retained_gate.expected) >= 2;
        owner.set_policy(AdmissionPolicy {
            daily_limit_micros: 0,
            confirmation_threshold_micros: MAX_AMOUNT,
            force_review: false,
        });
        release_tx.send(()).unwrap();
        blocker.join().unwrap().unwrap();
        assert!(
            reached_gate,
            "production send gate must queue behind the blocked writer"
        );
        let events = tokio::time::timeout(Duration::from_secs(5), consumer)
            .await
            .unwrap()
            .unwrap();
        owner.flush_cleanup().unwrap();
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            0,
            "a queued send must use the policy in force when its writer admission runs"
        );
        assert!(events.iter().any(|event| matches!(
            event,
            StreamEvent::AttemptFailed {
                error: TransportError::AdmissionRefused {
                    code: squad_protocol::ErrorCode::DAILY_MAX_REACHED,
                    ..
                },
                ..
            }
        )));
        let retained: (String, i64, i64) = store.call(|db| {
            Ok(db.query_row(
                "SELECT s.state,d.reserved_micros,d.unknown_calls FROM admission_starts s JOIN spend_daily d ON d.day=s.day", [],
                |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
            )?)
        }).unwrap();
        assert_eq!(retained, ("abandoned".into(), 0, 0));
    }
}
