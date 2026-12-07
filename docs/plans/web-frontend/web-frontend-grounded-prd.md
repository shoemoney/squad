## 1. Feature summary

Add a built-in browser front end to Squad (`squad -w` / `squad --web`) that delivers the same interactive flows as the terminal UI:

- **Start menu** (all 7 options: 💡 Plan My Idea, 🧩 Plan a New Feature, 🔍 Code Review, 🥊 Start Debate, 🔧 Custom debate, 📂 Open a saved plan or debate, 🚪 Quit/Reset)
- **Plan My Idea**, **Plan a New Feature** (with repository picker, rotating feature hints, and opt-in `Ctrl+R` earlier code review context), and **Code Review** (with repository scan, left-out files list with reasons, and fit check choices)
- **Start Debate** (quick path with defaults + `Ctrl+O` model/rounds override) and **Custom debate** (type-ahead model pickers, rounds, live two-column streaming, judge weighing with spoiler-guarded raw ruling, timed winner/identity reveal, Save Log, Summarize and Save Log)
- **Open a saved plan or debate** (type-ahead picker, mode tags `🔍`/`🧩`/`🥊`, reopening without model calls)
- **Live streaming views**, **Blow it up battle & milestone effects**, **price approval** before spending, **daily cap** enforcement, **YOLO mode**, **Markdown reader**, **Decision panel**, **Finale**, and **Build it with your coding agent (hand-off panel)**.

**Start flags:**
- `-y` / `--yolo` (already built for the terminal at `crates/squad-cli/src/cli.rs:81-82`) starts the web front end in YOLO mode.
- `-w` / `--web` starts the web front end instead of the terminal UI.
- `-w local` (the default when `-w` is passed with no value) listens on `127.0.0.1` only and prints a URL with a one-use bootstrap token in the URL fragment.
- `-w all` listens on `0.0.0.0` (all interfaces) and **refuses to start** unless a TLS certificate, a TLS private key, a public `https://` origin, and a token of 32 or more characters are all supplied—printing a diagnostic that names **every** missing or invalid item.
- Flags combine in any order (`squad -y -w all`, `squad --web=local --yolo`).

**Who uses it & problem solved:** Developers who want Squad's multi-model planning, code review, and debate workflows in a desktop or mobile browser—either locally without needing a wide TTY, or remotely over TLS—while keeping the single-binary, one-command install (`install.sh` and Homebrew) and zero runtime dependencies.

## 2. Decisions made

1. **DECISION — Built-in Axum server inside `squad-cli`:** Serve the web UI from the `squad` binary using the existing `axum = "0.8"` dependency (`crates/squad-cli/Cargo.toml:31`). *Reason: preserves the single-binary `install.sh` / Homebrew distribution and shares the engine and daily spend ledger directly.*
2. **DECISION — Zero-build embedded frontend (vanilla ES2022 modules + CSS custom properties):** Author the UI under `crates/squad-cli/web/` and embed files at compile time via `include_str!`. *Reason: `cargo build --release` and `cargo-dist` stay 100% pure Rust with no Node.js required to build or run Squad; Node.js is only needed to run Playwright tests.*
3. **DECISION — Semantic HTML/CSS views, not terminal-cell emulation:** Project structured JSON state (`WebSnapshot`) and incremental SSE deltas to semantic HTML views, using CSS custom properties generated from `crates/squad-ui/src/theme/builtins.rs:1-18`. *Reason: gives native browser scrolling, responsive mobile/desktop layout, accessible controls, and real Markdown rendering.*
4. **DECISION — HTTP JSON POST + SSE (`GET /api/events`) + `GET /api/state`:** Map browser actions to `POST /api/cmd` and stream engine events/deltas over SSE with monotonic sequence IDs, 50 ms delta coalescing, 15 s heartbeats, and `X-Accel-Buffering: no`. *Reason: SSE is native over HTTP/1.1 in `axum`, auto-reconnects, and pairs with `GET /api/state` so page refreshes never lose a live run.*
5. **DECISION — One server-owned workspace per process with `QuoteKey` approval scoping:** One web process owns one `engine::spawn` instance and one serialized `WebHub` controller; multiple browser tabs share the view. Pending quotes carry a monotonic `QuoteKey` so a stale tab or double-click cannot approve a different phase. *Reason: mirrors `tui::run` (`crates/squad-cli/src/tui.rs:52-154`) and prevents accidental spend.*
6. **DECISION — Distinct local and remote auth:** `-w local` generates a 32-byte random hex bootstrap token printed in the URL fragment (`http://127.0.0.1:8787/#token=<hex>`), exchanged once via `POST /api/session` for an `HttpOnly; SameSite=Strict` cookie and stripped via `history.replaceState`. `-w all` prints only the public `https://` URL (never the secret token); operators authenticate via a login form or `Authorization: Bearer <token>` over native TLS (`tokio-rustls` + `rustls-pemfile`) with `Secure` cookies and `Host`/`Origin`/CSRF checks. *Reason: keeps secrets out of server logs, browser history, and `Referer` headers.*
7. **DECISION — Default ports `8787` (local) and `8443` (all):** Overridable via `--web-port <PORT>` / `SQUAD_WEB_PORT`, with `0` selecting an ephemeral port for tests. *Reason: avoids colliding with MCP HTTP's documented `8790` (`docs/mcp-clients.md:41`).*
8. **DECISION — Confine repository & artifact paths (`--web-allow-path`):** Default allowed root is the launch directory (and its git root); additional roots require repeatable `--web-allow-path <DIR>`. *Reason: matches `squad mcp --allow-path` (`crates/squad-cli/src/cli.rs:133-134`) and prevents remote filesystem exposure.*
9. **DECISION — Server-side sanitized Markdown rendering via `pulldown-cmark`:** Render PRDs, findings, debate logs, and summaries to escaped HTML on the server. *Reason: prevents XSS from model output and avoids vendoring a JS Markdown parser.*
10. **DECISION — Browser YOLO persistence:** `-y`/`--yolo` never writes `.env` (matching `crates/squad-cli/src/cli.rs:80`); toggling YOLO in `-w local` persists `SET_YOLO` via `config::save_yolo` (`crates/squad-cli/src/config.rs:454-477`), while toggling in `-w all` is process-only. *Reason: matches TUI locally without letting remote browsers mutate server `.env`.*

