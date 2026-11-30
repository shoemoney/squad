# Squad UX review — round 4 of 7

**Overall: 8/10**, up from 7. Reviewed v0.5.0, `2529c89fb71a6515cb14c97854e85cebfa809de3`, on dev3, Linux, 2026-11-29 local time. The real app now teaches and completes the central journeys well. A command palette, expanded composer, answer-first help, correct compose focus and persistent human-assisted outcomes materially improve daily use. The remaining gap to lazygit/helix quality is trust at the seams: a prominently recommended export fails, a failed ranking advertises a “Top choice,” and palette search/history behave less predictably than their presentation suggests. No unrecoverable P0 was demonstrated. Eight credits the repaired workflows; it does not certify untested platforms or sustained performance.

## Comparable rubric

Same eight categories as round 3; integer scores, with overall a judgment rather than a strict arithmetic result.

| Category | Round 3 | Round 4 |
|---|---:|---:|
| Discoverability | 7 | 8 |
| Help accuracy | 6 | 8 |
| Error recovery | 8 | 8 |
| Feedback | 7 | 8 |
| Consistency | 6 | 8 |
| Visual polish | 6 | 7 |
| Onboarding | 8 | 8 |
| Power-user | 7 | 7 |

**Discoverability — 8.** The [first screen](round-4-evidence/main--first-run.txt) teaches `@all`, a single member, `$` modes, F1, Ctrl+P and quit. [The palette](round-4-evidence/main--palette.txt) presents actions, descriptions and run/insert distinctions without requiring command syntax. This closes much of the gap with [helix's Space menu](round-4-evidence/helix--space.txt) and [lazygit's local help](round-4-evidence/lazygit--help.txt). A nine needs searchable displayed keys, better ordering than generic redraw/suspend first, and every discovered action to lead to its promised result.

**Help accuracy — 8.** [Healthy delayed Forecast help](round-4-evidence/slow--running-help.txt) says FRAMING and teaches `/stop`; [completed Debate help](round-4-evidence/main--debate-complete-help.txt) says Latest result rather than Now running. [Compact Debug help](round-4-evidence/main--human-help-valid.txt) puts `/answer O1 …`, continuation consequences and stop before metadata. [Help search](round-4-evidence/palette-test--help-search-valid.txt) finds Ctrl+J in body content. The export instruction remains wrong in both help and artifacts. A nine needs executable checks of every shown example and context-specific recovery copy throughout.

**Error recovery — 8.** Pre-token failures are selectable; the [401 target](round-4-evidence/auth-401--eligible-0.txt) offers only retry and explains the actual focus route. [Retry](round-4-evidence/auth-401--eligible-retry.txt) produces another typed fixture failure; 429, 500, partial-stream and a single offline member also recover to usable UI. [Catalog failure](round-4-evidence/catalog-check--exit.txt) supplies an actionable shell retry. [Export collision](round-4-evidence/main--export-collision.txt) preserves the file and offers Tab for a new name, which [succeeds](round-4-evidence/main--collision-recovered.txt). A nine needs fail-once/succeed-on-retry proof, correct export targeting and restored-session recovery, not merely another accepted failure.

**Feedback — 8.** [Debate](round-4-evidence/main--debate-progress.txt), [Tournament](round-4-evidence/main--tournament-finish-valid.txt), [Debug after answer](round-4-evidence/main--debug-finish-valid.txt), [Readback after continue](round-4-evidence/human-steps--continued.txt) and [stopped Forecast](round-4-evidence/slow--stopped.txt) keep clear pinned terminal states and next actions. Readback explicitly says Complete with open items. The failed Rank summary undermines otherwise good lifecycle feedback. A nine needs evidence-based summaries for every terminal outcome and every mode, including failure and unjudged results.

**Consistency — 8.** [Quote followed by literal `why`](round-4-evidence/quote--composing.txt) focuses the composer. Models and diagnostics consume their own keys and `q` closes them; [Models](round-4-evidence/main--models-valid.txt) accurately shows TRANSCRIPT ownership. [Confirmation q](round-4-evidence/confirm--cancel-palette.txt) is now Cancel plan. [Synthetic mouse click](round-4-evidence/input--mouse-input.txt) transfers focus. A nine needs the palette's run/unavailable contract and history behavior to be as dependable as direct keys, with native mouse/clipboard behavior checked across the supported matrix.

