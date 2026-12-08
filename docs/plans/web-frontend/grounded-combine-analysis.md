# Combine analysis

Sources (the leader saw only the file names):
- plan-a.prd = kimi (~moonshotai/kimi-pro-latest)
- plan-b.prd = haiku (~anthropic/claude-haiku-latest)
- plan-c.prd = gemini (~google/gemini-neon-latest)
- plan-d.prd = gpt (~openai/gpt-sol-latest)
- plan-e.prd = grok (~x-ai/grok-latest)

## Source files

| Source file | Approximate word count |
|---|---:|
| `plan-a.prd` | 3,150 |
| `plan-b.prd` | 3,900 |
| `plan-c.prd` | 3,200 |
| `plan-d.prd` | 2,850 |
| `plan-e.prd` | 3,550 |

## Traceability table

| Requirement / Decision / Component | Source file(s) & section(s) |
|---|---|
| Built-in Axum server in `squad-cli` (single binary, `install.sh` preserved) | `plan-a` §2.1; `plan-b` §2.1–2.2; `plan-c` §2.1; `plan-d` §2.1; `plan-e` §2.1–2.2 |
| CLI flags `-w`/`--web [local\|all]`, `-y`/`--yolo` combination (`squad -y -w all`) | `plan-a` §1, §3, §4 NEW-1; `plan-b` §1, §3, §4 NEW-2–3; `plan-c` §2.5, §3, §4.1; `plan-d` §2.2, §3, §6; `plan-e` §1, §3, §4 NEW-2 |
| `-w all` strict validation (TLS cert, TLS key, HTTPS public origin, token ≥ 32 chars, naming every missing item) | `plan-a` §1, §4 NEW-1; `plan-b` §4 NEW-2; `plan-c` §2.6, §4.1; `plan-d` §2.3, §6; `plan-e` §1, §4 NEW-2 |
| Skip `need_terminal()` (`main.rs:107-114`) and interactive first-run setup when `-w` is set | `plan-a` §2.13, §3; `plan-b` §3, §5.2; `plan-c` §3, §5.2; `plan-d` §3, §5.1; `plan-e` §3, §5.1 |
| Engine transport: HTTP JSON POST for actions/commands + SSE (`GET /api/events`) + `GET /api/state` snapshot | `plan-a` §2.2, §4 NEW-6; `plan-b` §2.3–2.4, §4 NEW-12; `plan-c` §2.3, §4.4; `plan-d` §2.6, §4; `plan-e` §2.3–2.4, §4 NEW-9 |
| Scoped quote identity (`QuoteKey`) & action revisions to prevent stale/duplicate approvals | `plan-d` §3, §4, §5.4 |
| Shared `Ledger` (`money.rs:241-420`) and `run.json` (`files.rs:133-193`) across TUI, MCP, and Web | `plan-a` §2.8, §6; `plan-b` §3, §6; `plan-c` §5.3, §6; `plan-d` §2.8, §6; `plan-e` §2.11, §6 |
| Auth: `-w local` URL fragment bootstrap token -> `HttpOnly; SameSite=Strict` cookie; `-w all` TLS + login form / Bearer + Host/Origin/CSRF checks | `plan-a` §2.5, §2.10, §2.14; `plan-b` §2.8–2.9, §4 NEW-8; `plan-c` §2.7, §4.2; `plan-d` §2.4, §4, §5.2; `plan-e` §2.7, §4 NEW-4–5, NEW-12 |
| Shared private token helper refactored from `mcp/http.rs:243-314` | `plan-a` §3, §4 NEW-2; `plan-b` §3, §4 NEW-9; `plan-e` §4 NEW-4 |
| Native TLS via `tokio-rustls` + `rustls-pemfile` | `plan-a` §2.9, §6; `plan-b` §4 NEW-1, §8.3.4; `plan-c` §2.6, §4.5; `plan-d` §2.3, §4; `plan-e` §2.9, §4 NEW-13 |
| Frontend stack: embedded vanilla ES2022 modules + CSS custom properties from `theme/builtins.rs` | `plan-c` §2.2, §4.6; `plan-d` §2.1, §4; `plan-e` §2.5–2.6, §4 NEW-14–18 |
| Server-side sanitized Markdown rendering via `pulldown-cmark` | `plan-b` §8.5.3; `plan-c` §2.8, §4.4; `plan-d` §4; `plan-e` §3, §4 NEW-17 |
| All 7 start menu flows (Plan My Idea, Plan a New Feature, Code Review, Start Debate, Custom debate, Open saved, Quit/Reset) + Hand-off | `plan-a` §1, §4 NEW-9; `plan-b` §1, §4 NEW-14; `plan-c` §1, §4.6; `plan-d` §1, §5.3–5.7; `plan-e` §1, §4 NEW-15 |
| Battle & Milestone effects in browser with `prefers-reduced-motion` and `SQUAD_FX` support | `plan-a` §4 NEW-5, NEW-8; `plan-b` §2.14, §4 NEW-14; `plan-c` §2.9, §4.6; `plan-d` §5.6; `plan-e` §4 NEW-16 |
| Path confinement for repository picker & saved artifacts (`--web-allow-path`) | `plan-b` §4 NEW-13; `plan-d` §2.9, §4, §6; `plan-e` §4 NEW-22 |
| Playwright E2E test suite on the real binary & page + flag acceptance tests | `plan-a` §2.12, §7; `plan-b` §2.17, §7, §9; `plan-c` §4.7, §7, §9; `plan-d` §2.10, §7; `plan-e` §2.14, §7, §9 |

