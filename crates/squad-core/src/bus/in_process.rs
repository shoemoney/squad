//! Bounded ingress and nonblocking coalesced wakeups. Durable state is the recovery queue.
use crate::router::{Router, rejected, request_id};
use squad_protocol::*;
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, mpsc, oneshot};
struct RequestIngress {
    request: Request,
    owner: Option<ExecutorKey>,
    options: Option<crate::room::QuestionAdmissionOptions>,
    contest_approval: Option<crate::router::contest_quote::ContestApproval>,
    reply: oneshot::Sender<RequestResult>,
}
type AccountingOperation = Box<
    dyn FnOnce(&squad_store::Store, String, i64) -> squad_store::Result<Vec<CommittedEnvelope>>
        + Send,
>;
enum Ingress {
    Request(Box<RequestIngress>),
    ResumeTournament {
        contest: ContestId,
        plan: PlanId,
        maximum_micros: i64,
        reply: oneshot::Sender<squad_store::Result<()>>,
    },
    Accounting {
        operation: AccountingOperation,
        reply: oneshot::Sender<squad_store::Result<()>>,
    },
}

fn accounting_view(router: &Router) -> (String, i64) {
    (
        router.accounting_day.map_or_else(
            || chrono::Local::now().format("%Y-%m-%d").to_string(),
            |day| day.to_string(),
        ),
        router
            .engine_config
            .as_ref()
            .map_or(router.daily_max, |config| {
                squad_store::accounting::reported_micros(config.budget.daily_max_usd)
                    .unwrap_or(router.daily_max)
            }),
    )
}

/// Read a complete new tail at a fixed head. Existing startup events are not
/// replayed; clear advances the floor without reusing sequence numbers.
fn committed_tail(
    store: &squad_store::Store,
    previous: Option<Cursor>,
    through: Option<Cursor>,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    store.call(move |db| {
        let tx = db.transaction()?;
        let bounds = squad_store::events::boundaries(&tx)?;
        if bounds.high_water.is_none() || bounds.high_water == previous {
            return Ok(Vec::new());
        }
        let from = if bounds
            .replay_floor
            .is_some_and(|floor| previous.is_some_and(|cursor| cursor < floor))
        {
            None
        } else {
            previous
        };
        let head = through.or(bounds.high_water);
        let mut events = squad_store::events::page(&tx, from, usize::MAX)?;
        events.retain(|event| head.is_some_and(|head| event.commit.seq <= head));
        tx.commit()?;
        Ok(events)
    })
}

/// Forward newly committed groups in sequence, including live alias writes.
/// Direct financial notices acquire a current-day budget before publication.
fn flush_committed(
    router: &Router,
    feed: &broadcast::Sender<FeedItem>,
    after: &mut Option<Cursor>,
) -> squad_store::Result<()> {
    let previous = *after;
    let mut events = committed_tail(&router.store, previous, None)?;
    let (day, max) = accounting_view(router);
    let mut needs_budget = false;
    for event in &events {
        match &event.content {
            EnvelopePayload::SystemNotice(notice) if billing::is_notice(notice.code.as_str()) => {
                needs_budget = true
            }
            EnvelopePayload::BudgetState(budget) if budget.day == day => needs_budget = false,
            _ => {}
        }
    }
    if needs_budget {
        let event = EventId::new();
        let outcome = router.store.commit(
            event,
            "live-budget".into(),
            event.to_string(),
            move |tx, group| {
                group.push(
                    tx,
                    crate::router::envelope(
                        event,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::BudgetState(squad_store::accounting::budget(
                            tx, &day, max,
                        )?),
                    ),
                )?;
                Ok(group.accepted(event))
            },
        )?;
        let through = outcome
            .events
            .last()
            .map(|event| event.commit.seq)
            .ok_or(squad_store::StoreError::Unavailable)?;
        // A newer direct commit can arrive after this budget. Defer it to the
        // next flush rather than publishing it ahead of its own fresh balance.
        events = committed_tail(&router.store, previous, Some(through))?;
    }
    for event in events {
        let cursor = event.commit.seq;
        super::diagnostics::commit(&event);
        let _ = feed.send(FeedItem::Committed(event));
        *after = Some(cursor);
    }
    Ok(())
}

