# Paid approvals and terminal visibility, second round

Merged `origin/wip/batch-next` and `origin/fix/v1.0.0-tui-blind-c-r2` before changes.
Kept the integrator's generated inventories verbatim when resolving their merge
conflicts; no inventory was regenerated. Combined independent changelog and
regression tests and retained the already-correct session-scope help copy.

## 1. PF-03

The r2 merge supplies the ordinary dispatch and renderer use of `enter_runs`.
All six formerly failing dispatch cases now pass at80x24/120x36, including
recovery-origin plans. The pending-confirmation notice still described the old
Y-only behavior; `pending_confirmation_notice_agrees_with_selected_default`
failed before that notice change and passes afterward. The seven-case
`paid_dispatch` target is green. Frozen plan identity and price class remain
unchanged; above/no allowance Enter cancels while explicit y confirms normally.

The original six negative receipts remain in the preceding round's report.

## 2. Guided confirmation threshold (S4)

Four size/state regressions failed before the change; the seven-case
`guided_confirmation_limit` target passes afterward. Whole-path review now
preselects Cancel above the confirmation limit or with none set. Enter never
approves above it, even after moving to the Run row. Explicit3/t still selects
the exact paid plan. Inside the limit, Run stays recommended. Free/cheaper
rosters remain deliberate alternatives and are never selected by this policy.
