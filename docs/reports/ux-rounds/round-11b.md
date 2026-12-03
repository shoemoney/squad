# Squad UX review — round 11b

Reviewed starting commit: **4f8298ff54fe325756b0d5b7577e98f87dd7b27c**.

Release binary SHA-256: **19ac3fbf17725ef36046b824491e08c3efe971b55da95f0be2730be8f934f568**.

**Overall: 7.7/10.** Arithmetic mean: 69 ÷ 9 = 7.666…, rounded to one decimal. All 19 modes and the healthy guided chain reached saved results. No S1 finding was established.

## Method

Approximately 36 minutes elapsed, including build and inspection, from 2026-12-03 20:15 to 20:51 UTC. One application release was built with cargo build --release --locked -j 10 in /Users/shoemoney/squad-targets/round-11b. A separate example build supplied mock_openrouter. Every application review used the same archived release copy, without rebuilding or instrumenting it. The dedicated Cargo target was removed.

I personally opened and viewed **293 unique native Terminal captures at original resolution**, plus **three reference PNGs**: lazygit, gitui and k9s at 80×24. The committed set retains **235** native captures, all personally viewed, and occupies about **36.66 MB** before this small report. Additional overlapping help pages and discarded harness frames remain in the full archive: **/Users/shoemoney/squad-review-round-11b**, including the exact reviewed executable.

Captures came from real Terminal.app 2.15 windows, Menlo Regular 12, macOS 27.2.1, on a 1920×1080 display at scale 1. Most attached to a private tmux server with its status bar disabled. A direct Terminal close, including its native Terminate confirmation, and subsequent resume were also exercised. No rasterised PTY image substitutes for a screenshot. Pane text aided navigation; visual judgments came from screenshots. Saved-file judgments came from complete Markdown files. The comparison HTML is a derived layout, not application evidence.

Independent operational journeys began with empty HOME and working directories. Setup's final shell command reused only its own newly created settings; resume tests selected an owned previous store explicitly from another fresh HOME and empty working directory. Model URLs pointed to owned 127.0.0.1 fixtures. No real provider key, .env file, local model or external model service was inspected or used. Prices and generated prose are synthetic. The initial --help inspection ran from the checkout; later CLI checks used fresh HOME directories. Two preliminary /dev/null setup launches produced an artificial null save path and were excluded from findings.

**Independence qualification:** early broad documentation discovery exposed historical verification/review excerpts outside docs/reports, including a match in docs/e2e/tui-report.md and material embedded in public documentation. That does not satisfy the requested ban on reading any other review/test report. Those verdicts were not used as evidence or a scoring baseline. No other branch, CHANGELOG.md, starting-commit message, or prohibited file inside docs/reports was opened. Only reference-tuis and this review's own output were used in that tree. These observations are checkable, but this is **not an unqualified independent-review certification**.

Personas: **N**, a newcomer following the README quick start and highlighted free defaults; **D**, a daily user entering direct commands, recalling history and switching/resuming sessions; **M**, someone making mistakes or interrupting work. The exact four-command quick-start shell sequence is preserved at /Users/shoemoney/squad-review-round-11b/readme-exact/quick-start.sh. Setup itself opens a room; quitting that room allowed the sequence's final bare squad launch to run.

Individual modes were not repeated across every size/theme combination. Some transient F1 screens, the message-action and active Trace-claim panels, every fixture failure variant, participant-pick cancellation and every human-review variant were not reliably assessed. VoiceOver, clipboard delivery, physical keyboard timing and real provider behavior were not assessed. Missing cells are not passes or inferred defects.

## Scores

| Area | /10 | One-line justification |
|---|---:|---|
| First-run clarity | 10 | Blank/rejected keys, free/paid scan choices, setup quit cancellation and tiny setup were tried; each kept a labelled next step or way out. |
| In-app help | 6 | The topic inventory is broad, but Census gives the wrong Enter action and some panels show task-menu help (R2, R4). |
| No dead ends | 8 | All 19 modes saved results and save repair worked; a paid follow-up cancellation abandons guidance for an internal draft (R1). |
| Failure recovery | 8 | Budget, key, member and save failures offer repair; follow-up cancellation exposes implementation data (R1). |
| Visual polish against references | 7 | Readable prose and simple menus; Nord focus and incorrect mode breadcrumbs are weaker than the references (R5, R6). |
| Keyboard consistency | 7 | Enter advances the free chain, but paid follow-ups introduce another confirmation whose Enter cancels (R1). |
| Readability of results and saved files | 9 | Six complete documents were readable; resumed output locations omit the original directory (R7). |
| Speed for a repeat user | 8 | Direct commands, history and session switching work; duplicate approval and ambiguous saved locations add work (R1, R7). |
| Accessibility and plain mode | 6 | NO_COLOR retains text and selection; plain mode has no interactive journey, although the headless chain completes (R3). |

## Ranked findings

The fixture examples below use the archived binary and a freshly started mock_openrouter, never a live endpoint. For happy journeys, launch the fixture with --scenario happy --members 3, use its printed exports in a clean environment, and start the app in an empty directory with a new HOME. Its exports also add the Perplexity seat. The archived control.py and per-run launch.json files record the exact launch settings. Start a new uniquely named run when reproducing.

