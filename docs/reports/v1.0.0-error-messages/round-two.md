# Error presentation: second pass

Read the independent check of `2170d6686` before editing. This report supersedes the first pass's completion claim. Protected handoffs are outstanding work, not shipped fixes. Reachability was checked from the executable, Output event/record writers, doctor result reports, session listing stderr, proof reports, startup widgets, persisted agent failures and both live/offline export entry points.

## Worst 25: conservative surface count

**7 GOOD, 13 partial, 4 untouched/protected, 1 withheld.** This is a source-and-test assessment of the described groups, not a fresh census of all 2,226 templates or a claim that the release is complete.

| Rank | State | Evidence or remaining owner work |
|---|---|---|
| 1 | GOOD | Missing-key setup/doctor/exit choices retained. |
| 2 | GOOD | Rejected/malformed key repair retained; startup checks now retain rejected-key cause. |
| 3 | GOOD | Actual picker, startup recovery screen, help and CLI model rows have nonspending recommendations; paid rechecks require approval. |
| 4 | Partial | Nested errors and shared exports sanitized; legacy raw TUI session replay remains protected. |
| 5 | Partial | Timeout/disconnection/unsent distinct; proof receipts authoritative. Protected plan/send lose some dispatch/receipt metadata. |
| 6 | Partial | CLI Edit/Cancel preferred; both TUI menu renderers label Cancel. Shared router/MCP authority remains protected. |
| 7 | GOOD | CLI input repairs no longer switch plan into send; guided file read/size/encoding/empty failures offer local repair, paste and exit. |
| 8 | Partial | Typed OS causes mapped, retained PRD path kept, TUI save safe. Protected plan copy error discards IO kind. |
| 9 | Partial | Listing bypasses closed; JSON has no stray stderr; cause, session identity and store location retained where supplied. Store schema/migration typing remains with owner. |
| 10 | Withheld | No public finding/location; no invented result. |
| 11 | Partial | Shortcut vs model-name failure separated, setting reference retained; model-cache/doctor text safe. MCP explicit-ID wording remains protected. |
| 12 | Partial | CLI retains validated needed/remaining/limit amounts and nonspending repair; shared router recommendation still protected. |
| 13 | Partial | Receipt, forecast, price ceiling and future-price causes separated; TUI uses authoritative unknown-call count. Accounting owner must preserve typed origins. |
| 14 | Partial | CLI and terminal failure cards preserve required-format/timeout distinctions and recommend evidence review; protected plan still collapses error codes. |
| 15 | GOOD | Every catalog/model-description fallback keeps provenance plus labelled local inspection, repair/refresh and exit. |
| 16 | Partial | Main retains selected session and same-session inspection command; protected send must carry request/receipt totals on early exits. |
| 17 | Untouched/protected | MCP report save failure; exact handoff below. |
| 18 | GOOD | 403 access cause retained; legacy explain adapter corrected too. |
| 19 | Untouched/protected | MCP HTTP middleware empty responses; exact handoff below. |
| 20 | GOOD | Unsupported installer correction and counterfactual tests retained from first pass. |
| 21 | Untouched/protected | Installer download/checksum/install errors; exact handoff below. |
| 22 | Untouched/protected | Setup external-command failures; exact handoff below. |
| 23 | Partial | Runtime/panic/room reader causes safe; genuine OS detail remains bounded rather than exposed. Protected startup authorities still need receipt context. |
| 24 | Partial | CLI matches shared `Run not found.`; MCP task/preview identity distinctions remain protected. |
| 25 | Partial | Recursive typed/legacy error and export boundaries cover stored contract diagnostics; lower store/migration and protected MCP paths remain owner work. |

## Bypass disposition