**Visual polish — 7.** Five draft lines are [visible at 80×24](round-4-evidence/main--multiline.txt), and [100×30 restoration](round-4-evidence/main--restored.txt) retains their structure. [140×42](round-4-evidence/main--wide.txt) uses the width; [mono](round-4-evidence/mono--replies.ansi), [light](round-4-evidence/light--replies.ansi) and [dark](round-4-evidence/dark--replies.ansi) have aligned cell captures. Actual `TERM=xterm` output uses only ANSI-16 foreground slots in the raw sample. However, encoded colors do not prove perceived contrast on a real light display. Dense duplicated lifecycle headings and long numeric report scores still feel less restrained than the reference apps. A nine needs actual light/dark display screenshots, measured contrast, compact report hierarchy and keyboard-independent focus/severity cues.

**Onboarding — 8.** In the simulated novice journey, Debate → save, Tournament → save, Survey → save and Debug → answer → save all completed without external command discovery beyond the prescribed fixture inputs. [Saved Debate](round-4-evidence/artifacts/compare-designs-1.md) and [saved Survey](round-4-evidence/artifacts/why-test-software-1.md) lead with results and explain provenance afterward. The transcript/result distinction is explicit. This reviewer was primed by prior reports, and the isolated fixture supplies six configured members: the separate missing-key CLI run teaches setup, but this is not a novice installation/key-entry study. A nine needs current public demos, a terminal support matrix, and independent novice installation/resume evidence.

**Power-user — 7.** Ctrl+P is a useful addition; multiline paste, help filtering, history, quote-and-type, transcript search, paging, Ctrl+L and explicit Ctrl+Z feedback work. The [455-message room search](round-4-evidence/soak--settled-search.txt) finds an older marker after all work settles. But key-name lookup fails in the palette, intermediate drafts enter history, and a “runs Enter” entry safely does nothing. A nine needs predictable searchable actions, intentional history checkpoints, verified host clipboard delivery and measured optimized long-session latency.

## Evidence and execution method

All paths below are repository-relative and survive fixture cleanup. [actions.jsonl](round-4-evidence/actions.jsonl) records literal text, exact tmux keys, paste payloads/generators, geometry, scenario and capture names. [drive.py](round-4-evidence/drive.py) contains the review helpers. Each screen has `.txt` cells and a same-stem `.ansi` styled capture. These are real PTY captures, not reconstructed mockups. They prove state/layout and emitted styles, not physical display contrast or animation smoothness.

Built **once**, successfully in 52.95 seconds: `CARGO_BUILD_JOBS=4 cargo build -p squad-cli --bin squad --example mock_openrouter`. No full suite, optimized rebuild, product edits or live OpenRouter calls. The fixture uses `--env-file /dev/null`, fresh temporary HOME/data and synthetic credentials; no real `.env` or API keys were read. The first interactive run is a fresh configured fixture room. A separate [no-config launch](round-4-evidence/no-config-default--setup.txt) ran in an isolated HOME/current directory under `sudo -n unshare -n env -i`, with no external network and no key. It exited with the OS config path, a non-overwriting setup recipe, environment precedence and `squad doctor`. No key was entered or setup file read. [Environment checks](round-4-evidence/environment-check.txt) record that DISPLAY is unset on dev3, preventing direct desktop screenshots here.

Used a private `tmux -L r4 -f /dev/null` server with status off. A temporary PATH wrapper routes the launcher's own `tmux` calls into r4. NO_COLOR, COLORTERM and SQUAD_THEME were cleared in that server and in each ordinary launch. The ordinary launch command is `scripts/offline-room.sh --run --scenario NAME --tmux WxH`; `--run` reuses the single build. Presentation tests set only the named presentation variables. Confirmation required a disposable copy of the launcher with its repository path fixed and an additional **synthetic** `SQUAD_DEBATE_CONFIRM_USD=0` export; no repository launcher changed. Exact override is recorded in the action log.

