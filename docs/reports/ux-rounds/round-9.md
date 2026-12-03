# UX round 9 — independent terminal review

**Overall: 7.2/10** (equal-weight mean, 65/90). The guided workflow is usable and recovery is generally clear. Result reading and theme portability keep the experience below the finished quality of the reference apps.

Reviewed application commit: **`03885b3ea905879b390faa1fba4a21f9ec32167e`**, on `docs/ux-round-9`, from the matching `origin/integration/v0.9.0-rc1` base. Review date: 2026-12-02, America/Chicago; UTC capture/result timestamps extend into December 3. No application code was changed. Prior round reports, the changelog and commit messages were not read before the scores were fixed.

## Scores

| Area | /10 | Justification |
|---|---:|---|
| First-run clarity | 8 | One-key setup explains free/paid use, masks pasted input and makes paid scanning explicit. |
| In-app help | 7 | Most help is local and gives exact next actions; healthy Patch work opens an error/recovery topic. |
| No dead ends | 8 | All ordinary modes reached readers; the free Enter-only chain finishes, while no-model recovery breaks the Enter default. |
| Failure recovery | 8 | Network/format retry, cancellation, resume and budget refusal keep understandable recovery routes. |
| Visual polish against the references | 7 | Clear focus and guided choices compete well; light-profile inheritance and unfinished readers fall short. |
| Keyboard consistency | 7 | Enter/Esc/F1 are mostly dependable; empty key-field q and the empty model picker are exceptions. |
| Readability of results and saved files | 6 | Useful summaries survive, but opaque IDs, literal HTML, weak tables and blank overscroll impede reading. |
| Speed for a repeat user | 8 | Direct keys, expert mode and the palette are quick; measured cursor/scroll acknowledgements are about 10–13 ms. |
| Accessibility and plain mode | 6 | NO_COLOR and resize recovery work; light bold colors and the absence of interactive plain menus limit access. |

## Method and evidence

> Integration retention: the original evidence branch holds the full archive. This checkout retains the report-cited captures and companion text/ANSI plus provenance and coverage records; see [retention details](round-9-evidence/retention.json).

Built the release app and mock provider with `review-state`, `CARGO_TARGET_DIR="$HOME/squad-targets/review9"` and `CARGO_BUILD_JOBS=8`. Used `docs/review-kit/`, the full `scripts/review-kit/v2/run-all.sh` suite, and supplemental state-aware keyboard journeys against the real app. Provider endpoints and credentials were synthetic fixtures; the app used private HOME/data/settings and an explicit environment-file path. No user key or `.env` was read or retained. Pasting used bracketed paste; native output was captured in Terminal.app with Menlo 12.

The original review archive contains **3,960 native PNGs**, including **3,958 numbered frames paired with text and ANSI**. See the [journey index](round-9-evidence/index.md), [complete screen matrix](round-9-evidence/coverage.md), [machine-readable coverage](round-9-evidence/coverage.csv), [binary/source manifest](round-9-evidence/manifest.json), [artifact audit](round-9-evidence/audit.json) and [capture notes](round-9-evidence/capture-notes.json). Physical saved Markdown artifacts are included beside the relevant journeys. No raster substitute is used.

The main kit completed 178 cases: 177 passed initially; one native window-attachment error passed on repeat. There were no failed application assertions in those executions. “Pass” is not a design score: for example, the kit records q exiting the key field without asserting that this is desirable. The 76 ordinary mode/size/theme combinations all reached finished results and saved-file readers after five evidence repeats. Those five initial journeys completed in the room rather than the expected menu while a literal-? text-entry probe was active; repeats used F1 during work and the isolated ? key matrix. Four extra startup-offline probes expected a TUI but correctly encountered exit 5; separate native CLI/history captures and healthy restarts cover those outcomes.

Early parallel capture attempts exposed Terminal redraw/ownership races. Final evidence serializes native foreground/capture operations and allows 300 ms for redraw. PNG and PTY timestamps bound separate captures; they are not claimed to be atomic. The original suite records remain available, including its failed capture and successful repeat.

Both Squad `dark` and `light` were exercised at 80×24 and 120×36. The main Light matrix changes Terminal normal foreground/background while retaining its inherited bold color, exposing the light-heading issue. The unchanged dark Terminal profile is retained under `light-on-dark`; `full-light-profile` additionally sets bold/cursor colors and rechecks Forge at both sizes. A fully configured light profile restores heading legibility; the separate HTML/ID issues remain. This is a terminal-color dependency finding, not a claim that every light profile fails.