type Mailboxes = Arc<Mutex<Vec<(ExecutorKey, mpsc::Sender<Wakeup>)>>>;
#[derive(Clone)]
pub struct InProcessBus {
    ingress: mpsc::Sender<Ingress>,
    feed: broadcast::Sender<FeedItem>,
    mailboxes: Mailboxes,
    accounting_day: Option<chrono::NaiveDate>,
}
impl InProcessBus {
    pub(crate) fn accounting_day_override(&self) -> Option<chrono::NaiveDate> {
        self.accounting_day
    }

    pub fn start(mut router: Router) -> squad_store::Result<Self> {
        let unavailable = |error: std::io::Error| {
            squad_store::StoreError::DomainOwned(
                ErrorCode::UNAVAILABLE,
                format!("Cannot start the room router: {error}"),
            )
        };
        // Existing startup notices belong to snapshot/replay. This live stream
        // starts at the durable head before any request can be accepted.
        let mut high_water = router
            .store
            .call(|db| Ok(squad_store::events::boundaries(db)?.high_water))?;
        let timer = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .map_err(unavailable)?;
        let (sender, mut receiver) = mpsc::channel::<Ingress>(constants::INGRESS_CAPACITY);
        let (feed, _) = broadcast::channel(constants::FEED_CAPACITY);
        let mailboxes: Mailboxes = Arc::new(Mutex::new(Vec::new()));
        let bus = Self {
            ingress: sender,
            feed: feed.clone(),
            mailboxes: mailboxes.clone(),
            accounting_day: router.accounting_day,
        };
        std::thread::Builder::new()
            .name("squad-router".into())
            .spawn(move || {
                let mut last_billing_scan = None;
                loop {
                    if let Err(error) = flush_committed(&router, &feed, &mut high_water) {
                        tracing::warn!(?error, "Live durable event forwarding failed");
                    }
                    if last_billing_scan.is_none_or(|last: std::time::Instant| {
                        last.elapsed() >= std::time::Duration::from_secs(5)
                    }) {
                        last_billing_scan = Some(std::time::Instant::now());
                        let (day, max) = accounting_view(&router);
                        match crate::runtime::accounting::finalize_lost_ids(
                            &router.store,
                            chrono::Utc::now(),
                            day,
                            max,
                        ) {
                            Ok(_) => {
                                if let Err(error) = flush_committed(&router, &feed, &mut high_water)
                                {
                                    tracing::warn!(?error, "Billing event forwarding failed");
                                }
                            }
                            Err(error) => {
                                tracing::warn!(?error, "Lost request ID finalization failed")
                            }
                        }
                    }
                    let ingress = match timer.block_on(async {
                        tokio::time::timeout(std::time::Duration::from_secs(1), receiver.recv())
                            .await
                    }) {
                        Ok(Some(ingress)) => ingress,
                        Ok(None) => break,
                        Err(_) => {
                            match router.drive_contests() {
                                Ok(outcomes) => {
                                    let mut changed = false;
                                    for outcome in outcomes {
                                        changed |= !outcome.events.is_empty();
                                    }
                                    if let Err(error) =
                                        flush_committed(&router, &feed, &mut high_water)
                                    {
                                        tracing::warn!(?error, "Contest event forwarding failed");
                                    }
                                    if changed {
                                        for (_, sender) in mailboxes
                                            .lock()
                                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                                            .iter()
                                        {
                                            let _ = sender.try_send(Wakeup);
                                        }
                                    }
                                }
                                Err(error) => tracing::error!(?error, "contest watchdog failed"),
                            }
                            continue;
                        }
                    };
                    // A direct commit may arrive while waiting for this request.
                    // Publish it before processing a potentially destructive clear.
                    if let Err(error) = flush_committed(&router, &feed, &mut high_water) {
                        tracing::warn!(?error, "Prior event forwarding failed");
                    }
                    let ingress = match ingress {
                        Ingress::Request(ingress) => *ingress,
                        Ingress::ResumeTournament { contest, plan, maximum_micros, reply } => {
                            let active = router.store.call(move |db| {
                                Ok(db.query_row(
                                    "SELECT EXISTS(SELECT 1 FROM contests c
                                     JOIN reservations r ON r.contest_id=c.contest_id AND r.plan_id=c.plan_id
                                     WHERE c.contest_id=?1 AND c.plan_id=?2 AND c.kind='tournament'
                                       AND c.active=1 AND r.reservation_id='plan:' || c.plan_id
                                       AND json_type(c.plan_json,'$.base.settings.remainingBudgetCapMicros')='integer'
                                       AND json_extract(c.plan_json,'$.base.settings.remainingBudgetCapMicros')
                                           BETWEEN 0 AND ?3)",
                                    rusqlite::params![contest.to_string(), plan.to_string(), maximum_micros],
                                    |row| row.get::<_, bool>(0),
                                )?)
                            });
                            let result = active.and_then(|active| match &mut router.engine_scope {
                                Some(scope) if active => {
                                    scope.insert(contest);
                                    Ok(())
                                }
                                _ => Err(squad_store::StoreError::Domain(
                                    ErrorCode::COST_EXCEEDED_APPROVAL,
                                    "The saved Tournament has no active approved reservation.",
                                )),
                            });
                            let _ = reply.send(result);
                            continue;
                        }
                        Ingress::Accounting { operation, reply } => {
                            let (day, max) = accounting_view(&router);
                            let result = operation(&router.store, day, max)
                                .and_then(|_| flush_committed(&router, &feed, &mut high_water));
                            // Publication precedes acknowledgement, just like requests.
                            let _ = reply.send(result);
                            continue;
                        }
                    };
                    let id = request_id(&ingress.request);
                    super::diagnostics::request(id, ingress.owner.as_ref());
                    let ephemeral = match &ingress.request {
                        Request::Internal(InternalRequest::Executor(ExecutorRequest::Delta {
                            delta,
                            ..
                        })) => Some(EnvelopePayload::Delta(delta.clone())),
                        Request::Internal(InternalRequest::Executor(
                            ExecutorRequest::Presence(presence),
                        )) => Some(EnvelopePayload::Presence(presence.clone())),
                        _ => None,
                    };
                    match router.process_with_admission(
                        ingress.request,
                        ingress.owner.clone(),
                        ingress.options,
                        ingress.contest_approval,
                    ) {
                        Ok(outcome) => {
                            let checkpoint = outcome.events.iter().any(|event| {
                                matches!(&event.content, EnvelopePayload::ContestReport(report) if report.is_entry_checkpoint())
                            });
                            let notify = !checkpoint && !outcome.events.is_empty();
                            // The router returns only after COMMIT. Failures cannot reach this path.
                            if let Err(error) = flush_committed(&router, &feed, &mut high_water) {
                                tracing::warn!(?error, "Request event forwarding failed");
                            }
                            if let Some(content) = ephemeral
                                && !checkpoint
                                && matches!(outcome.result, RequestResult::Accepted { .. })
                            {
                                let sender = match ingress.owner {
                                    Some(ExecutorKey::Member(n)) => Actor::Member(n),
                                    _ => Actor::Judge,
                                };
                                let event = crate::router::envelope(
                                    id,
                                    sender,
                                    vec![Recipient::Me],
                                    content,
                                );
                                let item = if matches!(event.content, EnvelopePayload::Delta(_)) {
                                    FeedItem::Delta(event)
                                } else {
                                    FeedItem::Presence(event)
                                };
                                let _ = feed.send(item);
                            }
                            if notify {
                                let boxes = mailboxes
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                for (key, sender) in boxes.iter() {
                                    let result = sender.try_send(Wakeup);
                                    super::diagnostics::mailbox(key, result.is_err());
                                }
                            }
                            // Acknowledgement observes the completed publication and
                            // coalesced wakeups, all of which are nonblocking.
                            let _ = ingress.reply.send(outcome.result.clone());
                        }
                        Err(error) => {
                            let _ = ingress.reply.send(rejected(id, error));
                        }
                    }
                }
            })
            .map_err(unavailable)?;
        Ok(bus)
    }
    pub fn register(&self, key: ExecutorKey) -> mpsc::Receiver<Wakeup> {
        let (sender, receiver) = mpsc::channel(constants::MAILBOX_CAPACITY);
        let mut boxes = self
            .mailboxes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        boxes.retain(|(old, _)| *old != key);
        boxes.push((key, sender));
        receiver
    }
    pub fn executor_submit(&self, key: ExecutorKey) -> Arc<dyn ExecutorSubmit> {
        Arc::new(ScopedSubmit {
            bus: self.clone(),
            owner: key,
        })
    }
    pub(crate) async fn resume_tournament(
        &self,
        contest: ContestId,
        plan: PlanId,
        maximum_micros: i64,
    ) -> squad_store::Result<()> {
        let (reply, received) = oneshot::channel();
        self.ingress
            .send(Ingress::ResumeTournament {
                contest,
                plan,
                maximum_micros,
                reply,
            })
            .await
            .map_err(|_| squad_store::StoreError::Unavailable)?;
        received
            .await
            .map_err(|_| squad_store::StoreError::Unavailable)?
    }

    /// Serialize internal billing mutations with requests and publish only the
    /// committed result. Provider I/O belongs outside this synchronous closure.
    pub(crate) async fn commit_accounting(
        &self,
        operation: impl FnOnce(
            &squad_store::Store,
            String,
            i64,
        ) -> squad_store::Result<Vec<CommittedEnvelope>>
        + Send
        + 'static,
    ) -> squad_store::Result<()> {
        let (reply, receiver) = oneshot::channel();
        self.ingress
            .send(Ingress::Accounting {
                operation: Box::new(operation),
                reply,
            })
            .await
            .map_err(|_| squad_store::StoreError::Unavailable)?;
        receiver
            .await
            .unwrap_or(Err(squad_store::StoreError::Unavailable))
    }

    pub(crate) async fn submit_question(
        &self,
        request: Request,
        options: crate::room::QuestionAdmissionOptions,
    ) -> RequestResult {
        self.submit(request, None, Some(options), None).await
    }

    pub(crate) async fn confirm_contest(
        &self,
        approval: crate::router::contest_quote::ContestApproval,
    ) -> RequestResult {
        self.submit(approval.request().clone(), None, None, Some(approval))
            .await
    }

    async fn submit(
        &self,
        request: Request,
        owner: Option<ExecutorKey>,
        options: Option<crate::room::QuestionAdmissionOptions>,
        contest_approval: Option<crate::router::contest_quote::ContestApproval>,
    ) -> RequestResult {
        let id = request_id(&request);
        let (reply, receiver) = oneshot::channel();
        if self
            .ingress
            .send(Ingress::Request(Box::new(RequestIngress {
                request,
                owner,
                options,
                contest_approval,
                reply,
            })))
            .await
            .is_err()
        {
            return rejected(id, squad_store::StoreError::Unavailable);
        }
        receiver
            .await
            .unwrap_or_else(|_| rejected(id, squad_store::StoreError::Unavailable))
    }
}
impl Bus for InProcessBus {
    fn send(&self, request: Request) -> SubmitFuture<'_> {
        Box::pin(self.submit(request, None, None, None))
    }
    fn subscribe(&self) -> FeedReceiver {
        self.feed.subscribe()
    }
    fn wake_mailbox(&self, key: &ExecutorKey) {
        let boxes = self
            .mailboxes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, sender)) = boxes.iter().find(|(k, _)| k == key) {
            let result = sender.try_send(Wakeup);
            super::diagnostics::mailbox(key, result.is_err());
        }
    }
}
struct ScopedSubmit {
    bus: InProcessBus,
    owner: ExecutorKey,
}
impl ExecutorSubmit for ScopedSubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(self.bus.submit(
            Request::Internal(InternalRequest::Executor(request)),
            Some(self.owner.clone()),
            None,
            None,
        ))
    }
}