- Executable argument parsing now uses `failure::arguments`, including the 12-quote validation, before the protected legacy exiting helper can run. Human and JSON failures withhold rejected values. Generated help/version are intentional nonfailures. `args.rs::validated` has no remaining executable caller; its library API is frozen for its owner.
- Doctor assembles internal checks, then `diagnostic_report` translates every FAIL block before a human/JSON command result is written. Successful checks remain facts. Configuration constraints and setting references, invalid environment syntax, missing HOME, unwritable data, model cache and store errors remain distinct.
- Session discovery uses boundary notices/failures. JSON listings suppress stderr diagnostics and retain damaged metadata. Main's advisory writer notices also use the boundary; owned JSON lifecycle/list records use Output.
- Protected send's partial model check calls use the now-safe shared `PingResult::line`; JSON per-model details preserve failure causes and omit responses/readiness internals. Its free-quota early return uses the now-labelled shared `free_quota::line`. Early request/receipt accounting still requires its owner.
- Catalog proof failures use typed transport/receipt presentation, with known, unknown and proven-unsent cost states. Cached model reports recommend catalog inspection, never a room open/scan. Shared catalog fallbacks have labels.
- Tune incomplete/unreadable notices use the boundary. A panic hook covers runtime, task and broken-output panics without reflecting panic payloads. The hook cannot infer a more specific cause or receipt it was never given.
- Recursive Output sanitization handles WorkState/debate/contest errors, JSON encoded inside error strings and legacy provider metadata. Root errors/refusals have a private writer after formatting so their recovery inventory is not mistakenly reclassified.
- New persisted agent failures carry local classifications, status and validated quota reset facts, not provider bodies. Both export entry points additionally sanitize historical records, provider sections and late source appendices. Shared exports retain the plain cause and event/work/contest reference; raw technical appendices are omitted. Internal stored business data is not silently rewritten by an export.
- Bus logs and verbose logs redact other key-shaped values and Bearer tokens as well as configured credentials; reflected structured/escaped request bodies are withheld. Technical detail lines contain codes/statuses/references, never upstream bodies.

`failure_source_guard.rs` is a **source-level guard**, not a runtime proof. A reviewed manifest freezes existing output and return sites throughout CLI (including protected files), excluding only failure.rs. New or changed risky lines fail; existing typed propagation/informational output and the protected server sites are explicit baseline, not an automatic declaration of safety. The test never refreshes its manifest itself. It detects new raw error prints and Err/return/map_err/ok_or sites; it does not replace review of changes to data flowing through an existing call.

Every recommended choice added in this pass was reviewed: local inspection/edit, account/settings/usage review, evidence export or leaving. No recommendation submits a new generation or repeats a rejected key. Other choices explain when a later call can cost money. Shared unknown-charge wording comes from `public_failure::UNKNOWN_CHARGE`; a reconciled usage total takes precedence over an error record without a receipt. The startup accounting reader accepts the new proven-unsent sentence and the legacy marker, preserving zero cost for an unsent attempt.

## Exact protected-owner handoffs

Locations below are unchanged source locations from the checker unless a symbol is given. Commands with `{session_id}`/`{run_id}` must use the actual retained identifier, never parse provider prose. Each block ends with an exit and a nonspending recommendation.