Two harness corrections matter. Early combined Escape sequences and two overlapping drivers on `main` left help open and subsequent strings in the wrong editor. They are not product defects. Repeated captures marked `valid`/`correct`, or explicitly linked here, are authoritative. `/settings` was also a reviewer typo; the real `/set` table was subsequently captured. Initial Up/Down navigation landed on the user message; only captures with the **member Failed work / t Retry** footer support retry claims. A catalog failure initially exited before capture; `remain-on-exit` retained the second run's real shell diagnostic. Initial color capture names are not proof of TERM: tmux normalizes styled captures. The explicit `xterm-exact` launch and raw `pipe-pane` output establish wire color depth.

[database-check.json](round-4-evidence/database-check.json) records read-only SQL and results. The main room has Debate COMPLETED; Tournament, Survey, Debug, Rank and Trace COMPLETE, all inactive. Crosscheck is inactive and its screen says COMPLETE (its state schema does not expose the same `state` field). All 103 work rows in that room completed. Thus the required Debate, Tournament and two other modes were completed, with additional mode coverage. This round does **not** repeat round 3's all-eighteen-mode completion claim.

### Surface and stress coverage

| Surface / operation | Evidence / result |
|---|---|
| 80×24, 100×30, 140×42, 60×18 and back | `main--first-run`, `main--restored`, `main--wide`, `main--too-small`, `main--too-small-palette`: draft preserved; palette absent below minimum. |
| Composer, suggestions, models, diagnostics, settings | `main--suggestions`, `main--models-valid`, `main--diagnostics-valid`, `main--settings-table`; corresponding `*-palette*` captures. |
| Transcript, actions and quote | `quote--reply`, `quote--actions`, `quote--actions-palette`, `quote--composing`. |
| Help reader/filter, search, export | `main--human-help-valid`, `palette-test--filter-palette`, `soak--search-palette`, `main--export-palette-correct`. |
| Confirmation, human review, participant pick | `confirm--preview`, `confirm--cancel-palette`, `human-steps--pending-palette`, `human-steps--pick-valid`, `human-steps--pick-palette-valid`. Two named participants advanced the pick. |
| Details, Trace selection, F5 | F7 toggled; F9 produced `Trace [C1] · F9 next claim` (`main--trace-detail`). F5 was pressed on Crosscheck (`main--coverage-grid`, `main--grid-palette`), but the capture remained a report; an independent interactive grid was not demonstrated. |
| Multiline / oversized paste | Five-line Rank submitted successfully after resize. `input--oversize`: 1,500,000-byte paste refused against 32,768 limit; nothing inserted. |
| Mouse | SGR click-to-compose, wheel and reply click were injected into the real PTY (`input--mouse-*`). Native terminal pointer routing/selection/clipboard not certified. |
| Awkward controls | Ctrl+Z after paste refusal shows explicit no-suspend guidance (`input--ctrl-z`); Ctrl+L repaints (`input--redraw`); Ctrl+C in palette exits (`input--ctrl-c-palette-exit`). Running-help and stopped-Forecast captures cover controls during work. |

The palette was opened from the contexts above, including both help states, export, actions, confirmation and participant selection. This proves reachability and sampled labels, not exhaustive activation of all 145 entries in all contexts. Some actions correctly remain unavailable. No claim of every transient internal mode phase or overlay variant.

### Failures and the way back

