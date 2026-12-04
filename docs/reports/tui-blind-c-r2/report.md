# Blind C round two completion

Branch: `fix/v1.0.0-tui-blind-c-r2`. Core authorization: `419df7056`; host,
choices, details and help: `402032d64`; pending-confirmation notice: `9129bb7ba`.
The final follow-up carries the private-help guard, explicit fixture allowances
and report.

## F3 — confirmed; work-bound recovery and host integration

A failed ordinary reply owns Retry, Change key, Choose another model and Leave.
Only an enabled choice is recommended and selected. Confirmed 401 failures
recommend Change key in the interactive host; retryable 500 failures recommend
Retry. Standalone hosts without repair support recommend an available action.
Esc keeps the failed work. Opening a choice surface sends no generation.

The host receives a typed repair containing the failed work, seat, input and
quote references. Key replacement uses the existing key validator and changes
only the in-memory credential for this run. Its own screen and F1 reference
say Esc returns to that failed reply. An unchanged or rejected key cannot grant
retry. A checked replacement records changed eligibility for that one failed
401 work; original failure events and receipts remain. Explicit Retry uses
Request::Retry and the existing provider-start spending admission.

The model picker changes only the failed seat and lists verified alternatives
in its existing FREE or PAID class. Enter initially chooses Back. Returning
from a chosen model restores the failed question and quote references for
review before sending a new request. An empty or unknown-price inventory
explains the boundary and retains Back. Cancelling returns to the same failure.
Patch follow-up contexts retain their existing saved-result recovery surface.
Unsaved visible partial tokens also survive a host handoff in memory; that does
not change the ledger claim about whether the output was saved.

Receipts read the current work/attempt's committed usage. Known zero, nonzero,
unknown and sub-microdollar charges remain distinct. Input and durable partial
output are reported separately; incomplete history never proves absence.

A Debate count refusal offers a picker for exactly two existing members. It
starts with no members selected, refuses a third selection, preserves protected
source text, and returns to the draft without sending work.

Tests: `ordinary_failure_choices` covers both 80x24 and 120x36, zero/nonzero/
unresolved receipts, partial/no partial output, enabled recommendations, actual
app-loop Retry, key and seat handoffs, Esc, and the provider-start cap guard.
`reply_key_repair` checks changed-key eligibility and the cap after a 401 repair
(commit `419df7056`).
CLI host tests check key-only configuration changes and known price classes.
Real-binary PTY journeys cover key replacement then retry, 500 Retry, model
picker and Esc at both sizes. All provider traffic in tests is loopback fixture
traffic; no real credential or provider is used.

Files: `recovery/ordinary.rs`, `recovery/debate.rs`, `recovery/key_repair.rs`,
`recovery.rs`, `app.rs`, CLI `adapter.rs` and `adapter_ordinary.rs`; minimal
transport hooks in `room_adapter.rs`, eligibility hooks in core `room.rs` and
`router/retry.rs`, plus tests. The transport adds an explicit host capability,
passes the repair through RoomDraft, and restores that work after reopening;
it changes no session lifecycle or F6 deletion logic.

## F2 — confirmed; dedicated references and current-event details

Rename and deletion have separate help topics. Recovery and its current status
details follow render priority above Sessions and task menus. F7 binds details
to the current error text, work and related event, and those details render above
an underlying Sessions editor. Older saved material cannot cover the current
failure's advertised details. Esc returns to the same failure.

Tests: `blind_c_r2` checks help order and details identity/rendering at 80x24 and
120x36. The original details regression failed again when the new failure menu
intercepted F7, then passed after routing was corrected. The app-loop fixtures
deliver live failures: historical failures are intentionally kept on their
cards when a session restores, rather than reopening an active error banner.
Files: `app.rs`, `help/mod.rs`, `recovery.rs`, `widgets/help.rs`, and tests.
Commit `959fb953a` contains the first passing details and Debate group.

