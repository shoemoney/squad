# Beta help lane: round-seven review

Baseline: `origin/docs/ux-round-7:docs/reports/ux-rounds/round-7.md`, findings 2–3, K2–K4 and every Help audit row. Its review inspected `d1deb972`. This lane merged released `origin/main` (`0fb2f5cb`) in `e6a0f745` before new work.

Previous pass endpoint: 717 sites / 683 contracts; one known theme gap. Its last merged gate was 2,928 passed / 3 failed / 14 ignored; both picker failures were subsequently repaired in focused tests. That metric did not enforce each guided input's own mode topic; this pass adds that missing contract.

W/K/N/O means what the screen is, what its visible keys do, what happens next, and how to get out. Content and originating-state preservation are owned here. Quit/cancel/back bindings, general dispatch and focus styling belong to the keys lane; layout, truncation, ordering and colors belong to the layout lane.

| Audited state | Answer now | Runtime evidence / integration status |
|---|---|---|
| debate material input | Debate; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| grill material input | Grill; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| tournament material input | Tournament; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| census material input | Census; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| crosscheck material input | Crosscheck; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| survey material input | Survey; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| probe material input | Probe; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| forge material input | Forge; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| forecast material input | Forecast; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| decide material input | Decide; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| negotiate material input | Negotiate; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| blow_it_up material input | BlowItUp; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| negative_nancy material input | NegativeNancy; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| readback material input | Readback; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| debug material input | Debugging; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| trace material input | Trace; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| rank material input | Rank; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| tune material input | Tune; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| bass_ackwards_prd material input | BassAckwardsPrd; format, participants next, repair and exit lead | Real F1 contract retains mode, material, caret and menu index; 80×24 capture |
| Root menu | GuidedStart; labelled choices and return | Existing guided preservation contract |
| Composer / expert composer | Composer; editor keys and insertion | Existing editor/draft contracts |
| Participants | GuidedParticipants; current mode, roster, typed selection and Everyone default | Existing guided preservation contract plus live notice |
| Theme picker | ThemePicker; keeps preview on opening | Content and overlay order fixed; close dispatch awaits keys integration |
| F7 status details | StatusDetails; current status, scrolling, return | New real F1 status/scroll contract |
| F8 model details | Participants; focused readiness, price and cause | Existing model/detail contracts |
| Command palette | Palette; live query, selected action, runs/inserts and unavailability | Overlay order and live content fixed; F1 dispatch awaits keys integration |
| Search | Search; scope and navigation | Existing search contracts |
| Sessions | Sessions; switching and retained drafts | Existing session contracts |
| Key entry | WizardKey using shared read-only HelpState | Existing physical PTY help/return checks |
| Scan consent | ScanConsent using shared read-only HelpState | New physical PTY index/globals/search/open/return check; no scan approved |
| Setup roster | ModelPicker using shared read-only HelpState | Existing physical PTY help/selection checks |
| 401 result | ResultMenu; fix rejected key first | New failure-first and same-choice return contract |
| 429 result | ResultMenu; wait for provider retry time, retry/change model | New failure-first and same-choice return contract |
| 504 result | ResultMenu; retry later/change model | New failure-first and same-choice return contract |
| Context refusal | ResultMenu; smaller input/model repair; /models inspects limits | New failure-first and same-choice return contract |
| Save failure | ResultMenu; result retained, writable destination/save repair | New failure-first and same-choice return contract |
| Cancelled result | ResultMenu; cancellation and partial evidence first | New failure-first and same-choice return contract |
| Disconnected result | ResultMenu; connection/reconnect repair | New failure-first and same-choice return contract |
| PRD / result reader | ResultReader; reading, paging and return | Existing scroll-37 preservation contract |
| Below minimum size | TooSmall; bounded resize/exit answer | Inline answer retained; full overlay at small sizes requires layout integration |

## Weakest-ten corrections

Theme opening preserves its preview and uses its dedicated topic. F7 no longer presents status as Settings. Setup consent uses the shared controller and a physical PTY now exercises its advertised index/globals/search controls. Trace, Rank, Tune and Crosscheck lead with their actual input separators from the renderer's own hint source. Debate leads with its speakers/judge requirements. Failed results lead with their scoped provider repair, including authentication, rate limits and timeouts. Palette help projects its real filter/choice without enabling hidden draft insertion. The PRD/result reader's retained scroll contract remains enabled.

References follow the displayed topic, so guided mode help gets that mode's cost/syntax references and status help does not append settings variables. No prices were invented. Existing cost, parser and offline-starter contracts remain mandatory.

## Cross-lane handoff

