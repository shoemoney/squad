# Squad UX review — round 3 of 7

Score: 7/10

Squad now earns a functional, usable seven. All eighteen modes completed in the real TUI at both requested sizes; failed replies are selectable and retryable; stopped-result saving preserves the right subject; pasted searches stay in search; and the ordinary completion path keeps its next action visible. This is a substantial improvement over round 2. It does not yet feel as dependable as lazygit or helix. Human-assisted completions can lose the pinned outcome, normal in-flight accounting steals context help, quoting leaves the keyboard in transcript mode, and the palette is weak on a light terminal. These are observed interaction gaps, not deductions from how much implementation work landed. No unrecoverable P0 was demonstrated. A seven credits successful journeys while withholding the confidence and consistency required for nine.

| Rubric | /10 | Evidence behind the rating |
|---|---:|---|
| Discoverability | 7 | Persistent first action, starter menu, searchable references and insertable mode examples; reply navigation and focus transitions still require inference. |
| In-app help accuracy | 6 | Settings/actions/human help improved; normal progress can open Errors and recovery; completed modes say “Now running.” |
| Error recovery | 8 | Pre-token failure cards, typed provider advice, working single-use retry, correct partial saving, editable export collisions and useful CLI Fix lines. |
| Feedback and progress | 7 | Most outcomes stay pinned; human-assisted terminal states and stopped Forecast lack that bar; accounting notices are too eager. |
| Consistency | 6 | Esc generally dismisses the visible surface safely; Quote does not transfer focus, and supported actions are not consistently scoped to eligibility. |
| Visual polish | 6 | Dark Kitty is aligned and readable; light xterm exposes low-contrast member/focus colors; clipping and dense help remain. |
| Onboarding | 8 | A complete ask → contest → save → list/resume journey is taught by CLI and app; no external command recipe was needed for that journey. |
| Power-user efficiency | 7 | History, readline operations, multiline input, full-text help search, paging and regeneration work; help interaction and focus friction remain. |

## Scope, evidence and method

- Fresh reviewer of `dc7cfd5415129a155384512e746c2912d0d86137`, package v0.4.0, dev3, 2026-11-29. Read both preceding reports and the fixture documentation before the audit. The first-run exercise below is therefore a **simulated novice journey**, not an unprimed human usability study.
- Built the real CLI and provider: `CARGO_BUILD_JOBS=4 cargo build -p squad-cli --bin squad --example mock_openrouter`, successful in 54.54 seconds. No product changes, test changes, or full workspace test run. Only this report is committed. The single-file restriction takes precedence over the usual wiki writeback rule.
- Drove real PTYs with tmux literal keys and bracketed paste. Completed all eighteen modes at **120×36 using slow** and **80×24 using happy**. Read SQLite with `mode=ro` to verify `active=0`, COMPLETED for Debate and COMPLETE for the other seventeen. The compact room had zero work errors after the sweep. Its driver log ended after seventeen rows; the eighteenth (PRD) was independently confirmed COMPLETE in SQLite and its final/help screens were captured manually before the long-room check. Delayed wide runs lasted roughly 4–37 seconds per mode, exposing real intermediate phases.
- Used the documented loopback fixture executable and its exported synthetic configuration. The official `scripts/offline-room.sh --run --scenario happy` also ran directly in desktop Kitty. For repeat/resume checks, a temporary wrapper retained isolated HOME/data directories instead of deleting them on quit. The child environment was cleared, the env file was explicitly `/dev/null`, and all models were fixture IDs. No real key, `.env` read, or paid request.
- All eleven scenarios ran. Human-step coverage included question-first Debate and Grill picks, Readback `/answer 1: Retain for thirty days` and `/continue`, Debug `/answer O1 resolver returned no address`, and PRD with `PRD_HUMAN_REVIEW=1`. PRD's human review was actually reached and continued.
- Linux desktop tests used xterm and **direct Kitty, without tmux between Kitty and Squad**, on `DISPLAY=:1`. X11 Shift+Return inserted newlines in Kitty; a multiline Rank reached completion after three valid items were supplied. An initial two-item rejection was correct parser behavior, not a defect. A separate direct Kitty launch retained `COLORTERM=truecolor`; its ANSI capture contains 37 RGB foreground sequences. The stock fixture launcher clears COLORTERM, so its Kitty run alone would only prove the fallback palette.
- Compared lazygit 0.66.3 and helix 25.07.1 in simultaneous desktop xterms. Opened lazygit's local filtered help and helix's Space menu / `:open` completion without changing repository content. No live k9s cluster comparison.
- Corrected harness mistakes before drawing conclusions: a provider originally died with its parent shell; subsequent providers lived in dedicated tmux sessions. Waited for the real start screen before typing into slow startup. Used tmux `BSpace`, not its unrecognized literal `Backspace`. An xterm initially gave Squad 23 rows because tmux used one row for its status line; resized the outer terminal to 25 rows to give the app 80×24. Keyboard sequences after Quote were repeated with explicit focus because Quote retained transcript focus. None of these initial mistaken sequences is counted as a parser or network defect.
- Artifacts are local, outside the repository, under `/tmp/squad-ux-round3/`. Important excerpts are embedded here because temporary artifacts are not durable storage.

### First-run journey and timing

The real recording is [first-run.cast](/tmp/squad-ux-round3/journey/first-run.cast), 66,303 bytes, asciicast v2, 120×36, 15.53 seconds. Replay with `asciinema play /tmp/squad-ux-round3/journey/first-run.cast`. It records launch, ordinary chat, help, inserted Survey example, completion, save, and quit. Session listing and resume were captured separately in [sessions.txt](/tmp/squad-ux-round3/journey/sessions.txt) and [resumed.txt](/tmp/squad-ux-round3/journey/resumed.txt).

Timings are accelerated reviewer/key-injection timings, including fixture response time; they are **not human task-time benchmarks**. Cast timestamps establish the first three milestones, and the final step was timed at the shell.

