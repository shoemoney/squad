# Squad themes

Pick a theme when you start Squad. There is no in-app picker.

```sh
squad theme list               # built-in and local themes; needs no credentials
squad --theme dracula          # use one for this run
SQUAD_THEME=nord squad         # or set it in the environment or Squad's env file
```

The choice is read in this order: `--theme <name>`, then `SQUAD_THEME` in the
process environment, then a `SQUAD_THEME=` line in Squad's env file (the same
file your key is read from), then the contents of the file `<config-root>/theme`
(Squad only reads that file; it never writes it, so create it yourself if you
want a default). With no choice, or `auto`, Squad uses `COLORFGBG`,
then dark. Setup never asks a theme question.
`NO_COLOR=1` (any non-empty value) overrides every choice with mono.
`SQUAD_THEME=mono` also gives mono. `squad theme new` creates your own theme
file (see below).

## Credits

Palette sources and licence declarations were checked on 2026-12-01. Hex values
are stored in `crates/squad-ui/src/theme/builtins.rs`. One Dark publishes HSL;
its values are converted to sRGB by rounding each channel to the nearest byte.
Its panel colour is the editor's background lightened by 8%, as that theme does
for a selected gutter line.
Follow the licence links in the table for each upstream notice.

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

## Role mapping and contrast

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
muted violet. `crates/squad-ui/tests/theme_contrast.rs` checks every role in every
built-in theme at each colour depth, and `theme_files.rs` beside it checks theme
files.

With 256 colours, each foreground uses the nearest readable entry in that table.
With only 16, soft colours would round into each other, so every theme uses the
same hand-picked colours for its dark or light group, on a black or white
background; pure black or white in a theme stays plain. Selection uses the
opposite black/white pair, plus the cursor and bold emphasis. Member hues may
repeat; names and roster order still distinguish every member.
The application cannot control a terminal's customized ANSI colour table.
Mono clears all colours while retaining emphasis, underlines and focus.

## Your own theme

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
inherits = "dracula" # any built-in; no custom-to-custom inheritance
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
Backgrounds that are unreadable in 24-bit or 256 colours are rejected. If a named theme cannot be loaded, Squad falls back to
the detected dark/light default (or mono) and says why on the start menu.