| Fixture scenario | Observed behavior and recovery evidence |
|---|---|
| happy | Required completions and clean result saves; `/export room` works. |
| slow | Healthy FRAMING help, then `/stop`, pinned Stopped and partial save (`slow--running-help`, `slow--stopped`, `slow--partial-save`). |
| auth-401 | Wrong/revoked-key advice, selectable failed member, t creates another failure (`auth-401--eligible-*`). |
| rate-429 | Retry-after: 0 seconds, wait/retry advice, selectable target and replacement failure (`rate-429--eligible-*`). |
| server-500 | Temporary provider explanation, retry or another member, replacement failure (`server-500--eligible-*`). |
| malformed | Rank Failed, insufficient valid comparisons, edit/resubmit guidance; misleading pinned summary is wall 2 (`malformed--response`, `malformed--help`). |
| partial-stream | Partial text retained and explicitly incomplete; target and replacement failure (`partial-stream--response`, `partial-stream--eligible-*`). |
| catalog-down | Startup exits with saved-catalog explanation and explicit retry/doctor command (`catalog-check--exit`); no interactive recovery or cached-success proof. |
| accounting-timeout | Answers render; help leads with held-reserve / unknown-cost explanation (`accounting-timeout--response`, `accounting-timeout--help`). Esc dismisses help. Did not wait an hour for server exhaustion. |
| one-member-offline | Successful siblings retained, member0 fails, eligible member0 retry fails again (`one-member-offline--eligible-*`). |
| human-steps | Readback `/continue` finishes with three open items; question-first Debate accepts named pick (`human-steps--continued`, `human-steps--pick-valid`, `human-steps--picked-finish`). Debug human answer was independently completed in happy. |

Every failure room retained help/quit or returned an actionable shell diagnostic. Static scenarios fail on every attempt: accepted retry plus another failure is **not successful recovery**. No silent discard or irrecoverable room was demonstrated.

### Recipient review and long room

Read the preserved [Debate](round-4-evidence/artifacts/compare-designs-1.md), [Tournament](round-4-evidence/artifacts/propose-a-service-1.md), [Survey](round-4-evidence/artifacts/why-test-software-1.md), [Debug](round-4-evidence/artifacts/dns-resolution-fails-1.md), [partial Forecast](round-4-evidence/artifacts/partial-forecast.md) and [room transcript](round-4-evidence/artifacts/squad-export.md) as files. Results are recognizable without decoding UUIDs or raw JSON first. Partial Forecast loudly says PARTIAL and no verdict. The complete transcript intentionally retains IDs and chronological detail. Saved-result footer instructions still send recipients down the broken export path. Empty minor sections such as Debug “Limits:” and repetitive provenance remain polish opportunities; the output is substantially better than round 3.

Sent 65 distinct ordinary questions to six members over 27.68 seconds of scripted injection. Read-only SQL confirms **65 unique user events + 390 unique assistant events = 455 messages**, 390 completed work rows and no failures. The history table has 780 projection rows because user events are projected per member; that is not 780 separate messages. Early snapshots include pending work/acknowledgements; [settled](round-4-evidence/soak--settled.txt) has no pending reserve and idle members. Search finds marker 024 and paging/End work. [Process sample](round-4-evidence/process-sample.json) records soak RSS 101,140 KiB. A twenty-page burst took 3.07 seconds **including the driver's deliberate 150 ms per key**, so it is not a latency benchmark. No memory-growth or optimized throughput conclusion follows from one sample and tiny fixture answers.

### Reference comparison

Opened lazygit 0.66.3 and helix 25.07.1 in separate private tmux panes under the same 100×30 capture method. [Lazygit filtered help](round-4-evidence/lazygit--filtered-help.txt) keeps a local action list and Execute/Cancel footer; [helix command completion](round-4-evidence/helix--commands.txt) explains `:open` before execution. Their visible action-to-effect contracts are tighter than Squad's safe-but-inert “runs Enter.” Both were resized to 60×18 and restored; Squad instead explicitly gates below 80×24, a reasonable policy if published. Squad's answer-first human help and result-save actions now compare well with their progressive disclosure. Its 145-entry palette is less selective and its generated command references are less reliable.

Opened k9s v0.51.0 read-only. With no configured cluster it shows n/a and context synchronization; [its help](round-4-evidence/k9s--help.txt) is still reachable and clearly groups resource/general/navigation keys. This supports an empty-state/help comparison only. No Kubernetes commands or live cluster operations were run. Reference mouse/error workflows were not exhaustively compared, and no side-by-side desktop screenshot was produced; the paired pane captures are the comparison evidence.

## Ranked walls and misleading paths