## 3. Existing code touched

| Path:line | Symbol & exact quote | Today | Planned change |
|---|---|---|---|
| `crates/squad-cli/Cargo.toml:31` | `axum = { version = "0.8", features = ["http1", "json", "tokio"] }` | Used by MCP HTTP. | Add `tokio-rustls`, `rustls-pemfile`, `pulldown-cmark`, `tokio-stream`, `hyper-util` (VERIFY exact compatible versions for Rust 1.99 / axum 0.8). |
| `crates/squad-cli/src/cli.rs:63-85` | `pub struct Cli {` ... `#[arg(short = 'y', long)] pub yolo: bool,` | Parses `--theme`, `--env-file`, `--open`, `--idea`, `-y/--yolo`, subcommands. | Add `-w`/`--web` (`Option<WebBind>` with `num_args = 0..=1`, `default_missing_value = "local"`), `--web-port`, `--web-allow-path`, `--web-cert`, `--web-key`, `--web-origin`, `--web-token-file`; update `ABOUT`/`AFTER`. |
| `crates/squad-cli/src/main.rs:80-103` | `need_terminal()?;` (line 97), `runtime()?.block_on(tui::run(config, open, cli.yolo))` (line 102) | Always requires TTY and runs TUI when `command` is `None`. | When `cli.web.is_some()`, skip `need_terminal()?` and interactive `setup::run`, validate web options, and call `runtime()?.block_on(squad::web::run(config, web_opts))`. |
| `crates/squad-cli/src/lib.rs:20-23` | `pub mod setup; pub mod start; pub mod stream; pub mod tui;` | 22 crate modules. | Add `pub mod auth_token;` and `pub mod web;`. |
| `crates/squad-cli/src/engine.rs:49-82`, `269-309` | `pub enum Cmd {` / `pub enum Ev {` | 14 `Cmd` variants, 14 `Ev` variants; `Approve` is unscoped. | Add optional/scoped `QuoteKey` support for web approvals (preserving TUI and MCP compatibility). |
| `crates/squad-cli/src/engine.rs:451-464` | `pub fn spawn(` / `pub fn spawn_tuned(` | Spawns engine task and returns `(UnboundedSender<Cmd>, UnboundedReceiver<Ev>)`. | Called unchanged by `web::run`. |
| `crates/squad-cli/src/mcp/http.rs:234-314` | `fn valid_token(token: &str) -> bool`, `fn read_token_file(path: &Path)`, `pub fn ensure_token(path: &Path)` | Private 0600 token file validation & generation for MCP HTTP. | Move into shared `crates/squad-cli/src/auth_token.rs` and call from both `mcp::http` and `web::auth`. |
| `crates/squad-cli/src/tui.rs:53-62` | `let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::open(&config.data_dir)));` | Sets up ledger, `cwd`, `yolo_at_start`, `yolo_file`, `yolo_cap`. | Reuse identical startup sequence in `web::run`. |
| `crates/squad-cli/src/config.rs:449-477` | `pub fn yolo_at_start(flag: bool, ...)` / `pub fn save_yolo(path: &Path, on: bool)` | Resolves and persists `SET_YOLO`. | Called directly by `web` for `-y` and local YOLO toggles. |
| `crates/squad-cli/src/app.rs:331` | `pub fn blow_tally(rulings: &str, v1: Option<&str>, v2: Option<&str>) -> crate::files::BlowTally` | Counts Blow it up rulings for `run.json`. | Called by `web::state` on `RuleEv::Done`. |
| `crates/squad-cli/src/codepack.rs:284, 796, 968, 994, 1050` | `pub fn find_root`, `pub fn build`, `pub fn complete_dirs`, `pub fn complete_in_repo`, `pub fn find_review_prd` | Builds code pack and type-ahead completions. | Called by `web::routes` behind `web::paths` confinement. |
| `crates/squad-cli/src/start.rs:139` | `pub fn scan(base: &Path) -> Vec<RunRow>` | Lists saved plans and debates. | Called by `GET /api/saved`. |
| `crates/squad-cli/src/files.rs:181, 242` | `pub fn write_costs(folder: &Path, costs: &RunCosts)` / `pub fn load_run(...)` | Persists `run.json` and loads saved runs. | Called by `web::state`. |
| `crates/squad-cli/src/handoff.rs:13, 29, 67, 169` | `pub fn prompt`, `pub fn code_prompt`, `pub fn save`, `pub fn open_folder` | Generates/saves agent prompts. | Called by `web::routes` (`open_folder` enabled in `-w local` only). |
| `crates/squad-cli/src/debate/rules.rs:561, 677, 823` | `pub fn from_env`, `pub fn parse_log`, `pub fn log_markdown` | Debate defaults, log parsing, Markdown export. | Called by `web::state`. |
| `crates/squad-ui/src/fx/battle.rs:194, 324` | `pub fn tally_rulings` / `pub struct Battle` | Battle story log, camera, and verdict tally. | Driven by `web::state` on `Ev::Attack`/`Ev::Rule` to emit `BattleLine` SSE events. |
| `crates/squad-ui/src/fx/milestone.rs:22-50, 143` | `pub enum Milestone` / `pub fn crossed` | Milestone detection and durations. | Driven by `web::state` to emit `Milestone` SSE events. |
| `crates/squad-ui/src/theme/builtins.rs:1-18` | `pub const BUILTINS: &[(&str, bool, &str)]` | Built-in editor theme hex palettes. | Served by `GET /api/themes` as CSS custom properties. |
| `README.md:148-156`, `.env.example`, `.github/workflows/ci.yml` | Commands docs, env sample, CI workflow. | Documents CLI and runs Rust CI. | Document `-w`/`-w local`/`-w all`/`-y -w all`, add `SQUAD_WEB_*` env vars, add Playwright CI job. |

