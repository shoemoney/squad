# Squad 1.0 error-message inventory

Commit: `d3577a5e9319f14142c50640df45f8a8131453fe` (`origin/release-1.0.0` at checkout). Read-only review; no Cargo, build, setup script, installer, or application was run. The repository was not edited or pushed.

## Scope and counting

All six requested crates were searched recursively, including parser/validation, error enums and formatters, CLI output/argument handling, TUI notices/status/result/recovery/setup screens, MCP tool/task/HTTP boundaries, and both shell scripts. The test-support crate was searched too; its harness messages are excluded. [Search manifest](/home/shoemoney/squad-review5/searched.txt) records the 494 source/script files searched.

**Count unit: one exact source-text template per originating crate and grade**, with identical templates grouped and every discovered source location retained. Counts are a conservative source inventory, not incident frequencies or a claim that every validator string is shown during normal use. Lower-layer contract diagnostics are included because error enums/Display were requested and they can flow through error adapters; their row explicitly identifies the boundary trigger. Whether each individual internal validator is reachable in a shipping frontend was not established. Do not interpret 2,226 as 2,226 confirmed end-user screens.

Variables (`{error}`, `${mode}`, `%s`, shell `$variables`) are exact source placeholders, not invented observed values. `\n` is shown as a line break in tables. Some rows are message fragments composed by a formatter; dynamic pass-through rows describe the formatting contract because OS/library/provider text has no finite exact string list. Static search cannot enumerate all possible dependency-generated or provider-supplied text. Test assertions, demo-only FakeRoom material, model-only repair instructions, routine success/help strings, SQL and logging-only messages are excluded where identified.

**Important completeness limit:** every requested crate was searched, but this is not a fully proven inventory of *only and every* user-reachable message. The appendix retains conditional boundary diagnostics rather than silently claiming reachability. The source search/extraction artifacts remain alongside this report so the count can be audited.

## Counts by grade and origin

Grades apply to the text/presentation family at its documented boundary. RAW takes precedence over missing guidance; WRONG takes precedence when the proposed cause/repair is false. THIN includes truthful messages with useful repairs that still lack a labelled recommended choice. A preselected cursor (`>` or `selected:true`) is not a recommendation label. DEAD END requires no viable next step from the state, rather than just an omitted next-step sentence. No absolute dead end was established; empty HTTP bodies are RAW, and unreconstructable reports still allow preserving data, opening another session or exiting.

| Origin | GOOD | THIN | RAW | WRONG | DEAD END | Groups | Source sites |
|---|---:|---:|---:|---:|---:|---:|---:|
| install.sh | 0 | 37 | 3 | 1 | 0 | 41 | 42 |
| setup.sh | 0 | 15 | 2 | 0 | 0 | 17 | 17 |
| squad-agents | 0 | 103 | 31 | 0 | 0 | 134 | 164 |
| squad-cli | 3 | 356 | 18 | 1 | 0 | 378 | 430 |
| squad-core | 1 | 397 | 148 | 0 | 0 | 546 | 638 |
| squad-protocol | 0 | 155 | 511 | 0 | 0 | 666 | 720 |
| squad-store | 0 | 24 | 190 | 0 | 0 | 214 | 239 |
| squad-tui | 0 | 213 | 15 | 2 | 0 | 230 | 256 |
| **Total** | **4** | **1300** | **918** | **4** | **0** | **2226** | **2506** |

The four GOOD examples are the low-open-file warning (`squad-cli/src/resource_limits.rs:20`), paid-proof budget refusal (`squad-cli/src/catalog.rs:331`), no-working-judge repair (`squad-cli/src/wizard.rs:1707`), and damaged Tune lineage (`squad-core/src/export/tune.rs:77`). They name the issue, explicitly mark a recommended action, give alternatives, and permit leaving. Most remaining shared recovery surfaces need only a recommendation label plus cause-specific actions; technical diagnostics need translation as well.

## Worst 25, ranked by first-time exposure

Likelihood ranking is qualitative source-review judgment, not telemetry: normal first-run key/setup/model checks and the first reply/save come before rare stale-state/internal failures. Platform-specific findings rank below common supported-platform flows. A ranked item groups several inventory templates; do not add its rank count to the summary.

### 1. Missing first-run credential — THIN

**Raised/rendered:** [crates/squad-protocol/src/config.rs:289](crates/squad-protocol/src/config.rs:289); [crates/squad-cli/src/onboarding.rs:47](crates/squad-cli/src/onboarding.rs:47).

**Trigger:** Start without an OpenRouter key.

