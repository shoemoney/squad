//! The bundled editor themes, as CSS custom properties for the browser.
//! A copy of the table in `crates/squad-ui/src/theme/builtins.rs` (that file is `include!`d privately
//! by squad-ui, so it cannot be imported). Phase 3 should export it from squad-ui and delete this copy.

const BUILTINS: &[(&str, bool, &str)] = &[
    (
        "dracula",
        false,
        "#282a36 #44475a #f8f8f2 #6272a4 #bd93f9 #ff5555 #f1fa8c #50fa7b #8be9fd #ff79c6 #8be9fd #ffb86c",
    ),
    (
        "gruvbox-dark",
        false,
        "#282828 #3c3836 #ebdbb2 #a89984 #fabd2f #fb4934 #fabd2f #b8bb26 #83a598 #d3869b #8ec07c #fe8019",
    ),
    (
        "gruvbox-light",
        true,
        "#fbf1c7 #ebdbb2 #3c3836 #665c54 #9d0006 #9d0006 #b57614 #79740e #076678 #8f3f71 #427b58 #af3a03",
    ),
    (
        "nord",
        false,
        "#2e3440 #3b4252 #eceff4 #d8dee9 #88c0d0 #bf616a #ebcb8b #a3be8c #81a1c1 #b48ead #8fbcbb #d08770",
    ),
    (
        "solarized-dark",
        false,
        "#002b36 #073642 #839496 #657b83 #268bd2 #dc322f #b58900 #859900 #268bd2 #6c71c4 #2aa198 #cb4b16",
    ),
    (
        "solarized-light",
        true,
        "#fdf6e3 #eee8d5 #657b83 #839496 #268bd2 #dc322f #b58900 #859900 #268bd2 #6c71c4 #2aa198 #cb4b16",
    ),
    (
        "tokyo-night",
        false,
        "#1a1b26 #24283b #c0caf5 #a9b1d6 #7aa2f7 #f7768e #e0af68 #9ece6a #7aa2f7 #bb9af7 #7dcfff #ff9e64",
    ),
    (
        "rose-pine",
        false,
        "#191724 #1f1d2e #e0def4 #908caa #c4a7e7 #eb6f92 #f6c177 #95b1ac #9ccfd8 #c4a7e7 #9ccfd8 #ebbcba",
    ),
    (
        "everforest-dark",
        false,
        "#2d353b #343f44 #d3c6aa #9da9a0 #a7c080 #e67e80 #dbbc7f #a7c080 #7fbbb3 #d699b6 #83c092 #e69875",
    ),
    (
        "kanagawa",
        false,
        "#1f1f28 #2a2a37 #dcd7ba #c8c093 #7e9cd8 #e46876 #e6c384 #98bb6c #7e9cd8 #957fb8 #7aa89f #ffa066",
    ),
    (
        "github-dark",
        false,
        "#0d1117 #151b23 #f0f6fc #9198a1 #388bfd #f85149 #d29922 #3fb950 #58a6ff #be8fff #79c0ff #db6d28",
    ),
    (
        "github-light",
        true,
        "#ffffff #f6f8fa #1f2328 #59636e #0969da #cf222e #9a6700 #1a7f37 #0969da #8250df #0550ae #bc4c00",
    ),
    (
        "catppuccin-mocha",
        false,
        "#1e1e2e #313244 #cdd6f4 #a6adc8 #cba6f7 #f38ba8 #f9e2af #a6e3a1 #89b4fa #f5c2e7 #94e2d5 #fab387",
    ),
    (
        "catppuccin-latte",
        true,
        "#eff1f5 #ccd0da #4c4f69 #6c6f85 #8839ef #d20f39 #df8e1d #40a02b #1e66f5 #ea76cb #179299 #fe640b",
    ),
    (
        "one-dark",
        false,
        "#282c34 #282c34 #abb2bf #828997 #61afef #e06c75 #e5c07b #98c379 #61afef #c678dd #56b6c2 #d19a66",
    ),
    (
        "monokai",
        false,
        "#272822 #414339 #f8f8f2 #99947c #f92672 #f44747 #e6db74 #a6e22e #66d9ef #ae81ff #66d9ef #fd971f",
    ),
];

/// Slot order of each theme string: background, surface, text, dim, accent, red, yellow, green,
/// blue, purple, cyan, orange.
const SLOTS: [&str; 12] = [
    "bg", "surface", "text", "dim", "accent", "red", "yellow", "green", "blue", "purple", "cyan",
    "orange",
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
    serde_json::json!({ "themes": list, "slots": SLOTS })
}
