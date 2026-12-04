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


## Free-router compatibility and broader qualification

The first full-suite attempt found five low-level compatibility failures: bare
routers have no runtime prompt configuration, but their catalog bindings are
all known zero cost. The quote builder now proves that every binding has zero
prompt, output and fixed-request rates before taking that zero-cost path. It
does not infer free pricing from a model name or waive unknown/paid prices.
Native context and judge eligibility checks remain on actual dispatch. Active
contest exclusivity is checked before any configuration-dependent pricing.
All existing assertions remain intact. The obsolete test-binary run was stopped
and is not counted as a full pass.

All 24 affected tests pass after this correction. Core doctests pass with zero
cases. Final formatting passes; final lint and the full suite follow.

## Quote expiry lifecycle

A new regression showed that reopening an expired initial quote left an active
collection with no work. The QuestionFirst expiry helper now retires only marked
quotes at the existing engine startup/drive seam. It publishes the terminal
selection state and preflight outcome so live and restored clients agree. The
preflight deadline is unchanged. All 25 focused tests pass (57.540s), including
the new expiry-restart case; no provider request is formed by expiry.

This adds one isolated call in `Router::drive_contests`; native mode planning,
allowance pause, failover and tournament recovery functions remain untouched.

## Functions touched

Existing production functions:
- `router::Router::process_request`: QuestionFirst admission and quote-specific confirm/cancel/expiry/stop dispatch.
- `router::picks::collect`: activate the quoted contest identity, preserving the original question identity.
- `router::picks::refresh`: leave unaccepted quotes untouched on unrelated completions.
- `orchestrator::driver::Router::drive_contests`: call only the QuestionFirst expiry helper before native mode drivers.

New production functions:
- `router::question_first`: `is_quote`, `prepare`, `resolve`, `stale`, `cancel`, `expire_pending`.
- `router::question_first_quote`: `invalid`, `zero`, `maximum`, `build`, `model`, `debate`, `grill`, `all_free`.

New test functions and helpers in `tests/question_first_quote.rs`:
- `fixture`
- `fixture_context`
- `pending`
- `confirm`
- `paid_question_first_forms_no_provider_work_until_whole_job_quote_is_accepted`
- `whole_job_worst_case_covers_ordinary_collection_plus_selected_native_contest`
- `free_question_first_runs_without_confirmation_even_at_zero_daily_limit`
- `paid_under_threshold_collection_runs_automatically_with_a_whole_job_quote`
- `pending_quote_survives_unrelated_reply_restart_and_can_cancel_without_collection`
- `expired_unaffordable_or_repriced_quote_never_forms_collection_requests`
- `expired_question_first_quote_is_retired_on_restart_without_requests`

Existing test updated: `m5b_debate_audit::question_first_pick_confirms_frozen_sources_without_calling_provider`; it now accepts the initial quote before retaining every original frozen-source and later-approval assertion.
