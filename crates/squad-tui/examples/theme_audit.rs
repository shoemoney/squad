//! Print every contrast adjustment from a published swatch to a true-colour role.
use squad_tui::{
    fx::{
        ColorTier,
        palette::{contrast_ratio, to_rgb},
    },
    theme::data::{BUILTINS, ROLES, builtin},
};
fn hex(c: ratatui::style::Color) -> String {
    let (r, g, b) = to_rgb(c).unwrap();
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn main() {
    println!(
        "# Contrast mapping adjustments\n\nGenerated with `cargo run -p squad-tui --example theme_audit`. Source swatches remain unchanged. Quantization to 256/16 colours is audited separately by `palette_safety`.\n\n| Theme | Role | Source | Readable shade | Minimum contrast |\n|---|---|---|---|---:|"
    );
    for (name, _, _) in BUILTINS {
        let data = builtin(name).unwrap();
        for role in ROLES
            .iter()
            .copied()
            .filter(|r| !["background", "surface", "selection"].contains(r))
        {
            let source = data.color(role);
            let color = data.foreground(role, ColorTier::TrueColor);
            if source == color {
                continue;
            }
            let backgrounds = if role == "selection_text" {
                vec!["selection"]
            } else {
                vec!["background", "surface"]
            };
            let ratio = backgrounds
                .iter()
                .map(|bg| contrast_ratio(to_rgb(color).unwrap(), to_rgb(data.color(bg)).unwrap()))
                .fold(f64::INFINITY, f64::min);
            println!(
                "| {name} | {role} | `{}` | `{}` | {ratio:.2}:1 |",
                hex(source),
                hex(color)
            );
        }
    }
}
