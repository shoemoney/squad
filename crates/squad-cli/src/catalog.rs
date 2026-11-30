//! Plain terminal output for credential-free discovery; no interactive screen.
use squad_agents::catalog::LoadedCatalog;
use std::fmt::Write;

pub fn render(catalog: &LoadedCatalog) -> String {
    let mut text = format!("{}\n", catalog.status);
    for candidate in &catalog.candidates {
        let judge = if candidate.recommended_judge {
            " [judge]"
        } else {
            ""
        };
        let _ = writeln!(text, "{}  FREE{judge}", candidate.model_id);
        if let Some(note) = &candidate.note {
            let _ = writeln!(text, "  {note}");
        }
    }
    text
}

/// Preserve familiar nicknames; new public IDs receive unique valid local names.
pub fn picker_candidates(catalog: &LoadedCatalog) -> Vec<squad_protocol::roster::PickerCandidate> {
    let defaults = squad_protocol::roster::picker_candidates();
    let mut used = defaults
        .iter()
        .filter(|c| !c.free)
        .map(|c| c.nick.clone())
        .collect::<std::collections::BTreeSet<_>>();
    let mut result = Vec::new();
    for (i, model) in catalog.candidates.iter().enumerate() {
        let known = defaults.iter().find(|c| c.id == model.model_id);
        let mut nick = known
            .map(|c| c.nick.clone())
            .unwrap_or_else(|| format!("free{}", i + 1));
        while used.contains(&nick) {
            nick.push('x');
        }
        used.insert(nick.clone());
        result.push(squad_protocol::roster::PickerCandidate {
            id: model.model_id.clone(),
            nick,
            free: model.free,
            note: model.note.clone(),
            order: i as u32,
            hidden: false,
        });
    }
    result.extend(defaults.into_iter().filter(|c| !c.free));
    result
}

/// Custom providers use local catalog copies, keeping offline rooms offline.
pub async fn for_setup(
    options: &squad_protocol::config::LoadOptions,
    environment: &std::collections::BTreeMap<String, String>,
    base: &str,
) -> LoadedCatalog {
    let effective = squad_protocol::config::EffectiveEnvironment::load(options, environment);
    let root = effective
        .data_dir(options)
        .unwrap_or_else(|_| options.working_dir.clone());
    let mut load = squad_agents::catalog::LoadOptions::new(root);
    load.enabled =
        effective.catalog_enabled() && base.trim_end_matches('/') == "https://openrouter.ai/api/v1";
    squad_agents::catalog::load(&load).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picker_uses_discovered_inventory_without_resurrecting_retired_free_models() {
        let catalog = LoadedCatalog {
            candidates: vec![squad_agents::catalog::Candidate {
                model_id: "new/model:free".into(),
                free: true,
                note: None,
                order: None,
                hidden: false,
                recommended_judge: true,
            }],
            status: squad_agents::catalog::Status::Disabled { count: 1 },
        };
        let picker = picker_candidates(&catalog);
        assert_eq!(picker.iter().filter(|c| c.free).count(), 1);
        assert_eq!(picker[0].id, "new/model:free");
        assert!(picker[0].note.is_none());
        assert!(
            picker[0]
                .nick
                .parse::<squad_protocol::config::Nick>()
                .is_ok()
        );
        assert!(
            !picker
                .iter()
                .any(|c| c.id == squad_protocol::roster::FREE_MODELS[0].model)
        );
        assert!(picker.iter().any(|c| !c.free));
    }
}