These are observed walls, not speculative defects inferred from source. P1 blocks a taught task; P2 creates incorrect expectations or avoidable friction. All have a safe exit.

### 1. P1 — Recommended contest export reaches a form that cannot complete

**Reproduce:** complete `@member0 @member1 $debate Compare designs @judge`; enter `/export debate`; accept destination with Enter. [The result](round-4-evidence/main--export-written.txt) says `contest export requires an ID`. The next attempted command in [tournament-correct](round-4-evidence/main--tournament-correct.txt) lands in that still-open destination field. Esc exits; clear the restored draft; `/export room`, Enter works.

The pinned bar, completion help and [saved artifact](round-4-evidence/artifacts/compare-designs-1.md) all teach the incomplete command. The failure appears only after destination selection, and generic “Use /help” advice does not identify the missing argument. **Required change:** resolve the latest owning contest for a bare mode export, or generate a complete ID-bearing command everywhere; validate the target before showing a path editor. Keep path failures in the path editor and teach collision repair locally. Packages A and B own distinct portions below.

### 2. P2 — Failed Rank advertises a top choice it never computed

**Reproduce:** malformed scenario; paste `@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons`, Enter. [Capture](round-4-evidence/malformed--response.txt): body says no fitted order / insufficient comparisons, while pinned bar says `rank · Failed · Top choice: Criterion: prioritize by user impact`.

This presents a header as a result. **Required change:** select summaries from accepted typed mode results only; on failure say “No ranking produced” or name the actual partial evidence. Trace's successful summary similarly uses its topic (“Supported claims: Retention”) rather than a count or substantive conclusion; improve it without mistaking the empty “Quotes not found” heading for a negative result. Package C.

### 3. P2 — Palette search cannot find the key printed beside its action

**Reproduce:** Ctrl+P, type `Ctrl+L`: [no matches](round-4-evidence/quote--key-search.txt). Escape, Ctrl+P, type `repaint`: [the action appears with `runs Ctrl+L`](round-4-evidence/quote--name-search.txt). `Backspace` and `Ctrl+W` also returned no matches in the initial palette probe; action prose did find them.

**Required change:** index displayed key aliases, normalize `Ctrl+L` / `C-l` / spacing, and rank exact key matches. Show an edit/clear hint on zero matches. Currently Ctrl+U does not clear a palette filter, so reopening or repeated Backspace is needed. Package B owns search; package D owns shared binding wording.

### 4. P2 — A palette action advertised as runnable is safely inert

**Reproduce:** retain an unsent `why` draft; Ctrl+P, `Open / submit`, Enter. [Before/after](round-4-evidence/quote--submit-stays.txt) remains in the palette labeled `runs Enter`; [after Escape](round-4-evidence/quote--submit-underlying.txt) the draft is still unsent. Its explanation says to submit from the composer, but the selection still promises a run.

The safety behavior is right. **Required change:** label this entry unavailable with its reason before activation, or turn it into an explicit focus-composer action. Never make the palette submit paid work to satisfy the label. No refusal-overwritten-by-history notice was observed in this path; that known race remains unproven. Package B.

### 5. P2 — Destructive palette edits leave intermediate history snapshots

**Reproduce in a fresh room:** type `alpha beta gamma`; Ctrl+P → `Delete previous character` → Enter; Up recalls the full original. Escape restores the edited draft. Ctrl+P → `Delete previous word` → Enter; Up recalls `alpha beta gamm`, another Up recalls `alpha beta gamma`. [One saved original](round-4-evidence/edit--history-one.txt), [intermediate](round-4-evidence/edit--word-history-one.txt), [original again](round-4-evidence/edit--word-history-two.txt).

Preservation is preferable to loss, but an intermediate character edit becomes another submitted-history-like entry. **Required change:** keep a separate undo/recovery checkpoint or coalesce an uninterrupted palette-edit sequence; distinguish recovery drafts from actual sent commands. Preserve deliberately edited recalled entries and original stashed drafts. Package B.

### 6. P2 — Public onboarding and compatibility evidence lag the running app

