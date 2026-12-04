//! Writable owner retained by lazy provider operations through their final send.
use super::super::lifecycle;
use super::*;
use futures::Stream;
use serde_json::Value;
use squad_agents::openrouter::{
    EventStream, OpenRouterClient, ProviderAdmission, StreamEvent, TransportError, Usage,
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
    store: Store,
    policy: Arc<Mutex<AdmissionPolicy>>,
    cleanup: Arc<Cleanup>,
}
enum CleanupJob {
    Scope(ScopeGuard),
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
                    CleanupJob::Scope(guard) => {
                        let _ = guard.finish(false);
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
fn refused(reason: Refusal, receipt_id: Option<String>) -> TransportError {
    TransportError::AdmissionRefused {
        message: reason.message().into(),
        receipt_id,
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
            policy: Arc::new(Mutex::new(policy)),
            cleanup: Arc::new(Cleanup::new()),
        }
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
    fn prepare(
        &self,
        mut permit: RunPermit,
    ) -> Result<(DispatchContract, Arc<SendGate>, ScopeGuard), Refusal> {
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
        };
        Ok((contract, gate, guard))
    }
    pub fn stream(
        &self,
        permit: RunPermit,
        client: &OpenRouterClient,
        cancel: CancellationToken,
    ) -> EventStream {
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
        let request = match contract.into_stream_request() {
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
        let inner = client
            .clone()
            .with_price_limits(limits)
            .with_admission_gate(gate)
            .stream(request, cancel);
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
                guard.finish(true).map_err(ProviderStartError::Transport)?;
                Err(error.into())
            }
        }
    }
}

#[derive(Default)]
struct Observation {
    sending: bool,
    finished: bool,
    provider_id: Option<String>,
    usage: Option<Usage>,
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
            return Err(refused(Refusal::InvalidQuote, None));
        }
        let policy = policy_copy(
            &self
                .owner
                .policy
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        let id = self.id.clone();
        let expected = self.expected.clone();
        let binding = self.binding.clone();
        let decision = self
            .owner
            .store
            .call(move |db| Ok(send_gate(db, &id, &expected, &policy, binding.as_deref())))
            .map_err(|_| refused(Refusal::InvalidDailyState, None))?
            .map_err(|reason| refused(reason, None))?;
        match decision {
            GateDecision::Allowed => {
                status.sending = true;
                Ok(())
            }
            GateDecision::Refused { reason, receipt_id } => Err(refused(reason, receipt_id)),
        }
    }
}
struct ScopeGuard {
    store: Store,
    id: String,
    status: Arc<Mutex<Observation>>,
    cleanup: Option<Arc<Cleanup>>,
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
        let receipt = if terminal {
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
        let result = self.store.call(move |db| {
            Ok(if !sending {
                lifecycle::abandon_prepared(db, &id).map(|_| ())
            } else if let Some(receipt) = receipt {
                lifecycle::settle(db, &id, &receipt).map(|_| ())
            } else {
                lifecycle::mark_unknown(db, &id, provider_id.as_deref())
            })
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
                    StreamEvent::Complete { attempt } => {
                        this.ended = true;
                        if let Err(error) = this.guard.finish(true) {
                            return Poll::Ready(Some(StreamEvent::AttemptFailed {
                                attempt: *attempt,
                                error,
                            }));
                        }
                    }
                    StreamEvent::AttemptFailed { attempt, .. } => {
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
