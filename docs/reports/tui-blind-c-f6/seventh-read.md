# F6 seventh-read closure

Reviewed all thirteen rows of `7a8ef048f:docs/reports/v1.0.0-readthroughs/fix-check-f6-7.md`. No store upgrade/refusal work is included.

| Row | Resolution |
|---|---|
| 1 | Closed. `App::handle` rejects unaccepted picker input before any routing, flag change, terminal parsing or return-to-start cleanup. The picker also gates direct dispatch before dirty changes. The immutable allow-list has no mutation path. Matrix seeds dirty=false, return_to_start=true and its matching notice; compares these flags, quit confirmation, awaiting acknowledgement, all picker fields by derived equality, counters, switch state and saved bytes. |
| 2 | Closed. Removed Delete from session help. Crate grep found no remaining session-delete promise for Delete; Delete remains printed and functional only in the rename editor. |
| 3 | Closed. Selected recovery rows have an Enter/d recovery footer, without r rename. Sessions topic and contextual help explain rename is available only for live rows. r on recovery is rejected before routing. |
| 4 | Closed. Removed Tab from decisions, Left/Right/q from Delete, and PageUp/PageDown from Browse. F1 and Ctrl+C are printed on every picker footer. Exact active keys are catalogued below. |
| 5 | Closed. Matrix now includes interrupted/nonretired Restore/Finish, recovery-row d/Enter entry, Delete Keep, current/noncurrent deferrals, retired Restore/Finish, destination-unavailable Restore-new/Finish/Leave, and unavailable path. Full host buffers replace picker-only rendering in the rejected-key matrix. |
| 6 | Closed. Independent first-key Esc/Ctrl+C tests cover every choice including Delete Keep, Busy Back, Outcome Manage, ordinary interrupted recovery, current/noncurrent, drafts/help, real preflight, active contest and queued WorkState feed, plus acknowledgement wait. |
| 7 | Retained closed. Plain and modified Delete in Browse remain inert with whole-state equality. |
| 8 | Retained closed. Recovery r starts with Keep selected and dirty false and leaves all state unchanged. |
| 9 | Closed. Matrix has 12,288 combinations (2 sizes × 2 current states × 64 modifiers × 3 kinds × 16 variants). Exit grid has 3,360 independent cases (2 sizes × 21 variants × 2 current × 2 draft × 5 pending × 2 help × 2 exits). Full host frames and whole picker equality are asserted before sending any exit. Private application flags cannot change because rejection is the first return in `App::handle`, before any mutable call. |
| 10 | Closed. Shared `deferred_deletion` and `deferred_recovery` extraction is used by both the room adapter and tests. Tests drive plain selected Enter, extract the action, open a new room, close the previous room and assert exact delete/files, Restore, Finish or Restore-new dispatch. Fixed a discovered current Restore-new routing gap: restart is now preserved instead of calling ordinary Restore. |
| 11 | Retained. Older successful mutation/storage assertions remain. No snapshot, ignored marker, oracle or timeout is weakened. |
| 12 | Closed by execution below. Claims distinguish sentinel state from real SQLite lifecycle tests, which remain unchanged. No tool/model authorship credits added. |
| 13 | Closed. All decision states and the rename editor draw one recommendation; rename recommends Esc to keep the name. Baseline control tests check complete F1/help and Ctrl+C/action copy at both sizes, plus missing-key rejection. |

## Active-key catalogue

All keys require a fresh plain Press except the explicitly printed Ctrl+C/Ctrl+U and ordinary shifted text in the editor. Repeat/Release do nothing. Unknown keys and non-editor paste/mouse do nothing.

| Screen | Keys that act and where printed |
|---|---|
| Live Browse | Up/Down choose; Enter select; r rename; d delete; F1 help; Ctrl+C exit — footer. Esc/q close — title. Keep is pinned and recommended. |
| Recovery Browse | Up/Down choose; Enter/d recover; F1 help; Ctrl+C quit — selected-row footer. Esc/q close — title. No rename offer. |
| Delete | Up/Down choose; Enter confirm; Esc keep; F1 help; Ctrl+C exit — footer (core choice keys repeated in body). No q/Left/Right/Tab alias. |
| Recovery, all variants | Up/Down choose; Enter select; Esc back; F1 help; Ctrl+C quit — footer; specific effects and recommendation in body. |
| Busy | Up/Down choose; Enter select; Esc back; F1 help; Ctrl+C quit — footer; Back/Stop effects in body. |
| Outcome | Up/Down choose; Enter select; Esc back; F1 help; Ctrl+C quit — footer; Return/Manage effects in body. |
| Rename | Type/paste text, Left/Right/Home/End move, Backspace/Delete edit — body. Enter save, Esc cancel/keep (recommended), Ctrl+U clear — body/footer. F1 help, Ctrl+C exit — footer. |

Help remains its own existing reader: first Esc closes help; Ctrl+C routes through the global interrupt/quit policy. With pending work Ctrl+C cancels work, with a draft it opens quit confirmation, otherwise it quits. No exit requests deletion/recovery or a deferred session switch.

## Red and green evidence

`/tmp/f6-r10-red.log` reproduced plain ignored Delete setting dirty, clearing return_to_start and removing its notice. The code then added the immutable event allow-list and the earliest application rejection hook. The expanded full-host matrix and direct exit grid passed in the focused lifecycle target. Final exact-source test/count and static-check results follow below.

## Integration hooks

`app.rs`: early picker-input guard only; no reducer, interrupt, paid-confirmation or Repeat-filter edits. `room_adapter.rs`: delegates extraction to picker helpers and preserves Restore-new. `help/content/room.rs` and `widgets/help.rs`: session-specific wording only. Each hook is committed separately from the session implementation/tests so the integrator can identify it. Shared Menu implementation, markdown and store are untouched. Generated inventories/source locks are not regenerated or committed in this round.

## Final exact-source verification

`cargo test -p squad-tui --test session_lifecycle`: 21 passed, zero failed/ignored, 89.83 seconds (`/tmp/f6-r10-verified.log`). This includes 12,288 full-host key combinations, 3,360 independent exits, eight exact deferred action dispatches, baseline footer/help checks, and empty-browser inactive-offer rejection. `cargo clippy -p squad-tui --all-targets -- -D warnings` passed (`/tmp/f6-r10-clippy-final.log`); `cargo fmt --all -- --check` passed (`/tmp/f6-r10-fmt-final.log`). A test-only manual-range-pattern lint found in the earlier clippy run was corrected. No deadlines, ignored markers or storage assertions were weakened.

Empty Browse also hides rename/delete offers and rejects those keys without changing flags. Existing session deletion snapshot is unchanged. The row-by-row disposition above has no remaining unresolved item in this lane. Store upgrade/refusal remains explicitly assigned elsewhere; the previously recorded unrelated markdown property is not requalified by this focused round. Internal target is removed after checks and push; no other worker directory or service is touched.
