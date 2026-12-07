# Blow it up: Plan a web front end for Squad, an existing open-source Rust terminal app (ratatui + crossterm, tokio, OpenRouter streaming over HTTP, serde). Squad today: a start menu with Plan My Idea, Start Debate, Custom debate, Open a saved plan or debate. Plan My Idea sends one idea to 5 writer models in parallel (each writes a PRD, streamed live, with retries and a fallback model), then a leader model combines them into one Ultimate PRD, then optional Blow it up: every writer attacks the Ultimate PRD and the leader rules ACCEPT or REJECT and patches it into v2, then a finale with a copy-paste prompt for a coding agent. Model Debate: two models argue a question over N rounds, streamed side by side, a blind judge rules, then save the log or a summary. Every paid step shows a worst-case price and needs approval, except in YOLO mode; a daily spend cap always applies; costs are tracked per stage and saved as run.json next to the markdown files in ./squad-prds and ./squad-debates. Architecture: one binary; an engine task owns all model calls and talks to the UI only through a Cmd channel (Submit, Approve, Decline, PrepareCombine, PrepareRetry, SkipMember, PrepareBlow, Restore, Debate) and an Ev channel (Pricing, Quote, Failed, Started, Saved, Member, Combine, Attack, Rule, debate events). The TUI has battle and milestone effects. Goal: a browser front end with the same flows and parity with the terminal, reusing the engine. The plan must decide: built-in web server in the binary (first choice, e.g. axum with SSE or WebSocket) versus a separate app; how Cmd and Ev map to HTTP and streams; local-only by default and auth before anything listens beyond localhost; price approval, daily cap and YOLO in the browser; frontend stack and design; live streaming views and effects; same one-command install; Playwright tests on the real page; phases, milestones and numbered line items, each with a checkable definition of done.

Ultimate v2 saved as plan-a-web-front-end-for-squad-an-ultimate-v2.prd.md. v1 was not touched.

## Findings that quote the PRD, by reviewer

### Reviewer A (gemini, ~google/gemini-neon-latest)

Finding IDs are A-D1, A-D2, and so on.

### D1. `POST /api/v1/session` is deadlocked by CSRF requirement
- Type: WRONG
- Section: 6
- Quote: "Every mutation requires an exact Origin match, header `X-Squad-Client: squad-web`, a matching session CSRF token `X-Squad-Csrf` (from `GET /api/v1/session`) and `Content-Type: application/json`; otherwise 403."
- Problem: `POST /api/v1/session` is a mutation, but FR-014 requires an active session to call `GET /api/v1/session`. An unauthenticated client cannot obtain `X-Squad-Csrf` before logging in, making login impossible if FR-016 is implemented as written.
- Fix: Explicitly exempt `POST /api/v1/session` from the `X-Squad-Csrf` check in FR-016 while retaining the `Origin`, `X-Squad-Client`, and `Content-Type` checks.

### D2. Contradictory `GET /api/v1/health` response schema
- Type: WRONG
- Section: 6
- Quote: "`GET /api/v1/health` is unauthenticated and returns `{ok, version}` only."
- Problem: This directly contradicts FR-083 ("health shows `engine:false`") and Milestone 4.1.6 ("health `false`"). Engineers cannot satisfy both the `{ok, version}`-only constraint and the `engine:false` requirement.
- Fix: Update FR-007 and §8.4 to specify `{ok, version, engine}` (or define `ok: false` on engine panic and remove `engine:false` from FR-083).

### D3. `action_rev` increment rules are undefined
- Type: CLARIFY
- Section: 8.3
- Quote: "`action_rev` | Revision counter"
- Problem: DEC-12 and FR-070 reject commands with a stale `action_rev` (409 `STALE_REVISION`), but the PRD never defines what increments `action_rev` (every admitted command, every phase transition, every `Ev`, or every `allowed_actions` change). Incrementing it on streaming text deltas would cause constant 409s during active streams, while incrementing only on phase changes alters concurrency semantics within a phase.
- Fix: Define in §8.2/§8.3 exactly when `action_rev` increments (e.g., monotonically on every admitted command and every engine transition that changes `phase`, `quote`, or `allowed_actions`, never on streaming text deltas).

### D4. `Secure` cookie attribute is ambiguous in reverse-proxy mode
- Type: CLARIFY
- Section: 6
- Quote: "The session cookie `squad_sid` is host-only, HttpOnly, SameSite=Strict, Path=/, and Secure in HTTPS."
- Problem: In reverse-proxy mode (DEC-06), Axum listens on plain HTTP on loopback while the browser connects over HTTPS to `--public-origin https://…`. "Secure in HTTPS" can be read as checking the local listener's TLS state, which would omit `Secure` in proxy mode.
- Fix: Specify in FR-011 that `Secure` is set whenever built-in TLS is enabled OR `--public-origin` uses the `https://` scheme.

### D5. Per-peer-IP rate limit breaks in reverse-proxy mode
- Type: WRONG
- Section: 6
- Quote: "Limits are 5 failures/min per peer IP and 20/min process-wide, returning 429 for 60 s."
- Problem: In reverse-proxy mode (DEC-06), every request arrives from `127.0.0.1` as the peer IP. Because no trusted-proxy or forwarded-IP header rule is defined, all remote clients share one 5/min bucket (allowing 5 bad attempts from any IP to lock out the operator), while naively trusting `X-Forwarded-For` would allow rate-limit bypass via header spoofing.
- Fix: Specify whether proxy mode relies on the reverse proxy for per-IP rate limiting (and enforces only the process-wide limit in Axum) or define an explicit trusted-proxy header extraction rule.

