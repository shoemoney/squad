> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../walkthrough.md).

# Offline walkthrough evidence

Text captured from the actual candidate PTY with the review kit's `review-state`
feature, at **120×36 and 100×30**, **dark** theme. All provider responses, faults
and prices are synthetic. No real provider was called. These files establish
layout, keys and behavior; they are not native terminal screenshots.

The complete preparation command and final source/binary pins are in
[manifest.json](manifest.json). The full private sessions, casts, state channel,
ANSI and raster images remain in the preparation directory named there; only text
and structural proof are committed. The owner's native font/crop rehearsal remains
necessary.

| Walkthrough beat | Captures to inspect in each size's folder |
|---|---|
| Problem / guided entry | `chain-*/001-root.txt` |
| Setup in under a minute of screen time | `setup-*/*no-key.txt`, `*masked-good-credential.txt`, `*model-picker.txt`, `*ready-room.txt` |
| Tournament and blind judging | `chain-*/*checkpoint-BlowUp.txt`, `*read-tournament.txt`, `*tournament-price.txt` |
| Automatic member replacement | `chain-*/*member-failover-details-hold.txt`; `failover-proof.json` records the durable events |
| Enter-only chain | `chain-*/*chain-step-*.txt`, `*computed-context-recovery.txt`, `*context-or-cost-summary.txt`; `chain-trail.json` lists the exact actions |
| Saved file and bounded reader | `chain-*/*resumed-finished.txt`, `*saved-prd-reader.txt`, `*saved-prd-end.txt` |
| Picker, proven models, price classes and daily limit | `setup-*/*model-picker.txt`; `chain-*/*model-details-hold.txt`, `*shell-catalog.txt`, `*shell-preflight.txt` |
| MCP and install close | `chain-*/*shell-mcp.txt`, `*shell-install.txt` |

Each directory below has its own index of the actual filenames. Captures preserve
the screen as observed, including any clipped text at the smaller size; do not
silently reflow them into a larger terminal.

## Actual runs

- [chain-100x30](chain-100x30/index.md): 61 text frames.
- [chain-120x36](chain-120x36/index.md): 62 text frames.
- [setup-100x30](setup-100x30/index.md): 8 text frames.
- [setup-120x36](setup-120x36/index.md): 8 text frames.

`Pane is dead (status 0)` frames are the owned harness shell after normal quit, not an application crash. A human terminal returns to its interactive shell.
