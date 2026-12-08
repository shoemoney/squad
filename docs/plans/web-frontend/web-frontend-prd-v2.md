## 1. Executive summary

**1.1 Goal.** Add a browser front end to Squad, inside the existing single binary, as `squad web`. It must reach full parity with the TUI flows by driving the shared engine through its Cmd and Ev channels.

The engine keeps every existing Cmd/Ev variant and behaviour. It gains only additive pieces, which the TUI also uses so there is one code path:
- `engine::spawn` without terminal types;
- an admission layer (`run_id`, `action_rev`, single-use `quote_id`);
- a durable spend ledger;
- the Cmds `SaveDebate`, `RetrySave` and `LowerDailyCap`;
- the Ev `Control`;
- a `target` field on `Combine` and a `revision` field on the finale.

The flows are:
- Plan My Idea with 5 writers, retries, fallback, skip, leader combine, optional Blow it up with ACCEPT/REJECT and v2, and a finale prompt;
- Start Debate;
- Custom debate;
- Open saved.

**1.2 Target users.**
- Existing Squad users (developers, indie builders, technical PMs) who want room for five long streams, side-by-side debates, easy copying and saved-run browsing.
- Secondarily, operators who run Squad on a dev box and reach it remotely over authenticated TLS.

**1.3 Value.**
- Readability: no terminal wrapping or pane limits.
- Identical cost safety: worst-case quotes, approval, and YOLO that never bypasses the cap.
- Identical files on disk (`./squad-prds`, `./squad-debates`, `run.json`).
- Same one-command install with no Node at runtime.

**1.4 Success metrics (measured at release).**

| ID | Metric | Target |
|---|---|---|
| SM-1 | Flow parity | 100% of rows in `docs/web-parity.md` covered by passing Playwright tests |
| SM-2 | Money safety | 0 stub OpenRouter requests without a matching approved quote (or YOLO + cap pass) across the full E2E suite |
| SM-3 | Cap integrity | 0 cap-bypass defects open at launch. Cap tests pass in manual mode, YOLO, two tabs, two roots, restart and midnight |
| SM-4 | Interop | 100% of TUI-saved fixtures open in web, and 100% of web-saved runs open in the TUI |
| SM-5 | Latency | p95 event-to-visible ≤150 ms (5 lanes, 100 ev/s, 30 s) |
| SM-6 | Exposure | 0 code paths that bind non-loopback without TLS and a token (test-enforced) |
| SM-7 | Accessibility | 0 serious or critical axe violations on all primary screens |
| SM-8 | Install | The existing install command yields a binary that serves the web UI on every existing target with no Node installed |

## 2. Source map

| PRD section | Contributing sources |
|---|---|
| 1 Executive summary | A §1, B §1, C §1, D §1, E §1 |
| 3 Decisions | All §2 tables; conflicts A.4 |
| 4 Scope | A §3, B §3, C §3, D §3, E §3 |
| 5 Users/stories | A US-01–06, B US-1–6, C US-1–5, D US-1–8, E 4.1–4.8 |
| 6 FRs | A §5, B §5, C §5, D §5, E §5 |
| 7 NFRs | A §6, B §6, C §6, D §6, E §6 |
| 8 Architecture | A §7 (snapshot, ledger, auth, lock); B §7.7 (bind rules); C §7.3 (WebStateBridge); D §7.3–7.8 (quote fields, screens); E §7.3–7.9 (envelopes, artifacts, reducer) |
| 9–10 Phases/DoD | A §8–9, B §8–9, C §8–9, D §8–9, E §8–9 |
| 11 Testing | A §10, B §10, C §10, D §10, E §10 |
| 12 Release/ops | A §11, B §11, C §11, D §11, E §11 |
| 13 Risks | A §12, B §12, C §12, D §12, E §12 |
| 16 Checklist | A §13, B §13, C §13, D §13, E §13 |

## 3. Decisions and assumptions

**Architecture and transport**

- **DEC-01** DECISION: Axum is built into the existing binary as subcommand `squad web`; plain `squad` is unchanged.
  - Reason: one binary, one engine code path, same install. (A, B, C, D, E)
- **DEC-02** DECISION: Commands go over JSON `POST /api/v1/commands`. Events go over same-origin SSE `GET /api/v1/events`. There is no WebSocket.
  - Reason: commands need typed acknowledgements, and events flow one way. (all)
- **DEC-03** DECISION: The default bind is `127.0.0.1:7437`. `--port <u16>` overrides it, and `--port 0` lets the OS choose (tests).
  - Reason: a stable bookmark, with an ephemeral port for CI. (C2)
- **DEC-04** DECISION: There are exactly three login modes, chosen at startup:

  | Mode | When | Login |
  |---|---|---|
  | **local** | Loopback bind, no `--public-origin` | A one-use bootstrap token (256-bit, 10 min) is required. It is printed in the URL fragment and exchanged over POST for a session cookie. |
  | **remote** | Non-loopback bind | Token login only |
  | **proxy** | Loopback bind with `--public-origin` | Token login only |

  - Bootstrap is neither printed nor accepted in remote or proxy mode.
  - Reason: loopback alone does not prove the caller is the operator's browser, and a single credential per mode removes ambiguity.
- **DEC-05** DECISION: Remote mode requires all of the following, validated before `bind()`; otherwise the process exits with code 2:
  - built-in rustls TLS (`--tls-cert`, `--tls-key`);
  - `--public-origin https://host[:port]`;
  - a token of ≥32 chars from `SQUAD_WEB_TOKEN` or `--token-file`.

  Reason: no plaintext or unauthenticated listener ever exists beyond localhost.
- **DEC-06** DECISION: Proxy mode (Caddy/nginx in front) requires the following before `bind()`, or the process exits 2:
  - `--public-origin` with the `https://` scheme;
  - a token of ≥32 chars.

  It sets the Host/Origin allow-list to the public origin.
  - Reason: supports reverse proxies without a plaintext remote socket and never starts without a usable credential.
- **DEC-07** DECISION: One engine per process and one active run. All authenticated tabs share it as the same operator role.
  - Reason: one cap and approval authority.
- **DEC-08** DECISION: An exclusive lock `.squad/instance.lock` under the canonical working root is taken by both `squad web` and the TUI. A second process exits before binding or spending.
  - Reason: prevents duplicate engines over the same artifacts. Cross-root spend safety is handled by DEC-15.

**Frontend**

- **DEC-09** DECISION: React 19, TypeScript strict, Vite 6, CSS Modules plus CSS custom properties, a `useReducer` store, and native `EventSource`.
  - Reason: typed state for streams with a small dependency surface.
- **DEC-10** DECISION: `web/dist` is committed. CI rebuilds it with pinned Node 22 and fails on any diff. `rust-embed` embeds it, and build.rs only verifies that `web/dist/manifest.json` exists.
  - Reason: `cargo install` needs no Node.

**Event delivery**

- **DEC-11** DECISION: Every SSE connect begins with a full snapshot. There is no replay buffer, and `Last-Event-ID` is ignored.
  - Reason: one recovery mechanism.
- **DEC-12** DECISION: Every command uses the canonical envelope in FR-070.
  - Idempotency records (keyed by `request_id`, storing a SHA-256 digest of the canonical JSON body and the result) are kept for the whole active run (§8.2).
  - Same ID with the same body returns the original result.
  - Same ID with a different body returns 409 `REQUEST_ID_REUSED`.
  - A stale revision returns 409 `STALE_REVISION`.
  - Reason: reconnect and double-click safety.

**Spending**

- **DEC-13** DECISION: Quotes, YOLO, cap and billing stay in Rust.
  - YOLO is a run-scoped boolean on Submit/Debate. It is unchecked by default and needs a confirm dialog.
  - The launch cap is the engine's existing configured daily cap, read at startup (VERIFY V4 for the file and key; record them in `docs/web-parity.md`).
  - The browser may lower the in-process cap but never raise it above the launch cap. Raising it means editing that config while Squad is stopped.
  - Reason: client logic must not authorize spend.
- **DEC-14** DECISION: There is no approval timeout.
  - Reason: TUI parity. A pending quote costs nothing and survives reconnect.
- **DEC-15** DECISION: The spend ledger is one store per OS user, shared by the TUI and web across all working roots.
  - It reuses the engine's cap store if that store supports durable pre-dispatch reservations under a cross-process lock. Otherwise it uses `<data>/spend-ledger.json` (0600).
  - `<data>` is `$XDG_DATA_HOME/squad` (default `~/.local/share/squad`) on Linux, `~/Library/Application Support/squad` on macOS, and `%APPDATA%\squad` on Windows.
  - Every admission holds an exclusive OS lock on the separate, never-renamed file `<data>/spend-ledger.lock`. The lock covers the whole sequence: reload ledger → cap check → append reservation → write temp → fsync → rename → fsync the parent directory (Unix; on Windows `MoveFileEx` with `MOVEFILE_WRITE_THROUGH`).
  - Any failure fails closed. No backup copies are kept.
  - Reason: a crash, a change of directory or a second process must not reset or race the cap.
- **DEC-16** DECISION: Existing artifact directories, filenames and the `run.json` schema are kept. Web-only state lives in memory. `localStorage` holds only `squad.prefs.v1` (effects toggle).
  - Reason: interoperability.
- **DEC-17** DECISION: Live fragments render as preformatted text. Completed documents render as sanitized Markdown (react-markdown, no raw HTML, rehype-sanitize, safe link schemes), with a Raw toggle. Documents over 1 MiB open in Raw (see FR-076).
  - Reason: predictability, XSS safety and a bounded main thread.
- **DEC-18** DECISION: Money is computed as integer USD nanos with checked arithmetic, and maximums round up. Display uses 4 decimals.
  - Reason: no floating-point authorization.
- **DEC-19** DECISION: If pricing or limits cannot bound a step, dispatch is blocked with `QUOTE_UNBOUNDED`; no quote is invented.
  - Reason: honest worst case.
- **DEC-20** DECISION: Saved artifacts are exposed only through opaque server IDs from a catalog. Paths are re-validated at every access (FR-062).
  - Reason: the web server is not a file browser.

**Testing**

- **DEC-21** DECISION: Playwright drives the real binary and the real engine. Only OpenRouter is replaced, by `tools/fake-openrouter` through `SQUAD_OPENROUTER_BASE_URL`.
  - That override is honoured only when the binary is built with the cargo feature `test-provider`; release builds use the configured base.
  - Reason: deterministic, free and honest.

**Product boundaries**