### D6. "Unchanged engine" contradicts engine refactoring requirements
- Type: WRONG
- Section: 1.1
- Quote: "It must reach full parity with the TUI flows by driving the unchanged engine through its Cmd and Ev channels."
- Problem: Sections 8.1, 8.2, FR-050, FR-055, and FR-070 require significant engine changes: extracting `engine::spawn`, adding `src/engine/admission.rs` and `spend.rs`, adding `quote_id` to `Approve`, and adding three new commands (`SaveDebate`, `RetrySave`, `LowerDailyCap`). Calling the engine "unchanged" leaves it unclear whether the TUI also routes through `admission.rs` and the updated `Approve` signature.
- Fix: Revise §1.1 to describe the shared engine with additive commands, admission, and durable spend ledger, and state explicitly in §8.2 whether the TUI also uses `admission.rs`.

### D7. `GET /api/v1/library/{id}` schema and view-vs-Restore behaviour are unspecified
- Type: EXPAND
- Section: 8.4
- Quote: "| GET | `/api/v1/library/{id}` | Details |"
- Problem: Neither §6 (FR-060–063) nor §8.3–8.4 defines the response schema for `GET /api/v1/library/{id}` (metadata only, file list, or document bodies) or how viewing a saved run relates to `Restore` (FR-061). With one active run (DEC-07), it is also unspecified whether viewing a saved run while another run is active is allowed read-only or blocked with `RUN_BUSY`.
- Fix: Define the JSON response schema for `GET /api/v1/library/{id}` in §8.4 and state in FR-060/FR-061 that viewing a saved run is read-only (allowed during an active run) while `Restore` loads it into the engine and returns 409 `RUN_BUSY` if a run is active.

### D8. Synchronous 5 MiB Markdown rendering conflicts with 200 ms long-task limit
- Type: EXPAND
- Section: 7
- Quote: "| NFR-PERF-6 | A restored 5 MiB document has no long task >200 ms. (E) |"
- Problem: FR-076 and §8.1 render completed documents in the browser with `react-markdown`, `remark-gfm`, and `rehype-sanitize`. Synchronous parsing, sanitization, and DOM mounting of a 5 MiB Markdown document on the main thread will block for seconds, yet §8 and §9 include no Web Worker, chunking, or virtualization design.
- Fix: Add an explicit large-document rendering strategy in §8 (e.g., Web Worker parsing plus virtualized/chunked rendering, or defaulting documents above a size threshold to Raw mode) or adjust NFR-PERF-6 to match the planned architecture.

### D9. Runbook references `spend-ledger.json.bak` that is never created
- Type: WRONG
- Section: 12
- Quote: "| `LEDGER_UNAVAILABLE` | Restore `spend-ledger.json.bak` |"
- Problem: DEC-15 specifies atomic writes via "temp file + fsync + rename" and never specifies creating or maintaining a `spend-ledger.json.bak` file. Operators following the runbook will have no `.bak` file to restore.
- Fix: Either add `.bak` backup creation to DEC-15 and Milestone 2.2.1, or update the §12 runbook to document actual recovery steps (permissions, disk space, or manual JSON repair).

### Reviewer B (kimi, ~moonshotai/kimi-pro-latest)

Finding IDs are B-D1, B-D2, and so on.

### D1. The daily cap can be exceeded by processes using different working roots
- Type: WRONG
- Section: 3
- Quote: "The spend ledger reuses the engine's cap store if it supports durable pre-dispatch reservations. Otherwise it uses `<user-data-dir>/squad/spend-ledger.json` (0600) with an OS file lock. Writes use temp file + fsync + rename. Failures fail closed. Reason: a crash or a change of directory must not reset the cap."
- Problem: The root lock only serializes processes sharing one working root, while this ledger is shared across roots. Two processes can therefore check the same remaining balance concurrently, both reserve within the cap, and then dispatch. Atomic rename protects the file from partial writes, but does not make the read/check/reserve sequence atomic; last-writer-wins can also lose a reservation.
- Fix: Require a stable lock file in the user-data directory, held across the complete balance read, cap check and reservation commit for every process. Keep it separate from the renamed ledger file. Add an integration test with two processes in different roots concurrently approving quotes whose combined worst case exceeds the cap; exactly one may dispatch and both reservations must remain recorded.

### D2. The secrecy rule prohibits the application’s required traffic
- Type: WRONG
- Section: 6
- Quote: "Tokens, cookies, API keys, prompts and outputs never appear in logs or HTTP or SSE payloads, except that the terminal bootstrap line is intentional. `/api/v1/session` returns `key_present: bool` only."
- Problem: Streaming model output necessarily puts prompts and outputs in SSE and HTTP responses, and bootstrap/token login necessarily puts credentials in an HTTP request. As written, the core UI and session endpoints cannot comply with this requirement.
- Fix: Restrict the prohibition to API keys, session/bootstrap/CSRF secrets, prompts and outputs in logs, diagnostics and unrelated error responses. Explicitly permit prompts and outputs in authenticated run, snapshot, library and download responses, and permit the selected login credential only in `POST /api/v1/session` requests.

### D3. The CSRF rule makes login impossible
- Type: WRONG
- Section: 6
- Quote: "Every mutation requires an exact Origin match, header `X-Squad-Client: squad-web`, a matching session CSRF token `X-Squad-Csrf` (from `GET /api/v1/session`) and `Content-Type: application/json`; otherwise 403. There is no CORS."
- Problem: `POST /api/v1/session` is itself a mutation, but before login there is no authenticated session from which to obtain a CSRF token. Applying FR-016 literally rejects every bootstrap and remote-token login.
- Fix: Exempt `POST /api/v1/session` specifically from the session-CSRF requirement while retaining Origin, custom-header, JSON content-type and rate-limit checks. Require `X-Squad-Csrf` for all subsequent mutations, including logout and commands.

