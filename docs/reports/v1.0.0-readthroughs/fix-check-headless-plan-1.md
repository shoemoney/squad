I’ll review the full diff on this branch and then inspect the relevant files for the two behaviors.

verdict CHANGES NEEDED

defects:
1. `crates/squad-cli/src/plan.rs:212` — threshold check converts the approved ceiling from integer microdollars back to f64 USD (`maximum as f64 / 1e6 > self.threshold_usd`). This contradicts the stated invariant that cap arithmetic stays in integer microdollars with no rounding up. Scenario: fractional `SQUAD_DEBATE_CONFIRM_USD` near a quote boundary. Proposed test: add a boundary case in `plan_confirmation.rs` with `threshold_usd = 1.234567` and quotes `1234567` / `1234568` microdollars, verifying the exact integer boundary is respected.
2. `crates/squad-cli/src/plan.rs:592,602,626,641,656,672` — the `latest()` calls that locate required events after a successful `wait()` are not wrapped with `stage_failure()`. A missing artifact therefore reports bare `NOT_READY` without naming the stage. Scenario: an offline regression or corrupted room where a stage reaches terminal state but the expected artifact event is absent. Proposed test: drive `execute`/`follow` with a mock room that succeeds `wait()` but omits the artifact, asserting the error message contains `"Planning stopped during <stage>"`.
3. `crates/squad-cli/src/plan.rs:318` — `stage_failure()` prefixes the stage and export/reopen hints but does not include the saved `ErrorCode` in the human-readable message. The code lives only in the `RoomError` struct, so terminal stderr output does not "name" the saved error code. Scenario: a user reading the headless plan failure in a terminal. Proposed test: assert that the rendered human error (via `explain::human` or directly on `stage_failure`'s output) contains the error code string.

verified