- **DEC-22** DECISION: No telemetry, analytics, CDN or external fonts.
  - Reason: local tool privacy.
- **DEC-23** DECISION: Effects are CSS-only and ≤600 ms each. They are triggered only by real events, off under `prefers-reduced-motion`, and can be toggled off in Settings.
  - Reason: personality without obscuring text.
- **DEC-24** DECISION: `squad doctor`, new install scripts and new targets are non-goals.
  - Reason: parity scope; the existing install is kept.
- **DEC-25** DECISION: Restore behaves exactly as the engine's `Restore`. Any paid continuation goes through the normal quote gate.
  - Reason: parity.
- **DEC-26** DECISION: Approval controls are never auto-focused as the default action. On a quote, focus moves to the quote panel heading. Enter inside form fields never approves.
  - Reason: safety plus accessibility.
- **DEC-27** DECISION: The browser opens automatically with the bootstrap URL in local mode unless `--no-open` is given. It never opens in remote or proxy mode.
  - Reason: convenience.
- **DEC-28** DECISION: On SIGINT the process:
  - stops admitting commands;
  - aborts streams;
  - persists reservations as unresolved;
  - exits within 3 s.

  Reason: bounded shutdown without losing accounting.
- **DEC-29** DECISION: Field limits are exactly the TUI limits recorded in `docs/web-parity.md` (filled in during Phase 0).
  - The fallbacks below apply only to fields where the TUI has no limit:
    - idea 1–20,000 chars;
    - debate question 1–4,000 chars;
    - rounds 1–10;
    - request body ≤128 KiB (always applies).
  - Reason: parity, with bounded input.
- **DEC-30** DECISION: A debate save quotes if and only if the engine's save path makes a provider call. The web always sends `SaveDebate` through the engine gate, which decides; the browser never decides.
  - Phase 0 records which modes are paid (V6). Test `debate_summary_quote` asserts the stub count.
  - Reason: the money boundary is enforced in one place regardless of the outcome of V6.
- **DEC-31** DECISION: In local mode, pressing Enter in the `squad web` terminal prints a fresh bootstrap URL. This does not touch run state or existing sessions. If stdin is closed or not a TTY, the feature is silently off.
  - Reason: lets the operator sign in again after expiry or logout without a restart or an HTTP minting endpoint.
- **DEC-32** DECISION: Each ledger entry counts toward the day it was reserved. Day boundaries are per ASM-09. Settlement replaces the entry's reservation in place (§8.3).
  - Reason: unresolved spend blocks its own day and never accumulates forever.

**Assumptions and external facts**

- **ASM-01** ASSUMPTION: The engine can be spawned with channels and no terminal handle. If not, it is extracted in 0.1.3. VERIFY.
- **ASM-02** ASSUMPTION: Cmd and Ev derive or can derive serde. If they contain non-serializable fields (Instant, handles), a thin DTO is added in `src/web/wire.rs`. VERIFY.
- **ASM-03** VERIFY: Whether the existing Ev channel is single-consumer. Web mode is the only consumer (the TUI is not running), so no fan-out from the engine is needed; the projector fans out internally.
- **ASM-04** VERIFY: The repo's tokio version and MSRV. Assume tokio 1.x, axum 0.8 and rustls via `axum-server`. Bump MSRV only with a changelog entry.
- **ASM-05** VERIFY: The existing install channel(s): `cargo install`, GitHub Releases, Homebrew.
- **ASM-06** VERIFY: The OpenRouter usage and pricing fields used by the engine. Behaviour stays unchanged.
- **ASM-07** VERIFY: The license file. Web code uses the same license.
- **ASM-08** VERIFY: Debate event variant names. Placeholders are `DebateStarted`, `DebateTurn`, `DebateJudge`, `DebateDone`.
- **ASM-09** VERIFY: Daily boundary semantics (UTC or local). The existing semantics are reused; UTC applies if none exist.
- **ASM-10** VERIFY: Whether `Combine` already distinguishes v1 from the v2 patch. If not, a `target` field is added (additive).

## 4. Scope

**4.1 MVP (must-have)**

| ID | Scope item |
|---|---|
| MVP-01 | `squad web` with loopback default, bootstrap auth and auto-open. |
| MVP-02 | Four start entries with parity form fields and validation. |
| MVP-03 | Full Plan My Idea, including retry, fallback, skip, combine, Blow it up, rulings, v2 and finale (copy and download). |
| MVP-04 | Default and custom debate: N rounds side by side, blind judge, save log or summary. |
| MVP-05 | Library: list, search, filter, sort, view, Restore, download, malformed-row warnings. |
| MVP-06 | Quote panel, Approve/Decline, run-scoped YOLO, cap gauge, lower-cap action, per-stage costs (estimated, reserved, settled, unknown). |
| MVP-07 | Snapshot reconnect; multi-tab with dedupe and revisions; stale-state spend lock. |
| MVP-08 | Effects with reduced motion; accessibility AA; 360 px reflow. |
| MVP-09 | Remote mode: TLS, token login, rate limit; proxy mode via `--public-origin`. |
| MVP-10 | Root lock, durable ledger, atomic saves. |
| MVP-11 | Playwright on the real binary with the stub; CI; committed dist; docs; rollback. |

**4.2 Later phases (post-MVP stretch)**
- **ST-1** v1/v2 side-by-side diff.
- **ST-2** ZIP export.
- **ST-3** Keyboard shortcut overlay and command palette mirroring TUI keys.
- **ST-4** Sound cues, off by default.
- **ST-5** Browser completion notifications.
- **ST-6** Light theme.
- **ST-7** Read-only share links.
- **ST-8** Translation (strings already in `web/src/strings/en.json`).
- **ST-9** HTML snapshot export.
- **ST-10** `squad doctor`.

**4.3 Non-goals**
- Hosted or multi-tenant SaaS, accounts, or roles.
- Multiple simultaneous runs, or queues.
- Browser-side OpenRouter calls, and API keys in the browser.
- New providers.
- Changing prompts, defaults, judge rules or finale content.
- A new run.json schema.
- Resuming in-flight streams after process death.
- Cancel or pause commands not in the engine.
- Executing the coding-agent prompt.
- Arbitrary file browsing or editing.
- Telemetry.
- Native mobile apps.
- New install scripts or targets.
- TUI and web running in the same root at the same time.

## 5. Users, personas and key scenarios

**5.1 Personas.**
- **P1 Planner:** a dev with an idea.
- **P2 Debater:** a tech lead comparing models.
- **P3 Cost-conscious operator.**
- **P4 Returning user.**
- **P5 Remote/keyboard operator.**

**5.2 User stories**

**US-01 Plan an idea (P1).** (A US-01; B US-1; C US-1; D US-1; E 4.1, 4.2)
- AC-01.1: A valid idea sends `Submit`. Zero stub requests occur before Approve when YOLO is off.
- AC-01.2: After approval, five attributed lanes appear within 500 ms of the first `Member` events.
- AC-01.3: Each lane displays its state as text plus colour:
  - queued, streaming, retrying (n), fallback, done, failed, skipped.
- AC-01.4: A failed lane offers exactly the TUI's choices (Retry → `PrepareRetry` → quote; Skip → `SkipMember`).
- AC-01.5: Copy Finale puts the exact engine text on the clipboard. If denied, the text is selected in a read-only textarea and an announcement says "Copy failed — text selected"; Download yields `finale-prompt.md`.

**US-02 Blow it up (P1).** (A US-02; B US-2; C; D US-5; E 4.3)
- AC-02.1: Blow it up is enabled only after v1 is complete per `allowed_actions`.
- AC-02.2: Each attack streams in its own lane keyed by member.
- AC-02.3: Each ruling shows the literal `ACCEPT`/`REJECT` and its reason.
- AC-02.4: v1 and v2 are both viewable via a toggle.
- AC-02.5: The finale uses the engine-selected final revision.

**US-03 Debate (P2).** (A US-03; B US-3; C US-2; D US-6; E 4.4)
- AC-03.1: Default mode uses TUI defaults. Custom mode exposes the TUI's fields and limits (model A, model B, judge, rounds, question).
- AC-03.2: Chunks never cross columns or rounds, and round headers change only on engine events.
- AC-03.3: The captured judge request body contains no model IDs or names.
- AC-03.4: Save log and Save summary write under `./squad-debates`. Both reopen in the TUI and the web UI.

**US-04 Spend control (P3).** (A US-04; B US-5; C US-4; D US-2–4; E 4.5)
- AC-04.1: The quote shows the following before any paid step:
  - stage, models, included attempts, worst case (4 dp), spent today, reserved, cap, remaining.
- AC-04.2: Decline results in 0 provider calls for that quote.
- AC-04.3: When the worst case exceeds the remaining cap, Approve is disabled with text "Exceeds remaining daily cap", and the engine refuses with `CAP_EXCEEDED` even via direct HTTP.
- AC-04.4: YOLO requires a confirm dialog, shows a header badge `YOLO`, and quotes appear as non-blocking receipts. The cap still blocks.
- AC-04.5: Two tabs approving one quote admit exactly one approval.
- AC-04.6: Reload or a second tab cannot reset the cap.

**US-05 Reconnect and interop (P4).** (A US-05; E 4.6)
- AC-05.1: A refresh mid-stream reconstructs text, quote, costs and legal actions, with no redispatch.
- AC-05.2: While disconnected, a "Reconnecting…" banner shows and spend buttons are disabled.
- AC-05.3: Process restart shows "Server restarted — sign in again" (new process_id). This is distinct from a refresh.
- AC-05.4: A TUI-saved run opens in the web UI, and a web-saved run opens in the TUI.

**US-06 Open saved (P4).** (B US-4; C US-3; D US-7; E 4.7)
- AC-06.1: The library lists both roots newest-first with title, kind, time and total cost.
- AC-06.2: Opening a run makes 0 provider requests and issues no quote.
- AC-06.3: A malformed run shows a row warning while the rest of the list works.
- AC-06.4: The request carries an opaque ID only.

**US-07 Remote and keyboard (P5).** (A US-06; B US-6; C US-5; D US-8; E 4.8)
- AC-07.1: A non-loopback bind missing TLS or a token exits 2 and the port stays closed.
- AC-07.2: An unauthenticated API or SSE request returns 401.
- AC-07.3: A sixth wrong login within 60 s returns 429.
- AC-07.4: Keyboard alone completes plan and debate flows.
- AC-07.5: Reduced motion shows no animation.

## 6. Functional requirements

**Launch and server**