| Task | Observed elapsed time | Hesitation / what resolved it |
|---|---|---|
| Ask everyone | About 1 second from launch to visible question/replies | No syntax hesitation: Start here explicitly says `@all <question>`. |
| Run a contest | Survey complete at 13.53 seconds; about 12.6 seconds after first question | Had to choose a mode and establish recipient-plus-mode syntax. `/help survey` gave an example; Enter inserted it, then Enter submitted. This distinction was shown. |
| Save result | About 15 seconds from launch; roughly 1.5 seconds after completion | Pinned `/save` removed command discovery work. Filename/source confirmation appeared after writing; no destination choice on this shortcut. |
| Find and resume tomorrow | About 1.1 seconds for `sessions` plus `-r` and restored screen, after quit | CLI help lists `sessions` and explains bare launch versus resume. The fixture wrapper had to retain its isolated directory; normal launcher cleanup is a fixture limitation. |

Observed copy:

```text
Ask everyone: @all <question>
Run a contest: type $ to see 18 modes

survey · Complete · Claim map: 1 consensus · 0 contested
/save · /export survey · F7 details · Esc dismiss
Saved Survey result → .../which-database-fits-1.md · survey: Which database fits a small CLI?

01a22887  2026-11-29 12:18  14 messages  @all Why test software?
Resume one with: squad -r <short-id>. A bare squad starts a new session.
SQUAD / Resumed session ... · 14 messages
```

## Round 2's eleven findings, rechecked

“Fixed” means the reported interaction worked in this audit, not that every related edge case is proven.

| # | Round-2 finding | Status | Real-app evidence |
|---|---|---|---|
| 1 | Retry points at nonexistent/unselectable failed replies | fixed | 401/429/500 now create member failure cards before a delta. F6, Down to the failed assistant, `t` creates replacement work. Partial-stream and member0-offline also retry. Direct F6 then `t` without moving still correctly needs a reply focus; this route could be taught better. |
| 2 | Rerun names the wrong history key | fixed | Plain Up recalled the cancelled Debate command; Up/Down and Alt+Up/Down were exercised. Composer help explains first/last-line history behavior. Terminal copy no longer promises an unavailable Alt-only action. |
| 3 | Stopped save exports unrelated older reply | fixed | Ordinary chat → slow Forecast → `/stop` → `/save` wrote `will-the-project-lau-partial-1.md`, beginning `# Partial forecast result`, with that forecast's prompt and accepted frame. No ordinary SOURCE reply fallback. |
| 4 | Search paste edits composer | fixed | Bracketed paste `SOURCE` produced `Find: SOURCE · 1/24`; help paste `Ctrl+J` filtered to seven topics. Composer stayed unchanged. Export path paste also stayed in its path editor. |
| 5 | Completion/action disappears above long reports | partly fixed | Most modes show the two-row pinned bar, with answer-first body and F7 details. Readback, Debug and human-review PRD still completed without the pinned bar; stopped Forecast also lacked it. Census no longer tells users to stop an inactive claim. New finding 1. |
| 6 | Help follows flags instead of visible task | partly fixed | Settings remains Settings after F7; message actions opens Message actions; search, export, models, debug, picks and human review own help. But ordinary running work repeatedly opens Errors and recovery because accounting takes precedence. New finding 2. |
| 7 | Human help omits actual answer syntax | fixed | Debug help contains RUN THE TEST, outcomes O1/O2 and `/answer O1 <what you saw>`. Readback includes the actual question, choices, `/answer 3: your reading` and the unresolved-items consequence of `/continue`. PRD includes its actual LAST LOOK material. Some necessary text is below the first compact page. |
| 8 | Multiline examples do not teach newline | fixed | Composer help and multiline mode examples show `Ctrl+J newline · Enter send`. Ctrl+J and Alt+Enter inserted newlines in PTYs; direct Kitty Shift+Enter also did. Insert-example worked without submitting and existing drafts were recoverable from history. |
| 9 | Generic recovery and stale guidance | partly fixed | Typed 401/key, 429/retry-after, 5xx/network advice; catalog failure explains cache/retry/doctor; accounting has a reserve explanation and Esc dismissal. `/clear` removes failed targets/banners. However routine in-flight accounting is presented through Errors help, and completed help still says “Now running.” |
| 10 | Help searches only topic metadata | fixed | Pasted `Ctrl+J` matches seven references, with key text inside the body. Topic selection and PgUp/PgDn scrolling are separated. Enter opens a topic, then can insert its example as an unsent draft. |
| 11 | Debate follow-up uses an earlier chat title | fixed | In the retained first-run room, after ordinary chat and Survey, a new Debate shows `Debate · Compare designs @judge`, rather than the earlier question. Capture: [debate-title-live.txt](/tmp/squad-ux-round3/journey/debate-title-live.txt). |

### Round 2's top ten recommendations, separately verified

| Previous recommendation | Verdict this round |
|---|---|
| 1. Render/select pre-token failures | Fixed: 401 and sibling-failure targets exist and retry. |
| 2. Correct history key / support plain Up | Fixed: plain Up works and history is documented. |
| 3. Scope partial saving | Fixed: stopped Forecast saved its own partial frame. |
| 4. Route paste by focused editor | Fixed in search, help and export. |
| 5. Pin outcomes / remove terminal Census stop advice | Partly: Census copy fixed; human-assisted outcomes still missing. |
| 6. Resolve help from visible surface / active phase | Partly: overlays fixed; accounting masks mode progress. |
| 7. Project actual human question and answers | Fixed in reached Debug, Readback and PRD prompts. |
| 8. Teach multiline and editor modifiers | Fixed for advertised newline/history/editor keys; Ctrl+R remains unlisted. |
| 9. Typed recovery / retire irrelevant advice | Partly: typed recovery works; routine accounting and completed help still misclassify state. |
| 10. Full-content search, insertion, owning Debate title | Fixed in the exercised paths. |

## New findings, ranked by user impact

P0 = no demonstrated way forward; P1 = misleading state or a broken expected interaction; P2 = polish/efficiency. No P0 found. “Likely files” identifies inspection starting points, not a code-change prescription.

### 1. P1 — Human-assisted completion still loses the pinned outcome

**Where:** Complete Readback through `/continue`, Debug through `/answer O1 ...`, or PRD with human review enabled. Seen in both size sweeps and the separate human-steps room. Also seen after `/stop` in Forecast.

**Capture:** [readback-finish.txt](/tmp/squad-ux-round3/compact/readback-finish.txt), [debug-finish.txt](/tmp/squad-ux-round3/compact/debug-finish.txt), [PRD finish](/tmp/squad-ux-round3/human/bass_ackwards_prd-finish.txt). Independent Debug reproduction, with no F1 or Esc during the interaction: [completed.txt](/tmp/squad-ux-round3/humanbar/completed.txt).