- Keys: `App::handle_filtered` must skip theme dispatch when help/palette is open. Palette dispatch must also yield to an open help reader and route F1 through `HelpState::from_app`. This lane changes only the existing theme F1 branch's topic/state preservation, not key bindings.
- Help compositing: this lane orders the reader above the palette or theme picker it was opened from. An explicitly opened palette can still appear above an older help page. The mandatory theme audit compares every modal cell with the shared reader's rendering, not merely the presence of a title. Geometry, truncation, colors and failure-menu ordering remain in the layout lane.
- Below minimum: keep the bounded resize/exit answer. If showing a full reader at 79×23 is required, the layout lane must address the early size return and compact geometry together; the normal reader currently requires 80×24. Do not advertise unusable reader controls there.

No dependency guard is ignored or waived. The new palette contract is also mandatory: F1 must open Palette help, and closing it must preserve a nondefault selection, query and draft. Cross-environment T3 messaging was unavailable; this committed handoff is the coordination record.

## Verification

The real guided F1 contract covers all nineteen modes and preserves mode, material, caret and menu index. Shared-controller controls pass across all registered topics with both normal and setup readers. Status scroll and failure-result return checks pass. A physical scan-consent PTY test navigates index/globals/search, opens Trace, returns unchanged, and proves no model scan was approved by browsing help.

Nineteen 80×24 mode frames and setup help frames are in `beta-round7-captures/`. At least ten mode frames and both setup index/globals frames were read: syntax, next action, exit and scrolling cues are visible. These are Ratatui framebuffer and physical PTY text captures, not native-window PNGs. The focused suites and final gate receipt are recorded below when execution settles. Source discovery now independently scans visible App dialog/picker flags: a newly added confirmation without a registered topic fails the build even if its author omits a HelpContext. A negative fixture verifies that refusal. The expanded inventory contains 733 source sites and 684 semantic contracts. All provider exercises use loopback fixtures; capture names, budgets and prices are synthetic test data. Services remain untouched.


Focused review found and corrected two additional issues: the active guided editor now lists Enter/Ctrl+J/Esc instead of live-contest keys, and complete-result errors are called save failures only when the menu actually offers saving as a repair. The save fixture uses the application's real `Chain not saved.` failure signal. Reviewed snapshots change only the corrected context-limit repair and the added help-topic count (173 to 174).


## Final gate and targeted repair

The required full workspace chain ran once at `ba00dbca`, with two Cargo build jobs and two test threads to bound host PTY demand. Format and workspace Clippy passed. Tests completed with **2,958 passed, 2 failed, 14 ignored**, across **393 root harness summaries**. [The gate receipt](beta-round7-gate.json) records the command and log hash. Only these mandatory integration contracts failed:

- `checked_in_audit_covers_the_runtime_help_inventory`: theme help must close to the same preview. Topic and full modal rendering passed; the old theme dispatcher still takes the close key.
- `palette_help_preserves_the_palette_query_and_selection`: palette F1 must call the shared controller. The topic factory, origin-aware rendering and retained palette metadata are ready; delivery awaits keys integration.

No guard is ignored or waived. Geometry, focus, cancellation/quit policies and failure-menu ordering were not changed by this lane. Help compositing changes are isolated in small commits.

Review during the immutable gate found that successful failover can leave earlier failed work in history. A new regression first reproduced the wrong credential repair on a retained result, then passed after scoping provider prefixes to the result menu's actual outcome. Complete, Complete-with-open-items and Unjudged outcomes now retain their appropriate save repair rather than inheriting an old provider error. A current blocked follow-up can still explain its own rejection. Logs: `/tmp/help-beta-stale-before.log` and `/tmp/help-beta-stale-after.log`.

After that repair, focused `help_coverage`, `dead_end` and `palette_safety` completed with **118 passed, 2 failed, 0 ignored**; only the same keys-lane contracts fail. The physical scan-consent PTY contract passed, and nearby palette/context-recovery suites passed **22/10** after reviewing their exact snapshot changes. Mode, status, shared-control and newly introduced-dialog contracts passed. Captures were inspected at 80×24, including all five syntax/prerequisite modes called out in the weakest ten.

The full gate is evidence for its named commit; the later targeted repair is recorded separately. A green integrated release gate is not claimed before keys/layout integration and new-state review.


The targeted completed-result repair is committed as `da867acf`. Final `cargo fmt --all --check` and affected-package Clippy (`squad-tui` and `squad-cli`, all targets, `-D warnings`) passed after it. The full gate remains tied to `ba00dbca`; its two integration failures are still explicit. No snapshot assertion or deadline was weakened. After all builds ended, the dedicated `/Users/shoemoney/squad-targets/help-everywhere` directory (46 GB) was removed and its absence verified. Production services were not stopped. Code, captures and receipts are pushed on `feat/v0.9.0-help-everywhere`; no main push, force push or tag was used.