| ID | Requirement |
|---|---|
| FR-001 | `squad` with no args launches the TUI unchanged. `squad web` launches the server and never initializes ratatui or crossterm. |
| FR-002 | `squad web` flags: `--port <u16>` (default 7437), `--bind <ip>` (default 127.0.0.1), `--no-open`, `--public-origin <url>`, `--tls-cert <pem>`, `--tls-key <pem>`, `--token-file <path>`, `--startup-json`. A bind failure exits 1 with the address and OS error before the engine starts. |
| FR-003 | The startup URL is built from the effective mode and the actual bound port:<br>• **local:** `Squad web: http://<bound-ip-or-[::1]>:<port>/#bootstrap=<token>`;<br>• **remote and proxy:** `Squad web: <public-origin>/ (log in with SQUAD_WEB_TOKEN)`, with no secret.<br>`--startup-json` prints `{"mode":…,"url":…,"port":…}` on stdout using the same URL. |
| FR-004 | The browser auto-opens only in local mode, and not with `--no-open`. |
| FR-005 | Both `squad web` and the TUI take the exclusive root lock. A second process prints `Squad already running in <root>` and exits 3 before binding. |
| FR-006 | `GET /` and `/assets/*` serve embedded assets. Non-`/api` unknown paths return `index.html`. `/api/*` unknown paths return JSON 404. |
| FR-007 | `GET /api/v1/health` is unauthenticated and returns exactly `{ok, version, engine}`:<br>• `ok` = the process is serving HTTP (always `true` when it answers);<br>• `engine` = the engine task is alive and accepting Cmds.<br>It returns no run content. |
| FR-008 | SIGINT/SIGTERM shutdown follows DEC-28 and completes in ≤3 s. |
| FR-009 | Local re-sign-in follows DEC-31. Pressing Enter prints a new single-use bootstrap URL (10 min TTL), and earlier unredeemed bootstrap tokens are invalidated. |

**Auth and security**

| ID | Requirement |
|---|---|
| FR-010 | Local mode only: the bootstrap token is redeemed via `POST /api/v1/session {bootstrap}`. It is single-use with a 10-minute TTL. The page removes the fragment with `history.replaceState`. In remote and proxy modes a `{bootstrap}` body returns 401. |
| FR-011 | The session cookie `squad_sid` is host-only, HttpOnly, SameSite=Strict and Path=/. It is `Secure` whenever built-in TLS is configured or `--public-origin` uses `https://`, regardless of the inbound request scheme. Its lifetime is 12 h. `DELETE /api/v1/session` revokes it and closes its SSE streams. |
| FR-012 | Preflight runs before `bind()`:<br>• **Remote** requires a TLS cert and key (loaded and parsed), `--public-origin https://…` and a ≥32-char token. Otherwise it exits 2 with stderr `refusing non-loopback listen: requires --tls-cert, --tls-key, --public-origin and SQUAD_WEB_TOKEN (>=32 chars)`.<br>• **Proxy** requires an `https://` public origin and a ≥32-char token. Otherwise it exits 2 with stderr `refusing proxy mode: requires https --public-origin and SQUAD_WEB_TOKEN (>=32 chars)`. |
| FR-013 | Remote and proxy login: `POST /api/v1/session {token}`, compared in constant time. Failure bodies are identical (`unauthorized`).<br>**Remote mode:**<br>• a peer IP may fail 5 times in any rolling 60 s window; its 6th failure and every login attempt for the next 60 s return 429;<br>• process-wide, the 21st failure in any rolling 60 s window makes all logins return 429 for 60 s.<br>**Proxy mode:**<br>• enforces only the process-wide rule;<br>• never reads `X-Forwarded-For` or `Forwarded`;<br>• `docs/web-remote.md` shows per-IP limiting in Caddy. |
| FR-014 | Every route except `/`, `/assets/*`, `/api/v1/health` and `POST /api/v1/session` requires a session, including SSE. The shell exposes no data. |
| FR-015 | The Host must equal the bound host:port, `localhost:<port>`, or the `--public-origin` authority; otherwise 421. |
| FR-016 | Mutation checks (otherwise 403; there is no CORS):<br>• **`POST /api/v1/session`:** exact Origin, `X-Squad-Client: squad-web`, `Content-Type: application/json`, plus the FR-013 rate limit. No CSRF token.<br>• **All other mutations** (commands, `DELETE /api/v1/session`): a session, exact Origin, `X-Squad-Client`, and `X-Squad-Csrf` matching the token returned by the authenticated `GET /api/v1/session`.<br>`Content-Type: application/json` is required only on requests with a body. |
| FR-017 | Security headers on all responses:<br>• CSP `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'`;<br>• `X-Content-Type-Options: nosniff`;<br>• `Referrer-Policy: no-referrer`.<br>HTML and data responses also get `Cache-Control: no-store`; hashed assets get `immutable`. |
| FR-018 | Data-flow rule:<br>• Login credentials are accepted only in the `POST /api/v1/session` body and are never echoed.<br>• Session IDs travel only in cookie headers. The CSRF token appears only in the authenticated `GET /api/v1/session` and the request header.<br>• Provider API keys never leave the server; `/api/v1/session` returns `key_present: bool` only.<br>• Ideas, prompts and model outputs travel only on authenticated commands, snapshot/delta, library and download responses.<br>• None of these values appear in logs, health, error bodies or diagnostics.<br>• The only exception is the local-mode bootstrap line in the terminal. |

**Start screen**

| ID | Requirement |
|---|---|
| FR-020 | The start screen shows exactly: Plan My Idea, Start Debate, Custom debate, Open a saved plan or debate. It also shows a cap gauge "Spent today $X of $Y (reserved $R)" and an active-run resume card. |
| FR-021 | Form defaults, model selectors, limits and errors match `docs/web-parity.md`. Fallback limits apply only per DEC-29. |

**Plan flow**

| ID | Requirement |
|---|---|
| FR-030 | Plan submit sends `Submit {idea, yolo}`. The YOLO checkbox is unchecked by default. Checking it opens a confirm dialog with the text "Skip approvals for this run. The daily cap still applies." |
| FR-031 | Five writer lanes are keyed by member ID, each showing model, state, attempt, elapsed time and cost.<br>• Desktop: a 3+2 grid.<br>• Below 900 px: a selector plus one lane, with status chips for all five.<br>Clicking a lane opens a reading drawer while the others keep streaming. |
| FR-032 | Retry (`PrepareRetry {member}`) and Skip (`SkipMember {member}`) appear only when listed in `allowed_actions`. |
| FR-033 | Combine is enabled if and only if `allowed_actions` contains `PrepareCombine`. Combine sends `PrepareCombine`, then a quote, then `Combine{target:v1}` streams v1 into a full-width document. If too few writers succeeded, the engine's refusal text is shown verbatim in a `Failed` banner, and 0 provider calls occur. The minimum count comes from the engine (V14). |
| FR-034 | Blow it up sends `PrepareBlow`, then a quote, then:<br>• one attack lane per writer;<br>• a ruling list with ACCEPT (green, ✓) or REJECT (red, ✗) plus the reason;<br>• a separate patched v2 document from `Combine{target:v2}`. |
| FR-035 | The finale shows the final revision, the stage cost table, the saved path label (relative), Copy and Download. The final revision is the engine's `revision` field on the finale event and is never inferred by the client. |
| FR-036 | A v1/v2 toggle is shown. The saved `v2.md` must equal the displayed text. |

**Debate flow**

| ID | Requirement |
|---|---|
| FR-040 | Start Debate sends `Debate` with TUI defaults. Custom debate sends `Debate` with question, model A, model B, judge and rounds. |
| FR-041 | Two columns on desktop and speaker tabs below 900 px, with round dividers keyed by round number. |
| FR-042 | The judge panel stays hidden or in a "Judging…" state until the judge event arrives, then shows the verdict and reason. |
| FR-043 | The judge payload contains no participant identities. This is verified by inspecting the stub request. |
| FR-044 | Save log and Save summary send `SaveDebate {mode: log\|summary}`. Quoting follows DEC-30. |
| FR-045 | After a save failure, `RetrySave` re-attempts the write with 0 new provider calls. |

**Cost and approval**

| ID | Requirement |
|---|---|
| FR-050 | On `Quote` the panel shows:<br>• `quote_id`, stage, models, included attempts;<br>• worst case (4 dp), spent today, reserved, cap, remaining;<br>• Approve and Decline.<br>Approve and Decline send the FR-070 envelope with `payload: {quote_id}`. |
| FR-051 | When the worst case exceeds the remaining cap, Approve is disabled and the text "Exceeds remaining daily cap" is shown. The engine independently refuses with `Failed{code:CAP_EXCEEDED}` and 0 provider calls. |
| FR-052 | A quote is single-use in the engine. Approving a superseded, declined or already-approved `quote_id` returns 409 `STALE_QUOTE`, regardless of idempotency-cache state. |
| FR-053 | YOLO skips manual approval only. Every dispatch (including retries and fallbacks) passes the same cap check. A YOLO quote renders as a receipt. |
| FR-054 | The cost drawer shows estimated, reserved, settled and unknown amounts per stage. Unknown is never rendered as $0.00 actual. Values are engine-provided decimal strings. |
| FR-055 | `LowerDailyCap {usd}` is accepted only if the value is ≤ the launch cap. It blocks new dispatches only. |
| FR-056 | The UI never computes authoritative prices. A gauge mismatch with the ledger beyond $0.0001 is a test failure. |
| FR-057 | An unboundable step is blocked with `QUOTE_UNBOUNDED`. Immediately before dispatch the engine re-prices the quote's execution plan (§8.3). If the new worst case exceeds the approved one, the quote is superseded by a new `Quote` and approval is required again (or, in YOLO, the cap is re-checked). |

**Commands and events**

