# UX round 7

**Overall: 6.8/10.** The default build journey works, including the large-result follow-ups that failed in round 6. A newcomer gets useful choices and a saved build spec. Squad still falls short of a mature terminal app in modal navigation, help dispatch, keyboard consistency and handling narrow content. Asking for help can abandon the screen being explained. Ctrl+C exits active work instead of cancelling it first. Recovery text is clipped precisely where it needs to be clearest.

This is a review of `d1deb9724ee650fc9590dabdd060270226bfa27d`, the starting commit of `docs/ux-round-7`, equal to the locally available `origin/integration/v0.8.0-rc1`. No application code was changed. All generated answers, prices, credentials and failures were synthetic. No real provider calls, user environment files or credentials were used. Review scripts and artifacts are the only changes.

## Scores

| Area | /10 | Reason |
|---|---:|---|
| First run | 8 | Masked input, actionable rejection, safe free-scan default, working selection and handoff. Some help controls are decorative. |
| Guidance | 8 | Enter advances the complete chain and selects reading at the end. Help and escape routes can discard navigation position. |
| Help | 5.5 | Substantial searchable registry; wrong topics and unsupported advertised controls undermine it. |
| Visual polish | 6.5 | Readable menus and themes; clipped sentences, repeated rails and competing focus cues remain. |
| Failure handling | 7 | Specific context bounds and sensible repair defaults. Unavailable follow-ups and clipped explanations obscure recovery. |
| Keyboard | 5 | Keyboard access is broad; Ctrl+C, q, Esc, help and focus return do not meet the requested contract. |
| Speed as felt | 8 | Large-fixture input acknowledgements were fast. Native scanout, flicker and physical input latency remain unmeasured. |
| Parity with reference apps | 6.5 | Stronger explicit guidance than several references; weaker modal continuity and information density. |

The equal-weight mean is 6.8125, truncated to **6.8**, not rounded up. The score reflects observed behavior, not a percentage of checklist rows. A 9 would require strangers to trust navigation and help without learning exceptions.

## Method, coverage and limits

Built the release `squad` binary and `mock_openrouter` example together, with four Cargo jobs and `CARGO_TARGET_DIR="$HOME/squad-targets/ux7"`; the build took 3m22s. [Build log](round-7-evidence/build.log) and [provenance](round-7-evidence/provenance.json) record the source, binary hash and tools. The dedicated target directory was removed after the review. No existing service was stopped.

Read [the kit README](../../review-kit/README.md), its fixture/failure descriptions, contrast guidance, driver, recorder and provider adapter, and [the reference README](reference-tuis/README.md). The README is in `docs/review-kit/`, not `scripts/review-kit/`.

**Important capture limitation:** the kit's prescribed launcher requires Linux `unshare`, `ip`, `setpriv`, sudo, xterm, xdotool and an X11 desktop. Those facilities were not available on wick. I did not run that launcher or claim its network isolation. The committed [macOS adapter](round-7-evidence/native_review.py) reuses its actual provider adapter, fixture files, scenario helpers and PTY recorder, but launches the native release app in private tmux sessions. Child processes receive a clean environment, private HOME/config/data and explicit loopback URLs. Ordinary runs use `--env-file /dev/null`; setup uses a disposable `review.settings` file. No network namespace or packet-level egress audit was available.

**PNGs are ANSI rasterizations of real app captures, not native terminal screenshots.** Text and SGR came from the actual PTY, without injecting application state or drawing test widgets. pyte/Pillow renders Menlo at 9×19 pixels per cell. It does not reproduce native glyph fallback, font weight or DIM accurately. Do not interpret missing emoji in these PNGs as a Squad rendering defect. This method verifies contents, cell layout and emitted colors, but cannot certify Retina rendering, flicker, terminal default colors or accessibility. Every cited app frame has text and ANSI beside its PNG. [Evidence index](round-7-evidence/index.md), [inventory with hashes](round-7-evidence/inventory.json), [artifact validation](round-7-evidence/artifact-validation.json).

