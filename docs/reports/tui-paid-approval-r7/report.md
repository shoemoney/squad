# Cross-crate product regressions

Merged integrator candidateee6b33b81 as3a3faaae7, retaining adapted tests.
The newer ae7875af5 candidate and its matrix were merged as0d8d2aab6.
The matrix classifies24 observed failures and2 predicted unrun assertions;
no additional product cause is claimed. Adapted CLI/Core tests are protected
by a123-file hash manifest. The remaining
R6 wording fixtures are saved in stash27e508deebd3ee6e16ac66e478144365cdb158f4.

## P1: stage price meaning

stage_bound_meaning_{80x24,120x36} both fail before the render change. One
heading now states Planned full-attempt bounds: upper limits, not charges.
Each of five rows explicitly names its first-pass bound; all-attempt values
remain under the same heading. Six-decimal values, total, scope, recommended
choice and exact-plan approval after real drawing remain checked.

The2 new tests plus guided_footer2, guided_chain_forecast5, owned_limit_scope5
and guided_safe_highlight2 pass16 tests with snapshot updating OFF. Four existing
captures change only the heading/row labels and one consumed blank row. Protected
CLI heading/first-pass-bound literals are retained. No price/guard math changed.

Logs: /tmp/paid-r7-red.log and /tmp/paid-r7-stage-green.log.

## P2: picker footer at80 columns

The17-model80x24 frame failed its complete hidden-count assertion before the
change; both120x36 controls already passed. A50-model80x24 case also caught
an initially insufficient compact cue when the hidden count gained a digit.
The summary now uses a short recommended Enter cue only on overflow, and a
short Max12 sentence only if that still overflows. Wide text/order remain
unchanged. Both hidden counts fit one line, Selected12free stays visible,
and selected-row/full-ID/footer and exactly1 recommendation are asserted.

picker_footer_count4, setup_small_terminals12 and setup_vocabulary12 pass28
tests with updates OFF. New captures cover17/50 models at80x24/120x36;
four existing small captures reflect only the narrower summary wording.
Logs: /tmp/paid-r7-picker-red.log, /tmp/paid-r7-picker-two-digit-red.log,
and /tmp/paid-r7-picker-green.log. Protected CLI tests are unchanged.

## P3: replaced failures and Patch recovery

Six real-behavior assertions fail first at80x24/120x36; two negative controls
already pass. The corrected fixtures reproduce actual Core commit ordering:
terminal failure, queued successor, MODEL_FAILOVER notice. Queued work uses
its trigger correlation and attempt0; terminal/notice use the executor request.
The association therefore uses the unique commit group, exact predecessor ID,
matching trigger/owner scope and exactly one queued successor, then follows its
latest status/lineage. Ambiguous or unrelated work cannot retire a failure.

ordinary::ensure preserves Core's patchFailedModel inventory and dismisses only
a linked predecessor's current error. A readonly roster projection labels the
old physical seat replaced even when the next target/context is member4 rather
than member3. Historical WorkState failures remain saved. No scheduling,
Session reducer, provider dispatch or accounting logic changed.

ordinary_replacement8, ordinary_failure_choices4 and participants5 pass17 tests.
Logs: /tmp/paid-r7-ordinary-red.log and /tmp/paid-r7-ordinary-green.log.
The docs-only2d015fc74 clarification was also merged without restarting tests.

The follow-up replaced_member_retains_other_queued_work_count_120x36 fails
first when replacement projection clears the seat queue. Preserving authoritative
Presence queue depth fixes it; all18 replacement/failure/participant cases pass.

Frozen3ba9 local gate completed: CLI791passed/5failed/2ignored; TUI1564/3/14
(187integration targets plus library/docs); five adapted Core targets60/0/0;
support1/0/0 (empty library plus multiplier). Onramp54, MCP41 and shutdown2
pass. All82PTY cases were executed exactly once. Fmt and strict TUI Clippy pass.
CLI reds are two dev2 dual-loader installer conditions, two later fixture waits
now adapted by integration, and the valid ordinary-price display regression.
TUI reds are two known dev2 workflow completion timeouts and the owned P1
guided_visibility golden. The latter three product/golden issues proceed in r8;
this receipt does not qualify the branch for main. The integrator reports both
installer and workflow cases pass unscaled on dev3. See validation.json.

unverified