| ID | Requirement |
|---|---|
| FR-060 | `GET /api/v1/library?kind=&q=&sort=&cursor=` returns 50 per page with opaque `artifact_id`, kind, title, `modified_at`, `total_cost` and warning. Symlinks and escaping paths are ignored. The catalog is rebuilt on startup, on refresh and after `Saved`. Viewing a saved run (`GET /api/v1/library/{id}`) is read-only, makes no engine call, and is allowed while a run is active. |
| FR-061 | Restore sends `{kind:Restore, payload:{artifact_id}}`. The server maps it to the engine's restore input. If a run is active it returns 409 `RUN_BUSY`. |
| FR-062 | `GET /api/v1/library/{id}/files/{name}` downloads only indexed files, as attachments with safe filenames, up to 32 MiB (413 above that).<br>Every detail read, download and Restore re-validates at access time:<br>• canonicalize the path;<br>• confirm it is under the root;<br>• confirm `symlink_metadata` is a regular file and not a symlink or reparse point.<br>A failed check returns 404 and marks the row with a warning. |
| FR-063 | Search, kind filter and newest/oldest sort are supported. |
| FR-070 | `POST /api/v1/commands` takes the canonical body `{request_id: uuid, run_id: string\|null, action_rev: u64, kind: string, payload: object}`. Every kind has a typed payload (`{}` when empty); unknown fields return 400. Equality for DEC-12 is the SHA-256 of the canonical JSON (sorted keys, no whitespace). The kinds are the nine engine Cmds plus `SaveDebate`, `RetrySave` and `LowerDailyCap`. Responses:<br>• 202 `{request_id, run_id, action_rev}` on admission, where `action_rev` is the engine's post-admission revision;<br>• 400 malformed or unknown kind;<br>• 401/403 auth;<br>• 409 `STALE_REVISION` / `ILLEGAL_ACTION` / `RUN_BUSY` / `STALE_QUOTE` / `REQUEST_ID_REUSED` / `REQUEST_ID_EXPIRED`;<br>• 413 over 128 KiB;<br>• 429;<br>• 503 `ENGINE_UNAVAILABLE`.<br>The client sends a dependent command only after its projected state shows `action_rev` ≥ the acknowledged value. |
| FR-071 | Effects:<br>• lane activation pulse ≤300 ms;<br>• writer done glow ≤600 ms;<br>• attack slash/shake ≤300 ms;<br>• ACCEPT/REJECT stamp ≤600 ms;<br>• combine, finale and judge milestone stamp ≤600 ms.<br>Each is triggered only by its event, plays once, and never flashes more than 3 times per second. With `prefers-reduced-motion` or the toggle off, a static badge replaces the animation. |
| FR-072 | The SSE first message is `snapshot {process_id, seq, state}`. Then `delta {seq, …}`, with `: ping` every 15 s. The client reconnects on a gap, a `process_id` change or an error, with backoff 0.5/1/2/5 s capped at 5 s. Text deltas are batched at ≤33 ms and flushed before dependent state changes. |
| FR-073 | A slow subscriber with more than 256 queued deltas is dropped; the engine never blocks. At most 8 concurrent SSE connections are allowed, slow ones included; the 9th gets 429. |
| FR-074 | While disconnected or stale, spend actions are disabled. After transport ambiguity the client reuses the same `request_id` and never auto-issues a fresh paid command. |
| FR-075 | Auto-follow is on when within 48 px of the bottom. Scrolling up suspends it, and a "Jump to live" button resumes it. |
| FR-076 | Live text is shown as `pre-wrap`. Completed documents are sanitized Markdown with a Raw toggle. `javascript:` and `data:` links are stripped. External links require a click and use `noopener noreferrer`. Remote images are not loaded. Documents >1 MiB:<br>• open in Raw, appended as 256 KiB `<pre>` chunks via `requestIdleCallback` (fallback `setTimeout(0)`);<br>• switching to Markdown shows "Large document — rendering may be slow" and then renders. |

**Persistence and failure states**

| ID | Requirement |
|---|---|
| FR-080 | Artifacts are written only by shared engine save code into `./squad-prds` / `./squad-debates`. They are staged in a same-parent temp dir and renamed before `Saved` is emitted. Staging dirs are ignored by the catalog. |
| FR-081 | A save failure keeps content in memory, shows "Save failed: <reason>" and offers Retry save. |
| FR-082 | Live text over 16 MiB per run aborts further dispatch, preserves accounting and shows `LIVE_LIMIT`. |
| FR-083 | An engine panic is caught, the run is marked failed with `INTERNAL`, the server keeps serving, and health returns `{ok:true, engine:false}`. |
| FR-084 | Distinct visible error states exist for conflict, oversized input, provider error, disk failure, process restart, expired session and cap. An expired local session shows "Session expired — press Enter in the Squad terminal for a new sign-in link". |
| FR-085 | The Settings page shows:<br>• effects toggle;<br>• read-only config view (model IDs, cap, base URL host);<br>• key present/missing;<br>• connection status;<br>• Lower cap. |

## 7. Non-functional requirements

**Performance**

| ID | Target |
|---|---|
| NFR-PERF-1 | p95 engine event to visible DOM ≤150 ms; 5 lanes; 100 events/s total; 30 s; CI reference runner, Chromium. (A, D) |
| NFR-PERF-2 | Startup to listening ≤1.0 s; first usable screen ≤2.0 s over loopback. (A, D) |
| NFR-PERF-3 | JS ≤250 KiB gzip and CSS ≤50 KiB gzip; the binary grows by ≤4 MiB. (C, D, E) |
| NFR-PERF-4 | No delta lost: final lane text equals the stub text byte-for-byte for 5×20,000 tokens. (B, D) |
| NFR-PERF-5 | Server RSS ≤250 MB and tab memory ≤250 MB during a full plan + blow run. (C, D) |
| NFR-PERF-6 | A restored 5 MiB document has no long task >200 ms. (E) |
| NFR-PERF-7 | Median FPS ≥55 during a 10 s effect sequence. (E) |

**Security**

| ID | Target |
|---|---|
| NFR-SEC-1 | 256-bit random bootstrap and session IDs; bootstrap single-use with 10-minute TTL; sessions 12 h. (A) |
| NFR-SEC-2 | Zero listen sockets on non-loopback without TLS and a token (test asserts the port is closed). (A, B, D) |
| NFR-SEC-3 | 200 malformed header and origin fuzz requests produce 0 HTTP 500s. (D) |
| NFR-SEC-4 | `cargo audit` and `npm audit --omit=dev` report 0 high or critical advisories at release. (D) |
| NFR-SEC-5 | Grep of all responses, SSE, logs and files for the test API key and token finds 0 matches. (D) |

**Privacy**

| ID | Target |
|---|---|
| NFR-PRV-1 | An egress test sees only the provider host; there are 0 third-party frontend requests. (all) |
| NFR-PRV-2 | No run content in localStorage or IndexedDB, and no service worker. (A, B) |
| NFR-PRV-3 | The ledger file is 0600 on Unix. (D) |

**Accessibility**

| ID | Target |
|---|---|
| NFR-A11Y-1 | WCAG 2.2 AA: text contrast ≥4.5:1; UI contrast ≥3:1; focus ring ≥2 px. (all) |
| NFR-A11Y-2 | 0 serious or critical axe violations on start, plan, debate, library, quote panel, settings and login. (A, B, E) |
| NFR-A11Y-3 | Keyboard-only completion of plan and debate at 360 px and 1280 px. (A, E) |
| NFR-A11Y-4 | Live regions announce stage and status changes only, ≤3 announcements per writer per run. (A, D, E) |
| NFR-A11Y-5 | Reflow at 360 px and 200% zoom with no horizontal page scroll. (A, E) |

**Reliability**

| ID | Target |
|---|---|
| NFR-REL-1 | A tab disconnect never cancels a run. A loopback reconnect converges in ≤2 s. A 60 s interruption ends with the same final projection. (A, E) |
| NFR-REL-2 | A reservation is persisted before dispatch. A crash or midnight cannot unlock ambiguous spend. A ledger write failure fails closed. (A, D) |
| NFR-REL-3 | Reconnect produces 0 duplicate commands, approvals or saves. (E) |
| NFR-REL-4 | Existing TUI golden tests pass byte-for-byte after normalization. (D) |
| NFR-REL-5 | Shutdown completes in ≤3 s. (B) |

**Observability**

| ID | Target |
|---|---|
| NFR-OBS-1 | `tracing` JSON logs to stderr record:<br>• startup mode and version;<br>• route template, status and duration;<br>• run_id and phase transitions;<br>• error codes and SSE connects, drops and overflows;<br>• ledger codes.<br>No content or secrets. `RUST_LOG` is supported. (A, C, D, E) |

**Compatibility**

| ID | Target |
|---|---|
| NFR-COMPAT-1 | Latest two stable Chrome, Edge, Firefox and Safari. Existing OS targets (VERIFY). (D, E) |

## 8. Architecture and technical design

**8.1 Stack**

| Layer | Choice | Reason |
|---|---|---|
| Engine | Existing Rust, tokio and serde engine. Existing Cmd/Ev are kept, with the additive pieces in §1.1 | Reuse |
| HTTP | axum 0.8, tower-http (trace, limit, set-header), axum-server + rustls for TLS | tokio-native SSE |
| Embed | rust-embed over `web/dist` | One binary |
| Locks | `fs4` (VERIFY crate name/maintenance) for advisory locks | Cross-platform |
| Randomness and compare | `rand` (OsRng) and `subtle`; `sha2` for body digests | NFR-SEC-1, DEC-12 |
| Open browser | `open` crate | Auto-open |
| Frontend | React 19, TS 5 strict, Vite 6, CSS Modules, react-markdown + remark-gfm + rehype-sanitize | DEC-09 |
| Tests | cargo test, Vitest + Testing Library, Playwright + @axe-core/playwright | |
| Stub | `tools/fake-openrouter` (axum bin) with scripted SSE, failures, usage and a request log at `GET /__log` | DEC-21 |
| Types | `web/fixtures/wire/*.json` generated by `cargo test wire_fixtures -- --write`; TS types hand-written and checked against them in Vitest | Fixture-based, no ts-rs dependency |

**8.2 Components**

```
Browser (React SPA, embedded)
  POST /api/v1/commands ──► web::api (auth, idempotency) ──► Cmd mpsc ──► Engine: admission ──► engine task
  GET  /api/v1/events   ◄── web::projection (RunState, seq, subscribers) ◄── Ev mpsc ◄──────── engine task
  GET  /api/v1/library  ──► web::catalog (opaque IDs, access-time validation)          │
                                                                                     ├─ spend ledger (lock → reserve → dispatch → settle)
                                                                                     ├─ OpenRouter (only egress)
                                                                                     └─ ./squad-prds, ./squad-debates (staged atomic writes)
```

- **Admission** lives in the engine (`src/engine/admission.rs`) and is used by both the TUI and web; the TUI passes its current `action_rev`. It serializes admission, validates `run_id`, `action_rev`, phase legality and `quote_id` (single-use), and replies on a oneshot with `{action_rev}` or an error code.
- **The engine is the sole owner of `action_rev` and `allowed_actions`.**
  - `action_rev` increments by 1 on every admitted command.
  - It also increments on every engine transition that changes `phase`, `quote` or `allowed_actions`, including `Failed` and stream completion.
  - It never increments on text chunks.
  - After every increment the engine emits `Ev::Control {action_rev, phase, allowed_actions}`, which is ordered on the Ev channel before any later event.