| Journey | Performed and evidence |
|---|---|
| No key, empty key, rejected key, replacement key | Both sizes; local validation responses, masked typing and SSH browser fallback. [No key](round-7-evidence/setup-complete-80x24/002-no-key.png), [rejection](round-7-evidence/setup-complete-80x24/007-bad-key.png). |
| Successful setup | Both sizes; free default, working model scan, ticked roster, save and room handoff. [Picker](round-7-evidence/setup-complete-80x24/016-model-picker.png), [handoff](round-7-evidence/setup-complete-120x36/021-setup-handoff.png). The setup-only proxy publishes synthetic free tool-capable models. |
| Start menu and its branches | Build, Break, Chat; all 19 input screens; empty material, participants and back paths at 80×24 and 120×36. [Build](round-7-evidence/navigation-complete-80x24/003-p-menu.png), [Break](round-7-evidence/navigation-complete-120x36/025-b-menu.png), [participants](round-7-evidence/default-chain-80x24/005-participants.png). |
| Enter-only chain | Both sizes. After entering the brief, only Enter chooses Build, Tournament, everyone, follow-up admissions, Blow it up, Patch, Negative Nancy, PRD, read and leave. Ctrl+C is used after leaving. [Tournament](round-7-evidence/default-chain-80x24/007-tournament-decision.png), [attack](round-7-evidence/default-chain-80x24/010-blow-it-up-decision.png), [patch](round-7-evidence/default-chain-80x24/013-patch-decision.png), [Nancy](round-7-evidence/default-chain-80x24/016-negative-nancy-decision.png), [PRD](round-7-evidence/default-chain-80x24/019-write-prd-decision.png), [reader](round-7-evidence/default-chain-80x24/020-read-prd-default.png), [leave](round-7-evidence/default-chain-80x24/021-leave-reader-default.png). Leaving presents the once-only expert offer, defaulting to Keep guidance. |
| Large results | Kit 32, 64 and 74 KiB scenarios at both sizes, with saved-byte/accepted-entry proofs. A separate 64 KiB default chain reaches the saved PRD and reader. [64 KiB proof](round-7-evidence/large-64k-80x24/large-result-proof.json), [74 KiB proof](round-7-evidence/extra-large-74k-80x24/large-result-proof.json), [large-chain PRD](round-7-evidence/large-default-chain/019-write-prd-decision.png). |
| Every kit failure class | 401, 429, 504, context refusal, save failure, disconnect/resume and cancelled contest at both sizes; see failure inventory below. Failure-menu choices were also traversed at 80 columns in `options-*`. |
| Help | F1 from all 19 mode starts plus composer, search, details, model details, sessions, themes, results, reader, expert mode, setup and minimum-size states. Also exercised ?, paging, index, globals and filtering. Full audit below. |
| Palette, model picker, themes | Palette opened and filtered; F8 model detail selection; setup roster picker; `/theme` in dark, light, Dracula and mono, preview/back, and keyboard exit checks. [Palette](round-7-evidence/navigation-complete-80x24/056-palette.png), [model details](round-7-evidence/navigation-complete-80x24/060-models.png), [light picker](round-7-evidence/palette-light/006-submit.png). F8 is model details, not roster editing. |
| Expert, search, details | Ctrl+G in both directions, empty search, F7 and sessions at both sizes. [Expert](round-7-evidence/navigation-complete-80x24/070-expert.png), [no matches](round-7-evidence/navigation-complete-80x24/077-search-empty.png), [details](round-7-evidence/navigation-complete-80x24/079-details.png). |
| Size and resize | 80×24 minimum, 120×36, below minimum at 79×23, restoration to minimum, and resize during active delayed work. [Too small](round-7-evidence/navigation-complete-80x24/090-below-minimum.png), [restored](round-7-evidence/navigation-complete-80x24/093-minimum-restored.png), [small while working](round-7-evidence/cancel-final-80x24/006-small-while-working.png), [working restored](round-7-evidence/cancel-final-80x24/007-working-restored.png). |
| Quit behavior | q, Esc and Ctrl+C from root, mode menu, material input, palette, help, F8, theme, result, reader and active work: separate `exit-*` runs. Setup Esc and Ctrl+C were also exercised. See keyboard findings. |
| Lifecycle | Separate controlling-PTY runs hold a shell around the app and compare before/after `stty -g`, with raw output retained. Ctrl+C, SIGTERM, setup Esc and a storage error checked. [Ctrl+C](round-7-evidence/restore-ctrl-c/restoration.json), [SIGTERM](round-7-evidence/restore-sigterm/restoration.json), [setup Esc](round-7-evidence/restore-setup-esc/restoration.json), [error](round-7-evidence/restore-storage-error/restoration.json). |

What I did **not** do: native window screenshots, physical keyboard/Retina/clipboard checks, optical flicker measurements, live providers, real-account billing, installation testing, screen-reader tasks, a real TERM=dumb device, or a complete run of every mode. The request to inspect each mode's **start** was completed; only the requested build chain and fixture journeys were completed end to end. Paid scan authorization was inspected, but a successful paid scan was not completed. A crash/panic after terminal initialization was not induced. Setup q was not separately exercised. Focus persistence across process restart and all custom themes were not tested.

Some exploratory harness runs missed an expected screen: ? was swallowed by a menu; F1 left a wizard; one cancellation script waited for English text absent from the current UI; another stopped after the first Esc confirmation. Early fixture setup also omitted the catalog's required `tools` capability. Those were corrected or superseded, not counted as application failures. `cancel-final-*` retains useful resize evidence, followed by its explicitly logged missed expectation; `stop-final-*` verifies the two-Esc cancellation. Post-exit `/dev/tty` reopen errors in `exit-*/error.txt` are harness errors; separate `restore-*` runs supply lifecycle evidence. Initial invalid trials were excluded from the package. The checked-in scripts explain the adaptations and preserve authentic failed expectations.

The original kit recording validator passed **92 of 97** cast-backed runs: [results](round-7-evidence/recording-validation.json), [log](round-7-evidence/recording-validation.log). Both disconnect/resume recordings stop at respawn, so subsequent static captures have no corresponding cast segment. Three setup runs contain concurrent HTTP log events serialized out of timestamp order. Original records were retained without reordering. Static screenshots/text remain evidence of contents; synchronized timing for those five runs is unverified.

## Checklist

Pass means observed in the exercised scope. Partial includes a real limitation or an unverified portion; it does not mean an unobserved behavior was assumed to work.