```text
## Report
Investigated the failure
Next test: Check again
## Suggested patch
Correct the DNS configuration
Addresses DNS
/save · /export debug · F7 details

─ Input · To squad · quotes 0 ─
```

SQLite was `active=0`, `state=COMPLETE`, and the human step was closed. There was no `debug · Complete` bar. Readback ended at OPEN entries; human-review PRD ended at a saved path. The same PRD without human review did show its pinned outcome.

**Why it matters:** The highest-intervention paths lose the new completion assurance. A user cannot distinguish “this test cycle finished” from “the app still awaits something” at the live bottom. Save remains reachable, so this is not a hard lock.

**Concrete fix:** Reconcile active/pending human state with the terminal contest projection; pin every terminal outcome regardless of how the last step was advanced or stopped. Verify ordinary finish, `/answer`, `/continue`, `/stop`, replay and resume. The precise suppression cause is not established by this review.

**Likely files:** [session.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/session.rs), [composed.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/composed.rs), [contest_status.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/contest_status.rs), [app.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs).

### 2. P1 — Normal progress opens error help; completed help claims work is running

**Where:** F1 with composer focus while a slow, successful mode has in-flight accounting. Reproduced throughout the wide sweep. F1 after successful completion.

**Capture:** [Forecast progress help](/tmp/squad-ux-round3/sweep120/forecast-progress-help.txt), [Survey progress help](/tmp/squad-ux-round3/sweep120/survey-progress-help.txt), [completed Survey help](/tmp/squad-ux-round3/journey/finish-help.txt).

```text
[healthy Forecast progress, F1]
Errors and recovery
Read the diagnostic before retrying. Only failed ordinary replies ...
Tip: 401/403: key wrong or revoked; run squad doctor ...

[completed Survey, F1]
Room composer
Now running: Survey mode · COMPLETE
/stop stops work · /save saves a result
```

**Why it matters:** Help teaches authentication repair during healthy work, and stopping after completion. The ordinary reserve/unknown state wins over the task the user actually asked about. This is the surviving part of round 2's help-ownership problem.

**Concrete fix:** Separate ordinary pending accounting from failed/unsettled accounting. Prefer the active mode and phase; show budget explanation as an adjacent topic. Use “Latest result: … Complete” after termination, with actual supported actions. Refresh contextual snapshots or clearly identify them as snapshots if work finishes while help is open.

**Likely files:** [app.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs), [help.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/help.rs), [errors.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/content/errors.rs).

### 3. P1 — Enter Quote leaves the user in transcript mode

**Where:** Fresh room, complete one reply, F6 → Down to assistant → Enter Actions → Enter Quote. Type `why`.

**Capture:** [quote.txt](/tmp/squad-ux-round3/quote-isolation/quote.txt), [typing-after-quote.txt](/tmp/squad-ux-round3/quote-isolation/typing-after-quote.txt).

```text
Quoted 1 message(s) · 1 attached · Esc removes
Quote 1 · member0 · SOURCE_fixture/member0
> @all your question… · F1 help
TRANSCRIPT · Ctrl+F search · F6 focus · ? help · Ctrl+C quit
```

The quote attaches, but the draft does not receive the typed follow-up. The selected action implies composing a reply; keyboard focus stays elsewhere. Transcript shortcut letters can instead perform transcript actions.

A related ownership mismatch appeared in read-only panels: opening Models, then typing q edited the underlying composer while the key strip said TRANSCRIPT. Debug behaved similarly. See [models-q.txt](/tmp/squad-ux-round3/lastkeys/models-q.txt) and [debug-tab.txt](/tmp/squad-ux-round3/lastkeys/debug-tab.txt). The strip therefore does not always describe the actual routing of letters.

**Why it matters:** This makes a normal follow-up feel broken and risks interpreting intended prose as commands. F6 recovers, but the quote receipt does not say to press it.

**Concrete fix:** After Quote, focus the composer, position the cursor and retain the attached quote. Make panel key routing agree with its displayed focus label. If retaining selection mode is intentional, offer a separate explicit “Attach and compose” action and teach the next key locally.

**Likely files:** [app.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs), [actions.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/actions.rs).

### 4. P1 — The palette loses contrast on a normal light xterm

**Where:** Default white-background xterm, 80×24 app area; compare dark Kitty on the same desktop.

**Capture:** [corrected xterm comparison](/tmp/squad-ux-round3/xterm-comparison-corrected.png). Member4 is pale lavender on white; the gold input divider and budget glyphs are faint. Labels remain textually present, but important structure is much harder to scan. NO_COLOR is more legible in this terminal.

**Why it matters:** A mature terminal app must remain readable with the terminal's normal background. This is visible contrast loss, not a measured WCAG or screen-reader certification.

**Concrete fix:** Supply/select a light palette, or use terminal foreground plus bold/reverse for essential focus and member identity. Check semantic statuses and focus in dark, light, indexed, ANSI16 and no-color modes. Do not rely on hue to carry identity.

**Likely files:** [theme.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/theme.rs), [palette.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/fx/palette.rs), [ui.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs).

### 5. P2 — Reply action hints advertise ineligible actions

**Where:** Focus a successful sibling in one-member-offline, or a pre-token failed reply. Both advertise `r Regen · t Retry · x Stop`.

**Capture:** [successful sibling selected](/tmp/squad-ux-round3/one-member-offline/selected.txt), [failed target selected](/tmp/squad-ux-round3/auth/reply-focused.txt). Retrying the successful sibling created no replacement; moving to failed member0 and pressing t did. Guarding unsupported actions is correct, but the hint should know their availability too.

**Why it matters:** Every focused card appears to support the same three operations. Users must learn eligibility by rejection. F6 alone also does not select a reply; the failure card's bare `t retry` does not teach F6 plus arrows.

**Concrete fix:** Project the same eligibility rules into the action menu/footer; hide or label unavailable actions with a reason. Offer “F6, arrows to this reply, t retry” or an equivalent direct focus action on the error.

**Likely files:** [app.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs), [session.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/session.rs), [ui.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs).

### 6. P2 — Compact help spends scarce space before the actual answer

**Where:** 80×24 Human review, composer editor reference and error help. Help reserves six rows for its topic index while titles, generic summary and “Local keys” precede the pending prompt.

