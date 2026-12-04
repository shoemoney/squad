# Second independent help-truth review follow-up

Read all of `fix-check-help-truth-2.md` from review commit 9bfa11be3 before edits. Base for this pass is 47eaffe59. The verifier-policy work remains on its separate branch.

## Changes, in priority order

1. Completed-result compaction now keeps `Esc dismiss` and the complete interrupt outcome first. Optional controls are appended only as complete phrases that fit. Esc is never an optional removal while it dismisses an outcome. After dismissal, when Esc would be ignored, the screen switches to the working quit footer instead; Ctrl+C and unsaved-draft confirmation remain visible. Added both long-scope helper cases and a real 80×24 paused completed Negative Nancy screen with an unsaved draft; the last rendered row must contain Esc and conditional quit. The test also proves End resumes live view, Esc dismisses the outcome, and Ctrl+C asks before discarding the retained draft.
2. Recovery help captures a presentation-only topic for the originating page. It replaces retained Transcript/mode key claims with the actual labelled recovery choices. Chain-manifest recovery similarly describes Fresh chain / Folder / Leave, without assuming an ended contest. The dynamically appended More-actions sentence appears only for a genuinely folded menu. Diagnostic cause and selected choice remain visible. Browsing other help pages still works; no key handler or context dispatch was changed.
3. Price-review controls now depend on current focus and limit. Transcript focus shows cancellation and explicit Y approval, without promising Enter or blocked F6. Ordinary composer focus labels Enter edit request. Within-limit recovery labels Enter approve repaired plan. Above-limit recovery does not advertise Enter; it shows the above-limit condition, cancellation and explicit approval. The help candidly warns against the existing above-limit Enter behavior. The original dispatch defect remains an owner handoff, not a policy fix in this branch.
4. Fixed both fresh sample failures: collecting-answer Pick says Ctrl+C stops work and keeps the room; ModelPicker distinguishes normal quit choices from direct quit in no-usable recovery. Also qualified readiness summary, oversized-material recovery, no-judge terminal card, retained-result repair and dynamic result/follow-up help for unsaved drafts. No-judge Enter explicitly requires composer focus.
5. Palette dynamic F1 notice now distinguishes activation, unavailable explanation and empty-filter clearing. Export body/help omits Enter submission during acknowledgement. Result-reader prose uses PgUp/PgDn. Readiness and whole-path review use Choose highlighted consistently.

## Conditional-claim recheck

Re-read all 118 conditional rows against the shared dispatcher and their parallel content producers. The table preserves the adverse-row IDs from the previous complete ledger. Repeated mode Escape rows share app.rs escape priority/two-second arm; exit rows share global interrupt precedence; editor/reply rows share focus, selection and eligibility checks. Setup rows were checked against their separate CLI terminal loops, including unavailable.rs direct interruption. This is a manual semantic review, not a claim that an observable-effect probe proves prose.