## 4. NEW components

All components below are **NEW**. Paths are relative to `crates/squad-cli/` unless stated.

1. **NEW `src/auth_token.rs`** — Shared private token file utilities (`valid_token`, `read_token_file`, `ensure_token`, `constant_time_eq`) factored out of `src/mcp/http.rs:234-314`. Enforces 0600 regular file (never a symlink) and ≥ 32 valid characters.
2. **NEW `src/web/mod.rs` & `src/web/opts.rs`** — `pub enum WebBind { Local, All }`, `pub struct WebOptions`, `pub fn validate_options(opts: &WebOptions, env: &BTreeMap<String, String>) -> Result<ValidatedWeb, Vec<String>>`, and `pub async fn run(cfg: Config, opts: WebOptions) -> Result<u8, String>`.
   - For `WebBind::All`, validates **all four** prerequisites before binding and returns every missing/invalid item in one error:
     - `--web-cert <FILE>` / `SQUAD_WEB_CERT` (readable PEM certificate)
     - `--web-key <FILE>` / `SQUAD_WEB_KEY` (readable PEM private key)
     - `--web-origin <URL>` / `SQUAD_WEB_ORIGIN` (must be `https://` with no query/fragment)
     - `--web-token-file <FILE>` / `SQUAD_WEB_TOKEN_FILE` (private 0600 file with ≥ 32 chars)
   - For `WebBind::Local`, binds `127.0.0.1:<port>` (default `8787`), generates a 32-byte random hex bootstrap token, and prints `Squad web: http://127.0.0.1:<port>/#token=<hex>` to stderr.