### D4. Proxy mode can start with no usable login credential
- Type: WRONG
- Section: 3
- Quote: "Reverse-proxy deployments bind loopback and pass `--public-origin https://…`. This switches login to token mode and makes the Host allow-list the public origin. Reason: supports Caddy/nginx without a plaintext remote socket."
- Problem: The token preflight in DEC-05 applies only to non-loopback binds. A loopback proxy configuration can therefore switch to token-only login without `SQUAD_WEB_TOKEN` or `--token-file`, leaving no valid way to authenticate.
- Fix: Make proxy mode a distinct preflight case requiring an HTTPS public origin and a configured token of at least 32 characters before `bind()`, exiting 2 otherwise. Extend the proxy-mode test to cover missing and invalid tokens.

### D5. Eviction breaks command idempotency and can readmit duplicates
- Type: WRONG
- Section: 8.2
- Quote: "The web adapter (`src/web/api.rs`) holds the request-ID dedupe cache. The cache holds 4,096 entries; stale revisions are rejected after eviction."
- Problem: DEC-12 promises that reuse of an ID with the same body returns the original result. After eviction that result is unavailable. If the original action remains legal and its revision is still current, the same request can instead be admitted again; otherwise the client receives a revision error rather than the promised original result.
- Fix: Define retention by run and command lifecycle rather than an unqualified 4,096-entry cache. Retain idempotency records for the active run, and never treat an evicted or expired ID as a new command; return an explicit conflict requiring status reconciliation. Add a test that submits more than 4,096 commands and then retries an earlier still-legal request.

### D6. The health response has two incompatible schemas
- Type: WRONG
- Section: 6
- Quote: "An engine panic is caught, the run is marked failed with `INTERNAL`, the server keeps serving, and health shows `engine:false`."
- Problem: FR-007 and §8.4 specify that health returns only `{ok, version}`, so this required `engine` field cannot be exposed without violating the earlier contract. The Phase 4 health assertion consequently has no stable response schema to test.
- Fix: Change the health contract everywhere to a single schema such as `{ok, version, engine}` and define whether `ok` reflects HTTP-server availability or engine health. Update the interface table and all health tests accordingly.

### D7. Shutdown recovery for `OVER_RESERVE` does not resolve the block
- Type: EXPAND
- Section: 12
- Quote: "`OVER_RESERVE` | Review OpenRouter usage, then restart"
- Problem: §8.3 says usage above the reservation blocks further paid work pending review. Restarting neither reconciles the actual amount nor marks it reviewed, and unresolved accounting is deliberately preserved across restart and midnight. The documented action therefore leaves the operator blocked with no supported recovery path.
- Fix: Specify an explicit reconciliation operation that records verified actual usage, settles the affected entries and clears the block without releasing ambiguous spend. Define its authorization and audit behavior, test crash/restart recovery, and replace the runbook entry with that procedure.

### D8. Startup output is invalid for most non-default configurations
- Type: WRONG
- Section: 6
- Quote: "Startup prints `Squad web: http://127.0.0.1:<port>/#bootstrap=<token>` to the invoking terminal. With `--startup-json` it prints `{"url":…,"port":…}` on stdout."
- Problem: The fixed loopback HTTP URL is wrong when `--bind`, TLS or a public origin is used. Remote and proxy modes use token login, so printing a bootstrap fragment also advertises a credential flow those modes do not accept. Auto-open and the Playwright login procedure depend on this output.
- Fix: Generate the URL from the effective bind/public-origin configuration. Print a bootstrap fragment only for local bootstrap mode; print the HTTPS public origin without a bootstrap token in remote/proxy modes. Apply the same rules to `--startup-json` and test custom bind, TLS and proxy configurations.

### Reviewer C (gpt, ~openai/gpt-sol-latest)

Finding IDs are C-D1, C-D2, and so on.

### D1. The cap is not enforced across all spending processes
- Type: EXPAND
- Section: 3
- Quote: "Otherwise it uses `<user-data-dir>/squad/spend-ledger.json` (0600) with an OS file lock."
- Problem: The root lock permits processes in different working roots. The PRD does not require both front ends to use the same ledger or require the lock to cover the entire read–check–reserve transaction. Two processes can each admit work against the same remaining budget even if each individual write is atomic.
- Fix: Require TUI and web to use one ledger per operator, independent of working root. Hold a lock on a stable, separate lock file across reload, cap check, reservation and durable commit. Fsync the parent directory after replacement where supported, or specify the platform equivalent. Add a two-process, two-root test in which either run fits but both do not; assert that only one dispatches.

### D2. Quote bounds are not tied to what actually dispatches
- Type: EXPAND
- Section: 8.3
- Quote: "Usage above the reservation"
- Problem: Recording an overage and blocking later calls does not enforce a hard cap on the call that already ran. The PRD does not bind an approved quote to the actual provider requests or say what happens when prices, routing or retry assumptions change while a quote waits for approval.
- Fix: Specify a server-side execution plan for each quote that binds model and routing constraints, billable input and output limits, maximum attempts, and all applicable rates and fees. Reserve the total before the first call and charge each attempt against that reservation. Revalidate the bound before dispatch; if it changes, supersede the quote and apply the approval policy again. Block dispatch when a reliable bound cannot be established.

