# Squad UX review — round 6

Reviewed 2026-12-01. Overall: **6.7/10**. Setup and the small guided examples are approachable. Real saved artifacts and refusals still interrupt the intended journey; activity guidance sometimes contradicts completion. I would use this beta, but would not yet expect the consistency of a mature terminal tool.

## Method and evidence boundaries

I opened and visually inspected **42 distinct PNGs**: 19 on-ramp captures, 2 theme-evidence captures, 9 v0.8 feature captures, and 12 real-run captures. I opened **5 distinct timestamped transcripts**, sampling recorded UI states and extracting changed guidance/error/menu lines across their screen blocks; I did not read every generated plan or every repeated streaming screen. They are run-05 paid-cheap, free refusal, free/expert, and run-06 paid-flagship and free, each at `review/transcript.txt`. I also read five paired TXT captures, the three capture indexes/grids, relevant README sections and in-app help text under `crates/squad-tui/src/help/content/`. No builds, app launches, tournaments, provider calls or live installation tests were performed. Missing run-05 artifacts were copied from the specified 192.168.1.27 path.

Evidence is not one release: on-ramp index identifies `e5d132cf`; theme evidence `cae1d0a1`; feature captures `e5dcdccf`; run-05 `ce080570`; run-06 `e8ec0b87` (v0.7). Findings below belong to those recordings, and are not proof that current HEAD reproduces them. Fixture answers and charges are synthetic; live runs are wide 160×55 terminals, not proof of live 80×24 behavior. The benchmark is the clarity, stable hierarchy and keyboard economy I expect from lazygit, k9s, btop, helix, gitui and yazi; I did not run those applications side by side this round.

Private evidence roots, abbreviated below:

- **R05:** `/data/Projects/Squad-test-runs/shoe-marketplace-tournament/run-05-2026-12-01-ce080570/`
- **R06:** `/data/Projects/Squad-test-runs/shoe-marketplace-tournament/run-06-2026-12-01-e8ec0b87/`
- **O:** [on-ramp captures](../onramp-evidence/index.md)
- **T:** [theme captures](../theme-evidence/grid.md)
- **V:** [v0.8 feature captures](../v0.8.0-features/captures/grid.md)

The private roots are local evidence references, not portable repository links. No private brief or generated plan is reproduced here.

## Scores

### First-run and setup — 8/10

O `80x24-dark-01-no-key`, `02-rejected-key`, `03-browser-unavailable`, `06-free-picker` and `07-paid-scan-consent` form a credible first-run experience: three numbered steps, a key-page link, explicit rejection feedback, a copyable SSH fallback, free/paid separation, selection ticks and persistent exit/help controls. The paid scan states its estimated ceiling and daily budget before approval. Mono retains selection meaning. The picker is busy but useful. Installation, key masking during actual typing, and native laptop terminal behavior remain untested, so this is not an install-success score.

### Never hitting a wall — 6/10

Most inspected screens show keys and a way out; O `10-all-models-fail` gives retry/back/quit, and startup offers three labelled doors with a selected default. But R05 free refusal at transcript **00:05.993** gives only “Read the error details; use /help,” while R05 paid **08:41.265** silently loses the desired attack/revision actions. R06 completed results still recommend waiting and stopping. Exits exist; a useful next action is not consistently evident. A confirmation also labels Y/N without showing a selected default.

### In-app help and discoverability — 7/10

O `23-contest-help` visibly offers paging, topic index, search, globals and several close keys. Help text describes focus, message actions, selection, contextual retry, sessions, exports and guided/expert modes. That is substantial coverage, and F1/Ctrl+P are repeated in the room footer. However, the inspected error help spends much of the first page on accounting and separate timeout clauses for two models; the immediate recovery advice is pushed down. I could read the controls, but did not drive search, example insertion or back navigation.

### Visual polish against the reference TUIs — 7/10

