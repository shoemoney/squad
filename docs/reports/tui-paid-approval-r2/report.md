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

## 3. Complete, currently drawn financial disclosure

A shared receipt binds approval to the exact review/quote identity and the last
actual frame size. New plans, resizes, redraws and covering modal layers retire
that authority. A resize event retires it before modal dispatch, so resizing back
is not sufficient: the full quote must be painted again. Effects cannot overwrite
financial disclosure. Explicit approval without a visible price is ignored;
Enter on a hidden price chooses safe Back, preserving the draft.

Preflight uses the full terminal and puts estimate/reservation/remaining funds
before optional roster/source detail. All quote money uses six decimals.
Mandatory numbers, including unusual long confirmation-limit tokens, must fit
without splitting. Otherwise no partial price is painted, only needed dimensions
and labelled safe controls. Guided review measures the complete current/future
bound disclosure and controls with the same body geometry it paints. Quota review
similarly measures the entire quote, mapping, terms and controls; if they cannot
fit, it names required dimensions, denies c, and preserves safe exits.

Fail-first receipts cover the report sizes60x10,80x10,80x15,60x20,40x24,
80x25 with12 maximum-length nicks/eight editor rows, and80x24/120x36.
They additionally catch an old price covered by recovery and approval before a
new quote or resized frame was drawn. Financial tests now draw before their
positive approval assertions; a no-draw approval is deliberately no longer valid.
The combined nine paid-contract targets pass74 cases. Buffer snapshots retain
small-screen refusals, full long-roster prices, guided prices and quota sizing.

## 4. Small setup and modal resize

The picker keeps its selected model ahead of a group heading when only one list
row fits. Details are capped to the body; selected identity, full note and prices
remain available in the existing scrollable F1 reader. Paid totals and the key
footer have protected rows. Six independent picker regressions failed before
and pass after at80x15,60x20,40x24,200x60,80x24 and120x36;12 snapshots cover
picker/key screens. The URL itself already passed on the merged base because
round one fixed wrapping. An added40x24 test caught the recommended-button suffix
being clipped; that now uses a compact label. No historical URL failure was invented.

Resize now updates viewport geometry, invalidates financial drawing authority and
sets dirty before any modal handles input. Four resize regressions failed before
and pass after across all six requested sizes, including Sessions browse/delete
and rename bytes/cursor preservation. No session-navigation function was edited.
The setup/model regression batch passes46 tests; four hostile-surface checks pass.
