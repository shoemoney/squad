# v0.8.0 chain B: settled work and recovery

Branch: `fix/v0.8.0-chain-b`, based on `origin/integration/v0.8.0-rc1`.
Implementation commits: `78441820`, `fb0536a3`; F6 compatibility correction: `63ec385`; terminal snapshot/assertion update: `79bc32e`.
All scenarios are synthetic and offline. No provider calls, credentials, private tournament prompts or real model plans were used. Captures contain exactly 80×24 Ratatui cells, rasterized by `render-captures.py` and visually inspected. The debate and Grill sweep captures render their widgets directly; the remaining frames render the application or its actual result menu.

## Requested defects

| Item | Change and regression evidence | Capture |
| --- | --- | --- |
| 1. Completed judge cards | `TournamentRanking` settles its exact case, clears obsolete failure text and renders accepted scores plus advanced/cut outcomes under **Judged**. The synthetic committed-ranking regression asserts both entrants and scores. | [Judged round](captures/judged-round.png) |
| 2. Wrong phase, actor and timer | The run-08 sequence is replayed: round 2 judging → ANSWERING, state version 7, replay 1 → Ernie running. The old judge's 2-minute clock is excluded; Ernie's own 10-minute limit and 1-second elapsed value are asserted. Presence-only work resolves its member name. Patch work derives its action from that work's triggering saved-follow-up message. | [Answer replay](captures/answer-replay.png), [named Patch worker](captures/header-patch.png) |
| 3. Resume after settled Patch | Restore reduces a persisted pending reply against committed work states before deciding whether to open the menu. Failed replies without output persist their terminal result. Completed replies restore the save job for the event loop. Failed partial replies remain failed. Tests compare live/resumed selection, verify a usable Retry reaches admission, and check the reminder and visible exit. The reminder survives menu rebuilding during the save. | [Failed Patch](captures/resume-patch-failed-false.png), [failed partial](captures/resume-patch-failed-true.png), [completed Patch awaiting save](captures/resume-patch-complete-true.png) |
| 4. Executable key hints | `support/visible_hints.rs` renders each state, confirms each tested hint is visible, presses its key through `App::handle` and rejects silent/rejection-only responses. Coverage includes available result actions across six modes and six terminal outcomes; room footer controls in idle/running/failed states; provider-error retry navigation live and after restore. The sweep rejected an attempted F6 auto-selection enhancement: it produced “No quotable message” for an empty transcript and shifted the established F6 → Up path by one record. That enhancement was removed; F6 keeps its established focus-only behavior, and the helper executes the explicit arrows-to-reply path. Failed reply guidance explicitly starts **From Input**, because F6 toggles focus. Existing dispatcher/help tests cover the other canonical bindings. | [Live retry](captures/retry-live.png), [resumed retry](captures/retry-resumed.png) |
| 5. Stale-state class sweep | See the inventory below. | [Settled votes](captures/settled-votes.png), [settled debate](captures/settled-debate.png), [settled Grill](captures/settled-grill.png), [settled presence](captures/settled-presence.png), [settled tournament](captures/settled-tournament.png), [settled entries](captures/settled-entries.png) |
| Inherited polish-d evidence fix | The existing real saved-follow-up projection is exercised with a running Patch. Both its summary and attached evidence are captured. Assertions exclude “Saved evidence” and `sourceVectorIds` from the transcript; raw export evidence remains deliberately available in the existing explicit export test. No production change to evidence rendering was needed. | [Patch summary](captures/header-patch.png), [readable evidence](captures/patch-details.png) |

## Status sweep inventory

- Tournament judge cases: accepted rankings were never projected into the standalone case card. They now show Judged, scores, advanced and cut.
- Internal cases with terminal owning contests: no accepted ruling now says judging ended; pending follow-up text also stops claiming it is awaiting a ruling after settlement/failure.
- Provider footer and F7 provider-limit details: exclude terminal work, terminal contests, judge work outside the current judging phase and settled/older-round judge cases. A limits notice alone no longer establishes live execution. Presence-only fallback names its actual member.
- Roster presence: a delayed thinking/streaming presence update cannot keep the badge active once its work is settled. Stop eligibility uses the same execution predicate.
- Historical tournament entries: waiting/streaming/running entries become “did not finish” when their round is retired, replayed or the contest ends. Current replay entries continue to wait normally.
- Peer-vote progress and voter details: terminal/retired voting says voting ended or ballot unavailable; accepted rankings continue to show complete.
- Debate turns: missing retired turns say “did not speak”; unfinished streams in terminal debates say “incomplete” and use final Markdown rendering. Existing accepted scores and completed turns are retained.
- Grill turns: terminal unanswered questions say “ended without an answer”.
- Shared work cards: a settled attempt cannot regress to queued/running; a genuinely newer attempt remains eligible to update it.
- Pick candidates already derive “awaiting answer” only from CollectingAnswers. Readback/PRD/debugging “awaiting human” rows represent actual pending human decisions. Budget “awaiting accounting” is billing state, separate from execution, and outside this branch's ownership.