- **The web adapter** (`src/web/api.rs`) owns transport idempotency.
  - It registers `request_id` atomically as in-flight, storing the body digest, before forwarding. A concurrent duplicate waits for the same result.
  - It keeps every record for the active run, with the run's `run_id` as an epoch.
  - When a new run starts, records of the previous run are dropped, and later retries carrying those IDs return 409 `REQUEST_ID_EXPIRED` and are never admitted.
  - There are at most 4,096 records per run. The 4,097th new command returns 409 `RUN_BUSY` (runs need well under 100).
  - Commands without a run (`Submit`, `Debate`, `Restore`) are recorded under the epoch they create.
- **The projector** is a single task. It applies Ev to `RunState` (taking `action_rev`/`allowed_actions` only from `Control`), increments `seq`, and fans out to bounded per-subscriber queues (256).
- **Snapshot capture and subscriber registration** happen in one critical section.

**8.3 Data model**

`RunState` (server, in memory) contains:

| Field | Content |
|---|---|
| `process_id` | Process identifier |
| `run_id` | Active run |
| `kind` | plan or debate |
| `phase` | Current phase (from `Control`) |
| `action_rev` | Revision counter (from `Control`) |
| `allowed_actions` | Actions legal now (from `Control`) |
| `lanes` | Map keyed `(stage, member)` or `(round, side)` → `{state, attempt, model, text, cost}` |
| `documents` | `{v1, v2, finale, finale_revision, transcript, verdict, summary}` |
| `quote` | `Option<Quote>` |
| `budget` | `{cap, launch_cap, spent_settled, reserved, unknown}` |
| `costs` | Per-stage costs |
| `failure` | Current failure, if any |
| `saved` | Saved artifact IDs |
| `yolo` | Run-scoped flag |

`Quote` fields: `quote_id`, `stage`, `models`, `included_attempts`, `max_tokens`, `worst_case_nanos`, `currency:"USD"`, `pricing_stale`, `policy_version`.

- The engine keeps an execution plan per quote. It holds, per call:
  - model and fallback model;
  - max input and output tokens;
  - max attempts;
  - prompt and completion rates;
  - request fee.
- Every attempt is charged against the quote's single reservation.
- A dispatch whose attempts would exceed the plan is refused with `QUOTE_UNBOUNDED`.

Ledger fallback file (only if the engine has no durable store):
```json
{"schema":1,"days":{"2026-01-15":{"entries":[{"quote_id":"…","run_id":"…","stage":"writers","reserved_nanos":120000000,"actual_nanos":null,"state":"reserved|settled|released|unknown"}]}}}
```

- An entry lives under the day it was reserved (DEC-32). Late settlement updates that same entry in place.
- **Per-entry charge:**

  | State | Charge |
  |---|---|
  | `settled` | `actual_nanos` |
  | `reserved` or `unknown` | `reserved_nanos`, or `actual_nanos` if it is known and larger |
  | `released` | 0 |

- **Spent today** = the sum of charges for entries under today's key only. There is no double count, because settlement replaces the reservation.
- **Admission** passes if spent today + new `worst_case_nanos` ≤ the in-process cap, checked while holding `spend-ledger.lock`.
- **Release** happens only when the call is provably unsent.
- **Usage above the reservation** is recorded as `actual_nanos`. Further paid work is then refused with `OVER_RESERVE` for the rest of that day; it clears at the next daily boundary.

Catalog entry (server-only paths): `{artifact_id, kind, root, run_json, files[], title, modified_at, total_cost, warning}`.

**8.4 Interfaces**

| Method | Path | Notes |
|---|---|---|
| GET | `/`, `/assets/*` | Shell and assets |
| GET | `/api/v1/health` | `{ok, version, engine}`, unauthenticated |
| POST | `/api/v1/session` | `{bootstrap}` (local) or `{token}` (remote, proxy) → 204 and cookie |
| GET | `/api/v1/session` | `{csrf, mode, key_present, expires_at}` |
| DELETE | `/api/v1/session` | 204 |
| GET | `/api/v1/events` | SSE `snapshot` and `delta` |
| POST | `/api/v1/commands` | Envelope per FR-070 |
| GET | `/api/v1/library` | Paged listing |
| GET | `/api/v1/library/{id}` | Read-only details: `{artifact_id, kind, title, modified_at, total_cost, warning, stage_costs:[{stage, settled, unknown}], files:[{name, bytes}], documents:{<name>: text}}`. `documents` includes each indexed `.md` file ≤32 MiB. |
| GET | `/api/v1/library/{id}/files/{name}` | Download |

**Command mapping.**

| UI action | Command (payload) |
|---|---|
| Plan form | `Submit {idea, yolo}` |
| Approve/Decline buttons | `Approve` / `Decline` `{quote_id}` |
| Combine | `PrepareCombine {}` |
| Retry | `PrepareRetry {member}` |
| Skip | `SkipMember {member}` |
| Blow it up | `PrepareBlow {}` |
| Library Restore | `Restore {artifact_id}` (artifact_id → validated engine path) |
| Debate forms | `Debate {question?, model_a?, model_b?, judge?, rounds?, yolo}` |
| Save buttons | `SaveDebate {mode}` / `RetrySave {}` |
| Settings | `LowerDailyCap {usd}` |

**Event projection.**

| Ev | Effect on state |
|---|---|
| `Control` | `action_rev`, `phase`, `allowed_actions` |
| `Pricing` | Updates budget |
| `Quote` | Updates the pending quote |
| `Started` | Updates the lifecycle |
| `Member` | Writer lanes |
| `Combine{target}` | v1 if `target=v1`, v2 if `target=v2` |
| `Attack` | Attack lanes |
| `Rule` | Ruling list |
| Debate events | Rounds and verdict |
| Finale | `finale`, `finale_revision` (engine field) |
| `Failed` | Stage/lane failure |
| `Saved` | Catalog ID |

The projection match is exhaustive, so adding an Ev variant fails compilation.

**8.5 Error codes.**
`BAD_REQUEST`, `UNKNOWN_KIND`, `UNAUTHORIZED`, `FORBIDDEN_ORIGIN`, `MISDIRECTED_HOST`, `STALE_REVISION`, `ILLEGAL_ACTION`, `RUN_BUSY`, `STALE_QUOTE`, `REQUEST_ID_REUSED`, `REQUEST_ID_EXPIRED`, `PAYLOAD_TOO_LARGE`, `RATE_LIMITED`, `ENGINE_UNAVAILABLE`.

Engine failure codes (events): `CAP_EXCEEDED`, `DECLINED`, `QUOTE_UNBOUNDED`, `OVER_RESERVE`, `LEDGER_UNAVAILABLE`, `PROVIDER_ERROR`, `SAVE_FAILED`, `LIVE_LIMIT`, `INTERNAL`.

**8.6 Infrastructure.** No hosting; the user runs the binary.
- **Remote:** built-in TLS on the bind address.
- **Proxy:** bind loopback with an https `--public-origin` and a token. `docs/web-remote.md` includes a Caddy example with per-IP rate limiting and SSE flushing.

**8.7 Security design summary.**
- Bootstrap (local) or token (remote, proxy) login, then a cookie.
- CSRF token, Origin, custom header and Host checks; session creation is exempt from CSRF only.
- CSP; sanitized Markdown; opaque artifact IDs validated at access time.
- TLS required for non-loopback; rate limiting.
- Engine-side quote and cap enforcement, a cross-root locked durable ledger, and the root lock.

**8.8 Layout**
```
src/main.rs                 # clap: TUI default | web subcommand
src/engine/                 # existing; + admission.rs, spend.rs (if needed), spawn without terminal types
src/tui/                    # existing + root lock call + admission rev passing
src/web/{mod.rs,config.rs,auth.rs,api.rs,projection.rs,sse.rs,catalog.rs,assets.rs,errors.rs,wire.rs}
web/{package.json,vite.config.ts,index.html,dist/}
web/src/{main.tsx,App.tsx,api/{client.ts,sse.ts,types.ts},state/{runReducer.ts,store.tsx},
         pages/{Home,NewPlan,NewDebate,Run,Library,Settings,Login}.tsx,
         components/{plan,debate,quote,cost,library,markdown,effects}/,styles/{tokens.css,global.css},strings/en.json}
web/tests/e2e/*.spec.ts   web/fixtures/wire/*.json
tools/fake-openrouter/    tests/fixtures/{saved,openrouter}/   tests/web_*.rs
docs/{web-parity.md,web-operations.md,web-remote.md,a11y-checklist.md}
```

**8.9 Design tokens.**

| Token | Value |
|---|---|
| bg | `#12141a` |
| text | `#e8e6e3` |
| accent (cost/YOLO) | `#e8b84a` |
| writer | `#5ccfe6` |
| ACCEPT | `#5fd068` |
| REJECT | `#e85d4c` |
| Monospace | `ui-monospace, SFMono-Regular, Menlo, monospace` |
| Sans | `system-ui` |

- All pairs are contrast-checked in a unit test.
- The stage rail reads Writers → Combine → Ultimate → Blow it up → v2 → Finale.
- The quote panel is sticky at the bottom and never covers lanes; lanes have bottom padding equal to the panel height.

## 9. Phases and milestones

Owner roles:
- **RE** — Rust engineer
- **FE** — frontend engineer
- **QA**
- **MT** — maintainer

Estimates are in engineer-days; the total is about 34.

### Phase 0 — Contract audit (3 d)

Goal: verified engine contracts, fixtures, stub and lock. Entry: repo access. Dependencies: none.

**Milestone 0.1 — Audit**

- **0.1.1 Parity inventory**
  - Build: `docs/web-parity.md` listing every menu path, Cmd/Ev variant, paid boundary, save variant, limit and default.
  - Owner: RE. Deps: none. Inputs: source code. Output: document.
  - DONE: every enum variant and menu branch has a row, reviewed and approved by MT in a PR.
- **0.1.2 Wire fixtures**
  - Build: JSON fixtures per Cmd/Ev in `web/fixtures/wire/`.
  - Owner: RE. Deps: 0.1.1. Output: fixtures and the `wire_fixtures_roundtrip` test.
  - DONE: the test passes, and the fixture count equals the variant count.
- **0.1.3 Engine spawn without terminal types**
  - Build: `engine::spawn(cmd_rx, ev_tx, cfg)`.
  - Owner: RE. Deps: 0.1.1.
  - DONE: `src/web` has no ratatui/crossterm imports (`cargo tree`/`rg` check); TUI tests pass.
