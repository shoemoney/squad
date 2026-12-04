//! Curated discovery candidates and short picker notes (2026-11-30).
pub struct Candidate {
    pub nick: &'static str,
    pub model: &'static str,
    pub note: Option<&'static str>,
}
include!(concat!(env!("OUT_DIR"), "/catalog_policy.rs"));

pub const fn catalog_models() -> &'static str {
    include_str!("catalog-models.json")
}
fn catalog_data() -> &'static serde_json::Value {
    static MODELS: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    MODELS.get_or_init(|| serde_json::from_str(catalog_models()).expect("packaged catalog"))
}
fn catalog_free_in(models: &serde_json::Value, id: &str) -> bool {
    models["data"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|model| model["id"] == id && crate::pricing_is_free(&model["pricing"]))
    })
}
pub fn catalog_free(id: &str) -> bool {
    catalog_free_in(catalog_data(), id)
}

/// Integration seam: catalog providers can replace this list without changing the picker.
#[derive(Clone, Debug)]
pub struct PickerCandidate {
    pub id: String,
    pub nick: String,
    pub free: bool,
    pub note: Option<String>,
    pub order: u32,
    pub hidden: bool,
}
pub fn picker_candidates() -> Vec<PickerCandidate> {
    picker_candidates_for(catalog_data())
}
fn picker_candidates_for(models: &serde_json::Value) -> Vec<PickerCandidate> {
    FREE_MODELS
        .iter()
        .map(|c| {
            (
                c.nick.to_owned(),
                c.model.to_owned(),
                catalog_free_in(models, c.model),
                c.note.map(str::to_owned),
            )
        })
        .chain(crate::config::DEFAULT_MODELS.iter().map(|(nick, id)| {
            (
                nick.to_lowercase(),
                (*id).to_owned(),
                catalog_free_in(models, id),
                picker_note(id).map(str::to_owned),
            )
        }))
        .enumerate()
        .map(|(order, (nick, id, free, note))| PickerCandidate {
            id,
            nick,
            free,
            note,
            order: order as u32,
            hidden: false,
        })
        .collect()
}

/// Built-in notes for paid defaults when discovery is unavailable.
pub fn picker_note(id: &str) -> Option<&'static str> {
    let id = id.trim_start_matches('~');
    PICKER_NOTES
        .iter()
        .find_map(|(model, note)| (*model == id).then_some(*note))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_labels_follow_changed_prices_in_either_default_list() {
        let mut models: serde_json::Value = serde_json::from_str(catalog_models()).unwrap();
        let free_id = FREE_MODELS[0].model;
        let paid_id = DEFAULT_MODELS[0].1;
        for row in models["data"].as_array_mut().unwrap() {
            if row["id"] == free_id {
                row["pricing"]["prompt"] = serde_json::json!("0.001");
            }
            if row["id"] == paid_id {
                row["pricing"] = serde_json::json!({"prompt":"0","completion":"0"});
            }
        }
        let candidates = picker_candidates_for(&models);
        assert!(!candidates.iter().find(|c| c.id == free_id).unwrap().free);
        assert!(candidates.iter().find(|c| c.id == paid_id).unwrap().free);
    }
    #[test]
    fn packaged_picker_labels_and_selectors_come_from_catalog_data() {
        let models: serde_json::Value = serde_json::from_str(catalog_models()).unwrap();
        let rows = models["data"].as_array().unwrap();
        for candidate in picker_candidates() {
            let model = rows
                .iter()
                .find(|row| row["id"] == candidate.id)
                .expect("selector absent from numeric catalog");
            assert_eq!(candidate.free, crate::pricing_is_free(&model["pricing"]));
        }
        assert!(rows.iter().any(|row| row["id"] == DEFAULT_FREE_JUDGE));
        for (_, replacement) in REPLACEMENTS {
            assert!(rows.iter().any(|row| row["id"] == *replacement));
        }
    }
}