| Rule | Result | Capture / evidence and assessment |
|---|---|---|
| L1 minimum size | **Pass** | [79×23](round-7-evidence/navigation-complete-80x24/090-below-minimum.png) names required 80×24 and actual size; [resize back](round-7-evidence/navigation-complete-80x24/093-minimum-restored.png) resumes. |
| L2 useful-width breakpoints | **Partial** | [80 menu](round-7-evidence/navigation-complete-80x24/003-p-menu.png) clips descriptions while [120 menu](round-7-evidence/navigation-complete-120x36/003-p-menu.png) has room. Breakpoints do not protect useful sentence width consistently. |
| L3 fold columns when narrow | **Fail** | [80 theme picker](round-7-evidence/palette-light/006-submit.png) retains model rail, narrowed content and theme column. [80 transcript](round-7-evidence/speed-64k/014-scrolled.png) keeps the rail. No one-pane narrow layout was observed. |
| L4 single border / no row markers | **Fail** | [Focused transcript](round-7-evidence/speed-64k/014-scrolled.png) has adjacent focus/message vertical rails on every content row. Guided full-width menus themselves are cleaner. |
| L5 ellipsis plus full detail | **Fail** | [Build menu](round-7-evidence/navigation-complete-80x24/003-p-menu.png) and [save failure](round-7-evidence/save-failed-80x24/005-result.png) cut sentences without ellipses. F8 supplies full IDs, but that does not repair menu/recovery text. |
| K1 keyboard reachability | **Partial** | [Palette](round-7-evidence/navigation-complete-80x24/056-palette.png), [setup picker](round-7-evidence/setup-complete-80x24/016-model-picker.png), [chain](round-7-evidence/default-chain-80x24/019-write-prd-decision.png) work by keyboard. Advertised help subcontrols fail in setup consent. |
| K2 single binding definition | **Partial** | `help/bindings.rs` is a shared registry, but wizard/menu input and hints also contain independent literal matches. [Setup help](round-7-evidence/setup-help-controls/015-help-global-key.png) advertises controls its local loop does not dispatch. |
| K3 context bindings / useful footer | **Fail** | [Theme F1](round-7-evidence/palette-light/007-picker-help.png) opens Commands; [F7 F1](round-7-evidence/navigation-complete-80x24/080-details-help.png) opens Settings. [Mode help](round-7-evidence/help-trace/006-trace-help.png) is shared Guided menus rather than Trace syntax. |
| K4 displayed controls work | **Fail** | [Setup Tab](round-7-evidence/setup-help-controls/014-help-index-key.png) and [g](round-7-evidence/setup-help-controls/015-help-global-key.png) leave help unchanged despite advertising index/globals. |
| K5 Esc one step back, never quit | **Fail** | Room overlays back out; running work asks for a second Esc. [Setup Esc](round-7-evidence/restore-setup-esc/restoration.json) exits the application. The requested universal never-quit contract is not met. |
| K6 q only quits root, literal in fields | **Fail** | [Root q](round-7-evidence/exit-root-q/003-exit-q.png) leaves guidance and inserts q into chat; [submenu q](round-7-evidence/exit-mode-menu-q/004-exit-q.png) goes back. Text entry is literal, but root q does not quit. |
| K7 Ctrl+C cancels work first | **Fail** | [Active work before](round-7-evidence/exit-running-C-c/005-before-exit.png), [after Ctrl+C](round-7-evidence/exit-running-C-c/006-exit-C-c.png): app exits immediately with status 0, without first remaining in a cancelled room. |
| K8 destructive defaults Cancel | **Partial** | [Stop confirmation](round-7-evidence/stop-final-80x24/006-keep-running-default.png) explicitly selects Enter keep running. Scope did not include clearing a populated session or every destructive action. |
| K9 single focus, restore location | **Fail** | [Theme picker](round-7-evidence/palette-light/006-submit.png) leaves composer focus styling underneath; [help close](round-7-evidence/help-tournament/007-tournament-help-close.png) returns to chat rather than the originating wizard. [Forge back](round-7-evidence/navigation-complete-80x24/007-forge-back.png) resets the menu to tournament. |
| C1 at most 3–4 colors | **Fail** | [Light picker](round-7-evidence/palette-light/006-submit.png) uses four member hues plus body, muted and accent colors. The rail remains chromatically busy beside a modal. |
| C2 redundant state encoding | **Pass** | [Setup picker](round-7-evidence/setup-complete-80x24/016-model-picker.png) uses ticks, FREE/PAID and ready/not checked; [working](round-7-evidence/stop-final-80x24/005-working.png) uses thinking/waiting labels. |
| C3 NO_COLOR / TERM=dumb | **Partial** | [Mono](round-7-evidence/palette-mono/006-submit.png) and [TERM=dumb](round-7-evidence/term-dumb/002-dumb-root.png) remain readable in tmux. A real dumb terminal was not tested; cursor-addressed TUI output is not plain output. Headless output was also checked. |
| C5 dark/light palette checked | **Partial** | [Dark](round-7-evidence/palette-dark/006-submit.png), [light](round-7-evidence/palette-light/006-submit.png), [Dracula](round-7-evidence/palette-dracula/006-submit.png), [contrast](round-7-evidence/contrast.md). Source-derived contrast flags mono DIM/disabled at 3.99 under the stated assumptions. Native display/default colors remain unmeasured. |
| S1 empty state explains next step | **Pass** | [Empty chat](round-7-evidence/navigation-complete-80x24/053-chat.png) gives examples; [no search matches](round-7-evidence/navigation-complete-80x24/077-search-empty.png) says edit or Esc; no-result failures say retry/change/leave. |
| S2 immediate labelled cancellable loading | **Partial** | [Startup](round-7-evidence/default-chain-80x24/001-start.png) and [active work](round-7-evidence/stop-final-80x24/005-working.png) identify activity and exit/stop paths. Initial paint timing below capture resolution and native animation behavior were not measured. |
| S3 errors preserve place / retry or dismiss | **Partial** | [Context refusal](round-7-evidence/context-refused-80x24/004-submit.png) keeps the draft and selects model repair. [Save failure](round-7-evidence/save-failed-80x24/005-result.png) selects saving. Help loses menu position; successful repair of every failure was not exercised. |
| S4 status is real state | **Pass** | [Working](round-7-evidence/stop-final-80x24/005-working.png) labels the attempt/deadline; [complete](round-7-evidence/default-chain-80x24/019-write-prd-decision.png) and [cancelled](round-7-evidence/stop-final-80x24/008-cancelled-menu.png) no longer advise waiting. This passes sampled offline transitions, not every accounting race. |
| S5 completion feedback / retained warnings | **Partial** | [PRD completion](round-7-evidence/default-chain-80x24/019-write-prd-decision.png) names the saved file and surviving finding. [Notice stack](round-7-evidence/navigation-complete-80x24/077-search-empty.png) exposes +1/F7; persistence across every interaction was not checked. |
| F2 responsiveness / no flicker | **Partial** | [Latency samples](round-7-evidence/speed-64k/latency.json), [scrolled](round-7-evidence/speed-64k/014-scrolled.png): 25 typing acknowledgements, median 13.95ms/max 14.77ms; 25 changed scroll captures, median 14.30ms/max 15.13ms. Native flicker is unverified. |
| X2 restore terminal | **Partial** | [Ctrl+C](round-7-evidence/restore-ctrl-c/restoration.json), [SIGTERM](round-7-evidence/restore-sigterm/restoration.json), [setup normal exit](round-7-evidence/restore-setup-esc/restoration.json), [storage error](round-7-evidence/restore-storage-error/restoration.json): before/after stty equal. TUI exits also leave alternate screen, show cursor and disable paste. Error occurs before raw mode; a post-init panic was not tested. |
| A1 scriptable plain interface | **Pass** | [CLI help and exit contract](round-7-evidence/cli-help.txt), [headless cases](round-7-evidence/plain-cli/exit-codes.json): successful send 0, invalid room command 1, CLI usage error 2; no ANSI in outputs. Not every documented exit code was induced. |
| A2 reduced motion / redundant animation | **Partial** | All principal runs set `SQUAD_FX=off`; [working text](round-7-evidence/stop-final-80x24/005-working.png) retains progress without effects. Native animation cessation and platform accessibility settings were not observed. |
| Product rule | **Partial** | Selected labelled defaults make the main chain strong. The complete observed exception inventory follows; unsupported help, missing selection cues and clipped recovery prevent a pass. |

