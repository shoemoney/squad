//! The bundled editor themes, as CSS custom properties for the browser.
//! The table is squad-ui's own (`squad_ui::theme::data::BUILTINS`), so the browser and the terminal share it.

use squad_ui::theme::data::BUILTINS;

/// Slot order of each theme string: background, surface, text, dim, accent, red, yellow, green,
/// blue, purple, cyan, orange.
const SLOTS: [&str; 12] = [
    "bg", "surface", "text", "dim", "accent", "red", "yellow", "green", "blue", "purple", "cyan",
    "orange",
];

/// The seven writer colours the terminal gives its members, as hex.
const SIGNATURES: [&str; 7] = [
    "#e0825a", "#a78bfa", "#19c39a", "#5b9bff", "#e6e9ef", "#ff4fa3", "#acd64c",
];

/// `GET /api/themes`: every bundled theme with a ready-to-use CSS block.
pub fn themes() -> serde_json::Value {
    let list: Vec<serde_json::Value> = BUILTINS
        .iter()
        .map(|(name, light, values)| {
            let colors: Vec<&str> = values.split_whitespace().collect();
            let css = colors
                .iter()
                .zip(SLOTS)
                .map(|(c, slot)| format!("--squad-{slot}:{c};"))
                .collect::<String>();
            serde_json::json!({
                "name": name,
                "light": light,
                "colors": colors,
                "css": format!("[data-theme=\"{name}\"]{{{css}}}"),
            })
        })
        .collect();
    serde_json::json!({
        "themes": list,
        "slots": SLOTS,
        // Writer colours, in the terminal's order, for the default dark and light looks.
        "signatures": SIGNATURES,
    })
}
