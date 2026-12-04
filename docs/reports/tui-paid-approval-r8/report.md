# Durable replacement and human price repairs

## 1. Durable replacement labels

Both durable_ordinary_replacement_restore_{80x24,120x36} fail first at the
completed successor's real reopen: Core supplies Idle/None Presence and the
predecessor loses its replacement label. The tests seed actual committed
failover groups and their matching SQL replacedBy links, then use RoomHandle
shutdown/reopen, real startup recovery, public state/history, the adapter and
Session.restore. Live and restored A→B and A→B→C checkpoints cover Completed,
Running and Failed successors. Current live failure recovery stays exact;
historical banners stay dismissed, failed history stays saved, and unrelated
q2 work remains visible at both sizes.

The readonly member projection selects the last started durable work and follows
its exact atomic failover group, independently of ephemeral Presence. Newer
actual work supersedes the old label; future queued jobs do not. No schema,
adapter, Session reducer or accounting change is needed: production restore
loads the complete event history through room_adapter::history.

A further fail-first check catches stale Running history after real startup
recovery requeues the successor. Thinking now requires its authoritative
Presence work ID as well as live work ownership. The successor remains ready
with q1 after reopen. Both new tests and the existing replacement9, ordinary
failure4 and participants5 pass20 tests. Fmt passes. Logs:
/tmp/paid-r8-lineage-red.log, /tmp/paid-r8-lineage-requeued-red.log and
/tmp/paid-r8-lineage-green.log.

Merged the integrator's18be8d6d0/be8d5e1a6 fixture adaptations, unchanged, in
45b897cdc. Their runtime rerun and remaining formatter/golden/wording work are
pending; this is a checkpoint, not a final head.

## 2. Shared human money

Protocol human_money owns display rounding: ordinary cents use two decimals;
ceilings round up, available funds down, estimates/actuals nearest. Positive
sub-cent amounts use two significant digits, bounded by exact ledger precision
(one microdollar stays $0.000001;1000micros is $0.0010). Carry boundaries and
fractional-microdollar/finite extremes stay visibly nonzero. Raw JSON/MCP/log
number fields, admission math and saved authority are unchanged.

The valid unchanged CLI stage_admission line890 failed before the fix. Five
formatter unit tests cover every requested boundary, adjacent binary-float cent
boundaries, and conservative display over10100 microdollar amounts. Eight new
actual-frame tests (native/guided/followup/budget ×80x24/120x36) all fail before
and pass after. They compare whole currency tokens, not six-digit prefixes,
retain all raw values and reject undrawn approval. The followup case also checks
the exact original Likely $0.34; at most $1.25 menu-title predicate. Store library
tests pass14/14 after three owned old-six-decimal assertions become exact normal
cent assertions with punctuation. Total focused checks:27passed.

138f7ee28 widened ordinary followup figures from two decimals to six during the
complete-price/session-disclosure work, overextending microdollar precision to
normal prices.55157294d earlier widened native/guided figures.7f846b64a's F7
refusal change widened only sub-cent values and did not cause ordinary prices.
The new rule preserves small positive amounts without that over-broad policy.

Protected stage_admission currently has four expected literal-helper failures:
d_shaped_nancy_quote_continue_is_the_only_stage_approval,
guided_paid_tournament_review_already_approves_its_exact_plan_once,
every_stage_second_review_is_forward_only_with_correlated_prior_approval and
every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices.
Its helper still demands six decimals, while the actual frames correctly show
$4.68/$10.38/$18.84 and Nancy likely$0.69/at most$6.19/remaining$18.84.
These protected tests are unchanged; integration owns reconciliation.

Per the user's final routing ruling, this item leaves the existing main policy
comparison unchanged: within_limit currently compares the estimate, so Nancy's
default$2 App threshold selects Run for likely$0.69 despite ceiling$6.19.
The row truthfully says Enter starts paid work and discloses at most$6.19.
The admission/Enter owners will change that policy through their shared helper.
The other three approval frame cases use ceilings below$2; budget is informational.

Logs: /tmp/paid-r8-money-red.log, /tmp/paid-r8-money-unit.log,
/tmp/paid-r8-money-frames-red.log, /tmp/paid-r8-money-frames-green.log,
/tmp/paid-r8-stage-green.log and /tmp/paid-r8-store-unit-green.log.
Goldens and remaining truth copy are not yet refreshed; this is not final.

## Formatter edge correction found by the golden checks

The existing advertised-size visibility test exposed binary double-rounding of
an exact tiny confirmation threshold:1e-100 was displayed as1.1e-100. A new
unit test fails first. The generic dollar entry now rounds decimal digits
instead of multiplying/dividing a binary float by a decimal scale. All six
formatter tests pass, including adjacent cent boundaries, tiny exact powers,
subnormals, and exact u64 ledger extremes. Integral large f64 amounts retain
all decimal integer digits; the advertised-width test again reveals the
complete amount. All10 paid_visibility cases pass. No approval policy changed.

## 3. Owned expectations and goldens

The29 selected terminal targets now pass302 tests,0failed,
0ignored, with updates OFF for verification (the final
paid_visibility10 rerun follows the edge correction above). The unchanged
guided_full_price_80x24 capture failed first on3ba9; both sizes now retain the
upper-bound heading and complete canonical prices. Owned assertions compare
whole currency tokens, preserve raw quote/authority values and every dispatch,
visibility, timeout, class and identity guard. Fresh quota fixtures represent
the canonical Core producer; historical/provider text stays untouched.

The canonical$0.00 intro initially consumed an extra row at80x15 and hid the
recommended key action. The existing test stayed red until the sentence was
shortened, preserving the complete key address, field, recommended action and
footer. Source pricing and key behavior are unchanged. Stashed truth tests
have been restored but are deliberately excluded from this checkpoint.

unverified