- `crates/squad-cli/src/args.rs:627–663`, library `exit_argument_error`: main no longer calls this bypass. For other consumers use: `The command could not be used with these arguments.\n1. Recommended: inspect accepted options: squad --help\n2. Correct the arguments locally.\n3. Exit; no work started.` Preserve the specific static ErrorKind cause, not rejected values; generated help/version stay separate.
- `crates/squad-cli/src/send.rs:419,467,512,566`: before quota/interrupt/closed-feed return, carry request ID, selected session ID, known cost, unknown-call count and dispatch state. Feed text: `The room feed closed; accepted work may still have run.\n1. Recommended: inspect this session and provider usage before another call: squad -r {session_id} export room; https://openrouter.ai/activity\n2. Keep the saved session for later recovery.\n3. Exit; keep completed work.` Append the shared unknown-charge text only when final receipts are missing; otherwise print known cost. For Ctrl+C: `Stopped waiting; already started provider calls may still finish.` with the same choices. The shared model-check/free-quota wording is fixed here; these metadata exits remain protected.
- `crates/squad-cli/src/plan.rs:156–174`: preserve ErrorPayload code/status/safe hint/work ID rather than collapsing all failures into PROVIDER_ERROR; handle feed closure as terminal failure, not a loop. Use the send closed-feed/interrupt blocks above with the actual session. Required-format cause: `The model returned an answer that did not match the required format.` Timeout cause: `The provider timed out before completing the reply.` Both recommend retained evidence first. `plan.rs:309`: preserve IO kind and original PRD location; text `The completed PRD could not be copied to the requested output destination; its original file is kept.\n1. Recommended: inspect the retained PRD at {saved_path} and copy it to a writable destination.\n2. Repair the destination and retry only the copy.\n3. Exit; do not generate another PRD.` The CLI now retains the provided saved path, but cannot recover a discarded IO kind.
- `crates/squad-cli/src/mcp/mod.rs:32,49,63`: recursively format nested ErrorPayloads and failures before serialization. Catalog cause must match CLI: `Could not reach OpenRouter to load the model list.` For malformed catalogs: `OpenRouter returned a model catalog that could not be read safely.` Add `1. Recommended: inspect connection/account settings: squad doctor --online\n2. Edit model settings locally using squad catalog.\n3. Disconnect; keep saved work.` For alias/ID mismatch use `This connection requires an explicit current model ID; a configured shortcut is not an explicit ID.` with catalog inspection recommended, local ID repair, disconnect. Never reflect upstream diagnostics. The legacy 403 adapter in explain.rs is fixed here.
- `crates/squad-cli/src/mcp/backend/modes.rs:450` (fourth original WRONG, already sent to owner): `This selection needs at least {min} distinct configured members, with no duplicates or unconfigured names.\n1. Recommended: inspect this room's configured members and select distinct names.\n2. Edit the selection locally before requesting a fresh preview.\n3. Stop; this submission started no work.`
- `crates/squad-cli/src/mcp/backend/modes.rs:737,766,771`: `The review ran, but its report was not saved.\n1. Recommended: recover the retained run {run_id} without running the review again.\n2. Repair the output folder and retry only the save.\n3. Finish; keep the run and its usage records.` Carry accounting before offering another generation.
- `crates/squad-cli/src/mcp/http.rs:303,312,315,334`: respectively give the true guarded cause (Host rejected at :303, Origin rejected at :312, queries rejected at :315, server authorization absent/invalid at :334). Exact reusable choices: `1. Recommended: correct the MCP client URL and its server-authorization configuration.\n2. Inspect connection options: squad mcp --help\n3. Disconnect; no new model work started.` First sentences: `This MCP endpoint does not accept URL query parameters.`, `This MCP request uses a Host the server does not accept.`, `This MCP request comes from an Origin the server does not accept.`, `The MCP server credential is missing or was refused.` Do not call an MCP credential an OpenRouter key.
- `crates/squad-cli/src/mcp/backend.rs:57,63`, `mcp/tasks.rs:127`: use the exact missing object: `Run not found.` at backend :57, `The cost estimate has expired.` at backend :63, and `This task identifier is unknown in this connection or its saved result has expired.` at tasks :127. Then `1. Recommended: inspect saved history and use its exact identifier.\n2. Select the intended session before requesting another preview.\n3. Stop; keep saved work.` A new review is never the recommended recovery.
- `crates/squad-tui/src/session.rs:778` and `app.rs` error-notice/replay branches: do not put historical provider bodies into phase notices. Format typed/sanitized ErrorPayload first, preserving work/session references. Timeout `The provider timed out before completing the reply.`; disconnected `The connection dropped before the reply completed.`; generic legacy `The provider could not complete this reply; it supplied no recognized failure classification.` Then `1. Recommended: inspect retained evidence and F7 usage before another call.\n2. Edit model settings; new calls may cost money.\nEsc: leave; keep completed work.` Use shared unknown-charge wording only if receipts are missing. Allowed TUI startup, save, guided input, failure cards, menus and money notices were fixed in this pass.
- Shared router `crates/squad-core/src/router/mod.rs:138,171`: mark Edit or Cancel recommended; Submit/RaiseLimit can start paid work and must not be the recommendation. Keep the exact needed/remaining/limit amounts. Lower store owners (`squad-store/src/{accounting,work,schema,writer}.rs` and migrations) must preserve typed missing-price, price-ceiling, forecast and receipt failures instead of collapsing them before presentation. Safe first sentences are in public_failure::cost_cause; recommendation: inspect the relevant saved pricing/receipts, alternate local repair without submission, exit with files kept.
- Protected core tournament forfeit builders: carry transport code/status, work reference and receipt state. An untyped `error` reason cannot truthfully be labelled a format failure; this pass uses the cautious provider classification, with specific timeout when reasonCode supplies it.
- `install.sh:466` download: `The release archive could not be downloaded.\n1. Recommended: inspect the release name and network connection before rerunning this installer.\n2. Download the matching published release manually after checking its platform.\n3. Exit; nothing was installed.` `:473` checksum: `The downloaded archive did not match the published checksum.\n1. Recommended: discard this archive and inspect the published release/checksum before downloading again.\n2. Report the release name and platform without private data.\n3. Exit; do not install this archive.` `:485` install/move/chmod: `The verified program could not be installed in the destination folder.\n1. Recommended: inspect destination permissions and free space.\n2. Choose a writable install directory and retry only installation.\n3. Exit; keep the verified download.` Capture subprocess stderr privately rather than leaving raw output visible. Musl/glibc source routes must qualify supported prerequisites; do not promise setup works universally.
- `setup.sh:61,128,141,208`: add a step-aware trap around the actual package-manager/source/build/install steps, with no raw stderr. First sentence: `Setup could not complete {step}; previously completed steps are kept.` Choices: `1. Recommended: inspect the prerequisites for {step} and repair that dependency.\n2. Follow the documented manual build steps for this supported platform.\n3. Exit; keep existing files.` Substitute a fixed public step name, never an arbitrary failed command/request. Installer owner must test each injected failing subprocess.