- **0.1.4 Saved fixtures and TUI golden tests**
  - Owner: QA. Deps: 0.1.3. Output: `tests/fixtures/saved/`.
  - DONE: golden run.json and markdown match after normalization on Linux, macOS and Windows CI.
- **0.1.5 fake-openrouter**
  - Build: scripted streams (success; 500 then success; stall; malformed; missing usage), the `/__log` endpoint, and the `test-provider` feature with base override.
  - Owner: RE.
  - DONE: smoke test passes; a release build ignores `SQUAD_OPENROUTER_BASE_URL` (test).
- **0.1.6 Root lock in TUI and web**
  - Owner: RE.
  - DONE: two subprocesses on one root, and the second exits 3 before binding.

Milestone 0.1 DONE: 0.1.1–0.1.6 DONE and CI green.
Phase 0 DONE: the existing TUI suite passes and the parity document is approved.

### Phase 1 — Server shell and auth (4 d)

Goal: secure embedded server. Entry: Phase 0 DONE.

**Milestone 1.1 — Shell**

- **1.1.1 CLI subcommand and flags (FR-001–004, FR-008)**
  - Owner: RE.
  - DONE: CLI tests cover defaults, `--port 0` and `--no-open` (mock opener not called); `squad` still routes to the TUI; SIGINT exits ≤3 s.
- **1.1.2 Embed and serve the placeholder; SPA fallback; health (FR-006, FR-007)**
  - Owner: RE.
  - DONE: `/` returns 200 HTML; `/api/v1/nope` returns JSON 404; health returns `{ok,version}`; this works from a temp dir without `web/`.

**Milestone 1.2 — Auth**

- **1.2.1 Bootstrap session (FR-010, FR-011, FR-014)**
  - Owner: RE.
  - DONE: tests cover first redemption 204, replay 401, expiry 401, unauthenticated SSE 401, and the cookie attributes.
- **1.2.2 Host, Origin, header, CSRF and security headers (FR-015–017)**
  - Owner: RE.
  - DONE: integration tests show 421 for a bad Host, 403 for each missing proof, and the CSP present on all routes.
- **1.2.3 Remote preflight, TLS and token login with rate limit (FR-012, FR-013)**
  - Owner: RE.
  - DONE: each missing parameter exits 2 with the exact string and the port stays closed; a 31-char token is refused and a 32-char token accepted; a valid TLS login works; the 6th failure returns 429.
- **1.2.4 Proxy mode via `--public-origin`**
  - Owner: RE.
  - DONE: a loopback server with public origin `https://squad.test` accepts that Host and Origin and rejects others.

Milestones 1.1 and 1.2 DONE: items above are DONE.
Phase 1 DONE: the auth suite is green and `ss -ltn` shows loopback only by default.

### Phase 2 — Control plane (6 d)

Goal: safe commands, events and money. Entry: Phase 1 DONE.

**Milestone 2.1 — Admission and events**

- **2.1.1 Command envelope and admission (FR-070, FR-052)**
  - Owner: RE.
  - DONE: one test per kind confirms the recorded Cmd; 400, 409 (each code), 413 and 503 are covered.
- **2.1.2 Dedupe and revisions (DEC-12)**
  - DONE: same ID returns the original result; a changed body returns 409; concurrent duplicate approvals from two clients produce one engine transition.
- **2.1.3 Projector and RunState (8.3)**
  - DONE: an exhaustive match compiles; fixture sequences produce the expected lanes, documents and quote, checked against golden JSON.
- **2.1.4 SSE snapshot, deltas, heartbeat, batching, overflow and 8-connection limit (FR-072, FR-073)**
  - DONE: integration tests cover reconnect returning the identical state with no redispatch; a 257-deep slow client is dropped while the engine is not delayed (timing assert); heartbeat within 16 s; the 9th connection gets 429.

**Milestone 2.2 — Money**

- **2.2.1 Ledger reservations (DEC-15, NFR-REL-2)**
  - DONE: crash after reserve leaves the reservation counted on restart; an injected write error leaves the previous file valid and blocks dispatch; midnight with an unresolved entry stays counted.
- **2.2.2 Quote bounds and cap gate (FR-051, FR-053, FR-057, DEC-18)**
  - DONE: cap $0.05 against a $0.12 worst case gives `CAP_EXCEEDED` with 0 stub requests in manual and YOLO mode; exactly-at-limit is allowed; an unbounded step gives `QUOTE_UNBOUNDED`.
- **2.2.3 LowerDailyCap and unknown usage (FR-054, FR-055)**
  - DONE: raising the cap returns 409; lowering it blocks the next dispatch only; missing usage shows as unknown, not $0.

Milestone 2.1 DONE: two-tab demo with one effective approval.
Milestone 2.2 DONE: money tests green with stub request counts.
Phase 2 DONE: no paid path exists outside admission (code review checklist plus tests).

### Phase 3 — Frontend foundation (4 d)

Goal: shell, store, quote, library. Entry: Phase 2 DONE.

**Milestone 3.1 — Foundation**

- **3.1.1 Vite/React scaffold, tokens, routes, committed dist and CI diff check (DEC-10)**
  - Owner: FE.
  - DONE: lint, typecheck, test and build pass; budget check ≤250/50 KiB; CI fails on a modified dist.
- **3.1.2 API client, SSE, reducer and stale lock (FR-072, FR-074)**
  - DONE: Vitest covers snapshot replace, ordered deltas, gap → reconnect, `process_id` change → login screen; spend buttons are disabled while stale.
- **3.1.3 Login and bootstrap page**
  - DONE: Playwright reads the `--startup-json` URL, lands authenticated, and the fragment is removed (`location.hash` empty).
- **3.1.4 Home, header gauge, quote panel, cost drawer, settings (FR-020, FR-050, FR-051, FR-054, FR-085, DEC-26)**
  - DONE: Playwright shows four entries; Approve/Decline post the correct bodies; over-cap Approve is disabled; Enter in the idea field does not approve; settings shows key present or missing.
- **3.1.5 Library list, search, filter, sort, details, Restore, download (FR-060–063)**
  - DONE: Playwright covers both filters, both sorts and search; the Restore body has only `artifact_id`; downloaded bytes equal the file; a malformed row shows a warning.
- **3.1.6 Markdown, copy, follow-output (FR-075, FR-076)**
  - DONE: an XSS fixture creates no `<script>` and no dialog; copy failure shows the fallback text; scrolling up suspends follow.

Milestone 3.1 DONE and Phase 3 DONE: the items above pass on the embedded page, not a dev server.

### Phase 4 — Plan parity (6 d)

Entry: Phase 3 DONE.

**Milestone 4.1 — Plan**

- **4.1.1 Idea form, YOLO confirm and submit (FR-030)**
  - DONE: the stub log is empty before approval; YOLO cancel leaves it off; confirm shows the badge.
- **4.1.2 Five lanes, states, drawer, Retry, Skip (FR-031, FR-032)**
  - DONE: deltas for member 2 appear only in lane 2; the retry, fallback and skip fixtures show correct chips; commands carry the right member ID.
- **4.1.3 Combine and v1 (FR-033)**
  - DONE: v1 equals the stub text and is rendered as Markdown with a Raw toggle.
- **4.1.4 Blow it up, attacks, rulings, v2 toggle (FR-034, FR-036)**
  - DONE: N attacks with N rulings, each with a literal verdict and reason; `v2.md` on disk equals the displayed text.
- **4.1.5 Finale, copy, download, cost table (FR-035)**
  - DONE: clipboard text equals the engine finale; the download is named `finale-prompt.md`; stage totals equal `run.json`.
- **4.1.6 Save and failure (FR-080–084)**
  - DONE: an induced disk failure followed by Retry save leaves the stub count unchanged; the 16 MiB limit shows `LIVE_LIMIT`; an engine panic gives a failed state and health `false`.

Milestone 4.1 DONE and Phase 4 DONE: `plan_full_flow` passes.

### Phase 5 — Debate parity (4 d)

Entry: Phase 3 DONE.

**Milestone 5.1 — Debate**

- **5.1.1 Default and custom forms (FR-040, FR-021)**
  - DONE: rounds 0 and 11 are rejected (or engine limits apply); the custom values appear in the posted command.
- **5.1.2 Side-by-side rounds and mobile tabs (FR-041)**
  - DONE: a 3-round fixture produces A1 B1 A2 B2 A3 B3 in the correct cells.
- **5.1.3 Blind judge (FR-042, FR-043)**
  - DONE: the judge panel is hidden before the event and visible after; the stub judge body contains no model IDs.
- **5.1.4 Save log/summary and RetrySave (FR-044, FR-045)**
  - DONE: `log` and `summary` files plus `run.json` exist; the summary is quote-gated if paid; both reopen in web and in the TUI (manual check recorded).

Milestone 5.1 DONE and Phase 5 DONE: `debate_standard` and `debate_custom` pass.

### Phase 6 — Effects and accessibility (3 d)

Entry: Phases 4 and 5 DONE.

**Milestone 6.1**

- **6.1.1 Effects layer (FR-071)**
  - DONE: classes are added on events and removed by 600 ms; no frame >50 ms during the stream.
- **6.1.2 Reduced motion and toggle**
  - DONE: emulated reduce gives 0 animations (computed `animation-name: none`); the toggle persists in `squad.prefs.v1`.
- **6.1.3 Keyboard, focus, live regions, reflow (NFR-A11Y-1–5)**
  - DONE: keyboard-only plan and debate pass; axe reports 0 serious; ≤3 announcements per writer; no horizontal scroll at 360 px.

Milestone 6.1 DONE and Phase 6 DONE: items DONE and the axe report is attached in CI.

### Phase 7 — Hardening and release (4 d)

Entry: Phase 6 DONE.

**Milestone 7.1 — Verification**

- **7.1.1 Full Playwright suite (§11.3) in CI**
  - Owner: QA. Runs Chromium on every PR, and Firefox and WebKit at release.
  - DONE: 0 failures and 0 retries-needed.
- **7.1.2 Performance and security suites (NFR-PERF, NFR-SEC)**
  - DONE: results are recorded in `docs/web-operations.md#verification`, and every threshold is met.

**Milestone 7.2 — Release**

- **7.2.1 Release pipeline: existing targets, embedded assets, checksums**
  - DONE: a clean VM without Node runs the existing install command and serves `/` and the TUI.
