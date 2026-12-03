# UX round 10 — UNVERIFIED / INCOMPLETE

Reviewed application commit: **baab6cb4a3a4d0e0e75b7f4aa120395dc05d9f43**. Both required ancestors, `4a178689` and `3df8ef34`, were verified before merging and building. No 60-minute fallback was used. No application code was changed.

**This is not the complete review requested.** The deliberate turn interruption removed the temporary evidence directory and running process state. The compiled candidate and worktree survived. A fresh, smaller native capture set was recorded in a durable home-directory location. This report does not substitute earlier pass counts for missing evidence.

The earlier run observed 178/178 kit passes and all 114 mode journeys reaching saved-reader ends, then continued the supplemental matrix. Those records are now unavailable and cannot be independently audited. They are **not certified by this report**. No earlier round report, CHANGELOG or commit message was consulted for scoring.

## Provisional scores

These reflect screens observed during the interrupted review, not a completed, retained verification matrix. Re-score after the missing work below is rerun.

| Area | /10 | Reason |
|---|---:|---|
| First-run clarity | 10 | No material onboarding clarity issue observed; its full capture matrix was lost. |
| In-app help | 8 | Discard-draft help is covered by the dialog it explains (F3). |
| No dead ends | 9 | Advertised human-input pauses require recovery after blank Enter (F4; capture lost). |
| Failure recovery | 8 | Blank-input failures give unrelated command-repair advice (F4; capture lost). |
| Visual polish against references | 8 | Raw markup and overlapping layers remain visible (F2, F3). |
| Keyboard consistency | 8 | Enter does not consistently advance the suggested human-input path (F4; capture lost). |
| Results and saved-file readability | 7 | Crosscheck's summary contradicts its report, and reader formatting leaks internals (F1, F2). |
| Repeat-user speed | 9 | Human pauses introduce command typing and error recovery (F4; capture lost). |
| Accessibility and plain mode | 9 | Occluded help text is inaccessible at 80×24 (F3); the broader accessibility matrix must be repeated. |

**Provisional overall: 8.4/10.** This is not release sign-off. Lazygit, gitui and k9s reference captures were used as the visual bar; retained results still fall short in document rendering and modal layering.

## Findings, ranked by severity

### F1 — S2: Crosscheck presents a clean-looking count despite reported gaps

Screen: finished Crosscheck result and saved reader. [Result capture](round-10-evidence/captures/80x24/crosscheck/005-result.png); [reader capture](round-10-evidence/captures/80x24/crosscheck/007-reader-start.png). The result says “0 findings remain · 0 fixed,” while the same saved report lists 66 gaps with proposed fixes. An empty generic risk ledger must not imply that the Crosscheck found nothing. Use a mode-specific summary or explicitly label/suppress the unrelated count.

### F2 — S2: Saved readers still expose presentation and provenance internals

Screen: Tune saved reader. [Reader start](round-10-evidence/captures/80x24/tune/007-reader-start.png); [reader end](round-10-evidence/captures/80x24/tune/008-reader-end.png). Literal Markdown diff fences remain visible; the final page exposes a contest UUID and an export command containing it. Crosscheck also prints quoted enum labels such as `failure_states` and zero-based case labels. Render the diff as a styled code block without fence markers, use human labels, and move technical identifiers into an explicit details/export action.

### F3 — S2: The discard-draft dialog renders above its own help

Screen: unsaved draft → Ctrl+C → F1. [Native capture](round-10-evidence/captures/80x24/quit/008-quit-help-overlap.png). The bright dialog covers the middle of the help view; at 80×24 its hidden lines cannot be recovered by ordinary paging because the help already fits its viewport. Render help above modal choices. The default keeps editing. A separate pre-interruption probe found that `y` while help was open did not discard the draft; that safety receipt was lost and needs repeating.

### F4 — S2, observation awaiting replacement evidence: human-input Enter failures use the wrong repair