## Wording-lane preflight hook

Fetched `origin/fix/v1.0.0-tui-blind-c-words` and read its report. Imported its
preflight policy commit `1ee7c8516` as `b949869da`, then connected App dispatch,
the rendered default and contextual help in `affbb73d2`. The supplied
`enter_confirmation_contract_inside_above_and_without_limit` failed before and
passes after at both sizes. Enter cannot use the old recovery_review exception
to approve above or without an allowance. PTY helper recognition follows the
new Y Run label; no existing assertion or deadline is removed or relaxed.

The first full run exposed obsolete default assumptions in cancellation and
correlated-review fixtures. Original dispatch, identity, attachment, correlation
and deadline assertions are retained. Cancellation fixtures now explicitly set
no allowance; forward fixtures explicitly cover their quote. The stage matrix
also adds above/no-allowance cancellation checks with recovery_review=true for
every contest kind. The separate six-case paid_dispatch contract still covers
inside/above/no allowance, both recovery flags and both terminal sizes. Copy
assertions name the exact new Run/Back controls. This preserves the negative
money guards while testing the requested new default.

Fetched the words lane again at `012a3fe3a` and imported its narrow App notice
follow-up `96eea3328` as `9129bb7ba`; the seven paid_dispatch cases include notice
alignment. Other findings and reserved copy surfaces in that lane remain for
their assigned owners. No now_what.rs, session_picker.rs or wizard.rs product
source is edited here.

## Validation and integration handoffs

- Format and workspace all-target Clippy with warnings denied pass.
- Full core tests: 1,112 passed, no failures.
- Full final TUI tests: 1,378 passed, 0 failed, 13 existing ignored.
  This includes the replacement-key private-help regression.
- CLI full tests ran, including all 84 real-binary PTY cases passing. The stage
  target was rerun after its fixture update: all seven pass, with additional
  negative allowance checks and unchanged original assertions.
- Two new real-binary PTY tests pass at 80x24 and 120x36: checked 401 key change
  then explicit Retry with the new authorization header; 500 Retry, seat picker
  and Esc. There are eight parameterized host journeys in those tests.
- Key-help privacy has a separate before failure and after check; the new topic
  joins the same private-origin guard and coverage matrix as setup key help.
- The palette snapshot was reviewed: only its count changes, 177 to 181.
- Build output stayed in the task-owned internal target. Its incremental cache
  was removed when free space approached the threshold; free space stayed above
  60 GB. The complete target is deleted after checks, and its absence is verified.

Generated output is intentionally excluded from commits. Local validation used:

```
python3 scripts/e2e/inventory.py
python3 scripts/e2e/tui_inventory.py --write
python3 docs/help/audit.py --accept-contracts
```

Exactly four help surfaces were added: SessionRename, SessionDelete, ReplyKey,
and DebateMembers. General inventory: 834 to 838 features. TUI inventory: 785 to
812 rows, with 17 to 44 unmapped rows; the 27 new rows are the new help topics and
keys, covered by the Rust and PTY tests above but requiring union candidate-
journey mappings. Help contracts: 774 to 778 states/sites, exactly four new
surface contracts. Source locations and locks also move. The integrator must
regenerate and map the union; none of these generated outputs is committed.

The remaining CLI full-suite failure is the already assigned Mac runner test:
`scripts/e2e/test_runner.py:71` compares a canonical `/private/var/...` manifest
path with `/var/...`. Needs the CLI runner lane: compare with
`str(self.binary.resolve())`. This file and its assertion are unchanged here.
No real provider or credential is used by any test. F4 remains untouched.

The final source and test follow-up preserves all existing assertions and
deadlines; copy expectations use the intended Run/Back text, cancellation
fixtures explicitly have no allowance, and the stage matrix adds guarded
recovery-origin cases for every contest kind. Private-key help is checked with
an unprefixed fixture credential that failed before the guard and passes after.

unverified
