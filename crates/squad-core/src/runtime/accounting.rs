//! Retry delayed provider receipts independently of work cancellation.
use crate::bus::InProcessBus;
use squad_agents::{accounting::AttemptAccounting, openrouter::OpenRouterClient};
use squad_protocol::*;
use squad_store::Store;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

fn unavailable() -> ReaderError {
    ReaderError::StoreUnavailable {
        message: "Billing reconciliation unavailable".into(),
    }
}

fn pending(store: &Store) -> Result<Vec<(u64, UsageRecord)>, ReaderError> {
    // Startup identity probes have a separate persistence owner and may retain
    // an unresolved alias rather than a concrete executable-work identity.
    store
        .call(|db| {
            let mut query = db.prepare(
                "SELECT epoch, json_object(
                    'workId',work_id,'attempt',attempt,'target',target,
                    'contextId',context_id,'providerRequestId',provider_request_id,
                    'model',model,'responseModel',response_model,'day',day,
                    'startedAt',started_at,'endedAt',ended_at,'outcome',outcome,
                    'usage',json(usage_json),'estimatedCostUsd',estimated_cost_usd,
                    'debateId',debate_id,'caseId',case_id,'contestId',contest_id)
                 FROM attempts a
                 WHERE reported_cost_micros IS NULL AND (unresolved=1 OR settled_cost_micros IS NOT NULL) AND provider_request_id IS NOT NULL
                   AND a.context_id <> ('probe:' || a.target)
                   AND (ended_at IS NOT NULL OR NOT EXISTS (
                       SELECT 1 FROM work w WHERE w.work_id=a.work_id
                       AND w.attempt=a.attempt AND w.epoch=a.epoch
                       AND w.status='running' AND w.epoch=(SELECT epoch FROM room_meta) AND julianday(w.lease_until)>julianday(?1) AND (w.execution_deadline IS NULL OR julianday(w.execution_deadline)>julianday(?1))))
                 ORDER BY a.rowid",
            )?;
            let rows = query
                .query_map([chrono::Utc::now().to_rfc3339()], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows
                .into_iter()
                .filter_map(|(epoch, json)| match serde_json::from_str(&json) {
                    Ok(record) => Some((epoch as u64, record)),
                    Err(e) => {
                        tracing::warn!(error=?e, "Billing reconciliation skipped an unreadable attempt row");
                        None
                    }
                })
                .collect())
        })
        .map_err(|_| unavailable())
}

/// Called by the router thread so accounting notices preserve feed ordering.
pub(crate) fn finalize_lost_ids(
    store: &Store,
    now: DateTime,
    day: String,
    max: i64,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    // Avoid recording empty commits on every five-second reconciliation tick.
    let due = store.call(move |db| squad_store::accounting::has_due_lost_ids(db, now))?;
    if !due {
        return Ok(Vec::new());
    }
    let id = EventId::new();
    let outcome = store.commit(
        id,
        "billing-finalizer".into(),
        id.to_string(),
        move |tx, group| {
            for (work, reserved) in squad_store::accounting::finalize_lost_ids(tx, now)? {
                let contest: Option<String> = tx.query_row(
                    "SELECT MAX(COALESCE(debate_id, contest_id)) FROM attempts WHERE work_id=?",
                    [work.to_string()],
                    |row| row.get(0),
                )?;
                if let Some(contest) = contest {
                    crate::router::stop::release_terminal_plan(
                        tx,
                        contest
                            .parse()
                            .map_err(|_| squad_store::StoreError::Unavailable)?,
                    )?;
                }
                group.push(
                    tx,
                    crate::router::envelope(
                        id,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::SystemNotice(SystemNotice {
                            code: Text::diagnostic(billing::ESTIMATE_NOTICE_CODE),
                            text: Text::diagnostic(billing::estimate_notice_text(work, reserved)),
                            work_id: Some(work),
                            debate_id: None,
                            case_id: None,
                            contest_id: None,
                        }),
                    ),
                )?;
            }
            let budget = squad_store::accounting::budget(tx, &day, max)?;
            group.push(
                tx,
                crate::router::envelope(
                    id,
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::BudgetState(budget),
                ),
            )?;
            Ok(group.accepted(id))
        },
    )?;
    Ok(outcome.events)
}

