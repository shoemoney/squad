# UX round 10 — completed design review

Reviewed application commit: **baab6cb4a3a4d0e0e75b7f4aa120395dc05d9f43**. It contains both required ancestors, `4a178689` and `3df8ef34`; no 60-minute fallback was used. The resumed review used the surviving release binary built with `review-state`, unchanged SHA-256 `412351828ed9d6f8e12a5d062dbbe37a47e3c8f1d287f438ea564b4935051e5d`. No application code was changed. The dedicated `$HOME/squad-targets/review10` directory has been removed.

**Final overall: 7.7/10.** Core mode journeys and the guided chain finish. Misleading result summaries, help behavior, cancellation recovery and human plain output still prevent the app from feeling finished.

This replaces the interrupted, provisional report. Every coverage claim below comes from retained replacement evidence; lost temporary-run counts are not used. Other round reports, the CHANGELOG and candidate commit messages were not consulted. The supplied [lazygit](reference-tuis/lazygit/80x24-main.png), [gitui](reference-tuis/gitui/80x24-main.png) and [k9s](reference-tuis/k9s/80x24-main.png) captures were the visual bar. Judgments concern visible interaction and presentation, not the quality of synthetic model answers.

## Final scores

| Area | /10 | One-line justification |
|---|---:|---|
| First-run clarity | 9 | Key entry and consent are clear; the advertised setup Expert key has no visible effect (F12). |
| In-app help | 7 | Fenced-plan instructions, modal occlusion and normal-work error help misdirect users (F5, F3, F6). |
| No dead ends | 8 | Recovery exists, but following plan-input help requires manual repair and some Enter affordances fail (F5, F4, F10). |
| Failure recovery | 7 | Preflight cancellation hides the editable request in history; empty human input gets unrelated repair advice (F11, F4). |
| Visual polish against references | 8 | Themes and highlighted choices read well; overlapping help, raw markup and clipped words remain (F3, F2, F7). |
| Keyboard consistency | 8 | Ordinary letters stay in editors, but suggested Enter continuations and the setup Expert key are inconsistent (F4, F10, F12). |
| Readability of results and saved files | 7 | Zero-finding menus contradict reports; document readers retain markup and unexplained identifiers (F1, F2). |
| Speed for a repeat user | 8 | The Enter-only chain is efficient; live picks and cancellation-history recovery add detours (F4, F11). |
| Accessibility and plain mode | 7 | Unicode, NO_COLOR and resize recovery hold; plain output floods JSON and modal help is obscured (F9, F3, F10). |

The overall score is the arithmetic mean of these nine scores, rounded to one decimal.

## Findings ranked by severity

S2 = a material problem with a normal interaction or interpretation. S3 = a smaller clarity, discovery or polish problem. Finding numbers preserve the earlier F1–F4 references; ranking is shown separately.

| Rank | Finding | Severity | Screen |
|---|---|---|---|
| 1 | F1: zero-count summaries contradict open findings | S2 | Crosscheck and Census results |
| 2 | F5: following fenced-plan help is refused | S2 | Guided Blow it up input |
| 3 | F9: plain human output prints internal event JSON | S2 | --plain / TERM=dumb → send |
| 4 | F11: preflight cancellation does not restore the editable request | S2 | Cost preview → cancel → room |
| 5 | F3: the quit dialog covers its own help | S2 | Unsaved draft → quit → F1 |
| 6 | F4: human pauses have misleading Enter behavior and repair | S2 | Debate, Grill, Census pauses |
| 7 | F6: normal work opens error help | S2 | Initial Debate / Grill replies |
| 8 | F2: document presentation leaks markup and identifiers | S2 | Saved readers and summaries |
| 9 | F8: the champion menu omits participation failures | S3 | Tournament with one failed member |
| 10 | F12: advertised setup Expert key has no visible effect | S3 | Setup model chooser |
| 11 | F10: selected resize instruction is inert on Enter | S3 | 30×10 size guard |
| 12 | F7: saved summary cuts a word | S3 | Tournament saved reader |

### F1 — Result menus can make open findings look cleared