The visual bar was the supplied [lazygit](reference-tuis/lazygit/80x24-main.png), [gitui](reference-tuis/gitui/80x24-menu.png) and [k9s](reference-tuis/k9s/80x24-help.png) captures: clear focus, useful content, readable boundaries and discoverable local keys. This was a qualitative comparison, not a pixel/font-matched benchmark.

## Findings, ranked

P1 blocks comprehension of a core result; P2 is a recoverable usability, accessibility or consistency defect; P3 is polish/disclosure. No crash or credential exposure was observed in the ordinary journeys.

| Rank | Severity | Screen | Capture / text | What is wrong | Suggested fix |
|---:|---|---|---|---|---|
| 1 | P1 | Probe result / saved file | [PNG](round-9-evidence/final-modes/80x24-light-matched/probe/012-saved-file-reader.png) / [text](round-9-evidence/final-modes/80x24-light-matched/probe/012-saved-file-reader.txt) | Remaining possibilities and dropped checks are identified by opaque hashes, without usable hypothesis/check names in the saved report. The reader cannot tell what those possibilities are. | Show meaningful hypothesis and check titles in the tree; keep identifiers in optional provenance. |
| 2 | P2 | Light theme / native Terminal profile | [PNG](round-9-evidence/final-modes/80x24-light-matched/forge/012-saved-file-reader.png) / [text](round-9-evidence/final-modes/80x24-light-matched/forge/012-saved-file-reader.txt); [PNG](round-9-evidence/full-light-profile/80x24-light-matched/forge/012-saved-file-reader.png) / [text](round-9-evidence/full-light-profile/80x24-light-matched/forge/012-saved-file-reader.txt) | Light depends on Terminal normal and bold colors. On the inherited dark profile body text is faint; changing only foreground/background leaves white reader headings on a pale background. Setting bold text dark resolves those headings. | Give Light an explicit readable foreground/background for every style, including bold, or explain the required Terminal profile when selecting it. |
| 3 | P2 | Tournament saved-file reader: end of file | [PNG](round-9-evidence/final-extras/80x24-dark/member-429-reader/012-reader-page.png) / [text](round-9-evidence/final-extras/80x24-dark/member-429-reader/012-reader-page.txt) | Page Down reaches a completely blank body with only the footer. Both rate-limited and malformed-member reports reach scroll 80 and show blank pages; the saved files have no trailing empty lines. | Clamp to the last rendered page and show an end/progress indicator. Keep the last useful lines visible. |
| 4 | P2 | Healthy Patch work: F1 help | [PNG](round-9-evidence/advanced-help/80x24-dark/patch-help/018-patch-running.png) / [text](round-9-evidence/advanced-help/80x24-dark/patch-help/018-patch-running.txt); [PNG](round-9-evidence/advanced-help/80x24-dark/patch-help/019-patch-running-help-f1.png) / [text](round-9-evidence/advanced-help/80x24-dark/patch-help/019-patch-running-help-f1.txt) | The screen says one reply is in progress, but F1 opens “Errors and recovery” and tells the user to read a diagnostic/retry failed replies. This is not the current healthy Patch task. | Use a Patch-in-progress topic: what is being fixed, wait/stop behavior, and what happens after the reply. |
| 5 | P2 | Saved-file readers: Forge / Grill / Trace / tournament appendices | [PNG](round-9-evidence/final-modes/80x24-dark/grill/014-saved-file-reader.png) / [text](round-9-evidence/final-modes/80x24-dark/grill/014-saved-file-reader.txt) | Literal `<details>`/`<summary>` tags, contest/work UUIDs and diagnostic implementation details spill into normal reading. The intended evidence appendix is not collapsed in this reader. | Render an actual Evidence section or omit HTML wrappers; keep internal diagnostics behind a labelled detail view. |
| 6 | P2 | Setup: empty key field | [PNG](round-9-evidence/final-extras/80x24-dark/setup-q/001-empty-key.png) / [text](round-9-evidence/final-extras/80x24-dark/setup-q/001-empty-key.txt); [exit receipt](round-9-evidence/final-extras/80x24-dark/setup-q/review.json) | Typing q in the empty credential field exits the app. The field advertises pasting and the footer advertises Esc quit choices; q is an unlabelled exit instead of a normal letter. Reproduced in all four layouts/themes. | Treat q as text in the credential field; keep the labelled Esc/Ctrl+C exit routes. |
| 7 | P2 | Setup: no models answered | [PNG](round-9-evidence/empty-picker/80x24-dark/no-models-help-recovery/003-no-models.png) / [text](round-9-evidence/empty-picker/80x24-dark/no-models-help-recovery/003-no-models.txt); [PNG](round-9-evidence/empty-picker/80x24-dark/no-models-help-recovery/008-enter-with-no-default.png) / [text](round-9-evidence/empty-picker/80x24-dark/no-models-help-recovery/008-enter-with-no-default.txt) | No recovery option is preselected. Enter says there is nothing to save instead of taking a useful next step. The labelled r route does recover when the fixture becomes healthy, so this is a default-action inconsistency, not a missing retry implementation. | Offer preselected Retry / Change key / Back choices; let Enter activate the selected recovery action. |
| 8 | P2 | Explicit plain mode / TERM=dumb output | [PNG](round-9-evidence/final-special/80x24-dark/explicit-plain/001-plain-output.png) / [text](round-9-evidence/final-special/80x24-dark/explicit-plain/001-plain-output.txt) | An actual interactive Terminal requesting plain mode is told it “needs an interactive terminal” and to open one. Only the last sentence explains that plain interactive menus are unavailable. Example commands wrap inside “question” and “PRD” at 80 columns. | Start with the actual limitation, then give word-wrapped, copyable headless examples. Do not suggest opening the same terminal again as the fix. |
| 9 | P3 | Tournament after one member fails | [PNG](round-9-evidence/final-extras/80x24-dark/member-429-reader/008-result-reader.png) / [text](round-9-evidence/final-extras/80x24-dark/member-429-reader/008-result-reader.txt); [PNG](round-9-evidence/final-extras/80x24-dark/member-429-reader/009-reader-page.png) / [text](round-9-evidence/final-extras/80x24-dark/member-429-reader/009-reader-page.txt) | The champion headline and final placements do not say that one entrant forfeited. That fact is disclosed later in the appendix. The tournament completed, but reduced participation is easy to miss. | Add a brief “one entrant unavailable/forfeited” notice to the result summary and link its diagnostic. |
| 10 | P3 | Reader prose and numeric tables | [PNG](round-9-evidence/final-modes/80x24-light-matched/bass_ackwards_prd/012-saved-file-reader.png) / [text](round-9-evidence/final-modes/80x24-light-matched/bass_ackwards_prd/012-saved-file-reader.txt); [PNG](round-9-evidence/final-modes/80x24-light-matched/rank/012-saved-file-reader.png) / [text](round-9-evidence/final-modes/80x24-light-matched/rank/012-saved-file-reader.txt) | Wrapped prose can leave punctuation alone on a line; table pipes do not align columns, and Rank displays nine-decimal scores including near-zero noise. This looks less finished than the reference apps. | Wrap complete prose spans, align tables and round displayed metrics; retain full precision in exports if needed. |