const RETRY_BASE: Duration = Duration::from_secs(5);
const RETRY_CAP: Duration = Duration::from_secs(300);

struct Retry {
    tries: u32,
    next: tokio::time::Instant,
}

/// Per-attempt exponential backoff capped at five minutes. Estimated charges
/// remain eligible so a delayed real receipt can correct them without reopening.
#[derive(Default)]
pub(super) struct Retries(std::collections::HashMap<(String, u32), Retry>);

impl Retries {
    fn due(&self, key: &(String, u32)) -> bool {
        self.0
            .get(key)
            .is_none_or(|r| tokio::time::Instant::now() >= r.next)
    }
    fn failed(&mut self, key: (String, u32)) {
        let entry = self.0.entry(key).or_insert(Retry {
            tries: 0,
            next: tokio::time::Instant::now(),
        });
        entry.tries = entry.tries.saturating_add(1);
        let delay = RETRY_BASE
            .saturating_mul(1u32 << entry.tries.min(16))
            .min(RETRY_CAP);
        entry.next = tokio::time::Instant::now() + delay;
    }
}

/// Settle one attempt. Returns whether the receipt was resolved and submitted.
async fn reconcile_row(
    bus: &InProcessBus,
    client: &OpenRouterClient,
    cancel: &CancellationToken,
    epoch: u64,
    record: UsageRecord,
) -> Result<bool, ReaderError> {
    let owner = match &record.target {
        Target::Member(nick) => ExecutorKey::Member(nick.clone()),
        Target::Judge => ExecutorKey::Case(record.case_id.ok_or_else(unavailable)?),
    };
    // Accounting authenticates the original attempt/epoch, independently of
    // the current work lease. No conversational work is reopened.
    let mut account = AttemptAccounting::from_record(record, 0, epoch)?;
    let resolved = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Ok(false),
        result = tokio::time::timeout(Duration::from_secs(10), account.reconcile(client)) => {
            matches!(result, Ok(Ok(())))
        }
    };
    if resolved && billing::reported_cost_usd(&account.record).is_some() {
        account.submit(bus.executor_submit(owner).as_ref()).await?;
        return Ok(true);
    }
    Ok(false)
}

/// A bad row or a transient store error never ends the room: it is logged,
/// skipped and retried later with backoff. Only cancellation stops the loop.
pub(super) async fn reconcile_pending(
    store: &Store,
    bus: &InProcessBus,
    client: &OpenRouterClient,
    cancel: &CancellationToken,
    retries: &mut Retries,
) {
    tokio::select! {
        _ = cancel.cancelled() => return,
        result = crate::resolution::reconcile_probes_live(store, client, bus) => {
            if let Err(error) = result { tracing::warn!(%error, "Probe receipt recovery failed"); }
        }
    }
    let rows = match pending(store) {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error=?e, "Billing reconciliation could not read pending attempts");
            return;
        }
    };
    for (epoch, record) in rows {
        if cancel.is_cancelled() {
            return;
        }
        let key = (record.work_id.to_string(), record.attempt);
        if !retries.due(&key) {
            continue;
        }
        match reconcile_row(bus, client, cancel, epoch, record).await {
            Ok(true) => {
                retries.0.remove(&key);
            }
            Ok(false) => {
                if !cancel.is_cancelled() {
                    retries.failed(key);
                }
            }
            Err(e) => {
                tracing::warn!(work_id=%key.0, attempt=key.1, error=?e, "Billing reconciliation skipped an attempt");
                retries.failed(key);
            }
        }
    }
}

pub(super) fn spawn(
    store: Store,
    bus: InProcessBus,
    client: OpenRouterClient,
    cancel: CancellationToken,
) -> tokio::task::JoinHandle<Result<(), ReaderError>> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut retries = Retries::default();
        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return Ok(()),
                _ = interval.tick() => {}
            }
            reconcile_pending(&store, &bus, &client, &cancel, &mut retries).await;
        }
    })
}