Screens: finished Crosscheck and Census. Crosscheck says “0 findings remain · 0 fixed” in the [result menu](round-10-evidence/findings/F1/result.png), while its [reader](round-10-evidence/findings/F1/reader.png) reports 66 gaps with proposed fixes. Census likewise has a [zero-count menu](round-10-evidence/findings/F1/census-zero-menu.png) and a [reader with one confirmed gap](round-10-evidence/findings/F1/census-confirmed-gap.png). Census also highlights Tournament in the generic workflow breadcrumb. These summaries do not describe the visible mode reports.

Suggested fix: show mode-specific findings and participation counts; label or suppress any unrelated ledger count. Use the actual mode in the current-stage breadcrumb.

### F5 — Guided help recommends input that the next step rejects

Screen: Break → Blow it up → material → F1. [Help](round-10-evidence/findings/F5/fenced-help.png) says to paste the plan inside triple backticks. A [correctly closed fenced plan](round-10-evidence/findings/F5/closed-fenced-input.png) reaches participants, but Enter leaves it there with [“Close the inline code with a backtick”](round-10-evidence/findings/F5/fenced-refusal.png). Removing the fences lets the [same plan finish and save](round-10-evidence/findings/F5/plain-plan-works.png).

Suggested fix: accept fenced material in this guided field, or change its help to the format the field accepts. The refusal should name the actual input problem and preserve a direct edit route.

### F9 — The recommended plain path floods the terminal with event JSON

Screens: explicit plain mode and TERM=dumb. The [plain entry guidance](round-10-evidence/findings/F9/plain-guidance.png) recommends `squad send`. A successful send without `--json` then prints [internal usage/event JSON](round-10-evidence/findings/F9/plain-send-json.png), including work IDs, event codes, budget records and provider metadata between the four model replies. [TERM=dumb behaves the same](round-10-evidence/findings/F9/dumb-send-json.png). Both sends exit 0. Full output is retained for [plain](round-10-evidence/findings/F9/plain-full-output.txt) and [dumb](round-10-evidence/findings/F9/dumb-full-output.txt). “Pane is dead” belongs to the capture harness, not Squad.

Suggested fix: make default human output show model replies and a short outcome/usage summary. Reserve event objects and identifiers for explicit JSON or diagnostic output. Wrap human prose to terminal width.

### F11 — Cancelling preflight creates an empty recovery detour

Screen: normal composer → cost preview → Enter or Esc cancellation. Confirmation [help promises that Esc keeps the draft](round-10-evidence/findings/F11/draft-promise.png). Cancellation instead opens an [empty cancelled-result screen with Retry unavailable](round-10-evidence/findings/F11/empty-cancelled-result.png). Returning to the room leaves a [blank composer](round-10-evidence/findings/F11/blank-returned-composer.png). Up-history recall [recovers the original request](round-10-evidence/findings/F11/history-recovers-request.png), so this is not permanent data loss. Both cancellation keys reproduce the detour in all six combinations.

Suggested fix: return cancellation to the originating editor with its material and targets restored. Avoid creating an empty contest outcome or offering an unavailable retry/export path for work that never started.

### F3 — The discard dialog renders above its help

Screen: an unsaved draft → Ctrl+C → F1. The bright dialog [covers the middle of its dimmed help at 80×24](round-10-evidence/findings/F3/quit-help.png), and [also at 120×36 light](round-10-evidence/findings/F3/quit-help-120-light.png). The help already fits its viewport, so ordinary paging does not expose the hidden lines. Pressing `y` with help open [does not discard](round-10-evidence/findings/F3/help-safe-y.png); closing help and pressing Enter keeps editing.

Suggested fix: render help above the modal it explains, or replace that modal while help is open. Preserve the verified protection against underlying actions executing through help.

### F4 — Human pauses do not honor their suggested Enter path