### R1 · S2 · Paid follow-up approval reverses Enter, then exposes an internal retry payload

**Personas:** D/M. **Screen:** follow-up approval → paid preflight → cancellation recovery; 120×36 light.

**Steps from fresh HOME:** use the happy fixture and set SQUAD_DEBATE_CONFIRM_USD=0.000001. Submit “@all $tournament Propose a service”; approve its preflight with y. At the saved champion choose b. Press Enter on the preselected “Run this step · Enter starts paid work”. A second preflight opens with Cancel selected; press Enter.

**Saw:** the first Enter does not start the follow-up; the next Enter cancels it. Recovery places “Saved follow-up: {…}”, including internal question/plan IDs and participant fields, in the composer, after leaving the guided result menu. Cancelling the original tournament preflight instead kept a readable command.

**Expected:** a comprehensible authorization sequence whose first screen accurately says whether it starts work or opens another review. Cancellation should return to the retained result or a readable draft. The daily cap must still apply; this finding does not request silent paid execution.

Evidence: [first approval](round-11b-evidence/cost-cancel/06-attack-confirm.png), [second preflight](round-11b-evidence/cost-cancel/12-attacked.png), [internal draft after cancellation](round-11b-evidence/cost-cancel/13-patch-confirm.png).

### R2 · S2 · Census help says Enter waits when it accepts the current plan

**Persona:** M. **Screen:** Census plan-review pause; 120×36 light.

**Steps from fresh HOME:** with the happy fixture submit “@all $census Build a database service”. At its first pause press F1, read the current-state paragraph, close F1 and press Enter.

**Saw:** help identifies “Waiting for plan” but says “Enter waits”. The active footer says “Enter Accept the current plan”. Enter advances the second pass and produces a saved result.

**Expected:** help must describe accepting the current plan and advancing, including the edit and stop alternatives. Waiting and accepting are different decisions.

Evidence: [decision](round-11b-evidence/human-census/02-human.png), [help](round-11b-evidence/human-census/03-human-help.png), [result after Enter](round-11b-evidence/human-census/04-next.png).

### R3 · S2 · Plain mode has no interactive route through the product

**Persona:** N using a linear terminal interface. **Screen:** --plain; native 80×24 NO_COLOR.

**Steps from fresh HOME:** run the release with --plain in an empty working directory.

**Saw:** “Plain mode has no interactive menus yet”, followed by alternative commands and a successful exit. Setup, guided decisions and interactive result reading are unavailable there. This is a disclosed capability gap, not a crash. A separate headless run plan command completed the full chain and saved a PRD.

**Expected:** a linear path through essential decisions and saved results, or a complete equivalent workflow including setup that does not require the fullscreen UI. VoiceOver itself was not assessed.

Evidence: [plain screen](round-11b-evidence/plain-native/01-start.png); [successful headless output](round-11b-evidence/headless-chain/stdout.txt) and [progress](round-11b-evidence/headless-chain/stderr.txt).

### R4 · S3 · Contextual help sometimes describes another screen

**Persona:** D. **Screens:** saved PRD reader at 80×24 dark; details/model/diagnostic panels at 120×36 dark.

**Steps from fresh HOME:** complete the default chain, choose Read the PRD and press F1. Separately complete Crosscheck, leave its result menu, open F7 then F1. F8 and F12 show the same fallback.

**Saw:** reader help leads with “Tab expands or folds More actions” and lists action-menu keys; Tab in the reader does not expose those actions. F1 from the details panel opens “Choose a task”, explaining Build a plan/Break something/Just chat rather than the active panel. Model and diagnostic panels likewise show task guidance.

**Expected:** describe the active view first, preserve it on return and distinguish actions that require leaving the reader. Its actual navigation footer is clearer than its help.

Evidence: [reader help](round-11b-evidence/quick-start/21-reader-help.png), [reader after Tab](round-11b-evidence/quick-start/22-reader-tab.png), [details](round-11b-evidence/panels-crosscheck/02-details.png), [wrong context](round-11b-evidence/panels-crosscheck/03-details-help.png).

### R5 · S3 · Nord selection is unnecessarily subtle

**Personas:** D/M. **Screens:** root/result menus and palette; 80×24 and 120×36 Nord.

**Steps from fresh HOME:** set SQUAD_THEME=nord and TERM=xterm-256color. Open the menu or Ctrl+P palette and move between rows.

**Saw:** selection uses similar foreground text and only a small grey background difference. The > marker remains, so keyboard access is retained. The selected row is harder to locate than in dark/light Squad or the blue/cyan reference selections.

**Expected:** stronger focus distinction while retaining textual and non-colour cues. No unmeasured contrast-ratio or WCAG assertion is made.

Evidence: [80×24 root](round-11b-evidence/human-readback/01-start.png), [120×36 palette](round-11b-evidence/resume-daily/08-palette.png); [reference comparison](round-11b-evidence/comparisons.html).

### R6 · S3 · Non-tournament results inherit a Tournament breadcrumb

