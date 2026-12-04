//! Explicit Keep proofs. Roster files cannot grant authority: only a committed,
//! accounted receipt in this session's ledger can pass either runtime gate.
use crate::{RoomError, ping::ProofLedger};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use squad_agents::{
    readiness::{self, Probe},
    resolver::{Catalog, Model},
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
            max_micros INTEGER NOT NULL, spent_micros INTEGER NOT NULL, attempts_json TEXT NOT NULL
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

/// Run four existing strict contest contracts only after explicit consent to
/// this model and finite maximum. No retries/repair; every call uses the ordinary
/// durable budget ledger. A successful receipt is pending until roster commit.
pub async fn prove_retired(
    config: &SquadConfig,
    model: &str,
    max_usd: f64,
) -> Result<String, RoomError> {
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
        if daily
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
    ledger.ledger.store.call(move |db| {
        db.execute(
            "INSERT INTO retirement_proofs VALUES (?,?,?,?,?,0,?,?,?)",
            params![
                token,
                model,
                scope,
                metadata,
                chrono::Utc::now().timestamp(),
                maximum,
                spent,
                attempts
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
    let raw = serde_json::to_string(&roster).map_err(|_| refusal("Invalid saved roster"))?;
    store.call(move|db|{
        let tx=db.transaction()?;
        if let Some((model,token))=proof {
            let changed=tx.execute("UPDATE retirement_proofs SET committed=1 WHERE receipt=? AND model=? AND scope=? AND created>=? AND created<=? AND spent_micros<=max_micros",params![token,model,scope,chrono::Utc::now().timestamp()-readiness::TTL_SECONDS,chrono::Utc::now().timestamp()])?;
            if changed!=1 {return Err(squad_store::StoreError::Domain(ErrorCode::MODEL_UNAVAILABLE,"Keep receipt is invalid for this model, account or session. Nothing saved."));}
        }
        tx.execute("INSERT INTO retirement_roster VALUES (1,?) ON CONFLICT(id) DO UPDATE SET roster_json=excluded.roster_json",[raw])?;
        tx.commit()?;Ok(())
    })?;
    Ok(())
}

/// Read the transactionally saved roster, without requests or receipt activation.
pub fn saved_roster(directory: &std::path::Path) -> Result<Option<serde_json::Value>, RoomError> {
    let path = directory.join("squad.db");
    if !path.exists() {
        return Ok(None);
    }
    let store = Store::open(path)?;
    let raw=store.call(|db|{
        let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_roster')",[],|r|r.get(0))?;
        if !exists{return Ok(None);}
        Ok(db.query_row("SELECT roster_json FROM retirement_roster WHERE id=1",[],|r|r.get::<_,String>(0)).optional()?)
    })?;
    raw.map(|raw| {
        serde_json::from_str(&raw).map_err(|_| refusal("Saved retirement roster is unreadable."))
    })
    .transpose()
}

/// Accounted alias preparation before the metadata-only chooser inspection.
/// This boundary may resolve an alias, but cannot call a known retired target.
pub async fn prepare(
    config: &SquadConfig,
) -> Result<squad_agents::resolver::ResolutionSnapshot, RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let _lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
        .map_err(|_| refusal("Close the room before reviewing its roster."))?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let maximum = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| refusal("Invalid daily limit."))?;
    let mut persistence = crate::resolution::ResolutionPersistence::new(store, maximum)?;
    squad_agents::resolver::resolve_persisted_with_progress(
        &crate::room::configured_client(config)?,
        config,
        u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
        &mut persistence,
        &|_| {},
    )
    .await
    .map_err(|error| refusal(error.to_string()))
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
    store.call(move|db|{
        let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retirement_roster')",[],|r|r.get(0))?;
        if exists {db.execute("UPDATE retirement_roster SET roster_json=? WHERE id=1",[raw])?;}
        Ok(())
    })?;
    Ok(())
}
