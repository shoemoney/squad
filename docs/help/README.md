# 📚 Help inside Squad

The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger.

Press F1 on a screen to open its answer. In the room, `?` also opens help when you are not editing text. While editing, `?` stays part of your draft.

The first entry in the unfiltered index is **What can I do here?** It points to the screen where you opened help. Tab opens the index. Up/Down chooses a topic; Enter opens it. `/` searches topic text, commands, keys, repairs and cost notes. Paste also searches. Backspace edits a search; in the reader it returns to the previous topic with its query, answer and scroll position. Esc closes help.

On a mode page, Enter inserts the starter example when the room prompt is available. Finish setup or close a pending choice first; help never replaces a hidden draft behind a dialog. It does not send the example. Review the material, recipients and cost preview before sending it. Existing draft recovery continues to use the editor history.

Each mode explains its purpose, a nearby alternative, what happens next and historical paid costs from [the cost study](../costs.md). Those observations are not current price quotes. The study has no Negative Nancy total and no measured free-model totals. A free participant roster does not make a paid judge or rewriter free.

Current limits and defaults in `/help settings` come from the parser's variable inventory. Current settings are captured when help opens. Commands come from the protocol command inventory. Actual model prices and budget admission come from the current preview.

[Headless MCP repairs](mcp.md) cover clients without a TUI. [The state inventory](../reports/help-audit/states.md) distinguishes registered help, routed answers and remaining widget work. [The widget handoff](../reports/help-audit/needs-widget-change.md) records screens whose owner must preserve their originating state when F1 opens.

## 📚 Reproduce checks and captures

Use a dedicated Cargo target directory and one build at a time:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/help-everywhere" cargo test -p squad-tui --test help_coverage --test dead_end --test palette_safety
python3 docs/help/audit.py --check
```

Set `SQUAD_HELP_CAPTURE_DIR` to an absolute output directory and run the `representative_help_frames_answer_before_the_fold` test to capture ten 80×24 frames with the existing Ratatui TestBackend harness. These are text framebuffer captures, not native-terminal screenshots. The separate `scripts/onramp-evidence.py` native capture harness requires Linux X11, xterm and xdotool; it cannot run unchanged on this Mac.

The checked-in [state contracts](state-contracts.json) are the reviewed inventory. `help_coverage` runs source discovery and rejects new enum values, error messages, terminal assignments and F1 topics that are absent from the contracts. It then resolves each contract to a runtime topic or specific repair. `dead_end` uses the same refusal contracts and checks rendered default choices and exits. New cases require an implemented answer, a runtime test, and deliberate review before `python3 docs/help/audit.py --accept-contracts` updates the inventory. Ordinary regeneration never approves new states.

Setup keeps the masked entry, selected models and scan choices while help is open. Validation and catalog results wait for help to close before advancing. Headless failures print or return their specific repair rather than offering terminal keys.

## 🗂️ Session picker

Session management provides these
controls to `/sessions` and the palette's **Sessions** picker:

| Key | Action |
| --- | --- |
| `r` | Rename the selected session; Enter saves, Esc cancels |
| `d` / Delete | Open deletion choices, with **Keep** selected first |
| Enter | Switch to the selected session when no edit dialog is open |
| Esc / `q` | Close the picker without switching |

Empty names are refused. Conversation-only deletion keeps saved files; the separate
files option removes files in that session directory. External exports and daily
spend remain. Switch rooms before deleting the current room. Finish or stop active
work and cancel pending plans before switching. The documentation branch includes release trunk `8db7fb8bb`; see [the CLI reference](../cli.md#session-management-10).

```mermaid
flowchart LR
    A[Open contextual help] --> B[Read answer]
    B --> C[Tab for topic index]
    C --> D[Search and select topic]
    D --> B
    B --> E[Enter inserts a mode starter]
    B --> F[Esc returns to originating screen]
```