**Persona:** D. **Screen:** completed Debate, Forge and Grill next-step menus.

**Steps from fresh HOME:** with the happy fixture submit “@member0 @member1 $debate Compare designs @judge” and wait for its saved result. The documented Forge example and Grill's default participant reproduce the same label.

**Saw:** “Debate complete” is followed by “[Tournament] → Blow it up → Patch → Negative Nancy → PRD”. Forge and Grill also show Tournament as the current stage. Survey labels its own mode correctly.

**Expected:** name the mode that completed, or use a neutral plan stage instead of reporting a tournament that did not happen.

Evidence: [Debate](round-11b-evidence/debate-valid/02-result.png), [Forge](round-11b-evidence/mode-forge/02-outcome.png), [Grill](round-11b-evidence/human-grill/04-result.png).

### R7 · S3 · Resumed saved locations omit the original directory

**Persona:** D. **Screens:** resumed result menu and reader.

**Steps from fresh HOME:** complete Tournament in empty directory A and save propose-a-service-1.md. Quit. From a new HOME and empty directory B, use --data-dir to select that owned store, resume, and open its reader.

**Saw:** “Saved to propose-a-service-1.md” and a reader header containing only that filename. B has no such file; the disk artifact remains in A. Retained session content is still readable.

**Expected:** the original absolute output path, or a clear distinction between retained session content and a file in the current working directory. A daily user should not have to reconstruct the output directory.

Evidence: [resumed location](round-11b-evidence/switch-session/03-switched.png), [reader filename](round-11b-evidence/switch-session/04-reader.png); original [Markdown](round-11b-evidence/saved/mode-tournament/propose-a-service-1.md).

## What worked and reference comparison

The free chain carried material through Tournament → Blow it up → Patch → Negative Nancy → Write the PRD and into its reader. After the initial brief, action choices used Enter; intervening F1 checks opened and closed without selecting work. The PRD visibly disclosed an uncovered definition-of-done item. Readback retained unresolved questions explicitly; Debug recorded the supplied observation. Readers expose position and end-of-document cues.

The comparisons use the supplied lazygit, gitui and k9s PNGs at 80×24. Cell counts match; fonts and pixel sizes do not: Linux xterm/DejaVu versus Mac Terminal/Menlo. Squad explains beginner choices more plainly and gives prose a useful single reading column. Lazygit/gitui provide stronger persistent context, pane focus and action-key placement. K9s selection is much easier to locate, though its header takes more rows. Squad's blank space suits prose and short decisions; weak Nord focus and incorrect breadcrumbs reduce polish. [Side-by-side comparison](round-11b-evidence/comparisons.html).

## Coverage: screen × size × theme

A link means that exact capture was personally viewed. Missing combinations are not passes. Main menus and readers cover all four looks at both normal sizes; individual mode journeys were not repeated through that full cross-product. The dark/default row uses automatic dark at 80×24 and explicit dark at 120×36. The tiny size was exercised in setup and during work.

| Screen | Theme | 80×24 | 120×36 | 60×15 |
|---|---|---|---|---|
| Start menu | Dark/default | [PNG](round-11b-evidence/quick-start/04-ready.png) | [PNG](round-11b-evidence/mode-survey/01-start.png) | Not reached — combination not run |
| Start menu | Light | [PNG](round-11b-evidence/human-grill/01-start.png) | [PNG](round-11b-evidence/human-census/01-start.png) | Not reached — combination not run |
| Start menu | Nord | [PNG](round-11b-evidence/human-readback/01-start.png) | [PNG](round-11b-evidence/second-session/01-start.png) | Not reached — combination not run |
| Start menu | NO_COLOR=1 | [PNG](round-11b-evidence/mono-reader/01-start.png) | [PNG](round-11b-evidence/human-debug/01-start.png) | Not reached — combination not run |
| Saved reader | Dark | [PNG](round-11b-evidence/quick-start/19-reader.png) | [PNG](round-11b-evidence/mode-forge/04-reader-or-state.png) | Not reached — combination not run |
| Saved reader | Light | [PNG](round-11b-evidence/human-grill/05-reader.png) | [PNG](round-11b-evidence/human-census/05-reader.png) | Not reached — combination not run |
| Saved reader | Nord | [PNG](round-11b-evidence/human-readback/05-reader.png) | [PNG](round-11b-evidence/switch-session/04-reader.png) | Not reached — combination not run |
| Saved reader | NO_COLOR=1 | [PNG](round-11b-evidence/mono-reader/03-reader.png) | [PNG](round-11b-evidence/human-debug/05-reader.png) | Not reached — combination not run |
| Key setup | Dark/default | [PNG](round-11b-evidence/bare-default/01-start.png) | [PNG](round-11b-evidence/bare-default/06-wide-setup.png) | [PNG](round-11b-evidence/bare-default/05-tiny-setup.png) |
| Rejected key | Light | [PNG](round-11b-evidence/setup-rejected/02-rejected.png) | Not reached — combination not run | Not reached — combination not run |
| Scan consent | Dark | Not reached — combination not run | [PNG](round-11b-evidence/setup-paid/02-consent.png) | Not reached — combination not run |
| Work / size guard | NO_COLOR=1 | [PNG](round-11b-evidence/interrupted/02-running.png) | Not reached — combination not run | [PNG](round-11b-evidence/interrupted/03-tiny.png) |