## Workflow, recovery and accessibility observations

The free-roster guided chain reached Tournament → Blow it up → Patch → Negative Nancy → PRD → saved PRD reader using only Enter after the brief, including each offered admission. Each layout/theme has a `chain-proof.json` showing Enter-only dispatches through leaving the reader and a nonempty saved PRD. Help checks after that boundary were separate. Healthy Patch admission/running/result/reader help was also driven separately, so the Enter-only journey was not silently replaced by shortcuts.

The paid roster used 8,192-context members and priced metadata. Admission refused the initial Tournament with an explicit conservative context explanation; no generation was represented as completed. Enter followed the offered model-change repair into an empty replacement-model scan. The fixture offered no viable replacement and the chain could not proceed. This is documented as unreached coverage below; a catalog-fixture limitation is not evidence that a valid replacement model would fail. The no-models screen’s missing Enter default was independently reproduced and its r-based recovery succeeded.

Rate-limited members show a retry countdown and peers continue. Invalid-member output produces a forfeit rather than raw JSON. Whole-contest malformed-output retry, credential repair, save repair, cost confirmation, cancellation, quit/resume and terminal restoration were exercised by the kit; the required budget/context/network/cancel cases were additionally driven in every size/theme. Network loss retains a recoverable result/draft; restoring the fixture and explicitly retrying completes. Fresh startup without a usable cached catalog exits 5 with a connection explanation and retry/doctor commands; restarting against the healthy fixture opens the room.