3. **NEW `src/web/tls.rs`** — `pub fn load_tls_config(cert: &Path, key: &Path) -> Result<Arc<rustls::ServerConfig>, String>` and `pub async fn serve_tls(...)` using `tokio-rustls` + `rustls-pemfile`. Rejects plain HTTP on the TLS port.
4. **NEW `src/web/auth.rs`** — `AuthState`, `POST /api/session` (exchanges one-use local bootstrap token or remote login token for `Set-Cookie: squad_session=<hmac>; HttpOnly; SameSite=Strict; Path=/` + `; Secure` on TLS), `POST /api/logout`, and middleware `require_auth` enforcing `Host`, `Origin`, CSRF header (`X-Squad-Session`), constant-time token/cookie verification, and rate limiting (20 failed auths/min/IP).
5. **NEW `src/web/paths.rs`** — `pub fn confine_repo(raw: &str, roots: &[PathBuf]) -> Result<PathBuf, String>` and `pub fn confine_artifact(base: &Path, rel: &str) -> Result<PathBuf, String>`. Canonicalizes paths, rejects `..` and symlink escapes outside allowed roots (`--web-allow-path`, defaulting to launch dir/git root; artifacts confined to `squad-prds/` and `squad-debates/`).
6. **NEW `src/web/state.rs`** — `WebHub`, `WebState`, `WebSnapshot`, `WebAction`, `SseEvent`, and `QuoteKey { generation: u64, seq: u64 }`.
   - Owns `Arc<Mutex<WebState>>`, `UnboundedSender<Cmd>`, `broadcast::Sender<SseEvent>`, `SharedLedger`, `Battle`, `MilestoneFx` `Progress`, and a bounded SSE replay ring (2,048 events / 4 MiB, with 50 ms delta coalescing).
   - Reduces every `Ev` (`Member`, `Combine`, `Attack`, `Rule`, `Quote`, `Fit`, `Pack`, `QuoteNote`, `Debate`, `Failed`, `Started`, `Saved`), updates `run.json` via `files::write_costs`, enforces `QuoteKey` on `Approve`/`Decline`, drives YOLO auto-advance, and holds `.squad-run.lock` while writing.
7. **NEW `src/web/routes.rs`** — Axum `Router`:
   - Public: `GET /`, `GET /assets/{file}`, `POST /api/session`, `GET /healthz`.
   - Authenticated: `GET /api/state`, `GET /api/events` (SSE with `Last-Event-ID`, 15 s heartbeat, `X-Accel-Buffering: no`), `POST /api/cmd`, `POST /api/logout`, `GET /api/saved`, `GET /api/repo/scan`, `GET /api/repo/complete`, `GET /api/repo/files`, `GET /api/doc` (server-rendered sanitized HTML via `pulldown-cmark` + raw Markdown), `GET /api/handoff`, `GET /api/themes`.
8. **NEW `web/` (embedded static frontend under `crates/squad-cli/web/`)**:
   - `index.html`, `styles.css`, `app.js` (bootstrap fragment exchange + `history.replaceState`, SSE client with reconnect/resync, theme switcher, daily cap gauge, YOLO toggle, keyboard shortcuts).
   - `views/menu.js`, `views/idea.js`, `views/repo.js`, `views/fit.js`, `views/consent.js`, `views/results.js`, `views/reader.js`, `views/decide.js`, `views/finale.js`, `views/debate.js`, `views/saved.js`.
   - `fx.js`: CSS/Canvas battle sparks, fireworks, and milestone banners driven by `BattleLine` and `Milestone` SSE events, respecting `prefers-reduced-motion: reduce` and `SQUAD_FX=lite|off`.
9. **NEW `tests/web_flags.rs` & `tests/web_api.rs`** — Rust unit and integration tests for CLI parsing, `-w all` validation, TLS, auth/CSRF, `QuoteKey` scoping, path confinement, SSE replay, YOLO, and daily cap against `OfflineServer`.
10. **NEW `tests/web-e2e/`** — Playwright TypeScript suite (`package.json`, `playwright.config.ts`, `fake-openrouter.mjs`, and specs `flags.spec.ts`, `plan-flow.spec.ts`, `code-modes.spec.ts`, `debate-flow.spec.ts`, `saved-and-yolo.spec.ts`, `a11y.spec.ts`).

## 5. Integration plan

