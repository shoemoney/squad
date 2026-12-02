# Round 8 layout follow-up

Review inputs: round-eight findings 3 and 5, [saved PRD](round-8-evidence/batch-dark/013-prd-result.txt), and [start at 80×24](round-8-evidence/main-80/001-start-origin.txt).

The result menu keeps its recommended next step and at most three alternatives visible. More actions expands in place with Enter; Tab expands or folds. All original letter and number shortcuts still dispatch directly, and help lists the offered keys. No recovery action or chain default was changed. The room exit remains visible alongside the primary action. Admission-refusal menus use the same folding presentation and retain the authoritative recovery inventory and action dispatcher.

Start, Build and Break explain the selected task, expected input, result and cost class. Start uses a content-sized panel; the longer mode lists use the available height and scroll while retaining the selected task preview. Mode names use sentence case. The panel title carries the guidance toggle so the single footer keeps quit, back, help and prompt controls visible. The PRD result names its saved file once. Folded menus show letter keys without the out-of-order numbers that would otherwise follow the promoted primary row; number shortcuts remain available in help.

Paid continuation stays preselected. Its screen names the action and source, likely and maximum price, and the remaining daily limit. The selected row says “Enter starts paid work”; q/Esc returns to the result. Free quotes say free. Admission remains authoritative.

Failure notices show failed/total assignments rather than implying every assignment failed. Retry clears the stale notice when submitted, and newer attempts clear the corresponding work error. Replacement-member progress has a separate reserved status row above the failure notice. Result error prose wraps instead of being shortened to 120 characters.

## Before and after at 80×24

These are deterministic Ratatui TestBackend captures, rasterized from recorded cells with Menlo. They are **not native terminal screenshots**, and do not prove physical terminal latency, glyph fallback or accessibility behavior. Text and cell JSON accompany each pair. Baseline application sources: `feac70b5d8eee54662caf46b7b61c22d69002251`; the same `layout_review_captures` fixture generated both sides. No provider is called by this capture test. The baseline capture temporarily substituted only the changed presentation source files, then restored their bytes in a `finally` block.

### Room

![room: before left, after right](r8-layout-evidence/room-pair.png)

[Before text](r8-layout-evidence/before/room.txt) · [After text](r8-layout-evidence/after/room.txt)

### Start

![start: before left, after right](r8-layout-evidence/start-pair.png)

[Before text](r8-layout-evidence/before/start.txt) · [After text](r8-layout-evidence/after/start.txt)

### Build

![build: before left, after right](r8-layout-evidence/build-pair.png)

[Before text](r8-layout-evidence/before/build.txt) · [After text](r8-layout-evidence/after/build.txt)

### Break

![break: before left, after right](r8-layout-evidence/break-pair.png)

[Before text](r8-layout-evidence/before/break.txt) · [After text](r8-layout-evidence/after/break.txt)

### Result

![result: before left, after right](r8-layout-evidence/result-pair.png)

[Before text](r8-layout-evidence/before/result.txt) · [After text](r8-layout-evidence/after/result.txt)

### Reader

![reader: before left, after right](r8-layout-evidence/reader-pair.png)

[Before text](r8-layout-evidence/before/reader.txt) · [After text](r8-layout-evidence/after/reader.txt)

### Paid

![paid: before left, after right](r8-layout-evidence/paid-pair.png)

[Before text](r8-layout-evidence/before/paid.txt) · [After text](r8-layout-evidence/after/paid.txt)

## Reference comparison

Compared the 80×24 room, guided Build menu, saved PRD result and reader with the committed lazygit, gitui and k9s menu images and text in `reference-tuis/`.

| Reference | Result of comparison |
| --- | --- |
| lazygit | Its selected-command explanation informed the guided preview: purpose, input, output and cost now occupy useful space. Squad retains one focused panel rather than adding another border around the preview. |
| gitui | Its stable shortcut columns and compact footer informed the folded action rows. Folded rows use aligned letters and icons; expansion retains original numeric shortcuts. The single footer fits the minimum width. |
| k9s | Its labelled state and selection informed keeping status separate from recovery text. A failure cannot replace the active-member notice. Squad's quieter existing selection remains intact. |

The room and reader retain their existing hierarchy: content leads, controls stay at the bottom, and there is no new decorative frame. Their unchanged captures are intentional. The reader gives prose the full width, while the room reserves space for live status. This comparison is qualitative: the references are Linux terminal screenshots and Squad is a macOS cell rasterization.

## Verification

- Existing action, keyboard, disabled-action, selected-detail alignment and Enter-chain checks retained. Full-list visibility checks now expand using Tab before testing every offered action; new coverage checks folded navigation, expansion and hidden direct shortcuts.
- New offline regression checks one failed assignment out of four, simultaneous replacement and failure notices, and clearing errors on retry.
- Snapshots updated only after reading the initial diffs; matrices cover 80×24/140×42 and dark/light/mono.
- The first workspace gate caught a missing Ctrl+C hint in start chrome and PTY assumptions about the old unfolded lists. Quit discovery is restored. PTY checks expand before asserting every action; the Enter-only journeys and saved-file/content assertions remain intact.
- Final gate passed at `990b43fefbb6bc894862b21cd051c9fd17597ec9`, after merging integration `da4339c2cad0ea6034d566b6c0b26cc98270c235`: formatting, workspace Clippy with warnings denied, and `cargo test --workspace --no-fail-fast`. [Final gate log](r8-layout-evidence/final-gate.log.gz) · [first gate diagnostics](r8-layout-evidence/first-gate.log.gz).
- All 45 native PTY tests passed, including the Enter-only happy and chaos chains and terminal restoration. The after captures were refreshed with the gated test executable.

The final gate used `CARGO_TARGET_DIR="$HOME/squad-targets/r8-layout"` and `CARGO_BUILD_JOBS=8`, with one build invocation at a time:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The assigned target directory was removed after validation. Services were left running.

Reproduce captures with `SQUAD_KEYBOARD_CAPTURE_DIR=<absolute-directory> cargo test -p squad-tui --test now_what layout_review_captures -- --exact`. Run `python3 docs/reports/ux-rounds/r8-layout-evidence/render.py` after generating before/after directories. The renderer requires Pillow and macOS Menlo.
