# Free PRD finalization investigation

## Evidence and limit

Source rehearsal: `origin/test/v1.0.0-first-run-rehearsal-c1`, report
`docs/reports/first-run-rehearsal-c1/README.md`, A-80x24 runtime audit and saved
partial PRD. Successful baseline: `5a142ea132ef`; failed source: `c1d41a628747`.
`finalization-attempts.json` preserves all eight finalization attempt receipts
from that audit. These are receipts, **not rejected model-output fixtures**.

The evidence branch contains no session database or rejected response bodies.
The rehearsal cleanup explicitly removed all five homes and the owned scratch.
Its audit retains accepted contest artifacts, usage and generic errors, but not
repair records or rejected transport responses. Consequently the precise reason
for these eight rejections cannot be determined, and the requested regression
from real rejected outputs cannot be honestly constructed from this evidence.

What the evidence does establish:

- Each model's final recorded error has the agents executor's generic validation
  text. Core's newer quality gate emits a different message. Those four final
  failures therefore occurred in JSON/schema/reference/disposition/prose validation
  before that quality gate. `export_audit.py` joins `work.error_json` onto every
  attempt row: first-attempt error causes are not preserved individually.
- The protocol validator and finalization prompt are unchanged from the successful
  baseline. The newer quality checks alone do not explain these eight errors.
- The four final work errors use the non-cutoff message; the executor emits a
  different message for a length finish. All eight usage rows report 2,134–5,189
  output tokens. This does not establish each attempt's finish reason or that
  every reply was syntactically complete.
- Retained must-have `add_atomic_write_001` requests milestone K1 but depends on
  K19/K20 in later milestone K9. Literal acceptance violates the document's
  forward-dependency guard. Rejecting the addition remains valid, so this is a
  plausible failure input, **not proof of the actual rejecting check**.
- Several final additions duplicate revised tasks; phase capacity is also bounded.
  These are reasons to reject additions, not to loosen document validation.

## Changes

The PRD executor now retains the specific rejecting check in its durable error,
including exhausted attempts. Diagnostic text is bounded and collapsed to one
line; cutoff messages retain both cutoff and validation information. The
validator, output ceiling and model-selection policy remain unchanged pending
actual rejected replies.

Saved incomplete PRDs now open with an explicit incomplete notice naming the
unfinished review, final must-have finalization or human-note application. A
passing structure check is explicitly limited to the saved version. Previously
the saved document could open as a PRD with 4/4 structure checks despite a failed
judge stage.

Negative Nancy keeps a prior failed revision and its recorded reason visible in
the main viewport while the next attempt runs. The rehearsal's 180-second row
lacks an error code, so this change does not assume that elapsed time proves a
timeout.

## Remaining recovery work and owner hook

No raw-output regression or live finalization replay is claimed. No OpenRouter
key was fetched and no free or paid request was made. Reconstructing a whole
chain would violate the requested live scope. A retained session database (or
rejected replies plus exact authorized input and finish reasons) is required to
finish cause-specific work. Before deleting a future rehearsal session, retain
`mode_repairs` rows (`work_id`, `attempt`, `rejected_output`,
`validation_errors_json`) and final-attempt diagnostics, alongside the accepted
artifacts and token/finish metadata. First repair records alone do not retain
all eight replies.

The bounded recovery menu remains outstanding. Do not silently lower the retry
limit until the terminal state exposes actionable recovery. The forbidden
`app.rs` / `session*.rs` owners need to route a retained **Finalizing** checkpoint
rather than the full-PRD rematch. Required menu copy, exactly:

```text
Finalization stopped. Your last validated PRD is saved; final must-have decisions are missing.
1  Retry finalization with a stronger free model — $0 (recommended)
2  Review a paid finalization quote — no request until explicit approval
3  Save the partial PRD and stop — clearly marked incomplete
Esc  Return to the saved work
```

Required dispatch: row 1 retains document/done/additions and schedules only
`BassAckwardsPrdFinalize` on an explicitly selected untried free binding; row 2
opens a fresh quote bound to that same retained material, model and price, with
Back preselected; row 3 saves the incomplete report and exits. Enter selects row
1 and must never select paid work. After one diagnostic repair and one alternate
free model (four calls maximum), stop automatic replacement and show this menu.
Do not fabricate a quoted price from a model name. The existing quote authority
must supply it. This report specifies the owner hook; it is not implemented here.

## Verification

Focused regression names and outcomes are recorded in `validation/`. Diagnostic
unit tests use synthetic invalid decisions and cutoff text; the PRD workflow test
uses the existing offline provider and now includes finalization exhaustion.
They are not substitutes for the missing real rejected-output fixtures.

Final validation uses the isolated target directory
`/home/shoemoney/.cache/squad-free-prd-finalization-target`, with the compiler
wrapper disabled. Every Cargo invocation uses the shared dev4 lock, 16 jobs and
nice priority 10. The earlier shared-target run produced incompatible protocol
metadata (a supposedly missing unconditionally exported `free_quota` module);
only `validation/final-*.log` records are authoritative for the final source.
Earlier logs retain the investigation, including a superseded Nancy UI approach
and test compile errors corrected before final verification.

The retained-input fixture is a projection of accepted definition/version and
must-have-log artifacts needed by the protocol validator. It is not a frozen
full provider prompt or a rejected reply. Its test confirms all eight additions
can receive explicit reject decisions and that omitting a decision still fails.

Final isolated checks passed (six tests):

- `diagnostics_tests`: rejecting-check visibility and bounded cutoff diagnostics (2).
- `revision_exhaustion_saves_last_good_version_and_keeps_failure`: two revision-failure scenarios plus finalization exhaustion; validated version preserved and missing stage named.
- `retained_rehearsal_input_allows_explicit_rejection_without_weakening_guards`: actual retained accepted material; all decisions required.
- `exhausted_revision_author_fails_over_and_preserves_completed_critiques`: actual router publishes the reason before retry; completed critiques and accounting preserved.
- `revision_failure_stays_visible_while_retry_timer_restarts`: actual session reducer sequence, reason and cancellation guidance visible at 80×24 and 120×36; no stale error and notice clears on completion.

`cargo fmt` passed for the three changed crates. `cargo clippy` passed for those
crates with all targets and warnings denied. Independent read-only review found
no blocking source issue in the final notice approach. Credential-prefix scan
found zero matches in task artifacts/fixtures. Free requests used: **0**; paid
requests: **0**; no key fetched. Boost remained 0. See `validation/summary.json`.

The original rejection cause, real rejected-output regression, bounded recovery
menu/retained-finalization dispatch and live stage replay remain **blocked** by
the missing original outputs/state and the outstanding owner hook above.