1. **CLI Parse (`crates/squad-cli/src/cli.rs:63-85`):** `Cli::parse()` parses `-w`/`--web`, `-y`/`--yolo`, and `--web-*` flags. Rejects `--web-*` options without `-w` and rejects `-w` combined with subcommands.
2. **Dispatch (`crates/squad-cli/src/main.rs:80-103`):** `config::load` loads `.env` + process env. If `cli.web` is `Some`, bypass `need_terminal()?` (`main.rs:97`) and interactive `setup::run`; call `web::opts::validate_options`. On error, print every missing/invalid item to stderr and exit 2.
3. **Engine & Ledger Startup (`src/web/mod.rs`):** Open shared `Ledger::open(&config.data_dir)` (`crates/squad-cli/src/money.rs:273`), spawn `engine::spawn(config, cwd, ledger)` (`crates/squad-cli/src/engine.rs:451`), compute `yolo_at_start(cli.yolo, env_file, &env)` (`crates/squad-cli/src/config.rs:449`), and restore `--open` if provided.
4. **Bind & Announce (`src/web/mod.rs`, `src/web/tls.rs`):** Bind `127.0.0.1:<port>` (HTTP) for `local` or `0.0.0.0:<port>` (TLS via `tokio-rustls`) for `all`. Print the startup URL to stderr.
5. **Browser Auth (`src/web/auth.rs`, `web/app.js`):**
   - `local`: Browser opens `http://127.0.0.1:<port>/#token=<hex>`, `app.js` strips `#token=` with `history.replaceState`, calls `POST /api/session`, receives `HttpOnly; SameSite=Strict` cookie.
   - `all`: Browser opens `https://<origin>/`, sees login form, submits token to `POST /api/session`, receives `HttpOnly; SameSite=Strict; Secure` cookie.
6. **Live Flow Loop (`src/web/state.rs`, `src/web/routes.rs`):**
   - Browser fetches `GET /api/state` and opens `EventSource('/api/events')`.
   - User actions send `POST /api/cmd` (`{ request_id, expected_revision, action }`) with `X-Squad-Session` header -> `WebHub::dispatch` validates state & `QuoteKey`, sends `Cmd` to `engine`.
   - Background task reads `Ev` from `engine`, updates `WebState`, writes `run.json`, runs `Battle`/`Milestone` reducers, and broadcasts `SseEvent` to all connected tabs.
7. **Shutdown (`src/web/mod.rs`):** On `Ctrl+C` / `SIGTERM`, stop accepting mutations, send `Cmd::Decline` / `SkipMember` / `DebateCmd::Stop`, drain briefly for ledger settlement, and shut down gracefully.

## 6. Data and migration

- **Existing formats unchanged:** `./squad-prds/<slug>/`, `idea.txt`, `code-pack.md`, `code-pack.sha256`, `code-pack-skipped.md`, `run.json`, `./squad-debates/<slug>/`, and `<data_dir>/spend.json` + `spend.lock` are 100% unchanged. Runs created in the web UI open in the TUI (`squad --open` and saved picker) and vice versa.
- **New optional environment variables** (documented in `.env.example`):
  - `SQUAD_WEB_PORT` (default `8787` local, `8443` all)
  - `SQUAD_WEB_CERT`, `SQUAD_WEB_KEY` (PEM paths, required for `-w all`)
  - `SQUAD_WEB_ORIGIN` (`https://...`, required for `-w all`)
  - `SQUAD_WEB_TOKEN_FILE` (0600 file with ≥ 32 chars, required for `-w all`)
- **Ephemeral state only:** Sessions, bootstrap tokens, `QuoteKey`s, and the SSE replay ring live in memory only. Restarting the server invalidates sessions and never auto-resumes paid work.
- **Migration & Rollback:** Zero migration. Rolling back is running `squad` without `-w` or reverting to the previous binary; no files need conversion.

## 7. Tests

### 7.1 Rust unit & integration tests (`crates/squad-cli/tests/web_*.rs`)
- `web_flags.rs`: CLI parsing for `-w`, `--web`, `-w local`, `-w all`, `-y -w local`, `-y -w all`, `--web=all --yolo`, invalid scope, `--web-cert` without `-w`. Validation of `-w all`: missing all four lists all four; missing each one individually names that exact item; 31-char token refused, 32-char accepted; `http://` origin refused; symlink token file refused.
- `web_api.rs`: Auth (`401` unauthenticated, `403` wrong `Host`/`Origin`/CSRF, single-use local bootstrap, TLS handshake on `-w all` and plain HTTP refusal); `QuoteKey` (stale/duplicate approval rejected with `409` and zero extra `OfflineServer` calls); path confinement (`../` and symlink escape rejected with `403`); SSE `Last-Event-ID` replay and ring overflow resync; full Plan My Idea, Code Review, Plan a New Feature, Debate, YOLO, and daily cap refusal flows against `OfflineServer`.