**Reproduce:** read README hero/demo captions, which explicitly say v0.1.2, v0.2.0 and v0.2.1 while release status says v0.5.0; see [documentation inventory](round-4-evidence/documentation-check.txt). Platform caution and minimum 80×24 **are published**, so “no support information” would be false. A terminal × platform × keyboard/color/clipboard support matrix is absent from the inspected README/docs.

**Required change:** replace key first impressions with current fixture-backed recordings and date/version them; publish verified combinations and unverified features rather than implying universal terminal behavior. Package G. This is a misleading expectation before launch, not a runtime lockup.

## Seven independent work packages

Territories are exclusive. Workers may read other modules, but do not edit another package's territory. Add tests only at the named new paths; no shared test-file edits. The agreed export contract is: **bare mode export targets that mode's latest selected/owning contest; explicit IDs remain supported; absence is diagnosed before path selection**. If the team instead chooses mandatory IDs, B and C must generate complete commands and A must print those commands in artifacts. Set that decision before parallel implementation.

| Package | User-visible goal and specific changes | Exclusive territory | Offline acceptance |
|---|---|---|---|
| **A. Recipient-ready result artifacts** | Saved artifacts contain executable full-export references; retain answer-first result/provenance/partial labels; remove empty decorative sections and explain ambiguous round counts. | `crates/squad-core/src/export/**`, `crates/squad-tui/src/save.rs`; new `crates/squad-core/tests/ux_r4_artifacts.rs` | Complete Debate, Tournament, Survey, Debug; save each, read cold, follow every printed export command. Stop Forecast and verify PARTIAL, owning topic and no unrelated result. Recipient can identify winner/answer, limits and provenance without IDs first. |
| **B. Truthful palette and interaction routing** | Fix wall 1 target resolution/prevalidation; index key names, label inert/blocked actions correctly; coalesce destructive-edit recovery; preserve real draft/history; keep refusal reason visible if preservation also occurs. | `crates/squad-tui/src/{app.rs,actions.rs,palette.rs,input_events.rs}`, `crates/squad-tui/src/widgets/palette.rs`; new `crates/squad-tui/tests/ux_r4_interactions.rs` | Execute bare/explicit export in a room with multiple contests, no contest, failed contest and restored room. Repeat walls 3–5. Confirm q cancels; palette never pays/submits; refused action with nonempty and recalled drafts preserves both reason and text. |
| **C. Evidence-based lifecycle summaries** | Remove fallback header-as-answer summaries; failed/stopped/unjudged outcomes describe actual accepted evidence; reduce duplicate headings/long incidental numbers. Generate correct export actions under the agreed contract. | `crates/squad-tui/src/composed.rs`, `crates/squad-tui/src/widgets/{contest_status.rs,rank.rs,trace.rs,tournament.rs,debugging.rs}`; new `crates/squad-tui/tests/ux_r4_outcomes.rs` | malformed Rank never says Top choice; happy Rank states winner/tie clearly. Trace reports actual supported count/conclusion. Verify human Debug/Readback, stopped Forecast and cancelled Debate at 80×24 and 140×42, including F7 and help. |
| **D. Task-specific help and binding contracts** | Make export recovery teach target versus destination errors; normalize search/key aliases with B; simplify repetitive reference copy and keep the actual next step first. | `crates/squad-tui/src/help/**`, `crates/squad-tui/src/widgets/help.rs`; new `crates/squad-tui/tests/ux_r4_help.rs` | F1 during healthy work, cost uncertainty, failed work, confirmation and human pause answers the visible task. Search exact keys and commands. Copy every shown export/example into real fixture room; it must parse and reach its intended action. |
| **E. Terminal presentation qualification** | Validate actual light/dark/mono/ANSI16 rendering and OSC fallback; improve density/focus only where screenshots demonstrate a defect; qualify terminal mouse/keyboard/clipboard behavior. | `crates/squad-tui/src/{theme.rs,terminal.rs,event_loop.rs,layout.rs,ui.rs,clipboard.rs}`, `crates/squad-tui/src/widgets/input.rs`, `crates/squad-tui/src/fx/palette.rs`; new `crates/squad-tui/tests/ux_r4_terminal.rs` | Raw bytes under `TERM=xterm`, no COLORTERM: no RGB and only 0–15 color slots. Direct Kitty/xterm light/dark screenshots, NO_COLOR nonempty/empty, multiline selection, 60×18 restore, mouse off/native selection, copied synthetic sentinel received by host clipboard. |
| **F. Recovery and sustained-performance evidence** | Add deterministic fail-once then success, sustained large reports and native-PTY timing; retain raw measurements and environment. No new product behavior unless separately scoped. | `crates/squad-cli/tests/support/**`, `crates/squad-cli/examples/mock_openrouter.rs`, `scripts/offline-room.sh`, `docs/offline-fixture.md`, `docs/performance.md`; new `crates/squad-cli/tests/ux_r4_recovery.rs`, new `scripts/ux-soak.sh` | Same session: failed source → one successful replacement → stale source ineligible, including rapid retry, stop/resume. Optimized 12-member 30-minute run, hundreds of substantial messages, paging/search/resize/resume with p95/p99 latency, CPU, RSS trajectory and raw wire capture; never simultaneous workspace builds. |
| **G. Current onboarding and support contract** | Replace stale public demos; publish tested terminal/platform/minimum size/key/clipboard combinations and limitations; make fresh install, configure, recover, resume paths reproducible. | `README.md`, `docs/demo.md`, `docs/media/**`, new `docs/terminal-support.md`, new `docs/onboarding-checklist.md` | Current-version recording demonstrates ask → contest → answer → result save → transcript export → quit/resume. Every caption names version/date and fixture/live provenance. Matrix separates verified from unsupported/unverified; a fresh user can recover without external guesswork. |