## Validation

Final checks on the implementation:

- Protocol: 90 library tests passed; agents: 57 library tests passed (serial fixture execution).
- Core: 156 library tests and all 12 export tests passed, including ordinary snapshot verification. The wider run found an unsent-cost accounting dependence on the old display string; the compatibility fix passed its specific regression and then the full scoped run.
- TUI: 85 library tests and 33 terminal-state tests passed. Actual rendered startup recovery, cancelled/failed cards, input files, safe saves, money notices and recovery menus are exercised.
- CLI: 263 tests passed across the scoped library/integration targets (147 library plus 116 integration). The boundary target was rerun after correcting its old missing-file assertion to require the more specific cause. All other targets passed on the same final production code, including generated CLI reference and ordinary snapshot verification. Tests exercise each private-data probe in normal/verbose output, nested records, executable argument failures and saved files; input tests include UTF-8 split at the size boundary.
- Direct rustfmt --check on every changed Rust source/test and git diff --check passed. The protected-file audit passed; no protected source was edited in this pass.
- Source guard counterfactual: reviewed current sources pass; injecting a new raw error print or unformatted return makes the guard fail. The probe is removed afterwards.

 No Docker daemon or workspace-wide test was started. Cargo commands wait for both CI Runner.Worker and active cargo test/build/clippy, use nice -n 15 and an external target folder with four build jobs. Source guard is reviewed explicitly; snapshots are inspected before ordinary verification.

## Files touched in this pass

Existing files (relative to this checkout):

- `CHANGELOG.md`
- `crates/squad-agents/src/agents/mod.rs`
- `crates/squad-agents/src/catalog/mod.rs`
- `crates/squad-agents/src/openrouter.rs`
- `crates/squad-agents/src/openrouter/rejection.rs`
- `crates/squad-cli/src/buslog.rs`
- `crates/squad-cli/src/catalog.rs`
- `crates/squad-cli/src/doctor.rs`
- `crates/squad-cli/src/explain.rs`
- `crates/squad-cli/src/export.rs`
- `crates/squad-cli/src/failure.rs`
- `crates/squad-cli/src/logging.rs`
- `crates/squad-cli/src/main.rs`
- `crates/squad-cli/src/material.rs`
- `crates/squad-cli/src/models.rs`
- `crates/squad-cli/src/output.rs`
- `crates/squad-cli/src/presentation.rs`
- `crates/squad-cli/src/sessions.rs`
- `crates/squad-cli/tests/cli_surface.rs`
- `crates/squad-cli/tests/commands.rs`
- `crates/squad-cli/tests/configuration.rs`
- `crates/squad-cli/tests/failure_boundary.rs`
- `crates/squad-cli/tests/models.rs`
- `crates/squad-cli/tests/output.rs`
- `crates/squad-cli/tests/send.rs`
- `crates/squad-cli/tests/snapshots/send__partial_failure_preserves_successes_and_exact_event_schema.snap`
- `crates/squad-core/src/export/bass_ackwards_prd.rs`
- `crates/squad-core/src/export/mod.rs`
- `crates/squad-core/src/ping.rs`
- `crates/squad-core/src/resolution.rs`
- `crates/squad-core/src/room.rs`
- `crates/squad-core/tests/export.rs`
- `crates/squad-core/tests/snapshots/export__debate.snap`
- `crates/squad-protocol/src/free_quota.rs`
- `crates/squad-protocol/src/lib.rs`
- `crates/squad-tui/src/guided.rs`
- `crates/squad-tui/src/help/recovery.rs`
- `crates/squad-tui/src/recovery.rs`
- `crates/squad-tui/src/save.rs`
- `crates/squad-tui/src/startup.rs`
- `crates/squad-tui/src/ui.rs`
- `crates/squad-tui/src/widgets/budget.rs`
- `crates/squad-tui/src/widgets/contest_status.rs`
- `crates/squad-tui/src/wizard.rs`
- `crates/squad-tui/tests/terminal_states.rs`

New files:

- `crates/squad-protocol/src/public_failure.rs`
- `crates/squad-cli/tests/failure_source_guard.rs`
- `crates/squad-cli/tests/failure_source_guard.manifest`
- `docs/reports/v1.0.0-error-messages/round-two.md`