Screens: Debate and Grill live participant picks, and Census's plan pause. Debate suggests [“Select: @member0 @member1”](round-10-evidence/findings/F4/debate-prompt.png), but empty Enter opens an [unsupported-command refusal](round-10-evidence/findings/F4/debate-empty-enter.png). [Grill](round-10-evidence/findings/F4/grill-empty-enter.png) and [Census](round-10-evidence/findings/F4/census-empty-enter.png) do the same. Census calls its [plan pause “Choose participants”](round-10-evidence/findings/F4/census-status.png), while [help says “Enter waits”](round-10-evidence/findings/F4/census-help.png). Esc followed by the named members or `/continue` recovers and completes the modes.

Suggested fix: give these pauses an explicit selected continuation where appropriate. Route blank input to a state-specific explanation, and use plan-review wording and the actual Enter behavior in Census help/status.

### F6 — F1 during ordinary Debate/Grill work chooses error help

Screen: initial replies before the live pick. [Debate is running normally](round-10-evidence/findings/F6/debate-normal-running.png), yet F1 opens [“Errors and recovery” with repeated timeout descriptions](round-10-evidence/findings/F6/debate-running-error-help.png). [Grill reproduces it](round-10-evidence/findings/F6/grill-running-error-help.png). The preceding capture has no error; the structural state also records `error: false`. The first help page does not explain the live task or the coming choice.

Suggested fix: prioritize the active interaction's help over informational call-limit notices. Summarize common limits once and put per-member detail behind an explicit detail action.

### F2 — Saved readers retain presentation and provenance internals

Screens: Tune, Forecast, Debate, Crosscheck, and other saved-reader endings. Tune shows [literal Markdown fences around its diff](round-10-evidence/findings/F2/tune-fences.png). A hostile answer's [summary prints `# Field notes`](round-10-evidence/findings/F2/hostile-summary-markup.png), while the full result styles that heading normally. The [reader end](round-10-evidence/findings/F2/tune-provenance.png) foregrounds a contest UUID and an export command containing it; all six complete read-throughs reproduce this pattern. Forecast uses [unmapped F2/F3 crux references](round-10-evidence/findings/F2/forecast-references.png), Debate says [“ruled by fixture/judge”](round-10-evidence/findings/F2/debate-judge.png), and Crosscheck exposes quoted underscore labels and zero-based cases in its [coverage ledger](round-10-evidence/findings/F1/reader.png).

Suggested fix: render fenced blocks and summary markup consistently, map references to human names or a visible legend, and use human labels for ledger fields. Move technical run identifiers and command syntax into a deliberate export/details action.

### F8 — Participation caveats appear after the champion menu

Screen: Tournament with one rate-limited or malformed member. The [rate-limit champion menu](round-10-evidence/findings/F8/rate-champion-menu.png) offers the next stage without a participation warning. Its [reader explicitly says the failed reply did not contribute](round-10-evidence/findings/F8/rate-reader-caveat.png). The [malformed-member menu](round-10-evidence/findings/F8/format-champion-menu.png) and [reader](round-10-evidence/findings/F8/format-reader-caveat.png) show the same difference. The remaining members legitimately produce a result; the caveat is discoverable, but users can follow the default next stage without seeing it.

Suggested fix: carry the reader's short participation caveat into the ready-result menu, alongside the number of contributing members.

### F12 — Setup advertises an Expert action that makes no visible change

Screen: setup model chooser. It [advertises `e Expert`](round-10-evidence/findings/F12/expert-hint.png). Pressing `e` leaves the [stable chooser unchanged](round-10-evidence/findings/F12/expert-key-unchanged.png), and saving opens the [guided room](round-10-evidence/findings/F12/still-guided-after-save.png). This reproduces at both sizes and all profiles. The separate [Ctrl+G room toggle works](round-10-evidence/findings/F12/ctrl-g-works.png), including Enter into Build and compact next-stage confirmation.

Suggested fix: wire the advertised setup action to a visible Expert choice or remove the stale hint. Make any preference change observable before saving.

### F10 — The size guard styles an instruction as a selected action

Screen: 30×10. The [guard shows `> Resize to continue`](round-10-evidence/findings/F10/small-guard.png), but [Enter has no effect](round-10-evidence/findings/F10/small-enter-inert.png). Manual resize reaches the menu and Ctrl+C exits 0 in all three theme/profile combinations.

