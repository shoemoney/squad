# 📚 Squad themes

Open `/theme` or **Themes** in the command palette. Up/Down previews immediately;
Enter keeps the choice and saves it; Esc restores the complete previous palette.
Your composer, pending plans and work stay intact. Ctrl+C cancels active work; while idle it exits the room.

`--theme <name>` takes precedence over `SQUAD_THEME`, then the saved choice in
`<config-root>/theme`. With no choice, `auto` uses the terminal's OSC 11 reply,
then `COLORFGBG`, then dark. Setup never asks a theme question.
`NO_COLOR=1` overrides every choice with mono. `squad theme list` lists built-ins
and local files without needing credentials or opening a room.

## 📚 Credits

Palette sources and licence declarations were checked on 2026-12-01. Hex values
are stored in `crates/squad-tui/src/theme/builtins.rs`. One Dark publishes HSL;
its values are converted to sRGB by rounding each channel to the nearest byte.
Upstream licence notices are retained in [docs/licenses/themes](docs/licenses/themes).

| Name | Published palette | Licence |
|---|---|---|
| `dark`, `light`, `mono` | Squad's original palettes | Squad's Apache-2.0 licence |
| `dracula` | [Dracula Theme](https://github.com/dracula/dracula-theme#color-palette) | [MIT](https://github.com/dracula/dracula-theme/blob/master/LICENSE) |
| `gruvbox-dark`, `gruvbox-light` | [morhetz/gruvbox colors](https://github.com/morhetz/gruvbox/blob/master/colors/gruvbox.vim) | [MIT/X11 declaration](https://github.com/morhetz/gruvbox#license) |
| `nord` | [Nord CSS](https://github.com/nordtheme/nord/blob/develop/src/nord.css) | [MIT](https://github.com/nordtheme/nord/blob/develop/license) |
| `catppuccin-mocha`, `catppuccin-latte` | [Catppuccin palette.json](https://github.com/catppuccin/palette/blob/main/palette.json) | [MIT](https://github.com/catppuccin/palette/blob/main/LICENSE) |
| `solarized-dark`, `solarized-light` | [Solarized values](https://github.com/altercation/solarized#the-values) | [MIT](https://github.com/altercation/solarized/blob/master/LICENSE) |
| `tokyo-night` | [Tokyo Night night](https://github.com/folke/tokyonight.nvim/blob/main/lua/tokyonight/colors/night.lua), [inherited storm palette](https://github.com/folke/tokyonight.nvim/blob/main/lua/tokyonight/colors/storm.lua) | [Apache-2.0](https://github.com/folke/tokyonight.nvim/blob/main/LICENSE) |
| `one-dark` | [Atom One Dark HSL](https://github.com/atom/one-dark-syntax/blob/master/styles/colors.less) | [MIT](https://github.com/atom/one-dark-syntax/blob/master/LICENSE.md) |
| `monokai` | [VS Code's original Monokai adaptation](https://github.com/microsoft/vscode/blob/main/extensions/theme-monokai/themes/monokai-color-theme.json), based on Wimer Hazenberg's original | [MIT, Microsoft](https://github.com/microsoft/vscode/blob/main/LICENSE.txt) |
| `rose-pine` | [Rosé Pine main palette](https://github.com/rose-pine/neovim/blob/main/lua/rose-pine/palette.lua) | [MIT](https://github.com/rose-pine/neovim/blob/main/LICENSE) |
| `everforest-dark` | [Everforest medium dark](https://github.com/sainnhe/everforest/blob/master/autoload/everforest.vim) | [MIT](https://github.com/sainnhe/everforest/blob/master/LICENSE) |
| `kanagawa` | [Kanagawa Wave palette](https://github.com/rebelot/kanagawa.nvim/blob/master/lua/kanagawa/colors.lua) | [MIT](https://github.com/rebelot/kanagawa.nvim/blob/master/LICENSE) |
| `github-dark`, `github-light` | [Primer dark](https://github.com/primer/primitives/blob/main/src/tokens/base/color/dark/dark.json5), [light](https://github.com/primer/primitives/blob/main/src/tokens/base/color/light/light.json5) | [MIT](https://github.com/primer/primitives/blob/main/LICENSE) |

All requested theme families are included. Monokai uses the MIT VS Code
adaptation of the original palette. **Monokai Pro is not included**: its
[licence](https://monokai.pro/license) prohibits redistribution. It is a separate
product from the original Monokai palette.

## 📚 Role mapping and contrast

A theme supplies background, surface, border, text, dim text, accent, selection,
selection text, success, warning, error, info (the menu icon column), free/paid tags, code, diff added/
removed, heading, link, suggested-path trail and twelve member colours.
Signature colours lead the member list; additional slots use distinct swatches and tonal variations of the palette. Nick labels remain the primary identity;
small palettes and ANSI-16 repeat hues, so no member relies on colour alone.

The original dark/light/mono palettes retain their terminal-default backgrounds
and existing styles. Editor themes paint their own backgrounds. Error, warning
and success start from each palette's red, yellow and green (Rosé Pine's leaf
is green). Syntax colours are resolved to the nearest semantic swatch.

Every text role must reach 4.5:1 on both background and surface; borders need
3:1. Selection text is tested against selection. If a source swatch fails, the
role mapping moves its OKLCH lightness to the closest readable shade; the
published palette data is unchanged. This applies particularly to Solarized's
base text and accents, Dracula's comments/red on its surface, Gruvbox light's
yellow/green, One Dark's quiet text, Monokai's comments, Nord's red, and Kanagawa's
muted violet. The safety test audits every role in every editor theme, not just
these examples. [Exact source-to-role adjustments](docs/reports/theme-evidence/mapping-adjustments.md) list every changed text/border swatch and its resulting minimum contrast.

Without true colour, each foreground uses the nearest readable entry in the
256-colour or standard ANSI-16 table. ANSI-16 backgrounds use black or white so
rounding a dark panel to grey cannot destroy contrast. Selection uses the opposite black/white pair, plus the cursor and bold emphasis, in this constrained tier. Quantization may
merge member hues; names and roster order still distinguish every member.
The application cannot control a terminal's customized ANSI colour table.
Mono clears all colours while retaining emphasis, underlines and focus.

## 📚 Your own theme

The config root is `$XDG_CONFIG_HOME/squad`, otherwise `~/.config/squad` on Linux
or `~/Library/Application Support/squad` on macOS.

```sh
squad theme new my-theme --from dracula
# Edit <config-root>/themes/my-theme.toml
squad --theme my-theme
```

The starter includes every role and twelve member colours. It never overwrites
an existing file. Names contain lowercase letters, digits, hyphens or underscores.
Built-in names cannot be replaced by local files.

```toml
inherits = "dracula" # any built-in palette; no custom-to-custom inheritance
light = false
accent = "#bd93f9"
# Other roles are optional when inherits is present.
```

All colours are quoted six-digit `#RRGGBB` strings. Supported colour keys are
`background`, `surface`, `border`, `text`, `dim_text`, `accent`, `selection`,
`selection_text`, `success`, `warning`, `error`, `info`, `free`, `paid`, `code`,
`diff_added`, `diff_removed`, `heading`, `link`, `trail`; `members` is an array
of exactly twelve colour strings. `light` is an optional boolean; when omitted,
the background determines the dark/light group and basic-terminal mapping. Without `inherits`,
every colour key and the member array is required. Unknown keys, invalid values,
bad TOML and missing parents name the file and line in the diagnostic.
Unreadable custom backgrounds are rejected. A failed startup load falls back to
the detected dark/light default (or mono) with a notice; a failed preview retains the last readable theme. Choose
another with Up/Down or restore with Esc.

## 📚 Evidence

Run `scripts/onramp-evidence.py --themes --output docs/reports/theme-evidence`.
It captures actual 80×24 terminal windows for the start menu, streamed Markdown
and fenced code, a result's “Now what?” menu, and the theme picker in every
built-in theme. The [screenshot grid](docs/reports/theme-evidence/grid.md)
links every full-size PNG and its terminal text.

## 🎨 Choosing and saving a palette

```mermaid
flowchart TD
    Input[Theme selection] --> Override{NO_COLOR nonempty?}
    Override -->|Yes| Mono[Monochrome]
    Override -->|No| Resolve[CLI, environment, saved theme, then auto]
    Resolve --> Preview[Picker previews palette]
    Preview -->|Enter| Save[Save selection]
    Preview -->|Esc| Restore[Restore previous palette]
```

| Command | Result |
| --- | --- |
| `squad theme list` | List built-in and local choices without a room |
| `squad theme new NAME --from BUILTIN` (default `dracula`) | Create a complete editable TOML file, refusing overwrite |
| `squad --theme NAME` | Use a theme for this launch |
| `/theme` | Preview and save from the room |

`auto` is a selection mode, not a custom-theme inheritance parent. `dark`, `light`
and `mono` are also valid built-in parents. The built-in
palette list above includes `dark`, `light` and `mono` alongside the editor palettes.
