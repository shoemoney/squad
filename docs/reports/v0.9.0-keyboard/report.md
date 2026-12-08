# v0.9.0 keyboard contract (UX A)

Source checked: `9416d89f676623fedab9085fe82365328b0dd9a5` on
`feat/v0.9.0-ux-a-keys`, based on v0.8.0 main. Review inputs were round 7
findings 1 and 6, K5–K9, and the linked keyboard/restoration evidence.
All work ran on dev2 with `CARGO_TARGET_DIR=/data/cache/targets/ux-a` and
`CARGO_BUILD_JOBS=8`. Provider traffic used the existing loopback fixtures only.

## Behavior

- Ctrl+C interrupts admitted work before considering exit. Cancellation retains
  the room, durable output, and the existing **Stopped** recovery menu. A repeat
  event cannot bypass this path. Interrupts arriving before admission settles
  are deferred; pending cost admission is cancelled rather than approved.
- Idle Ctrl+C and root q quit immediately when there is no local draft to lose.
  Otherwise an explicit discard dialog defaults to **Keep editing**; Enter,
  Esc and n preserve the draft, and y discards it.
- Esc backs out one layer and never exits. At the first setup screen it opens
  **Quit setup** choices with **Continue setup** selected. Model-check recovery
  also keeps Esc separate from q. Cancelling the room's model picker returns
  to the room; cancelling a picker launched from startup recovery returns there.
- q quits roots, backs out of submenus/readers/drawers, and stays literal in
  active text fields. Key entry treats empty input as its root shortcut state;
  after typing begins q is part of the masked key.
- Guided and result menus dispatch ? to help. Text fields and palette filtering
  retain literal ?. F1 opens help above the palette; its Help row says **F1**.
  **Tab** now expands compact action lists, replacing the former ? expansion.
- Composer emphasis and cursor follow actual input ownership. Guided menu rows
  survive mode entry/back. Drawers, help and the palette preserve their caller;
  opening the palette from help also preserves that original help state.
- Esc/q from a follow-up cost dialog restore the selected action that opened
  it, including a nondefault PRD action. Help returns to that same dialog first.
- Setup and guided key matches derive from `help/bindings.rs`. Setup scan retry
  uses r (`SETUP_RETRY`), while ordinary reply retry remains t (`RETRY`).

README key tables, setup instructions, in-app key descriptions and the 0.9.0
changelog describe these behaviors.

## Verification

The existing guided App helpers, saved-result helpers and offline PTY journeys
were extended. Table-driven coverage includes:

| Surface | Coverage |
|---|---|
| Guided wizard | All 19 mode input/participant screens, both doors, root and offer; five contract keys |
| Result menu and reader | All 19 result kinds, six terminal lifecycle labels, menu/reader forms; five contract keys |
| Overlay/text ownership | Models, details, diagnostics, sessions, palette, themes, help, search and export; five keys |
| Back restoration | Every guided step with Models/diagnostics; selected rows, drafts and parent help state |
| Work/admission | Running work under overlays, Esc stop protection, delayed admission cancellation and repeated Ctrl+C |
| Refusal | Five keys, single input owner, same selected repair after help |

The App tests use deterministic synthetic state. The PTY tests run the actual
binary and actual room/engine against the offline server: running tournament and
Blow it up cancellation, retained completed-sibling output, guided/expert chains,
root q, idle Ctrl+C, unsaved-draft keep/discard, setup root routes, and SIGTERM.
Existing signal/hangup restoration coverage remains enabled.

Focused logs:
[App journeys](focused.log), [repeat interrupt](repeat-interrupt.log),
[PTY contract](pty-contract.log), [running cancellation](pty-cancel.log),
[guided/expert chain](pty-expert.log), [startup recovery](pty-startup.log),
[setup journeys](pty-wizard.log).
The broader focused run also passed `help_coverage`, `dead_end`,
`palette_safety`, palette, composed UI, room UX and polish-D checks.

