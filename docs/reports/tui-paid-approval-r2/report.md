# Paid approvals and terminal visibility, second round

Merged `origin/wip/batch-next` and `origin/fix/v1.0.0-tui-blind-c-r2` before changes.
Kept the integrator's generated inventories verbatim when resolving their merge
conflicts; no inventory was regenerated. Combined independent changelog and
regression tests and retained the already-correct session-scope help copy.

## 1. PF-03

The r2 merge supplies the ordinary dispatch and renderer use of `enter_runs`.
All six formerly failing dispatch cases now pass at 80x24/120x36, including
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
approves above it, even after moving to the Run row. Explicit 3/t still selects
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
80x25 with 12 maximum-length nicks/eight editor rows, and80x24/120x36.
They additionally catch an old price covered by recovery and approval before a
new quote or resized frame was drawn. Financial tests now draw before their
positive approval assertions; a no-draw approval is deliberately no longer valid.
The combined nine paid-contract targets pass 74 cases. Buffer snapshots retain
small-screen refusals, full long-roster prices, guided prices and quota sizing.

## 4. Small setup and modal resize

The picker keeps its selected model ahead of a group heading when only one list
row fits. Details are capped to the body; selected identity, full note and prices
remain available in the existing scrollable F1 reader. Paid totals and the key
footer have protected rows. Six independent picker regressions failed before
and pass after at 80x15,60x20,40x24,200x60,80x24 and120x36;12 snapshots cover
picker/key screens. The URL itself already passed on the merged base because
round one fixed wrapping. An added40x24 test caught the recommended-button suffix
being clipped; that now uses a compact label. No historical URL failure was invented.

Resize now updates viewport geometry, invalidates financial drawing authority and
sets dirty before any modal handles input. Four resize regressions failed before
and pass after across all six requested sizes, including Sessions browse/delete
and rename bytes/cursor preservation. No session-navigation function was edited.
The setup/model regression batch passes 46 tests; four hostile-surface checks pass.

## Supplemental paid-quote review

Saved-result follow-up quote keys reach the result-menu controller before native
preflight dispatch. The independent 17-case fixture reproduced 11 unsafe cases
(three tiny windows, no first draw, resize-back, long quote context, and a zero
estimate with a paid reservation and no allowance); six visible explicit-Y
controls passed on the old dispatch. The new gate binds the exact quote request,
result, action and financial values to a fully displayed frame. It preserves
quoted-stage fingerprints and the existing stale-authority rejection. Legacy
unquoted actions continue through fresh core admission with preconfirmed:false;
they cannot reuse a quote authority. No result-menu source function was edited.

A boundary-width preflight regression additionally reproduced money splitting
because themed horizontal padding was missing from measurement. The measurement
now derives the exact inner rectangle from the actual theme block. Quota received
the corresponding independent padding-boundary review.

## 5. Remaining owned session-limit copy

Preflight and whole-path review now share the exact scope sentence: "Applies to
this session only; resets each local calendar day. New sessions have separate
ledgers." Session limit follows Cost before optional roster/source details; its
wrapped height is mandatory. Five scope assertions failed first, covering both
standard sizes and a twelve-member long roster. Follow-up quote menus had their
own failing rendered scope assertion and now use the same sentence, session
remaining amounts and six-decimal prices. Confirmation limit is named separately.
No stored setting, ledger field, error code or admission arithmetic was renamed.
Quota's account-wide free-request quota retains its distinct account wording.

The actual-threshold sizing regression also failed: an advertised122-column
window still created a100-column dialog. The new limit-aware sizing helper uses
the actual threshold token and mandatory height; the old public wrapper remains
compatible. The native UI calls the new helper.

## Strings/functions still owned elsewhere

These are concrete handoffs, not edits in this lane:

- `crates/squad-tui/src/session.rs:53`: format string `Session limit · today {}{} / {} · pending {} · remaining {}`.
- `crates/squad-tui/src/now_what.rs:2387`: `Session limit: Applies to this session only; resets each local calendar day. New sessions have separate ledgers.` (quoted paid menus project the corrected text in the owned callback; unquoted legacy menus still originate here).
- `crates/squad-tui/src/now_what.rs:2426`: `Session remaining: ${:.6}.`
- `crates/squad-tui/src/widgets/help.rs:323`: use `!crate::paid_disclosure::within_limit(cost, app.confirmation_limit_usd)` so the existing `Above your allowance or with none set: Enter goes back; Y explicitly approves this plan.` explanation follows the same policy for zero estimates/no limit and insufficient remaining funds.
- `crates/squad-tui/src/help/mod.rs:209`: `Raise SQUAD_DAILY_MAX_USD in configuration and restart, or wait for the next local calendar day. This session has its own ledger; new sessions have separate ledgers.`
- `crates/squad-cli/src/wizard.rs:2477` (test helper): `Paid option only: about ${:.2} at most for {priced} models{missing}. Session limit: ${budget:.2} (this session; resets each local calendar day).`
- `crates/squad-cli/src/wizard.rs:2483` (test helper): `Scan price unavailable right now; session limit bounds it to ${budget:.2}.`

## Focused final verification

All 13 financial/scope targets now pass 113 tests. The first matrix exposed one
obsolete polish fixture: it demanded the old 12-row layout at unsupported 62x20
and assumed Members came before Cost. That fixture now checks complete six-digit
monetary fields, aligned columns and controls at 80x24/120x36; its six tests pass.
The strengthened hidden-Enter assertion failed first because a class change
remained scheduled after cancellation; it now passes across all five sizes.
Saved quote snapshots also prove underlying room text is cleared.

`cargo fmt -p squad-tui -- --check` and `cargo clippy -p squad-tui
--all-targets -- -D warnings` pass. Full changed-crate validation follows below.

## Full-crate audit boundary

The complete TUI run executed 178 targets: 1,446 passed, 25 failed, 14 ignored.
Twenty failures were old financial-fixture assumptions (approval before an
actual draw, old defaults, old numeric formatting, or the old short allocation).
These fixtures now render the real UI before positive approval and use explicit
approval above the threshold. No receipt is assigned directly and no safety
assertion is removed. The six-target fixture rerun recorded 140 passes and three failures: one further
old M4b footer assertion and two long workflow completion waits. The footer now
has its own passing recheck; the final isolated reruns are recorded in
validation.json. Those waits begin after accepted requests and
do not call App::handle. Their outer 45-second deadline does not renew even when
the inner committed-progress guard does, so timeout alone does not establish
a paid-approval failure or prove host contention.

Five failures remain integration handoffs outside this lane:

- `e2e_inventory::every_interactive_source_change_requires_an_inventory_review`: expected source-lock drift; the integrator owns regeneration after merging.
- `help_coverage::a_new_app_dialog_without_a_help_topic_fails_source_discovery` and `checked_in_audit_covers_the_runtime_help_inventory`: `docs/help/audit.py:90` assumes `help/content/session_edits.rs`; the merged registry defines that module inline in `help/mod.rs` instead.
- `help_coverage::help_coverage_every_context_renders_and_keys_resolve`: the merged SessionRename key group `Left / Right / Home / End` is not accepted by the existing binding parser.
- `palette::palette_draws_only_its_own_rectangle_and_snapshot`: the merged help registry adds two entries, changing the palette count 177→179. Its snapshots remain with the help/palette owner.

The help audit, registry, bindings and palette golden snapshot are byte-for-byte
unchanged from merged base 9e1745a46. No help/recovery/session navigation function
was edited for these inherited failures. The exact source/string handoffs above
remain explicit. Incoming inventory versions were merged verbatim; no generated
inventory or source-lock was regenerated in this lane.

## Gate checkpoint before the newly queued stale-preflight work

The final M4b target passes2/2; the paid binding table and sole-preflight-footer
regressions pass. Format and all-target Clippy pass after the fixture changes.
The complete run plus affected-target rechecks establish1,464 passing cases,14
ignored and7 outstanding cases: the five integration handoffs above and two
45-second workflow completion waits. Both workflow cases also time out in
isolation with --test-threads=1 and unchanged deadlines, after accepted requests.
Their cause remains unresolved; host contention was not established. No further
identical rerun was made.

The new paid/scope matrix passes113 tests. All five assigned product changes are
implemented and individually committed/pushed; this gate does not claim the
whole crate is green. Source ownership was preserved and no inventory was
regenerated. The target is retained for the user's newly queued stale-preflight
work and will be removed when all authorized work is finished.

Wiki updated and linted:418 pages, zero errors, one existing to-do-link warning;
pushed c9feaed5 on docs/squad-v100-blind-c-words without staging other workers'
changes or moving the shared checkout branch.

unverified