**Exact template(s):** `OPENROUTER_API_KEY is required. Add it to .env or the process environment.`

Setup adds a Fix line, but no recommended choice list.

**Suggested wording:** No OpenRouter key is configured. [1 Recommended: run squad setup] [2 Set a key manually] [3 Exit].

### 2. Rejected or malformed key — THIN

**Raised/rendered:** [crates/squad-cli/src/wizard.rs:56](crates/squad-cli/src/wizard.rs:56); [crates/squad-protocol/src/config.rs:292](crates/squad-protocol/src/config.rs:292).

**Trigger:** Paste an invalid key, or supply a placeholder/whitespace.

**Exact template(s):** `Key rejected; create or paste another key.`

Setup provides retry/quit controls elsewhere; the failure sentence does not explain which option is recommended.

**Suggested wording:** OpenRouter refused this key. [r Recommended: check a replacement key] [a Open key settings] [Esc Leave setup].

### 3. No usable models at startup — THIN

**Raised/rendered:** [crates/squad-tui/src/wizard.rs:1634](crates/squad-tui/src/wizard.rs:1634); [crates/squad-tui/src/startup.rs:1004](crates/squad-tui/src/startup.rs:1004).

**Trigger:** Enter setup with a key whose selected models all fail their checks.

**Exact template(s):** `None of the {answered_check} model{} Squad checked answered, so the room cannot open yet. | Model checks need attention: {} answered; {} failed.`

Retry, model selection and exit exist, but the selected action is not marked recommended.

**Suggested wording:** None of these models answered. [r Recommended: check again] [m Choose other models] [Esc Keep settings and leave].

### 4. Provider failure can quote upstream internals — RAW

**Raised/rendered:** [crates/squad-agents/src/agents/mod.rs:595](crates/squad-agents/src/agents/mod.rs:595); [crates/squad-agents/src/openrouter/rejection.rs:230](crates/squad-agents/src/openrouter/rejection.rs:230).

**Trigger:** Send a normal reply or contest request that the provider rejects.

**Exact template(s):** `{summary} (HTTP {status}): {provider_reason} | {target}'s provider rejected the request: {provider_reason}`

Provider prose may be an HTTP body, nested JSON, or reflected input; scrubbing control characters does not translate it.

**Suggested wording:** The provider could not complete this reply: {safe cause}. [1 Recommended: repair that cause] [2 Change model] [Esc Keep the draft].

### 5. Timeout or dropped stream leaves charge status separate — THIN

**Raised/rendered:** [crates/squad-agents/src/agents/mod.rs:569](crates/squad-agents/src/agents/mod.rs:569); [crates/squad-agents/src/agents/mod.rs:592](crates/squad-agents/src/agents/mod.rs:592).

**Trigger:** Start paid work; the model times out or stops sending activity.

**Exact template(s):** `The model ran out of time | {target} produced no output for {duration}. | {target} sent no provider activity for {duration}.`

The failed reply does not say whether the request was sent or the provider charge is known; retry can create another billable call.

**Suggested wording:** The reply timed out; a charge may still arrive. [1 Recommended: inspect usage before retrying] [2 Retry as a new call] [Esc Keep partial work].

### 6. Shared recovery selection is not a recommendation — THIN

**Raised/rendered:** [crates/squad-core/src/router/mod.rs:149](crates/squad-core/src/router/mod.rs:149); [crates/squad-tui/src/recovery.rs:520](crates/squad-tui/src/recovery.rs:520); [crates/squad-cli/src/mcp/mod.rs:63](crates/squad-cli/src/mcp/mod.rs:63).

**Trigger:** Submit a request refused before work starts.

**Exact template(s):** `Request cannot start as configured | 1. Choose different models | 1. Edit the draft and retry | Esc. Cancel; keep the draft`

TUI/CLI use > and MCP uses selected:true. Those mean selection; none says recommended.

**Suggested wording:** {Plain cause}. [1 Recommended: {specific repair}] [Esc Cancel; keep the draft].

### 7. Unreadable, oversized, empty, or non-UTF-8 input — THIN

**Raised/rendered:** [crates/squad-cli/src/material.rs:9](crates/squad-cli/src/material.rs:9); [crates/squad-cli/src/material.rs:21](crates/squad-cli/src/material.rs:21); [crates/squad-tui/src/guided.rs:628](crates/squad-tui/src/guided.rs:628).

**Trigger:** Use --file, stdin, or a guided plan path that cannot be read.

**Exact template(s):** `Cannot read input file | Input must be readable UTF-8 | Input exceeds 1 MiB | Input is empty | Cannot inspect that file.`