/// Workers first persist their final cancellation snapshots; then try available
/// receipts once more. Unknown charges remain durable for the next room open.
pub(super) async fn finish(store: &Store, bus: &InProcessBus, client: &OpenRouterClient) {
    let cancel = CancellationToken::new();
    let _ = tokio::time::timeout(
        Duration::from_secs(2),
        reconcile_pending(store, bus, client, &cancel, &mut Retries::default()),
    )
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    pub(super) fn bus_and_store(dir: &std::path::Path) -> (Store, InProcessBus) {
        let store = Store::open(dir.join("room.sqlite")).unwrap();
        let binding = ExecutorBinding {
            model: Text::new("fixture/model").unwrap(),
            effort: ReasoningEffort::Medium,
        };
        let bindings = BTreeMap::from([
            ("member0".to_string(), binding.clone()),
            ("judge".to_string(), binding),
        ]);
        let bus = InProcessBus::start(
            crate::router::Router::new(
                store.clone(),
                vec![MemberNick::new("member0").unwrap()],
                bindings,
                20_000_000,
            )
            .unwrap()
            .with_accounting_day("2026-12-04".parse().unwrap()),
        )
        .unwrap();
        (store, bus)
    }

    fn insert_unresolved(store: &Store, started: &str, ended: &str) {
        let (s, e) = (started.to_owned(), ended.to_owned());
        store
            .call(move |db| {
                db.execute(
                    "INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,ended_at,outcome,unresolved)
                     VALUES (?1,1,(SELECT epoch FROM room_meta),'member0','ctx-1','gen-1','fixture/model','2026-11-27',?2,?3,'unknown',1)",
                    rusqlite::params![WorkId::new().to_string(), s, e],
                )?;
                Ok(())
            })
            .unwrap();
    }

    #[tokio::test]
    async fn poisoned_row_never_ends_the_reconciler_task() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = bus_and_store(dir.path());
        // ended_at precedes started_at: rebuilding the record fails validation.
        insert_unresolved(
            &store,
            "2026-11-27T10:00:10+00:00",
            "2026-11-27T10:00:00+00:00",
        );
        let client = OpenRouterClient::new("http://127.0.0.1:9/api/v1/", "k").unwrap();
        let cancel = CancellationToken::new();
        let handle = spawn(store, bus, client, cancel.clone());
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!handle.is_finished(), "a bad row must not finish the task");
        cancel.cancel();
        assert!(handle.await.unwrap().is_ok());
    }

    #[tokio::test]
    async fn unresolved_rows_back_off_instead_of_polling_every_tick() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = bus_and_store(dir.path());
        insert_unresolved(
            &store,
            "2026-11-27T10:00:00+00:00",
            "2026-11-27T10:00:10+00:00",
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "k").unwrap();
        let cancel = CancellationToken::new();
        let mut retries = Retries::default();
        for _ in 0..3 {
            reconcile_pending(&store, &bus, &client, &cancel, &mut retries).await;
        }
        let seen = server.received_requests().await.unwrap().len();
        assert!(seen >= 1, "the first pass must try the provider");
        // The two later immediate passes were backed off, so they cost nothing more.
        reconcile_pending(&store, &bus, &client, &cancel, &mut retries).await;
        assert_eq!(server.received_requests().await.unwrap().len(), seen);
    }

    #[tokio::test(start_paused = true)]
    async fn retries_grow_and_continue_after_many_failures() {
        let key = ("w".to_string(), 1);
        let mut retries = Retries::default();
        assert!(retries.due(&key));
        retries.failed(key.clone());
        assert!(!retries.due(&key));
        tokio::time::advance(Duration::from_secs(11)).await;
        assert!(retries.due(&key), "first backoff is 10 s");
        for _ in 0..20 {
            retries.failed(key.clone());
            tokio::time::advance(RETRY_CAP * 2).await;
        }
        assert!(
            retries.due(&key),
            "late receipts remain recoverable after many failures"
        );
    }
}