**Capture:** [Debug human help](/tmp/squad-ux-round3/human/debug-human-help-0.txt), [Readback human help](/tmp/squad-ux-round3/human/readback-human-help-0.txt). The first page can end before the full answer example/continuation consequence. PRD embeds lengthy LAST LOOK content before its actionable answer. PgDn works, but no content-position/count indicator explains what remains below.

**Why it matters:** The right information now exists, yet the user opens help and still has to hunt for it. The global-key block is now optional, which is an improvement.

**Concrete fix:** Put the pending question and usable answer first; move step UUID/version to details. Collapse the index while reading a topic, and add a scroll/position indicator. Label Enter's two roles explicitly: open selected topic versus insert the current example.

**Likely files:** [help.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/help.rs), [room.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/content/room.rs).

### 7. P2 — Long multiline drafts collapse to one visible line

**Where:** Direct Kitty, type Rank criterion, separator and three items with Shift+Enter, 120×36.

**Capture:** [kitty-newline.png](/tmp/squad-ux-round3/kitty-newline.png), [kitty-newline.txt](/tmp/squad-ux-round3/kitty-newline.txt).

```text
─ Input · To squad · quotes 0 ─
                                                   more above
  Improve search
```

The earlier criterion and separator are preserved, and the command can submit successfully. The problem is reviewability, not lost text. “More above” is useful but weak for a structured command whose correctness depends on earlier lines.

**Concrete fix:** Allow the composer to expand to a useful minimum for multiline drafts, with a line/position indicator or explicit expand-editor action. Keep the current cursor line and at least the surrounding structure visible.

**Likely files:** [layout.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/layout.rs), [input.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/input.rs), [ui.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/ui.rs).

### 8. P2 — Saved results do not inherit the answer-first presentation

**Where:** `/save` after first-run Survey and after stopped Forecast.

**Capture:** [saved Survey](/tmp/squad-ux-round3/journey/home/which-database-fits-1.md), [saved partial Forecast](/tmp/squad-ux-round3/stopped/home/will-the-project-lau-partial-1.md). The Survey file is a roughly 265-line transcript containing repeated state changes, duplicated source answers and UUIDs before its final claim map. Partial Forecast has the correct subject but exports its accepted frame as raw JSON. Debate's save receipt used generic `debate-1.md · debate: debate` despite the visible owning topic being Compare designs.

**Why it matters:** Saving the right subject is repaired. The shareable artifact is still much harder to understand than the improved screen, and the shortcut does not preview whether it is saving a clean report or a transcript.

**Concrete fix:** Make a concise result the first section of saved artifacts, with history/provenance in an appendix. Label partial evidence plainly and render its human meaning before JSON. Name Debate artifacts from their owning topic. Explain the source/destination before writing when ambiguity exists.

**Likely files:** [save.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/save.rs), [export/mod.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-core/src/export/mod.rs).

### 9. P2 — Outcome summaries truncate mid-value even with spare width

**Where:** Rank and Grill completion bars at both widths.

**Capture:** [Rank finish](/tmp/squad-ux-round3/compact/rank-finish.txt), [Kitty Rank](/tmp/squad-ux-round3/kitty-rank.png).

```text
rank · Complete · 1. I1 — Repair data loss (score 0.440500497;
grill · Complete · A complete revised plan with bounded queues
```

The result fragment is capped at 44 characters in composition, so a wide terminal still cuts a score mid-expression without an ellipsis. Full report text is retained.

**Concrete fix:** Use a mode-owned concise summary, round incidental scores, and truncate to available display width with an ellipsis. Prefer winner/answer and state over the first matching report line.

**Likely files:** [composed.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/composed.rs), [contest_status.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/widgets/contest_status.rs).

### 10. P2 — Familiar terminal/mouse actions have unexplained meanings

**Where:** Ctrl+R in composer, Ctrl+L/Ctrl+Z, and clicking the composer while transcript-focused in direct Kitty.

**Capture:** [Ctrl+R](/tmp/squad-ux-round3/keys/unlisted-C-r.txt), [Kitty wheel](/tmp/squad-ux-round3/kitty-wheel.txt), [Kitty click](/tmp/squad-ux-round3/kitty-click.txt).

Ctrl+R inserts the last recipients rather than searching history. Ctrl+L and Ctrl+Z showed no visible action; the app did not suspend. The mouse wheel scrolled and exposed “End: back to live”; a click in the composer did not transfer transcript focus. The wheel is documented, while these other meanings are not taught.

**Concrete fix:** Document Ctrl+R's existing action in searchable composer help, decide and document redraw/suspend behavior, and either support click-to-focus or clearly teach keyboard-only focus. Do not imply a shell reverse-history search that is not implemented.

**Likely files:** [app.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/app.rs), [bindings.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/help/bindings.rs), [input_events.rs](/home/shoemoney/.t3/worktrees/Squad/ux-round-3-review-e74303b29131fc7b/crates/squad-tui/src/input_events.rs).

## All eighteen modes

All rows reached terminal success at both sizes. “Good” is visible usable guidance; “partial” means an explanation or state is hard to find or misleading. Start/progress/finish judgments come from the real screens, not just SQLite. **Help is partial for every mode's full lifecycle**: F1 was pressed at start, during delayed progress and after completion, and normal accounting repeatedly displaced mode help. Happy fixture transitions can be faster than one frame, so the delayed wide run supplies progress evidence; this is not a claim to have paused every possible internal phase.

