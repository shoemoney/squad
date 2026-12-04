# Question-first whole-job quote

Current implementation and final qualification: [FOLLOWUP.md](FOLLOWUP.md).
This file retains the original `ffa0be01a` qualification checkpoint as history.

Branch `fix/v1.0.0-question-first-quote`, based on release `d3577a5e9`.
Production source is `23cdd1768`; subsequent commits contain tests and qualification receipts.
Source: ranked item 3 of the release mode-consistency readthrough.

## Result and scope

QuestionFirst previously allocated ordinary paid reply work before showing a
price, then quoted only the selected Debate or Grill contest. The initial quote
now covers every addressed ordinary answer plus the dearest admissible future
Debate pair or Grill leader. No collection work, provider attempt or completion
request is formed while an above-threshold quote awaits acceptance. Free jobs
and jobs under the combined confirmation threshold run automatically.

The bound uses native pricing/attempt rules, actual rendered member systems,
the raw reply-template floor, references/history, and bounded future answers.
Native Debate pricing and rollback-only Grill planning preserve fee, judge,
retry and repair calculations. Hypothetical context projections authorize no
dispatch; actual context checks remain native. An independent sum-of-phases
regression caught a collection-template shortfall, corrected before qualification.

The complete bound must fit remaining daily allowance before collection and at
explicit approval. Approval rechecks expiry, bindings and price. Cancellation,
expiry and stale quotes cannot start collection. A private pending marker
protects unaccepted quotes from unrelated completions. A quote-specific startup
hook retires expired reviews and publishes terminal state to restored clients.
Free pricing is accepted only when every binding has proven zero input, output
and fixed-request prices, preserving lower-level free routers without runtime
prompt configuration.

Actual selected-participant native review remains, with its own context, budget
and confirmation rules. No second aggregate reservation double-counts first
answers. The native durable Debate preflight requires a selected pair; its
invariant is preserved through the existing pending-result/snapshot carrier
and a durable price notice. No protocol or TUI source change was needed.

Edits are confined to QuestionFirst admission, its quote builder, collection
activation/refresh and one quote-expiry call at the existing engine drive seam.
Allowance pause, failover and tournament recovery functions are untouched.
There were no merge conflicts. `CHANGELOG.md` has an unreleased money-and-limits entry.

## Qualification

All provider traffic used offline fake servers; nothing paid was run.

- Red first: paid admission and phase-sum tests failed before implementation;
  free-only control passed. An expired-restart regression also failed before its fix.
- Final focused qualification: **25 passed**, including both modes, heterogeneous
  rosters, maximum accepted answers, zero-limit free work, under-threshold work,
  cancellation, unrelated completions, restart, expiry, repricing and daily limits.
- Full changed-crate suite: `cargo nextest run --offline --profile ci
  --test-threads 2 -p squad-core`: **1,118 run, 1,117 passed, one failed**, 981.781s.
  The failing legacy collection-spend test never accepted the newly required
  initial quote. Running it alone reproduced the same timeout (15.520s).
  Its setup now accepts that quote; no assertions or deadlines were removed.
- Follow-up: entire `room_state` and `question_first_quote` binaries: **22/22
  passed**, 11.819s. This includes the sole full-suite failure and all seven new
  regressions. Every selected core case has therefore passed across the full
  run and targeted follow-up; there was no single clean full-suite invocation.
- Core doctests passed, zero cases. Final `cargo fmt --all -- --check` and
  `cargo clippy --offline --workspace --all-targets -- -D warnings` passed.
- Project inventory/help tools report **785 inventory rows / 11 existing gaps**
  and **774 source sites / 716 approved help contracts**. Both are current;
  neither generated file needed regeneration.

Earlier intermediate failures and the stopped obsolete full-core attempt remain
in compressed logs; they are not counted as passes. Shared provider fixtures,
assertions and deadlines are unchanged. Only the new maximum-payload test sends
one SSE content chunk, because it tests content pricing, not fragmentation.

Every Cargo command used the shared dev4 flock, 16 jobs and nice 10, with
`NO_COLOR`, `COLORTERM`, `SQUAD_THEME` and `COLORFGBG` unset. Dev/test debug
information was disabled to reduce linking I/O; debug assertions, optimization
and deadlines were unchanged. No whole-workspace runtime suite was run.
The single owned target folder is removed after qualification; CPU boost stays off.
Receipts are in `validation/` beside this report.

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

Existing test updated: `room_state::collection_spend_counts_as_daily_spend_but_not_in_the_execution_estimate`; it explicitly accepts the new initial quote, proves zero work/requests beforehand and ten total calls quoted, and retains the original collection-spend and seven-call selected-contest assertions.