### All 19 modes: start to saved result

Commands are the offline documentation's examples, retained in the driver. Multiline commands used bracketed paste. Grill accepted the suggested lead, Census its current plan, Readback continued with open readings, and Debug received the O1 observation. Other mode × size × theme combinations: **not reached — no repeated journey in that combination**. Synthetic answer quality was not scored.

| Mode | Size / theme | Saved-result screen | Reader | Saved artifact |
|---|---|---|---|---|
| Debate | 120×36 dark | [PNG](round-11b-evidence/debate-valid/02-result.png) | Not reached — saved menu used; other readers assessed | [Markdown](round-11b-evidence/saved/debate-valid/compare-designs-1.md) |
| Tournament | 120×36 dark | [PNG](round-11b-evidence/mode-tournament/02-outcome.png) | [PNG](round-11b-evidence/mode-tournament/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-tournament/propose-a-service-1.md) |
| Grill | 80×24 light | [PNG](round-11b-evidence/human-grill/04-result.png) | [PNG](round-11b-evidence/human-grill/05-reader.png) | [Markdown](round-11b-evidence/saved/human-grill/build-a-database-ser-1.md) |
| Census | 120×36 light | [PNG](round-11b-evidence/human-census/04-next.png) | [PNG](round-11b-evidence/human-census/05-reader.png) | [Markdown](round-11b-evidence/saved/human-census/build-a-database-ser-1.md) |
| Crosscheck | 120×36 dark | [PNG](round-11b-evidence/mode-crosscheck/02-outcome.png) | [PNG](round-11b-evidence/mode-crosscheck/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-crosscheck/maintain-service-1.md) |
| Survey | 120×36 dark | [PNG](round-11b-evidence/mode-survey/02-outcome.png) | [PNG](round-11b-evidence/mode-survey/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-survey/why-test-software-1.md) |
| Probe | 120×36 dark | [PNG](round-11b-evidence/mode-probe/02-outcome.png) | [PNG](round-11b-evidence/mode-probe/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-probe/intermittent-noise-1.md) |
| Forge | 120×36 dark | [PNG](round-11b-evidence/mode-forge/02-outcome.png) | [PNG](round-11b-evidence/mode-forge/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-forge/write-a-concise-anno-1.md) |
| Forecast | 120×36 dark | [PNG](round-11b-evidence/mode-forecast/02-outcome.png) | [PNG](round-11b-evidence/mode-forecast/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-forecast/will-the-project-lau-1.md) |
| Decide | 120×36 dark | [PNG](round-11b-evidence/mode-decide/02-outcome.png) | [PNG](round-11b-evidence/mode-decide/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-decide/choose-a-database-1.md) |
| Negotiate | 120×36 dark | [PNG](round-11b-evidence/mode-negotiate/02-outcome.png) | [PNG](round-11b-evidence/mode-negotiate/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-negotiate/reliable-delivery-1.md) |
| Blow it up | 120×36 dark | [PNG](round-11b-evidence/mode-blow_it_up/02-outcome.png) | [PNG](round-11b-evidence/mode-blow_it_up/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-blow_it_up/all-requests-are-1.md) |
| Negative Nancy | 120×36 dark | [PNG](round-11b-evidence/mode-negative_nancy/02-outcome.png) | [PNG](round-11b-evidence/mode-negative_nancy/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-negative_nancy/all-requests-are-acc-1.md) |
| Readback | 80×24 Nord | [PNG](round-11b-evidence/human-readback/04-result.png) | [PNG](round-11b-evidence/human-readback/05-reader.png) | [Markdown](round-11b-evidence/saved/human-readback/the-service-retains-1.md) |
| Debug | 120×36 NO_COLOR | [PNG](round-11b-evidence/human-debug/04-result.png) | [PNG](round-11b-evidence/human-debug/05-reader.png) | [Markdown](round-11b-evidence/saved/human-debug/dns-resolution-fails-1.md) |
| Trace | 120×36 dark | [PNG](round-11b-evidence/mode-trace/02-outcome.png) | [PNG](round-11b-evidence/mode-trace/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-trace/retention-1.md) |
| Rank | 120×36 dark | [PNG](round-11b-evidence/mode-rank/02-outcome.png) | [PNG](round-11b-evidence/mode-rank/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-rank/prioritize-by-user-i-1.md) |
| Tune | 120×36 dark | [PNG](round-11b-evidence/mode-tune/02-outcome.png) | [PNG](round-11b-evidence/mode-tune/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-tune/prompt-answer-clearl-1.md) |
| Bass Ackwards PRD | 120×36 dark | [PNG](round-11b-evidence/mode-bass_ackwards_prd/02-outcome.png) | [PNG](round-11b-evidence/mode-bass_ackwards_prd/04-reader-or-state.png) | [Markdown](round-11b-evidence/saved/mode-bass_ackwards_prd/a-self-hosted-status-1.md) |

### Guided chain, recovery and repeat use

