# PRD and Negative Nancy: visible waits

The analyst budget is the source of policy, not a new measurement. Read from
`origin/review/v1.0.0-readthroughs:docs/reports/v1.0.0-readthroughs/free-chain-budget.md`:
the chain needs at least 48 requests; c1 used 78 plus 17 setup calls (95), with
31 PRD calls and eight unsuccessful finalizations. The stage envelopes reach
68 for Tournament and 96 for PRD. No unconditional total waiting-time bound exists.

## Delivered scope

| Audit section 3 | Behavior now |
| --- | --- |
| 5 Nancy critique reminder/schema repair | Durable cause and actor survive progress updates; exact work clock. |
| 6 Nancy revision retry | Actual failure remains visible; effective generation deadline is 180 seconds, with cooldown allowance shown separately. |
| 7 PRD member repairs/replacements | Purpose, actor, exact rejecting check/provider cause and next attempt published before queuing. |
| 8 PRD judge repairs/replacements | Same notice and durable work clock, including finalization and exhausted quality repairs. |
| 9 Cost receipt lookup | PRD/Nancy show generation finished, receipt actor, elapsed time and 15-second limit; lookup completion clears it. |
| 10 Participant barriers | PRD/Nancy name blocking earlier replies and deadlines, preserve total wait age and show that there is no overall time limit. |

Long notices retain visible `F7 details` and `/stop cancels` controls at 80×24.
Normal generation also uses the durable usage-record attempt start, so later
progress events or an older receipt cannot restart its elapsed clock. No new
protocol variants, provider transport, billing behavior or forbidden-owner files
were changed. Nancy retains its transport class to preserve legitimate cooldown
credit; generation authorization and user-facing limits clamp to 180 seconds.

Rank 1 and the finalization part of rank 3 were delivered in the preceding
bounded-recovery step: after two physical free bindings (one alternate), stop
replacing automatically. Invalid-output repairs allow one repair per binding.
This is more conservative than requiring the same failure twice. The retained
checkpoint offers labelled free retry, explicit paid quote review, and save
partial/stop choices. Enter stays within the selected price class; saved inputs
avoid repeating completed stages. Quota pauses retain the binding history.

## Explicit limits

Rank 2 (reduce Nancy default rounds) and rank 4 (Tournament judging/replay) were
not changed. The subsequent [retained seat extension](../stage-recovery/README.md) applies
rank 3 to all PRD seats that automatically replace bindings. Optional review and
must-have fanouts keep their skip behavior. Nancy revision author replacement
and other stages retain their existing policies. Audit waits 1–4 and 11, and the Attack part of 10, are other
owners' paths. No global wall-clock ceiling or in-flight skip/switch UI was added.
Rank 5 is covered only for the PRD/Nancy paths listed above.

## Offline verification

- `prd_cost_receipt_wait_is_named_before_result_without_repeating_generation`
- `nancy_cost_receipt_wait_is_named_without_regenerating_finished_answers`
- `prd_participant_wait_names_blocker_once_and_preserves_queued_work`
- `nancy_participant_gate_wakes_to_name_blocker_without_polling_or_dispatch`
- Four `owned_waits_view` tests cover receipts, participant age, durable attempt
  clocks (including late old receipts), and visible details/stop at 80/120 columns.
- [PRD repair/replacement checks](../prd-waits/README.md) and
  [Nancy retry/deadline checks](../silent-waits/nancy/README.md).
- Focused all-target clippy for squad-agents/core/tui and fmt check; logs alongside.

These use offline provider fakes. No new key retrieval or external model requests:
this turn 0; retained Journey A total remains 83 free requests, $0. The previous
full live run used source 31f42bc88dd7, before these wait changes; the new wait UX
has offline proof, not a second live-chain rehearsal. The original c1 exact
rejection cause remains unproven because its rejected bodies were deleted.