## Conflicts and resolutions

1. **Frontend build toolchain vs. zero-build embedded assets**
   - *Conflict:* `plan-a` (§2.6) and `plan-b` (§2.6) use TypeScript + esbuild (`dist/` committed or warned by `build.rs`), while `plan-c` (§2.2), `plan-d` (§2.1), and `plan-e` (§2.5) use vanilla ES2022 modules + CSS embedded via `include_str!`.
   - *Resolution:* **Vanilla ES2022 modules + CSS embedded via `include_str!`**. `Cargo.toml` and `dist-workspace.toml:1-42` are pure Rust; avoiding a JS build step keeps `cargo build --release`, `install.sh`, and `cargo-dist` completely free of Node.js (Node is only needed to run Playwright tests).

2. **Terminal buffer mirroring vs. semantic HTML UI**
   - *Conflict:* `plan-a` (§2.4, §4 NEW-5) renders `App::render` (`crates/squad-cli/src/app.rs:3453`) into a `ratatui::buffer::Buffer` and ships terminal rows to `<pre>` tags. `plan-b`, `plan-c`, `plan-d`, and `plan-e` project structured state to semantic HTML/CSS views.
   - *Resolution:* **Semantic HTML/CSS views driven by a structured `WebSnapshot` + SSE deltas**. Terminal-cell rendering breaks responsive layout, text selection, accessibility, and Markdown reading in a browser.

3. **Workspace concurrency model & approval safety**
   - *Conflict:* `plan-a` (§2.3) and `plan-b` (§2.5) spawn one engine per browser session; `plan-c` (§2.4), `plan-d` (§2.5), and `plan-e` (§2.13) use one server-owned workspace per process. `plan-d` (§3, §4) adds `QuoteKey` to scope approvals.
   - *Resolution:* **One server-owned workspace per process** (matching `tui::run` at `crates/squad-cli/src/tui.rs:52-154` so multiple browser tabs share and reconnect to the same live run) **plus `QuoteKey` approval scoping** (`plan-d`). Scoping prevents a stale tab or double-click from approving a different phase.

4. **Bootstrap token delivery (Query string vs. Fragment vs. Remote login)**
   - *Conflict:* `plan-a` (§2.5) and `plan-c` (§2.7) put the token in `?token=<t>` query parameters. `plan-b` (§2.8), `plan-d` (§2.4), and `plan-e` (§2.7) use `#token=<t>` URL fragments for `-w local`, and `plan-d` uses a login form (no token in URL) for `-w all`.
   - *Resolution:* **URL fragment `#token=<t>` for `-w local`** (never sent to servers, proxies, or `Referer` headers; single-use exchange via `POST /api/session` -> `HttpOnly; SameSite=Strict` cookie + `history.replaceState`) and **login form / `Authorization: Bearer` for `-w all`** (never printing the secret token in a URL).