| Screen / action | Size / theme | Observation and capture |
|---|---|---|
| Tournament champion | 80×24 dark | Saved; Enter chooses attack · [PNG](round-11b-evidence/quick-start/09-summary.png) |
| Attack result | 80×24 dark | Retained finding; Enter chooses patch · [PNG](round-11b-evidence/quick-start/12-attack-result.png) |
| Patch result | 80×24 dark | Saved patch; Enter chooses Nancy · [PNG](round-11b-evidence/quick-start/14-patch-result.png) |
| Nancy result | 80×24 dark | Open risk disclosed; Enter chooses PRD · [PNG](round-11b-evidence/quick-start/16-nancy-result.png) |
| PRD result | 80×24 dark | Saved; Enter opens reader · [PNG](round-11b-evidence/quick-start/18-prd-reader.png) |
| PRD end | 80×24 dark | End marker and uncovered DoD · [PNG](round-11b-evidence/quick-start/20-reader-end.png) |
| README quick start | 80×24 default | Setup saved and opened room; final bare launch also exercised · [PNG](round-11b-evidence/readme-exact/03-room-from-setup.png) |
| Empty brief | 80×24 default | Recovery retains input step · [PNG](round-11b-evidence/readme-exact/08-empty-brief.png) |
| Break menu | 120×36 light | Labelled modes and back choice · [PNG](round-11b-evidence/break-start/02-break-menu.png) |
| Just chat | 80×24 default | Normal addressed-message prompt · [PNG](round-11b-evidence/just-chat-final/02-chat.png) |
| No catalog models | 120×36 default | Injected catalog mismatch; retry, key, free scan and back offered · [PNG](round-11b-evidence/readme-setup/02-key-checked.png) |
| Startup check blocked | 80×24 dark | Tiny budget blocked probes; later continued without failed seat · [PNG](round-11b-evidence/budget-cap/01-start.png) |
| Budget refusal | 80×24 dark | Explains cap; Esc retains draft · [PNG](round-11b-evidence/budget-cap/03-budget-refusal.png) |
| Budget cancel | 80×24 dark | Readable original draft retained · [PNG](round-11b-evidence/budget-cap/05-cancelled-draft.png) |
| Paid cost cancel | 120×36 light | Enter cancels; original command retained · [PNG](round-11b-evidence/cost-cancel/04-cancelled.png) |
| Attack approval cancel | 120×36 light | q returns to result · [PNG](round-11b-evidence/cost-cancel/07-attack-cancel.png) |
| Nancy approval cancel | 120×36 light | Esc returned without dispatch · [PNG](round-11b-evidence/cost-cancel/08-nancy-confirm.png) |
| PRD approval cancel | 120×36 light | Esc returned without dispatch · [PNG](round-11b-evidence/cost-cancel/10-prd-confirm.png) |
| Patch approval cancel | 80×24 dark | Esc returns to result · [PNG](round-11b-evidence/patch-cancel/04-cancelled.png) |
| Paid scan cancel | 120×36 dark | Esc returns to masked unsaved key · [PNG](round-11b-evidence/setup-paid/04-consent-cancel.png) |
| Setup quit cancel | 80×24 default | Continue setup selected; Enter continues · [PNG](round-11b-evidence/bare-default/03-quit-options.png) |
| Member failure | 80×24 Nord | 503 names member and repair keys · [PNG](round-11b-evidence/failed-member/02-member-failed.png) |
| Member recovery | 80×24 Nord | Another member responds; failed sibling retained · [PNG](round-11b-evidence/failed-member/05-recovery.png) |
| Save failure | 80×24 dark | Permission error offers Save what exists · [PNG](round-11b-evidence/save-failed/02-save-failure.png) |
| Save repair | 80×24 dark | After restoring owned directory access, Enter saves result · [PNG](round-11b-evidence/save-failed/04-saved.png) |
| Active Ctrl+C | 80×24 NO_COLOR | Held FIRST_TOKEN cancelled in place; idle control then quits · [PNG](round-11b-evidence/interrupt-held/04-cancelled.png) |
| Multiline paste | 120×36 Nord | Three lines remain separate and unsent · [PNG](round-11b-evidence/resume-daily/04-paste-draft.png) |
| Draft quit cancel | 120×36 Nord | Keep editing selected; Enter retains draft · [PNG](round-11b-evidence/resume-daily/05-draft-quit.png) |
| History | 120×36 Nord | Up recalls input; suggestions can consume first Esc · [PNG](round-11b-evidence/resume-daily/06-history.png) |
| Sessions | 120×36 Nord | Two entries; Down/Enter switches · [PNG](round-11b-evidence/switch-session/02-two-sessions.png) |
| Switched result | 120×36 Nord | Retained next-step menu restored · [PNG](round-11b-evidence/switch-session/03-switched.png) |
| Window detach/return | 120×36 Nord | Private tmux retains reader · [PNG](round-11b-evidence/switch-session/05-window-return.png) |
| Confirmed direct close/resume | 80×24 dark | After Terminal Terminate confirmation, saved-result resume succeeds · [PNG](round-11b-evidence/confirmed-resume-final/01-resumed.png) |
| Theme picker | 120×36 Nord | Live preview; Esc restores previous theme · [PNG](round-11b-evidence/resume-daily/11-theme-picker.png) |
| Export cancel | 120×36 Nord | Esc cancels destination; command retained · [PNG](round-11b-evidence/resume-daily/15-export-cancel.png) |
| Plain | 80×24 NO_COLOR | Alternatives only · [PNG](round-11b-evidence/plain-native/01-start.png) |

