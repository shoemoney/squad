# Live paid review consumers and warning follow-up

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
