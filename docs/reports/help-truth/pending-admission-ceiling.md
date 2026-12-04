# PENDING_ADMISSION_CEILING_POLICY

Pending copy, deliberately **not rendered in live help**. Activation depends on the admission batch; the current branch still has estimate-based decisions and the documented recovery-Enter exception.

Canonical replacement sentence everywhere confirmation thresholds are explained:

> The confirmation threshold applies to the maximum possible cost (the ceiling). Work whose ceiling exceeds your threshold requires explicit approval; Enter never starts that work.

Apply to these presentation owners together when the admission behavior lands:

| Location | Replacement scope |
| --- | --- |
| `crates/squad-tui/src/help/content/room.rs`, Confirm summary | Replace the recovery-Enter defect warning with the canonical sentence after the defect is repaired. Retain focus and cancel instructions. |
| `crates/squad-tui/src/help/content/guided.rs`, FollowupConfirm summary and Enter row | Canonical sentence; Enter row: `Ceiling within threshold: highlighted choice; above threshold: back`. |
| `crates/squad-tui/src/now_what.rs`, follow-up confirmation hint | `Enter: ceiling within threshold, selected choice; above threshold, back`. |
| `crates/squad-tui/src/ui.rs`, price-review controls | `Ceiling above threshold: Esc/n/q cancel · Y explicit approval`. |

Acceptance before publishing: estimated cost below threshold with ceiling above it must never start on Enter; equality at the ceiling boundary must obey the product rule; unavailable/unknown prices must not imply approval; fresh and resumed reviews, composer and transcript focus, and follow-up quotes must all be exercised. Explicit approval must still respect daily limits.

This marker is a pending integration instruction, not a claim that this branch implements the policy. No key dispatch or admission behavior is changed here.
