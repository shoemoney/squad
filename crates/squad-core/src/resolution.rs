//! Store-backed startup catalog and probe ledger. Never reads credentials.
use rusqlite::{OptionalExtension, params};
use squad_agents::resolver::{
    AliasCacheEntry, CatalogSnapshot, ProbeAttempt, ResolutionSnapshot, ResolutionStore,
};
use squad_protocol::*;
use squad_store::{Store, StoreError};
use std::collections::BTreeMap;

// The cache schema reserves ~ keys. Keep the legacy wire selection and saved
// roster untouched, and give its free-only cache a separate internal namespace.
fn alias_storage_key(alias: &str) -> String {
    if alias.starts_with('~') {
        alias.into()
    } else {
        format!("~legacy-free:{alias}")
    }
}

pub(crate) struct ResolutionPersistence {
    pub(crate) store: Store,
    max: i64,
    pub(crate) probes: BTreeMap<String, WorkId>,
    probe_prices: BTreeMap<String, serde_json::Value>,
}
impl ResolutionPersistence {
    pub fn new(store: Store, max: i64) -> squad_store::Result<Self> {
        store.call(|db| { db.execute_batch("CREATE TABLE IF NOT EXISTS startup_resolution (id INTEGER PRIMARY KEY CHECK(id=1), snapshot_json TEXT NOT NULL CHECK(json_valid(snapshot_json))) STRICT")?; Ok(()) })?;
        settle_orphaned_probes(&store)?;
        Ok(Self {
            store,
            max,
            probes: BTreeMap::new(),
            probe_prices: BTreeMap::new(),
        })
    }
}
fn probe_commit(
    store: &Store,
    operation: impl FnOnce(
        &rusqlite::Transaction<'_>,
        &mut squad_store::commit::CommitGroup,
        EventId,
    ) -> squad_store::Result<bool>
    + Send
    + 'static,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    probe_commit_with_budget(store, None, operation)
}

fn probe_commit_with_budget(
    store: &Store,
    budget: Option<(String, i64)>,
    operation: impl FnOnce(
        &rusqlite::Transaction<'_>,
        &mut squad_store::commit::CommitGroup,
        EventId,
    ) -> squad_store::Result<bool>
    + Send
    + 'static,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    let event = EventId::new();
    store
        .commit(
            event,
            "probe-accounting".into(),
            event.to_string(),
            move |tx, group| {
                let changed = operation(tx, group, event)?;
                if let Some((day, max)) = budget.filter(|_| changed) {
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
                }
                Ok(group.accepted(event))
            },
        )
        .map(|outcome| outcome.events)
}

fn probe_notice(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    event: EventId,
    work: WorkId,
    code: &str,
    text: String,
) -> squad_store::Result<()> {
    group.push(
        tx,
        crate::router::envelope(
            event,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::diagnostic(code),
                text: Text::diagnostic(text),
                work_id: Some(work),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ),
    )?;
    Ok(())
}

/// A conservative probe settlement keeps its integer baseline distinct from a
/// provider receipt. Repeated terminal snapshots cannot settle it again.
fn estimate_probe(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    event: EventId,
    work: WorkId,
    attempt: u32,
    outcome: &str,
) -> squad_store::Result<bool> {
    let (day,unknown,settled,reported):(String,bool,Option<i64>,Option<i64>)=tx.query_row(
        "SELECT day,unresolved,settled_cost_micros,reported_cost_micros FROM attempts WHERE work_id=? AND attempt=?",
        params![work.to_string(),attempt],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))?;
    if !unknown || settled.is_some() || reported.is_some() {
        return Ok(false);
    }
    let amount: i64 = tx.query_row(
        "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND attempt=?",
        params![work.to_string(), attempt],
        |row| row.get(0),
    )?;
    squad_store::accounting::settle_reserved_probe(tx, &day, amount)?;
    tx.execute(
        "DELETE FROM reservations WHERE work_id=? AND attempt=?",
        params![work.to_string(), attempt],
    )?;
    tx.execute("UPDATE attempts SET ended_at=COALESCE(ended_at,?),outcome=?,estimated_cost_usd=?,settled_cost_micros=?,unresolved=0 WHERE work_id=? AND attempt=?",
        params![group.accepted_at.to_rfc3339(),outcome,amount as f64/1e6,amount,work.to_string(),attempt])?;
    probe_notice(
        tx,
        group,
        event,
        work,
        billing::ESTIMATE_NOTICE_CODE,
        billing::probe_estimate_notice_text(work, amount),
    )?;
    Ok(true)
}