Early direct-close attempts merely opened Terminal's native confirmation sheet. Their busy-room messages were harness artifacts, not Squad findings. The owned sheet was subsequently confirmed; the old process exited and resume succeeded. Permanent 503 retry was also exercised after selecting the failed reply; it remained failed as the fixture dictated. Only owned windows and fixtures were closed, not any local model service or other worker. [Cleanup record](round-11b-evidence/cleanup.json).

### Help topics and F1

**74 index entries and 114 native page captures were viewed**, plus g's global key reference. The first page per entry is retained below; all overlapping/additional pages remain in /Users/shoemoney/squad-review-round-11b/help-tour. Outside a pending review, the Human-review index entry displayed the current Choose-a-task fallback; actual Human-review pages were inspected in Readback and Debug. Static help does not establish that its corresponding failure screen was reached.

| Entry | Displayed topic | Pages viewed | First page |
|---:|---|---:|---|
| 1 | Choose a task | 1 | [PNG](round-11b-evidence/help-tour/topic-00-01.png) |
| 2 | Guided menus and expert mode | 2 | [PNG](round-11b-evidence/help-tour/topic-01-01.png) |
| 3 | Choose how to build | 1 | [PNG](round-11b-evidence/help-tour/topic-02-01.png) |
| 4 | Choose how to review | 1 | [PNG](round-11b-evidence/help-tour/topic-03-01.png) |
| 5 | Supply the material | 1 | [PNG](round-11b-evidence/help-tour/topic-04-01.png) |
| 6 | Choose who takes part | 1 | [PNG](round-11b-evidence/help-tour/topic-05-01.png) |
| 7 | Choose your menu style | 1 | [PNG](round-11b-evidence/help-tour/topic-06-01.png) |
| 8 | Choose the next step | 3 | [PNG](round-11b-evidence/help-tour/topic-07-01.png) |
| 9 | Approve the follow-up | 3 | [PNG](round-11b-evidence/help-tour/topic-08-01.png) |
| 10 | Read the result | 1 | [PNG](round-11b-evidence/help-tour/topic-09-01.png) |
| 11 | Choose a theme | 1 | [PNG](round-11b-evidence/help-tour/topic-10-01.png) |
| 12 | Command palette | 1 | [PNG](round-11b-evidence/help-tour/topic-11-01.png) |
| 13 | Startup checklist | 1 | [PNG](round-11b-evidence/help-tour/topic-12-01.png) |
| 14 | Model reachability | 1 | [PNG](round-11b-evidence/help-tour/topic-13-01.png) |
| 15 | Checking the models | 1 | [PNG](round-11b-evidence/help-tour/topic-14-01.png) |
| 16 | Checking your key | 1 | [PNG](round-11b-evidence/help-tour/topic-15-01.png) |
| 17 | Reading model information | 1 | [PNG](round-11b-evidence/help-tour/topic-16-01.png) |
| 18 | Account credits | 1 | [PNG](round-11b-evidence/help-tour/topic-17-01.png) |
| 19 | OpenRouter key | 1 | [PNG](round-11b-evidence/help-tour/topic-18-01.png) |
| 20 | Choose models | 1 | [PNG](round-11b-evidence/help-tour/topic-19-01.png) |
| 21 | Models are not ready for this contest | 1 | [PNG](round-11b-evidence/help-tour/topic-20-01.png) |
| 22 | Approve a model scan | 1 | [PNG](round-11b-evidence/help-tour/topic-21-01.png) |
| 23 | Room already open | 1 | [PNG](round-11b-evidence/help-tour/topic-22-01.png) |
| 24 | Case card | 1 | [PNG](round-11b-evidence/help-tour/topic-23-01.png) |
| 25 | Census ledger report | 1 | [PNG](round-11b-evidence/help-tour/topic-24-01.png) |
| 26 | Crosscheck grid report | 1 | [PNG](round-11b-evidence/help-tour/topic-25-01.png) |
| 27 | Survey claim map report | 1 | [PNG](round-11b-evidence/help-tour/topic-26-01.png) |
| 28 | Probe matrix and decision tree | 1 | [PNG](round-11b-evidence/help-tour/topic-27-01.png) |
| 29 | Missing API key | 1 | [PNG](round-11b-evidence/help-tour/topic-28-01.png) |
| 30 | Terminal too small | 1 | [PNG](round-11b-evidence/help-tour/topic-29-01.png) |
| 31 | Room composer | 3 | [PNG](round-11b-evidence/help-tour/topic-30-01.png) |
| 32 | Patch in progress | 1 | [PNG](round-11b-evidence/help-tour/topic-31-01.png) |
| 33 | Commands | 2 | [PNG](round-11b-evidence/help-tour/topic-32-01.png) |
| 34 | Settings (/set) | 1 | [PNG](round-11b-evidence/help-tour/topic-33-01.png) |
| 35 | Status details | 1 | [PNG](round-11b-evidence/help-tour/topic-34-01.png) |
| 36 | Sessions | 1 | [PNG](round-11b-evidence/help-tour/topic-35-01.png) |
| 37 | Transcript | 2 | [PNG](round-11b-evidence/help-tour/topic-36-01.png) |
| 38 | Transcript search | 1 | [PNG](round-11b-evidence/help-tour/topic-37-01.png) |
| 39 | Suggestions | 1 | [PNG](round-11b-evidence/help-tour/topic-38-01.png) |
| 40 | Plan confirmation | 1 | [PNG](round-11b-evidence/help-tour/topic-39-01.png) |
| 41 | Discard unsaved draft? | 1 | [PNG](round-11b-evidence/help-tour/topic-40-01.png) |
| 42 | Waiting for acknowledgement | 1 | [PNG](round-11b-evidence/help-tour/topic-41-01.png) |
| 43 | Export destination | 1 | [PNG](round-11b-evidence/help-tour/topic-42-01.png) |
| 44 | Participant selection | 1 | [PNG](round-11b-evidence/help-tour/topic-43-01.png) |
| 45 | Choose a task | 1 | [PNG](round-11b-evidence/help-tour/topic-44-01.png) |
| 46 | Cost | 1 | [PNG](round-11b-evidence/help-tour/topic-45-01.png) |
| 47 | Diagnostics | 1 | [PNG](round-11b-evidence/help-tour/topic-46-01.png) |
| 48 | Crosscheck grid | 1 | [PNG](round-11b-evidence/help-tour/topic-47-01.png) |
| 49 | Scores and details | 5 | [PNG](round-11b-evidence/help-tour/topic-48-01.png) |
| 50 | Trace sources | 1 | [PNG](round-11b-evidence/help-tour/topic-49-01.png) |
| 51 | Verdict and case | 1 | [PNG](round-11b-evidence/help-tour/topic-50-01.png) |
| 52 | Reports | 4 | [PNG](round-11b-evidence/help-tour/topic-51-01.png) |
| 53 | Message actions | 1 | [PNG](round-11b-evidence/help-tour/topic-52-01.png) |
| 54 | Errors and recovery | 1 | [PNG](round-11b-evidence/help-tour/topic-53-01.png) |
| 55 | Retry a failed reply | 1 | [PNG](round-11b-evidence/help-tour/topic-54-01.png) |
| 56 | Debate mode | 2 | [PNG](round-11b-evidence/help-tour/topic-55-01.png) |
| 57 | Grill mode | 3 | [PNG](round-11b-evidence/help-tour/topic-56-01.png) |
| 58 | Tournament mode | 2 | [PNG](round-11b-evidence/help-tour/topic-57-01.png) |
| 59 | Census mode | 2 | [PNG](round-11b-evidence/help-tour/topic-58-01.png) |
| 60 | Crosscheck mode | 2 | [PNG](round-11b-evidence/help-tour/topic-59-01.png) |
| 61 | Survey mode | 2 | [PNG](round-11b-evidence/help-tour/topic-60-01.png) |
| 62 | Probe mode | 2 | [PNG](round-11b-evidence/help-tour/topic-61-01.png) |
| 63 | Forge mode | 2 | [PNG](round-11b-evidence/help-tour/topic-62-01.png) |
| 64 | Forecast mode | 2 | [PNG](round-11b-evidence/help-tour/topic-63-01.png) |
| 65 | Decide mode | 2 | [PNG](round-11b-evidence/help-tour/topic-64-01.png) |
| 66 | Negotiate mode | 2 | [PNG](round-11b-evidence/help-tour/topic-65-01.png) |
| 67 | Blow It Up | 3 | [PNG](round-11b-evidence/help-tour/topic-66-01.png) |
| 68 | Negative Nancy | 3 | [PNG](round-11b-evidence/help-tour/topic-67-01.png) |
| 69 | Readback mode | 2 | [PNG](round-11b-evidence/help-tour/topic-68-01.png) |
| 70 | Debugging mode | 3 | [PNG](round-11b-evidence/help-tour/topic-69-01.png) |
| 71 | Trace mode | 3 | [PNG](round-11b-evidence/help-tour/topic-70-01.png) |
| 72 | Rank mode | 2 | [PNG](round-11b-evidence/help-tour/topic-71-01.png) |
| 73 | Tune mode | 2 | [PNG](round-11b-evidence/help-tour/topic-72-01.png) |
| 74 | Write requirements backward | 2 | [PNG](round-11b-evidence/help-tour/topic-73-01.png) |

