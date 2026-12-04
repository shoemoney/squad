//! Explicit Keep proofs. Roster files cannot grant authority: only a committed,
//! accounted receipt in this session's ledger can pass either runtime gate.
use crate::{RoomError, ping::ProofLedger};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use squad_agents::{
    readiness::{self, Probe},
    resolver::{Catalog, Model, ResolutionStore},
};
use squad_protocol::{ErrorCode, SquadConfig};
use squad_store::Store;
use std::collections::BTreeSet;

fn refusal(message: impl Into<String>) -> RoomError {
    RoomError::new(ErrorCode::MODEL_UNAVAILABLE, message)
}
fn schema(store: &Store) -> Result<(), RoomError> {
    store.call(|db| {
        db.execute_batch("CREATE TABLE IF NOT EXISTS retirement_proofs (
            receipt TEXT PRIMARY KEY, model TEXT NOT NULL, scope TEXT NOT NULL,
            metadata TEXT NOT NULL, created INTEGER NOT NULL, committed INTEGER NOT NULL DEFAULT 0,
            max_micros INTEGER NOT NULL, spent_micros INTEGER NOT NULL, attempts_json TEXT NOT NULL,
            aliases_json TEXT NOT NULL
        ) STRICT;
        CREATE TABLE IF NOT EXISTS retirement_bindings (
            configured TEXT PRIMARY KEY, receipt TEXT NOT NULL REFERENCES retirement_proofs(receipt)
        ) STRICT;
        CREATE TABLE IF NOT EXISTS retirement_roster (
            id INTEGER PRIMARY KEY CHECK(id=1), roster_json TEXT NOT NULL CHECK(json_valid(roster_json))
        ) STRICT;")?;
        Ok(())
    })?;
    Ok(())
}
fn fingerprint(model: &Model) -> String {
    // Include the proof contract and retirement reason, as well as live prices,
    // limits and parameters. A drift invalidates the old consent.
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&serde_json::json!({
                "model":model,"contract":readiness::VERSION,
                "reason":squad_agents::catalog::retirement::reason(&model.id),
            }))
            .expect("serializable metadata")
        )
    )
}

/// Transport envelope for the shared admission owner's opaque approval type.
/// Carrying evidence is not validation or a permit; shared admission must consume it.
pub struct RetiredProofStart<A> {
    pub caller_ceiling_usd: f64,
    pub approval: A,
}

