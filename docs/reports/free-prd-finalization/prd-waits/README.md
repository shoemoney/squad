# PRD repair and replacement waits — audit paths 7/8

The router now commits a `PRD_STEP_RETRY` notice whenever it authorizes a PRD
repair, same-binding retry or non-quota replacement. The notice names the actor,
PRD purpose, failed attempt, precise rejecting check or provider cause, and the
next repair/replacement attempt using the saved input. The replacement's actual
roster nick is used when available. No terminal work event is invented for a
same-work retry.

A repair notice precedes the queued SQL transition and the next provider-limit
notice. A replacement notice precedes its new queued WorkState, so the reason is
already durable when the timer starts over. Daily quota waits keep their existing
separate account-wide notice and paused-work behavior. The quality wrapper also
retains its current first finding in the durable error on exhausted attempts;
replacement copy no longer falls back to a generic structure-check message.

The PRD widget exposes
`retry_notice(&Session) -> Option<(WorkId, String)>`. It keeps the notice through
later provider-limit/progress updates while that exact work is in flight and its
PRD contest is nonterminal. Completion hides the notice. The parent-owned common
UI compositor attaches that work's actor/elapsed/limit, rather than accidentally
using another concurrent member's clock. Parent receipt and participant-barrier
work owns audit paths 9/10 and its integration checks.

## Rank 3 policy boundary at this step

This section describes the earlier wait-only commit. The subsequent
[retained seat extension](../stage-recovery/README.md) broadens recovery to the
other PRD seats that automatically replace bindings; optional fanout skips remain.


The existing finalization predicate is exact:
`work.kind == BassAckwardsPrdFinalize && tried.len() >= 2` for ordinary replacement.
It stops before a third automatic physical binding regardless of whether the
second binding failed the identical validator check or a different way. This is
more conservative than the proposed same-seat/same-way circuit breaker. Invalid
output permits one diagnostic repair per binding, hence four calls maximum;
existing transport retry limits remain unchanged. Quota pauses preserve prior
finalization binding history, and explicit retained retries remain separately
quoted against the exact saved document/done/additions checkpoint.

This work does **not** apply that replacement cap or retained-finalization menu
to the other logical seats:

| Seat | Current boundary outside the finalization change |
| --- | --- |
| PRD Done / Tree member seats | Existing per-binding repair and roster replacement policy remains; no new two-binding circuit breaker or failed-seat-only recovery menu. |
| PRD Freeze / Merge / Revise / Apply judges | Existing broader judge repair/replacement policy remains. Pre-document merge retention already exists; it is not the new finalization-only checkpoint policy. |
| PRD Review / Must-have member seats | Normal multi-member fanout retains its existing per-binding repair/skip behavior; the generic single-assignment replacement rules are unchanged. |
| Nancy attack / revision | No Nancy budget/default/retained-revision policy is changed by this PRD work. The separate Nancy owner handles its wait notices and effective deadline. The PRD finalization predicate cannot bound those seats. |
| Tournament / Patch / Attack | Untouched and not claimed covered. |

The new wait notices cover every actual PRD repair/replacement authorized under
those existing policies. They do not imply that the broader free-chain budget
proposal has been implemented. No unconditional wall-clock ceiling is claimed;
quota and participant waits remain separately controlled.

## Offline proof

- `invalid_member_output_repairs_once_then_fails_quorum_without_file`: all six
  repaired member seats publish `/items: minItems`, purpose and attempt before
  the next provider timer; existing 12-call/quorum/no-file checks remain.
- `finalization_stops_after_two_free_bindings_and_retries_only_retained_checkpoint`:
  both repairs plus the replacement retain `missing decision`; replacement cause
  precedes queued work and the second binding's repair names that member.
  Existing four-call, price-class, exact-quote and checkpoint tests remain.
- `quality_failure_after_transport_retries_never_requests_an_unauthorized_attempt`:
  the current finding is present even when no further repair is authorized.
- PRD widget tests reduce real state/queued/notice/provider-limit/completed events:
  member and judge causes survive a timer reset; completion removes them; a
  replacement returns its own work ID among concurrent members.
- Shared isolated-kind replacement coverage checks PRD cause/purpose publication
  before queued timer events across its failure classes.

All calls are offline fakes; this implementation made no external model request.
No PRD prompt, validator acceptance rule, price approval or generation deadline was
relaxed by this wait-display change. Final logs and summary are saved alongside
this report.