NO_COLOR retains textual selection cues without color SGR. Emoji, wide and RTL text were pasted and captured, as were a long unbroken line and literal Markdown/JSON input. No crash or obvious cell overwrite was observed; this does not certify linguistic bidi behavior or screen-reader announcements. The 28×9 guard explains the minimum size and exit key, and resizing restores a working Enter path. TERM=dumb and explicit plain mode return headless alternatives; interactive plain menus are explicitly unavailable. Input text containing Markdown/JSON was treated as literal input, not mistaken for a generated-result spill.

The real 65,536-byte session resumed and scrolled at both sizes. Cursor acknowledgements (n=20 each) had median/max 12.27/13.27 ms at 80×24 and 10.34/13.17 ms at 120×36. Body-scroll acknowledgements (n=10 each) were 12.58/13.78 and 10.82/13.69 ms respectively. These measure tmux dispatch to observed cursor/body state, not physical key-to-pixel latency. All twelve recorded terminal-restoration checks passed. No material restoration issue remains in the exercised paths.

## Coverage

**R = reached and captured, not a UX pass.** Every R below resolves to individual PNG/text/ANSI frames in the [complete matrix](round-9-evidence/coverage.md) and journey index. Light means the documented foreground/background stress configuration; the complete bold-color profile check is separate.

