//! Store-backed startup catalog and probe ledger. Never reads credentials.
use rusqlite::{OptionalExtension, params};
use squad_agents::resolver::{
    AliasCacheEntry, CatalogSnapshot, ProbeAttempt, ResolutionSnapshot, ResolutionStore,
};
use squad_protocol::*;
use squad_store::{Store, StoreError};
use std::collections::BTreeMap;

pub(crate) struct ResolutionPersistence {
    store: Store,
    max: i64,
    probes: BTreeMap<String, WorkId>,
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
// All ping timeouts are at most 60 seconds; identity probes are bounded at
// 90 seconds. A two-minute grace avoids touching another live scan's requests.
fn settle_orphaned_probes(store: &Store) -> squad_store::Result<()> {
    store.call(|db| {
        let tx=db.transaction()?;
        let cutoff=(chrono::Utc::now()-chrono::Duration::seconds(120)).to_rfc3339();
        let mut q=tx.prepare("SELECT a.work_id,a.attempt,a.day,r.amount_micros FROM attempts a JOIN reservations r ON r.work_id=a.work_id AND r.attempt=a.attempt WHERE a.unresolved=1 AND a.provider_request_id IS NULL AND a.context_id=('probe:' || a.target) AND julianday(a.started_at)<julianday(?)")?;
        let rows=q.query_map([cutoff],|r|Ok((r.get::<_,String>(0)?,r.get::<_,u32>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?)))?.collect::<Result<Vec<_>,_>>()?;
        drop(q);
        for (id,attempt,day,amount) in rows {
            squad_store::accounting::settle_reserved_probe(&tx,&day,amount)?;
            tx.execute("DELETE FROM reservations WHERE work_id=? AND attempt=?",params![id,attempt])?;
            tx.execute("UPDATE attempts SET ended_at=COALESCE(ended_at,?),outcome='cancelled',reported_cost_micros=?2,settled_cost_micros=?2,unresolved=0 WHERE work_id=? AND attempt=?",params![chrono::Utc::now().to_rfc3339(),amount,id,attempt])?;
        }
        tx.commit()?;
        Ok(())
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
        let result = self.store.call(move |db| {
            let tx = db.transaction()?;
            for id in ids {
                let mut query = tx.prepare("SELECT attempt FROM attempts WHERE work_id=? AND ended_at IS NULL AND provider_request_id IS NULL")?;
                let attempts = query.query_map([&id], |r| r.get::<_,u32>(0))?.collect::<Result<Vec<_>,_>>()?;
                drop(query);
                for attempt in attempts {
                    let (day, amount): (String,i64) = tx.query_row("SELECT day,amount_micros FROM reservations WHERE work_id=? AND attempt=?", params![id,attempt], |r| Ok((r.get(0)?,r.get(1)?)))?;
                    squad_store::accounting::settle_reserved_probe(&tx,&day,amount)?;
                    tx.execute("DELETE FROM reservations WHERE work_id=? AND attempt=?",params![id,attempt])?;
                    tx.execute("UPDATE attempts SET outcome='cancelled',ended_at=?,reported_cost_micros=?2,settled_cost_micros=?2,unresolved=0 WHERE work_id=? AND attempt=?",params![chrono::Utc::now().to_rfc3339(),amount,id,attempt])?;
                }
            }
            tx.commit()?;
            Ok(())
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
        let alias = alias.to_owned();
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
        let alias = alias.to_owned();
        let json = serde_json::to_string(&entry.model)?;
        let resolved_at = i64::try_from(entry.resolved_at).map_err(|_| StoreError::Unavailable)?;
        self.store.call(move |db| {
            db.execute("INSERT INTO alias_cache VALUES (?,?,?,?) ON CONFLICT(provider,alias) DO UPDATE SET model_json=excluded.model_json,resolved_at=excluded.resolved_at",params![provider,alias,json,resolved_at])?;
            Ok(())
        })
    }
    fn remove_alias(&mut self, provider: &str, alias: &str) -> squad_store::Result<()> {
        let provider = provider.to_owned();
        let alias = alias.to_owned();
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
                None => 0.01, // Legacy explicit ledger callers; production probes require priced admission.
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
        self.store.call(move |db| {
            let tx=db.transaction()?;
            let (day,old,unknown):(String,Option<i64>,bool)=tx.query_row("SELECT day,COALESCE(settled_cost_micros,reported_cost_micros),unresolved FROM attempts WHERE work_id=? AND attempt=?",params![id.to_string(),attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            let usage=probe.usage.as_ref().and_then(squad_agents::accounting::known_usage);
            let reserved: i64 = tx.query_row("SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=?",params![id.to_string(),attempt],|r|r.get(0)).optional()?.unwrap_or(old.unwrap_or(0));
            // A billing receipt is authoritative even when token counters are absent.
            let reported=probe.usage.as_ref().and_then(|u|u.cost).filter(|cost|cost.is_finite() && *cost >= 0.0).map(squad_store::accounting::reported_micros).transpose().map_err(|_|StoreError::Unavailable)?;
            let cost=reported.or_else(|| probe.generation_id.is_none().then_some(
                if probe.error.as_deref()==Some("OpenRouter transport: RequestNotSent") {0} else {reserved}
            ));
            if let Some(cost)=cost {
                let reservation = format!("startup:{id}:{attempt}");
                let reserve: i64 = tx.query_row("SELECT amount_micros FROM reservations WHERE reservation_id=?",[&reservation],|r|r.get(0)).optional()?.unwrap_or(0);
                squad_store::accounting::release_daily(&tx,&day,reserve)?;
                tx.execute("DELETE FROM reservations WHERE reservation_id=?",[reservation])?;
                tx.execute("UPDATE spend_daily SET spent_micros=spent_micros+?,unknown_calls=unknown_calls-? WHERE day=?",params![cost-old.unwrap_or(0),u32::from(unknown),day])?;}
            tx.execute("UPDATE attempts SET ended_at=?,outcome=?,provider_request_id=?,response_model=?,usage_json=?,reported_cost_micros=COALESCE(?6,reported_cost_micros),settled_cost_micros=COALESCE(?6,settled_cost_micros),unresolved=? WHERE work_id=? AND attempt=?",params![chrono::Utc::now().to_rfc3339(),if probe.error.is_some(){"failed"}else{"completed"},probe.generation_id,probe.response_model,usage.map(|u|serde_json::to_string(&u)).transpose()?,cost,cost.is_none(),id.to_string(),attempt])?;
            tx.commit()?;Ok(())
        })
    }
}

/// Startup probes can carry aliases and ping-only targets, so they cannot go
/// through the executable-work ingress. Settle receipts through their ledger.
pub(crate) async fn reconcile_probes(
    store: &Store,
    client: &squad_agents::openrouter::OpenRouterClient,
) -> squad_store::Result<()> {
    // A quick reopen can precede the orphan grace; the normal five-second
    // recovery loop must revisit those rows even when no generation ID exists.
    settle_orphaned_probes(store)?;
    let rows = store.call(|db| {
        let mut q = db.prepare("SELECT work_id,target,model,attempt,provider_request_id FROM attempts WHERE unresolved=1 AND provider_request_id IS NOT NULL AND context_id=('probe:' || target)")?;
        Ok(q.query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,u32>(3)?,r.get::<_,String>(4)?)))?.collect::<Result<Vec<_>,_>>()?)
    })?;
    for (id, nick, model, attempt, generation) in rows {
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
        else {
            continue;
        };
        let mut ledger = ResolutionPersistence::new(store.clone(), i64::MAX)?;
        ledger.probes.insert(
            nick.clone(),
            id.parse().map_err(|_| StoreError::Unavailable)?,
        );
        ledger.after_probe(
            &nick,
            &model,
            attempt,
            &ProbeAttempt {
                max_tokens: 0,
                generation_id: Some(generation),
                response_model: None,
                error: None,
                usage: Some(squad_agents::openrouter::Usage {
                    cost: Some(cost),
                    prompt_tokens: Some(0),
                    completion_tokens: Some(0),
                    total_tokens: Some(0),
                    ..Default::default()
                }),
            },
        )?;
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
            if squad_agents::resolver::refresh_failed_alias(
                &client,
                &self.config,
                &model,
                u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
                &mut persistence,
            )
            .await
            .is_err()
            {
                tracing::warn!("Alias cache repair failed; next startup will resolve again");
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