Contextual F1 checks on reached screens:

| Screen | Size / theme | Help capture |
|---|---|---|
| Key validation | 80×24 default | [PNG](round-11b-evidence/bare-default/04-help.png) |
| Roster | 80×24 default | [PNG](round-11b-evidence/quick-start/03-picker-help.png) |
| Root | 80×24 default | [PNG](round-11b-evidence/readme-exact/05-root-help.png) |
| Build submenu | 80×24 default | [PNG](round-11b-evidence/readme-exact/06-submenu-help.png) |
| Input | 80×24 default | [PNG](round-11b-evidence/readme-exact/07-input-help.png) |
| Participants | 80×24 default | [PNG](round-11b-evidence/quick-start/08-participant-help.png) |
| Result menu | 80×24 default | [PNG](round-11b-evidence/quick-start/10-result-help.png) |
| Reader | 80×24 default | [PNG](round-11b-evidence/quick-start/21-reader-help.png) |
| Grill pick | 80×24 light | [PNG](round-11b-evidence/human-grill/03-pick-help.png) |
| Census pause | 120×36 light | [PNG](round-11b-evidence/human-census/03-human-help.png) |
| Readback pause | 80×24 Nord | [PNG](round-11b-evidence/human-readback/03-help.png) |
| Debug pause | 120×36 NO_COLOR | [PNG](round-11b-evidence/human-debug/03-help.png) |
| Member failure | 80×24 Nord | [PNG](round-11b-evidence/failed-member/03-failure-help.png) |
| Budget refusal | 80×24 dark | [PNG](round-11b-evidence/budget-cap/04-budget-help.png) |
| Preflight | 120×36 light | [PNG](round-11b-evidence/cost-cancel/03-help.png) |
| Follow-up approval | 80×24 dark | [PNG](round-11b-evidence/patch-cancel/03-help.png) |
| Streaming | 80×24 NO_COLOR | [PNG](round-11b-evidence/interrupt-held/03-active-help.png) |
| Sessions | 120×36 Nord | [PNG](round-11b-evidence/resume-daily/03-session-help.png) |
| Palette | 120×36 Nord | [PNG](round-11b-evidence/resume-daily/09-palette-help.png) |
| Theme | 120×36 Nord | [PNG](round-11b-evidence/resume-daily/12-theme-help.png) |
| Export | 120×36 Nord | [PNG](round-11b-evidence/resume-daily/14-export-help.png) |
| Details | 120×36 dark | [PNG](round-11b-evidence/panels-crosscheck/03-details-help.png) |
| Models | 120×36 dark | [PNG](round-11b-evidence/panels-crosscheck/04-F8-help.png) |
| Diagnostics | 120×36 dark | [PNG](round-11b-evidence/panels-crosscheck/05-F12-help.png) |
| Global keys | 120×36 dark | [PNG](round-11b-evidence/global-help/02-globals.png) |