The timing uses tmux dispatch and captured acknowledgement, not physical-keyboard-to-display latency. The large fixture saved 65,642 bytes, with zero forfeits and 32,000-byte accepted entries; the resulting transcript is larger than 64 KiB, not an exactly 64 KiB transcript. Scroll detection used changed pane text, so these samples are not an optical rendering benchmark. Kit event logs also retain the 0.4-second stability rule; that floor must not be reported as application latency.

## Findings, most serious first

### 1. Ctrl+C abandons active work instead of cancelling in place — M

**Screen/capture:** [running tournament](round-7-evidence/exit-running-C-c/005-before-exit.png), [Ctrl+C outcome](round-7-evidence/exit-running-C-c/006-exit-C-c.png).

**Wrong:** the process exits immediately, just as it does at idle. **Why it matters:** a standard interrupt does not let the user inspect the cancellation, retained output or recovery menu; it forces session re-entry. **Concrete change:** route Ctrl+C through the current cancellable operation first. Keep the room open after settlement, retaining partial output and selected recovery. A later idle Ctrl+C can quit; confirm only when there is actual unsaved work to lose. Keep SIGTERM restoration.

### 2. Help consumes the wizard's navigation context — M

**Screen/capture:** [tournament input](round-7-evidence/help-tournament/003-tournament-start.png), [F1 help](round-7-evidence/help-tournament/006-tournament-help.png), [closing help](round-7-evidence/help-tournament/007-tournament-help-close.png). The other 18 input states reproduce this.

**Wrong:** F1 gives the common guided explanation, then returns to plain chat. The header explicitly calls F1 an escape to the normal prompt, so this is implemented behavior, not a lost screenshot. **Why it matters:** seeking help changes the task; the user must reconstruct mode and participants. Material can survive in the composer, but the guided position does not. **Concrete change:** push help as an overlay above the exact wizard state. Preserve mode, material, selected participant and menu index; pop back on close. Offer “Switch to command prompt” as a separately named action. Restore the selected row when returning from each mode as well.

### 3. Help names the wrong screen and offers inert navigation — M

**Screen/capture:** [theme → Commands](round-7-evidence/palette-light/007-picker-help.png), [F7 details → Settings](round-7-evidence/navigation-complete-80x24/080-details-help.png), [setup help Tab](round-7-evidence/setup-help-controls/014-help-index-key.png), [setup help g](round-7-evidence/setup-help-controls/015-help-global-key.png).

**Wrong:** [F1 in the command palette](round-7-evidence/palette-help-navigation/003-palette-help.png) leaves the palette open without help. Theme help does not explain preview/keep/restore; F7 help mixes status details with contest settings. Scan-consent help displays Tab index, g globals and paging controls, but its input loop only handles its limited local controls. The captured Tab and g presses leave the same topic open. **Why it matters:** users cannot distinguish an unsupported key from a broken keyboard, and irrelevant instructions undermine all help. **Concrete change:** give each visible surface ownership of its help context and dispatch a shared HelpState controller in setup too. Display only controls actually accepted by that controller. Assert visible footer actions against dispatcher availability.

### 4. Recovery and menu descriptions are cut without a complete reading path — M

**Screen/capture:** [Build choices](round-7-evidence/navigation-complete-80x24/003-p-menu.png), [401](round-7-evidence/auth-401-80x24/005-failure-decision.png), [save failure](round-7-evidence/save-failed-80x24/005-result.png), [unavailable patch explanation](round-7-evidence/options-auth-401/013-option-6.png).

**Wrong:** lines end mid-word or mid-instruction with no ellipsis. Even at 120 columns, sufficiently long failure explanations clip. **Why it matters:** the key, file location or necessary repair may be in the missing suffix. **Concrete change:** truncate cells with an ellipsis, then wrap the selected item's complete explanation in a bounded detail area. Make recovery paragraphs scrollable or openable with a labelled details action. Never cut a repair command without a complete copy/read path. Spend available blank rows on the selected explanation before adding another summary line.

### 5. Failure menus look as if they can operate on a result that does not exist — M

**Screen/capture:** [401 default](round-7-evidence/auth-401-80x24/005-failure-decision.png), [select Patch](round-7-evidence/options-auth-401/013-option-6.png), [cancelled contest](round-7-evidence/stop-final-80x24/008-cancelled-menu.png).

