# Question-first whole-job quote

Branch `fix/v1.0.0-question-first-quote`, based on release `d3577a5e9`.
Source: ranked item 3 of the release mode-consistency readthrough.

Before implementation, both paid-roster regressions fail because QuestionFirst
returns Accepted and allocates ordinary reply work before presenting a price.
The free-only zero-limit control passes. Tests use only the offline provider.
The first fixture attempt accidentally retained the earlier paid catalog mock;
resetting that mock makes the free control valid. Both logs are preserved.

The initial quote now prices all addressed ordinary answers plus the dearest
admissible Debate pair or Grill leader. It uses native pricing/attempt bounds,
actual member systems and reference/history bytes, and bounded future answers.
Native Debate and Grill calculations are reused; discarded Grill plans and
catalog context projections are rolled back without dispatch or durable work.
The complete bound must fit remaining daily allowance before collection.

Pending quotes allocate no work. Explicit approval rechecks expiry, bindings,
price and the live daily allowance. Cancellation, expiry and stale quotes cannot
start collection. A pending marker protects answer-settling from unrelated
replies and survives restart. Automatic/preconfirmed acceptance uses the quote
built in the same transaction. Free jobs and jobs under the combined confirmation
threshold run automatically. Actual selected-participant native review remains;
its existing context, budget and confirmation rules are retained, without a
second aggregate reservation that would double-count the first replies.

The native durable Debate preflight requires a selected pair. Its invariant is
preserved: the initial review uses the existing typed pending result/snapshot
and a durable price notice. No protocol or TUI changes are needed.

Twelve focused tests pass, including the existing Debate audit. The sum-of-phases
test uses large accepted answers and independently obtains ordinary-question and
selected native-contest bounds. It caught a real collection-template shortfall,
which was corrected. Shared provider fixtures and deadlines remain unchanged;
only this new max-payload test uses one SSE content chunk, since it tests content
pricing rather than transport fragmentation.

Formatting, workspace Clippy and the full core tests remain pending. An explicit
preconfirmed flag correction after the focused run is included in those gates.