CLI generic INTERNAL_ERROR advice can suggest rerunning instead of correcting the file; guided file input has different limits and text.

**Suggested wording:** The input file could not be read as UTF-8 text within this limit. [1 Recommended: choose a readable text file] [2 Paste text] [Esc Cancel].

### 8. Save failure exposes OS text — RAW

**Raised/rendered:** [crates/squad-tui/src/save.rs:479](crates/squad-tui/src/save.rs:479); [crates/squad-core/src/export/bass_ackwards_prd.rs:491](crates/squad-core/src/export/bass_ackwards_prd.rs:491).

**Trigger:** Finish work, then save to a full, missing, or unwritable destination.

**Exact template(s):** `Could not save {path}: {error} | Could not save the PRD. Use /export bass_ackwards_prd {id}.\n{e}`

Specific permission/missing-parent branches help, but the fallback carries OS Display text; the generated result may already be billed.

**Suggested wording:** The result is retained, but the file was not saved. [1 Recommended: choose a writable destination] [2 Retry saving] [Esc Keep the result].

### 9. Session/storage opening errors carry low-level detail — RAW

**Raised/rendered:** [crates/squad-cli/src/sessions.rs:350](crates/squad-cli/src/sessions.rs:350); [crates/squad-cli/src/sessions.rs:373](crates/squad-cli/src/sessions.rs:373); [crates/squad-store/src/writer.rs:17](crates/squad-store/src/writer.rs:17).

**Trigger:** Resume a session with inaccessible database/WAL files or a damaged store.

**Exact template(s):** `Session {id} store is damaged or missing: {path}. Cause: {cause}\nFix: restore this store from backup, or run a bare squad to start a new session. | Cannot access session {id} database or WAL sidecars: {error}. Check their permissions and allow SQLite to recover the WAL, then retry.`

Some underlying errors pass through io::Error; the person must decide whether this is corruption, permissions or a lock.

**Suggested wording:** This session could not be opened: {safe cause}. [1 Recommended: {cause-specific repair}] [2 Open another session] [3 Exit; keep all files].

### 10. (held in the private copy)

### 11. Missing/retired model and alias resolution jargon — RAW

**Raised/rendered:** [crates/squad-agents/src/resolver.rs:250](crates/squad-agents/src/resolver.rs:250); [crates/squad-agents/src/resolver.rs:414](crates/squad-agents/src/resolver.rs:414).

**Trigger:** Use an obsolete model slug or an alias that cannot be resolved.

**Exact template(s):** `MODEL_RESOLUTION_FAILED catalog: {error} | MODEL_RESOLUTION_FAILED {variable}: alias {configured} has no validated concrete target`

CLI rewrites catalog failures, while model rows, JSON and MCP may retain diagnostic prefixes.

**Suggested wording:** This model name could not be resolved. [1 Recommended: choose a current catalog model] [2 Check connection/key] [Esc Keep settings].

### 12. Daily cap refusal needs an explicit recommendation — THIN

**Raised/rendered:** [crates/squad-store/src/accounting.rs:169](crates/squad-store/src/accounting.rs:169); [crates/squad-core/src/router/mod.rs:182](crates/squad-core/src/router/mod.rs:182).

**Trigger:** Approve a request whose reservation exceeds the remaining daily allowance.

**Exact template(s):** `This step may cost up to ${:.2}; ${:.2} is left of today's ${:.2} limit. Choose fewer or cheaper members, raise today's limit, or go back.`

Amounts and choices are useful; normal recovery still only preselects an action.

**Suggested wording:** This step exceeds today's remaining budget; no new work started. [1 Recommended: choose a smaller plan] [2 Review a higher limit] [Esc Go back].

### 13. Unknown price versus unknown final charge — THIN

**Raised/rendered:** [crates/squad-cli/src/explain.rs:105](crates/squad-cli/src/explain.rs:105); [crates/squad-tui/src/ui.rs:242](crates/squad-tui/src/ui.rs:242); [crates/squad-cli/src/diagnostics.rs:15](crates/squad-cli/src/diagnostics.rs:15).

**Trigger:** Use an unpriced model or lose a receipt after work starts.

**Exact template(s):** `Cost unknown · Esc dismiss · F7: reserves and pending calls | wait for pending receipts to settle, or choose models with published prices; raising the daily cap does not fix missing prices.`

COST_UNKNOWN covers two different decisions: cannot quote a future call and cannot settle an already-started call.