Suggested fix: show a plain resize instruction without selection styling, or make Enter open a tiny-safe plain-mode choice. Keep the working resize and quit routes.

### F7 — A saved summary cuts a word

Screen: Tournament saved reader. Its [summary ends at `launc…`, while the full answer below ends at `launch.`](round-10-evidence/findings/F7/truncated-summary.png). The truncation is stored in the summary, rather than caused by the viewport.

Suggested fix: end excerpts at a word or sentence boundary and label them as previews.

## Coverage and evidence

The retained review contains **372 supplemental journeys** and **178/178 passing kit journeys**, including the kit's lifecycle, terminal restoration, save/credential repair, exact-size transcript and 140 key cases. The 114 mode journeys all reach complete results and saved-reader ends. All 18 guided-chain proofs use only Enter after the initial brief until the PRD reader. The six NO_COLOR cases have no explicit foreground/background color sequences; all 12 plain/dumb synthetic sends exit 0. There are 342 retained mode/operator letter checks, plus the setup, composer and filter journeys.

Native captures use Terminal.app, Menlo 12, private fixture homes and loopback providers. Only synthetic credentials and content were used; no real provider calls, user settings or user `.env` were used. Structural state drives readiness; visible native frames and text determine findings. Capture window-title IDs belong to the harness. Only owned review processes and windows were closed.

Text and PNG capture are sequential, not atomic. An initial F8 text frame preceded redraw; stable later frames were used. One replacement startup-help process was accidentally launched before its predecessor exited. Those attempts were excluded, archived and completely rerun after both exited, under an exclusive capture lock. No finding uses the excluded attempts. No external interference or geometry disturbance was observed in the valid set. See [the exclusion record](round-10-evidence/excluded-startup-overlap.json) and [verification](round-10-evidence/verification.json).

All scored frames have text/ANSI partners and valid PNGs. No recorded owned Terminal window remains open. The [kit summary and index](round-10-evidence/kit/index.md), [complete coverage CSV](round-10-evidence/coverage.csv), [frame index](round-10-evidence/frames.csv), [finding-source map](round-10-evidence/finding-map.json) and [provenance](round-10-evidence/provenance.json) make the evidence traceable. R in the tables means reached, including reached defects.

### Guided-chain conditions and views not reachable

- **Free roster:** the full Tournament → Blow it up → Patch → Negative Nancy → PRD chain completes using Enter only.
- **Paid 8,192-token starting members:** the first Tournament is refused by the context guard. The preselected model-change repair preserves the brief, selects larger free members, and the full chain then completes with Enter only. A full chain retaining the original 8K members was not reachable.
- **Paid roster with insufficient PRD budget:** the fixture reports $4.99 synthetic spend against a $5 cap at the end of Nancy. PRD admission is refused; the default free-roster repair completes it. PRD execution retaining the original paid roster under that exhausted cap was not reachable, as expected.
- **30×10:** full menu/help content is guarded below the 80×24 minimum. F1 help becomes visible after resize; resize and quit are verified. No full application view at 30×10 is claimed.
- **Setup quit:** F1 leaves the self-contained continue/quit choice unchanged; no separate help overlay was reachable. Enter continues setup.
- **Setup Expert via `e`:** no separate view or editable surface appeared through that advertised action (F12). Ctrl+G expert mode is reached and tested separately.
- **Plain/dumb:** these intentionally show noninteractive guidance and headless output; there is no fullscreen F1 menu in those command outputs. F9 concerns the output they actually produce.

No other requested screen remains untested. Failure cases with no result have no saved file until a healthy retry; the completed per-mode reader coverage is recorded separately below.

### Six complete saved-file read-throughs

Forge, Decide, Forecast, Write the PRD, Negotiate and Rank were read from beginning to end as saved documents and through every distinct native reader page. The [read-through log](round-10-evidence/read-throughs.json) records document hashes and source pages; [the evidence index](round-10-evidence/index.md) links the committed documents and complete reader-page sets. Findings concern presentation; synthetic rubric text and model judgments were not treated as product-quality evidence.

