# Squad v0.8 theme implementation report

Branch: `feat/v0.8.0-themes`. Frozen product source: `cae1d0a170890a8094fe1dee97ac343abad58d89`.
The evidence/documentation commit follows this source commit; the final branch head is in the handoff.

## Validation

**Full gate exit 0: 2,736 reported test passes, 0 failures, 15 ignored. Formatting and Clippy passed with warnings denied.** Totals sum Cargo test-result summaries; subprocess entry points/manual measurements retain their existing ignored status.

The exact gate used eight Cargo jobs, the shared compiler cache, and default parallel test execution:

```sh
CARGO_BUILD_JOBS=8 env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

[Gate log](full-gate.log) · [capture binary provenance](binary.json) · [targeted recovery checks](targeted-recovery.log) · [capture manifest](index.json) · [capture cleanup](cleanup.json).
Python evidence-driver checks: **4 passed**. No test was disabled or weakened.

The direct contrast audit checks **2,736 role/member combinations** (16 editor variants × 3 colour tiers × 57 pairs).
Text, dim text, tags, Markdown/diff roles and all twelve members meet 4.5:1 on their drawn backgrounds; borders meet 3:1.
Rendered checks cover all 19 built-ins at 80×24, including selections, grouped menus, the suggested trail and aligned icon column.
Mono emits no colour codes. Tests also cover custom-file diagnostics, inheritance, saving, invalid-preview recovery, live Markdown styling, restored automatic mode, and preserving drafts/pending paid work.
Legacy cell snapshots compare foregrounds, backgrounds and modifiers for dark/light/mono at all four colour depths against unmodified integration `d30852e0`.
That baseline includes integration's intentional mono focus-label change to bold; selected rows remain reversed.

The original canonical recovery PTY and both guided/expert PRD chain/resume PTYs pass with their original deadlines.
The result-menu suite has 23 passing tests, including late-state ownership and saving/readiness regressions.

## Built-ins, sources and licences

Official palette and licence files were checked on 2026-12-01. Full upstream notices are in [docs/licenses/themes](../../licenses/themes).
One Dark's published HSL is converted to sRGB bytes with nearest-channel rounding.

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

All requested theme families are included. `monokai` is Microsoft's MIT adaptation of Wimer Hazenberg's original palette.
Monokai Pro is a separate proprietary product whose licence prohibits redistribution; it is not included.

Published source swatches stay unchanged. When a source swatch fails a drawn pair, the semantic mapping adjusts emitted OKLCH lightness; 256/16-colour mappings choose the nearest readable foreground.
[Exact source-to-role adjustments](mapping-adjustments.md) record every adjusted text/border role and its resulting contrast.
Common repairs include Solarized base text/accents, Dracula comments/red on its surface, Gruvbox light yellow/green, Nord red, One Dark quiet text and Kanagawa muted violet.
ANSI-16 uses black/white surfaces and the opposite selection pair. Terminal-customized ANSI tables remain outside the app's control.
Small palettes and reduced colour tiers can merge member hues; names and roster order always identify members.

## User themes and choosing

The config root is `$XDG_CONFIG_HOME/squad` when XDG_CONFIG_HOME is absolute, otherwise `~/.config/squad` on Linux or `~/Library/Application Support/squad` on macOS.
Files are `<config-root>/themes/<name>.toml`; names use lowercase letters, digits, hyphens or underscores and cannot replace built-ins.

```sh
squad theme list
squad theme new my-theme --from dracula
squad --theme my-theme
```

The starter writes every role and twelve member colours without overwriting an existing file.
A minimal inherited file is:

```toml
inherits = "dracula"
accent = "#bd93f9"
# light = false  # optional; otherwise inferred from background
```

Colours are quoted six-digit `#RRGGBB` values. Roles are `background`, `surface`, `border`, `text`, `dim_text`, `accent`, `selection`, `selection_text`, `success`, `warning`, `error`, `info`, `free`, `paid`, `code`, `diff_added`, `diff_removed`, `heading`, `link`, and `trail`.
`members` is exactly twelve colour strings. Without `inherits`, every colour role and `members` is required.
Inheritance accepts built-ins only. Unknown roles, bad types/hex, malformed TOML and missing parents identify the file and line, including quoted/escaped keys.
An invalid startup file falls back to detected dark/light (or mono) with a notice; an invalid preview retains the last readable palette and offers another selection or Esc.