**Suggested wording:** {No price is available / this call has no final receipt}. [1 Recommended: {choose a priced model / inspect pending usage}] [2 Wait] [Esc Keep work].

### 14. Model produced unusable output — THIN

**Raised/rendered:** [crates/squad-agents/src/agents/mod.rs:568](crates/squad-agents/src/agents/mod.rs:568); [crates/squad-tui/src/widgets/contest_status.rs:224](crates/squad-tui/src/widgets/contest_status.rs:224).

**Trigger:** Run a contest whose answer/ruling fails format validation after repairs.

**Exact template(s):** `The answer did not match the required format | The judge could not return a usable decision.`

Human summaries help, but retries, forfeits and charge status are not explained together or explicitly recommended.

**Suggested wording:** The model returned an unusable answer; usable evidence is kept. [1 Recommended: review partial evidence] [2 Try other models; new calls may cost money] [Esc Finish here].

### 15. Public catalog fallback hides the repair decision — THIN

**Raised/rendered:** [crates/squad-agents/src/catalog/mod.rs:159](crates/squad-agents/src/catalog/mod.rs:159); [crates/squad-agents/src/catalog/mod.rs:166](crates/squad-agents/src/catalog/mod.rs:166).

**Trigger:** Open setup while the downloaded model list is missing, unreadable or too large.

**Exact template(s):** `Model list is too large. Using {copy} list. It may be out of date. | Could not {verb} models. Using this version's list. It may be out of date.`

Continues with a fallback, but does not label how to refresh, continue knowingly, or leave.

**Suggested wording:** The current model list could not be loaded; using {included/saved} data. [1 Recommended: retry refresh] [2 Continue with this list] [Esc Leave].

### 16. Closed room feed after acceptance — THIN

**Raised/rendered:** [crates/squad-cli/src/send.rs:566](crates/squad-cli/src/send.rs:566).

**Trigger:** Send work successfully, then lose the room event feed before completion.

**Exact template(s):** `Room feed closed before request completion.`

No outcome or charge reconciliation instructions accompany the failure; a blind repeat can be a new submission.

**Suggested wording:** The room feed closed; accepted work may still have run. [1 Recommended: reopen this session and inspect history/usage] [2 Export it] [3 Exit].

### 17. MCP report persistence fails after generation — THIN

**Raised/rendered:** [crates/squad-cli/src/mcp/backend/modes.rs:737](crates/squad-cli/src/mcp/backend/modes.rs:737); [crates/squad-cli/src/mcp/backend/modes.rs:766](crates/squad-cli/src/mcp/backend/modes.rs:766); [crates/squad-cli/src/mcp/backend/modes.rs:771](crates/squad-cli/src/mcp/backend/modes.rs:771).

**Trigger:** Complete a direct review but fail to create/write/flush squad-mcp-reports.

**Exact template(s):** `Cannot create squad-mcp-reports; check directory permissions and retry. | Cannot save report; check directory permissions. | Could not finish saving report.`

The error options build a new review call; they do not offer a first-class save-only retry or include the completed cost envelope.

**Suggested wording:** The review ran, but its report was not saved. [1 Recommended: recover/export the retained run] [2 Repair the folder and retry saving] [3 Finish].

### 18. HTTP 403 is misdiagnosed as a bad key — WRONG

**Raised/rendered:** [crates/squad-tui/src/help/recovery.rs:330](crates/squad-tui/src/help/recovery.rs:330); [crates/squad-cli/src/doctor.rs:400](crates/squad-cli/src/doctor.rs:400).

**Trigger:** Receive HTTP 403 for a guardrail, account budget or permissions policy.

**Exact template(s):** `Fix the rejected key before starting again. Run squad doctor, correct the configured key, then return to this retained result.`

ProviderFailureKind distinguishes these causes, but this helper switches only on 401|403; doctor similarly tells the person to replace the key.

**Suggested wording:** OpenRouter refused access: {classified cause}. [1 Recommended: {policy/budget/key repair}] [2 Change model] [Esc Keep the result].

### 19. MCP HTTP failures return a code with no words — RAW

**Raised/rendered:** [crates/squad-cli/src/mcp/http.rs:303](crates/squad-cli/src/mcp/http.rs:303); [crates/squad-cli/src/mcp/http.rs:312](crates/squad-cli/src/mcp/http.rs:312); [crates/squad-cli/src/mcp/http.rs:315](crates/squad-cli/src/mcp/http.rs:315); [crates/squad-cli/src/mcp/http.rs:334](crates/squad-cli/src/mcp/http.rs:334).

**Trigger:** Connect with wrong Host/Origin, a query string, or invalid/missing bearer/OAuth credentials.