The model rail, message rules, consistent footer, visible focus markers and restrained theme backgrounds establish a recognizable application. V `tokyo-night-theme-start` and `github-light-theme-picker` look deliberate. Against the named TUIs' standard of stable, quickly scanned panels, Squad still reads too much like a decorated log: repeating prompts, multiple competing status areas, clipped result summaries and diagnostic prose mixed into the reading surface. O `18-debate-refused-no-judge` even joins sentences without spaces. This is usable polish, short of a finished terminal workspace.

### Information density and layout at 80×24 — 6/10

O `23-contest-working` keeps the editor, participant state and contest phase visible, but five lines of waiting/accounting/rate-limit text compete with roughly thirteen rows of transcript. The model rail shows six members and “+3 more”; at 140×42 it can show all nine. V/T result menus preserve all action names at 80 columns, but descriptions truncate despite substantial unused space below. The minimum size is functional; it does not yet prioritize information as effectively as I expect from the benchmark tools.

### Speed and feedback while models work — 6/10

R06 paid stream timings document OpenAI's first visible provider text at 172.761 seconds, with completion at 173.023 seconds; that is provider-side evidence, not measured input latency. Screens show progress, voting counts, retry countdowns and a stop path. R06 free **10:02.745** explains Ultra's ten-minute forfeit and says the tournament continues with four entries. Good feedback survives slow providers. But R06 paid **18:08.903** shows “Working 7:16” beside a two-minute per-model allowance, and the same Working footer persists after completion. I cannot trust the primary progress line without interpreting its clock myself.

### Guided flow — 6/10

O `21-guided-build`, `21-guided-participants`, `23-guided-tournament-result` and V `solarized-light-theme-now-what` explain intent, participants, saved output and a suggested Plan → Attack → Patch → PRD path. The revised Keep going/Finish grouping is easy to scan. The live R05 paid champion screen, however, offers only Rematch and Leave for a realistic large report, and free admission exits the wizard into a failed draft. The small examples communicate the product well; the recorded real journey does not reliably deliver its next step.

### Expert and power-user flow — 7/10

V `mono-theme-expert-start` exposes compact plan/break/chat choices, `$` discovery and Ctrl+G, while R05 free/expert completes a separate short three-entrant contest and returns to a command-ready prompt. F6 focus, transcript search, message actions and command palette are documented. The small live result has compact follow-up keys without burying history. However, `[q]uit` in that result actually leaves the menu, while Ctrl+C exits the app, and the feature expert result stacks repeated completion/help lines. Clipboard fidelity, terminal key delivery and real responsiveness are unverified.

### Themes — 8/10

Across the inspected dark, light, mono, Catppuccin Mocha/Latte, GitHub Light, Solarized Light, Nord, Tokyo Night, Gruvbox Dark and Dracula examples, the active row remains identifiable, including in mono. The picker fits its categories and shows preview, keep, restore, help and exit controls on one screen. No material theme-specific legibility failure was apparent in this sample. This is visual inspection of eleven palettes across unevenly sampled states, not a measured contrast audit or certification of all nineteen built-ins.

### Error and failure states — 6/10

Key rejection, browser failure and no-model setup failure use plain language and useful controls. Ultra's live forfeit names what failed, elapsed time and continuation; F7 can reveal the provider 504. The weaker states are context refusal without the limiting model/bounds, a no-judge failure that defaults to an unchanged retry, and accounting guidance that overwhelms an unrelated task. Help knows more recovery detail than the immediate screens communicate. Native cutoffs and missing ballots are recorded, but I cannot infer their visibility from event timestamps alone.

### Overall — 6.7/10

This is the equal-weight mean of the ten scores. Setup and theme work are ahead of recovery and large-result continuity. The first fixes should restore the real guided journey and make the primary status authoritative; additional decorative work would change my judgment much less.

## Findings, most serious first

### 1. Large results silently remove the continuation journey — **blocks**

**Evidence:** R05 paid-cheap transcript **08:41.265**, original `tournament-now-what.png`, and `menu-limit-parser-proof.json`. The champion menu contains only Rematch and Leave. The saved report is 73,971 UTF-8 bytes; recorded parser checks reject the constructed Blow it up and Nancy submissions at 75,047/75,062 bytes against a 32,768-byte limit.