### Full screen × size × theme table

R = reached with native PNG and text/ANSI retained. R records coverage, not a clean bill of health; findings apply to reached screens. D/D = dark app/dark Terminal, L/L = light app/light Terminal, L/D = light app/dark Terminal. Detailed frame paths are in coverage.csv and frames.csv.

| Screen | 80 D/D | 80 L/L | 80 L/D | 120 D/D | 120 L/L | 120 L/D |
|---|---|---|---|---|---|---|
| Tournament — Start / F1 | R | R | R | R | R | R |
| Tournament — Build or Break menu / F1 | R | R | R | R | R | R |
| Tournament — Material / letters / F1 | R | R | R | R | R | R |
| Tournament — Participants / letters / F1 | R | R | R | R | R | R |
| Tournament — Running / F1 | R | R | R | R | R | R |
| Tournament — Finished result / F1 | R | R | R | R | R | R |
| Tournament — Saved reader / F1 | R | R | R | R | R | R |
| Tournament — Saved reader end | R | R | R | R | R | R |
| Forge — Start / F1 | R | R | R | R | R | R |
| Forge — Build or Break menu / F1 | R | R | R | R | R | R |
| Forge — Material / letters / F1 | R | R | R | R | R | R |
| Forge — Participants / letters / F1 | R | R | R | R | R | R |
| Forge — Running / F1 | R | R | R | R | R | R |
| Forge — Finished result / F1 | R | R | R | R | R | R |
| Forge — Saved reader / F1 | R | R | R | R | R | R |
| Forge — Saved reader end | R | R | R | R | R | R |
| Debate — Start / F1 | R | R | R | R | R | R |
| Debate — Build or Break menu / F1 | R | R | R | R | R | R |
| Debate — Material / letters / F1 | R | R | R | R | R | R |
| Debate — Participants / letters / F1 | R | R | R | R | R | R |
| Debate — Running / F1 | R | R | R | R | R | R |
| Debate — Finished result / F1 | R | R | R | R | R | R |
| Debate — Saved reader / F1 | R | R | R | R | R | R |
| Debate — Saved reader end | R | R | R | R | R | R |
| Decide — Start / F1 | R | R | R | R | R | R |
| Decide — Build or Break menu / F1 | R | R | R | R | R | R |
| Decide — Material / letters / F1 | R | R | R | R | R | R |
| Decide — Participants / letters / F1 | R | R | R | R | R | R |
| Decide — Running / F1 | R | R | R | R | R | R |
| Decide — Finished result / F1 | R | R | R | R | R | R |
| Decide — Saved reader / F1 | R | R | R | R | R | R |
| Decide — Saved reader end | R | R | R | R | R | R |
| Forecast — Start / F1 | R | R | R | R | R | R |
| Forecast — Build or Break menu / F1 | R | R | R | R | R | R |
| Forecast — Material / letters / F1 | R | R | R | R | R | R |
| Forecast — Participants / letters / F1 | R | R | R | R | R | R |
| Forecast — Running / F1 | R | R | R | R | R | R |
| Forecast — Finished result / F1 | R | R | R | R | R | R |
| Forecast — Saved reader / F1 | R | R | R | R | R | R |
| Forecast — Saved reader end | R | R | R | R | R | R |
| Write the PRD — Start / F1 | R | R | R | R | R | R |
| Write the PRD — Build or Break menu / F1 | R | R | R | R | R | R |
| Write the PRD — Material / letters / F1 | R | R | R | R | R | R |
| Write the PRD — Participants / letters / F1 | R | R | R | R | R | R |
| Write the PRD — Running / F1 | R | R | R | R | R | R |
| Write the PRD — Finished result / F1 | R | R | R | R | R | R |
| Write the PRD — Saved reader / F1 | R | R | R | R | R | R |
| Write the PRD — Saved reader end | R | R | R | R | R | R |
| Negotiate — Start / F1 | R | R | R | R | R | R |
| Negotiate — Build or Break menu / F1 | R | R | R | R | R | R |
| Negotiate — Material / letters / F1 | R | R | R | R | R | R |
| Negotiate — Participants / letters / F1 | R | R | R | R | R | R |
| Negotiate — Running / F1 | R | R | R | R | R | R |
| Negotiate — Finished result / F1 | R | R | R | R | R | R |
| Negotiate — Saved reader / F1 | R | R | R | R | R | R |
| Negotiate — Saved reader end | R | R | R | R | R | R |
| Rank — Start / F1 | R | R | R | R | R | R |
| Rank — Build or Break menu / F1 | R | R | R | R | R | R |
| Rank — Material / letters / F1 | R | R | R | R | R | R |
| Rank — Participants / letters / F1 | R | R | R | R | R | R |
| Rank — Running / F1 | R | R | R | R | R | R |
| Rank — Finished result / F1 | R | R | R | R | R | R |
| Rank — Saved reader / F1 | R | R | R | R | R | R |
| Rank — Saved reader end | R | R | R | R | R | R |
| Survey — Start / F1 | R | R | R | R | R | R |
| Survey — Build or Break menu / F1 | R | R | R | R | R | R |
| Survey — Material / letters / F1 | R | R | R | R | R | R |
| Survey — Participants / letters / F1 | R | R | R | R | R | R |
| Survey — Running / F1 | R | R | R | R | R | R |
| Survey — Finished result / F1 | R | R | R | R | R | R |
| Survey — Saved reader / F1 | R | R | R | R | R | R |
| Survey — Saved reader end | R | R | R | R | R | R |
| Census — Start / F1 | R | R | R | R | R | R |
| Census — Build or Break menu / F1 | R | R | R | R | R | R |
| Census — Material / letters / F1 | R | R | R | R | R | R |
| Census — Participants / letters / F1 | R | R | R | R | R | R |
| Census — Running / F1 | R | R | R | R | R | R |
| Census — Finished result / F1 | R | R | R | R | R | R |
| Census — Saved reader / F1 | R | R | R | R | R | R |
| Census — Saved reader end | R | R | R | R | R | R |
| Blow it up — Start / F1 | R | R | R | R | R | R |
| Blow it up — Build or Break menu / F1 | R | R | R | R | R | R |
| Blow it up — Material / letters / F1 | R | R | R | R | R | R |
| Blow it up — Participants / letters / F1 | R | R | R | R | R | R |
| Blow it up — Running / F1 | R | R | R | R | R | R |
| Blow it up — Finished result / F1 | R | R | R | R | R | R |
| Blow it up — Saved reader / F1 | R | R | R | R | R | R |
| Blow it up — Saved reader end | R | R | R | R | R | R |
| Negative Nancy — Start / F1 | R | R | R | R | R | R |
| Negative Nancy — Build or Break menu / F1 | R | R | R | R | R | R |
| Negative Nancy — Material / letters / F1 | R | R | R | R | R | R |
| Negative Nancy — Participants / letters / F1 | R | R | R | R | R | R |
| Negative Nancy — Running / F1 | R | R | R | R | R | R |
| Negative Nancy — Finished result / F1 | R | R | R | R | R | R |
| Negative Nancy — Saved reader / F1 | R | R | R | R | R | R |
| Negative Nancy — Saved reader end | R | R | R | R | R | R |
| Grill — Start / F1 | R | R | R | R | R | R |
| Grill — Build or Break menu / F1 | R | R | R | R | R | R |
| Grill — Material / letters / F1 | R | R | R | R | R | R |
| Grill — Participants / letters / F1 | R | R | R | R | R | R |
| Grill — Running / F1 | R | R | R | R | R | R |
| Grill — Finished result / F1 | R | R | R | R | R | R |
| Grill — Saved reader / F1 | R | R | R | R | R | R |
| Grill — Saved reader end | R | R | R | R | R | R |
| Debug — Start / F1 | R | R | R | R | R | R |
| Debug — Build or Break menu / F1 | R | R | R | R | R | R |
| Debug — Material / letters / F1 | R | R | R | R | R | R |
| Debug — Participants / letters / F1 | R | R | R | R | R | R |
| Debug — Running / F1 | R | R | R | R | R | R |
| Debug — Finished result / F1 | R | R | R | R | R | R |
| Debug — Saved reader / F1 | R | R | R | R | R | R |
| Debug — Saved reader end | R | R | R | R | R | R |
| Trace — Start / F1 | R | R | R | R | R | R |
| Trace — Build or Break menu / F1 | R | R | R | R | R | R |
| Trace — Material / letters / F1 | R | R | R | R | R | R |
| Trace — Participants / letters / F1 | R | R | R | R | R | R |
| Trace — Running / F1 | R | R | R | R | R | R |
| Trace — Finished result / F1 | R | R | R | R | R | R |
| Trace — Saved reader / F1 | R | R | R | R | R | R |
| Trace — Saved reader end | R | R | R | R | R | R |
| Probe — Start / F1 | R | R | R | R | R | R |
| Probe — Build or Break menu / F1 | R | R | R | R | R | R |
| Probe — Material / letters / F1 | R | R | R | R | R | R |
| Probe — Participants / letters / F1 | R | R | R | R | R | R |
| Probe — Running / F1 | R | R | R | R | R | R |
| Probe — Finished result / F1 | R | R | R | R | R | R |
| Probe — Saved reader / F1 | R | R | R | R | R | R |
| Probe — Saved reader end | R | R | R | R | R | R |
| Crosscheck — Start / F1 | R | R | R | R | R | R |
| Crosscheck — Build or Break menu / F1 | R | R | R | R | R | R |
| Crosscheck — Material / letters / F1 | R | R | R | R | R | R |
| Crosscheck — Participants / letters / F1 | R | R | R | R | R | R |
| Crosscheck — Running / F1 | R | R | R | R | R | R |
| Crosscheck — Finished result / F1 | R | R | R | R | R | R |
| Crosscheck — Saved reader / F1 | R | R | R | R | R | R |
| Crosscheck — Saved reader end | R | R | R | R | R | R |
| Readback — Start / F1 | R | R | R | R | R | R |
| Readback — Build or Break menu / F1 | R | R | R | R | R | R |
| Readback — Material / letters / F1 | R | R | R | R | R | R |
| Readback — Participants / letters / F1 | R | R | R | R | R | R |
| Readback — Running / F1 | R | R | R | R | R | R |
| Readback — Finished result / F1 | R | R | R | R | R | R |
| Readback — Saved reader / F1 | R | R | R | R | R | R |
| Readback — Saved reader end | R | R | R | R | R | R |
| Tune — Start / F1 | R | R | R | R | R | R |
| Tune — Build or Break menu / F1 | R | R | R | R | R | R |
| Tune — Material / letters / F1 | R | R | R | R | R | R |
| Tune — Participants / letters / F1 | R | R | R | R | R | R |
| Tune — Running / F1 | R | R | R | R | R | R |
| Tune — Finished result / F1 | R | R | R | R | R | R |
| Tune — Saved reader / F1 | R | R | R | R | R | R |
| Tune — Saved reader end | R | R | R | R | R | R |