### 7.2 Playwright E2E tests on the real page (`tests/web-e2e/`)
Run against the compiled `squad` binary and a local fake OpenRouter server:
- `flags.spec.ts` (**Acceptance tests for every flag**):
  - `-w` and `-w local`: binds `127.0.0.1` only, prints `#token=` URL, browser authenticates and strips fragment, reload works via cookie, second unauthenticated context gets `401`.
  - `-w all`: refuses without cert, key, origin, or ≥ 32-char token (naming each); with all four (self-signed test cert), serves HTTPS on `0.0.0.0`, plain HTTP fails, login form authenticates.
  - `-y` / `--yolo` combined with `-w local` and `-w all`: header shows YOLO ON, Plan My Idea skips price screen, `.env` is not modified, daily cap still refuses when exceeded.
- `plan-flow.spec.ts`: Menu -> Plan My Idea -> price approval (and Esc cancels with 0 provider calls) -> 6 streaming tabs -> Combine -> Blow it up battle panel & milestone banner -> Decision panel -> Finale -> copy build prompt.
- `code-modes.spec.ts`: Code Review & Plan a New Feature -> repo picker -> skipped files list (`s`) -> fit check swap -> caching note -> `Ctrl+R` earlier review toggle.
- `debate-flow.spec.ts`: Start Debate & Custom debate -> pickers -> live two-column stream -> reasoning fold (`t`) -> judge weighing (raw ruling hidden until `t`) -> winner/identity reveal -> Save Log & Summarize -> reopen from Saved picker.
- `saved-and-yolo.spec.ts`: Reopen saved plans/debates without model calls; YOLO pause/off revokes future auto-approval; daily cap refusal banner.
- `a11y.spec.ts`: Keyboard navigation, `prefers-reduced-motion: reduce` disables animations, responsive check at `1280×800` and `390×844`, XSS check (`<script>` in PRD renders as literal text).

### 7.3 Existing tests
- `cargo nextest run --workspace --locked` must pass unchanged, proving zero regression in TUI, MCP, `codepack`, `money`, and `debate`.

## 8. Phases and milestones

### Phase 1: CLI flags, Validation, Auth & TLS (Est: 3 days)
- **Goal:** `squad -w local`, `squad -w all`, and `squad -y -w all` parse, validate strictly, authenticate, and serve over HTTP/TLS.
- **1.1** Refactor `valid_token`, `read_token_file`, `ensure_token` from `crates/squad-cli/src/mcp/http.rs:234-314` into `src/auth_token.rs`. *Deps: none.*
  - **DONE:** `cargo nextest run --workspace` passes with all existing MCP tests green.
- **1.2** Add `WebBind` and web CLI flags to `src/cli.rs` and dispatch in `src/main.rs` (skipping `need_terminal()`). *Deps: none.*
  - **DONE:** `web_flags.rs` CLI parsing tests pass; `squad --help` lists `-w, --web`.
- **1.3** Implement `src/web/opts.rs` (`validate_options`) and `src/web/tls.rs` (`tokio-rustls` + `rustls-pemfile`). *Deps: 1.1, 1.2.*
  - **DONE:** `-w all` refusal unit tests pass for every missing/invalid item; HTTPS request with self-signed cert returns `200` on `/healthz`.
- **1.4** Implement `src/web/auth.rs` (fragment bootstrap, remote login, `HttpOnly; SameSite=Strict` cookies, `Host`/`Origin`/CSRF checks, rate limit) and `src/web/paths.rs` confinement. *Deps: 1.3.*
  - **DONE:** `web_api.rs` auth, CSRF, and path-confinement tests pass.
- **Milestone M1:** `squad -w local` serves an authenticated shell on `127.0.0.1`; `squad -w all` enforces all four TLS/origin/token requirements before binding.

### Phase 2: Engine Bridge, `QuoteKey`, State Reducer & REST/SSE APIs (Est: 4 days)
- **Goal:** Full engine and debate parity over HTTP + SSE with safe scoped approvals and `run.json` persistence.
- **2.1** Add `QuoteKey` approval scoping in `src/engine.rs` (backward-compatible with TUI/MCP) and `src/web/state.rs` (`WebHub`, `WebState`, `WebSnapshot`, `WebAction`, 50 ms coalesced SSE ring). *Deps: 1.4.*
  - **DONE:** `web_api.rs` drives Plan My Idea + Blow it up and Debate against `OfflineServer`; stale/duplicate approvals return `409` with zero extra calls.
