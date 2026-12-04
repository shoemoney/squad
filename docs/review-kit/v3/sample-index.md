> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../../performance.md).

# Small sample of the review-kit v3 index

**Native Terminal.app capture · 178/178 execution/assertion passes · 14m42s · 2026-12-02 UTC**

This is a compact excerpt, not the full evidence. A passing key case records behavior; it does not certify keyboard policy. The empty setup-key q defect is described at the top of [the report](report.md).

Full local index: /tmp/squad-kit3-final-native/index.md (unavailable original artifact: `/tmp/squad-kit3-final-native/index.md`). Regenerate it with the [README command](../v2/README.md).

## Recovery, setup and transcript

| Journey | 80×24 | 120×36 |
|---|---|---|
| no-judge | pass | pass |
| one-member | pass | pass |
| malformed | pass | pass |
| setup-all-fail | pass | pass |
| paid-scan | pass | pass |
| save-repair | pass | pass |
| credential-repair | pass | pass |
| cost-confirmation | pass | pass |
| post-init-panic | pass | pass |
| chaos-chain | pass | pass |
| setup-no-key | pass | pass |
| setup-bad-key | pass | pass |
| setup-good-key | pass | pass |
| transcript-65536 | pass | pass |

## Key observations (one-second observation window)

| Geometry | Kind | Key | Before | After (last emitted state) | Exited |
|---|---|---|---|---|---|
| [80, 24] | root | q | wizard.start | wizard.start | True |
| [80, 24] | input | q | wizard.input | wizard.input | False |
| [80, 24] | running | C-c | contest.running | decision.ready | False |
| [80, 24] | reader | Escape | reader.ready | decision.ready | False |
| [80, 24] | help | F1 | wizard.start | wizard.start | False |
| [80, 24] | palette | q | wizard.start | wizard.start | False |
| [80, 24] | setup-key | q | setup.key | setup.key | True |
| [80, 24] | setup-consent | Escape | setup.consent | setup.key | False |
| [80, 24] | setup-picker | F1 | setup.picker | setup.picker | False |
| [120, 36] | root | q | wizard.start | wizard.start | True |
| [120, 36] | input | q | wizard.input | wizard.input | False |
| [120, 36] | running | C-c | contest.running | decision.ready | False |
| [120, 36] | reader | Escape | reader.ready | decision.ready | False |
| [120, 36] | help | F1 | wizard.start | wizard.start | False |
| [120, 36] | palette | q | wizard.start | wizard.start | False |
| [120, 36] | setup-key | q | setup.key | setup.key | True |
| [120, 36] | setup-consent | Escape | setup.consent | setup.key | False |
| [120, 36] | setup-picker | F1 | setup.picker | setup.picker | False |

An exited process can retain the same last emitted state; the exit receipt distinguishes it from a live unchanged screen. Full snapshots retain selection and help metadata.

## Lifecycle, size and latency

All five lifecycle cases passed at both geometries: normal q, idle Ctrl+C, working Ctrl+C, SIGTERM and post-init panic. All stty, cursor and alternate-screen assertions passed. Twelve restoration proofs include the two standalone panic-scenario duplicates.

Both real sessions contain exactly 65,536 canonical body bytes and 1,024 unique markers.

| Geometry | Cursor median / max (ms) | Body median / max (ms) |
|---|---|---|
| [80, 24] | 10.56 / 11.72 | 10.86 / 11.43 |
| [120, 36] | 12.23 / 12.94 | 12.39 / 13.05 |

1,301 native journey PNGs have text/ANSI partners; 180 cast segments preserve raw PTY output. Terminal and pane geometry matched for all 178 cases. All 179 owned windows, including preflight, closed. No raster fallback was used.

Example frames: 80×24, 597×409 pixels (unavailable original artifact: `/tmp/squad-kit3-final-native/80x24/no-judge/001-root.png`), 120×36, 877×589 pixels (unavailable original artifact: `/tmp/squad-kit3-final-native/120x36/no-judge/001-root.png`). Font: Menlo 12. These are window screenshots including Terminal chrome.