| Mode | Start | Progress | Finish | Next step | F1 lifecycle / concrete observation |
|---|---|---|---|---|---|
| Debate | good | good | good | good | Partial: healthy in-flight error help; completed mode reference available. Explicit participants, round tally, winner, owning-topic follow-up and pinned Save. |
| Tournament | good | good | good | good | Partial: progress help masked; bracket/champion and pinned `Champion: @member5` clear. |
| Grill | good | good | good | good | Partial: pick help correct; progress help masked. Live eligible pick, final revised plan and pinned completion. |
| Census | good | good | good | good | Partial: `/continue` plan flow works; progress help masked. Discovery curve, completion and Save; stale stop instruction gone. |
| Crosscheck | good | partial | good | good | Partial: multiline insertion/newline guidance works; accounting masks progress. Coverage grid works with F5; final limitations distinguish execution from completeness. |
| Survey | good | good | good | good | Partial: help can say “Now running … COMPLETE.” Claim map and pinned recap survive trailing member answers. |
| Probe | good | partial | good | partial | Partial: accounting masks progress. “Reassess diagnostic brief” and save available, but reopening is conceptual rather than a local action. |
| Forge | good | good | good | good | Partial: progress help masked. Fusion winner and deliverable fit in compact final body. |
| Forecast | good | good | good | good | Partial: progress help masked. Framing, first forecasts, revisions and pooled 55% visible; normal completion pinned. Stopped path differs. |
| Decide | good | good | good | good | Partial: progress help masked. Scores/flip conditions and winner visible; option IDs still dominate some labels. |
| Negotiate | good | good | good | good | Partial: progress help masked. Rounds, playbook and opening recap; dense private-role table content remains. |
| Blow It Up | good | good | good | good | Partial: progress help masked. Surviving attack/mitigation visible; killed appendix collapsed. |
| Readback | good | good | partial | good | Partial: actual human choices/examples now present; completion lacks pinned bar after human answer/continue, and OPEN items dominate tail. |
| Debug | good | good | partial | good | Partial: RUN THE TEST and actual `/answer O1` help work; completion loses bar and ends at patch/next test. |
| Trace | good | good | good | good | Partial: progress help masked. Multiline source, supported claim/quote ledger and F9 selection; pinned title could summarize the finding better. |
| Rank | good | good | good | good | Partial: mode example can be inserted and newline taught; comparisons complete. Outcome summary clips score mid-value. |
| Tune | good | good | good | good | Partial: progress help masked. Held-out change, winner prompt and diff visible; pinned completion. |
| Bass Ackwards PRD | good | partial | good / partial | good | Partial: ordinary completion pinned, human-review completion not pinned. Actual LAST LOOK help works but long content pushes commands below fold; saved path and checks are retained. |

Synthetic winner/order/probability values are fixture output, not evidence of model quality. PRD “Every DoD item served: false” is a reported limitation, not a failed engine run. Readback completion with unresolved items is a legitimate mode result; the finding concerns how clearly that outcome is shown.

## Failure, slow and human scenarios

All interactive rows kept a help/quit strip; catalog failure returned to the shell with a Fix command. Static failure scenarios fail every retry, so this audit verifies accepted retry, replacement identity and subsequent failure, not a repaired live provider.

| Scenario | Observed state | Next action / exit | Retry / help result |
|---|---|---|---|
| happy | Six ordinary replies, eighteen successful modes | Start examples, then Save/Export; Ctrl+C | Normal recovery unnecessary; complete lifecycle help has finding 2. |
| slow | Real think/stream/progress phases; responsive input | Stop, help and quit | F8/Esc closed panel without stopping; armed-stop F1 preserved/explained the deadline. Stopped Forecast saved correct partial. |
| auth-401 | Selectable member failure before first text; HTTP 401 | Check key/env-file, doctor; t on failed work; quit | F6 + arrows + t accepted. Double t produced one replacement and one supersession. |
| rate-429 | Failure card includes retry-after: 0 seconds | Wait retry-after, then t; quit | Six failed source replies plus one failed replacement; one supersession. Advice specific to rate limit. |
| server-500 | Selectable HTTP 500 failure | Retry or ask another member; quit | One replacement created; same fixture failure returned. |
| malformed | Rank FAILED, insufficient comparisons, invalid rank responses | Rerun contest, Save/Export partial; quit | Help correctly distinguishes contest rerun from reply retry. No claim of ordinary t recovery for malformed mode work. |
| partial-stream | Partial text retained, incomplete/failed card | t retry or another member; quit | Replacement created and failed again; partial output not presented as complete. |
| catalog-down | No usable cached model list; HTTP 503 startup exit | Exact env-file/data-dir retry command, doctor online | PTY output explains saved-list fallback and retry “in a minute.” No interactive F1 because startup exits. |
| accounting-timeout | Answers first appeared streaming; eventually complete; `~`, unknown count and retained reserve | Reserve explanation, Esc dismissal, help/quit | No reply retry needed; no reservation-leak claim. First compact help page still begins with generic error/auth advice. Hour-long server hang not followed to exhaustion. |
| one-member-offline | Five successful siblings and failed member0 with 503 | Member-specific card and typed temporary-error advice | Moving to member0 and t created only its replacement; siblings retained. Successful sibling still advertises t despite ineligibility. |
| human-steps | Debate/Grill picks; Readback choices; Debug test; PRD LAST LOOK | Actual names, `/answer`, `/continue`, `/stop`, quit | All exercised workflows completed; real human prompt projected into F1. Outcome bar gap after human-assisted modes persists. |

Additional recovery evidence:

- With the **fixture process itself paused**, not merely its parent shell, two immediate t presses left exactly one failed source, one running replacement and one superseded row. `/stop` then produced one cancelled replacement. Resuming the fixture did not overwrite cancellation. [double-pending.txt](/tmp/squad-ux-round3/retry-safety/double-pending.txt), [stop-final.txt](/tmp/squad-ux-round3/retry-safety/stop-final.txt).
- After `/clear`, no failed card remained and t reported that a member reply must be focused. No old request was resurrected.
- Preflight n produced Cancelled; plain Up recalled it; y on the next preview ran the new contest. `/stop` with nothing active gave a dismissible “Nothing is running / Try: @all <question>” panel.
- Repeated `/export room` retained `squad-export.md`, explained the collision, suggested `squad-export-2.md`, and Tab/Enter saved it. Missing-parent save supplied a recovery message. Successful export restored the original `/export room` draft, so it must be cleared before an unrelated next command.
- CLI parser/non-TTY/no-session diagnostics included Fix lines. Catalog PTY evidence: [pty-output.txt](/tmp/squad-ux-round3/catalog/pty-output.txt). Not every startup error class was exercised.

## Keyboard audit

Pressed the advertised binding inventory in its intended contexts. Editing/selection sequences were sent through PTYs; terminal-specific Shift+Enter and mouse input were also driven in direct Kitty. “Works” below describes observed application behavior, not a certification of every physical keyboard/terminal combination. Clipboard delivery remains unverified.

