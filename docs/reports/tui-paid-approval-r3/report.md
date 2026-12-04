# Paid UI follow-up after checkpoint d52372fed

The user prioritised the stale Preflight merge blocker, then the guided footer
and remaining authorized fix-check wording. Billing/Today/yesterday, Session::reduce,
the budget view and the retired-model chooser remain with their other owners.
The preceding gate and unresolved completion waits are preserved in
../tui-paid-approval-r2/report.md; no full-suite-green claim is made here.

## 1. Stale Preflight over a finished result

Session restore can reintroduce resolved preflight records after replay consumes
them. App::cost_review now selects the first live exact(owner,planId,carrier)
review. Every matching Confirmed/Cancelled/Expired/Rejected result retires that
identity. A matching owner's terminal state also retires older quotes. Fresh
same-owner and judge-only acknowledgements remain usable before feed replay,
including an acknowledgement at the current head cursor. Opaque terminal summaries
compare the owner's kind/version evidence; unrelated global cursor advances do
not hide a fresh repair, and a later changed terminal owner retires an old one.

Drawing, Escape, interrupt, read-only paid guards and confirmation/cancellation
all use that same selected plan. A stale first entry cannot receive the live
second plan's keys. Cached guided review also retires when its live quote retires.
No Session reducer, budget, chooser, palette, help or CLI function was changed.

The first baseline had14 failures and6 passing controls at80x24/120x36.
A separate valid opaque-state baseline had2 failures and2 passing unchanged-owner
controls. Final stale_preflight passes26 cases, including fresh same-head feed-lag
controls. Existing paid_dispatch7, preflight_cancel7, guided_confirmation_limit9
and guided_visibility5 also pass:54 distinct contract cases. Package fmt and
all-target Clippy with warnings denied pass. No provider calls, real key/.env
reads or inventory regeneration were used.

## Integration hooks still owned elsewhere

The same live-plan API should replace raw-vector checks in guided.rs278/318/343,
palette.rs139/444, widgets/help.rs110/244 and session_picker.rs302. These are
handoffs to their owners, not edits in this lane: use App::cost_review() and its
selected exact plan rather than snapshot.preflights.first()/is_empty(). In
particular, help must not describe a retired first plan when a live second plan
is selected. Session::reduce and the budget view remain untouched as instructed.

## 2. Guided Enter/footer and wording follow-up

The independent audit pinned012a3fe3. The current renderer already shows
Enter Use selected only inside the limit; above/no limit it says Back;3/t
approves. Selected-row coverage and the owned raw-warning phrase are next.

verified — stale_preflight26, affected contracts28, fmt and Clippy pass