/// Run four existing strict contracts with a caller-supplied ceiling and approval.
/// No retries/repair; every call uses the durable budget ledger. A successful
/// receipt is pending until roster commit. Shared admission integration is pending.
pub async fn prove_retired<A: Send + Sync>(
    config: &SquadConfig,
    model: &str,
    start: RetiredProofStart<A>,
) -> Result<String, RoomError> {
    // Keep the caller evidence alive through the start boundary. The shared
    // decide_admission signature is pending; this is not a local policy check.
    let _caller_approval = &start.approval;
    let max_usd = start.caller_ceiling_usd;
    squad_store::accounting::reported_micros(max_usd)
        .map_err(|_| refusal("Keep proof needs a finite, nonnegative maximum cost."))?;
    // Admission ceilings round down; provider charges round up. A sub-micro
    // maximum must not become permission to spend a whole microdollar.
    let maximum = (max_usd * 1_000_000.).floor() as i64;
    if squad_agents::catalog::retirement::reason(model).is_none() {
        return Err(refusal("Keep proof requires a retired model ID."));
    }
    let client = crate::room::configured_client(config)?;
    let inventory = squad_agents::resolver::normalize_catalog(
        client
            .fetch_catalog()
            .await
            .map_err(|_| refusal("Cannot inspect current provider models. No proof sent."))?,
    )
    .map_err(|_| refusal("Cannot read current provider models. No proof sent."))?;
    let metadata = inventory.get(model).ok_or_else(|| {
        refusal("Provider no longer lists this model. Pick a replacement or cancel.")
    })?;
    let prices = squad_store::accounting::CatalogPrices::for_model(
        model,
        &metadata.pricing,
        &metadata.supported_parameters,
    )?;
    let per_call = squad_store::accounting::reservation_micros(prices.cost(
        u64::from(readiness::INPUT_TOKENS),
        u64::from(readiness::TOKENS.min(metadata.output_limit)),
    ))
    .map_err(|_| refusal("Invalid proof cost."))?;
    let bound = per_call
        .checked_mul(4)
        .ok_or_else(|| refusal("Proof cost exceeds its maximum."))?;
    if bound > maximum {
        return Err(refusal(format!(
            "Keep proof for {model} needs up to ${:.6}; maximum ${max_usd:.6}. No proof sent.",
            bound as f64 / 1_000_000.
        )));
    }
    let ceiling = squad_protocol::capabilities::provider_price_ceiling(&metadata.pricing)
        .ok_or_else(|| refusal(format!("{model} has no enforceable price. No proof sent.")))?;
    let client = client
        .with_price_limits(std::collections::BTreeMap::from([(
            model.to_owned(),
            ceiling,
        )]))
        .with_retired_model_for_run(model)
        .await
        .map_err(|_| refusal("Provider listing changed. No proof sent."))?;
    let mut ledger = ProofLedger::open(config, &inventory)?;
    // Admit the whole proof before its first request, in addition to reserving
    // each individual call below. The room lease excludes another session writer.
    let daily_max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| refusal("Invalid daily limit."))?;
    ledger.ledger.store.call(move |db| {
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let daily = squad_store::accounting::daily(db, &day)?;
        if bound > 0
            && daily
                .spent_micros
                .saturating_add(daily.reserved_micros)
                .saturating_add(bound)
                > daily_max
        {
            return Err(squad_store::StoreError::Domain(
                ErrorCode::DAILY_MAX_REACHED,
                "Keep proof exceeds the daily limit. No proof sent.",
            ));
        }
        Ok(())
    })?;
    let bindings = capture_aliases(config, model, &ledger)?;
    let mut spent = 0_i64;
    for probe in Probe::ALL {
        if spent.saturating_add(per_call) > maximum {
            return Err(refusal(
                "Remaining proof maximum cannot cover another request. Charges were accounted; nothing authorized.",
            ));
        }
        let response = ledger
            .probe(&client, config, metadata, probe)
            .await?
            .map_err(|_| {
                refusal(format!(
                    "{} proof failed; charges were accounted. Nothing authorized.",
                    probe.name()
                ))
            })?;
        let cost = response
            .pointer("/usage/cost")
            .and_then(serde_json::Value::as_f64)
            .or_else(|| metadata.is_free().then_some(0.))
            .ok_or_else(|| refusal("Proof has no billing receipt. Nothing authorized."))?;
        spent = spent
            .checked_add(
                squad_store::accounting::reservation_micros(cost)
                    .map_err(|_| refusal("Invalid proof receipt cost."))?,
            )
            .ok_or_else(|| refusal("Proof cost overflow. Nothing authorized."))?;
        let valid = response.get("model").and_then(serde_json::Value::as_str) == Some(model)
            && response
                .get("id")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|s| !s.is_empty())
            && crate::ping::visible_content(&response).is_some_and(|text| probe.valid(text));
        if !valid || spent > maximum {
            return Err(refusal(
                "Proof did not satisfy the strict model, contract and cost checks. Nothing authorized.",
            ));
        }
    }
    let receipt = uuid::Uuid::new_v4().to_string();
    let token = receipt.clone();
    let model = model.to_owned();
    let scope = crate::ping::cache_scope(config);
    let metadata = fingerprint(metadata);
    let attempts = serde_json::to_string(
        &ledger
            .ledger
            .probes
            .values()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
    )
    .expect("IDs");
    schema(&ledger.ledger.store)?;
    let bindings = serde_json::to_string(&bindings).expect("model bindings");
    ledger.ledger.store.call(move |db| {
        db.execute(
            "INSERT INTO retirement_proofs VALUES (?,?,?,?,?,0,?,?,?,?)",
            params![
                token,
                model,
                scope,
                metadata,
                chrono::Utc::now().timestamp(),
                maximum,
                spent,
                attempts,
                bindings
            ],
        )?;
        Ok(())
    })?;
    Ok(receipt)
}