**User impact:** After paying and waiting for a substantial result, the user cannot take the promised next step through the menu and receives no explanation. This blocks continuation, not exiting or retaining the saved result. The controller's later attempt to press an absent key is a separate automation error.

**Concrete fix:** Pass a saved artifact reference through a typed follow-up request instead of expanding the whole artifact into the composer command. Keep unavailable actions visible with a reason and a recovery choice. Until artifact references work, offer a selected “Choose a section to review,” plus “Open saved result” and “Leave”; never silently remove the advertised journey. Verify with this report's byte sizes, not only tiny fixture output.

### 2. Context refusal loses guided recovery — **blocks**

**Evidence:** R05 free transcript **00:05.993**; original `tournament-refused.png` captured around **00:43.994**. “Contest step does not fit the model context” is followed by generic help advice; the generated command remains in the composer. No limiting model or numeric requirement is shown.

**User impact:** Setup appeared successful and “everyone” was a valid guided selection. The user must now understand context budgeting and command editing to continue. Esc exits the notice, but it does not explain how to make this task fit.

**Concrete fix:** Preserve the guided material and participants step. Identify the failing model and required/available context, then offer a selected “Choose a compatible roster,” “Edit material” and “Back to start,” with exit controls. Preflight compatibility before offering an all-participant start where possible. Do not assume fewer entrants alone fixes this particular refusal; the evidence does not identify its exact limiting model.

### 3. Completed tournaments retain active-work instructions — **confuses**

**Evidence:** R06 paid original `05-terminal.png` at approximately **22:21**, `06-saved.png` approximately **22:25**, and transcript **22:21.020–22:23.394**. Complete/save content coexists with “Working 11:28/11:33,” “Wait” and `/stop`. R06 free `05-terminal.png`, transcript **32:45.350**, does the same with “Working 22:19.” Retained native summaries/regression notes report settled work and accounting.

**User impact:** The result says finished while the footer says continue waiting. Users may wait unnecessarily or try to stop work that has already ended; successful saving does not clear the ambiguity.

**Concrete fix:** Derive activity guidance from current runnable/in-flight work and accounting independently. On settlement, clear generation clocks and show Complete with Save/Open result/Back choices; show a separate accounting-only state only while accounting is actually pending. Verify both live-recorded terminal endings against an equivalent offline replay fixture.

### 4. Elapsed clock and timeout refer to different scopes — **confuses**

**Evidence:** R06 paid replay `frame-0202-001088.903.png`, **18:08.903**, shows “Working 7:16 · each model has up to 2 min.” Later transcript/index episodes extend that elapsed value beyond eleven minutes.

**User impact:** A reasonable reader thinks a two-minute deadline has failed. The screen does not explain whether elapsed means phase, contest, attempt or sequential voters.

**Concrete fix:** Label both scopes: “Voting: 3/5 settled · current vote 0:xx / 2:00,” with round total separately if useful. Reset the attempt timer when the corresponding work changes. Keep detailed provider timing in F7. This finding concerns clock presentation, not proof of an actual deadline bug.

### 5. Failure menu recommends an unchanged retry for a missing prerequisite — **confuses**

**Evidence:** O `80x24-dark-18-debate-refused-no-judge.png` and paired TXT. The screen states that a non-debating judge is required, then selects “Retry — same prompt, same models.” “Change models” is second. “Save what exists” says to retry saving despite the headline already naming a saved partial file. The paragraph also renders `editing.▶ Chat`, `Send.Models` and `scan.Credits` without spacing.

**User impact:** The default appears to repeat a deterministic failure. Saving and billing advice obscure the one repair that matters.

**Concrete fix:** Select “Change models / add a separate judge”; disable unchanged retry with its prerequisite explanation. Show save recovery only after a save failure. Generate recovery text as separate wrapped rows with explicit spacing, rather than concatenated sentences. Retain Leave and app exit.

### 6. Routine status prose consumes the small viewport — **confuses**

