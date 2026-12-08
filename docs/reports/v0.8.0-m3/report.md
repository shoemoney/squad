# Squad v0.8.0 M3: start menu and expert mode

The start menu opens an idle room on Build a plan / Break something / Just chat, with Build selected. Mode selection, material input and participant selection have back controls and routes to normal commands. Fresh empty rooms use the approved expanded screen. Resumed rooms keep their transcript visible and put the same three choices on a compact line; incoming work dismisses it. This preserves replies that finish recovering before the TUI opens. The generated command goes through `App::submit()` and the existing parser/admission path with `preconfirmed: false`; budget and reservation behavior is unchanged.

The menu accepts pasted material and `file:<path>` (regular UTF-8 files up to 64 KiB). Each mode describes the input it needs; sections use `--` where the parser requires them. Participants default to everyone; names may be typed without `@`, since `@` deliberately leaves the menu for normal recipient completion. Numbers, displayed letters, arrows, Enter and Esc work. `$`, `@`, palette, F1, panel shortcuts and search return to normal room handling.

## Mode placement

| Door | Modes |
|---|---|
| Build a plan | tournament, forge, debate, decide, forecast, bass_ackwards_prd, negotiate, rank, survey, census |
| Break something | blow_it_up, grill, debug, trace, probe, crosscheck, readback, tune |
| More | None |

Census moves from the proposed Break door to Build because it collects and refines independent plans. Trace and Probe investigate existing source material or evidence. All other proposed placements remain. This base registers 18 modes. Negative Nancy is not registered here and is not advertised; its placement is Break when integrated into the shared mode inventory.

## Expert mode and integration

Ctrl+G and the command palette toggle and persist the setting in the shared data root's `menu-preferences.json`, above individual session directories. `--expert` and `--guided` override it for the current run. The start line is `[p]lan  [b]reak  [c]hat  ·  $ lists every mode`. Plain expert chat also hides the old empty-room guidance card.

Three successful committed contests trigger the offer. Completion identities persist across sessions and deduplicate replay. Failed, stopped and cancelled contests do not count. Every answer, including Esc, suppresses future offers. Save/load failures retain explicit recovery controls, and CLI overrides remain effective if the preferences file cannot load. Completion bookkeeping preserves the saved mode while honoring the per-process override. Local menu errors remain visible alongside the back/help controls.

Merged the reusable menu component from `origin/feat/v0.8.0-now-what-menu` at `3e14c77e`. Startup uses `widgets::menu::Menu` for selection and owns its approved layout and text-entry steps. The contest-end worker calls **`App::guided_menus_enabled()`** for its expanded/compact rendering choice. Contest-end actions remain that worker's scope.

## Evidence

Real PTY captures at 80×24:

- [Start menu](onramp/80x24-dark-21-guided-start.txt)
- [Build door](onramp/80x24-dark-21-guided-build.txt)
- [Break door](onramp/80x24-dark-21-guided-break.txt)
- [Expert line](onramp/80x24-dark-21-guided-expert.txt)
- [One-time offer](onramp/80x24-dark-21-guided-offer.txt)

The PTY tests start an actual contest through each door against the loopback offline fixture. They also exercise back/escape at each input step, expert toggling and saved-offer restoration. The saved-offer PTY case starts from prior persisted completion identities; the live three-contest path is covered by the reducer test and the on-ramp driver.

[Text snapshot captures](snapshots/) cover start, both doors, input, participants, expert and offer at 80×24 and 140×42 in dark, light and mono (42 snapshots). The snapshots assert that the final escape/help hint remains visible at both dimensions. A separate 30-line draft regression verifies that returning to the mode list retains every byte and keeps the final mode, back option and command escape hint visible at 80×24. Choice lists reserve one editor line; the material editor expands again when selected. `dead_end` and `help_coverage` exercise every new screen. The existing binding audit covers the palette toggle and Ctrl+G. Additional tests cover all 18 parser-checked mode starts, file errors, visible recovery notices, selected participants, shared persistence across sessions, busy-room suppression, preserved resumed history and every offer answer.

The on-ramp driver adds `--guided-only` to capture the seven screens in both sizes and all three themes. Its expert-offer capture drives three real Survey contests rather than injecting product state.

## Validation

Validated Rust source head: `398b4a0ea19a906e30ae9fc1ee0f7d4da1ebdf3b`.

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: **2,598 passed, 0 failed, 14 ignored**, default test parallelism.
- Build jobs: **6** on dev2. Development/test debug symbols disabled. `NO_COLOR`, `COLORTERM`, `SQUAD_THEME` and `COLORFGBG` were unset for the gate.
- **42/42** real on-ramp captures reached, all from the validated source commit. [Complete index](onramp/index.md), [launch/input manifest](onramp/index.json), [cleanup proof](onramp/cleanup.json).
- `cargo clean`: **Removed 90099 files, 36.4GiB total**.
- Fixture traffic only; no real provider or paid calls.

[Gate log](gate.log) · [Validation record](validation.json) · [Capture log](capture.log) · [Cargo cleanup](clean.log). The wiki entry was linted, committed and pushed at `63e9258a6743`.

No M3 work remains. Negative Nancy registration belongs to M1 and contest-end menu wiring belongs to M2; the shared component and `guided_menus_enabled()` interface are ready for that integration.