/// Validate ledger authority against the current inventory; metadata-only client
/// permissions and receipt strings in the roster are deliberately ignored.
pub fn approved_models(
    config: &SquadConfig,
    store: &Store,
    inventory: &Catalog,
) -> Result<BTreeSet<String>, RoomError> {
    schema(store)?;
    let scope = crate::ping::cache_scope(config);
    let minimum = chrono::Utc::now().timestamp() - readiness::TTL_SECONDS;
    let maximum = chrono::Utc::now().timestamp();
    let rows=store.call(move|db|{
        let mut query=db.prepare("SELECT model,metadata FROM retirement_proofs WHERE scope=? AND committed=1 AND created>=? AND created<=? AND spent_micros<=max_micros")?;
        Ok(query.query_map(params![scope,minimum,maximum],|row|Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?)
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, hash)| {
            inventory
                .get(&id)
                .filter(|model| fingerprint(model) == hash)
                .map(|_| id)
        })
        .collect())
}

/// Atomically save the roster and activate its exact pending proof. The JSON
/// roster is a projection; this transaction is authoritative across crashes.
pub fn commit_roster(
    config: &SquadConfig,
    roster: serde_json::Value,
    proof: Option<(&str, &str)>,
) -> Result<(), RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let _lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
        .map_err(|_| refusal("Close the room before changing its roster."))?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    schema(&store)?;
    let proof = proof.map(|(model, receipt)| (model.to_owned(), receipt.to_owned()));
    let scope = crate::ping::cache_scope(config);
    let selected = selected_models(config);
    let raw = serde_json::to_string(&roster).map_err(|_| refusal("Invalid saved roster"))?;
    store.call(move|db|{
        let tx=db.transaction()?;
        if let Some((model,token))=proof {
            let changed=tx.execute("UPDATE retirement_proofs SET committed=1 WHERE receipt=? AND model=? AND scope=? AND created>=? AND created<=? AND spent_micros<=max_micros",params![token,model,scope,chrono::Utc::now().timestamp()-readiness::TTL_SECONDS,chrono::Utc::now().timestamp()])?;
            if changed!=1 {return Err(squad_store::StoreError::Domain(ErrorCode::MODEL_UNAVAILABLE,"Keep receipt is invalid for this model, account or session. Nothing saved."));}
            let raw:String=tx.query_row("SELECT aliases_json FROM retirement_proofs WHERE receipt=?",[&token],|row|row.get(0))?;
            let aliases:std::collections::BTreeMap<String,String>=serde_json::from_str(&raw)?;
            for (alias,target) in aliases {
                if target==model && selected.contains(&alias) {
                    tx.execute("INSERT INTO retirement_bindings VALUES (?,?) ON CONFLICT(configured) DO UPDATE SET receipt=excluded.receipt",params![alias,token])?;
                }
            }
        }
        let mut query=tx.prepare("SELECT configured FROM retirement_bindings")?;
        let aliases=query.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;drop(query);
        for alias in aliases {
            if !selected.contains(&alias){tx.execute("DELETE FROM retirement_bindings WHERE configured=?",[alias])?;}
        }
        tx.execute("INSERT INTO retirement_roster VALUES (1,?) ON CONFLICT(id) DO UPDATE SET roster_json=excluded.roster_json",[raw])?;
        tx.commit()?;Ok(())
    })?;
    Ok(())
}

/// Read the transactionally saved roster, without requests or receipt activation.
pub fn saved_roster(directory: &std::path::Path) -> Result<Option<serde_json::Value>, RoomError> {
    let raw=read_metadata(directory,|db|{
        let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_roster')",[],|r|r.get(0))?;
        if !exists{return Ok(None);}
        Ok(db.query_row("SELECT roster_json FROM retirement_roster WHERE id=1",[],|r|r.get::<_,String>(0)).optional()?)
    })?.flatten();
    raw.map(|raw| {
        serde_json::from_str(&raw).map_err(|_| refusal("Saved retirement roster is unreadable."))
    })
    .transpose()
}

// Preflight reads must not migrate/create a database with default variables
// before open_configured_store can initialize the person's selected settings.
fn read_metadata<T>(
    directory: &std::path::Path,
    read: impl FnOnce(&rusqlite::Connection) -> squad_store::Result<T>,
) -> Result<Option<T>, RoomError> {
    let path = directory.join("squad.db");
    if !path.exists() {
        return Ok(None);
    }
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(squad_store::StoreError::from)?;
    Ok(Some(read(&db)?))
}