Full gate, invoked once with the requested environment:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The single workspace attempt on `7ed40fc2` passed formatting and strict
workspace Clippy, then reported seven failed test targets. The failures exposed
stale key/focus expectations and one real issue: preserved menus painted over
F7/details drawers. A clipboard fixture also waited indefinitely for Ctrl+C to
exit synthetic running work; only that owned test process was terminated so
`--no-fail-fast` could finish the remaining targets. Its copy assertions were
retained, and fixture input now closes explicitly after the copy check.

The seven affected targets and adjacent keyboard suites were corrected and
rechecked: **334 distinct cases pass** cumulatively, including all 44 onramp
cases and all 37 CLI PTY cases. The final startup-picker case uses the fixture's
actual failed-model picker and proves Back returns to the original recovery
screen. No assertion was removed or deadline increased. A final complete
workspace Clippy run and format check also pass on the final source. The full
workspace test sweep was not repeated.

Final evidence: [TUI rechecks](post-gate-tui.log),
[CLI recheck](post-gate-cli.log) (36 PTY passes plus the new picker case's initial
fixture-label mismatch), [corrected picker case](startup-picker-back.log),
[final guided/hint tests](final-key-hints.log),
[cost-dialog and related suites](cost-dialog-final.log), [format](final-fmt.log),
[strict workspace Clippy](final-clippy.log).

[Full gate log](gate.log). Cleanup receipt: [cleanup.json](cleanup.json). No owned target executable remained; Both cleanup passes are recorded; `/data/cache/targets/ux-a` no longer exists.

## 80×24 captures

57 retained frames were opened and inspected through ten contact sheets. 15 are
Ratatui TestBackend cell captures with saved colors/modifiers; 42 are real PTY
text captures with their original ANSI streams alongside them. PTY PNGs are monochrome text rasterizations; cell PNGs retain their saved colors.
They are not native terminal screenshots. The renderer does not model
terminal glyph fallback or every font/modifier detail; the cell/ANSI files are
the source evidence.

| Behavior | Evidence |
|---|---|
| Stopped tournament, Retry selected, saved partial result | [Capture](captures/cancelled-tournament.png) |
| Stopped Blow it up stays in room | [Capture](<captures/cancelled-Blow it up.png>) |
| Completed sibling output survives cancellation | [Capture](captures/cancelled-reply-partial-output.png) |
| Safe draft discard default | [Capture](captures/draft-discard-safe-default.png) |
| Setup's explicit safe quit choices | [Capture](captures/setup-quit-options.png) |
| Forge selected row before/after Back | [Before](captures/forge-selected.png), [after](captures/forge-row-restored.png) |
| F7, Models and Diagnostics visible above the preserved menu | [F7](captures/forge-status-drawer.png), [Models](captures/forge-model-drawer.png), [Diagnostics](captures/forge-diagnostics-drawer.png) |
| Same wizard material after help | [Before](captures/forge-input-focus.png), [after](captures/forge-input-restored.png) |
| Palette ? filter, F1 help, filter restored | [Filter](captures/palette-question-filter.png), [help](captures/palette-function-help.png), [return](captures/palette-filter-restored.png) |
| Cost dialog Back restores the PRD row | [Dialog](captures/cost-dialog-prd.png), [return](captures/cost-dialog-back-prd-selected.png) |
| Expert expansion now names Tab | [Capture](captures/integration-expert-result.png) |
| Startup recovery has explicit q, Esc stays | [Capture](captures/startup-recovery-ping-rate-limited.png) |

The generic help topics visible in these captures are intentionally left for
`feat/v0.9.0-help-everywhere`. Recovery ordering, clipped descriptions and layout
remain with the layout/recovery workers.

## Integration seams for the help worker

`App::handle_filtered` dispatches help before guided/result menus and keeps their
state in place. F1 above a palette keeps the palette/filter. A palette opened
from help temporarily holds its caller in `palette_return_help`; Esc restores
it. `ui::render` paints themes before the palette and help after it, and suppresses
base menus while a drawer/text overlay owns input, so the input owner is visible. These are the unavoidable shared functions.

`HelpState` internals and per-screen help-context routing were not changed.
Changes in `help/content/room.rs` and `help/content/startup.rs` only correct key
instructions. Setup help-controller work should retain the registry constants,
quit choices and parent-return behavior in `wizard.rs` / `startup.rs`.

verified