B owns the large interaction boundary deliberately: splitting `app.rs` across parallel workers would recreate an overlapping-file plan. C owns outcome copy, D reference copy, A artifact copy, and G public documentation. F must not edit the TUI tests owned by B–E. Integration still needs one end-to-end pass after these independent patches land.

## Known items: verified, refuted, or still open

| Previously open | Round-4 verdict |
|---|---|
| Confirm palette q label misleading | **Refuted on v0.5.0.** Both n and q say Cancel plan; actual q cancels. |
| Palette Backspace/Ctrl+W intermediate history | **Verified**, using action-name selection; wall 5. |
| Refusal replaced by Draft saved | **Not reproduced** in the sampled safe-submit probe; no claim of fixed. Add a deterministic combined-refusal/history test in B. |
| Retry success never observed | **Still open.** Current eleven scenarios fail every retry; this run only proves replacement failure paths. |
| No release performance or soak measurements | **Too broad / partly refuted.** `docs/performance.md` already publishes optimized twelve-stream real-widget, latency, replay and memory gates, including repeated low-load runs and macOS five-minute windows at older commits. It also lists a manual 30-minute soak. No new optimized current-head or hours-long real-terminal soak was run here. |
| README v0.1/v0.2 captures | **Verified**, despite current release status; wall 6. |
| No published support matrix | **Verified narrowly.** Platform/minimum-size cautions exist; feature-by-terminal matrix is missing. |

## What could not be tested

No real key-entry/install completion, native macOS/Windows keyboard or terminal restoration, physical clipboard delivery, screen-reader experience, physical light-background contrast, animation smoothness, or hours of twelve-member realistic streaming. No live provider, repaired authentication, pricing accuracy, or live k9s cluster. No successful retry after a changed provider, retained-session restart after failure, exhaustive startup failure classes, hour-long accounting timeout, PRD human review, all eighteen save artifacts, every context-specific palette action, or every grid/overlay variant. Direct display checks were unavailable because DISPLAY is unset on this host. Other gaps require controlled fixtures, sustained measurement windows or native environments; none is implicitly passed by source tests or prior-round claims.

The review intentionally reused one debug build. Existing release benchmarks refute an absence-of-measurement claim; they do not prove v0.5.0's terminal path meets the beta bar. The short 455-message run and synthetic SGR mouse injection are useful spot checks, not substitutes for those missing qualifications.

## Round-5 tools and Ubuntu setup