| Screen | 80×24 dark | 80×24 light | 120×36 dark | 120×36 light |
|---|---|---|---|---|
| Tournament · Start | R | R | R | R |
| Tournament · Menu | R | R | R | R |
| Tournament · Input | R | R | R | R |
| Tournament · Participants | R | R | R | R |
| Tournament · Running | R | R | R | R |
| Tournament · Finished result | R | R | R | R |
| Tournament · Saved-file reader | R | R | R | R |
| Forge · Start | R | R | R | R |
| Forge · Menu | R | R | R | R |
| Forge · Input | R | R | R | R |
| Forge · Participants | R | R | R | R |
| Forge · Running | R | R | R | R |
| Forge · Finished result | R | R | R | R |
| Forge · Saved-file reader | R | R | R | R |
| Debate · Start | R | R | R | R |
| Debate · Menu | R | R | R | R |
| Debate · Input | R | R | R | R |
| Debate · Participants | R | R | R | R |
| Debate · Running | R | R | R | R |
| Debate · Finished result | R | R | R | R |
| Debate · Saved-file reader | R | R | R | R |
| Decide · Start | R | R | R | R |
| Decide · Menu | R | R | R | R |
| Decide · Input | R | R | R | R |
| Decide · Participants | R | R | R | R |
| Decide · Running | R | R | R | R |
| Decide · Finished result | R | R | R | R |
| Decide · Saved-file reader | R | R | R | R |
| Forecast · Start | R | R | R | R |
| Forecast · Menu | R | R | R | R |
| Forecast · Input | R | R | R | R |
| Forecast · Participants | R | R | R | R |
| Forecast · Running | R | R | R | R |
| Forecast · Finished result | R | R | R | R |
| Forecast · Saved-file reader | R | R | R | R |
| Write requirements backward · Start | R | R | R | R |
| Write requirements backward · Menu | R | R | R | R |
| Write requirements backward · Input | R | R | R | R |
| Write requirements backward · Participants | R | R | R | R |
| Write requirements backward · Running | R | R | R | R |
| Write requirements backward · Finished result | R | R | R | R |
| Write requirements backward · Saved-file reader | R | R | R | R |
| Negotiate · Start | R | R | R | R |
| Negotiate · Menu | R | R | R | R |
| Negotiate · Input | R | R | R | R |
| Negotiate · Participants | R | R | R | R |
| Negotiate · Running | R | R | R | R |
| Negotiate · Finished result | R | R | R | R |
| Negotiate · Saved-file reader | R | R | R | R |
| Rank · Start | R | R | R | R |
| Rank · Menu | R | R | R | R |
| Rank · Input | R | R | R | R |
| Rank · Participants | R | R | R | R |
| Rank · Running | R | R | R | R |
| Rank · Finished result | R | R | R | R |
| Rank · Saved-file reader | R | R | R | R |
| Survey · Start | R | R | R | R |
| Survey · Menu | R | R | R | R |
| Survey · Input | R | R | R | R |
| Survey · Participants | R | R | R | R |
| Survey · Running | R | R | R | R |
| Survey · Finished result | R | R | R | R |
| Survey · Saved-file reader | R | R | R | R |
| Census · Start | R | R | R | R |
| Census · Menu | R | R | R | R |
| Census · Input | R | R | R | R |
| Census · Participants | R | R | R | R |
| Census · Running | R | R | R | R |
| Census · Finished result | R | R | R | R |
| Census · Saved-file reader | R | R | R | R |
| Blow it up · Start | R | R | R | R |
| Blow it up · Menu | R | R | R | R |
| Blow it up · Input | R | R | R | R |
| Blow it up · Participants | R | R | R | R |
| Blow it up · Running | R | R | R | R |
| Blow it up · Finished result | R | R | R | R |
| Blow it up · Saved-file reader | R | R | R | R |
| Negative Nancy · Start | R | R | R | R |
| Negative Nancy · Menu | R | R | R | R |
| Negative Nancy · Input | R | R | R | R |
| Negative Nancy · Participants | R | R | R | R |
| Negative Nancy · Running | R | R | R | R |
| Negative Nancy · Finished result | R | R | R | R |
| Negative Nancy · Saved-file reader | R | R | R | R |
| Grill · Start | R | R | R | R |
| Grill · Menu | R | R | R | R |
| Grill · Input | R | R | R | R |
| Grill · Participants | R | R | R | R |
| Grill · Running | R | R | R | R |
| Grill · Finished result | R | R | R | R |
| Grill · Saved-file reader | R | R | R | R |
| Debug · Start | R | R | R | R |
| Debug · Menu | R | R | R | R |
| Debug · Input | R | R | R | R |
| Debug · Participants | R | R | R | R |
| Debug · Running | R | R | R | R |
| Debug · Finished result | R | R | R | R |
| Debug · Saved-file reader | R | R | R | R |
| Trace · Start | R | R | R | R |
| Trace · Menu | R | R | R | R |
| Trace · Input | R | R | R | R |
| Trace · Participants | R | R | R | R |
| Trace · Running | R | R | R | R |
| Trace · Finished result | R | R | R | R |
| Trace · Saved-file reader | R | R | R | R |
| Probe · Start | R | R | R | R |
| Probe · Menu | R | R | R | R |
| Probe · Input | R | R | R | R |
| Probe · Participants | R | R | R | R |
| Probe · Running | R | R | R | R |
| Probe · Finished result | R | R | R | R |
| Probe · Saved-file reader | R | R | R | R |
| Crosscheck · Start | R | R | R | R |
| Crosscheck · Menu | R | R | R | R |
| Crosscheck · Input | R | R | R | R |
| Crosscheck · Participants | R | R | R | R |
| Crosscheck · Running | R | R | R | R |
| Crosscheck · Finished result | R | R | R | R |
| Crosscheck · Saved-file reader | R | R | R | R |
| Readback · Start | R | R | R | R |
| Readback · Menu | R | R | R | R |
| Readback · Input | R | R | R | R |
| Readback · Participants | R | R | R | R |
| Readback · Running | R | R | R | R |
| Readback · Finished result | R | R | R | R |
| Readback · Saved-file reader | R | R | R | R |
| Tune · Start | R | R | R | R |
| Tune · Menu | R | R | R | R |
| Tune · Input | R | R | R | R |
| Tune · Participants | R | R | R | R |
| Tune · Running | R | R | R | R |
| Tune · Finished result | R | R | R | R |
| Tune · Saved-file reader | R | R | R | R |

F1 was opened at every mode’s menu, input, participants, running, result and reader surface; these 114 mode-help screens are individually linked in the complete matrix. Root, help itself, palette, theme, setup key/consent/picker, failure and reader keys also have the isolated q/Esc/Ctrl+C/?/F1 matrix at both sizes. In text fields ? is a normal character; F1 is the help route. Additional local help captures cover cost approval, setup quit, unsent-draft quit, no-models recovery, human review, Patch and the post-chain menu-style prompt.