**Exact template(s):** `403 + empty body (Host/Origin); 400 + empty body (query); 401 + WWW-Authenticate + empty body (authentication).`

These bypass structured tool-error recovery entirely. The client has no plain cause or choice payload.

**Suggested wording:** MCP connection refused: {safe cause}. [1 Recommended: correct client URL/authentication] [2 Read connection help] [3 Disconnect].

### 20. Installer sends unsupported ARM users to another rejection — WRONG

**Raised/rendered:** [install.sh:194](install.sh:194); [setup.sh:80](setup.sh:80).

**Trigger:** Run the installer on Linux ARM or another unsupported target, then follow its source-build command.

**Exact template(s):** `Squad has no prebuilt release for $1 on $2. … To run it anywhere else, build from source: git clone https://github.com/$REPO && cd squad && ./setup.sh`

setup.sh supports only macOS arm64 or Linux x86_64; the offered universal recovery rejects Linux ARM before building. A manual source route exists, so this is not an absolute dead end.

**Suggested wording:** No supported installer exists for this platform. [1 Recommended: use a supported machine] [2 Follow platform-specific manual build instructions] [3 Exit; nothing installed].

### 21. Download/checksum/install failures lack recommended options — THIN

**Raised/rendered:** [install.sh:463](install.sh:463); [install.sh:470](install.sh:470); [install.sh:482](install.sh:482).

**Trigger:** Install with a broken download, bad checksum or unwritable install directory.

**Exact template(s):** `download failed: $url/$archive. Check your connection/proxy and the release tag at https://github.com/$REPO/releases; retry with --version <tag>. Nothing was installed; any existing copy was kept.`

The installer protects existing copies and gives repairs; choices are prose rather than a labelled recommended list. curl/tar can also print raw stderr first.

**Suggested wording:** The download could not be installed; your existing copy is kept. [1 Recommended: retry this release] [2 Select a trusted tag or writable folder] [3 Exit].

### 22. Setup external-command failures bypass product guidance — RAW

**Raised/rendered:** [setup.sh:61](setup.sh:61); [setup.sh:128](setup.sh:128); [setup.sh:141](setup.sh:141); [setup.sh:208](setup.sh:208).

**Trigger:** Prepare a machine and hit sudo/package-manager/network/rustup/build failure.

**Exact template(s):** `{external program stderr}; set -e stops the script.`

No common failure trap prints what setup completed, the repair choices, or a safe resume/exit instruction. No commands were executed for this review.

**Suggested wording:** Setup stopped during {step}; prior changes are kept. [1 Recommended: repair {safe cause} and rerun] [2 Read manual prerequisites] [3 Exit].

### 23. Async/runtime startup exposes diagnostics and wrong generic repair — RAW

**Raised/rendered:** [crates/squad-core/src/room.rs:162](crates/squad-core/src/room.rs:162); [crates/squad-cli/src/main.rs:120](crates/squad-cli/src/main.rs:120); [crates/squad-core/src/bus/in_process.rs:23](crates/squad-core/src/bus/in_process.rs:23).

**Trigger:** Start a room when a runtime thread/router or executor reader fails.

**Exact template(s):** `Executor runtime: {error:?} | Cannot start async runtime: {error} | Cannot start the room router: {error}`

ReaderError debug can expose enum names and nested store messages; UNAVAILABLE can append the close-other-Squad repair regardless of cause.

**Suggested wording:** The room could not start: {safe cause}. [1 Recommended: {cause-specific repair}] [2 Open a different session] [3 Exit].

### 24. MCP run, request, or task identifiers do not match — THIN

**Raised/rendered:** [crates/squad-cli/src/mcp/backend.rs:57](crates/squad-cli/src/mcp/backend.rs:57); [crates/squad-cli/src/mcp/backend.rs:63](crates/squad-cli/src/mcp/backend.rs:63); [crates/squad-cli/src/mcp/tasks.rs:127](crates/squad-cli/src/mcp/tasks.rs:127).

**Trigger:** Poll an expired task, wrong run, reused request ID, or stale cost preview.

**Exact template(s):** `Run not found. | The cost estimate has expired. | Unknown or expired task | This request_id already belongs to a different submission.`

Related identity failures use different nouns and prose; recommending a new review after result expiry can cause new charges.

**Suggested wording:** This {run/task/preview} is unavailable in this session. [1 Recommended: inspect saved run history] [2 Request a fresh preview] [3 Stop].

### 25. Stored/typed contract failures expose schema machinery — RAW