/// Ordinary roster changes may update an existing projection, but can never
/// activate a pending proof. This also preserves durable receipt authority when
/// the application rewrites its roster after opening the reviewed configuration.
pub fn update_saved_roster(
    directory: &std::path::Path,
    roster: &serde_json::Value,
) -> Result<(), RoomError> {
    let path = directory.join("squad.db");
    if !path.exists() {
        return Ok(());
    }
    let store = Store::open(path)?;
    let raw = serde_json::to_string(roster).map_err(|_| refusal("Invalid roster"))?;
    let selected = roster
        .get("members")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|member| member.get("model").and_then(serde_json::Value::as_str))
        .chain(roster.get("judge").and_then(serde_json::Value::as_str))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    store.call(move|db|{
        let tx=db.transaction()?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_roster')",[],|r|r.get(0))?;
        if exists {tx.execute("UPDATE retirement_roster SET roster_json=? WHERE id=1",[raw])?;}
        let has_bindings:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_bindings')",[],|r|r.get(0))?;
        if has_bindings {
            let mut query=tx.prepare("SELECT configured FROM retirement_bindings")?;
            let aliases=query.query_map([],|r|r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;drop(query);
            for alias in aliases {if !selected.contains(&alias){tx.execute("DELETE FROM retirement_bindings WHERE configured=?",[alias])?;}}
        }
        tx.commit()?;Ok(())
    })?;
    Ok(())
}

fn selected_models(config: &SquadConfig) -> BTreeSet<String> {
    config
        .agents
        .iter()
        .map(|a| a.model.clone())
        .chain(std::iter::once(config.judge.model.clone()))
        .collect()
}
fn capture_aliases(
    config: &SquadConfig,
    model: &str,
    ledger: &ProofLedger,
) -> Result<std::collections::BTreeMap<String, String>, RoomError> {
    let snapshot = ledger
        .ledger
        .store
        .call(|db| {
            Ok(db
                .query_row(
                    "SELECT snapshot_json FROM startup_resolution WHERE id=1",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .optional()?)
        })?
        .map(|raw| serde_json::from_str::<squad_agents::resolver::ResolutionSnapshot>(&raw))
        .transpose()
        .map_err(|_| refusal("Cannot read the saved binding before proving it."))?;
    let committed = bindings(&ledger.ledger.store)?;
    let mut aliases = std::collections::BTreeMap::new();
    for id in selected_models(config)
        .into_iter()
        .filter(|id| id != model && (id.starts_with('~') || id.ends_with("-latest")))
    {
        let cached = ledger
            .ledger
            .cached_alias(&config.openrouter_base_url, &id)?
            .is_some_and(|entry| entry.model.id == model);
        let saved = snapshot.as_ref().is_some_and(|snapshot| {
            snapshot
                .members
                .iter()
                .chain(std::iter::once(&snapshot.judge))
                .any(|seat| {
                    seat.configured == id
                        && seat
                            .model
                            .as_ref()
                            .is_some_and(|metadata| metadata.id == model)
                })
        });
        if cached || saved || committed.get(&id).is_some_and(|target| target == model) {
            aliases.insert(id, model.to_owned());
        }
    }
    Ok(aliases)
}
fn read_bindings(
    db: &rusqlite::Connection,
) -> squad_store::Result<std::collections::BTreeMap<String, String>> {
    let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_bindings')",[],|r|r.get(0))?;
    if !exists {
        return Ok(Default::default());
    }
    let mut query=db.prepare("SELECT b.configured,p.model FROM retirement_bindings b JOIN retirement_proofs p ON p.receipt=b.receipt WHERE p.committed=1")?;
    Ok(query
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<std::collections::BTreeMap<_, _>, _>>()?)
}
fn bindings(store: &Store) -> Result<std::collections::BTreeMap<String, String>, RoomError> {
    Ok(store.call(|db| read_bindings(db))?)
}
/// Metadata-only saved concrete choices. These disclose the selection but grant
/// no authority; the room independently validates the associated proof.
pub fn committed_bindings(
    directory: &std::path::Path,
) -> Result<std::collections::BTreeMap<String, String>, RoomError> {
    Ok(read_metadata(directory, read_bindings)?.unwrap_or_default())
}
/// Pin an explicit Keep to the exact approved identity, never to a later alias
/// target. Expired/drifted receipts return the canonical choices before probing.
pub(crate) async fn restore_pins(
    config: &mut SquadConfig,
    store: &Store,
    client: &squad_agents::openrouter::OpenRouterClient,
) -> Result<(), RoomError> {
    let selected = selected_models(config);
    let bindings = bindings(store)?
        .into_iter()
        .filter(|(id, _)| selected.contains(id))
        .collect::<std::collections::BTreeMap<_, _>>();
    if bindings.is_empty() {
        return Ok(());
    }
    let inventory = client
        .fetch_catalog()
        .await
        .ok()
        .and_then(|value| squad_agents::resolver::normalize_catalog(value).ok())
        .unwrap_or_default();
    let approved = approved_models(config, store, &inventory)?;
    for model in bindings.values() {
        if !approved.contains(model) {
            return Err(refusal(squad_agents::catalog::retirement::message(
                model,
                &squad_agents::catalog::retirement::reason(model)
                    .unwrap_or_else(|| "the saved Keep proof needs review".into()),
                inventory.contains_key(model),
            )));
        }
    }
    for member in &mut config.agents {
        if let Some(model) = bindings.get(&member.model) {
            member.model = model.clone();
        }
    }
    if let Some(model) = bindings.get(&config.judge.model) {
        config.judge.model = model.clone();
    }
    Ok(())
}

/// Previously discovered identities, read without a probe or reservation. Stale
/// retired bindings are disclosed conservatively; this is never authorization.
pub fn cached_bindings(
    config: &SquadConfig,
) -> Result<std::collections::BTreeMap<String, String>, RoomError> {
    let provider = &config.openrouter_base_url;
    let ids = selected_models(config)
        .into_iter()
        .filter(|id| id.starts_with('~') || id.ends_with("-latest"));
    Ok(read_metadata(&config.data_dir, |db| {
        let exists: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='alias_cache')",
            [],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(Default::default());
        }
        let mut found = std::collections::BTreeMap::new();
        for id in ids {
            let key = if id.starts_with('~') {
                id.clone()
            } else {
                format!("~legacy-free:{id}")
            };
            let raw = db
                .query_row(
                    "SELECT model_json FROM alias_cache WHERE provider=? AND alias=?",
                    params![provider, key],
                    |r| r.get::<_, String>(0),
                )
                .optional()?;
            if let Some(raw) = raw {
                let model: Model = serde_json::from_str(&raw)?;
                found.insert(id, model.id);
            }
        }
        Ok(found)
    })?
    .unwrap_or_default())
}