| Adverse row | Surface | Original conditional claim rechecked |
|---|---|---|
| 1 | Error | Cancelled reply: Up recalls submitted input |
| 2 | GuidedStart | Footer: q quits |
| 3 | GuidedStart | Footer: Ctrl+C exits |
| 4 | GuidedBuild | Footer: Ctrl+C exits |
| 5 | GuidedBreak | Footer: Ctrl+C exits |
| 6 | GuidedMaterial | Footer: Ctrl+C exits |
| 7 | GuidedParticipants | Footer: Ctrl+C exits |
| 8 | ResultMenu | Ctrl+C quit |
| 9 | FollowupConfirm | Enter: Choose the highlighted option |
| 10 | FollowupConfirm | y: Run this step |
| 11 | FollowupConfirm | Ctrl+C: Exit Squad |
| 12 | FollowupConfirm | Under-limit quote footer: Enter run |
| 13 | Debate | Esc: Back one step; press twice to stop a contest |
| 15 | Debate | Esc twice within two seconds also stops active contest |
| 16 | Grill | Esc: Back one step; press twice to stop a contest |
| 18 | Tournament | Esc: Back one step; press twice to stop a contest |
| 20 | Tournament | Esc twice within two seconds also stops active contest |
| 21 | Tournament | @peers F7 toggles ballot progress, entries and critiques |
| 22 | Census | Esc: Back one step; press twice to stop a contest |
| 24 | Census | Esc twice within two seconds also stops active contest |
| 25 | Crosscheck | Esc: Back one step; press twice to stop a contest |
| 27 | Crosscheck | Esc twice within two seconds also stops active contest |
| 28 | Survey | Esc: Back one step; press twice to stop a contest |
| 30 | Survey | Esc twice within two seconds also stops active contest |
| 31 | Probe | Esc: Back one step; press twice to stop a contest |
| 33 | Probe | Esc twice within two seconds also stops active contest |
| 34 | Forge | Esc: Back one step; press twice to stop a contest |
| 36 | Forge | Esc twice within two seconds also stops active contest |
| 37 | Forecast | Esc: Back one step; press twice to stop a contest |
| 39 | Forecast | Esc twice within two seconds also stops active contest |
| 40 | Decide | Esc: Back one step; press twice to stop a contest |
| 42 | Decide | Esc twice within two seconds also stops active contest |
| 43 | Negotiate | Esc: Back one step; press twice to stop a contest |
| 45 | Negotiate | Esc twice within two seconds also stops active contest |
| 46 | BlowItUp | Esc: Back one step; press twice to stop a contest |
| 48 | BlowItUp | Esc twice within two seconds also stops active contest |
| 49 | NegativeNancy | Esc: Back one step; press twice to stop a contest |
| 51 | NegativeNancy | Esc twice within two seconds also stops active contest |
| 52 | Readback | Esc: Back one step; press twice to stop a contest |
| 54 | Readback | Esc twice within two seconds also stops active contest |
| 55 | Debugging | Esc: Back one step; press twice to stop a contest |
| 57 | Debugging | Esc twice within two seconds also stops active contest |
| 58 | Trace | Esc: Back one step; press twice to stop a contest |
| 60 | Trace | Esc twice within two seconds also stops active contest |
| 61 | Rank | Esc: Back one step; press twice to stop a contest |
| 63 | Rank | Esc twice within two seconds also stops active contest |
| 64 | Tune | Esc: Back one step; press twice to stop a contest |
| 66 | Tune | Esc twice within two seconds also stops active contest |
| 67 | BassAckwardsPrd | Esc: Back one step; press twice to stop a contest |
| 69 | BassAckwardsPrd | Esc twice within two seconds also stops active contest |
| 72 | Participants | Room footer: Ctrl+C quit |
| 76 | Debug | Room footer: Ctrl+C quit |
| 78 | TraceClaim | Missing retained evidence: Ctrl+C exits |
| 81 | Actions | Room footer: Ctrl+C quit |
| 88 | Composer | Esc restores draft recalled from history |
| 90 | Composer | Footer: Ctrl+C quit (idle) |
| 91 | Transcript | Space: Select reply |
| 92 | Transcript | t: Retry reply |
| 93 | Transcript | r: Regenerate reply |
| 94 | Transcript | x: Stop reply |
| 95 | Transcript | q quits |
| 98 | Typeahead | Enter accepts a selected suggestion |
| 99 | Typeahead | Tab: Complete |
| 102 | Confirm | Room footer: Ctrl+C quit |
| 107 | Confirm | y approves current plan |
| 108 | QuitConfirm | Setup: Enter keeps editing |
| 113 | Pick | “Ctrl+C exits” |
| 114 | Commands | Ctrl+C: Exit |
| 115 | Settings | Ctrl+C: Exit |
| 118 | Settings | Room footer: Ctrl+C quit |
| 120 | Sessions | Ctrl+C: Exit |
| 121 | Sessions | Enter switches chosen session |
| 122 | Sessions | Footer: Ctrl+C exit |
| 123 | AdmissionWaiting | Ctrl+C: Cancel pending request; keep room open |
| 125 | AdmissionWaiting | Ctrl+C cancels pending request and keeps room open |
| 126 | ResultReader | Esc: Back to result options |
| 127 | ResultReader | Ctrl+C: Exit Squad |
| 128 | ThemePicker | Ctrl+C: Exit Squad |
| 129 | ThemePicker | Footer Ctrl+C exit |
| 132 | StatusDetails | Room footer: Ctrl+C quit |
| 134 | PatchRunning | Enter: Keep waiting |
| 135 | PatchRunning | Esc: Stop active work |
| 136 | TooSmall | F1 opens TooSmall topic |
| 137 | WizardKey | Ctrl+C: Cancel running work; otherwise quit |
| 139 | ModelPicker | Ctrl+C: Cancel running work; otherwise quit |
| 140 | ModelPicker | Footer: Enter Save and open |
| 143 | KeyCheck | Ctrl+C: Cancel running work; otherwise quit |
| 147 | CatalogWait | Ctrl+C: Cancel running work; otherwise quit |
| 148 | ReadinessGate | Ctrl+C: Exit Squad |
| 150 | Setup quit choices | Check terminal input and restart squad setup. Nothing is saved until you explicitly choose to save. Enter or Esc keeps editing when the choices can accept input; q explicitly quits setup. |
| 156 | ModelPicker — low ready | Help: Esc/q exits |
| 157 | ModelPicker — nothing works | Esc back to change key |
| 160 | Setup destination choices | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| 161 | Setup destination choices | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| 162 | Setup destination choices | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| 163 | Setup destination choices | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| 164 | Setup destination choices | Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice. |
| 167 | Setup no usable models | F1 opens ModelPicker rather than a no-usable-models topic |
| 168 | Setup no usable models | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. |
| 169 | Setup no usable models | Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving. |
| 171 | Session rename | Footer: Ctrl+C exit |
| 172 | Session delete confirmation | Footer: Ctrl+C exit |
| 173 | F1 help reader | q closes help |
| 174 | Completed room footer | Esc back |
| 175 | Completed room footer | Ctrl+C quit |
| 176 | Error recovery choices | Ctrl+C exit |
| 177 | Error recovery choices | F1 opens contextual recovery topic |
| 179 | Error recovery choices | ? Help from room footer |
| 180 | Follow-up recovery menu | Ctrl+C quit |
| 181 | Chain manifest recovery | Ctrl+C quit |
| 182 | Chain manifest recovery | F1 specific recovery topic |
| 188 | Phase-specific help | y approves when confirmation required; cancel default |
| 189 | Stopped contest card | Enter for Retry in result menu |
| 190 | Failed contest card | Enter for Retry in result menu |
| 191 | Cancelled contest card | Enter for Retry in result menu |
| 192 | PRD recovery material editor | Esc choices |
| 193 | PRD recovery material editor | Ctrl+C exit |
| 194 | Chain save failure notice | s retries saving |