**Raised/rendered:** [crates/squad-protocol/src/validation.rs:248](crates/squad-protocol/src/validation.rs:248); [crates/squad-store/src/error.rs:21](crates/squad-store/src/error.rs:21); [crates/squad-store/src/contest_steps.rs:101](crates/squad-store/src/contest_steps.rs:101).

**Trigger:** Open damaged saved state, or encounter malformed model/typed input whose validation diagnostic reaches a person.

**Exact template(s):** `{safe_schema_path}: {schema_keyword} | Invalid stored contract | Barrier is not ready or already committed`

These are invariant or schema facts, not a plain explanation of the user operation; model repair-only diagnostics are distinguished in the inventory scope note.

**Suggested wording:** The saved result could not be read safely; it is kept. [1 Recommended: open another session] [2 Restore a backup] [3 Exit and report this diagnostic].

## Same failure, different words

| Failure | Terminal app | CLI | MCP | Why a person may not connect them |
|---|---|---|---|---|
| Bad key/access | `Key rejected; create or paste another key.` (`wizard.rs:56`); `no access` (`ping.rs:273`) | doctor: `{label}: FAIL - HTTP {status}` (`doctor.rs:400`); send: provider summary | tool error `{code,message,fix,recovery}` (`mcp/mod.rs:63`); HTTP auth: empty 401 (`mcp/http.rs:334`) | Provider credentials and MCP server credentials both become access errors; the latter has no explanation at all. |
| Model missing/alias unresolvable | `not found`, `OpenRouter has no model by this name any more. Leave it unticked.` (`squad-tui/src/wizard.rs:1493`) | `MODEL_RESOLUTION_FAILED …` (`resolver.rs:414`), or `Unknown model {id}` (`catalog.rs:316`) | `MCP aliases require explicit catalog model IDs` (`mcp/backend.rs:3,196`) | Missing model and unbounded alias are different problems; there is no stable plain failure title distinguishing them across entry points. |
| Catalog unavailable | `Could not {verb} models. Using … list.` (`catalog/mod.rs:166,171`) | `Could not reach OpenRouter to load the model list` (`explain.rs:397`); raw resolution prefix in JSON | underlying `MODEL_RESOLUTION_FAILED catalog: …` is retained as message; fix derived from rewritten text (`mcp/mod.rs:52-63`) | CLI replaces the message, MCP only borrows its repair. Setup may continue with a fallback while room resolution exits. |
| Context/input too large | `The material exceeds a selected model’s context.` (`help/recovery.rs:137`), computed admission options | `Input exceeds 1 MiB` (`material.rs:23`) or generic context error plus CLI repair | `Material exceeds the room input limit.` (`mcp/backend/modes.rs:502`), file limit `1048576 bytes` (`:137`) | Byte limits, file limits and model context limits are distinct but presented without a consistent title/units. Guided file input also caps at 64 KiB (`guided.rs:639`). |
| Partial/failed generation | `{phase} failed: {reason}. F7 details.` (`session.rs:778`), `Failed · incomplete report` (`widgets/contest_status.rs:168`) | `Partially completed; some members failed.` / `Failed; no result was produced.` (`send.rs:534,536`) | direct success envelope status `PARTIAL`/`FAILED` and findings, or worker/tool error (`mcp/types.rs:22`, `mcp/mod.rs:189`) | Different failure channels; the person cannot assume a tool error means no work ran. |
| Unknown charges | `Cost unknown` / budget `unknown` (`ui.rs:242`, `widgets/budget.rs:84`) | `known cost … unknown-cost calls` (`send.rs:512`) | `cost.calls`, `cost.costUsd`, `cost.unknownCalls` (`mcp/types.rs:23`) | “actual”, “known”, “unknown”, “reserved” and “cost” do not themselves say whether the provider has billed a particular failed call. |
| Missing result | `No {mode} contest … run ${mode} first` (`actions.rs:378`) | `contest not found` (`export/mod.rs:94`) | `Run not found.` / `Unknown or expired task` (`mcp/backend.rs:57`, `mcp/tasks.rs:127`) | Session-owned run, contest, task and preview are different identifiers without one common plain title. |
| Save/export failed | `Could not save {path}: {error}` (`save.rs:479`) | `Could not write export: {path}.` (`export.rs:24`) | `Cannot save report; check directory permissions.` (`mcp/backend/modes.rs:766`) | Same file failure changes from save to export to report persistence; MCP may return a tool error after paid generation. |
| Busy/not ready | TUI startup `busy (rate limited)` / reader lifecycle notice | `Store unavailable`, `Executor runtime: {error:?}`; generic UNAVAILABLE repair says close another Squad | empty HTTP denial or `Configuration unavailable.` / `The MCP room has shut down.` | Storage, provider, room lifecycle and transport use overlapping availability words. Codes alone are insufficient. |