**Wrong:** screens saying “No result produced” still list attack, patch, ask champion and write-PRD actions alongside recovery, with price language. An unavailable reason appears only on selection and can itself be cut. **Why it matters:** the recovery menu looks more capable than the state permits, inviting trial and error after an error. **Concrete change:** put Recover first and visibly label unavailable rows in place, with a short reason such as “needs a completed plan.” Show enabled continuation only when an artifact exists. Preserve the existing correct repair defaults for authentication and context failures.

### 6. q and Esc have incompatible lifecycle meanings — M

**Screen/capture:** [root q becomes text](round-7-evidence/exit-root-q/003-exit-q.png), [submenu q returns root](round-7-evidence/exit-mode-menu-q/004-exit-q.png), [reader footer](round-7-evidence/default-chain-80x24/020-read-prd-default.png), [setup Esc exits](round-7-evidence/restore-setup-esc/restoration.json).

**Wrong:** q quits setup, returns from menus/readers, and becomes input at the guided root; Esc quits setup but only backs out in the room. **Why it matters:** remembered navigation changes scope unexpectedly. **Concrete change:** define a root view and use q to quit there, treating q literally in actual text fields. Esc should pop exactly one state, with an explicit Exit option at the setup root. Keep the existing two-step stop protection, but make cancellation and application exit separate named actions.

### 7. Narrow reading space is spent on persistent rails and competing chrome — M

**Screen/capture:** [80-column large transcript](round-7-evidence/speed-64k/014-scrolled.png), [theme picker](round-7-evidence/palette-light/006-submit.png), [wide transcript](round-7-evidence/navigation-complete-120x36/053-chat.png).

**Wrong:** the model column survives at minimum width; a focused transcript carries adjacent rails down every row; the theme drawer narrows the remaining content further. The input footer can still look focused under another surface. **Why it matters:** long prose needs width, and multiple apparent focus cues slow key prediction. **Concrete change:** fold the member list into a single summary below a useful-content-width breakpoint, or make it an explicit toggled pane. Use one separator, and suppress inactive editor focus styling while a menu/drawer owns input. Reserve a clear single selected row or focus bar.

### 8. Color does too much work in the background — S

**Screen/capture:** [light model rail beside picker](round-7-evidence/palette-light/006-submit.png), [Dracula](round-7-evidence/palette-dracula/006-submit.png), [contrast report](round-7-evidence/contrast.md).

**Wrong:** four model colors plus chrome exceed the requested color budget. Mono DIM/disabled text fails the kit's assumed 4.5:1 text threshold. **Why it matters:** identity colors compete with the active choice, and disabled text may become unreadable. **Concrete change:** dim inactive member identity to one neutral color when a modal owns focus; reserve accent for focus and semantic colors for exceptions. Avoid terminal-defined DIM for essential explanations, and verify emitted defaults against the real terminal. Do not infer native contrast from this rasterizer.

## Failure and product-rule inventory

All eleven kit scenarios were exercised at 80×24 and 120×36. The links below select the small screen; the paired run directories contain the wide screen. `stop-final-*` is the successful cancelled-contest substitute for the original driver's obsolete wait predicate. `extra-large-*` supplies the 32/74 KiB cases. This inventory covers every **observed** decision/end/failure screen with a product-rule exception; it is not a claim about unvisited internal mode stages.

| State | Labelled/preselected option and way out | Product-rule assessment |
|---|---|---|
| [Happy result](round-7-evidence/happy-80x24/005-result.png) | Blow it up selected; arrows/Enter and q/Esc/Ctrl+C named | Pass. |
| [32 KiB result](round-7-evidence/extra-large-32k-80x24/005-result.png), [64 KiB](round-7-evidence/large-64k-80x24/005-result.png), [74 KiB](round-7-evidence/extra-large-74k-80x24/005-result.png) | Follow-ups remain present with selected default | Pass for continuation availability. Large default chain independently succeeds. |
| [401](round-7-evidence/auth-401-80x24/005-failure-decision.png) | Check key selected; exit and model repair shown | Partial: clipped repair text and insufficiently labelled unavailable continuation. |
| [429](round-7-evidence/rate-429-80x24/005-failure-decision.png) | Retry selected; change models/leave visible | Partial: no-result continuation still occupies most of the menu; some explanations clip. |
| [504](round-7-evidence/timeout-504-80x24/005-failure-decision.png) | Retry selected; change models/leave visible | Partial for the same observed no-result menu problem. |
| [Context refusal](round-7-evidence/context-refused-80x24/004-submit.png) | Choose different models selected; numeric per-model bounds, Esc keeps draft | Pass for the immediate decision. This fixes the generic refusal seen in round 6. |
| [Save failed](round-7-evidence/save-failed-80x24/005-result.png) | Save what exists selected; q/Esc out | Partial: recovery sentence and target guidance clipped. |
| [Disconnected then resumed](round-7-evidence/disconnect-resume-80x24/007-resumed-decision.png) | Retry/change/leave shown after resume | Partial where the no-result menu offers unavailable continuations. Resume was exercised; a successful retry after resume was not completed. |
| [Cancelled](round-7-evidence/stop-final-80x24/008-cancelled-menu.png) | Retry selected; change models/leave shown | Partial: stopped/no-result menu still foregrounds attack/patch/ask-champion. |
| [No key](round-7-evidence/setup-complete-80x24/002-no-key.png), [bad key](round-7-evidence/setup-complete-80x24/007-bad-key.png), [empty key](round-7-evidence/setup-complete-80x24/005-empty-key.png) | Check/Open/Esc labelled; key field visibly focused | Partial under the strict product rule: no selected action/default marker, and Esc is app exit. The next action is otherwise understandable. |
| [Scan consent](round-7-evidence/setup-complete-80x24/012-scan-consent.png) | Enter/f free and a paid; Esc/q exit paths | Partial: Enter default is textual, with no selected option; generic help footer advertises inert actions. |
| [Setup roster](round-7-evidence/setup-complete-80x24/016-model-picker.png) | Highlighted row, ticks and Save/Back/Quit | Pass for choices; ? gives only a brief message and F1 is ignored. |
| Guided root, Build, Break | Selected menu row; Enter and back/exit labelled | Main choices pass. **Help exception:** ? is swallowed; F1 changes navigation context. [Root ?](round-7-evidence/root-help-navigation/002-question-mark.png), [F1 close example](round-7-evidence/help-tournament/007-tournament-help-close.png). |
| All 19 guided input screens, participants | > Enter next/everyone, Esc back and Ctrl+C labelled | Main choices pass. **Help exception in every named mode below:** F1 does not return to the step; shared help omits mode-specific requirements. |
| [Empty material](round-7-evidence/navigation-complete-80x24/047-empty-input.png) | Explains enter question/plan and Esc back | Pass. |
| [Admission preview](round-7-evidence/default-chain-80x24/008-blow-it-up-enter.png) | Continue selected with estimated ceiling; q/Esc back | Pass for the fixture. It is an admission preview, not proof of a live-spend approval flow. |
| PRD complete, reader, expert offer | Read PRD selected, reader Enter back labelled; Keep guidance selected in offer | Pass. [PRD](round-7-evidence/default-chain-80x24/019-write-prd-decision.png), [offer after leaving](round-7-evidence/default-chain-80x24/021-leave-reader-default.png). |
| Theme drawer / F7 details | Arrow selection or scroll, close keys shown | **Help exception:** wrong topic; active composer styling remains under the theme drawer. |
| Palette | Selected command, Enter and Esc shown | Main choices pass. **Help exception:** F1 does not open help. ? is a filter character; the Help row's “runs F1 / ?” wording needs context. [Filtered palette](round-7-evidence/navigation-complete-80x24/057-palette-help.png). |
| Empty search | Edit/Esc named; no meaningful selectable result exists | Partial under the literal selected-option rule: no selected next action and the remaining Enter/Down instruction is clipped. [No matches](round-7-evidence/navigation-complete-80x24/077-search-empty.png). |
| Below minimum | Resize or Ctrl+C named; no selected action | Partial under the literal rule, although resize is the correct primary instruction. [Minimum message](round-7-evidence/navigation-complete-80x24/090-below-minimum.png). |
| Active work / stop confirmation | Wait and /stop, then selected Enter keep running | Stop choice passes; **Ctrl+C exception** exits before exposing a cancelled result. |

