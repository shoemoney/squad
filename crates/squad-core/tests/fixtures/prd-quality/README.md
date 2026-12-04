# Captured PRD quality replay

`captured-task-tracker.json` contains the PRD setup, acceptance inputs/grouping,
frozen definition of done, planning trees and final document extracted read-only
from the supplied cc90c0395 session. It contains no credentials or environment
files. The original request precedes the patched plan, then the finding ledger.
The champion is not separately supplied. The original narrow document and
consensus selection are retained as regression evidence.

`repaired-task-tracker.json` is a **scripted synthetic** complete build response,
not a newly generated paid-model result. The loopback responder first emits the
captured narrow document (with replay-local source identities), then emits this
response only when the existing repair prompt arrives. Its acceptance tests and
trees are scripted from the same request. The exhausted replay retains captured narrow acceptance criteria and a captured
planning tree, always returns the bad merge, and checks that the residual coverage
finding itself names the missing offline capability.

Run without external providers:

```sh
CARGO_TARGET_DIR=$HOME/squad-targets/prd-quality cargo test -j 6 -p squad-core --lib quality_regressions
CARGO_TARGET_DIR=$HOME/squad-targets/prd-quality cargo test -j 6 -p squad-core --test bass_ackwards_prd_workflows captured_
CARGO_TARGET_DIR=$HOME/squad-targets/prd-quality cargo test -j 6 -p squad-core --test followup_recovery_property prd_quality_three_requests
```

The context test admits this request, a tiny offline counter and the existing
large captured status-page request using the existing checked summary/staging
choices with a 131,072-token paid member. It makes zero provider attempts.

Accounting from the supplied session: 22 PRD attempts, zero unresolved receipts,
98,107 reconciled microdollars for this stage, and 293,141 for the whole session.
Summing all 81 PRD UsageRecord update events (37 carrying an amount) reproduces
$0.1569746688, displayed as $0.1570. Even latest-event float totals differ from
ledger microdollar rounding; use reconciled attempt microdollars for labels.
The saved-file Run details calculation is owned by `crates/squad-tui/src/save.rs`
and the saved-document writer, outside this change's territory. Its owner must
replace event summation with canonical per-attempt accounting and label the
amount “This PRD stage”. Core's PRD report now includes its own precisely labelled
stage accounting from that ledger, including unresolved receipt count.


The editorial replay scripts the coordinator's round-five report descriptions:
a complete-build response with a stale two-slot rollback risk, stale 5 MB risk
against a final 16 MB task, and an already-answered restore-limit question. It
requires the existing bounded repair and verifies that imported review dispositions
appear only as historical evidence. These are synthetic mutations, not copies of
the newer PRDs stored on wick. The lexical consistency check is deliberately
conservative and is not a semantic guarantee.


`reported-native-consistency.json` models the round-five-b report at `225c05835`
in our own words: fixed browser remedies versus native SQLite/streaming tasks,
an unbound prerequisite for affected work, and questions whose tasks still need
to make a decision. Four unit regressions fail on the preceding guard behavior;
the native loopback replay requires one bounded repair and explicit replacement
safeguards plus a register predecessor. It is not a copy of the saved wick PRD.


The round-six own-word fixtures are `reported-aggregate-prerequisites.json`
and `reported-open-risk-state.json`: “and fixes” omitted from a release gate's
ancestry, and mutually inconsistent lock/import completion claims. The loopback
repair must add both lock and race-fix producer edges and retain an explicitly
unfinished current lock risk. Unit coverage also preserves a truthful existing
implementation with verification still open, and questions awaiting verification.

`reported-fixed-remedy-reconciliation.json` checks imported fixed 5 MB/two-slot
remedies against final 16 MB/consumed-snapshot tasks. It requires model repair
with explicit replacement safeguards, independently of historical relabelling.
All three live-report shapes use the existing bounded repair path. The report
matrix distinguishes preceding-head gaps from current fixture results; none is
claimed as a new real-model run.