The review’s statement that chain recovery has no folded-primary setup differs from the pinned source: plan_chain.rs explicitly sets folded_primary to Some(menu.selected). A live Tab/render guard verifies that expansion. Its dynamic Tab explanation is retained only when folded_primary is actually present; the inappropriate ended-contest summary is replaced.

## Guard scope and exceptions

Added semantic checks for collecting-answer Stop/keep-room behavior, shared picker direct-quit qualification, stale-focus recovery/chain help, price-review focus/limit labels, and the actual completed-room footer. The scanner now recognizes PageUp/PageDown aliases as well as registered PgUp/PgDn. Existing live probes remain, with their original limitations: observable changes prove dispatch acceptance, not the advertised natural-language meaning.

The independent report explicitly judged every terminal/stored/no-op boundary reasonable; it named no unjustified App-origin exemption. It did find the ModelPicker manual semantic acceptance insufficient. This pass fixes that semantic condition, checks its copy alongside the unavailable CLI interrupt arm and records the terminal-loop distinction explicitly. Startup, WizardKey, ModelPicker, ScanConsent, ModelScan, KeyCheck, CatalogWait and CreditsLink still require manual review of their pre-App terminal loops. MissingKey/RoomLocked remain stored-reference pages; FreeQuota Esc remains an intentionally labelled no-op. No new permissive capability table or exemption was introduced. Automated guards do not cover all dynamic prose or every possible terminal geometry.

## Behavior handoff still open

app.rs transcript Enter handling at 2526 runs before preflight selection at 2696; recovery Enter in that same branch can approve above the confirmation limit. The current labels no longer invite those actions. Enforcing input ownership and the confirmation limit requires the confirmation owner's dispatch change. F1's enum routing remains unchanged, but its originating recovery page now displays recovery-specific content instead of stale static claims.

## Validation

- Final `cargo fmt --all -- --check`: passed.
- Final `cargo clippy --workspace --all-targets -- -D warnings`: passed. The existing Cargo redundant-homepage manifest warning remains.
- Full terminal-app run: 1,365 passed, 15 failed across 12 targets, 13 ignored. Failures exposed stale label assertions, a recovery diagnostic accidentally omitted while replacing its topic, stale locally generated inventory, and a large-workflow timeout. Diagnostic content was preserved and label/fixture issues were corrected.
- Affected-target rerun: 252 passed, four failed in guard/terminal-state targets. Those four failures were corrected; the subsequent guard/terminal-state/inventory run passed all 65 tests. Final strengthened guard/inventory rerun passed all 33 tests (31 guards, two inventory checks). Remaining affected targets had already passed their rerun.
- The large workflow `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts` timed out at its default 45-second step budget in the full run and a single-case retry. A retry using the harness's existing `SQUAD_TEST_TIMEOUT_MULTIPLIER=3` passed all assertions in 132.88 seconds. This is functional evidence under a longer time budget, not a clean default-timeout result or a performance pass.
- Inspected the four changed snapshots: completed-result footer order/optional navigation only. Test assertions now require complete critical controls while allowing optional controls to be omitted.
- Inventory was regenerated and checked locally (787 rows; 13 existing gaps), then restored. No generated inventory or source lock is committed.
- All Cargo commands used the internal help-truth target at low priority. Builds waited for other builds/compilers; a remaining Cargo process was confirmed to be executing a test binary before final checks proceeded. No running service was stopped, and no real provider calls or real credential/.env files were accessed. The internal build directory was deleted after verification.

The copy and guard changes are checked. Overall release conformance remains unverified because the above-limit/transcript Enter behavior still needs the confirmation owner's change, and the default-timeout workflow failures remain recorded.

unverified