**Evidence:** O `80x24-dark-23-contest-working`, `23-contest-details` and `23-contest-help`, compared with `140x42-dark-23-contest-working`. Waiting, reserve explanation, help redirection and rate-limit countdown occupy multiple permanent rows; error help repeats timeout clauses for both live models before much recovery content.

**User impact:** At minimum size, the explanation of status pushes out the work itself. A user looking for the current model/phase has to distinguish accounting, provider activity and errors in several places.

**Concrete fix:** Use one primary row for phase/progress, one exceptional notice row, and a stable command footer. Put reserve definitions and per-model limits behind F7/F1. Let current recovery outrank generic accounting advice; keep remaining notices in a discoverable list. Check that a nine-member room still exposes useful transcript space at 80×24.

### 7. Confirmation has labelled controls but no visible default — **confuses**

**Evidence:** R06 paid `paid-cost-confirmation.png`, transcript **00:13.335**. Cost, reserve and remaining budget are explicit, followed by `Y Confirm · N Cancel`; no selected choice or Enter behavior is displayed.

**User impact:** It is possible to proceed or cancel, but the default action is unclear at a consequential decision. This falls short of the requested selected-option rule even though it is not a hard dead end.

**Concrete fix:** Render `[N Cancel]` selected and `[Y Confirm]`, with arrows/Enter and Esc described. If confirmation intentionally requires the literal Y key, state that explicitly and show Cancel as the default. Preserve explicit approval before spending.

### 8. Compact expert output duplicates guidance and mislabels leaving — **confuses**

**Evidence:** V `80x24-catppuccin-mocha-theme-expert.png` and Latte equivalent: result summary, save/export hints, expert notice, `Esc close`, another completion line and compact actions stack at the bottom. R05 free/expert `expert-result-one-line.png`, near transcript **02:15.527**, offers `[q]uit`; `expert-return-prompt.png` demonstrates return to the prompt.

**User impact:** Expert mode spends scarce space restating the result and uses “quit” for a different action from Ctrl+C quit. A new power user cannot infer scope reliably from that label.

**Concrete fix:** Keep one completion summary and one action strip. Label the action `[q] Back to prompt` or `[q] Leave result`; reserve “Exit app” for Ctrl+C. Clearly show the current default and make its scope consistent in guided and expert views.

### 9. Descriptions truncate while usable space remains — **cosmetic**

**Evidence:** T `80x24-mono-theme-now-what`, V Solarized Light and Gruvbox Dark equivalents. Attack/Nancy/PRD descriptions end in ellipses while several rows below are blank.

**User impact:** Action names survive, so this does not block selection. But the new user loses the explanation that differentiates expensive or complex modes.

**Concrete fix:** Wrap the selected action's description into a bounded detail area using those spare rows. Keep keys and action names at fixed positions. Verify emoji width with the target terminal/font before relying on icons for alignment.

Nothing material left was observed in the sampled theme-picker controls, key rejection, browser-link fallback or all-models-failed setup recovery. That statement applies only to those inspected states.

## Where a user could still hit a wall

This is an inventory of the inspected decision states, not a claim to enumerate unrecorded application states. An exit-only hint is distinguished from recovery, and misleading instructions count even when keys are visible.