No new Linux tool is needed to reproduce walls 1–5. Several required tools are already installed; the missing piece is disciplined capture and fixture capability.

| Tool / capability | What it verifies | Ubuntu installation / setup |
|---|---|---|
| **Stateful offline provider scenario** | Failed-once source → successful retry in the same room, plus stop/cancel/supersession races. | Repository feature, not apt: implement in the existing mock provider and launcher; `cargo build -p squad-cli --bin squad --example mock_openrouter`. No real API key. |
| **util-linux `script`, tmux pipe-pane, asciinema** | Raw bytes versus normalized cells, terminal restoration and timing, replayable streaming/resize evidence. | `sudo apt-get install util-linux tmux asciinema`; existing tools suffice. Save raw stream and key log together. |
| **xdotool + ImageMagick + Kitty/xterm + xclip** | Direct-terminal color/contrast, real pointer routing, controlled host clipboard sentinel, paired visual comparison. | `sudo apt-get install xdotool imagemagick kitty xterm xclip`; needs a controlled X11 display. Tools are present except ImageMagick screenshot tooling was not demonstrated. |
| **pidstat/time/perf** | Current optimized CPU/RSS trajectories, startup/replay, paging/search and render stalls under a long run. | `sudo apt-get install sysstat time linux-tools-common linux-tools-generic`; install the matching `linux-tools-$(uname -r)` where the kernel package exists. Build release separately before timing. |
| **Orca + speech-dispatcher + GNOME Terminal** | Focus/read order, human prompts, result traversal and progress verbosity with an actual listener. | `sudo apt-get install orca speech-dispatcher gnome-terminal`; requires desktop/audio access and a human accessibility review. |
| **Native macOS and Windows terminal sessions** | Protocol/modifier/clipboard/resize parity for the proposed support matrix. | Not installable as an Ubuntu substitute. Provision native test hosts; on Ubuntu retain the same fixtures/raw capture recipes. Do not describe Linux emulation as native verification. |

## Distance to v0.9.0-beta.1

**Round 5 — close truthfulness and recovery gaps first.** Ship and verify the taught export path, evidence-based failed summaries, key-aware palette search, explicit unavailable actions and predictable draft preservation. Add fail-once-success fixture coverage. Keep all repaired human lifecycle/help/focus flows passing. Publish a first honest support matrix and current central demo. These are the highest-priority barriers to a dependable eight-plus.

**Round 6 — qualify the support promise.** Run optimized current-head twelve-member sustained sessions and retain time-series evidence; exercise substantial long reports, repeated contests, resize/search/export/resume and repaired-provider retry. Use direct terminal light/dark/mono/16/256/truecolor screenshots and raw bytes, actual host clipboard, native platform keys, and accessibility review. Resolve visual hierarchy/density defects shown by those captures. Unsupported combinations must be stated explicitly.

**Round 7 — prove release confidence.** Freeze the supported matrix; repeat every mode's normal/human/failed/stopped/cancelled/unjudged lifecycle, saves/exports and applicable palette/help contexts at compact and wide sizes. Run the recovery and sustained-performance gates against the release candidate, independent novice install → first result → save/export → quit/resume, and one integration review of all seven packages. No advertised command may dead-end; no failed/partial result may imply an answer it did not produce; no next action may depend on guessing focus or hidden syntax. All P1s must be closed, P2s either closed or explicit non-blocking limitations with owners, and evidence must be durable and versioned.

That is what a **9/10 beta** needs: confidence across the published workflows and environments, not more feature count. Reaching it by round 7 remains plausible if rounds 5 and 6 prioritize executable contracts and validation over additional modes.

## Verification and cleanup

Report and evidence only. All document links resolve. Document/helper whitespace is checked; raw screens and recipient artifacts retain their original blank rows/EOF bytes; fixture artifacts retained before temporary directories were removed. Review-owned rooms, providers and reference apps are closed, and the requested `cargo clean` completed after capture, removing 5,073 files / 6.5 GiB. No product tests were added or product files changed. Commit/push target is `docs/ux-round-4`, never main or a force push.