- **2.2** Implement `src/web/routes.rs` (`/api/state`, `/api/events`, `/api/cmd`, `/api/saved`, `/api/repo/*`, `/api/doc` via `pulldown-cmark`, `/api/handoff`, `/api/themes`). *Deps: 2.1.*
  - **DONE:** All route tests in `web_api.rs` pass, including SSE `Last-Event-ID` replay, YOLO auto-advance, and daily cap refusal.
- **Milestone M2:** Every Squad flow is drivable end-to-end over HTTP/SSE with identical `squad-prds/`, `squad-debates/`, `run.json`, and `spend.json` output.

### Phase 3: Embedded Browser UI — All Flows & Effects (Est: 5 days)
- **Goal:** Complete, responsive, accessible browser UI embedded in `squad` covering all 7 start menu flows and battle/milestone effects.
- **3.1** Build `web/{index.html,styles.css,app.js}` (bootstrap fragment exchange, login form for `all`, SSE client, theme variables from `builtins.rs`, daily budget bar, YOLO toggle). *Deps: 2.2.*
  - **DONE:** Opening the printed URL renders the Start Menu with all 7 options and zero console errors.
- **3.2** Build `views/{menu,idea,repo,fit,consent,saved}.js`. *Deps: 3.1.*
  - **DONE:** Setup, repo scan, skipped files, fit check, price consent, and saved picker work end-to-end.
- **3.3** Build `views/{results,reader,decide,finale}.js`. *Deps: 3.2.*
  - **DONE:** Live streaming tabs, prompt/detail folds, sanitized Markdown reader, Decision panel, and Finale/Hand-off clipboard copy & save work end-to-end.
- **3.4** Build `views/debate.js`. *Deps: 3.1.*
  - **DONE:** Start Debate, Custom debate, two-column streaming, spoiler-guarded judge weighing, reveal, Save Log, Summarize, and Saved debate reader work end-to-end.
- **3.5** Build `web/fx.js` (battle panel, hit counter, auto-camera `c`, milestone banners, canvas sparks/fireworks, `prefers-reduced-motion` static fallback). *Deps: 3.3.*
  - **DONE:** Effects fire on real events and disable motion under `prefers-reduced-motion: reduce`.
- **Milestone M3:** Every flow in the terminal UI is playable in Chromium at `1280×800` and `390×844`.

### Phase 4: Playwright E2E Suite, CI & Documentation (Est: 3 days)
- **Goal:** Automated Playwright acceptance tests for every flag and flow, CI integration, and updated docs.
- **4.1** Create `tests/web-e2e/` Playwright suite (`flags.spec.ts`, `plan-flow.spec.ts`, `code-modes.spec.ts`, `debate-flow.spec.ts`, `saved-and-yolo.spec.ts`, `a11y.spec.ts`). *Deps: M3.*
  - **DONE:** `npx playwright test` passes 100% against the compiled `squad` binary.
- **4.2** Add Playwright job to `.github/workflows/ci.yml`; update `README.md`, `.env.example`, and `cli.rs` help text; verify single-binary install outside the repo checkout. *Deps: 4.1.*
  - **DONE:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo nextest run --workspace --locked`, and `npx playwright test` all pass.
- **Milestone M4 (Release):** All flag acceptance tests and workspace checks are green in CI.

## 9. Definition of done

- **Phase 1 / M1:** `cargo nextest run -p squad-cli --test web_flags` passes; `squad -w all` without cert/key/origin/32-char token exits 2 naming every missing item; `squad -w local` binds `127.0.0.1` only.
  - **1.1:** `auth_token.rs` unit tests + existing MCP HTTP tests pass.
  - **1.2:** `squad --help` documents `-w`/`--web` and `--web-*` flags.
  - **1.3:** Self-signed HTTPS `/healthz` returns `200`; plain HTTP on that port fails.
  - **1.4:** `401` unauthenticated, `403` bad `Host`/`Origin`/CSRF/path escape, single-use local bootstrap passes.
- **Phase 2 / M2:** `cargo nextest run -p squad-cli --test web_api` passes; `run.json` and `spend.json` match TUI output.
  - **2.1:** Stale/duplicate `QuoteKey` approval returns `409` with 0 extra provider calls.
  - **2.2:** SSE `Last-Event-ID` replays missed events; `<script>` in Markdown renders as escaped text.
- **Phase 3 / M3:** All 7 menu flows, streaming, battle/milestone effects, reader, and hand-off work in Chromium with zero console errors.
  - **3.1–3.4:** Each view renders and completes its flow against the offline fake.
  - **3.5:** `prefers-reduced-motion: reduce` suppresses animations while keeping static status cues.
- **Phase 4 / M4:**
  - **4.1 (Flag acceptance tests in `flags.spec.ts`):**
    - `squad -w` / `squad -w local`: loopback only, fragment bootstrap -> cookie, fragment stripped, `401` without cookie.
    - `squad -w all`: refuses without each required item (naming it); serves HTTPS with all four; login form works.
    - `squad -y -w local` & `squad -y -w all`: YOLO ON in browser, price screen skipped, `.env` untouched, daily cap still enforced.
  - **4.2:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo nextest run --workspace --locked`, and Playwright CI job all green; release binary runs standalone with no external `web/` directory.