| Screen/state in the inspected evidence | Next-step assessment |
|---|---|
| R05 paid large champion, 08:41.265 | **Continuation wall:** attack/revise actions absent without explanation. Rematch/Leave and Esc are shown. Finding 1. |
| R05 free context refusal, 00:05.993 through original refusal still | **Recovery wall:** only generic error/help and dismiss; user must invent the compatible retry. Finding 2. |
| R06 paid Complete/save and free Complete | **Misleading next step:** Wait/stop remains after success. Save/export/dismiss/quit exist, but primary state conflicts. Finding 3. |
| R06 paid voting, 18:08.903 | **Wait ambiguity:** current attempt's remaining time is not shown; elapsed scope is unclear. Wait/stop exist. Finding 4. |
| O no-judge failure | **Default recovery trap:** unchanged retry selected despite unmet judge requirement. Change models and Leave are visible. Finding 5. |
| R06 paid confirmation | **Default missing:** Y/N actions exist; preselected/default behavior is not shown. Finding 7. |
| V expert result and R05 short expert result | **Exit-scope ambiguity:** quit/close/leave wording competes; command-ready return is recorded. Finding 8. |
| O key entry/rejection/browser unavailable | No observed wall: check, key page/link, help and quit are shown. |
| O free picker, mono picker, all-models-failed, paid-scan consent | No observed wall: save/select/retry/back/quit or free/paid scan choices are labelled. The paid scan defaults to free on Enter. |
| O Build, participants and expert offer; V guided and expert startup | No observed wall: selected choices/default everyone, backward navigation, help/command escape and app exit are shown. |
| O small champion result; T/V small survey Now what | No observed wall: selected follow-up and leave paths survive. Truncated descriptions are a lesser clarity issue. |
| O working/silent/forfeit/details, R06 Ultra forfeit and diagnostics | Wait/stop and F7 exist; Ultra's continuation is explicit. O details rely on F7 show/hide wording in the transcript card, while help supplies the explanation. Crowding makes these paths harder to scan. |
| O error help | No observed wall: paging, index, search and close keys shown. Reaching the right recovery content is slower than necessary. |
| T/V Markdown reading and R05 expert returned prompt | No observed wall: focus/search/help/commands/quit visible; transcript reading remains available. |
| V GitHub Light/Dracula theme picker | No observed wall: arrows preview, Enter keeps, Esc restores, F1 help and Ctrl+C exit. |

No inspected state was completely devoid of a key hint or exit. The material failures are missing task recovery, missing continuation and contradictory guidance, not a terminal that cannot be escaped.

## What I could not judge

- **Current HEAD fixes:** the recordings identify distinct older commits. No same-commit, complete live guided journey is present across this evidence set.
- **Large-result follow-ups:** no paid live Blow it up/Nancy/Patch chain ran after R05's menu limitation. Small synthetic menus do not verify large artifact transport, cost approval, freshness or retained findings.
- **Hands-on feel:** key-to-paint latency, smooth scrolling, focus transitions, paste behavior, clipboard, selection and screen-reader semantics require interaction. Provider timing is not TUI responsiveness.
- **Native laptop quality:** evidence uses captured/replayed xterm windows. Retina scaling, macOS key delivery, fallback emoji fonts, tmux and SSH cannot be certified from these PNGs.
- **Every mode and failure:** no comprehensive visual matrix for human-review modes, resize below minimum, room locks, disk-full/export collisions, lost connectivity, crash/resume or cancellation is inspected here. Help descriptions establish intended behavior only.
- **Contrast across all states:** eleven palettes are sampled, not all nineteen across errors, selections and disabled rows. No numeric contrast check was performed.
- **Billing attribution:** ledger versus key-wide usage differences have unknown attribution in the run artifacts. They do not establish a pricing defect. This review judges displayed cost guidance, not a financial reconciliation.
- **Replay alignment:** R05 paid index maps 08:41.265 to `frame-0400-000521.265.png`, but that opened PNG still shows voting rather than the menu named by the index/transcript. I used the original `tournament-now-what.png` to establish visible menu content. Native event time alone is not proof of what a frame displayed.
- **Quit completion:** hints are visible and a menu-to-prompt return is recorded; a final shell screen and resume instructions after every exit path were not inspected.

## Tools and access I need to review this better next round

