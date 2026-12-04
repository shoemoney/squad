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

Stale checkpoint: stale_preflight26, affected contracts28, fmt and Clippy pass.

## Guided footer checkpoint

The current conditional Enter footer was already repaired after the audit's
pinned012 revision. A new explicit matrix checks24 distinct size/limit/highlight
states at80x24/120x36 and44 actual dispatched choices: every above/no-limit Enter
returns Back, and explicit3/t approves the same frozen plan from every highlight.
The recommended action remains attached to Run or Cancel when the highlight moves.

Arrows now say Highlight, matching what they do when Enter is reserved for Back;
they no longer imply that highlighting alone chooses an action. That caption's
new assertion failed first at both sizes. New guided_footer2 plus existing
guided_confirmation_limit9, guided_visibility5, owned_limit_scope5 and
guided_chain_forecast5 pass26 cases. Snapshots retain the above-limit default
and existing full-price frames. Crate fmt and all-target Clippy pass.


## Remaining owned warning/disclosure wording

The preflight warning still repeated the Core producer's daily cap phrase, and
a received capped quote still repeated Today's remaining budget. Four rendered
assertions failed first at80x24/120x36. The owned renderer/callback now project
those known ledger phrases to session limit and Session remaining through one
shared display helper. Stored warning text and retained quote authority are not
rewritten; explicit approval still sends the original quote ID/fingerprint. No
price, admission arithmetic, setting key or provider account-quota term changed.

New preflight_warning_words2 and capped quote assertions pass alongside the full
quoted_followup_visibility21, preflight17, owned_limit_scope5, paid_visibility10
and stale_preflight26 targets:81 tests. Crate fmt and all-target Clippy pass.

The source-checked unowned-strings.md supplies exact file/line replacements for
the remaining Core recovery, legacy menu, help and CLI routes from fix-check-tui.
They remain outside the explicit file/function boundary. No help, recovery,
Session::reduce, budget, chooser or CLI producer was edited. Broader precision
leftovers are not silently claimed fixed by a downstream wording projection.

verified