### D3. Ledger recovery can erase spend
- Type: WRONG
- Section: 12
- Quote: "Restore `spend-ledger.json.bak`"
- Problem: No backup creation or reconciliation procedure is defined. Even a valid backup may predate paid calls or unresolved reservations, so restoring it can reopen budget that was already consumed.
- Fix: Replace the instruction with a fail-closed recovery procedure: preserve the current ledger and backups, reconcile against provider usage, and conservatively charge any unresolved interval before accepting paid work. Add a recovery test proving that a backup taken before a dispatch cannot restore spendable headroom.

### D4. Session creation requires a session it has not created yet
- Type: WRONG
- Section: 6
- Quote: "Every mutation requires an exact Origin match, header `X-Squad-Client: squad-web`, a matching session CSRF token `X-Squad-Csrf` (from `GET /api/v1/session`) and `Content-Type: application/json`; otherwise 403."
- Problem: This rule includes `POST /api/v1/session`, but an unauthenticated browser cannot obtain a session CSRF token. It also imposes a JSON content type on the bodyless session deletion.
- Fix: Define checks by endpoint: session creation requires exact Origin, the custom header, JSON and a valid login credential, but no session CSRF token; authenticated mutations require session, Origin, custom header and CSRF; require JSON only for endpoints with a JSON body. Test first login and bodyless logout separately.

### D5. Projected state has no authoritative admission contract
- Type: EXPAND
- Section: 8.2
- Quote: "Admission"
- Problem: Admission validates revisions and legal actions inside the engine, while the projector independently builds the state used by the browser. The event contract does not say how authoritative revisions and allowed actions reach the projector, or how an admission acknowledgement relates to that state. Two implementations could disagree about when a command has taken effect and which revision to send next.
- Fix: Make the engine the sole owner of `action_rev` and `allowed_actions`. Specify which engine transitions advance the revision and emit the resulting control state in order. Return the engine admission result in the HTTP acknowledgement, and require the client to wait for the corresponding projected state before issuing a dependent command. Test delayed projection and concurrent submissions with distinct request IDs.

### D6. The dedupe guarantee ends silently at cache eviction
- Type: WRONG
- Section: 8.2
- Quote: "The cache holds 4,096 entries; stale revisions are rejected after eviction."
- Problem: This contradicts DEC-12’s unconditional promise to return the original result for a repeated ID and reject a changed body. After eviction the server cannot compare the body or recover the response, and stale-revision rejection only protects operations whose original revision is no longer valid.
- Fix: Define an explicit idempotency window, atomically register in-flight IDs before admission, and retain their body digests and results for that entire window. Use server-issued epochs or an equivalent mechanism to reject expired retries without treating them as fresh commands. Test concurrent duplicates, cache saturation and retry after an ambiguous response.

### D7. Artifact confinement is only specified at indexing time
- Type: EXPAND
- Section: 6
- Quote: "Symlinks and escaping paths are ignored."
- Problem: A catalog entry can become stale between indexing and a download, detail view or `Restore`. The PRD does not require those operations to preserve confinement when opening a file, including when the engine reopens a path supplied by the web adapter.
- Fix: Require every artifact read, including engine restore, to resolve and open relative to a trusted root using platform-appropriate race-safe handling that rejects symlinks and reparse points. Pass the safely opened file or validated bytes to the consumer rather than reopening an unchecked path. Add a test that replaces an indexed file after catalog construction and verifies that detail, download and restore all refuse it.

### D8. The secret-handling rule forbids required browser traffic
- Type: WRONG
- Section: 6
- Quote: "Tokens, cookies, API keys, prompts and outputs never appear in logs or HTTP or SSE payloads, except that the terminal bootstrap line is intentional."
- Problem: Login sends credentials in an HTTP body, plan submission sends prompt text, and the SSE snapshot and deltas must deliver output. The blanket prohibition makes the required API noncompliant by design.
- Fix: Replace it with an explicit data-flow rule: login credentials are accepted only by the session endpoint and never echoed; session IDs travel only in cookie headers; provider API keys never reach the browser; run content travels only on the authorized routes that need it. Prohibit logging all of those values, and scope leak tests to distinguish intentional transport from disclosure.

### D9. The ledger does not define what midnight resets
- Type: EXPAND
- Section: 8.3
- Quote: "settled + reserved + unknown."
- Problem: The schema groups entries by day, but the formula does not specify which days contribute or how a reservation that crosses midnight is settled. One implementation can drop unresolved spend at rollover; another can count the same call twice or carry it indefinitely after reconciliation.
- Fix: Define the ledger day boundary and exact admission formula, including which day receives late-settling usage, how prior-day unresolved amounts reduce current headroom, and how settlement replaces a hold without double counting. Add clock-controlled tests for reserve before midnight, dispatch after midnight, late settlement and restart with missing usage.

### D10. A consumed bootstrap token cannot recover an expired session
- Type: EXPAND
- Section: 6
- Quote: "Its lifetime is 12 h."
- Problem: In local mode the only specified login credential is a single-use bootstrap token. After logout or expiry, the operator cannot sign back in without restarting the server, potentially losing an active run or unsaved output.
- Fix: Add an operator-only mechanism to issue a fresh single-use bootstrap URL for the running local process without clearing run state or exposing an unauthenticated HTTP minting endpoint. Test session expiry during streaming, reauthentication and snapshot recovery with no additional provider dispatch.

### Reviewer D (haiku, ~anthropic/claude-haiku-latest)

Finding IDs are D-D1, D-D2, and so on.