5. **Default listen ports**
   - *Conflict:* `plan-a` uses `8790`/`8443` (colliding with `docs/mcp-clients.md:41`'s `127.0.0.1:8790`); `plan-b` uses `8791`; `plan-c` and `plan-e` use `8787`/`8443`; `plan-d` uses `0`/`8790`.
   - *Resolution:* **`127.0.0.1:8787` for `-w local` and `0.0.0.0:8443` for `-w all`**, overridable via `--web-port <PORT>` / `SQUAD_WEB_PORT` (with `0` selecting an ephemeral port for tests). Avoids colliding with MCP's `8790` while giving humans a predictable local URL.

6. **Filesystem confinement for repository picker**
   - *Conflict:* `plan-c` (§10) allows browsing the server filesystem for any authenticated user; `plan-d` (§2.9) and `plan-e` (§4 NEW-22) confine repository and artifact paths to the launch directory plus repeatable `--web-allow-path`.
   - *Resolution:* **Confine to launch directory + repeatable `--web-allow-path`** (mirroring `squad mcp --allow-path` at `crates/squad-cli/src/cli.rs:133-134` and `crates/squad-cli/src/mcp/backend.rs:301-338`). Prevents a remote `-w all` operator from reading arbitrary server directories.

7. **Browser YOLO toggle persistence**
   - *Conflict:* `plan-a`/`plan-b`/`plan-c`/`plan-e` persist browser YOLO toggles via `config::save_yolo` (`crates/squad-cli/src/config.rs:454-477`); `plan-d` (§2.8) makes browser toggles process-only.
   - *Resolution:* **`-y`/`--yolo` never writes `.env`** (matching `crates/squad-cli/src/cli.rs:80`); **toggling YOLO in `-w local` persists `SET_YOLO` via `config::save_yolo`**, while **toggling in `-w all` is process-only** so remote browsers do not mutate server `.env`.

## Duplicates merged

- All five plans proposed `axum` + SSE + JSON POST, constant-time token comparison via `subtle`, native `rustls` TLS for `-w all`, reusing `engine::spawn_tuned` and `Ledger`, and Playwright E2E tests against an offline OpenRouter fake. These are merged into a single `crates/squad-cli/src/web/` module architecture, one `tests/web-e2e/` Playwright suite, and one unified CLI flag set.
- `plan-a`, `plan-b`, and `plan-e` all proposed extracting `tui::run`'s startup setup (`crates/squad-cli/src/tui.rs:53-89`) and reusing `mcp/http.rs`'s private token file logic (`crates/squad-cli/src/mcp/http.rs:243-314`). These are merged into a shared `auth_token.rs` helper and shared startup preparation.

## Dropped or corrected claims

- **`plan-a` §4 NEW-4:** Cited `app.rs:730` for `App::set_base`. In the pack, `App::set_base` is at `crates/squad-cli/src/app.rs:2730`. Corrected.
- **`plan-b` §7 (`web_wire.rs`):** Cited `app.rs:2322-2326` and `app.rs:2456-2460` as `Cmd` dispatch lines for `WebCmd`. Those lines are `key_idea` (`Esc`/`Ctrl+R`) and `key_fit` (`Cancel`). Dropped the inaccurate citations.
- **`plan-e` §3:** Claimed `Cmd` (`crates/squad-cli/src/engine.rs:48-82`) has "15 variants". It has **14 variants**. Corrected.
- **`plan-e` §7 (`guard::allowed`):** Cited `app.rs:686` for the `"Blow it up needs the Ultimate PRD first."` wording. That string is in `crates/squad-cli/src/engine.rs:686`, not `app.rs:686`. Corrected.
- **`plan-c` §4.1:** Proposed `--web-token` (raw secret on CLI) and `SQUAD_WEB_TOKEN`. Passing secrets on the command line exposes them in `ps` output. Dropped `--web-token`; `-w all` uses `--web-token-file` (0600 regular file, matching `squad mcp --token-file` at `crates/squad-cli/src/cli.rs:136-137`) or `SQUAD_WEB_TOKEN_FILE`.

## Gaps filled

- **Cross-process run folder locking:** `plan-e` Risk R9 noted that `mcp/runs.rs:336-363` uses `.squad-run.lock`. The master PRD specifies reusing that advisory lock for web runs.
- **SSE delta coalescing & replay bounds:** `plan-d` (§5.5) and `plan-e` (Risk R6) noted large streams can flood SSE. The master PRD specifies 50 ms delta coalescing, a bounded replay ring (2,048 events / 4 MiB), 15 s heartbeats, `X-Accel-Buffering: no`, and full snapshot resync on cursor expiry.
- **Offline OpenRouter binary for Playwright:** `crates/squad-cli/tests/support/mod.rs` is only compiled for Rust integration tests. The master PRD specifies a small `dev`/`testing`-feature helper binary (or Node mock) so Playwright drives the real compiled `squad` binary with zero network calls.

---
