# Error-message fix lane

Inventory read from `origin/review/v1.0.0-readthroughs`, then checked against live call paths. The inventory's closing paragraph identifies the four WRONG groups as installer recovery, TUI access repair, TUI rate-limit reset, and MCP member eligibility. Doctor has an additional instance of the access misdiagnosis.

## Completed

- Installer unsupported-platform recovery no longer sends unsupported machines to `setup.sh`. Offline tests exercise FreeBSD and Linux ARM.
- TUI `help/recovery.rs::provider_repair`: HTTP 403 explains access, guardrails and limits, independently of HTTP 401. `wizard.rs` no longer promises a rate-limit reset.
- `squad-cli/src/failure.rs` is the CLI presentation boundary. Main command exits, `Output::error`, refusals, committed error events and debate/tournament forfeits use it. These are actual CLI paths: material ingestion returns into main; offline export returns into main; room/session initialization returns into main; accepted generation failures enter Output through send/event processing. No lower-crate diagnostic was rewritten merely because it appeared in the inventory.
- Provider, save, storage, model resolution, input and unusable-output families have plain causes, labelled choices, a recommendation and an exit. Details contain stable codes; upstream diagnostics and private request data are withheld. Error JSON preserves identifiers/codes and recovery action types, but excludes private drafts, provider messages and arbitrary recovery details.
- Missing and malformed first-run credentials and model-check reports get exact setup/doctor commands. Setup and doctor distinguish HTTP 401 and 403; whitespace inside a key is rejected before a network check. Partial model-check failures never claim that no model answered.
- Interrupted replies, interrupted startup checks and closed feeds say `Cost unknown`, explain calls without final cost, warn about new billable retries and link to OpenRouter activity. A refusal says no new provider charge is possible for that refused request. JSON usage totals explicitly state known versus unknown final cost. Existing known-cost summaries remain authoritative; the boundary cannot infer an individual receipt from a failed transport.
- CLI missing-result wording now starts `Run not found.` like MCP. Oversized material starts `Material exceeds the room input limit.` like MCP, with the separate 1 MiB file limit stated explicitly. Model aliases remain distinct from MCP's explicit-ID-only restriction.

## Exact owner handoffs

No protected source file was edited.

- `crates/squad-cli/src/mcp/backend/modes.rs:450`, replacing the `eligible selected members` formatting branch:

  `This selection needs at least {min} distinct configured members, with no duplicates or unconfigured names.\n1. Recommended: choose distinct members from this room and request a fresh preview.\n2. Inspect the room's configured members before choosing.\n3. Stop; this submission started no work.`

  The branch currently counts supplied names before proving eligibility. This is the fourth WRONG group and is protected by the lane ownership rule.

- `crates/squad-cli/src/mcp/mod.rs:52-63`: replace raw catalog resolution text with `Could not reach OpenRouter to load the model list.`; recommend `squad doctor --online`, offer `squad setup`, and allow disconnecting. CLI now uses that plain title; do not preserve `MODEL_RESOLUTION_FAILED` in the public message. The legacy `explain.rs:332` adapter still treats 403 as a bad key when deriving MCP fixes; use the same access/permissions/limits wording instead.
- `crates/squad-cli/src/mcp/http.rs:303,312,315,334`: replace empty authentication/Host/Origin/query responses with a plain connection-specific cause, recommended client URL/auth repair, connection help, and disconnect. MCP connection credentials must remain distinct from OpenRouter credentials.
- `crates/squad-cli/src/mcp/backend/modes.rs:737,766,771`: `The review ran, but its report was not saved.` Recommend recovering/exporting the retained run; offer repairing the folder and retrying only the save; allow finishing. Preserve accounting before offering new generation.
- `crates/squad-cli/src/args.rs:627-663`: the human Clap argument-error exit bypasses main and Output. Hook `failure::render(INVALID_COMMAND, ...)` here too, without reflecting rejected argument values. Keep Clap's generated help separate from the error message.
- `crates/squad-cli/src/send.rs:77-86`: partial startup checks still print `PingResult::line` directly in human mode; use a labelled failure presentation rather than printing the detail field. JSON startup checks are now sanitized by Output's record boundary.
- `crates/squad-cli/src/send.rs:512,566` and `plan.rs:85`: keep known cost and unknown-call counts alongside retained run/session identity. For feed closure use `The room feed closed; accepted work may still have run. Cost unknown: unknown counts calls without a final cost.` Recommend reopening the same session and inspecting history/OpenRouter activity before another submission; offer export and exit. Main now catches and translates the existing feed-closure error without editing these protected files.
- Terminal owners: `crates/squad-tui/src/session.rs:778` should use `The reply stopped before completion; accepted work may still have run.` with the same Cost unknown disclosure, retained-evidence review (recommended), model change and Esc. `ui.rs:242` / `widgets/budget.rs:84` should distinguish a missing future price from a missing final receipt. `save.rs:479` should say `The file was not saved. Keep the session and recover the result before generating more work.` with writable destination (recommended), save-only retry and Esc.
- Terminal missing-result owner, `crates/squad-tui/src/actions.rs:378`: use `Run not found.` with saved-history review (recommended), selecting another session and Esc. Setup/catalog fallback owners should retain fallback-list provenance rather than implying startup failed.
- Installer owner: the separate musl/glibc refusal branches still offer the source/setup route; review their platform-specific prerequisite guidance. `setup.sh` external-command failures need their own step-aware recovery boundary. These are outside the single authorized installer-message edit.

## Files touched

Existing files: `CHANGELOG.md`; `install.sh`; `scripts/test-installer-unit.sh`; `crates/squad-cli/src/{doctor.rs,lib.rs,main.rs,onboarding.rs,output.rs,wizard.rs}`; `crates/squad-cli/tests/{cli_errors.rs,commands.rs,configuration.rs,m6_output_safety.rs,onboarding.rs,send.rs}`; `crates/squad-tui/src/{help/recovery.rs,wizard.rs}`; `crates/squad-cli/tests/snapshots/send__noninteractive_preflight_never_confirms_or_admits.snap`; `crates/squad-cli/tests/snapshots/send__partial_failure_preserves_successes_and_exact_event_schema.snap`.

New files: `crates/squad-cli/src/failure.rs`; `crates/squad-cli/tests/failure_boundary.rs`; this report.

## Validation

- `bash scripts/test-installer-unit.sh`: 46 passed, including unsupported FreeBSD and Linux ARM.
- Counterfactual installer test: the updated tests fail against the original `d3577a5e9` installer on both Linux ARM and FreeBSD, proving the new assertions detect the old message.
- `bash -n install.sh`, direct `rustfmt --check`, `git diff --check`, and the protected-file audit: passed.
- `cargo test -p squad-cli --lib --test failure_boundary --test output --test cli_errors --test onboarding --test configuration --test m6_output_safety --test send --test commands --no-fail-fast --quiet`: 240 passed (145 library tests and 95 integration tests, including 16 boundary regressions). Final run used ordinary snapshot verification; the two changed snapshots were inspected before acceptance.
- `cargo test -p squad-tui --lib --quiet`: 77 passed, including the 403 cause and rendered rate-limit regressions.
- Every Cargo invocation waited for both CI and the other Cargo gate, then used `nice -n 15`, four build jobs, and `CARGO_TARGET_DIR=/home/shoemoney/squad-targets/flakes`. No workspace-wide test or Docker daemon was started.

Implementation and verification are complete for this lane. Protected-source handoffs above remain with their owners.