### D1. Proxy mode contradicts the bootstrap and token rules
- Type: CLARIFY
- Section: 3 (DEC-06), 3 (DEC-04), 6 (FR-012)
- Quote: "This switches login to token mode and makes the Host allow-list the public origin."
- Problem: DEC-04 says a one-use bootstrap token "is required even on loopback". DEC-06 says proxy deployments bind loopback and switch login to token mode. FR-012 requires a ≥32-char token only for non-loopback binds, and proxy binds are loopback. It is unclear whether a Caddy-fronted user logs in with the bootstrap fragment, with `SQUAD_WEB_TOKEN`, or with both. Engineers will build different login paths, and the 1.2.4 test does not say which one it exercises.
- Fix: State one login rule for proxy mode. For example: "Proxy mode (`--public-origin` with loopback bind) requires `SQUAD_WEB_TOKEN` (≥32 chars) for login; the bootstrap fragment is not printed or accepted in proxy mode." Then add the same rule to FR-010, FR-012 and test 1.2.4.

### D2. Paid debate summary quote gating is left undecided
- Type: WRONG
- Section: 3 (DEC-30), 6 (FR-044)
- Quote: "Paid debate summaries go through the normal quote gate; non-paid saves do not quote. VERIFY which applies."
- Problem: A money-safety rule is written as a conditional with an open VERIFY, while FR-044 and US-03 assume it is decided. The PRD does not say whether a summary is paid, which command produces it, or what its quote looks like. That leaves the approval boundary open for a paid step.
- Fix: Resolve V6 before Phase 0 ends. Replace DEC-30 with one of: "The debate summary is a paid stage: it uses `Debate`-style quote gating and `Quote` with stage `summary`" or "The summary is not paid and never quotes." Then add a test to 11.3 that counts stub requests on Save summary.

### D3. The ledger fallback and runbook refer to a `.bak` file that is never specified
- Type: WRONG
- Section: 12 (Runbooks), 3 (DEC-15)
- Quote: "Restore `spend-ledger.json.bak`"
- Problem: The runbook tells operators to restore a backup, but DEC-15 and 8.3 define only the primary file written with temp file, fsync and rename. No step creates `.bak`, and the fallback path depends on `<user-data-dir>`, which is not defined per OS. An operator following the runbook has nothing to restore.
- Fix: In DEC-15, specify the backup: "Before each rename, the previous file is copied to `spend-ledger.json.bak` (0600)." Define `<user-data-dir>` for each OS, for example `$XDG_DATA_HOME/squad`, `~/Library/Application Support/squad` and `%APPDATA%\squad`. Add a test in 2.2.1 for the backup.

### D4. The `Secure` cookie rule cannot be evaluated in proxy mode
- Type: CLARIFY
- Section: 6 (FR-011)
- Quote: "and Secure in HTTPS."
- Problem: In proxy mode the TLS terminates at Caddy or nginx, so the Rust process receives plain HTTP, but the browser is on HTTPS. The PRD does not say whether `Secure` is set from the bind mode, from `--public-origin` scheme, or from the request. Setting it from the request will break the session behind the proxy, and setting it only from `--tls-cert` will not cover the proxy case.
- Fix: Replace the phrase with: "Secure is set whenever `--public-origin` uses `https://` or TLS is configured, regardless of the inbound request scheme." Add the proxy case to 1.2.1's cookie-attribute test.

### D5. Field limits are provisional, so parity tests cannot be written
- Type: CLARIFY
- Section: 3 (DEC-29), 6 (FR-021)
- Quote: "Web field limits mirror the engine/TUI limits (VERIFY)."
- Problem: The limits in FR-021 come from `docs/web-parity.md`, which is produced in 0.1.1. DEC-29 then supplies "fallback" limits with the same VERIFY tag. Two engineers could implement different idea and debate limits, and FR-021 gives no way to tell which set is authoritative when they differ.
- Fix: Replace the sentence with: "Limits are exactly the TUI limits recorded in `docs/web-parity.md` row X. If the TUI has no limit for a field, the fallback limits below apply." Then make the Phase 0 DONE criteria require the limits to be filled in.

### D6. Plan behaviour with fewer than five writers is undefined
- Type: EXPAND
- Section: 6 (FR-033), 9 (Milestone 4.1.3)
- Quote: "The minimum writer count follows the engine (VERIFY); its refusal is shown as a `Failed` banner."
- Problem: The Combine flow depends on how many writers succeeded, but the minimum is unknown. The engine's refusal wording, the banner text, and whether Combine stays enabled after a skip are not specified. Milestone 4.1.3 tests only v1 rendering, so this path has no check.
- Fix: Add a line item to 4.1.2 or 4.1.3: "Combine is enabled iff `allowed_actions` contains `PrepareCombine`; with fewer than N successful writers the banner text is `<engine string>` and the test `plan_skip_below_minimum` asserts 0 stub calls."

### D7. Dedupe eviction can re-admit a paid approval
- Type: WRONG
- Section: 8.2 (Components)
- Quote: "The cache holds 4,096 entries; stale revisions are rejected after eviction."
- Problem: The sentence does not say what happens to a repeated `request_id` after its entry is evicted. If the request is treated as new, an old `Approve` could be admitted again. The rule that a quote is single-use depends on `quote_id`, but the PRD never states that a reused `quote_id` returns `STALE_QUOTE` or `ILLEGAL_ACTION` regardless of dedupe state. This is the double-spend path the PRD says it prevents.
- Fix: Replace the sentence with: "After eviction, a repeated `request_id` is admitted as a new command. Approval is still single-use because the engine accepts `Approve` only for a pending `quote_id`; a second `Approve` returns `ILLEGAL_ACTION` with 0 provider calls." Add this case to 2.1.2.