// All ping timeouts are at most 60 seconds; identity probes are bounded at
// 90 seconds. A two-minute orphan grace protects live no-ID requests; known IDs
// retain a five-minute receipt grace anchored to start, which late metadata cannot renew.
fn settle_orphaned_probes(store: &Store) -> squad_store::Result<()> {
    settle_expired_probe_events(store, None).map(|_| ())
}

fn settle_expired_probe_events(
    store: &Store,
    budget: Option<(String, i64)>,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    let rows=store.call(|db| {
        let now=chrono::Utc::now();
        let orphan_cutoff=(now-chrono::Duration::seconds(120)).to_rfc3339();
        let receipt_cutoff=(now-chrono::Duration::minutes(5)).to_rfc3339();
        let mut query=db.prepare("SELECT a.work_id,a.attempt FROM attempts a WHERE a.unresolved=1 AND a.settled_cost_micros IS NULL AND a.reported_cost_micros IS NULL AND a.context_id=('probe:' || a.target) AND ((a.provider_request_id IS NULL AND julianday(a.started_at)<julianday(?1)) OR (a.provider_request_id IS NOT NULL AND julianday(a.started_at)<=julianday(?2)))")?;
        Ok(query.query_map(params![orphan_cutoff,receipt_cutoff],|row|Ok((row.get::<_,String>(0)?,row.get::<_,u32>(1)?)))?.collect::<Result<Vec<_>,_>>()?)
    })?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    probe_commit_with_budget(store, budget, move |tx, group, event| {
        let mut changed = false;
        for (work, attempt) in rows {
            changed |= estimate_probe(
                tx,
                group,
                event,
                work.parse().map_err(|_| StoreError::Unavailable)?,
                attempt,
                "cancelled",
            )?;
        }
        Ok(changed)
    })
}
// Missing receipts are charged conservatively: the provider may have billed
// a non-streaming request even when cancellation prevented receipt delivery.
impl Drop for ResolutionPersistence {
    fn drop(&mut self) {
        let ids = self
            .probes
            .values()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return;
        }
        let result = probe_commit(&self.store, move |tx, group, event| {
            let mut changed = false;
            for id in ids {
                let mut query=tx.prepare("SELECT attempt FROM attempts WHERE work_id=? AND ended_at IS NULL AND provider_request_id IS NULL")?;
                let attempts = query
                    .query_map([&id], |row| row.get::<_, u32>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                drop(query);
                let work = id.parse().map_err(|_| StoreError::Unavailable)?;
                for attempt in attempts {
                    changed |= estimate_probe(tx, group, event, work, attempt, "cancelled")?;
                }
            }
            Ok(changed)
        });
        if let Err(error) = result {
            tracing::warn!(%error, "Could not release cancelled probe reservation");
        }
    }
}
impl ResolutionStore for ResolutionPersistence {
    type Error = StoreError;
    fn cached_alias(
        &self,
        provider: &str,
        alias: &str,
    ) -> squad_store::Result<Option<AliasCacheEntry>> {
        let provider = provider.to_owned();
        let alias = alias_storage_key(alias);
        self.store.call(move |db| {
            let row: Option<(String, i64)> = db
                .query_row(
                    "SELECT model_json,resolved_at FROM alias_cache WHERE provider=? AND alias=?",
                    params![provider, alias],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            row.map(|(json, resolved_at)| {
                Ok(AliasCacheEntry {
                    model: serde_json::from_str(&json)?,
                    resolved_at: u64::try_from(resolved_at).map_err(|_| StoreError::Unavailable)?,
                })
            })
            .transpose()
        })
    }
    fn save_alias(
        &mut self,
        provider: &str,
        alias: &str,
        entry: &AliasCacheEntry,
    ) -> squad_store::Result<()> {
        let provider = provider.to_owned();
        let alias = alias_storage_key(alias);
        let json = serde_json::to_string(&entry.model)?;
        let resolved_at = i64::try_from(entry.resolved_at).map_err(|_| StoreError::Unavailable)?;
        self.store.call(move |db| {
            db.execute("INSERT INTO alias_cache VALUES (?,?,?,?) ON CONFLICT(provider,alias) DO UPDATE SET model_json=excluded.model_json,resolved_at=excluded.resolved_at",params![provider,alias,json,resolved_at])?;
            Ok(())
        })
    }
    fn remove_alias(&mut self, provider: &str, alias: &str) -> squad_store::Result<()> {
        let provider = provider.to_owned();
        let alias = alias_storage_key(alias);
        self.store.call(move |db| {
            db.execute(
                "DELETE FROM alias_cache WHERE provider=? AND alias=?",
                params![provider, alias],
            )?;
            Ok(())
        })
    }
    fn cached_catalog(&self) -> squad_store::Result<Option<CatalogSnapshot>> {
        self.store.call(|db| {
            let raw: Option<String> = db
                .query_row(
                    "SELECT snapshot_json FROM startup_resolution WHERE id=1",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            raw.map(|s| Ok(serde_json::from_str::<ResolutionSnapshot>(&s)?.catalog))
                .transpose()
        })
    }
    fn save_resolution(&mut self, snapshot: &ResolutionSnapshot) -> squad_store::Result<()> {
        let snapshot = snapshot.clone();
        let id = EventId::new();
        let digest = squad_store::commit::digest(&snapshot)?;
        let resolved_at = catalog_timestamp(snapshot.catalog.fetched_at)?;
        self.store.commit(id,"model-resolver".into(),digest,move |tx,group| {
            tx.execute("DELETE FROM catalog",[])?;
            for model in snapshot.catalog.models.values(){
                tx.execute("INSERT INTO catalog VALUES (?,?,?,?,?,?)",params![model.id,model.context_length,model.output_limit,model.pricing.to_string(),serde_json::to_string(&model.supported_parameters)?,resolved_at])?;
            }
            let mut members=Vec::new();
            for (order,pinned) in snapshot.members.iter().enumerate() {
                if let Some(model)=&pinned.model {
                    members.push(Model { nick: Actor::Member(pinned.nick.parse().map_err(|_|StoreError::Unavailable)?), requested_slug: Text::new(pinned.configured.clone()).map_err(|_|StoreError::Unavailable)?, resolved_slug: Text::new(model.id.clone()).map_err(|_|StoreError::Unavailable)?, roster_order: Some(u32::try_from(order).map_err(|_|StoreError::Unavailable)?), context_length: u64::from(model.context_length), pricing:model.pricing.clone(),resolved_at:chrono::Utc::now() });
                }
            }
            // Offline members keep their configured roster position in the
            // snapshot, so available model rows can have gaps in roster_order.
            tx.execute("DELETE FROM models WHERE role='member'",[])?;
            for member in &members { squad_store::models::save_model(tx,member).map_err(|_|StoreError::Unavailable)?; }
            tx.execute("DELETE FROM models WHERE role='judge'",[])?;
            if let Some(model)=&snapshot.judge.model {
                squad_store::models::save_model(tx,&Model {nick:Actor::Judge,requested_slug:Text::new(snapshot.judge.configured.clone()).map_err(|_|StoreError::Unavailable)?,resolved_slug:Text::new(model.id.clone()).map_err(|_|StoreError::Unavailable)?,roster_order:None,context_length:u64::from(model.context_length),pricing:model.pricing.clone(),resolved_at:chrono::Utc::now()}).map_err(|_|StoreError::Unavailable)?;
            }
            tx.execute("INSERT INTO startup_resolution VALUES (1,?) ON CONFLICT(id) DO UPDATE SET snapshot_json=CASE WHEN json_type(startup_resolution.snapshot_json,'$.roomProbeChoices')='object' THEN json_set(excluded.snapshot_json,'$.roomProbeChoices',json_extract(startup_resolution.snapshot_json,'$.roomProbeChoices')) ELSE excluded.snapshot_json END",[serde_json::to_string(&snapshot)?])?;
            if snapshot.cached {
                group.push(tx,crate::router::envelope(id,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice{code:Text::new("MODEL_CATALOG_CACHED").expect("literal"),text:Text::new("WARNING: using cached OpenRouter catalog after three transient failures").expect("literal"),work_id:None,debate_id:None,case_id:None,contest_id:None})))?;
            }
            for pinned in snapshot.members.iter().chain(std::iter::once(&snapshot.judge)).filter(|p|p.model.is_none()) {
                let error=crate::router::error(ErrorCode::MODEL_UNAVAILABLE,pinned.error.clone().unwrap_or_else(||format!("Model resolution failed for {}",pinned.nick)));
                group.push(tx,crate::router::envelope(id,Actor::System,vec![Recipient::Me],EnvelopePayload::Error(error)))?;
            }
            Ok(group.accepted(id))
        }).map(|_|())
    }
    fn before_priced_probe(
        &mut self,
        nick: &str,
        configured: &str,
        attempt: u32,
        max_tokens: u32,
        pricing: &serde_json::Value,
    ) -> squad_store::Result<Option<serde_json::Value>> {
        let Some(ceiling) = provider_price_ceiling(pricing) else {
            return Ok(None);
        };
        self.probe_prices.insert(nick.into(), pricing.clone());
        self.before_probe(nick, configured, attempt, max_tokens)?;
        Ok(Some(ceiling))
    }
    fn before_probe(
        &mut self,
        nick: &str,
        configured: &str,
        attempt: u32,
        max_tokens: u32,
    ) -> squad_store::Result<()> {
        if attempt == 1 {
            self.probes.insert(nick.into(), WorkId::new());
        }
        let id = *self.probes.get(nick).ok_or(StoreError::Unavailable)?;
        let nick = nick.to_owned();
        let model = configured.to_owned();
        let max = self.max;
        let held_pricing = self.probe_prices.get(&nick).cloned();
        self.store.call(move |db|{
            let tx=db.transaction()?;let day=chrono::Local::now().format("%Y-%m-%d").to_string();
            let pricing: Option<(String,String)> = tx.query_row("SELECT pricing_json,supported_params_json FROM catalog WHERE slug=?",[&model],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
            let pricing = match held_pricing {
                Some(price) => Some((price.to_string(), pricing.map(|(_,supported)| supported).unwrap_or_else(|| "[]".into()))),
                None => pricing,
            };
            let amount = match pricing {
                Some((raw,supported)) => {
                    let price=serde_json::from_str(&raw)?;
                    let supported=serde_json::from_str::<Vec<String>>(&supported)?;
                    squad_store::accounting::CatalogPrices::for_model(&model,&price,&supported)?.cost(if nick.starts_with("contest-") { u64::from(squad_agents::readiness::INPUT_TOKENS) } else { 32 },u64::from(max_tokens))
                }
                // The transport caps legacy identity discovery at zero; this
                // is an admission ceiling, not an invented catalog price.
                None if !model.starts_with('~') && model.ends_with("-latest") => 0.0,
                None => squad_protocol::roster::UNKNOWN_ALIAS_RESERVATION_USD, // A conservative provisional hold while an alias identity is unknown.
            };
            let reserve = squad_store::accounting::reservation_micros(amount).map_err(|_| StoreError::Unavailable)?;
            let reservation = format!("startup:{id}:{attempt}");
            squad_store::accounting::reserve(&tx,&reservation,Some(id),&day,reserve,max)?;
            tx.execute("UPDATE reservations SET attempt=?,unresolved=1 WHERE reservation_id=?",params![attempt,reservation])?;
            tx.execute("INSERT OR IGNORE INTO spend_daily VALUES (?,0,0,0)",[&day])?;
            tx.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved) VALUES (?, ?, (SELECT epoch FROM room_meta), ?, ?, ?, ?, ?, 'unknown', 1)",params![id.to_string(),attempt,nick,format!("probe:{nick}"),model,day,chrono::Utc::now().to_rfc3339()])?;
            tx.execute("UPDATE spend_daily SET unknown_calls=unknown_calls+1 WHERE day=?",[day])?;
            tx.commit()?;Ok(())
        })
    }
    fn after_probe(
        &mut self,
        nick: &str,
        _configured: &str,
        attempt: u32,
        probe: &ProbeAttempt,
    ) -> squad_store::Result<()> {
        let id = *self.probes.get(nick).ok_or(StoreError::Unavailable)?;
        let probe = probe.clone();
        record_probe_result(&self.store, id, attempt, probe, None).map(|_| ())
    }
}

fn record_probe_result(
    store: &Store,
    id: WorkId,
    attempt: u32,
    probe: ProbeAttempt,
    budget: Option<(String, i64)>,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    probe_commit_with_budget(store, budget, move |tx, group, event| {
        let (day,unknown,prior_reported):(String,bool,Option<i64>)=tx.query_row(
                "SELECT day,unresolved,reported_cost_micros FROM attempts WHERE work_id=? AND attempt=?",
                params![id.to_string(),attempt],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?)))?;
        let usage = probe
            .usage
            .as_ref()
            .and_then(squad_agents::accounting::known_usage);
        // Cost-only receipts are authoritative; absent counters remain unknown.
        let reported = probe
            .usage
            .as_ref()
            .and_then(|usage| usage.cost)
            .filter(|cost| cost.is_finite() && *cost >= 0.0)
            .map(squad_store::accounting::reported_micros)
            .transpose()
            .map_err(|_| StoreError::Unavailable)?
            .or_else(|| {
                (probe.error.as_deref() == Some("OpenRouter transport: RequestNotSent"))
                    .then_some(0)
            });
        let changed;
        if let Some(cost) = reported {
            let baseline = squad_store::accounting::correction_baseline(tx, id, attempt)?;
            let reserved:i64=tx.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND attempt=?",params![id.to_string(),attempt],|row|row.get(0))?;
            changed = unknown || reserved > 0 || baseline != Some(cost) || prior_reported.is_none();
            squad_store::accounting::release_daily(tx, &day, reserved)?;
            tx.execute(
                "DELETE FROM reservations WHERE work_id=? AND attempt=?",
                params![id.to_string(), attempt],
            )?;
            let delta = cost
                .checked_sub(baseline.unwrap_or(0))
                .ok_or(StoreError::Unavailable)?;
            tx.execute("UPDATE spend_daily SET spent_micros=spent_micros+?,unknown_calls=unknown_calls-? WHERE day=?",params![delta,u32::from(unknown),day])?;
            tx.execute("UPDATE attempts SET reported_cost_micros=?,settled_cost_micros=?,unresolved=0 WHERE work_id=? AND attempt=?",params![cost,cost,id.to_string(),attempt])?;
            if let Some(previous) =
                baseline.filter(|previous| prior_reported.is_none() || cost != *previous)
            {
                probe_notice(
                    tx,
                    group,
                    event,
                    id,
                    billing::COST_CORRECTION_NOTICE_CODE,
                    billing::cost_correction_notice_text(
                        id,
                        previous,
                        cost,
                        prior_reported.is_none(),
                    ),
                )?;
            }
        } else if probe.generation_id.is_none() {
            changed = estimate_probe(
                tx,
                group,
                event,
                id,
                attempt,
                if probe.error.is_some() {
                    "failed"
                } else {
                    "completed"
                },
            )?;
        } else {
            changed = false;
        }
        // ID-only updates preserve both settled authority and unknown count.
        tx.execute("UPDATE attempts SET ended_at=?,outcome=?,provider_request_id=COALESCE(?,provider_request_id),response_model=COALESCE(?,response_model),usage_json=COALESCE(?,usage_json) WHERE work_id=? AND attempt=?",
                params![group.accepted_at.to_rfc3339(),if probe.error.is_some(){"failed"}else{"completed"},probe.generation_id,probe.response_model,usage.map(|usage|serde_json::to_string(&usage)).transpose()?,id.to_string(),attempt])?;
        Ok(changed)
    })
}