`--theme` overrides `SQUAD_THEME`, then the saved `<config-root>/theme` choice. `NO_COLOR` forces mono.
Automatic first run uses the existing OSC 11 owner with a short timeout and COLORFGBG fallback, then dark; the wizard asks no theme question.
`/theme` and the command palette's Themes entry open the shared-menu picker. Up/Down previews, Enter keeps/persists, Esc restores the full previous theme and automatic/manual state.
Session switches retain the selected theme. Named themes own their backgrounds; capability replies cannot replace an active preview.

## Picker at 80×24

The following is actual terminal text from the final dark capture. All 19 built-ins and three group labels fit, with the control line visible:

```text
Themes · live preview
Dark
  catppuccin-mocha
> dark
  dracula
  everforest-dark
  github-dark
  gruvbox-dark
  kanagawa
  monokai
  nord
  one-dark
  rose-pine
  solarized-dark
  tokyo-night
Light
  catppuccin-latte
  github-light
  gruvbox-light
  light
  solarized-light
Mono
  mono
↑/↓ preview · Enter keep · Esc restore previous
```

## Screenshot review

**76/76 cases reached; all 76 final PNGs personally inspected.** The [per-theme review](visual-review.md) and [image hashes](visual-review.json) record the complete matrix. Text/code, selections, names/hues, group labels, trail, icons and controls are readable. The picker has one selection marker and no underlying composer caret.

The [complete screenshot grid](grid.md) contains four real 80×24 xterm captures per built-in: start, a room with streamed Markdown/code, Now what, and the picker.
The README Themes section includes a six-theme sample grid and links to this full matrix.
Original PNGs, terminal text and ANSI cells are retained. Review contact sheets only combined the four original PNGs at native resolution; no captured image was edited or reconstructed.
Provider content and charges are synthetic loopback fixtures. No real credentials or paid calls were used.

## Integration and additional fixes

`origin/integration/v0.8.0` at `d30852e071130f5146ecf025bb01ac2faba5b292` was merged before the final gate.
The narrow trail/icon presentation stage was implemented here while the integration worker handled separate engine repairs.
Shared menu groups use `heading`, the suggested path uses `trail`, and the aligned two-cell icon column uses `info`; selections use selection roles.
Fixed production swatches live in the theme module. Dynamic colour interpolation/highlighter input is mapped through the active palette; tests retain literal expectations.

The full gate also exposed a stale restored result menu masking newer ordinary work. The UI now checks the newest user message or a scripted admission's first state before automatically restoring a result menu after snapshot receipt. Explicitly reopening historical saved plans remains available.
Workflow controls preserve the result; a late state update cannot cover a newer question. Ask/Patch results retain their message identity and saved provenance.
Saving menus expose only leaving until follow-up actions are ready, preventing ignored early keys.
Visual review exposed the composer caret over the picker; it is now hidden while the picker is open.
Help/examples, local command completion inventories and the contextual PRD binding were completed without weakening paid-dispatch or draft-preservation checks.

## Cleanup and next step

The private capture tmux server is gone, xterm was reaped, and the mock fixture was deliberately terminated (exit -15), as recorded in cleanup.json. `cargo clean` completed successfully: **Removed 18063 files, 196.1GiB total**. The shared compiler cache remained enabled. [Cleanup log](cargo-clean.log).

Use `/theme` to choose a palette, or run the starter command above to make a custom one. No further approval is required.

verified