### D8. Cap configuration source is undefined
- Type: CLARIFY
- Section: 12 (Runbooks), 3 (DEC-13)
- Quote: "Wait for the daily reset or raise the cap in config while stopped"
- Problem: The PRD never says where the launch cap is configured, what the config file is called, or how it is read. DEC-13 forbids the browser from raising the cap, and FR-055 only allows lowering, so the runbook's raise path has no defined mechanism. The cap value also matters for FR-051 and 2.2.2.
- Fix: Name the config source and key in DEC-13, for example "`squad.toml` key `daily_cap_usd`, read at startup; the browser can only lower the in-process cap." Update the runbook to: "Edit `daily_cap_usd` in `squad.toml` while stopped, then restart."

### D9. Rate-limit windows are inconsistent
- Type: CLARIFY
- Section: 6 (FR-013), 5 (AC-07.3)
- Quote: "Limits are 5 failures/min per peer IP and 20/min process-wide, returning 429 for 60 s."
- Problem: The text mixes a per-minute failure count with a 60 s 429 lockout. It does not say whether a peer blocked for 60 s stays blocked until the window clears or only for that minute. The process-wide limit has no test in 1.2.3 or 11.3. AC-07.3 ("sixth wrong login within 60 s returns 429") does not match "5 failures/min" when the first failure is 59 s earlier.
- Fix: Write the rule as one sentence: "A peer IP with 5 failed logins in any rolling 60 s window gets 429 for the next 60 s; the process-wide limit is 20 failures in any rolling 60 s window, after which all logins get 429 for 60 s." Add a process-wide case to 1.2.3.

### D10. Milestone 2.1.4 SSE overflow test conflicts with the 8-connection limit
- Type: CLARIFY
- Section: 9 (Milestone 2.1.4), 6 (FR-073)
- Quote: "a 257-deep slow client is dropped while the engine is not delayed (timing assert); heartbeat within 16 s; the 9th connection gets 429."
- Problem: FR-073 drops a slow subscriber at "more than 256 queued deltas". The test uses "257-deep", which lands exactly on the boundary and does not say whether the slow client counts toward the 8-connection limit. The heartbeat is ": ping every 15 s" in FR-072, so "within 16 s" is a timing assertion that flakes on CI. The PRD does not say what the timing assert measures or what the tolerance is.
- Fix: Change the test text to: "a client with 257 or more queued deltas is dropped and the engine's per-event latency stays within the NFR-PERF-1 budget; the heartbeat gap is ≤20 s measured on the server; the 9th concurrent connection returns 429 (slow clients count toward the 8)." Keep the 16 s figure out of the DoD, or justify it.

### Reviewer E (grok, ~x-ai/grok-latest)

Finding IDs are E-D1, E-D2, and so on.

### D1. SSE is forbidden from carrying the streams
- Type: WRONG
- Section: 6
- Quote: "Tokens, cookies, API keys, prompts and outputs never appear in logs or HTTP or SSE payloads, except that the terminal bootstrap line is intentional."
- Problem: Plan and debate parity require idea text, debate questions, lane chunks, rulings, and documents on the snapshot and SSE deltas (FR-072, §8.3, §8.4). This sentence forbids those payloads, so the transport cannot implement the product.
- Fix: Restrict the ban to secrets (tokens, cookies, API keys). Explicitly allow run prompts and model outputs on authenticated snapshot, delta, library, and download responses, and keep them out of logs.

### D2. Session creation cannot pass the mutation checks
- Type: WRONG
- Section: 6
- Quote: "Every mutation requires an exact Origin match, header `X-Squad-Client: squad-web`, a matching session CSRF token `X-Squad-Csrf` (from `GET /api/v1/session`) and `Content-Type: application/json`; otherwise 403."
- Problem: `POST /api/v1/session` is a mutation and is the only way to obtain a session, but the CSRF token is defined as coming from an already-authenticated `GET /api/v1/session`. Bootstrap and token login therefore 403. FR-014 exempts that POST from the session cookie, not from this rule.
- Fix: Exempt `POST /api/v1/session` from the session CSRF token. Still require Origin, `X-Squad-Client`, and JSON. Issue the CSRF token only on the authenticated GET after the cookie is set.

### D3. Startup URL ignores bind mode and login mode
- Type: WRONG
- Section: 6
- Quote: "Startup prints `Squad web: http://127.0.0.1:<port>/#bootstrap=<token>` to the invoking terminal."
- Problem: The line is unconditional. `--bind` may not be 127.0.0.1, `--port 0` is only half-handled, and DEC-05/DEC-06 remote and proxy modes use HTTPS token login, not a loopback bootstrap fragment. The printed URL is the wrong scheme and host, and it discloses a bootstrap secret that those modes do not accept.
- Fix: Print the bootstrap fragment URL only for loopback without `--public-origin`, using the actual bound address and chosen port. For remote and proxy, print the public origin and state that login uses `SQUAD_WEB_TOKEN`, with no bootstrap secret.

### D4. Health response cannot show engine failure
- Type: WRONG
- Section: 6
- Quote: "`GET /api/v1/health` is unauthenticated and returns `{ok, version}` only."
- Problem: FR-083 and milestone 4.1.6 require health to show `engine:false` after an engine panic while the server keeps serving. That field is forbidden here, and `ok` is undefined when the process is up but the engine is dead.
- Fix: Change the body to `{ok, version, engine}` where `ok` is process liveness and `engine` is whether the engine task is serving. Keep the route unauthenticated and free of run content.