| Additional screen / condition | 80×24 dark | 80×24 light | 120×36 dark | 120×36 light |
|---|---|---|---|---|
| First run: no key | R | R | R | R |
| Empty-key validation | R | R | R | R |
| Pasted key, masked | R | R | R | R |
| Pasted key with F1 help | R | R | R | R |
| Free model picker | R | R | R | R |
| Paid scan consent | R | R | R | R |
| Paid model picker | R | R | R | R |
| Setup quit choices | R | R | R | R |
| Setup quit help | R | R | R | R |
| No models answered | R | R | R | R |
| No-models help | R | R | R | R |
| No-models retry recovered | R | R | R | R |
| Unsent-draft quit confirmation | R | R | R | R |
| Unsent-draft quit help | R | R | R | R |
| Cost confirmation | R | R | R | R |
| Cost confirmation help | R | R | R | R |
| Patch admission | R | R | R | R |
| Patch admission help | R | R | R | R |
| Patch running | R | R | R | R |
| Patch running help | R | R | R | R |
| Patch result | R | R | R | R |
| Patch result help | R | R | R | R |
| Patch saved-file reader | R | R | R | R |
| Patch reader help | R | R | R | R |
| Free Enter-only chain: PRD reader | R | R | R | R |
| After-chain menu-style help | R | R | R | R |
| Paid small-context refusal | R | R | R | R |
| Paid small-context model repair | R | R | R | R |
| Member rate-limit backoff | R | R | R | R |
| Malformed member: finished outcome | R | R | R | R |
| Context too large | R | R | R | R |
| Daily budget reached | R | R | R | R |
| Network loss during work | R | R | R | R |
| Quit and resume failed work | R | R | R | R |
| Network retry recovered | R | R | R | R |
| No network at fresh startup: CLI exit | R | R | R | R |
| Fresh startup restored | R | R | R | R |
| User cancel mid-run | R | R | R | R |
| Hostile long-line / Markdown / JSON input | R | R | R | R |
| Emoji, wide and RTL input | R | R | R | R |
| NO_COLOR | R | R | R | R |
| TERM=dumb | R | R | R | R |
| Explicit plain mode | R | R | R | R |
| Tiny 28×9 warning | R | R | R | R |
| Resize restores forward navigation | R | R | R | R |
| Expert menu | R | R | R | R |
| Command palette | R | R | R | R |
| Theme picker help | R | R | R | R |
| Debug human observation | R | R | R | R |
| Debug observation help | R | R | R | R |
| Readback human choices | R | R | R | R |
| Readback choices help | R | R | R | R |
| Debate participant picker | R | R | R | R |
| Debate participant help | R | R | R | R |
| Grill leader picker | R | R | R | R |
| Grill leader help | R | R | R | R |

### Screens not reached / unavailable

| Condition | Unreached screens | Sizes / themes | Reason |
|---|---|---|---|
| Paid small-context Enter-only chain | Tournament running and finished result; admission/running/result decisions for Blow it up, Patch, Negative Nancy and PRD; final saved PRD reader | All four | Safe refusal before generation, followed by an empty replacement-model fixture catalog. The same screens were reached with a fitting roster or independently. |
| Fresh startup offline with no usable catalog cache | Fullscreen start/menu/room | All four | App exits 5 before opening the UI. Native CLI viewport/history and successful restored startup are captured instead. |
| TERM=dumb / explicit plain | Fullscreen and interactive plain menus | All four | Fullscreen is deliberately avoided; plain interactive menus are not implemented. Headless alternatives were captured. |
| Below 80×24 | Help and ordinary app screens while undersized | All four, reduced to 28×9 | Minimum-size guard replaces the UI. Resize recovery and subsequent help/Enter were reached. |
| Cancellation before an answer / total network failure | Saved partial-result reader | Exercised failure cases | The app correctly offers no reader when no result exists; recovery choices and retry were captured. |

No ordinary mode screen remains unreached after the recorded repeats. There was no unimplemented kit scenario silently skipped.

## What would improve this review

- A funded paid/small-context fixture with a valid replacement-model catalog would let the repair continue beyond the empty scan and establish whether a compatible paid chain completes. The current strict-Enter chain is honestly stopped at its context refusal.
- Human VoiceOver tasks and fluent RTL reading would test announcements, focus, copy/paste and linguistic direction that screenshots/PTY captures cannot certify. OS clipboard Cmd+V was not separately assessed; bracketed paste was.
- The native kit should serialize window operations, wait for visible redraw and record bold/cursor colors after profile changes. Exact 120×36 native reference captures using the same font/profile would improve the polish comparison.
- Physical key-to-pixel measurement would improve latency claims. Existing Screen Recording and Automation access were sufficient; no additional permission was needed.

The dedicated review target directory was removed ([receipt](round-9-evidence/cleanup.json)). Recorded owned Terminal windows are closed ([audit](round-9-evidence/window-audit.json)). No pre-existing service was stopped. The artifact audit found no retained credential value and no missing text/ANSI partner for a numbered native PNG.