## Money: uncertainty after failure

No actual charges were incurred by this review. These are source-supported disclosure gaps, not claims of incorrect accounting. The product already retains reservations, known amounts and unknown-call counts; an unknown final amount cannot be truthfully reported as “not charged”.

| Failure after possible provider start | Evidence | What is missing at the failure | Recommended disclosure |
|---|---|---|---|
| Timeout, disconnection, cancellation, malformed/empty/unusable answer | `squad-agents/src/agents/mod.rs:430-488,535-640`; `squad-core/src/runtime/accounting.rs:192` | Failed text has no per-call sent/receipt/known-charge state. A retry may cost again. | “Request sent; charge pending/known $X; retry starts a new potentially billable call.” |
| Startup alias probe or paid readiness check fails | `squad-agents/src/resolver.rs:86-112,351-414`; `squad-core/src/resolution.rs:44`; `squad-core/src/ping.rs:491` | Setup’s no-working-model result is not a final receipt. Paid checks are consented separately, but failure does not settle cost. | Show check calls, known spend and pending receipts before rescan consent. |
| CLI feed closes or output write fails after acceptance | `squad-cli/src/send.rs:566`; `squad-cli/src/plan.rs:19` | No receipt/outcome readback instruction on the feed error. Summary writes can themselves fail. | Reopen the same session and read history/usage before repeating the request. |
| Saving a generated PRD/report fails | `squad-core/src/export/bass_ackwards_prd.rs:491`; `squad-cli/src/mcp/backend/modes.rs:701,737-790` | File failure can replace the normal completion/cost envelope. A new review option can repeat paid work. | Retain run ID, known cost, pending calls and a save-only retry/export option in the error. |
| Direct MCP worker stops unexpectedly | `squad-cli/src/mcp/mod.rs:189` | Error carries options but no explicit started-call or charge state. | Report accounting as unknown until durable run recovery, and offer readback before retry. |
| MCP cancel | `squad-cli/src/mcp/backend/modes.rs:612` | Already says “Already started provider calls may remain billable”; exact cost can still be unknown. | Keep that disclosure and include per-run known cost/unknown call count. |
| Proof call fails or returns invalid accounting | `squad-cli/src/catalog.rs:389-413,438` | Known total plus unknown-call count is useful, but does not determine whether the unknown calls were charged. | Say “charge status pending; inspect OpenRouter usage before paying for another proof”. |

Pre-admission budget/path/argument refusals often explicitly state zero calls (`mcp/backend/modes.rs:530,571,577`; `mcp/mod.rs:392`). Preserve those assertions only where admission actually has not happened. Do not apply the CLI refusal footer “No work started” to a post-start failure.

## Secrets and request-body exposure

Held in the private copy of this report.

## Error type and presentation routing inventory