| Key(s) | Context / observed result | Accuracy / limitation |
|---|---|---|
| F1; `?`; `/help` | F1 opens/closes help, transcript `?` opens it, `/help rank` selects mode reference | Entry points work. `?` is literal in text fields. Wrong running/completed context remains finding 2. |
| Esc | Help, models, debug, settings, actions, search, suggestions, export dismiss; contest stop arm/second Esc; outcome dismiss | Generally safe and visible. A notice may consume Esc before the underlying outcome/stop action; local hint reflects its current role. |
| Enter | Composer submit, suggestion acceptance, help topic open/example insertion, Quote, export save, search next | Most work; Quote does not focus composer. Generic “Open / submit” key description is less useful than each surface's local wording. |
| Up / Down | Empty draft recalls sent history; multiline boundary history; moves suggestions/models/transcript replies/help topics/search matches | Works. F6 alone changes focus but does not choose a reply; arrows are required. |
| Alt+Up / Alt+Down | Previous/next submitted input | Works as alternate history path. |
| Ctrl+J; Alt+Enter | Composer newline | Both work. Multiline reference teaches Ctrl+J and Enter send. |
| Shift+Enter | Direct Kitty composer newline; direct Kitty search previous | Works in Kitty; plain xterm has no certified distinct Shift+Enter protocol. |
| Ctrl+A | Select all draft; replacing text replaces selection | Works as documented, rather than shell/readline beginning-of-line. |
| Ctrl+U; Ctrl+W; Ctrl+K; Ctrl+E | Clear to line start; delete previous word; kill line tail; line end | Worked: `alpha beta` → `alpha`, and killing tail after cursor retained `alpha gam`. |
| Shift+Left/Right/Up/Down/Home/End | Extend draft selection; replacement tested | Key events accepted and selection/replacement exercised. Physical modifier delivery only separately certified for Kitty newline. |
| Left/Right; Home; Backspace/Delete | Cursor and ordinary draft editing | Ordinary editing worked; Backspace in help edits filter. Global End is scoped separately below. |
| Tab; Shift+Tab | Starter suggestions, next/previous selection and acceptance; export alternate filename | Works. Search/help Tab has no analogous focus cycle; see consistency table. |
| Space | Select focused transcript message | Works; selection receipt appears. Literal space in text editors. |
| Ctrl+Y | Initiates copy of selected content | App action reached; actual host clipboard receipt not verified. |
| `t` | Retry focused failed ordinary reply | Works, including pre-token failure, replacement guard and stop/clear checks. On completed/contest work the unchanged advertised hint is misleading. |
| `r` | Regenerate focused successful reply | Worked: original became superseded, replacement completed. Quote-focus confusion was corrected before this recheck. |
| `x` | Stop reply; on terminal reply yields unavailable/nothing-running feedback | Does not silently corrupt finished work; action eligibility should be reflected in the hint. |
| F5 | Expand/collapse actual Crosscheck grid | Works; unavailable-state notice was also exercised. |
| F7 | Expand report/verdict detail | Works; does not hijack Settings or Message actions help now. Pauses follow; End restores live view. |
| F8 | Model details; arrows change member; F8/Esc close | Works, including during slow Forecast without stopping it. |
| F9 | Select actual Trace claim | Works; unavailable-state notice exercised separately. |
| F12 | Debug panel, explained counters, F12/Esc close | Works. Diagnostics remain denser than normal task surfaces. |
| PgUp / PgDn; End | Transcript/history paging, help content paging; End returns live | Works; End is a global live-follow control, while Ctrl+E is editor line end. |
| `g`; `/`; Backspace in help | Toggle globals, filter full reference, edit filter | Works. Up/Down selects a topic without opening it; Enter opens it; another Enter can insert an example. |
| `y` / `n` | Cost preflight confirm/cancel | Both exercised; correct terminal/continuation behavior. |
| `q` | Transcript quit; composer literal | Quit reached; in ordinary text it is literal. Help/filter q is not an exit shortcut. |
| Ctrl+C | Exit from room and help | Works. Temporary harness shells can remain after the program exits; checked application state rather than mistaking the shell for Squad. |
| Mouse wheel | Direct Kitty scroll over transcript | Works; live-follow indicator changes. Pointer-region wheel support is listed in composer help. |
| Ctrl+R, **not listed** | Inserts last recipients in composer | Surprising relative to common shell reverse-history convention; needs documentation. |
| Ctrl+L / Ctrl+Z, **not listed** | No visible redraw/suspend action | App stays usable; neither behavior is taught. |
| Click, **not listed** | Direct Kitty click in composer while transcript-focused | Did not transfer focus. F6 remains necessary. |
| F2/F3/F4/F10/F11 | Unassigned controls | Not advertised as functional; no defect inferred from absence of actions. |

Some early bulk-key captures after Quote contained letters in the wrong focus. Those were discarded as evidence for regeneration/export behavior and repeated in isolated contexts. Selection, multiline, history and readline captures before that point remain valid.

## Consistency audit

The aim is predictable ownership, not identical meanings for text entry and navigation. Differences are acceptable when the surface teaches them.