| Tool/access | Practical request | Check enabled beyond this round |
|---|---|---|
| Offline PTY driver | A pinned release binary and fixture provider, with isolated HOME, deterministic key script and no external network | Drive every refusal/exit, paste, focus and cancellation; measure key-to-frame latency without calling models. No build needed during review. |
| Synchronized recorder | Original asciinema cast plus monotonic native-event/key timestamps and direct terminal screenshots from the same run | Verify timer transitions, actual displayed cutoff/error notices and result settlement; catch replay/index offsets. |
| Large artifact fixtures | Sanitized saved artifacts around 32 KiB, 64 KiB and the recorded 74 KiB size, plus compatible/incompatible model metadata | Test the complete result → attack → patch → PRD journey and contextual recovery at realistic boundaries. |
| Target laptop capture | A recording in Jeremy's actual terminal, with app version, font/version, cell geometry, scale, TERM and tmux status | Judge macOS shortcuts, emoji width, Retina legibility and clipboard fidelity rather than extrapolating from xterm. |
| Image comparison | ImageMagick or a similar pixel/region diff, fixed font and fixture state, before/after PNG pairs | Detect moved controls, hidden exits, clipping and unstable status regions at 80×24 and 140×42. |
| Contrast measurement | Palette RGB exports and a script calculating text/selection/disabled/error contrast, with actual terminal background values | Measure dim text and selections across all nineteen themes; visual preference alone cannot establish accessibility. |
| Matched reference captures | Same-size, same-font help/error/confirmation screenshots from lazygit, k9s, btop, helix, gitui and yazi | Make the polish comparison reproducible and concrete, rather than relying on reviewer expectations. |
| Accessibility session | Orca on Linux and VoiceOver on the laptop, with a prepared focus/reading task | Verify spoken labels, menu position, live status announcements and recovery without relying on color or screenshots. |
| Recorded failure matrix | Deterministic offline 401/429/504, context refusal, disk/write failure, disconnect and resume states, each with all available choices | Walk every end state and prove the next useful action and exit are visible. A browser is unnecessary for this TUI audit except to test the explicit key-page action. |

## PNG inspection inventory

Each name below denotes a distinct opened PNG, not merely an indexed filename. Counts: **19 + 2 + 9 + 12 = 42**.

**O (19):** `80x24-dark-01-no-key`, `80x24-dark-06-free-picker`, `80x24-dark-21-guided-build`, `80x24-dark-23-guided-tournament-result`, `80x24-dark-10-all-models-fail`, `80x24-dark-18-debate-refused-no-judge`, `80x24-dark-23-contest-working`, `80x24-dark-23-contest-silent`, `80x24-dark-23-contest-forfeit`, `80x24-dark-23-contest-help`, `140x42-dark-23-contest-working`, `140x42-light-21-guided-start`, `80x24-mono-06-free-picker`, `80x24-dark-02-rejected-key`, `80x24-dark-03-browser-unavailable`, `80x24-dark-07-paid-scan-consent`, `80x24-dark-21-guided-participants`, `80x24-dark-23-contest-details`, `80x24-dark-21-guided-offer`.

**T (2):** `80x24-light-theme-markdown`, `80x24-mono-theme-now-what`.

**V (9):** `80x24-catppuccin-mocha-theme-expert`, `80x24-github-light-theme-picker`, `80x24-solarized-light-theme-now-what`, `80x24-nord-theme-markdown`, `80x24-tokyo-night-theme-start`, `80x24-mono-theme-expert-start`, `80x24-catppuccin-latte-theme-expert`, `80x24-gruvbox-dark-theme-now-what`, `80x24-dracula-theme-picker`.

**R05 (5):** paid-cheap `review/frames/frame-0400-000521.265.png` and `tournament-now-what.png`; free `review/frames/capture-tournament-refused.png`; free/expert `expert-result-one-line.png` and `expert-return-prompt.png`.

**R06 (7):** paid-flagship `05-terminal.png`, `06-saved.png`, `paid-cost-confirmation.png`, `review/frames/frame-0202-001088.903.png`; free `manual-ultra-diagnostics.png`, `05-terminal.png`, `review/frames/frame-0055-000602.745.png`.

Recommended next action: implement findings 1–3, then record the same large-result journey on one candidate at both target sizes. Alternatives: address the compact status/help layout first, or retain this report as the beta acceptance baseline with the above gaps explicitly open. This review changes documentation only.

Review verification: 42 PNGs visually inspected, five transcripts sampled, five paired TXT screens read; no runtime verification of fixes claimed.

verified
