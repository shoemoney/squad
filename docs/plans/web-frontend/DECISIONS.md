# Web front end: decisions and VERIFY answers (Phases 1 and 2)

Recorded while building `feat/web-p1`. The plan is `web-frontend-grounded-prd.md`; the owner's flag table is in
`README.md` ("Owner addendum: start flags").

## VERIFY answers

1. **Compatible versions (plan section 3, Cargo.toml row).** Checked by building on Rust 1.100.1 (workspace
   `rust-version` is 1.99) with `axum 0.8.9`: `tokio-rustls 0.26.6` and `rustls 0.23.46` with only the `ring`
   provider (no aws-lc, so no C toolchain), `rustls-pemfile 2.2.0`, `pulldown-cmark 0.13.6`, `hyper 1.13.0`,
   `hyper-util 0.1.21` (feature `tokio` only), `tower 0.5.3` (feature `util`). `tokio-stream` was not needed:
   the stream is built with `futures-util`. Dev-only: `rcgen 0.13.2` makes the self-signed certificates in tests.
2. **`.squad-run.lock` (plan section 4, item 6).** There is no such lock in the terminal app. The only
   `.squad-run.lock` in the code is the MCP run folder lock (`mcp/runs.rs`). The web hub does not take it: one web
   process owns one engine, and `run.json` is written by a temp file and a rename (`files::write_costs`), so a
   reader never sees a half file. Two processes on one folder stay the terminal's existing behaviour.
3. **`engine::spawn` unchanged, and QuoteKey (plan section 3, engine.rs rows).** Not changed. The web hub is the
   only producer of `Cmd` for its engine and handles one action at a time, so it scopes approvals itself: every
   `Ev::Quote` gets `QuoteKey { generation, seq }`, `Approve` is forwarded only for the exact pending key, and the
   hub forgets the key the moment it forwards or declines. A stale or duplicate approval is a 409 and no `Cmd` is
   sent, so no model is called (tested). The TUI and MCP paths are untouched. The web page calls `spawn_tuned`
   with the default tuning (which is what `spawn` does) so tests can shorten retry waits.
4. **YOLO in the terminal app lives in `app.rs`, not the engine.** The hub re-implements the same rules in
   `web/state.rs`: it auto-approves only members, combine and blow quotes of a run started with YOLO on, `yolo_run`
   is cleared by turning YOLO off, pause, any failure, a fit it cannot fix, or the finale; retries always ask;
   the engine still holds every call against the daily cap, so the cap refuses even in YOLO.
5. **`-y` and `.env`.** `-y` is read by `config::yolo_at_start` and never written. A YOLO toggle made in the
   browser is saved with `config::save_yolo` only in `-w local`; in `-w all` it is process-only (decision 10).
6. **`--tls-cert`, `--tls-key`, `--public-origin`.** The owner addendum names these; the plan called them
   `--web-cert`, `--web-key`, `--web-origin`. The owner's names are the flags and the plan's names are aliases.
   `--web-port` is an alias of `--port`.
7. **Token source.** The plan says a 0600 token file; the owner says "a token of 32+ characters". Both work:
   `--web-token-file` (or `SQUAD_WEB_TOKEN_FILE`) and, for container setups, `SQUAD_WEB_TOKEN`. There is no
   `--web-token FLAG`: a secret on a command line shows in `ps`.

## Decisions I made

- **`squad web [local|all]`** exists as a subcommand next to `-w`, since the owner table says "same as `squad web`".
  The web options are `global` so they work on either. `-w` plus another command is refused (exit 2); web-only
  options without `-w` are refused.
- **Validation happens before the config loads and before anything binds**, so `squad -w all` with nothing set
  reports all four missing items even when no API key is configured. Exit code 2.
- **`-w all` binds `[::]` and `0.0.0.0`** (dual-stack first, the second one tolerated if the first covers both).
  With `--port 0` it binds `0.0.0.0` only, for tests.
- **Auth.** The local bootstrap token is single use (a reload works through the cookie). The remote token is not
  single use. Sessions are random 256-bit ids kept in memory; each session has its own CSRF value sent as
  `X-Squad-Session` on every non-GET request. In `-w all`, `Authorization: Bearer <token>` also works for scripts.
  Host must be one of `127.0.0.1`, `localhost`, `[::1]` with the bound port (local) or the public origin
  (all); a present Origin must match too. 20 failed sign-ins a minute per address lock that address out (429).
- **Review fixes (Phase 1-2).** The session cookie is `squad_session_<port>`, or `__Host-squad_session_<port>` in
  `-w all`. `GET /api/session` gives a cookie-authenticated page its CSRF value after a reload. Only credential
  attempts (sign-in, Bearer) are rate limited, never a valid cookie; the map is capped at 4,096 addresses, IPv6 by
  /64. Sessions: 12 h idle, 7 days absolute; the local bootstrap token lives 10 minutes. Connections: 256 max,
  15 s to send a request head. Repo scan/files use the confined folder, never the git root above it. `SQUAD_WEB_*`
  lines in the env file are merged under the process environment before validation. The browser opens a 0600
  redirect page under the data folder (`run/`, not /tmp, which snap browsers cannot read), deleted after 30 s and at
  shutdown, stale ones cleaned at start. `-w all` sends HSTS (`max-age=86400`, no includeSubDomains; HSTS covers every
  port on the host). **Round 2:** `SQUAD_WEB_TOKEN` comes only from the process environment; `SQUAD_WEB_*` lines come
  only from `--env-file` or the config folder's `.env`, never `./.env`. Local sessions never idle out (the one-use link
  would leave no way back in); `-w all` idles at 12 h, and an open event stream keeps its session alive. 32
  connections per client address (IPv6 by /64) inside the 256 total.
- **Phase 3 rule:** render only server-made HTML (the `/api/doc` Markdown output) or use `textContent`; never put
  server or model text into `innerHTML`.
- **Reopening `--open FOLDER`** is supported with `-w` by dispatching the same `open` action; the folder must be
  under `squad-prds/` like every browser-named path.
- **Battle and milestone events.** Milestone events (`milestone`) are emitted from the same `Progress` diff the
  terminal app uses. The battle story log (`fx::battle::Battle`) is a terminal-cell simulation, so the hub sends
  the raw attack and ruling events (`stage` and `delta` with `target: attack:N` / `blow`) and Phase 3 draws the
  battle from them in the browser.
- **Themes.** `squad-ui` pulls its theme table in with a private `include!`, so `web/themes.rs` carries a copy
  of the 16-row table. Phase 3 should export it from `squad-ui` and delete the copy.
- **Browser auto-open.** `-w local` opens the link in the default browser unless `--no-open` is given.
- **Pre-existing, not mine:** `cargo clippy --all-targets` on toolchain 1.100.1 flags
  `crates/squad-cli/src/engine.rs:1089` (`needless_borrows_for_generic_args`). That file belongs to another
  worker's wave, so it is left alone.

## What is left for Phase 3

The real interface (`web/` views, themes, fx, reader, finale, debate screens), reading the battle story from the
raw events, copy-to-clipboard for the hand-off, `Esc`/keyboard handling, Playwright, and the CI job (Phase 4).