Not reached for reliable contextual F1 assessment: transient key checks, catalog loading, model scans, the active Trace-claim panel, message actions, and help below the room's minimum size. An overlapping navigation attempt yielded an unusable search-help capture, excluded from findings. No pass is claimed for those cells.

## Six complete saved files read end to end

These six documents were read from first byte to last, separately from screenshots. Result-first structure, supporting evidence, open risks and provenance were checked. Fixture placeholders were not scored as model-quality defects.

| Complete document | Observation |
|---|---|
| [build-a-service-wher-1.md](round-11b-evidence/saved/quick-start/build-a-service-wher-1.md) | Champion, placements, accepted rankings and run details retained. |
| [build-a-service-wher-1-blown-up.md](round-11b-evidence/saved/quick-start/build-a-service-wher-1-blown-up.md) | Finding, mitigation, rebuttal and target snapshot retained. |
| [build-a-service-wher-1-patched.md](round-11b-evidence/saved/quick-start/build-a-service-wher-1-patched.md) | Short revision distinguishes addressed and remaining imported findings. |
| [build-a-service-wher-1-nancy.md](round-11b-evidence/saved/quick-start/build-a-service-wher-1-nancy.md) | Revised plan distinguishes proposed fixes and open risks. |
| [build-a-service-wher-1-prd.md](round-11b-evidence/saved/quick-start/build-a-service-wher-1-prd.md) | Requirements, DoD, dependencies, milestones and uncovered DoD disclosed. |
| [write-a-concise-anno-1.md](round-11b-evidence/saved/mode-forge/write-a-concise-anno-1.md) | Winning artifact, comparison table and source attribution retained. |

## Not assessed and final qualification

Real availability, answer truth, billing accuracy and live keys were deliberately excluded. VoiceOver announcements, physical-display contrast certification, clipboard transfer, hardware-key latency and other terminal emulators were not assessed. No claim about those capabilities follows from screenshots.

This was not an exhaustive mode × size × theme × failure cross-product. Not every rate-limit, malformed-output, accounting timeout, context-refusal, interrupted human checkpoint or roster-exhaustion fixture was driven through recovery. Participant-pick cancellation and all transient F1 states remain gaps. Headless chain completion does not establish every headless command's failure contract. These are review limits, not inferred application defects.

Strict independence is qualified by the early documentation exposure described above. Final status: **unverified as a complete independent-review protocol**. Source/binary identity, retained evidence hashes, documentation-only changes and evidence size are separately checkable in [manifest.json](round-11b-evidence/manifest.json). Full untrimmed material, discarded harness attempts and the reviewed executable remain at /Users/shoemoney/squad-review-round-11b.