No completely inescapable terminal state was observed. “No wall” still fails as a product promise because the help/recovery path requires users to learn undocumented dispatch and navigation exceptions.

## Help audit

For each state I checked four questions: **W** what screen is this, **K** what the visible keys do, **N** what happens next, **O** how to get out. P = pass, ~ = partial, F = fail. These are assessments of the actual offered topic/behavior, not merely whether F1 produced a box. A plain ? remains appropriate input in a real text field; that is distinguished from a menu swallowing it.

The 19 mode input states were individually opened. Each F1 capture below has the title **Guided menus and expert mode**. It explains the general workflow and exit policy, but does not provide that mode's requested syntax, prerequisites or likely next state. Closing help returns to chat. Mode-specific topics exist in the registry; they are not the help topic dispatched from these screens.

| Mode start / F1 capture | W | K | N | O |
|---|---|---|---|---|
| [tournament](round-7-evidence/help-tournament/006-tournament-help.png) | ~ | ~ | ~ | ~ |
| [forge](round-7-evidence/help-forge/006-forge-help.png) | ~ | ~ | ~ | ~ |
| [debate](round-7-evidence/help-debate/006-debate-help.png) | ~ | ~ | ~ | ~ |
| [decide](round-7-evidence/help-decide/006-decide-help.png) | ~ | ~ | ~ | ~ |
| [forecast](round-7-evidence/help-forecast/006-forecast-help.png) | ~ | ~ | ~ | ~ |
| [bass_ackwards_prd](round-7-evidence/help-bass_ackwards_prd/006-bass_ackwards_prd-help.png) | ~ | ~ | ~ | ~ |
| [negotiate](round-7-evidence/help-negotiate/006-negotiate-help.png) | ~ | ~ | ~ | ~ |
| [rank](round-7-evidence/help-rank/006-rank-help.png) | ~ | ~ | ~ | ~ |
| [survey](round-7-evidence/help-survey/006-survey-help.png) | ~ | ~ | ~ | ~ |
| [census](round-7-evidence/help-census/006-census-help.png) | ~ | ~ | ~ | ~ |
| [blow_it_up](round-7-evidence/help-blow_it_up/006-blow_it_up-help.png) | ~ | ~ | ~ | ~ |
| [negative_nancy](round-7-evidence/help-negative_nancy/006-negative_nancy-help.png) | ~ | ~ | ~ | ~ |
| [grill](round-7-evidence/help-grill/006-grill-help.png) | ~ | ~ | ~ | ~ |
| [debug](round-7-evidence/help-debug/006-debug-help.png) | ~ | ~ | ~ | ~ |
| [trace](round-7-evidence/help-trace/006-trace-help.png) | ~ | ~ | ~ | ~ |
| [probe](round-7-evidence/help-probe/006-probe-help.png) | ~ | ~ | ~ | ~ |
| [crosscheck](round-7-evidence/help-crosscheck/006-crosscheck-help.png) | ~ | ~ | ~ | ~ |
| [readback](round-7-evidence/help-readback/006-readback-help.png) | ~ | ~ | ~ | ~ |
| [tune](round-7-evidence/help-tune/006-tune-help.png) | ~ | ~ | ~ | ~ |

Additional distinct states:

| State / capture | W | K | N | O | Observation |
|---|---|---|---|---|---|
| [Root F1](round-7-evidence/root-help-navigation/003-f1-help.png) | P | ~ | P | ~ | General guided explanation; closing changes context. Root ? did not open help. |
| [Composer](round-7-evidence/navigation-complete-80x24/054-composer-help.png) | P | P | P | P | Useful editor keys and examples, paged. |
| [Palette](round-7-evidence/palette-help-navigation/003-palette-help.png) | F | F | F | ~ | F1 leaves the palette open; no help topic appears. ? filters. Esc still closes the palette. |
| [Participants](round-7-evidence/participants-help/006-participants-help.png) | ~ | ~ | ~ | ~ | Shared guided topic, then returns to composer. |
| [F8 model details](round-7-evidence/navigation-complete-80x24/061-models-help.png) | P | P | P | P | Names fields, accounting caveats and navigation. |
| [Theme picker](round-7-evidence/palette-light/007-picker-help.png) | F | F | F | ~ | Commands topic instead of preview/keep/restore. |
| [Search](round-7-evidence/navigation-complete-80x24/075-search-help.png) | P | P | P | P | Search scope and match navigation explained. |
| [F7 details](round-7-evidence/navigation-complete-80x24/080-details-help.png) | F | ~ | F | P | Current status text embedded in a Settings topic. |
| [Sessions](round-7-evidence/navigation-complete-80x24/085-sessions-help.png) | P | P | P | P | Switching, drafts and active-work restrictions explained. |
| [Expert composer](round-7-evidence/navigation-complete-80x24/071-expert-help.png) | P | P | P | P | Composer help remains available after Ctrl+G. |
| [Key entry ?](round-7-evidence/setup-complete-80x24/003-no-key-help.png) | P | ~ | P | P | Short inline explanation, not navigable full help. F1 does nothing. |
| [Scan consent](round-7-evidence/setup-help-controls/013-scan-consent-help.png) | P | F | P | P | Main choice explained; displayed Tab/g controls ignored. |
| [Setup roster ?](round-7-evidence/setup-complete-80x24/017-picker-help.png) | P | ~ | P | P | Inline help explains ticks and saving, not all visible commands. |
| [401 result](round-7-evidence/options-auth-401/018-decision-help.png) | ~ | ~ | ~ | ~ | Generic guided topic plus “call failed”; key-specific repair does not lead. |
| [Cancelled result](round-7-evidence/stop-final-80x24/009-cancelled-help.png) | ~ | ~ | ~ | ~ | Same guided topic; recovery actions are clearer in the underlying menu. |
| [PRD reader](round-7-evidence/enter-only-80x24/021-prd-reader-help.png) | ~ | ~ | ~ | ~ | Shared guidance; F1 escapes the result surface to the prompt. |
| [Below minimum F1](round-7-evidence/navigation-complete-80x24/091-too-small-help.png) | ~ | F | P | P | Size gate remains; no help overlay. Resize/quit still visible. |

Root help paging, topic index, globals and filtering were also driven: [page two](round-7-evidence/root-help-navigation/004-help-page-two.png), [globals](round-7-evidence/root-help-navigation/005-help-globals.png), [index](round-7-evidence/root-help-navigation/007-help-index.png), [filter](round-7-evidence/root-help-navigation/009-help-search.png). Those affordances work in the room help controller; the setup controller does not share them.

The weakest ten, in order:

1. **Theme picker:** wrong topic; no preview/keep/restore explanation in its offered help.
2. **F7 status details:** Settings title and contest variables obscure the status surface.
3. **Scan-consent help:** prominently advertises controls that are not handled.
4. **Guided Trace input:** general menu instructions omit the question / `--` / source format.
5. **Guided Rank input:** no mode-specific item-list format in offered help.
6. **Guided Tune input:** no explanation of PROMPT, task separator or evaluation loop.
7. **Guided Crosscheck input:** no help on separating goal from plan material.
8. **Guided Debate input:** shared help does not lead with participant/judge prerequisites.
9. **401 failure result:** generic guided content and “call failed” appear ahead of specific credential recovery.
10. **Command palette:** F1 leaves the palette open even though the global footer promises help; ? filters instead. The PRD reader also deserves repair: its help abandons the result surface for general guidance.

## Side-by-side reference comparison

I inspected the supplied main and help screenshots and their README, and packaged unscaled side-by-side sheets. The left side is Squad's real PTY rasterization; the right side is the supplied native X11 screenshot. At narrow size both use 80×24 cells; fonts and pixels differ. Wide references are **140×42**, while this request's Squad captures are **120×36**. No image was resized to pretend the geometries match. These comparisons support hierarchy/density judgments, not a matched-renderer pixel-quality claim. No reference app was launched on wick.