| Surface | Esc | Enter | q / `?` / F1 | Tab / `/` | Assessment |
|---|---|---|---|---|---|
| Composer | Notice/quote/overlay dismissal, then active-work ladder/outcome | Submit, or selected suggestion | q/`?` literal; F1 help | Tab starters/completion; slash command text | Mostly taught; global End versus editor keys needs careful reading. |
| Transcript | Dismiss visible transient state; stop/outcome ladder below it | Message actions | q quits, `?`/F1 help | Tab has no input-focus cycle; slash does not start a composer command | F6 focus strip is useful; starting a command still requires explicit composer focus. |
| Suggestions | Close suggestions | Accept selected completion | F1 Suggestions; ordinary text keeps editing | Tab/Shift+Tab navigate/accept; slash remains input | Clear local behavior. |
| Help reader | Close help | Open selected topic; insert example if current topic selected | `?`/F1 close; q ignored | `/` begins filter; Tab no focus change | Two-stage Enter works but needs clearer state labeling. |
| Help filter | Close help | Open selected topic and leave filtering | `?`/q literal filter text; F1 close | `/` literal once filtering; Tab no action | Correct text ownership; title distinguishes close keys. |
| Search | Close, preserve draft | Next match | q/`?`/slash are query text; F1 Search help | Tab no focus switch | Paste now correct; difference from filter slash is reasonable. |
| Export destination | Cancel editor, preserve original command draft | Write file or retain editor on failure | q/`?`/slash path text; F1 Export help | Tab uses collision alternative when available | Local Save/Cancel copy is accurate. Restored draft can surprise the next command. |
| Settings transient | Close table | No setting edit action | F1 Settings, even after F7 | Tab/slash are not a settings-table action | Table describes `/set NAME VALUE`; no interactive row editor promised. |
| Models panel | Close, preserve running contest | No model activation action | q edits underlying draft despite TRANSCRIPT strip; `?`/F1 local help | No general Tab focus cycle | Arrows work; local help is accurate. |
| Debug panel | Close | No diagnostic activation action | q can edit underlying draft despite TRANSCRIPT strip; F1 Debug | No general Tab focus cycle | Consistent with read-only panel; extra keys not advertised as actions. |
| Message actions | Close | Attach quote | F1 Message actions; q is not a local close key | No action palette filter | Quote destination focus is the main defect. |
| Plan preview | Cancel or dismiss top help first | Confirmation uses y/n, not Enter | F1 Plan confirmation | No Tab action cycle; slash not a confirmation method | y/n are clearly shown and work. |
| Participant pick | Cancel/stop path through visible instructions | Submit named eligible members in composer | q/`?` remain text; F1 Participant selection | Composer completion remains available | Actual live roster examples are correct. |
| Human pause | Stop/exit available through app | Submit `/answer` or `/continue` | F1 actual pending-human reference | Composer completion/slash commands | Instructions now real; compact help prioritization and finish bar remain weak. |
| Armed stop | Second Esc within two seconds stops; help owns its own close first | Not a confirm key | F1 explains preserved original deadline | Other work can cancel/replace arm | Much clearer than prior round; timer can expire while reading help. |
| Terminal result | Dismiss latest outcome after higher surfaces | Ordinary composer/action behavior | F1 may say “Now running … COMPLETE” | `/save` and `/export` visible | Clear on most normal completions; human/stop bar gap is material. |
| Too-small terminal | Resize guidance; draft/activity retained | No hidden submit path asserted | Ctrl+C explicitly exits; full help not rendered | Not an interactive editor | Observed 80×23 recovery from xterm status-row mismatch; resize restores app. |

## Visual polish and reference comparison

Desktop artifacts:

- [Dark Kitty newline capture](/tmp/squad-ux-round3/kitty-newline.png): tidy borders and distinct input focus, but only the last draft line visible.
- [Dark Kitty Rank](/tmp/squad-ux-round3/kitty-rank.png): readable report, stable bottom outcome/action strip; excessive numeric precision and hard-cut summary.
- [True-color Kitty](/tmp/squad-ux-round3/kitty-truecolor.png): separate direct launch preserving COLORTERM; RGB output confirmed in [ANSI capture](/tmp/squad-ux-round3/kitty-truecolor.ansi). Geometry and text remained aligned.
- [Corrected xterm comparison](/tmp/squad-ux-round3/xterm-comparison-corrected.png): Squad, lazygit filtered local help, and helix command completion side by side. Squad's pale member4 label and gold divider fade into white. The earlier comparison screenshot had a 23-row app and is not used to judge normal layout.
- [NO_COLOR xterm](/tmp/squad-ux-round3/xterm-no-color.png): monochrome text and borders are readable; the capture contains help, while [normal no-color completion](/tmp/squad-ux-round3/no-color/no-color-complete.txt) confirms the completed Forecast and actions. NO_COLOR must be passed into the sanitized child, not just outside the fixture launcher.

Wrapping generally preserves evidence and paths. Negotiate/Forecast tables remain legible at 80 columns; narrow rosters collapse metrics and show scroll indicators rather than overwriting the transcript. Spinners and streaming markers appeared during delayed work; there was no obvious flicker in these observations. Effects were off, so this does not certify full animation quality. The screen is still busier than the references: duplicated roster identities, repeated status/action lines, numeric scores, and lower-priority help furniture consume space.

| Convention | lazygit observed | helix observed | Squad assessment |
|---|---|---|---|
| Context discovery | `?` opens Local keybindings for focused panel | Space reveals concrete next keys | F1 works and full-text search is improved; routine accounting still steals the task context. |
| Search/action bridge | Typing `stash` shows two actions with explanation and Execute/Cancel footer | `:open` lists commands/aliases and a description before execution | Squad now inserts safe examples, which is useful, but does not provide one unified searchable action surface. |
| Progressive disclosure | Filtered local list and selected explanation | Prefix menu exposes relevant operations | Squad globals are now optional; compact help still fronts generic text and index before the pending answer. |
| Mode/focus confidence | Focused panel and action destination remain apparent | NOR/pending-command state explicit | INPUT/TRANSCRIPT is explicit, but Quote does not move to the destination the task implies. |
| Escape | Visible menu/filter dismisses safely | Prefix/command prompt cancels to normal | Squad now dismisses its panels safely; notice/stop/outcome layers are more complicated, though current hints help. |
| Visual restraint | Strong panel boundaries and local actions on default light xterm | Deliberate theme and clear command area | Dark Squad is organized; light-terminal colors and dense lower strips need work. |
| Preservation and explanation | Operation-specific feedback and stable navigation | Command completion explains before acting | Squad's provider-specific recovery, per-reply provenance and explicit retained-reserve explanation are strengths for this multi-provider domain. They are useful domain features, not proof of better general ergonomics. |
| Safe onboarding | Local actionable help | Which-key plus command description | Squad's insertable, unsent mode examples and pinned Save/Export are now particularly good teaching affordances. |

No claim that Squad outperforms these editors/tools in their own domains. A btop-style light/dark density benchmark was not run; no live k9s cluster was available.

## Long-session behavior

The compact room accumulated **18 completed contests and 62 ordinary user/reply events** in addition to contest material. On reopening, Squad reported **63 messages**; its display count and the ordinary-event query count have different scopes. The session had zero failed work after the successful sweep.

- Search found `long room question` across the retained transcript, with matching navigation and unchanged draft. PgUp/PgDn remained responsive; a 40-key burst plus a deliberate 250 ms observation pause completed in about 254 ms. This is an input-response spot check, not per-frame latency instrumentation.
- A further paging burst was sampled with `top`. Idle samples were 0–1% CPU. Later scrolling samples were around 1%; inspect the full [top-scrolling.txt](/tmp/squad-ux-round3/compact/top-scrolling.txt) rather than treating the first cumulative top sample as instantaneous. RSS was about 155 MiB, changing only slightly across the short paging check. This debug-build observation does not establish a memory-leak bound.
- Outcome from PRD was visible after its ordinary finish; sending new chat retired it. It did not remain as stale recovery under the new replies. Search and F7 pause follow; End resumes it.
- Quit/resume restored room history, counters and latest ordinary replies in about one second. [long-resume.txt](/tmp/squad-ux-round3/compact/long-resume.txt) contains the restored header. No stale provider banner reappeared.
- This was a minutes-long, small synthetic-answer room, not hours of twelve-model streaming or megabytes of realistic reports. No sustained-performance claim beyond this workload.