#[cfg(test)]
mod lost_id_tests {
    use super::*;
    #[tokio::test]
    async fn lost_id_finalization_publishes_estimate_notice_and_survives_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = super::tests::bus_and_store(dir.path());
        let mut feed = bus.subscribe();
        let work = WorkId::new();
        store.call(move |db| {
            db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,unresolved) VALUES (?1,1,1,'member0','lost-id','fixture/model','2026-12-04','2026-12-04T00:00:00Z','2026-12-04T00:00:01Z','failed',1)",[work.to_string()])?;
            squad_store::accounting::reserve(db,"lost-id",Some(work),"2026-12-04",500_000,1_000_000)?;
            db.execute("UPDATE reservations SET attempt=1,unresolved=1 WHERE reservation_id='lost-id'",[])?;
            db.execute("UPDATE spend_daily SET unknown_calls=1 WHERE day='2026-12-04'",[])?;
            Ok(())
        }).unwrap();
        let delivered = tokio::time::timeout(Duration::from_secs(7), feed.recv())
            .await
            .expect("router finalizer must publish within its five-second scan")
            .unwrap();
        let FeedItem::Committed(delivered) = delivered else {
            panic!("durable billing notice");
        };
        let EnvelopePayload::SystemNotice(notice) = delivered.content else {
            panic!("billing notice");
        };
        assert!(
            notice
                .text
                .as_str()
                .contains("estimate, not a provider receipt")
        );
        assert!(notice.text.as_str().contains("No action is required"));
        let FeedItem::Committed(balance) = feed.recv().await.unwrap() else {
            panic!("durable balance");
        };
        let EnvelopePayload::BudgetState(balance) = balance.content else {
            panic!("fresh budget state");
        };
        assert_eq!(balance.day, "2026-12-04");
        assert_eq!(
            (
                balance.unknown_calls,
                balance.reserved_usd,
                balance.spent_usd
            ),
            (0, 0.0, 0.5)
        );
        assert_eq!(balance.limit_usd, 20.0);
        let notices:i64=store.call(|db| Ok(db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='BILLING_CONSERVATIVE_FINALIZATION'",[],|r|r.get(0))?)).unwrap();
        assert_eq!(notices, 1);
        let reopened = Store::open(dir.path().join("room.sqlite")).unwrap();
        let spend = reopened
            .call(|db| squad_store::accounting::daily(db, "2026-12-04"))
            .unwrap();
        assert_eq!(
            (
                spend.spent_micros,
                spend.reserved_micros,
                spend.unknown_calls
            ),
            (500_000, 0, 0)
        );
    }
}

#[cfg(test)]
mod receipt_completion_tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    #[tokio::test]
    async fn known_id_estimate_reopens_for_actual_cost_without_token_counts() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = super::tests::bus_and_store(dir.path());
        let work = WorkId::new();
        store.call(move |db| {
            db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,ended_at,outcome,unresolved) VALUES (?1,1,(SELECT epoch FROM room_meta),'member0','member0','gen-missing','fixture/model','2026-12-04','2026-12-04T00:00:00Z','2026-12-04T00:00:01Z','completed',1)",[work.to_string()])?;
            squad_store::accounting::reserve(db,"missing-receipt",Some(work),"2026-12-04",500_000,20_000_000)?;
            db.execute("UPDATE reservations SET attempt=1,unresolved=1 WHERE reservation_id='missing-receipt'",[])?;
            db.execute("UPDATE spend_daily SET unknown_calls=1 WHERE day='2026-12-04'",[])?;
            Ok(())
        }).unwrap();
        let _events = finalize_lost_ids(
            &store,
            chrono::Utc::now() + chrono::Duration::minutes(6),
            "2026-12-04".into(),
            20_000_000,
        )
        .unwrap();
        let estimates:i64=store.call(|db| Ok(db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='BILLING_CONSERVATIVE_FINALIZATION'",[],|r|r.get(0))?)).unwrap();
        assert_eq!(
            estimates, 1,
            "a known ID with no authoritative receipt must emit one estimate notice"
        );
        let reopened = Store::open(dir.path().join("room.sqlite")).unwrap();
        let rows = pending(&reopened).unwrap();
        assert_eq!(
            rows.len(),
            1,
            "estimated known IDs remain eligible for best-effort receipt lookup"
        );
        assert!(rows[0].1.usage.is_none());
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"data":{"total_cost":25.0}})),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let cancel = CancellationToken::new();
        reconcile_pending(&reopened, &bus, &client, &cancel, &mut Retries::default()).await;
        let spend = reopened
            .call(|db| squad_store::accounting::daily(db, "2026-12-04"))
            .unwrap();
        assert_eq!(
            (
                spend.spent_micros,
                spend.reserved_micros,
                spend.unknown_calls
            ),
            (25_000_000, 0, 0)
        );
        assert!(pending(&reopened).unwrap().is_empty());
        let mut repeated = AttemptAccounting::from_record(rows[0].1.clone(), 0, rows[0].0).unwrap();
        repeated.reconcile(&client).await.unwrap();
        repeated
            .submit(
                bus.executor_submit(ExecutorKey::Member("member0".parse().unwrap()))
                    .as_ref(),
            )
            .await
            .unwrap();
        let notices:i64=reopened.call(|db| Ok(db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='BILLING_CORRECTION_OVER_LIMIT'",[],|r|r.get(0))?)).unwrap();
        assert_eq!(
            notices, 1,
            "cost-only actual receipt emits one durable over-limit correction notice"
        );
    }
}