| Origin/type | Display / exposure route | Grade rule |
|---|---|---|
| protocol `ErrorCode` (`errors.rs:5`) | Wire enum, no human Display; messages come from constructors. Codes may accompany words; code-only diagnostics remain RAW. | Grade the associated message, not the enum declaration. |
| `NickError`, `ConfigError` (`config.rs:104,211`) | Exact Display entries in appendix; CLI onboarding adds per-setting Fix; setup adds controls. | THIN until a recommended choice is explicit. |
| `ValidationError` (`validation.rs:6`), `ParseError` (`parser/errors.rs:473`) | ValidationError delegates its message. ParseError renders Rule templates and substitutions; CLI/TUI share the parser. | Contract jargon RAW; user command instructions THIN. |
| protocol `ReaderError` (`capabilities.rs:141`) | No Display; `room.rs:162` debug-formats it at runtime failure. | RAW at that boundary. |
| store `StoreError` (`error.rs:4`) | Domain/DomainOwned forward text; Refusal forwards error.text; Sql uses safe sql_remedy; AtPath appends store path; Json says “Invalid stored contract”; Unavailable says “Store unavailable”. | SQL remedies THIN; invariant/jargon branches RAW; no claim that ordinary SQL messages leak through StoreError::Sql. |
| `RoomOpenError` (`writer.rs:10`), `ModelError` (`models.rs:21`), `ReplayError` (`events.rs:170`) | RoomOpenError forwards io/store Display; ModelError::Database forwards rusqlite Display, but most CLI callers replace it with a cache failure; ReplayError has no Display and is mapped by readers. | Dynamic raw boundary listed conditionally; do not assume every ModelError database message reaches the CLI. |
| agents `TransportError` (`openrouter.rs:338`) | Classified Failure adds provider reason + kind.message; special timeout/empty branches; default is Debug. `ResolutionError` (`resolver.rs:241`) adds resolution prefix. | Classified plain cause THIN; arbitrary reason/debug RAW. |
| `ContextError` (`context.rs:19`), `ExecutionError` (`agents/mod.rs:59`), `InvalidSurveyOutput` (`agents/survey.rs:183`) | Context/Execution have no direct Display; callers map errors into failed_detail or reader failures. Survey validation supplies message text. | Grade the mapped summary; diagnostic fields only RAW when forwarded. |
| core `RoomError` (`room.rs:96`), `ExportError` (`export/mod.rs:78`), `PromptError` (`prompts/mod.rs:27`) | RoomError forwards message; ExportError has eight static variants; PromptError formats template and optional placeholder + message. | THIN plain summaries; prompt/schema implementation details RAW. |
| CLI `CliFailure` (`main.rs:22`), MCP `BackendError` (`mcp/backend.rs:33`) | CLI main calls explain::human and presentation::text. Output::error does not generally call explain::human; Output::refusal separately prints recovery rows. MCP legacy errors derive fix but retain scrubbed original message; direct mode adds tool-call options. | Do not assume all CLI errors receive the main wrapper or all MCP errors pass through tool result(). |
| TUI `CopyError` (`clipboard.rs:24`) and notices | CopyError supplies copy-unavailable/missing-code-block feedback; tool execution returns formatted strings. `actions::notice_message` can replace an OS-error-bearing message with generic write-file advice (`actions.rs:326`). Local notice strings do not automatically receive recovery menus. | THIN/RAW as listed; potential loss of original cause is a separate translation risk. |

### Wrapper text and failure-state controls

- CLI main: `{message}\nFix: {fix}` (`explain.rs:435-463`); a message already containing `Fix:` passes through, except catalog errors are rewritten first. `presentation::text` humanizes known error codes/UUIDs but does not translate arbitrary SQL/JSON/OS prose. `output.rs:751` only adds special topic-mismatch guidance, so CLI event failures can print the original text without a Fix.
- TUI unscoped errors receive `fallback_decision` (`help/recovery.rs:299`): `[Esc] Close this notice; keep the draft`, `[1] Read the repair above, then edit the draft` (selected). Recovery header is `Request cannot start as configured`, or `This request needs attention` for display-only; footer has `Esc cancel · Ctrl+C exit` (`recovery.rs:566-663`). Existing work/contest errors use result/reply controls instead (`recovery.rs:18-59`).
- Core admission recovery (`router/mod.rs:97-177`) supplies `[1] Choose different models` or `[1] Edit the draft and retry`, with `[Esc] Cancel; keep the draft`. Computed budget/context/follow-up recovery augments this with specific plans. These are useful choices but selected:true is not an explicit recommended label.
- MCP tasks use invalid_params plus `fix` and options (`mcp/tasks.rs:9`); HTTP middleware returns empty-body statuses without this wrapper. SDK-generated JSON-RPC/serde task errors remain dynamic dependency text and are not exhaustively enumerable from Squad source.
- Terminal-size notice (`screens.rs:79`) gives resize or Ctrl+C; startup, setup, model scan, theme, help-paste and export editors have their own controls. A control elsewhere is recorded as a way out, not assumed to make an otherwise raw message GOOD.

## Exact template inventory, grouped by origin

Omitted here for size (2,272 lines); the full inventory is kept with the private copy.

## Coverage and limitations

All six requested crates were searched; all enumerated error types were located, and central frontend conversion paths were read. No dependency execution, build, or runtime testing was done. Repository status was clean after inspection. The exact-template appendix is reproducible from the retained extraction artifacts, but automated candidate selection and conditional lower-layer propagation mean the *complete end-user reachability inventory remains unverified*. The four WRONG groups are unsupported-platform installer recovery, the TUI 403/key repair, the “clears soon” rate-limit claim (`squad-tui/src/wizard.rs:1490`), and MCP counting invalid/duplicate members as “eligible” (`mcp/backend/modes.rs:450`). The last two are conditional claims, not observations from running the program.

For release sign-off, keep the ranked findings, but reconcile conditional validator/formatter entries against call paths before treating the summary as a count of messages a person can actually encounter. That reachability reconciliation was not completed; no repository changes were made.