## 10. Risks

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Stale tab or double-click approves the wrong phase | Medium | High | `QuoteKey` scoped approvals + serialized `WebHub` + `409` on mismatch, tested in `web_api.rs`. |
| XSS from model Markdown output | Medium | High | Server-side `pulldown-cmark` with raw HTML escaped; never use `innerHTML` for raw model text. |
| Remote `-w all` filesystem or spend exposure | Medium | High | Mandatory TLS + ≥ 32-char 0600 token file + `Host`/`Origin`/CSRF checks + `--web-allow-path` confinement + daily cap. |
| High-frequency token deltas overwhelm SSE / DOM | Medium | Medium | 50 ms server-side delta coalescing, bounded replay ring (2,048 events / 4 MiB), `X-Accel-Buffering: no`, snapshot resync. |
| Regression in TUI or MCP startup/behavior | Low | High | Keep `cli.web.is_none()` path in `main.rs` untouched; gate every phase on `cargo nextest run --workspace --locked`. |
| Playwright flakiness on streaming timing | Medium | Medium | Deterministic offline OpenRouter fake; wait on DOM state attributes, not fixed sleeps. |

## 11. Ready-to-code checklist

1. **Extract `src/auth_token.rs`** from `src/mcp/http.rs:234-314` and verify existing MCP tests pass. *Done when `cargo nextest run --workspace` is green.*
2. **Add TLS & Markdown deps to `crates/squad-cli/Cargo.toml`** (`tokio-rustls`, `rustls-pemfile`, `pulldown-cmark`, `tokio-stream`). *Done when `cargo check --workspace` succeeds.*
3. **Add `-w`/`--web` and `--web-*` flags to `src/cli.rs`** and unit tests in `tests/web_flags.rs`. *Done when all flag combinations parse as specified.*
4. **Wire `cli.web` dispatch in `src/main.rs`** (skipping `need_terminal()`). *Done when headless `squad -w all` prints missing-item diagnostics and exits 2.*
5. **Implement `src/web/opts.rs` (`validate_options`)**. *Done when all 4 `-w all` missing-item tests and 31/32-char token tests pass.*
6. **Implement `src/web/tls.rs`** (`load_tls_config`, `serve_tls`). *Done when self-signed HTTPS `/healthz` returns `200` and plain HTTP fails.*
7. **Implement `src/web/auth.rs` & `src/web/paths.rs`**. *Done when `401`, `403` (`Host`/`Origin`/CSRF/path escape), and single-use bootstrap tests pass.*
8. **Add `QuoteKey` scoping & `src/web/state.rs` (`WebHub`)**. *Done when `web_api.rs` completes a Plan My Idea run and rejects stale approvals with `409`.*
9. **Implement `src/web/routes.rs`** (all REST, SSE, repo, saved, doc, handoff, theme endpoints). *Done when `web_api.rs` passes 100%.*
10. **Create embedded `web/{index.html,styles.css,app.js}`**. *Done when `squad -w local` serves the authenticated Start Menu with theme switching and zero console errors.*
11. **Build `views/{menu,idea,repo,fit,consent,saved}.js`**. *Done when all setup, repo, fit, consent, and saved flows work in Chromium.*
12. **Build `views/{results,reader,decide,finale}.js`**. *Done when Plan My Idea -> Combine -> Blow it up -> Finale -> Copy prompt works in Chromium.*
13. **Build `views/debate.js`**. *Done when Start Debate & Custom debate reach the reveal, save files, and reopen from Saved.*
14. **Build `web/fx.js`** (battle panel, auto-camera, milestone banners, canvas sparks, reduced-motion fallback). *Done when effects fire on events and stop under `prefers-reduced-motion: reduce`.*
15. **Create `tests/web-e2e/` Playwright suite, CI job, and docs (`README.md`, `.env.example`)**. *Done when `npx playwright test`, `cargo fmt`, `cargo clippy`, and `cargo nextest run --workspace --locked` all pass.*

---
