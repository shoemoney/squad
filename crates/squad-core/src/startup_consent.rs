//! Historical room choices authorize startup probes independently of catalog refreshes.
use crate::resolution::ResolutionPersistence;
use rusqlite::OptionalExtension;
use squad_agents::resolver::{
    AliasCacheEntry, CatalogSnapshot, ProbeAttempt, ResolutionSnapshot, ResolutionStore,
};
use squad_store::{Store, StoreError};
use std::collections::BTreeMap;

type Choices = BTreeMap<String, BTreeMap<String, bool>>;
pub(crate) const REFUSAL: &str = "paid scan not approved; no model request was sent. Recommended: Retry scan (r) to review and approve paid checks. Other options: Back (Esc) to choose a free model or cancel setup";

pub(crate) struct ConsentStore {
    inner: ResolutionPersistence,
    store: Store,
    choices: Choices,
    first_open: bool,
    pub denied: std::collections::BTreeSet<String>,
}
fn snapshot_choices(snapshot: &ResolutionSnapshot) -> Choices {
    snapshot
        .members
        .iter()
        .chain(std::iter::once(&snapshot.judge))
        .map(|seat| {
            // An alias's identity request uses the alias price, not its resolved target.
            let model = snapshot.catalog.models.get(&seat.configured).or_else(|| {
                (!seat.configured.starts_with('~'))
                    .then_some(seat.model.as_ref())
                    .flatten()
            });
            let paid = model.is_some_and(|m| {
                squad_protocol::provider_price_ceiling(&m.pricing).is_some() && !m.is_free()
            });
            (
                seat.nick.clone(),
                BTreeMap::from([(seat.configured.clone(), paid)]),
            )
        })
        .collect()
}
fn read(store: &Store) -> squad_store::Result<(Choices, bool)> {
    store.call(|db| {
        let raw: Option<String> = db.query_row("SELECT snapshot_json FROM startup_resolution WHERE id=1", [], |r| r.get(0)).optional()?;
        let Some(raw) = raw else {
            let historical: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM models) OR EXISTS(SELECT 1 FROM work) OR EXISTS(SELECT 1 FROM events) OR EXISTS(SELECT 1 FROM attempts)", [], |r| r.get(0))?;
            return Ok((Choices::new(), !historical));
        };
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        let choices = if let Some(saved) = value.get("roomProbeChoices") {
            serde_json::from_value(saved.clone())?
        } else {
            snapshot_choices(&serde_json::from_value(value)?)
        };
        Ok((choices, false))
    })
}
fn save(store: &Store, choices: &Choices) -> squad_store::Result<()> {
    let raw = serde_json::to_string(choices)?;
    // An interrupted first alias scan must retain its free/paid choice even
    // before a complete catalog/roster snapshot can be committed.
    let initial = serde_json::json!({
        "catalog": {"fetched_at": 0, "models": {}}, "cached": false,
        "members": [], "judge": {"nick": "judge", "configured": "",
            "model": null, "error": "startup scan incomplete", "probes": [], "free": false},
        "diagnostics": [], "roomProbeChoices": choices,
    })
    .to_string();
    store.call(move |db| {
        db.execute("INSERT OR IGNORE INTO startup_resolution VALUES (1,?)", [initial])?;
        db.execute("UPDATE startup_resolution SET snapshot_json=json_set(snapshot_json,'$.roomProbeChoices',json(?)) WHERE id=1", [raw])?;
        Ok(())
    })
}
pub(crate) fn paid_allowed(
    store: &Store,
    seat: &squad_agents::resolver::PinnedModel,
) -> squad_store::Result<bool> {
    let (choices, _) = read(store)?;
    Ok(choices
        .values()
        .any(|models| models.get(&seat.configured) == Some(&true)))
}
pub(crate) fn approve(store: &Store, snapshot: &ResolutionSnapshot) -> squad_store::Result<()> {
    save(store, &snapshot_choices(snapshot))
}
impl ConsentStore {
    pub fn new(store: Store, max: i64) -> squad_store::Result<Self> {
        let inner = ResolutionPersistence::new(store.clone(), max)?;
        let (choices, first_open) = read(&store)?;
        // Freeze the previous snapshot before the resolver can replace it.
        if !first_open {
            save(&store, &choices)?;
        }
        Ok(Self {
            inner,
            store,
            choices,
            first_open,
            denied: Default::default(),
        })
    }
}
impl ResolutionStore for ConsentStore {
    type Error = StoreError;
    fn before_priced_probe(
        &mut self,
        nick: &str,
        configured: &str,
        attempt: u32,
        tokens: u32,
        pricing: &serde_json::Value,
    ) -> squad_store::Result<Option<serde_json::Value>> {
        if self.first_open {
            let paid = squad_protocol::provider_price_ceiling(pricing).is_some()
                && !squad_protocol::pricing_is_free(pricing);
            self.choices
                .entry(nick.into())
                .or_default()
                .insert(configured.into(), paid);
            save(&self.store, &self.choices)?;
        }
        if !squad_protocol::pricing_is_free(pricing)
            && !self.first_open
            && !self
                .choices
                .values()
                .any(|models| models.get(configured) == Some(&true))
        {
            self.denied.insert(nick.into());
            return Ok(None);
        }
        self.inner
            .before_priced_probe(nick, configured, attempt, tokens, pricing)
    }
    fn after_probe(
        &mut self,
        nick: &str,
        configured: &str,
        attempt: u32,
        probe: &ProbeAttempt,
    ) -> squad_store::Result<()> {
        self.inner.after_probe(nick, configured, attempt, probe)
    }
    fn cached_alias(
        &self,
        provider: &str,
        alias: &str,
    ) -> squad_store::Result<Option<AliasCacheEntry>> {
        self.inner.cached_alias(provider, alias)
    }
    fn save_alias(
        &mut self,
        provider: &str,
        alias: &str,
        entry: &AliasCacheEntry,
    ) -> squad_store::Result<()> {
        self.inner.save_alias(provider, alias, entry)
    }
    fn remove_alias(&mut self, provider: &str, alias: &str) -> squad_store::Result<()> {
        self.inner.remove_alias(provider, alias)
    }
    fn cached_catalog(&self) -> squad_store::Result<Option<CatalogSnapshot>> {
        self.inner.cached_catalog()
    }
    fn save_resolution(&mut self, snapshot: &ResolutionSnapshot) -> squad_store::Result<()> {
        if self.first_open {
            self.choices = snapshot_choices(snapshot);
            self.first_open = false;
        }
        self.inner.save_resolution(snapshot)?;
        save(&self.store, &self.choices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_first_alias_scan_retains_the_free_choice() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("room.db")).unwrap();
        let mut first = ConsentStore::new(store.clone(), 1_000_000).unwrap();
        assert!(
            first
                .before_priced_probe(
                    "a",
                    "~test/latest",
                    1,
                    16,
                    &serde_json::json!({"prompt":"0", "completion":"0"})
                )
                .unwrap()
                .is_some()
        );
        // No save_resolution: emulate startup being abandoned after identity probing.
        drop(first);
        let mut reopened = ConsentStore::new(store.clone(), 1_000_000).unwrap();
        assert!(
            reopened
                .before_priced_probe(
                    "a",
                    "~test/latest",
                    1,
                    16,
                    &serde_json::json!({"prompt":"0.000001", "completion":"0.000001"})
                )
                .unwrap()
                .is_none()
        );
        assert!(reopened.denied.contains("a"));
    }
}