## Top ten fixes to gain at least one point

These should move a strict rerun toward 8/10 **if the resulting behavior is verified**, rather than merely implemented.

1. Restore pinned terminal outcomes after `/answer`, `/continue`, human-review PRD and `/stop`, live and resumed.
2. Give healthy mode progress priority over ordinary pending-accounting/error help; stop calling completed work “Now running.”
3. Move focus into the composer after Quote, and make panel key routing agree with the displayed focus label.
4. Provide a readable light-terminal palette and strong non-color focus/status cues.
5. Show only eligible reply actions, and teach the exact route from a failure to its retry target.
6. Put the actual human question/answer/continue actions first in compact help; add content-position feedback and simplify topic-reader navigation.
7. Offer an expanded multiline composer with enough surrounding lines to review structured commands.
8. Save answer-first reports with provenance/history afterward; render partial evidence clearly and preserve owning-topic filenames.
9. Replace fixed-length report-fragment outcome summaries with width-aware, mode-owned summaries and ellipses.
10. Document Ctrl+R and redraw/suspend conventions; make mouse click focus predictable or explicitly teach the keyboard-only contract.

## What a 9 would require

All demonstrated defects above must be closed, plus the remaining confidence work. This is the full list supported by this audit; unobserved platforms are validation gaps, not invented product defects.

- One authoritative lifecycle presentation for every mode and every outcome: running, human-waiting, complete, complete-with-open-items, failed, stopped, cancelled and unjudged. No residual active/help state after terminal results.
- Accurate help at every visible surface and mode phase, including ordinary accounting versus actual accounting uncertainty, usable answer examples, stop behavior, and clear off-screen content indicators.
- Every advertised action backed by a reachable eligible target; no trial-and-error discovery of retry versus regenerate versus whole-contest rerun. New retries must remain single-use under rapid input, stop, clear and reconnect.
- Predictable task focus: quoting, inserted examples, export destinations, search, panels and returning to the composer. Typed prose must never accidentally become transcript commands after a compose-like action.
- Clear result identity before saving, correct partial source selection, clean shareable artifacts, sensible names, editable/collision-safe destinations and durable session discovery/resume.
- A discoverable action/search surface comparable to local help in lazygit or helix's command/prefix help, without forcing users through a large topic index for each small task.
- Legible light/dark/no-color/ANSI16/256/true-color palettes, stable focus and severity independent of color, width-aware truncation, restrained numeric precision and readable compact tables.
- A composer that makes multiline structure, history boundaries, selection and newline/submit behavior obvious across supported keyboard protocols.
- Measured release-build responsiveness and bounded memory during hours of twelve-way streaming, fifty-plus substantial messages, repeated large contests, paging/search, resize and resume. Current spot checks are encouraging but insufficient.
- Verified native macOS and Windows modifier/resize/clipboard behavior, actual host copy/paste delivery, and screen-reader navigation/announcements. The release should publish the supported matrix and known limitations.
- Re-run the same offline failure/human journeys, including pre-token and partial failures, under these terminal configurations; add an authorized live-provider check only for behavior the fixture cannot reproduce. No paid call is required for the demonstrated fixes.

## Tools needed next round and what remains unverified

The Linux fixture, tmux, Kitty, xterm, asciinema, reference TUIs, ffmpeg and Python/Pillow were sufficient for the demonstrated findings. No additional Linux software is required to reproduce them. Preserve the captures or rerun them before temporary-directory cleanup.

| Need / concrete setup | What it would verify |
|---|---|
| **Interactive macOS access**, no provider key needed. `brew install rust tmux asciinema helix lazygit k9s`; `brew install --cask kitty`; build CLI/provider and use loopback fixture | Native Terminal.app and Kitty keys, resize/restore, clipboard delivery. Access is missing this round, not a reason to postpone Linux fixes. |
| **Actual screen-reader listener and accessible desktop/audio session.** `sudo apt-get install orca gnome-terminal speech-dispatcher` | Reading order, focus announcements, help/report traversal, progress/error verbosity. No screen-reader claim this round. |
| **Controlled clipboard test session.** `sudo apt-get install xclip` on Linux; use macOS `pbpaste` on the authorized Mac | Verify a deliberately copied fixture string arrives in the host clipboard, without inspecting a user's preexisting clipboard. Only copy initiation was reached here. |
| **Native Windows Terminal access**, if Windows is supported. `winget install Microsoft.WindowsTerminal Rustlang.Rustup` | Native key/paste/resize behavior; Linux/X11 input does not certify it. |
| **Release performance capture**, optional profiler: `cargo install samply` on a suitable review host; build with `cargo build --release -p squad-cli --bin squad --example mock_openrouter` | Sustained twelve-stream CPU, render/input latency, large-report search and long-run memory. Existing `top` is sufficient for baseline samples; profiler is for diagnosis if a problem appears. |
| **Fixture capability passthrough**, a small launcher improvement rather than new software: explicit safe options for COLORTERM/NO_COLOR/terminal selection | Repeat true-color and monochrome checks without recreating the sanitized wrapper. Outer environment settings are currently intentionally discarded. |

Not verified: macOS, Windows, physical-keyboard modifier delivery beyond X11-generated Kitty events, actual system clipboard contents, screen-reader usability, live-provider repaired authentication/retry or pricing, every startup error class, hour-long accounting timeout exhaustion, full animation/effects behavior, all transient internal phases, and hours-long heavy sessions. No model-answer-quality claim. k9s did not have a live cluster and btop was not a side-by-side comparator.

## Verification and cleanup

Report-only change; no product code, tests or configuration edited. Real TUI evidence and read-only database checks supplied the behavioral verification; `git diff --check` supplies document hygiene. Closed all 51 review-owned tmux/app/reference/desktop/provider sessions; no review Squad/provider process or desktop window remained. The requested `cargo clean` completed after evidence collection, removing 5,074 files (6.5 GiB). This report is committed and pushed on `ux/round-3-review`.
