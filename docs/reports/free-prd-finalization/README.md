# PRD finalization: retained live evidence and bounded recovery

**Journey A now saved a final PRD.** The pinned `31f42bc88dd7` release binary ran
the same original prompt and selected free roster, Enter-only at 80×24. Ernie
finalized on its first attempt, with a complete `stop` reply: four accepted
additions, three rejected duplicates/conflicts and four sparse additions. There
were 83 forwarded free completion POSTs,81 durable app attempts, zero paid requests,
and $0 spent/reserved/unknown. All replies, rejected replies, SQLite state,
event logs and stage checkpoints are retained. Capture is stopped; state and the
app's saved-PRD reader remain available.

The earlier run failed eight finalization attempts. The observed outcome is
intermittent and model/input-dependent; the original exact rejection cause is
still unproven because those earlier response bodies were deleted. The protocol
validator and finalization prompt are unchanged between the failed and successful
pins. No validator/prompt relaxation was justified or made. This successful reply
is an offline golden fixture, with guards against rewriting existing text or
omitting decisions still checked.

## Changes

- Preserve precise PRD rejection diagnostics, including exhausted repairs.
- Clearly label incomplete PRDs and name their unfinished stage.
- Publish and retain Nancy's actual retry reason in the main viewport.
- Bound automatic PRD seat replacement to two physical bindings, one diagnostic
  repair each for invalid output; preserve that budget across quota waits. Retain
  failed-phase inputs and completed sibling outputs for checked continuation.
- Offer three labelled recovery choices: untried stronger free finalizer,
  authoritative paid-quote review with explicit consent, or keep the saved
  partial and stop. Free Enter stays free; exhausted free choices default to
  keeping the partial. q/Esc exits.
- Match and retain exact Finalizing checkpoints, quote and run finalization only,
  preserve completed stages, and retire recovered failures. No forbidden owner
  hook was needed. A later failed human-note application is distinguished from
  unfinished finalization.

The existing transport retry allowance remains unchanged; the four-call bound
is for ordinary invalid-output recovery, while the two-binding limit persists
through transport/quota handling.

## Owned wait follow-up

PRD repairs/replacements and Nancy retries retain exact causes and attempt clocks.
Receipt lookups show their 15-second limit, and participant barriers name earlier
replies and total wait age. [Coverage, checks and unchanged budget ranks](owned-waits/README.md).
No additional external requests were used. [Rank-3 retained seat recovery](stage-recovery/README.md)
now also covers the PRD phases that replace models, including stages before
document assembly. Optional review/must-have skips retain their existing behavior.

## Allowance-history correction

[Quota-history regression and shared-classifier comparison](quota-history/README.md):
daily allowance refusals stay eligible, including provider responses without
reset data, while genuine failure history is kept. The canonical reset-independent
helper is adopted. [No-reset verification and dependency order](quota-history/no-reset/README.md)
record the quota-core/spend-admission base carried by this branch.

## Evidence and verification

- [Live result, comparison and capture details](live-r2/README.md)
- [Saved final PRD](live-r2/saved/design-a-local-first-1-prd.md)
- [Live verification](live-r2/verification.json)
- [Bounded finalization recovery and 11 focused checks](bounded-recovery/README.md)
- [Generalized retained PRD seat recovery and checks](stage-recovery/README.md)
- [Initial missing-evidence investigation](initial-investigation.md)

The main new regression names are
`captured_free_finalization_accepts_real_reply_and_preserves_immutable_guards`,
`finalization_stops_after_two_free_bindings_and_retries_only_retained_checkpoint`,
and `prd_finalization_quota_wait_preserves_consumed_binding_budget_after_reset`.
Four UI recovery tests cover both terminal sizes, price-class defaults, quoted
paid selection, exhausted free choices and historical checkpoint retirement.
The original diagnostic, incomplete-PRD and Nancy regressions also pass.
Formatting and focused clippy with warnings denied pass; details are in the
respective validation folders. The final credential-prefix scan found zero.

The later recovery implementation was checked offline. This run did not exhaust
the account's daily free allowance or exercise the new failure menu live.
The loopback capture/custom-provider path and different generated inputs limit
causal timing comparisons; the live report records those differences. Only this one new whole-chain run was made; no paid calls were made.
