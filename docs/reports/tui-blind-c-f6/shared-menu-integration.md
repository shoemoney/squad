# Session rows after shared Menu integration

Merged the requested `51516d880` into the session lane as `efce60eef`. Read its full hand-off report. Merge conflicts retained both changelog histories and both store module registrations (migration recovery and opt-in crash instrumentation).

## G1 session browser

`SessionPicker::browse_menu` now constructs the shared `Menu` model and assigns `recommended = Some(0)` independently of `selected`. Keep current room is its first action. The custom browser renderer reads that shared field for the suffix; read-only session-ID metadata has no recommendation. The existing `keep_current` input handler selects Keep initially, returns on Enter without switching, and lets Down select existing sessions. Up from the first session returns to Keep. Session navigation, not the presentation model, continues to own switching.

Red-first evidence: `/tmp/f6-r7-red.log` ran `browser_shared_menu_recommends_only_keep_at_both_sizes` with the shared recommendation deliberately unset; it failed. Assigning Some(0) passes. The test checks 80x24 and 120x36, cursor movement, exactly one recommendation, read-only IDs and Esc. The shared Menu constructor audit registers this actual session factory and exercises every cursor with long Unicode labels. Only its test module was changed; widget production behavior is untouched.

## G5.19 delete session

`delete_decision_full_80x24_snapshot` retains the full 80x24 host frame with a long name and path, Keep recommended, delete-conversation/keep-files, delete-conversation/files and Esc keeps. This round extends full host rendering assertions to 120x36 too. The earlier round's red-first default/confirmation tests remain in history; the live navigation deletion tests cover both sizes and explicit choice versus cancel. Keep costs nothing and changes nothing.

Focused merged lifecycle target: 16/16 passed. Full suite results recorded below when complete. All provider interactions use synthetic loopback fixtures. Generated inventories are local validation inputs only and restored before commit.

## External failure found by requested full suite

Full TUI found the markdown defect already named in the never-guess hand-off, outside this lane: `ux_r4_speed::wrapping_matches_original_for_arbitrary_styled_unicode`, markdown.rs:1222. This run's minimum is spans `["\t\u{fe00}\tͰ"]`, width 1, actual rows 2 versus expected 3; seed `00823032ef98301d9e6ff7e066d6de69ac0f187baef7dd3fa82376afda203066`. Log `/tmp/f6-r7-tui.log`. No markdown implementation, independent oracle, timeout or property assertion is changed here. The automatically persisted regression file is restored after recording the seed. Session tests and shared Menu caller tests passed within that full run. This external failure prevents claiming a fully green merged TUI suite.

## Complete-suite results and compatibility tests

Full merged TUI: 1,404 passed, one failed, 13 ignored. Only failure is the external wrapping property above. Full CLI ran every target; it found four tests still assuming the old implicit first-session Enter. Updated tests now explicitly move Down from Keep, or set the selected existing-row state when targeting a known ID: two session recovery unit tests, `current_room_recovery_releases_its_lease_only_after_new_destination_opens`, and PTY `session_switch_then_models_keeps_destination_and_scan_ledger`. The PTY also waits for the new Enter-select footer to disappear. No product behavior or assertion about files, ledger, lease ordering, recovery or provider dispatch was weakened. Focused rechecks passed: recovery selection 26/26, current-room fixture 1/1, PTY switch 1/1. Full failed-target rechecks are recorded below when complete.

Minimal other-owner hook: only the test module in `widgets/menu.rs` registers `session_picker.rs` as a Menu constructor and runs the actual factory. Session-owner CLI lifecycle and PTY tests are updated for explicit navigation. Shared Menu production code and markdown remain untouched. Merge commit is `efce60eef` with requested parent `51516d880`. No forbidden inventory or source-lock edits will be committed.

## Final results

Complete failed-target recheck `/tmp/f6-r7-recheck.log` exited 0: CLI library 164 passed, three ignored; offline fixtures 70/70; PTY 83/83. The full original CLI run attempted every target; all other targets passed. Onramp passed 54/54, MCP 42/42 and MCP shutdown 2/2. Thus every requested CLI target has a passing complete execution after its necessary navigation correction; no residual CLI failure remains. The real SIGKILL matrix passed again inside the full library recheck. Final workspace/all-target clippy (`-D warnings`) and workspace fmt check both exit 0.

Full TUI remains 1,404 passed / one unrelated markdown property failure / 13 ignored. Both requested session rows are implemented and tested, including all 16 session lifecycle tests and the shared caller audit. This round is final for the session lane, but the aggregate merged suite is explicitly unverified until the markdown owner closes the failure above. No request to relax the oracle, skip the test or change its timeout was made.

Generated inventories, source locks and the unrelated auto-written property regression are restored before commit. The dedicated target is deleted after the final checks and push. No real provider calls or real key/environment-file reads were made.

## Sixth-read follow-up: printed keys and unchanged-state proof

Removed unprinted Browse Delete alias. On a recovery row, r (printed as rename) now leaves Browse unchanged instead of opening Recovery; d and plain Enter remain the printed routes. Rename-editor Delete continues to edit text normally.

`destructive_session_keys_require_fresh_plain_press_modifier_matrix` now runs 8,448 combinations: both sizes, current/noncurrent session, 64 modifier combinations, Press/Repeat/Release, and eleven action/state variants. Rejected events compare the complete picker buffer, mode/choice/content, notice, selected row, entries, Keep selection, quit/switch flags, draft, top-level notice, three distinct mutation counters and actual saved-file bytes before any exit key. Variants include both deletion choices, retired Restore/Finish, Restore-new/Finish-remaining/Leave-files, unavailable path and the unprinted aliases. Plain allowed current-session choices must request a deferred switch; rejected keys must not. Noncurrent choices check delete/recover/recover_new separately. The file fixture is a mutation sentinel; this test does not claim to repeat real SQLite deletion, which remains covered by earlier lifecycle tests.

`session_picker_exits_directly_without_mutation_from_every_state` runs 448 independent cases: fourteen picker variants, both sizes, draft/no draft, pending/no pending, help/no help, and Esc/Ctrl+C as the first exit. It checks mutation counters, saved bytes and absent deferred switches after exit. Ctrl+C with pending work shows Cancelling work; with a draft it opens quit confirmation; otherwise it quits. Esc closes help first when present. Browse, Delete, Recovery, Busy, Rename and Outcome are covered.

Red run `/tmp/f6-r9-red.log` reproduced plain Delete changing Browse to Delete. After alias removal, the expanded matrix and direct exits passed; two old tests were updated to use printed d and to assert ignored r, rather than preserving obsolete alias expectations. Final targeted command `cargo test -p squad-tui --test session_lifecycle`: 18 passed, zero failed, 18.24 seconds (`/tmp/f6-r9-green-final.log`). `cargo clippy -p squad-tui --all-targets -- -D warnings` and `cargo fmt --all -- --check` both passed. Store never-upgraded upgrade/retry/cancel row remains assigned to the store/money batch by the coordinator; no store code changed in this follow-up.