| Reference | Where Squad is behind | Level or ahead | Side-by-side evidence |
|---|---|---|---|
| lazygit 0.66.3 | Stronger full-row selection, productive titled borders, compact contextual footer. Squad spends more rows explaining and still loses position on help. | Squad's selected follow-up and explicit saved artifact tell a novice more about the next task. Its safe stop default is better than the reference discard menu's destructive default. | [80 main](round-7-evidence/side-by-side/lazygit-80x24-main.png), [80 help](round-7-evidence/side-by-side/lazygit-80x24-help.png), [wide](round-7-evidence/side-by-side/lazygit-140x42-main.png). |
| gitui 0.28.1 | Selected row and unfocused panes communicate focus more clearly; the one-row action strip uses available width effectively. | Squad provides richer empty-state and failure recovery than the reference's blank clean lists and raw push error. It has a command palette. | [80 main](round-7-evidence/side-by-side/gitui-80x24-main.png), [help](round-7-evidence/side-by-side/gitui-80x24-help.png), [wide](round-7-evidence/side-by-side/gitui-140x42-main.png). |
| btop 1.4.6 | Borders carry controls and metrics with essentially no permanent global chrome. Squad's rail/separators consume reading width without comparable value. | Squad labels actions in words and gives a clearer next step than btop's empty filter result. Both expose safe exits and keyboard help, with the noted Squad dispatch exceptions. | [80 main](round-7-evidence/side-by-side/btop-80x24-main.png), [help](round-7-evidence/side-by-side/btop-80x24-help.png), [wide](round-7-evidence/side-by-side/btop-140x42-main.png). |
| helix 25.07.1 | Dense reading/editing canvas, stable mode/status line, prefix-key discovery and command documentation. Squad's help can change task context instead of preserving it. | Squad's startup and selected guided path explain far more to a first-time user than a blank scratch buffer. Both have command discovery and search. | [80 main](round-7-evidence/side-by-side/helix-80x24-main.png), [help](round-7-evidence/side-by-side/helix-80x24-help.png), [wide](round-7-evidence/side-by-side/helix-140x42-main.png). |
| yazi 26.9.1 | Strong hovered-row bar, compact status, efficient navigation hints in prefix menus. Squad's persistent prose and multiple focus accents are slower to scan. | Squad makes default actions and exits more explicit; its empty chat is more instructive than “No items.” Both retain multiple columns at 80, so yazi is not a model for the requested narrow folding. | [80 main](round-7-evidence/side-by-side/yazi-80x24-main.png), [help](round-7-evidence/side-by-side/yazi-80x24-help.png), [wide](round-7-evidence/side-by-side/yazi-140x42-main.png). |
| k9s v0.51.0 | Single bright selection, contextual key block and structured help establish a stronger focus contract. | Squad explains disconnection/failure and the next repair more directly than the captured k9s no-cluster n/a context view. K9s also spends substantial space on header chrome; Squad is not behind it simply on header height. Both have safe selected choices in the compared stop/delete flows. | [80 main](round-7-evidence/side-by-side/k9s-80x24-main.png), [help](round-7-evidence/side-by-side/k9s-80x24-help.png), [wide](round-7-evidence/side-by-side/k9s-140x42-main.png). |

The reference set has explicit limits: k9s has no real cluster; helix uses a file picker instead of a yes/no confirmation; yazi uses overwrite instead of a provoked error; btop has no error capture. I did not treat those substitutions as evidence of absent product capabilities. Nor do all references satisfy this review's stricter safe-default and no-wall rules. Squad should take their focus, density and continuity standards without copying their weak empty/error explanations.

Kit pixel diff was run for self-comparison, dark/light change and differing geometries: [results](round-7-evidence/diff-results.txt), [theme diff](round-7-evidence/theme-diff.png). Self-comparison reports zero changed pixels. The 80/120 comparison correctly reports SIZE MISMATCH. A reference-vs-Squad pixel error rate would be meaningless with these different content, fonts and renderers, so none is presented.

## Tools I needed and did not have

1. **A native macOS capture backend for the kit.** Launch an owned terminal window at requested cell geometry, verify reported rows/columns, screenshot that window through an approved screen-capture mechanism, and synchronize PNG, raw PTY, key dispatch and monotonic timestamps. Record font, fallback fonts, scale, terminal version, default RGB, DIM and tmux settings. Fail explicitly if screenshot permission is unavailable; never silently substitute a renderer.
2. **Portable enforced egress isolation.** A supported macOS runner that permits only the fixture's loopback sockets, or a documented VM runner with native-app capture. Export an auditable destination log without request bodies or authorization. The current Linux namespace guarantee cannot simply be asserted on Mac.
3. **A state-aware journey driver.** Expose stable noninteractive state identifiers for wizard stage, menu, running phase and selected action. Let tests wait for `contest.answering`/`decision.ready`, not strings such as Working. Record whether a key was consumed by help, a wizard, the composer or cancellation. Reattach the recorder after each respawn, retain separately identified cast segments on the same clock, and serialize timestamp assignment plus event writes under one lock. The current stale cancellation predicate caused false harness failures.
4. **Help-control contract checks.** Enumerate visible help controls and exercise every one against the controller that owns the current screen, including setup. Record before/after topic, index/filter state and focus origin. Add an assertion that closing help restores the originating state and selection.
5. **A broader fixture matrix.** Add no judge, one-member room, malformed output, all-model setup failure, paid-scan approval/success, failed save followed by successful save to a chosen path, credential repair followed by success, a real cost-confirmation threshold, and a controlled post-init error/panic. These should be first-class driver scenarios, not improvised commands. The underlying mock supports some of them, but the kit does not automate their complete journeys.
6. **Exact transcript and optical performance fixtures.** Generate a known persisted 65,536-byte transcript, retain unique scroll-position markers, measure acknowledgement using body/cursor state, and provide a native high-frame-rate capture that can detect blank intermediate frames and tearing. The present large scenario verifies report size and bounded accepted entries, not exact transcript bytes or scanout.
7. **References at the requested dimensions and environment.** Re-capture all six apps at 80×24 and 120×36 with the same native terminal/font/background used for Squad. Keep versions and meaningful failure/confirmation fixtures; add a real k9s cluster. Existing 140×42 wide images are useful, but not dimension-matched.
8. **Human accessibility tasks.** Script VoiceOver reading/focus exercises, reduced-motion preference changes, clipboard round-trips, actual TERM=dumb behavior and Retina glyph checks. Emitted RGB analysis alone cannot establish those properties.

## What would make this a 9+

Make interrupt/back/quit behavior consistent, and preserve the exact task and selected row through every help and picker interaction. Give each surface accurate contextual help whose displayed controls all work. Keep recovery text complete and make unavailable actions visibly unavailable before selection. Fold the rail when the content cannot sustain a useful width, and reserve one clear focus treatment. Preserve the now-working Enter chain and its surviving-findings accounting.

Then repeat the complete journeys with native captures, verified terminal defaults, optical responsiveness evidence and repaired failure paths, using matched reference sizes. The fixtures show that the central product flow now works; they do not yet establish the uninterrupted, unsurprising experience required for a 9.

unverified