/// Startup probes can carry aliases and ping-only targets, so they cannot go
/// through the executable-work ingress. Settle receipts through their ledger.
#[cfg(test)]
pub(crate) async fn reconcile_probes(
    store: &Store,
    client: &squad_agents::openrouter::OpenRouterClient,
) -> squad_store::Result<()> {
    reconcile_probes_inner(store, client, None).await
}

pub(crate) async fn reconcile_probes_live(
    store: &Store,
    client: &squad_agents::openrouter::OpenRouterClient,
    bus: &crate::bus::InProcessBus,
) -> squad_store::Result<()> {
    reconcile_probes_inner(store, client, Some(bus)).await
}

async fn reconcile_probes_inner(
    store: &Store,
    client: &squad_agents::openrouter::OpenRouterClient,
    bus: Option<&crate::bus::InProcessBus>,
) -> squad_store::Result<()> {
    // Money commits and their feed publication share the router queue in a live
    // room. Startup/direct callers keep durable replay without a running bus.
    if let Some(bus) = bus {
        bus.commit_accounting(|store, day, max| {
            settle_expired_probe_events(store, Some((day, max)))
        })
        .await?;
    } else {
        settle_orphaned_probes(store)?;
    }
    let rows=store.call(|db| {
        let mut query=db.prepare("SELECT work_id,attempt,provider_request_id FROM attempts WHERE reported_cost_micros IS NULL AND (unresolved=1 OR settled_cost_micros IS NOT NULL) AND provider_request_id IS NOT NULL AND context_id=('probe:' || target)")?;
        Ok(query.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,u32>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()?)
    })?;
    for (id, attempt, generation) in rows {
        // Provider I/O never runs on the serialized router thread.
        let Ok(Ok(value)) = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            client.generation(&generation),
        )
        .await
        else {
            continue;
        };
        let data = value.get("data").unwrap_or(&value);
        let Some(cost) = data
            .get("total_cost")
            .or_else(|| data.get("cost"))
            .and_then(serde_json::Value::as_f64)
            .filter(|cost| cost.is_finite() && *cost >= 0.0)
        else {
            continue;
        };
        let work = id.parse().map_err(|_| StoreError::Unavailable)?;
        let probe = ProbeAttempt {
            max_tokens: 0,
            generation_id: Some(generation),
            response_model: None,
            error: None,
            usage: Some(squad_agents::openrouter::Usage {
                cost: Some(cost),
                prompt_tokens: data
                    .get("native_tokens_prompt")
                    .filter(|v| !v.is_null())
                    .or_else(|| data.get("tokens_prompt"))
                    .or_else(|| data.get("prompt_tokens"))
                    .and_then(serde_json::Value::as_u64),
                completion_tokens: data
                    .get("native_tokens_completion")
                    .filter(|v| !v.is_null())
                    .or_else(|| data.get("tokens_completion"))
                    .or_else(|| data.get("completion_tokens"))
                    .and_then(serde_json::Value::as_u64),
                ..Default::default()
            }),
        };
        if let Some(bus) = bus {
            bus.commit_accounting(move |store, day, max| {
                record_probe_result(store, work, attempt, probe, Some((day, max)))
            })
            .await?;
        } else {
            record_probe_result(store, work, attempt, probe, None)?;
        }
    }
    Ok(())
}