### D5. Ambiguous reservations permanently eat the daily cap
- Type: WRONG
- Section: 7
- Quote: "A crash or midnight cannot unlock ambiguous spend."
- Problem: DEC-28 persists SIGINT aborts as unresolved, and 2.2.1 keeps an unresolved entry counted across midnight. Spent-today includes those entries (§8.3), release is allowed only when a call is provably unsent, and DEC-13 forbids raising the cap. After enough crashes the cap stays exhausted with no reconcile command, which contradicts a daily cap. The runbook’s “raise the cap in config while stopped” names a path the PRD never specifies.
- Fix: Define unresolved as counting until the daily boundary, then either release if the provider call cannot be proven sent, or move it to a reviewed `unknown` bucket that does not block the next day. Specify the on-disk cap config and the stopped-process procedure to raise it. Do not leave crash residue counted forever.

### D6. Spent-today double-counts a settled quote
- Type: WRONG
- Section: 8.3
- Quote: "**Spent today** = settled + reserved + unknown."
- Problem: Each ledger entry stores both `reserved_nanos` and `actual_nanos`. After settle, summing settled and reserved counts the same quote twice, so remaining cap and `CAP_EXCEEDED` are wrong. The rule that usage above the reservation becomes actual does not say to drop or net the reservation.
- Fix: Define spent-today as the sum per entry of `actual_nanos` if settled, otherwise `reserved_nanos` if still reserved, plus unknown entries not already in those states. State that settle replaces the reservation instead of adding to it.

### D7. “Unchanged engine” conflicts with new commands and admission
- Type: WRONG
- Section: 1.1
- Quote: "It must reach full parity with the TUI flows by driving the unchanged engine through its Cmd and Ev channels."
- Problem: §8.2 places admission inside `src/engine/admission.rs`, ahead of the Cmd channel in the diagram and inside the engine in the prose. FR-070 and FR-044 also send `SaveDebate`, `RetrySave`, and `LowerDailyCap`, which are not engine Cmds. One reading mutates the engine; another rejects those kinds at the web boundary. “Unchanged” is false either way.
- Fix: State which types are added to Cmd/Ev (`SaveDebate`, `RetrySave`, `LowerDailyCap`, and any patch/save variants) and that admission of `run_id`, `action_rev`, and `quote_id` is inside the engine. Limit the web process to auth, dedupe, projection, and catalog.

### D8. Approve body does not match the command envelope
- Type: WRONG
- Section: 6
- Quote: "Approve sends `{kind:Approve, quote_id}`."
- Problem: FR-070 requires `{request_id, run_id?, action_rev, kind, payload}`, and the command map says Approve/Decline carry `quote_id` with no payload field. Clients can post either shape. Dedupe compares “the same body” (DEC-12) but never defines the canonical bytes.
- Fix: Specify one JSON shape: envelope fields plus `payload: {quote_id}` for Approve and Decline. Define body equality as canonical JSON of that schema.

### D9. Combine does not say whether the document is v1 or v2
- Type: CLARIFY
- Section: 8.4
- Quote: "`Combine` | v1 or v2 document"
- Problem: Blow-it-up patches v2, but the Ev list has no patch event. A projector can write every `Combine` into v1, into v2, or switch by phase. FR-036 and AC-02.5 then disagree about which bytes are final.
- Fix: Add a required discriminator on `Combine` (`target: v1|v2`) or a separate `Patched` event for v2, and state that the finale revision id is an engine field on the finale event, not inferred by the client.

### D10. Login lockout threshold disagrees with itself
- Type: WRONG
- Section: 6
- Quote: "Limits are 5 failures/min per peer IP and 20/min process-wide, returning 429 for 60 s."
- Problem: AC-07.3 and milestone 1.2.3 require the 6th failure within 60 s to return 429, which means five failures are accepted. “5 failures/min … returning 429” is the opposite threshold. The two tests cannot both pass.
- Fix: State that five failures are allowed per peer IP per 60 s and per the process-wide window, and the next failure returns 429 for 60 s. Use that same sentence in AC-07.3 and 1.2.3.

## Dropped: quote not found in the PRD

### Reviewer A (gemini)

Nothing dropped.

### Reviewer B (kimi)

Nothing dropped.

### Reviewer C (gpt)

Nothing dropped.

### Reviewer D (haiku)

Nothing dropped.

### Reviewer E (grok)

Nothing dropped.

## The leader's rulings

