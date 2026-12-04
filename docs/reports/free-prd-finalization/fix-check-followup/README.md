# PRD fix-check follow-up

Offline follow-up to `review/v1.0.0-readthroughs` / `fix-check-prd.md`, problems 1–5. No key was retrieved and no real provider request was made in this follow-up. The retained Journey A used 83 of the authorized 130 free requests, $0; it is proof of that older successful run, not real-provider proof of these later failure paths.

The original c1 rejection cause is still unproven because its eight bodies were deleted. The retained rerun finalized on its first attempt. The sparse finalization validator and prompt were not loosened. This change closes the observed persistence, cancellation, input replay and resource-limit defects so the next rejection can be diagnosed.

## Shared quota definition and base

This branch carries quota-core through `1fdcab2d0d2a5fc28814ee9fc7ea42499441fd97`, merged at `585ce03ee7bd`, and spend-admission through `fda1e2d4456612c9ee947393179a35a30d7516a1`. Integrate spend-admission, then quota-core, then this branch. Newer quota-core commits fetched during this follow-up are not silently included.

The owned PRD seat collector and retained-merge collector both call the canonical reset-independent `squad_protocol::free_quota::is_allowance_refusal`. The fetched quota-core retained-merge collector uses that same predicate. The all-seat and mixed offline cases retain original models, pause on no-reset refusals, resume after the saved reset/fallback barrier, and preserve once-only positive receipts. Conservative unknown holds for sent calls without receipts remain unknown, rather than becoming fictional $0 receipts.

Definition check after fetching quota-core `a06b787d0`: `prd_seat_recovery::failed_seats` calls `is_allowance_refusal` at `crates/squad-core/src/router/prd_seat_recovery.rs:114`; the local retained-merge query calls it at `crates/squad-core/src/router/bass_ackwards_prd.rs:2541` (line numbers shift with the pending human-checkpoint work); fetched quota-core uses the same helper at `crates/squad-core/src/router/bass_ackwards_prd.rs:2022`. The helper is public at `crates/squad-protocol/src/free_quota.rs:82`.

No owned PRD failure collector inserts an allowance-refused model into a failed-model set. Genuine earlier failures remain excluded. Chain cancellation is also not model failure.

The executor owner's defensive terminal-metadata route is outside this lane: `crates/squad-core/src/router/executor.rs`, `terminal`, immediately before its PRD failed-model insertion. Recognized allowance pauses bypass it. If that fallback route can receive allowance errors, the exact additional condition is:

```rust
&& !squad_protocol::free_quota::is_allowance_refusal(failure)
```

No edit to that owner’s file was made here.

## Private rejected-output evidence

Every completed Merge/Finalize reply rejected by JSON/schema, references, semantics, prose allowance or core quality is archived, including exhausted last attempts. Visible incomplete output on transport failure is archived too, with no invented finish reason. The archive precedes any repair decision; failure to authorize repair cannot drop it.

Evidence stays under the session's own `rejections/prd/` folder. Each record names the work, physical model, attempt, validation layer, finish reason, original byte length and full exact rejection rules. Reply and rule text are bounded separately to 64 KiB with explicit truncation flags. Directories are private 0700 and files 0600; descendant symlinks are refused. Existing trusted OS ancestor aliases are supported. Credentials are redacted. Archive failures are stated explicitly.

Raw reply bodies are never copied into session error events, exported PRDs, or this report. Events retain the local evidence path and full rules. The screen gives the plain-language explanation; the saved partial’s Failure details retains exact checks and local evidence pointers.

## Durable chain resource blocks

Defaults: 100 provider request authorizations and 60 minutes elapsed per explicitly approved block. One budget follows the original saved question through all guided stages and retained retries. New stages do not reset either counter. The budget is durable in the session database, including its deadline and consumed total.

A gate runs at each transport `AttemptStarted` yield before polling the HTTP call. Transparent optional-parameter and rate retries need another authorization. No POST is sent after the ceiling. A runtime deadline and engine maintenance also enforce elapsed expiry during automatic work and waits. Local checking and saving can finish after the stop without another model request.

The stop names used requests, the ceiling and elapsed time. It keeps saved results and PRD checkpoints and offers:

1. **q / Esc / Enter — Keep saved work and stop (recommended).**
2. **r — Explicitly approve 100 more requests for 60 minutes in the chosen price class.** This renews resources only; the actual retained retry is another deliberate decision with its existing quote/approval.
3. **v — Inspect saved work**, with a way back to the choices.

An acknowledgement never starts a retry. Pending, rejected and out-of-order feed/ack states preserve safe choices. Paid work is never selected by renewal or Enter. Original spend caps and explicit paid quote approval still apply. Provider request authorizations are conservative: a cancellation between authorization and network dispatch can use a slot without sending a POST. Catalog/readiness/setup calls outside the guided chain are outside this resource budget.

Cancellation settles an unsent admitted attempt at known zero, leaves sent unknown charges conservative, and avoids reporting a second failure against its already fenced lease. Retained cancelled seats keep their original binding; genuine failed seats still use bounded replacement.

## Exact Finalizing replay and partial completion

Finalizing now checkpoints the original material and rendered composition before dispatch, like the other recovered PRD phases. Retained quoting and allocation consume that frozen input without rebuilding a projection or reading changed templates. Accepted sibling artifacts remain byte-identical.

Saved incomplete PRDs name missing work prominently, record session/room/PRD identities and the data directory, and include a shell-quoted reopen command when the CLI session layout proves it. Legacy stores get the existing import/resume command; mismatched nonstandard layouts say why a command cannot safely be inferred. The numbered choices cover free retry, deliberate paid quote review, and keeping the partial. Full retained causes and private evidence paths appear under Failure details instead of being lost at 120/240 characters.

## Scope

The analyst’s ranked changes 1 and PRD portion of 3 are implemented, along with the owned PRD/Nancy diagnostics and effective deadline work in rank 5. Rank 2 (one-round Nancy default), rank 4 (retained Tournament judge retry), and replacement-policy changes in other owners’ Patch/Nancy/Tournament paths are not implemented here. Whole-chain limits now prevent those paths multiplying requests or elapsed automatic work indefinitely.

## Verification

Final focused checks and red controls are recorded below after the integrated run. All requests in those tests use loopback fakes and do not consume the real allowance.