/// One repair per rejected concrete identity for the lifetime of this room.
/// The transport still returns the original failure; no admitted work is replayed.
pub(crate) struct AliasRecovery {
    pub store: Store,
    pub config: SquadConfig,
    pub max: i64,
    pub refreshed: tokio::sync::Mutex<std::collections::BTreeSet<String>>,
}
impl squad_agents::openrouter::ModelRecovery for AliasRecovery {
    fn recover(
        &self,
        client: squad_agents::openrouter::OpenRouterClient,
        model: String,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            let mut refreshed = self.refreshed.lock().await;
            if !refreshed.insert(model.clone()) {
                return;
            }
            let Ok(mut persistence) =
                crate::startup_consent::ConsentStore::new(self.store.clone(), self.max)
            else {
                return;
            };
            let raw = match client.fetch_catalog().await {
                Ok(raw) => raw,
                Err(error) => {
                    tracing::warn!(%error,"Alias repair catalog fetch failed");
                    return;
                }
            };
            let Ok(catalog) = squad_agents::resolver::normalize_catalog(raw) else {
                return;
            };
            for (nick, alias) in self
                .config
                .agents
                .iter()
                .map(|a| (a.nick.to_string(), a.model.clone()))
                .chain(std::iter::once((
                    "judge".into(),
                    self.config.judge.model.clone(),
                )))
            {
                if !alias.starts_with('~') {
                    continue;
                }
                let Ok(Some(old)) =
                    persistence.cached_alias(&self.config.openrouter_base_url, &alias)
                else {
                    continue;
                };
                if old.model.id != model {
                    continue;
                }
                let Some(metadata) = catalog.get(&alias) else {
                    continue;
                };
                let metadata = metadata.clone();
                let saved = self.store.call(move |db| {
                    db.execute("INSERT INTO catalog VALUES (?,?,?,?,?,?) ON CONFLICT(slug) DO UPDATE SET context_length=excluded.context_length,max_output=excluded.max_output,pricing_json=excluded.pricing_json,supported_params_json=excluded.supported_params_json,fetched_at=excluded.fetched_at",params![metadata.id,metadata.context_length,metadata.output_limit,metadata.pricing.to_string(),serde_json::to_string(&metadata.supported_parameters)?,chrono::Utc::now().to_rfc3339()])?;Ok(())
                });
                if let Err(error) = saved {
                    tracing::warn!(%error,"Alias repair could not save priced metadata");
                    continue;
                }
                let Ok(request) = squad_agents::openrouter::ProbeRequest::alias(
                    &alias,
                    16,
                    catalog[&alias].lowest_reasoning_effort(),
                ) else {
                    continue;
                };
                // Automatic recovery carries no paid consent and a zero caller ceiling.
                // Shared admission alone decides whether this request may start.
                let run = format!(
                    "alias-repair:{}:{}:{}",
                    crate::ping::cache_scope(&self.config),
                    alias,
                    model
                );
                let job = crate::retirement_admission::ProbeJob::fund(
                    self.store.clone(),
                    &self.config,
                    run,
                    0.,
                    vec![request],
                    None,
                );
                let mut job = match job {
                    Ok(job) => job,
                    Err(error) => {
                        tracing::warn!(reason=%error,"Alias repair admission refused; cached binding retained");
                        continue;
                    }
                };
                let Ok(reply) = job.send(0, &client).await else {
                    continue;
                };
                let Some(id) = reply.get("model").and_then(serde_json::Value::as_str) else {
                    continue;
                };
                let Some(resolved) = catalog.get(id) else {
                    continue;
                };
                if !resolved.is_free() || client.check_model_retirement(id).is_err() {
                    continue;
                }
                let _ = persistence.save_alias(
                    &self.config.openrouter_base_url,
                    &alias,
                    &squad_agents::resolver::AliasCacheEntry {
                        model: resolved.clone(),
                        resolved_at: u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
                    },
                );
                tracing::info!(member=%nick,"Alias repaired under shared admission");
            }
        })
    }
}

// Saved cache timestamps must fit both SQLite's signed integer and Chrono.
fn catalog_timestamp(seconds: u64) -> squad_store::Result<String> {
    let seconds = i64::try_from(seconds).map_err(|_| StoreError::Unavailable)?;
    chrono::DateTime::from_timestamp(seconds, 0)
        .map(|time| time.to_rfc3339())
        .ok_or(StoreError::Unavailable)
}

#[cfg(test)]
#[path = "resolution_tests.rs"]
mod tests;