#[cfg(test)]
mod probe_feed_tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    fn direct_notice(store: &Store, text: &str) -> CommittedEnvelope {
        let event = EventId::new();
        let work = WorkId::new();
        let text = text.to_owned();
        store.commit(event,"direct-probe-fixture".into(),event.to_string(),move |tx,group| {
            tx.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',10000,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=spent_micros+10000",[])?;
            tx.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,unresolved,settled_cost_micros,estimated_cost_usd) VALUES (?,1,(SELECT epoch FROM room_meta),'member0','probe:member0','fixture/model','2026-12-04',?2,?2,'completed',0,10000,0.01)",rusqlite::params![work.to_string(),group.accepted_at.to_rfc3339()])?;
            group.push(tx,crate::router::envelope(event,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {
                code:Text::diagnostic(billing::ESTIMATE_NOTICE_CODE),text:Text::diagnostic(text),work_id:Some(work),debate_id:None,case_id:None,contest_id:None,
            })))?;
            Ok(group.accepted(event))
        }).unwrap().events.pop().unwrap()
    }

    #[tokio::test]
    async fn direct_probe_notice_precedes_later_request_and_arrives_while_idle_once() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = super::tests::bus_and_store(dir.path());
        let mut feed = bus.subscribe();
        let direct = direct_notice(&store, "live alias recovery estimate");
        // Clear is deliberately immediate: the preceding notice must publish
        // before the request can delete its row or emit a later sequence.
        let RequestResult::Accepted { event_ids, .. } = bus
            .send(Request::Clear {
                request_id: EventId::new(),
            })
            .await
        else {
            panic!("clear accepted");
        };
        let FeedItem::Committed(first) = tokio::time::timeout(Duration::from_secs(3), feed.recv())
            .await
            .unwrap()
            .unwrap()
        else {
            panic!("committed direct notice");
        };
        assert_eq!(
            first.base.id, direct.base.id,
            "a later request event cannot overtake an earlier direct probe commit"
        );
        let FeedItem::Committed(balance) = feed.recv().await.unwrap() else {
            panic!("fresh direct-probe budget");
        };
        let EnvelopePayload::BudgetState(balance) = balance.content else {
            panic!(
                "a direct probe notice must carry a fresh live budget before later request events"
            );
        };
        assert_eq!(
            (
                balance.day.as_str(),
                balance.spent_usd,
                balance.estimated_usd,
                balance.limit_usd
            ),
            ("2026-12-04", 0.01, 0.01, 20.0)
        );
        assert!(!event_ids.is_empty());
        for _ in event_ids {
            let FeedItem::Committed(later) = feed.recv().await.unwrap() else {
                panic!("committed request event");
            };
            assert!(later.commit.seq > first.commit.seq);
        }
        let idle = direct_notice(&store, "idle live alias recovery estimate");
        let FeedItem::Committed(delivered) =
            tokio::time::timeout(Duration::from_secs(3), feed.recv())
                .await
                .expect("idle router must forward a newly committed probe notice")
                .unwrap()
        else {
            panic!("committed idle notice");
        };
        assert_eq!(delivered.base.id, idle.base.id);
        let FeedItem::Committed(balance) = feed.recv().await.unwrap() else {
            panic!("fresh idle-probe budget");
        };
        let EnvelopePayload::BudgetState(balance) = balance.content else {
            panic!("idle direct-probe budget");
        };
        assert_eq!(
            (balance.spent_usd, balance.estimated_usd, balance.limit_usd),
            (0.02, 0.02, 20.0)
        );
        bus.send(Request::Configure {
            request_id: EventId::new(),
            updates: Vec::new(),
        })
        .await;
        assert!(
            matches!(
                feed.try_recv(),
                Err(tokio::sync::broadcast::error::TryRecvError::Empty)
            ),
            "high-water forwarding must not duplicate earlier notices"
        );
    }

    #[tokio::test]
    async fn probe_estimates_and_receipt_corrections_reach_live_feed_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let (store, bus) = super::tests::bus_and_store(dir.path());
        let mut feed = bus.subscribe();
        let work = WorkId::new();
        store.call(move |db| {
            db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,provider_request_id,model,day,started_at,ended_at,outcome,unresolved) VALUES (?1,1,(SELECT epoch FROM room_meta),'member0','probe:member0','gen-probe-live','fixture/model','2026-12-04','2000-01-01T00:00:00Z','2000-01-01T00:00:01Z','completed',1)",[work.to_string()])?;
            squad_store::accounting::reserve(db,"probe-live",Some(work),"2026-12-04",10_000,20_000_000)?;
            db.execute("UPDATE reservations SET attempt=1,unresolved=1 WHERE reservation_id='probe-live'",[])?;
            db.execute("UPDATE spend_daily SET unknown_calls=1 WHERE day='2026-12-04'",[])?;Ok(())
        }).unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"data":{"total_cost":null}})),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let cancel = CancellationToken::new();
        reconcile_pending(&store, &bus, &client, &cancel, &mut Retries::default()).await;
        let durable = store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        assert!(durable.iter().any(|event| matches!(&event.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()==billing::ESTIMATE_NOTICE_CODE)),"first prove the probe notice was durably committed");
        let FeedItem::Committed(estimate) =
            tokio::time::timeout(Duration::from_secs(1), feed.recv())
                .await
                .expect("durable probe estimate must reach the live feed")
                .unwrap()
        else {
            panic!("committed estimate");
        };
        assert!(
            matches!(&estimate.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()==billing::ESTIMATE_NOTICE_CODE)
        );
        let FeedItem::Committed(balance) = feed.recv().await.unwrap() else {
            panic!("committed estimate balance");
        };
        let EnvelopePayload::BudgetState(balance) = balance.content else {
            panic!("estimate budget");
        };
        assert_eq!(
            (
                balance.day.as_str(),
                balance.spent_usd,
                balance.estimated_usd,
                balance.reserved_usd,
                balance.unknown_calls,
                balance.limit_usd
            ),
            ("2026-12-04", 0.01, 0.01, 0.0, 0, 20.0)
        );
        server.reset().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"data":{"total_cost":0.002}})),
            )
            .mount(&server)
            .await;
        reconcile_pending(&store, &bus, &client, &cancel, &mut Retries::default()).await;
        let FeedItem::Committed(correction) = feed.recv().await.unwrap() else {
            panic!("committed correction");
        };
        assert!(
            matches!(&correction.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()==billing::COST_CORRECTION_NOTICE_CODE)
        );
        let FeedItem::Committed(balance) = feed.recv().await.unwrap() else {
            panic!("committed actual balance");
        };
        let EnvelopePayload::BudgetState(balance) = balance.content else {
            panic!("actual budget");
        };
        assert_eq!(
            (
                balance.spent_usd,
                balance.estimated_usd,
                balance.unknown_calls,
                balance.limit_usd
            ),
            (0.002, 0.0, 0, 20.0)
        );
        reconcile_pending(&store, &bus, &client, &cancel, &mut Retries::default()).await;
        assert!(
            matches!(
                feed.try_recv(),
                Err(tokio::sync::broadcast::error::TryRecvError::Empty)
            ),
            "identical actual receipt emits no duplicate feed events"
        );
    }
}