### Additional journeys and screens

| Screen | 80 D/D | 80 L/L | 80 L/D | 120 D/D | 120 L/L | 120 L/D |
|---|---|---|---|---|---|---|
| Free roster Enter-only chain | R | R | R | R | R | R |
| Paid 8K starting roster → context repair → Enter-only chain | R | R | R | R | R | R |
| Paid roster → PRD budget refusal → free repair | R | R | R | R | R | R |
| No key / empty key / masked paste / key help | R | R | R | R | R | R |
| Empty submission and setup recovery | R | R | R | R | R | R |
| Rejected key and replacement | R | R | R | R | R | R |
| Paid-scan consent / model picker / save | R | R | R | R | R | R |
| No models answered / retry / ready | R | R | R | R | R | R |
| Composer / transcript search / palette / help filter: letters and defaults | R | R | R | R | R | R |
| Failure: member rate limit | R | R | R | R | R | R |
| Failure: malformed member reply | R | R | R | R | R | R |
| Failure: context refusal | R | R | R | R | R | R |
| Failure: daily budget refusal | R | R | R | R | R | R |
| Failure: connection dropped / quit / resume / retry / reader end | R | R | R | R | R | R |
| Failure: no answers / retry | R | R | R | R | R | R |
| Failure: cancel while running / retry | R | R | R | R | R | R |
| Debate live pause / ordinary letters / F1 / valid continuation | R | R | R | R | R | R |
| Grill live pause / ordinary letters / F1 / valid continuation | R | R | R | R | R | R |
| Debug live pause / ordinary letters / F1 / valid continuation | R | R | R | R | R | R |
| Readback live pause / ordinary letters / F1 / valid continuation | R | R | R | R | R | R |
| Census live pause / ordinary letters / F1 / valid continuation | R | R | R | R | R | R |
| Rate-limited member: details / full reader end | R | R | R | R | R | R |
| Malformed member: details / full reader end | R | R | R | R | R | R |
| Room and next-stage confirmation / F1 | R | R | R | R | R | R |
| Unsaved quit / F1 / y blocked in help / keep editing | R | R | R | R | R | R |
| Help topics / global keys / index / search | R | R | R | R | R | R |
| Theme picker / F1 / cancel | R | R | R | R | R | R |
| $ modes / @ members / / commands completion / F1 | R | R | R | R | R | R |
| F12 diagnostics / F1 | R | R | R | R | R | R |
| F8 model details / choose member / Enter / F1 | R | R | R | R | R | R |
| F7 status details / F1 / end | R | R | R | R | R | R |
| Cost confirmation / F1 / safe y / default cancel / explicit approve | R | R | R | R | R | R |
| Follow guided fenced-plan help / refusal / plain-plan recovery | R | R | R | R | R | R |
| Long masked paste / F1 / key check / scan / F1 | R | R | R | R | R | R |
| F9 Trace claim / F6 transcript focus / F1 | R | R | R | R | R | R |
| F5 inline grid / history paging / F1 | R | R | R | R | R | R |
| Setup quit choice / F1 attempted / Enter continue | R | R | R | R | R | R |
| Emoji / wide / RTL / 3000-character line / reader end | R | R | R | R | R | R |
| NO_COLOR hostile input / reader end | R | R | R | R | R | R |
| Explicit plain entry / modes / synthetic send | R | R | R | R | R | R |
| TERM=dumb entry / modes / synthetic send | R | R | R | R | R | R |
| Preflight Enter cancel / draft / default / history recall | R | R | R | R | R | R |
| Preflight Esc cancel / draft / default / history recall | R | R | R | R | R | R |
| Setup e Expert / F1 / Enter outcome | R | R | R | R | R | R |
| Ctrl+G expert root / Enter / Build / result / admission / F1 | R | R | R | R | R | R |
| Build list / selected Census / Enter / input / F1 | R | R | R | R | R | R |
| Opening room model check / F1 / ? help / ready | R | R | R | R | R | R |

### Tiny window

| Screen | 30×10 D/D | 30×10 L/L | 30×10 L/D |
|---|---|---|---|
| Guard / F1 / Enter / resize to 80×24 / menu | R | R | R |
| Guard / Ctrl+C / exit receipt | R | R | R |

## Full archive and tooling

Full capture archive: `/Users/shoemoney/squad-review10-retained` — **3,623,475,701 bytes (3.37 GiB), 10,850 native PNGs**, measured 2026-12-03T07:32:50Z. It includes archived attempts; the valid scored supplemental frames are indexed separately. The complete set remains on disk. Finding-cited captures, representative journey captures, coverage/index files and the six read-through documents/pages are committed instead of the full thousands of images.

The supplied state-aware kit and native permissions were sufficient for this review. A shared capture lock built into the kit would prevent overlapping invocations; a render acknowledgement would reduce text/PNG redraw timing ambiguity. A VoiceOver read-through and a physical clipboard check would add platform accessibility confidence beyond the fixture/PTY checks. No additional provider account access was needed.
