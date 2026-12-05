ACCEPT

All 32 findings from `origin/review/v1.0.0-readthroughs:docs/reports/v1.0.0-readthroughs/fix-check-plain-mode-2.md` are closed fully in HEAD `1fb2108ed`.

| # | Status | Evidence |
|---|---|---|
| 1 | Closed fully | `crates/squad-cli/src/plain.rs:2582-2592`: `approve()` uses `admission::needs_explicit_confirmation(estimate.reserved_usd, input.contest_threshold_usd)` and defaults to Back/Cancel. |
| 2 | Closed fully | `plain.rs:793-794` startup `bound_approval`, `:1048-1058` setup scan threshold, `:2288-2336` `approve_unquoted` for chat/collection/retry/regen/judge. |
| 3 | Closed fully | `plain.rs:1710-1726`: follow-up default checks `cost.reserved_usd` against `app.confirmation_limit_usd`. |
| 4 | Closed fully | `plain.rs:3363-3380` excludes `Submit`/`RaiseLimit` from recovery default; `:3392-3410` requires fresh typed approval after disclosure. |
| 5 | Closed fully | `plain.rs:2460-2516` `guided_chain_price_review` speaks shared whole-path forecast before first stage. |
| 6 | Closed fully | `plain.rs:2851-2961` implements `plain_quota_hold`, `quota_hold_menu`, and `review_quota_switch`. |
| 7 | Closed fully | `plain.rs:3393-3398` prints `stageQuoteApprovals` disclosure before `Submit` approval. |
| 8 | Closed fully | `plain.rs:2439-2459` `quote_money`/`money` preserve subcent precision; `:2572-2579` reuse `PreflightView::disclosures`. |
| 9 | Closed fully | `crates/squad-cli/tests/support/plain_fix_admission_cases.rs:88-137` now uses `wizard-paid` fixture and asserts zero ping/probe/generation after Enter. |
| 10 | Closed fully | `plain.rs:1431-1477` `export_route` and `:1407-1429` `session_routes` provide exact headless replacement commands. |
| 11 | Closed fully | `plain.rs:14-18` `ACTION_LIMITS` and `:1819-1832` `/theme` name full-screen alternatives and resume route. |
| 12 | Closed fully | `plain.rs:176-310` literal-entry lists repeat choices and state defaults; `:2619` work/recovery menus list actions; `main.rs:87` fatal options. |
| 13 | Closed fully | `plain.rs:2783-2795` Census pause defaults to "Continue with saved plan". |
| 14 | Closed fully | `docs/reports/plain-mode-r2-fix-check-2.md:14` documents current count as 82 PTYs + 4 units + 3 pipes. |
| 15 | Closed fully | `plain.rs:203-215` EOF returns `Answer::Quit` with cancellation; `:2619-2627` explicit Quit retains quote; `:2363-2391` hangup bounded. |
| 16 | Closed fully | `plain.rs:67-77` `say` filters control bytes; `plain_interactive.rs` asserts no escape sequences. |
| 17 | Closed fully | Shared `guided_chain_review.rs` and `preflight.rs` were refactored only to expose forecast/disclosure helpers; no authorship/tool credit added. |
| 18 | Closed fully | Covered by row 1; test at `plain_fix_admission_cases.rs:62-65`. |
| 19 | Closed fully | Covered by row 1; test at `plain_fix_admission_cases.rs:67-69`. |
| 20 | Closed fully | Covered by row 2; test at `plain_fix_admission_cases.rs:71-73`. |
| 21 | Closed fully | Covered by row 2; test at `plain_fix_admission_cases.rs:75-77`. |
| 22 | Closed fully | Covered by row 2; test at `plain_fix_admission_cases.rs:79-81`. |
| 23 | Closed fully | Covered by row 2; test at `plain_fix_admission_cases.rs:83-86`. |
| 24 | Closed fully | Covered by row 9; funded setup test now reaches paid consent boundary. |
| 25 | Closed fully | Covered by row 3; test at `plain_fix_admission_cases.rs:179-243`. |
| 26 | Closed fully | `plain.rs:1661-1726` renders shared quote data with explicit Run/Back and threshold-aware default. |
| 27 | Closed fully | `plain.rs:3358-3467` uses shared `recovery::decision` options and explicit `RaiseLimit`. |
| 28 | Closed fully | `plain.rs:1000-1071` setup class selection is explicit and retained; paid Check threshold covered by row 2. |
| 29 | Closed fully | `plain.rs:2373-2408` `bound_approval` discloses conservative remaining-cap bound. |
| 30 | Closed fully | `plain.rs:2231-2242` uses `submit_bounded_question`; threshold checks use `admission::exceeds_confirmation_threshold`/`needs_explicit_confirmation`. |
| 31 | Closed fully | No loosened expectations, new ignores, or raised deadlines found in the delta. |
| 32 | Closed fully | `plain.rs:169-180` flushes queued input; `:203-215` EOF cancels; `main.rs:313` pipes remain non-interactive. |

New defects: none found.

Tests are exact (not vacuous): admission journeys assert exact `review_generation_count`, `ping_requests`, and `probe_requests` counts; the quota journey asserts exact paid POST counts before and after typed approval; precision tests assert exact string values (`"0.0144"`); default-label tests assert exact `(default) (recommended)` markers and unique occurrence counts.

unverified