- **7.2.2 Docs: README Web UI, operations, remote, troubleshooting**
  - DONE: `rg` finds `127.0.0.1:7437`, `SQUAD_WEB_TOKEN` and "YOLO does not lift the daily cap".
- **7.2.3 Prerelease ≥7 days and rollback drill**
  - Owner: MT.
  - DONE: the drill reinstalls the previous version and old artifacts open; there are 0 open defects in auth bypass, duplicate dispatch, cap bypass or artifact loss.

Milestones 7.1 and 7.2 DONE: items DONE.
Phase 7 DONE: stable tag published after the launch gate.

## 10. Definition of done

- Every phase, milestone and line item in §9 carries a DONE block.
- **Tagged tests:** each test in §11.2 and §11.3 tagged `[item X.Y.Z]` is part of that item's DONE.
  - Where a tagged test states a refined criterion, it supersedes the §9 wording. This applies to 1.2.3 (rate-limit windows), 1.2.4 (proxy token), 2.1.2 (expiry), 2.1.4 (overflow and heartbeat) and 2.2.1 (midnight and cross-root).
- **Phase 0 DONE** additionally requires that `docs/web-parity.md` records:
  - every field limit and default;
  - the cap config file and key;
  - whether each debate save mode is paid (V6);
  - whether `Combine` carries a target (ASM-10).
- **Global DoD** for any item:
  - code merged with tests;
  - `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --locked`, `npm run lint`, typecheck and Vitest all green;
  - the dist diff check is green;
  - no new secret appears in logs (redaction test).
- **Release DoD:**
  - SM-1 to SM-8 are met and recorded;
  - the prerelease has been out ≥7 days;
  - MT has walked through both interfaces;
  - the rollback drill has passed.

## 11. Testing and QA plan

**11.1 Unit tests.**

Rust:
- `quote_rejects_unbounded_attempt`
- `quote_repriced_up_is_superseded`
- `cap_exact_limit_allowed_one_nano_over_refused`
- `cap_counts_unknown_usage`
- `spent_today_settle_replaces_reservation` (no double count)
- `entry_counts_on_reservation_day_only`
- `yolo_resets_per_run`
- `stale_revision_cannot_dispatch`
- `action_rev_not_bumped_by_text_chunks`
- `request_id_reuse_conflict`
- `canonical_body_digest_key_order_independent`
- `projection_lane_keys`
- `combine_target_routes_v1_v2`
- `catalog_rejects_symlink_and_dotdot`
- `classify_bind_loopback` (127.0.0.1 and ::1 vs 0.0.0.0 and LAN)
- `mode_selection_local_remote_proxy`
- `startup_url_per_mode`
- `token_len_31_reject_32_accept`
- `session_expiry_closes_stream`
- `secure_cookie_set_for_https_public_origin`
- `ledger_atomic_write_failure_keeps_prior`

TypeScript:
- reducer ordering, gap and snapshot;
- waits for ack rev before a dependent command;
- lane separation and debate round keying;
- quote stale disable;
- money display from decimal strings;
- follow threshold;
- library selectors;
- sanitizer;
- large-document Raw chunking.

**11.2 Integration tests (`tests/web_*.rs`, real binary in a temp root with the stub).**
- Writer 500 → retry → fallback; skip; judge blindness.
- Simultaneous approvals.
- `[item 2.1.2]` `idempotency_full_run`:
  - 200 commands, then a retry of an early still-legal request returns its original result;
  - a retry carrying the previous run's ID returns `REQUEST_ID_EXPIRED` with 0 stub calls;
  - a second `Approve` of a consumed `quote_id` returns `STALE_QUOTE`.
- `[item 2.1.4]` SSE:
  - a client with ≥257 queued deltas is dropped while engine per-event latency stays within the NFR-PERF-1 budget;
  - the server-measured heartbeat gap is ≤20 s;
  - with 8 connections open (including a slow one), the 9th returns 429.
- `[item 2.2.1]` Ledger:
  - crash after reserve stays counted on restart;
  - write failure fails closed;
  - a reservation at 23:59 dispatched at 00:01 counts on the reserving day only (clock-controlled);
  - a late settlement updates that entry in place;
  - `OVER_RESERVE` blocks until the next boundary.
- `[item 2.2.1]` `two_roots_cap_race`: two processes in different roots, each quoting 60% of the cap, approve concurrently. Exactly one dispatches, and both outcomes are recorded in the ledger.
- `[item 1.2.3]` Rate limits:
  - 5 failures pass and the 6th returns 429 for 60 s (rolling window);
  - 21 failures from distinct test IPs give process-wide 429.
- `[item 1.2.4]` Proxy mode:
  - a missing or 31-char token, or an `http://` public origin, exits 2 and the port stays closed;
  - a `{bootstrap}` login returns 401;
  - `X-Forwarded-For` is ignored;
  - the cookie is `Secure`.
- `[item 1.2.1]` Local re-sign-in: the session expires mid-stream; Enter on stdin prints a new URL; redeem → snapshot equals the prior state with 0 extra stub calls.
- `[item 3.1.5]` `artifact_swap`: an indexed file is replaced with a symlink after catalog build; detail, download and Restore all return 404.
- `[item 3.1.5]` `view_during_active_run`: viewing returns 200; Restore returns 409 `RUN_BUSY`.
- Health: `{ok:true, engine:true}`, then after an induced panic `{ok:true, engine:false}`.
- Disk-full save retry.
- Invalid remote config never binds; occupied port exits 1; second root process exits 3.
- Legacy fixtures restore.
- TUI deserializes web-saved run.json.

**11.3 Playwright (real page, real engine, stub only).**
1. `plan_full_flow`
2. `plan_manual_approval` (0 calls before Approve)
3. `plan_retry_fallback_skip`
4. `plan_decline` (0 calls)
5. `debate_standard`
6. `debate_custom`
7. `restore_plan_and_debate` (0 calls)
8. `reconnect_mid_stream` (equal to the control text)
9. `reconnect_pending_quote`
10. `two_tab_race`
11. `stale_quote`
12. `cap_blocks_manual_and_yolo`
13. `yolo_confirm_cancel`
14. `lower_cap`
15. `bootstrap_reuse_rejected`
16. `remote_tls_login_and_rate_limit`
17. `host_origin_rejected`
18. `artifact_security`
19. `markdown_xss`
20. `keyboard_only_plan`
21. `reduced_motion`
22. `mobile_360`
23. `axe_all_screens`
24. `save_failure_retry`
25. `[item 4.1.3]` `plan_skip_below_minimum`: skip writers until the engine refuses; Combine is disabled or shows the verbatim refusal banner; 0 stub calls.
26. `[item 5.1.4]` `debate_summary_quote`: the stub count and quote presence on Save summary match the parity document's paid flag.
27. `[item 3.1.6]` `large_document_raw`: a 5 MiB restore opens in Raw with no long task >200 ms.

All tests assert stub request counts and files on disk.

**11.4 Security.**
- Fuzz with 200 malformed requests.
- Traversal list (`../`, `%2e%2e`, absolute paths, symlinks).
- Egress monitor.
- Key/token grep (logs, health and error bodies only; run content on authorized routes is expected per FR-018).
- `cargo audit` and `npm audit`.

**11.5 Performance.**
- 5×20k tokens: latency p50/p95/p99, RSS.
- 5 MiB restore: long tasks.
- Bundle gate; FPS during effects; 8 SSE clients plus a slow consumer.

**11.6 Manual (per RC).**
- TUI regression.
- Cross-open on each OS.
- Safari SSE.
- Clipboard denial.
- VoiceOver/Safari and NVDA/Firefox using `docs/a11y-checklist.md`.
- 200% zoom.
- Real OpenRouter smoke run with a $0.50 cap, checking that the OpenRouter dashboard spend is ≤ the reservation.
- Caddy proxy from a LAN device.
- Laptop sleep/wake.

**11.7 Most critical:** 2, 4, 10, 11, 12, 16, `two_roots_cap_race`, `idempotency_full_run`, plus ledger crash and midnight.

## 12. Release, deployment and operations

**Environments.**
- dev: Vite dev server proxying to `127.0.0.1:7437`;
- CI;
- prerelease tag;
- stable.

**CI jobs.**
1. Node 22: `npm ci`, lint, typecheck, Vitest, build, dist diff.
2. Rust: fmt, clippy, test, `--features test-provider` integration.
3. Playwright on Chromium per PR; full browsers at release.
4. Audits.
5. Release builds on existing targets with SHA256SUMS.

**Deployment.**
- **Local:** run `squad web` in the desired directory. If the session expires, press Enter in that terminal for a new sign-in link.
- **Remote:** `squad web --bind 0.0.0.0 --tls-cert c.pem --tls-key k.pem --public-origin https://host:7437` with `SQUAD_WEB_TOKEN`.
- **Proxy:** `SQUAD_WEB_TOKEN=… squad web --public-origin https://squad.example` behind Caddy, with per-IP rate limiting configured in Caddy.

**Monitoring.**
- Local logs (NFR-OBS-1) and the health endpoint (`engine:false` means restart).
- No analytics.
- CI publishes bundle size and latency.

**Alerting.** Maintainer-facing alerts are the CI red gate and an issue label `money-safety` triaged within 1 working day.

**Rollback.**
- Users can return to `squad`, or install the previous release.
- No artifact migration is needed.
- If an older version cannot read the ledger, do not start paid work until spend has been reconciled against the OpenRouter dashboard. Never delete the ledger.
- Withdraw bad release assets.

**Runbooks (`docs/web-operations.md`).**

| Symptom | Action |
|---|---|
| Port in use | Run with `--port` |
| Expired bootstrap or session (local) | Press Enter in the `squad web` terminal and open the printed URL |
| Root in use | Close the other Squad process |
| Cert error | Check the cert and trust |
| Exit 2 in proxy mode | Set `SQUAD_WEB_TOKEN` (≥32 chars) and an `https://` `--public-origin` |
| `QUOTE_UNBOUNDED` or pricing stale | Check network and pricing |
| Cap reached | Wait for the daily boundary, or stop Squad, raise the existing cap setting recorded in `docs/web-parity.md`, and restart |
| `OVER_RESERVE` | Review OpenRouter usage. Paid work resumes at the next daily boundary; the overage stays recorded |
| `LEDGER_UNAVAILABLE` | Leave the ledger in place. Check permissions, disk space and that no stale process holds `spend-ledger.lock`. If the JSON is corrupt: (1) stop Squad; (2) copy the file aside; (3) repair it by hand, keeping every entry and marking unclear ones `unknown` with `reserved_nanos` ≥ the dashboard spend for that interval. Never delete entries or replace the file with an older copy. |
| Unsaved output after exit | Not recoverable by design |