## Validation

No tests were weakened. Nine terminal tournament snapshots were updated only from “waiting” to “did not finish”, and the existing snapshot test now explicitly rejects waiting entries in terminal states. Active replay snapshots are unchanged. All 15 PNG captures were opened and inspected, including the refreshed resume fixtures with real saved-source references and a usable preselected Retry.

The pre-gate focused batch passed 134 tests across `chain_b`, `failed_work`, `now_what`, `plan_chains`, `polish_d`, `terminal_states`, `widget_debate` and `widget_grill`. The expanded final class sweep then passed all 10 `chain_b` tests, and the stronger resume/admission test passed. Earlier focused failures drove fixes for duplicate retry instructions and incomplete terminal widget status; test fixture corrections supplied the same saved-source references, findings and seated roster that a real resumed chain owns.

Reproduce the captures with `SQUAD_CHAIN_B_CAPTURES` set to an absolute directory and `cargo test -p squad-tui --test chain_b --test plan_chains`. The readable-evidence captures use `SQUAD_POLISH_CAPTURES` and `cargo test -p squad-tui --test polish_d human_titles_and_saved_followups_keep_raw_material_private`. Run `python3 docs/reports/v0.8.0-chain-b/render-captures.py` afterwards. JSON evidence retains original cell symbols and colours for the inherited polish-d frame; PNG previews use a consistent neutral terminal palette.

The exact requested full gate ran once, starting from implementation `fb0536a3`, with eight build jobs and debug information disabled. Formatting and strict all-target workspace Clippy passed. The test run exited **101** with **2,856 raw passes, 7 raw failures and 15 ignored**. There were six distinct failing tests; the supervised PTY child and parent both reported its failure.

- Two failures are in unchanged setup-picker files: `default_picker_caps_answering_models_and_keeps_distinctive_id_suffixes` expects four hidden rows but the picker reports three; `every_onramp_state_keeps_warnings_and_controls_at_80_columns` expects the complete “Enter/f Check free models” footer. [Base/current blob comparison](validation/baseline-picker-source.txt) proves the owning source and tests are unchanged from this branch's base. Their runtime failures are observed; their origin in the base is inferred from those identical sources. No picker/help changes are included in this branch.
- Three failures exposed the F6 auto-selection enhancement changing established navigation: the canonical CLI PTY audit, `transcript_focus_select_and_action_menu_attach_quotes`, and `ctrl_y_copies_focused_and_selected_messages_with_unconfirmed_feedback`. Commit `63ec385` restores the original focus-only behavior without changing those tests.
- One failure was the old terminal tournament snapshot retaining waiting entries. The nine stopped/failed/champion snapshots now show “did not finish”; the assertion explicitly rejects terminal waiting. This is the requested behavior change, rather than an assertion removal.

[Full gate log](validation/full-gate.log) · [exit status](validation/full-gate.exit). Final correction checks on the final source exited **0**, with **180 passed, 0 failed, 0 ignored**. They include all three original F6 regressions unchanged, all ten new class/hint regressions, the updated tournament snapshot test, failed-work and resume suites, and `help_coverage` **46/0**, `dead_end` **23/0**, `palette_safety` **14/0**. Final formatting and strict all-target TUI Clippy also passed. [Final correction log](validation/final-correction.log) · [exit status](validation/final-correction.exit).

The workspace gate was not repeated, as requested. Its four owned distinct failures were repaired and their tests passed on recheck. The two unchanged setup-picker assertions remain unresolved in this branch; a clean final workspace gate is therefore **unverified**. Combine the assigned picker/help repairs before the integration gate.

The assigned target directory was removed after all checks. [Cleanup evidence](validation/cleanup.txt). No other worker's target was touched.

unverified
