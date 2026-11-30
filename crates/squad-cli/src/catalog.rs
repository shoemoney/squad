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