| ID | Verdict | Reason |
|---|---|---|
| A-D1 | ACCEPT | Login could never pass the CSRF rule. Session creation is now exempt from CSRF and keeps its other checks. Merged with B-D3, C-D4 and E-D2. |
| B-D3 | ACCEPT | Merged into A-D1. |
| C-D4 | ACCEPT | Merged into A-D1. Its bodyless-DELETE point is also fixed: JSON is required only on requests that have a body. |
| E-D2 | ACCEPT | Merged into A-D1. |
| A-D2 | ACCEPT | The two health schemas contradicted each other. There is now one schema, `{ok, version, engine}`. Merged with B-D6 and E-D4. |
| B-D6 | ACCEPT | Merged into A-D2. |
| E-D4 | ACCEPT | Merged into A-D2. `ok` means the process is alive; `engine` means the engine task is serving. |
| A-D3 | ACCEPT | Undefined revision bumps would cause constant 409s. The engine now owns `action_rev` with explicit increment rules. Merged with C-D5. |
| C-D5 | ACCEPT | Merged into A-D3. A new `Control` event and an ack-then-wait rule are added. |
| A-D4 | ACCEPT | Proxy mode would have dropped `Secure`. The attribute is now derived from TLS or an `https` public origin. Merged with D-D4. |
| D-D4 | ACCEPT | Merged into A-D4. |
| A-D5 | ACCEPT | Behind a proxy every peer is 127.0.0.1. Proxy mode now uses the process-wide limit only and never trusts forwarded headers. |
| A-D6 | ACCEPT | "Unchanged engine" was false. §1.1 and §8.2 now name the additive engine changes, and the TUI also goes through admission. Merged with E-D7. |
| E-D7 | ACCEPT | Merged into A-D6. |
| A-D7 | ACCEPT | The detail schema and the view-vs-Restore rule were missing. Viewing is read-only and allowed during a run; Restore returns `RUN_BUSY`. |
| A-D8 | ACCEPT | Synchronous Markdown rendering of 5 MiB cannot meet the 200 ms long-task limit. Documents over 1 MiB now open in a chunked Raw view. |
| A-D9 | ACCEPT | The `.bak` file is never created and restoring it could reopen spent budget. It is replaced by a fail-closed recovery procedure. Merged with C-D3 and D-D3; the per-OS data directory is now defined. |
| C-D3 | ACCEPT | Merged into A-D9. |
| D-D3 | ACCEPT | Merged into A-D9. The per-OS paths are kept; the backup suggestion is rejected because a backup can erase spend. |
| B-D1 | ACCEPT | A real cap bypass across working roots. A separate stable lock file is now held for the whole read, check, reserve and commit sequence. Merged with C-D1. |
| C-D1 | ACCEPT | Merged into B-D1, including parent-directory fsync and a two-root test. |
| B-D2 | ACCEPT | The blanket ban forbade the product's own traffic. It is replaced by an explicit data-flow rule. Merged with C-D8 and E-D1. |
| C-D8 | ACCEPT | Merged into B-D2. |
| E-D1 | ACCEPT | Merged into B-D2. |
| B-D4 | ACCEPT | Proxy mode could start with no usable credential. Proxy mode is now its own preflight case that requires a token, and bootstrap is disabled. Merged with D-D1. |
| D-D1 | ACCEPT | Merged into B-D4. |
| B-D5 | ACCEPT | Eviction broke idempotency. Records are now kept for the whole active run, and an old-run ID returns `REQUEST_ID_EXPIRED`, never a fresh admission. Merged with C-D6 and D-D7. |
| C-D6 | ACCEPT | Merged into B-D5. The in-flight ID is registered atomically before admission. |
| D-D7 | ACCEPT | Merged into B-D5. The problem is real. Its proposed fix (re-admitting the ID as new) is rejected, but its single-use `quote_id` guard is added as a second layer. |
| B-D7 | ACCEPT | `OVER_RESERVE` had no exit. Entries now count only toward their reservation day, so the block clears at the next daily boundary. No reconcile command is added. Merged with E-D5. |
| E-D5 | ACCEPT | Merged into B-D7. The cap's config source is also named (with D-D8). |
| E-D6 | ACCEPT | The spent-today formula double-counted. It is now a per-entry formula in which settlement replaces the reservation. Merged with C-D9. |
| C-D9 | ACCEPT | Merged into E-D6. The day attribution rules are defined. |
| B-D8 | ACCEPT | The startup URL was wrong outside default local mode. It is now built from the effective mode. Merged with E-D3. |
| E-D3 | ACCEPT | Merged into B-D8. |
| C-D2 | ACCEPT | The quote now stores an execution plan, which is revalidated before dispatch and superseded if it grows. The overage path stays as a backstop. |
| C-D7 | ACCEPT | Every read and Restore now re-validates the path at access time. The residual race requires local write access and is documented. |
| C-D10 | ACCEPT | Local mode had no way to sign in again. Pressing Enter in the terminal now prints a fresh bootstrap URL. |
| D-D2 | ACCEPT | The money rule was left as a VERIFY. It is now decided: a save quotes if and only if the engine would make a provider call, and the engine gate decides. A test is added. |
| D-D5 | ACCEPT | It was unclear which limits are authoritative. The parity document is authoritative, the fallbacks apply only where the TUI has no limit, and Phase 0 must fill them in. |
| D-D6 | ACCEPT | The below-minimum path had no test. `plan_skip_below_minimum` is added. |
| D-D8 | ACCEPT | Merged into B-D7 and E-D5. The launch cap is the engine's existing configured cap (VERIFY). |
| D-D9 | ACCEPT | The rate-limit windows were inconsistent. They are now one rolling-window rule plus a process-wide test. Merged with E-D10. |
| E-D10 | ACCEPT | Merged into D-D9. |
| D-D10 | ACCEPT | The 2.1.4 wording is replaced in §11 (≥257 queued, heartbeat ≤20 s, slow clients count toward the 8). |
| E-D8 | ACCEPT | The command body shape was ambiguous. One canonical envelope with `payload` is defined, and equality is a digest of canonical JSON. |
| E-D9 | ACCEPT | v1 vs v2 routing was ambiguous. `Combine.target` is now required, and the finale carries a `revision` field. |

## Sections replaced in v1

- Section 1 replaced: 339 words before, 410 after.
- Section 3 replaced: 1199 words before, 1616 after.
- Section 6 replaced: 1802 words before, 2190 after.
- Section 8 replaced: 1025 words before, 1472 after.
- Section 10 replaced: 96 words before, 186 after.
- Section 11 replaced: 341 words before, 741 after.
- Section 12 replaced: 315 words before, 448 after.