**Support.**
- GitHub issue template with a Web UI checkbox, version, OS, browser and redacted error code.
- Prompts and run.json are not requested by default.
- First response target is 3 working days (VERIFY maintainer capacity).

## 13. Risks and mitigations

| ID | Risk | L | I | Owner | Mitigation |
|---|---|---|---|---|---|
| R-01 | TUI hides orchestration outside Cmd | M | H | RE | 0.1.1 audit; move into the engine; golden tests |
| R-02 | Cmd/Ev not serializable or differently tagged | M | H | RE | 0.1.2 fixtures; `wire.rs` DTO |
| R-03 | Engine coupled to the terminal | M | H | RE | 0.1.3 spawn extraction |
| R-04 | Approval race or crash forgets spend | M | H | RE | Admission, `quote_id`, durable reservation, root lock |
| R-05 | Retries unbounded by the quote | M | H | RE | `QUOTE_UNBOUNDED`; attempts included |
| R-06 | Local CSRF or DNS rebinding | M | H | RE | Bootstrap, Host, Origin, CSRF |
| R-07 | Remote misconfiguration exposure | M | H | RE | Pre-bind TLS and token; exit 2 |
| R-08 | Stream volume stalls the browser | M | M | FE | 33 ms batching; bounded queues; perf gate |
| R-09 | XSS via model output | M | H | FE | Sanitizer; CSP; XSS tests |
| R-10 | Save interop breaks | M | H | QA | Shared save; fixtures; cross-open |
| R-11 | Install breaks without Node | M | M | MT | Committed dist; clean VM test |
| R-12 | Stale dist in PRs | H | L | FE | CI diff check |
| R-13 | Proxy buffering breaks SSE | M | M | MT | Docs (`X-Accel-Buffering: no`, Caddy flush); heartbeat |
| R-14 | Effects hurt accessibility or performance | M | M | FE | ≤600 ms; reduced motion; FPS and axe tests |
| R-15 | Clipboard blocked on remote | H | L | FE | Select fallback and Download |
| R-16 | Scope creep | H | M | MT | Non-goals; parity document as acceptance |
| R-17 | Windows paths and EOL | M | L | QA | Windows CI; normalized goldens |
| R-18 | Pricing or usage field changes | M | M | RE | Stale flag; block if unbounded; VERIFY per release |

## 14. Dependencies and open items

**External dependencies.**
- OpenRouter (existing).
- crates: axum, axum-server, rustls, tower-http, rust-embed, subtle, rand, open, fs4.
- npm: react, react-dom, vite, react-markdown, remark-gfm, rehype-sanitize, vitest, @playwright/test, @axe-core/playwright.

**Approvals.** MT approves the parity document (0.1.1), the security review (Phase 7) and the launch gate.

**Legal.** The license is unchanged (VERIFY). License notices for bundled npm packages go in the release archive.

**Open VERIFY items.**

| ID | Item |
|---|---|
| V1 | Cmd/Ev shapes and serde tagging |
| V2 | Engine spawn |
| V3 | Debate event names |
| V4 | Existing cap store, default, daily boundary |
| V5 | Retry/fallback cost bounding |
| V6 | Whether the summary save is paid; save command name |
| V7 | TUI field limits and defaults |
| V8 | Restore semantics |
| V9 | Install channels and targets |
| V10 | MSRV/tokio compatibility with axum 0.8 |
| V11 | License |
| V12 | `fs4` maintenance |
| V13 | OpenRouter usage fields |
| V14 | Whether the engine supports minimum writer count |

## 15. Traceability matrix

| Req | Source | Phase | Line item |
|---|---|---|---|
| FR-001–004, 008 | A FR-1; B FR-1, 2, 21; C FR-1; D FR-1, 2; E FR-1, 2 | 1 | 1.1.1 |
| FR-005 | A 7.2.1 | 0 | 0.1.6 |
| FR-006, 007 | B FR-3; E FR-3; C 7.4 | 1 | 1.1.2 |
| FR-010, 011, 014 | A 7.2; C FR-15; D 7.6; E FR-32 | 1 | 1.2.1 |
| FR-012, 013 | A 7.2.3; B FR-19; C FR-15; D 7.6; E FR-30, 31 | 1 | 1.2.3 |
| FR-015–017 | A 7.2.4; D NFR-S4–7; E FR-33, 34 | 1 | 1.2.2, 1.2.4 |
| FR-018 | A NFR-4; D FR-28, 29; E NFR-14 | 1/7 | 1.2.2, 7.1.2 |
| FR-020, 021 | all | 3/5 | 3.1.4, 5.1.1 |
| FR-030 | A 7.3.1; D D-12 | 4 | 4.1.1 |
| FR-031, 032 | A FR-3; C FR-6; E 4.2 | 4 | 4.1.2 |
| FR-033 | all | 4 | 4.1.3 |
| FR-034, 036 | all; D 5.1.2 | 4 | 4.1.4 |
| FR-035 | all | 4 | 4.1.5 |
| FR-040, 041 | all | 5 | 5.1.1, 5.1.2 |
| FR-042, 043 | A FR-5; D FR-21 | 5 | 5.1.3 |
| FR-044, 045 | A 7.3.1 | 5 | 5.1.4 |
| FR-050–052 | A FR-6; C FR-12; D FR-10, 11; E FR-15, 16 | 2/3 | 2.1.1, 3.1.4 |
| FR-053, 057 | A FR-7; D FR-12 | 2 | 2.2.2 |
| FR-054, 055 | A FR-8, 7.4.2 | 2/3 | 2.2.3, 3.1.4 |
| FR-056 | B FR-12; E FR-19 | 3 | 3.1.4 |
| FR-060–063 | A FR-9; B FR-16; C FR-11; E FR-21, 23 | 3 | 3.1.5 |
| FR-070 | A 7.3; D FR-3, 4; E 7.3.1 | 2 | 2.1.1, 2.1.2 |
| FR-071 | B FR-18; C FR-14; D FR-32; E FR-27, 28 | 6 | 6.1.1, 6.1.2 |
| FR-072, 073 | A 7.3.5; C FR-4; E FR-36 | 2/3 | 2.1.3, 2.1.4, 3.1.2 |
| FR-074 | A FR-10; E 4.6 | 3 | 3.1.2 |
| FR-075, 076 | A FR-11; E FR-25, 39 | 3 | 3.1.6 |
| FR-080–084 | A 7.4.4, NFR-2; D NFR-R1; E FR-40 | 4 | 4.1.6 |
| FR-085 | D F-15; E route | 3 | 3.1.4 |
| NFR-PERF-1–7 | A NFR-1; C; D NFR-P; E NFR-1–7 | 7 | 7.1.2 (3.1.1 bundle) |
| NFR-SEC-1–5 | A NFR-3; D NFR-S; E NFR-8–12 | 1/7 | 1.2.1, 1.2.3, 7.1.2 |
| NFR-PRV-1–3 | all; D NFR-PR3 | 2/7 | 2.2.1, 7.1.2 |
| NFR-A11Y-1–5 | A NFR-5; D NFR-A; E NFR-16–20 | 6 | 6.1.3 |
| NFR-REL-1–5 | A NFR-6; D NFR-R; E NFR-21–26 | 0/2 | 0.1.4, 2.1.4, 2.2.1, 1.1.1 |
| NFR-OBS-1 | all | 1 | 1.1.1, 7.1.2 |
| NFR-COMPAT-1 | D NFR-C; E D16 | 7 | 7.1.1, 7.2.1 |
| DEC-10 dist | A 7.6.4; D D-6 | 3 | 3.1.1 |
| DEC-21 stub | C, D, E | 0 | 0.1.5 |
| Install, docs, rollback | A §11; E §11 | 7 | 7.2.1–7.2.3 |
| Parity inventory | A 8.1.1; E 8.1.1 | 0 | 0.1.1, 0.1.2, 0.1.3 |

## 16. Ready-to-code checklist

| # | Task | DONE when |
|---|---|---|
| 1 | Inventory TUI menu, Cmd/Ev variants, paid boundaries and limits in `docs/web-parity.md`. | Every variant and branch has a row, and the PR is approved. |
| 2 | Commit wire fixtures and `wire_fixtures_roundtrip`. | The test passes with counts equal to variants. |
| 3 | Extract `engine::spawn` without terminal types. | `rg "ratatui|crossterm" src/web` is empty and TUI tests pass. |
| 4 | Capture saved plan and debate fixtures and golden tests. | Goldens pass on Linux and macOS. |
| 5 | Build `tools/fake-openrouter` with `/__log` and the `test-provider` feature. | Smoke test passes; a release build ignores the override. |
| 6 | Add the root lock to the TUI and web. | The second process exits 3. |
| 7 | Add `squad web` clap parsing and flags. | CLI tests pass; the no-args path runs the TUI. |
| 8 | Add the axum shell, embedded placeholder, SPA fallback and health. | `/` is 200; `/api/v1/nope` is a JSON 404. |
| 9 | Add bootstrap sessions and cookies. | Redeem 204, replay 401, unauthenticated SSE 401. |
| 10 | Add Host, Origin, header, CSRF and CSP. | 421 and 403 cases pass; CSP is present. |
| 11 | Add remote preflight, TLS and token login with rate limit. | Each missing parameter exits 2 with the port closed; the 6th failure returns 429. |
| 12 | Add the command envelope and admission. | Per-kind recorded Cmd tests pass; 400, 409 and 413 are covered. |
| 13 | Add dedupe and revisions. | A concurrent duplicate gives one transition. |
| 14 | Add the projector and RunState for plan events. | Golden projections match. |
| 15 | Add SSE snapshot, deltas, heartbeat and overflow. | The reconnect test returns identical state; the slow client is dropped without stalling the engine. |
| 16 | Add ledger reservation write primitives. | Crash-after-reserve is counted; write error fails closed. |
| 17 | Add the cap gate and quote bounds. | `CAP_EXCEEDED` with 0 stub calls in manual and YOLO mode. |
| 18 | Scaffold the frontend, commit dist and add the CI diff check. | Build, lint and budget pass; a modified dist fails CI. |
| 19 | Add the SSE client, reducer and login via `--startup-json`. | Vitest ordering cases pass; Playwright lands authenticated with the hash cleared. |
| 20 | Add the first real-page Playwright smoke test plus the quote panel. | Four start entries are shown; 0 stub calls before Approve; Approve posts the correct `quote_id`. |
