# Live paid review consumers and warning follow-up

Superseded gate attribution: ../tui-paid-approval-r5/report.md compares clean
release9b88, fixes five branch-caused failures and reproduces the two workflow
timeouts on both checkouts. Its seven-test table replaces this round's broad
inherited/integration classification.

This round follows the independent `fix-check-words.md` audit pinned at
4672a994e. The stale-panel selector and guided footer matrix are retained.
The user assigned the remaining navigation gates, paid F1 plan selection and
changed-stage warning projection to this lane. Transcript-focus Enter dispatch
remains with the wick owner; Session::reduce, billing/budget and retired-model
chooser remain outside scope. No Core warning producer is edited.

## Navigation

Baseline live_review_navigation: 16 failed, 4 live controls passed at 80x24/120x36.
The patch routes the six navigation gates and restored-intent bridge through
App::cost_review; authoritative data and billing fallback remain untouched.
The complete raw-reader classification is in raw-preflight-readers.md.
The offline scripted controller journey covers pause, actual reset turnover,
Complete, a fresh guided request, palette insertion and session-switch request.
It does not claim Core/provider resumption or destination-store opening.
The user replaced the starvation-prone quiet-lock rule with private slot b,
nice 15/jobs 6, no CI compile in progress and load below 28.
Cold build completed under that policy. After the patch, live_review_navigation
passes all 20 tests; the four live controls still block navigation appropriately.
Evidence: /tmp/paid-r4-baseline.log and /tmp/paid-r4-navigation-green.log.

## Paid F1 plan selection

Both pending-review availability and quote details use App::cost_review.
Help now describes the same live second plan as paid keys, while consumed rows
do not disable prompt examples. Four corrected comparisons fail against the
old selectors and pass after the patch at80x24/120x36. The retired-row control
keeps identical completion history, differing only in the retained row.
Evidence: /tmp/paid-r4-help-red.log and /tmp/paid-r4-help-green.log.

## Changed-stage warning keys

The preflight display removes the known Core suffix promising Enter confirms.
It preserves the changed-fingerprint fact and frozen-plan instruction, leaving
the existing allowance-aware footer as the sole keyboard instruction. Stored
warning text and Core source remain unchanged. Six new cases fail first; all8
preflight_warning_words tests pass after, including existing scope controls,
at80x24/120x36 inside, above and without a confirmation limit.
Evidence: /tmp/paid-r4-baseline.log and /tmp/paid-r4-warning-green.log.

## Remaining owned spending words

Paid F1 uses six-decimal prices, session remaining and the shared exact scope
sentence. One recommended choice is derived from within_limit, including
reservation funding and absent-limit cases; the complete-price requirement
is explicit. Follow-up help uses the same policy rather than estimate alone.
Four new cases failed first; help_paid_words4, help_live_review4 and
paid_dispatch7 pass15 after at80x24/120x36.
Evidence: /tmp/paid-r4-baseline.log and /tmp/paid-r4-help-words-green.log.
Historical r3 handoffs for these newly owned hooks are marked superseded.
Other exact Core, CLI, help-module and legacy-menu strings remain there.

## Checks and limits

The previous whole-crate check at 7aced4b87 ran 181 targets: 1496 passed,
7 failed, 14 ignored. Its failures are recorded in the r3 check receipt and are
not claimed fixed by this round. No generated inventory/source-lock files are
regenerated. No real provider calls, real keys or real .env reads are used.

## Final crate gate and integration boundary

Production head e3aad6341 plus the navigation test's expected unused shared
quote helper was checked. Crate fmt and all-target Clippy (-D warnings) pass.
The first Clippy run found that fixture-only unused function; its expectation
is scoped to the importing test module, with no production-code change.
The regression-evidence.txt file retains actual baseline harness outcomes.

The complete TUI run used unit tests, all182 Cargo integration targets in
four-target groups, and doc tests:184 distinct targets,1530 passed,7 failed,
14 ignored. validation.json records every command, duration, target and failure.
Nested event_loop_shell subprocess output is counted once per Cargo target.
No command hit the300-second cap; the longest was175.41seconds. Every command
used private slot b with CI-compile/load guards, nice15/jobs6 and debug0.
The unchanged Store crate's full168-pass/1-ignored gate remains recorded in
../tui-blind-c-words/report.md; no Store code changed in this follow-up.

| Remaining failed check | Observed reason / ownership |
|---|---|
| e2e_inventory::every_interactive_source_change_requires_an_inventory_review | Integrator regenerates inventory/source lock after merging; none regenerated here. |
| help_coverage::checked_in_audit_covers_the_runtime_help_inventory | Audit expects help/content/session_edits.rs; the registry uses inline content. Help-registry/audit owner. |
| help_coverage::a_new_app_dialog_without_a_help_topic_fails_source_discovery | Same missing-file audit failure; not a paid-help selection regression. |
| help_coverage::help_coverage_every_context_renders_and_keys_resolve | Parser rejects SessionRename's Left / Right / Home / End label. Help/binding owner. |
| palette::palette_draws_only_its_own_rectangle_and_snapshot | Existing inherited177/179 help-context snapshot mismatch; no golden regenerated. |
| now_what_workflows::offline_each_menu_option_chains_saves_and_uses_fresh_provider_context | Same completion wait failure as prior run, after admission assertions; cause unresolved. |
| now_what_workflows::realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts | Same completion wait failure as prior run; no deadline change or contention inference. |

The seven failures match the prior whole-crate set. All new34 regressions and
controls pass, including actual navigation/request identity assertions.

A trial merge of latest wick r2 was cleanly aborted: it also introduces a quota
renderer redesign and conflicting global key-gate/fixtures. The integrator has
the precise conflict boundary. Its stale-transcript Enter test must draw the
complete quote before Enter; otherwise our deliberate unseen-price cancellation
is correct. Keep the live focus-routing regression and both lanes' disclosure
and quota-navigation contracts. Combined-head dispatch remains unverified until
that integration lands; this lane did not edit wick's dispatch functions.

Remaining exact outside-scope source/line/string replacements are in
../tui-paid-approval-r3/unowned-strings.md. Its paid-widget/navigation handoffs
are explicitly superseded; Core, CLI, help-module and legacy-menu producers
remain outside this lane. Session::reduce, billing/budget and retired chooser
were untouched.

Private target cleanup: /data/cache/targets/blind-c-paid-r4 was deleted after
all check processes exited; absence verified. The rejected palette candidate
was removed. No generated inventory or source-lock files were changed.

Wiki note updated on its own docs branch; wiki-lint:418 pages,0 errors,
1 existing unrelated to-do-link warning.

unverified
