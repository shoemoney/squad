//! Production host for both saved-roster chooser surfaces.
use squad_agents::{
    openrouter::OpenRouterClient,
    resolver::{Catalog, ResolutionSnapshot},
};
use squad_protocol::SquadConfig;
use squad_tui::{
    retired_chooser::{Inventory, KeepProof, ModelChoice, PriceClass, RetirementBackend},
    session::RoomFuture,
};
use std::collections::{BTreeMap, BTreeSet};

pub struct Backend {
    aliases: BTreeMap<String, String>,
    original_classes: BTreeMap<String, bool>,
}
impl Backend {
    /// Read saved identities without probes. New alias discovery stays inside
    /// ordinary room opening, with its accounted progress and cancellation.
    pub async fn prepare(config: &SquadConfig) -> Result<Self, String> {
        let old = crate::sessions::saved_resolution(&config.data_dir).map_err(|e| e.message)?;
        let original_classes = crate::sessions::saved_classes(config).map_err(|e| e.message)?;
        let mut aliases = old.as_ref().map(aliases).unwrap_or_default();
        aliases.extend(squad_core::retirement::cached_bindings(config).map_err(|e| e.message)?);
        aliases.extend(
            squad_core::retirement::committed_bindings(&config.data_dir).map_err(|e| e.message)?,
        );
        Ok(Self {
            aliases,
            original_classes,
        })
    }
    pub(crate) async fn prepare_for_navigation(config: &SquadConfig) -> Result<Self, String> {
        let backend = Self::prepare(config).await?;
        let unknown = config
            .agents
            .iter()
            .map(|a| &a.model)
            .chain(std::iter::once(&config.judge.model))
            .any(|id| {
                (id.starts_with('~') || id.ends_with("-latest"))
                    && squad_agents::catalog::retirement::reason(id).is_none()
                    && !backend.aliases.contains_key(id)
            });
        if unknown {
            squad_core::retirement::prepare(config)
                .await
                .map_err(|e| e.message)?;
            return Self::prepare(config).await;
        }
        Ok(backend)
    }
    pub fn requires_review(&self, config: &SquadConfig) -> bool {
        config
            .agents
            .iter()
            .map(|a| &a.model)
            .chain(std::iter::once(&config.judge.model))
            .any(|id| {
                squad_agents::catalog::retirement::reason(id).is_some()
                    || self.aliases.get(id).is_some_and(|model| {
                        squad_agents::catalog::retirement::reason(model).is_some()
                    })
            })
    }
    pub fn proof_limit(config: &SquadConfig) -> f64 {
        // Existing explicit confirmation threshold, capped by the person's daily
        // limit, is displayed again before Keep. It is not permission by itself.
        config
            .budget
            .debate_confirm_usd
            .min(config.budget.daily_max_usd)
            .max(0.)
    }
}
fn aliases(snapshot: &ResolutionSnapshot) -> BTreeMap<String, String> {
    snapshot
        .members
        .iter()
        .chain(std::iter::once(&snapshot.judge))
        .filter(|seat| {
            seat.model
                .as_ref()
                .is_some_and(|model| seat.configured != model.id)
        })
        .filter_map(|seat| {
            seat.model
                .as_ref()
                .map(|m| (seat.configured.clone(), m.id.clone()))
        })
        .collect()
}
fn class(model: &squad_agents::resolver::Model) -> PriceClass {
    if model.is_free() {
        PriceClass::Free
    } else if squad_store::accounting::CatalogPrices::for_model(
        &model.id,
        &model.pricing,
        &model.supported_parameters,
    )
    .is_ok()
    {
        // Conservative upper band for individual paid choices. Relative paid
        // presets are computed separately by the model picker, never inferred here.
        PriceClass::Premium
    } else {
        PriceClass::Unknown
    }
}
impl RetirementBackend for Backend {
    fn inspect<'a>(&'a self, config: &'a SquadConfig) -> RoomFuture<'a, Result<Inventory, String>> {
        Box::pin(async move {
            let client = OpenRouterClient::from_config(config).map_err(|e| e.to_string())?;
            let (catalog,inspection_error)=match client.fetch_catalog().await
                .ok().and_then(|value|squad_agents::resolver::normalize_catalog(value).ok()) {
                Some(catalog)=>(catalog,None),
                None=>(Catalog::new(),Some("Current provider listing could not be confirmed. Pick a replacement after a rescan, or cancel; no proof sent.".to_owned())),
            };
            let approved_keeps = squad_core::retirement::approved_saved_models(config, &catalog)
                .map_err(|e| e.message)?;
            let mut models = catalog
                .values()
                .map(|m| ModelChoice {
                    id: m.id.clone(),
                    class: class(m),
                })
                .collect::<Vec<_>>();
            let mut unavailable_models = BTreeSet::new();
            let mut replacements = BTreeMap::new();
            let mut free_replacements_only = false;
            for configured in config
                .agents
                .iter()
                .map(|a| &a.model)
                .chain(std::iter::once(&config.judge.model))
            {
                let concrete = self.aliases.get(configured).unwrap_or(configured);
                let id = if squad_agents::catalog::retirement::reason(configured).is_some() {
                    configured
                } else {
                    concrete
                };
                if squad_agents::catalog::retirement::reason(id).is_none() {
                    if !catalog.is_empty()
                        && !catalog.contains_key(id)
                        && !id.starts_with('~')
                        && !id.ends_with("-latest")
                    {
                        unavailable_models.insert(id.clone());
                    }
                    continue;
                }
                let original_class = match self.original_classes.get(configured) {
                    Some(true) => PriceClass::Free,
                    Some(false) => PriceClass::Premium,
                    None => PriceClass::Unknown,
                };
                // Preserve truthful LIVE proof pricing. The committed class,
                // rather than a provisional scan, controls default replacements.
                if let Some(current) = catalog.get(id)
                    && original_class != PriceClass::Premium
                    && !current.is_free()
                {
                    free_replacements_only = true;
                }
                // An absent provider model must never become a Keep candidate.
                if let Some(target) = squad_agents::catalog::retirement::replacement(id)
                    .filter(|target| catalog.contains_key(*target))
                {
                    replacements.insert(id.clone(), target.to_owned());
                }
            }
            if free_replacements_only {
                models.retain(|model| {
                    model.class == PriceClass::Free
                        || squad_agents::catalog::retirement::reason(&model.id).is_some()
                });
            }
            Ok(Inventory {
                models,
                aliases: self.aliases.clone(),
                replacements,
                unavailable_models,
                approved_keeps,
                keep_unavailable: inspection_error,
                proof_budget_usd: Some(Self::proof_limit(config)),
            })
        })
    }
    fn prove<'a>(
        &'a self,
        config: &'a SquadConfig,
        model: &'a str,
        max_usd: f64,
    ) -> RoomFuture<'a, Result<KeepProof, String>> {
        Box::pin(async move {
            if !max_usd.is_finite() || max_usd < 0. || max_usd > Self::proof_limit(config) {
                return Err("Proof maximum exceeds the displayed personal limit.".into());
            }
            let receipt = squad_core::prove_retired(
                config,
                model,
                squad_core::retirement::RetiredProofStart {
                    run_id: squad_protocol::WorkId::new().to_string(),
                    caller_ceiling_usd: max_usd,
                    approval: None,
                },
            )
            .await
            .map_err(|e| e.message)?;
            Ok(KeepProof {
                model: model.into(),
                receipt,
            })
        })
    }
    fn commit<'a>(
        &'a self,
        config: &'a SquadConfig,
        proof: Option<&'a KeepProof>,
    ) -> RoomFuture<'a, Result<(), String>> {
        Box::pin(async move {
            if let Some(proof) = proof {
                let selected = config
                    .agents
                    .iter()
                    .map(|a| &a.model)
                    .chain(std::iter::once(&config.judge.model))
                    .any(|id| id == &proof.model || self.aliases.get(id) == Some(&proof.model));
                if !selected {
                    return Err("Proof does not match a selected model. Nothing saved.".into());
                }
            }
            let client = OpenRouterClient::from_config(config).map_err(|e| e.to_string())?;
            let current =
                squad_agents::resolver::normalize_catalog(client.fetch_catalog().await.map_err(
                    |_| "Cannot confirm prices before saving; no decision saved.".to_owned(),
                )?)
                .map_err(|e| e.to_string())?;
            let mut classes = BTreeMap::new();
            for id in config
                .agents
                .iter()
                .map(|a| &a.model)
                .chain(std::iter::once(&config.judge.model))
            {
                let concrete = self.aliases.get(id).unwrap_or(id);
                if let Some(model) = current.get(concrete) {
                    classes.insert(id.clone(), model.is_free());
                }
            }
            let paid = classes.values().any(|free| !*free)
                || classes.len()
                    < config
                        .agents
                        .iter()
                        .map(|a| &a.model)
                        .chain(std::iter::once(&config.judge.model))
                        .collect::<std::collections::BTreeSet<_>>()
                        .len();
            let mut roster = crate::sessions::roster_value(config, paid).map_err(|e| e.message)?;
            roster["price_classes"] = serde_json::to_value(classes).map_err(|e| e.to_string())?;
            squad_core::retirement::commit_roster(
                config,
                roster,
                proof.map(|p| (p.model.as_str(), p.receipt.as_str())),
            )
            .map_err(|e| e.message)?;
            // The SQLite transaction already made both decisions durable. A
            // projection error cannot turn success into a false failed commit.
            if let Err(error) = crate::sessions::remember_selected_config(config, paid) {
                tracing::warn!(%error,"Roster JSON projection could not be written; ledger retained");
            }
            Ok(())
        })
    }
}