Screens: Debate/Grill live participant selection and Census's plan pause. **Capture unavailable: lost with the interrupted temporary set.** Reproduction: reach the human pause, leave the input empty, press Enter. The observed response was “The command is not supported here,” rather than a selection/plan-specific instruction; Esc and typed names or `/continue` recovered. Provide an explicit selected continuation where appropriate and classify empty input accurately. This observation is provisional until recaptured.

Other observations needing recapture include guided Blow-it-up help recommending fenced input that was rejected, Census's “Choose participants” label during a plan pause, and mid-word summary truncation. They are not presented as retained findings.

## Coverage and missing work

R = fresh native PNG plus text/ANSI retained. U = not retained; repeat required. The complete retained frame index is [here](round-10-evidence/index.md), with [machine-readable coverage](round-10-evidence/coverage.csv).

| Screen family | 80 dark | 80 light/light | 80 light/dark | 120 dark | 120 light/light | 120 light/dark |
|---|---|---|---|---|---|---|
| Crosscheck result, saved reader, end | R | U | U | R | U | U |
| Tune result, saved reader, end | R | U | U | R | U | U |
| Discard-draft help | R | U | U | R | U | U |
| Other 17 modes: menu/input/running/result/reader/help | U | U | U | U | U | U |
| First run, setup, masked paste and text fields | U | U | U | U | U | U |
| Free, paid 8K and low-budget guided chains | U | U | U | U | U | U |
| Rate limit, malformed response, context/budget refusal, network, cancel and resume | U | U | U | U | U | U |
| Hostile text, NO_COLOR, plain, TERM=dumb and tiny-window recovery | U | U | U | U | U | U |
| Remaining modal/inspector/help states | U | U | U | U | U | U |

Unverified/unreachable in the retained review: every U entry above, including normal first-run/input/running screens not specifically retained here. The original 8K-member roster was observed to reject the initial Tournament; its default model-change repair preserved the brief and completed the chain with larger free models. Completion **retaining the original 8K members was not reached**. This requires a fresh documented run. The former 30×10 trial reached a clear minimum-size guard, but its resize/quit evidence was lost.

Before interruption, six saved documents were read end to end: Forge, Decide, Forecast, PRD, Negotiate and Rank. Their earlier records were lost. The replacement pass retained only Crosscheck and Tune readers at both sizes. It therefore does not satisfy the requested six-file retained review.

## Evidence, method and access

Retained replacement set: `/Users/shoemoney/squad-review10-retained` — **31,640,772 bytes** at report creation, **48 native PNGs**, with paired text and ANSI. All replacement captures are committed because this set is small. Original full set `/tmp/squad-review10-full`: unavailable after interruption; its last measured size was 1.2 GiB while still growing. No claim is made that the original thousands of captures remain on disk.

The surviving release binary's SHA-256 is in [provenance](round-10-evidence/provenance.json). Replacement captures use the offline kit, private fixture homes, native Terminal.app and the same candidate binary. Only synthetic fixtures were used; user settings and real provider credentials were not used. Recording IDs in Terminal window titles belong to the harness, not the application.

Durable storage for the entire run would have prevented this evidence loss. A physical clipboard and VoiceOver read-through would improve accessibility confidence. No additional provider account access is needed. The missing matrix and paid-approval/modal checks remain required before this report can be marked verified.

## Durable resumed checkpoints

The review is being resumed in priority order. Earlier provisional scores remain unverified until the final replacement report.
- [Group 1 checkpoint](round-10-evidence/group1/index.md): 18 journeys recorded durably.
- [Group 2 checkpoint](round-10-evidence/group2/index.md): 36 journeys recorded durably.
- [Group 3 checkpoint](round-10-evidence/group3/index.md): 42 journeys recorded durably.
- [Group 4 checkpoint](round-10-evidence/group4/index.md): 114 journeys recorded durably.
- [Group 5 checkpoint](round-10-evidence/group5/index.md): 126 journeys recorded durably.
- [Group 6 checkpoint](round-10-evidence/group6/index.md): 18 journeys recorded durably.
- [Group 7 checkpoint](round-10-evidence/group7/index.md): 6 journeys recorded durably.
- [Group 8 checkpoint](round-10-evidence/group8/index.md): 6 journeys recorded durably.