/// Accounted alias discovery for a destination not yet opened. Startup normally
/// discovers inside its progress/cancellation loop; navigation can prepare an
/// uncached saved alias here before metadata-only retirement inspection.
pub async fn prepare(
    config: &SquadConfig,
) -> Result<squad_agents::resolver::ResolutionSnapshot, RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let _lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
        .map_err(|_| refusal("Close the room before reviewing its roster."))?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let maximum = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| refusal("Invalid daily limit."))?;
    let mut persistence = crate::resolution::ResolutionPersistence::new(store.clone(), maximum)?;
    let client = crate::room::configured_client(config)?;
    let mut effective = config.clone();
    restore_pins(&mut effective, &store, &client).await?;
    squad_agents::resolver::resolve_persisted_with_progress(
        &client,
        &effective,
        u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
        &mut persistence,
        &|_| {},
    )
    .await
    .map_err(|error| refusal(error.to_string()))
}

/// Read committed approval evidence without creating or migrating the store.
/// Startup settings must be initialized only by configured room/proof opening.
pub fn approved_saved_models(
    config: &SquadConfig,
    inventory: &Catalog,
) -> Result<BTreeSet<String>, RoomError> {
    let scope = crate::ping::cache_scope(config);
    let maximum = chrono::Utc::now().timestamp();
    let minimum = maximum - readiness::TTL_SECONDS;
    let rows=read_metadata(&config.data_dir,|db|{
        let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_proofs')",[],|r|r.get(0))?;
        if !exists{return Ok(Vec::new());}
        let mut query=db.prepare("SELECT model,metadata FROM retirement_proofs WHERE scope=? AND committed=1 AND created>=? AND created<=? AND spent_micros<=max_micros")?;
        Ok(query.query_map(params![scope,minimum,maximum],|row|Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?)
    })?.unwrap_or_default();
    Ok(rows
        .into_iter()
        .filter_map(|(id, hash)| {
            inventory
                .get(&id)
                .filter(|model| fingerprint(model) == hash)
                .map(|_| id)
        })
        .collect())
}
