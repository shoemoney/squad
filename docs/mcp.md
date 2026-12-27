# Squad as an MCP server

Squad's modes are callable by coding agents (Claude Code, Codex, Cursor, anything that speaks MCP).
Each paid tool prices the whole run, applies the money gates, then starts a durable run on the same
engine the terminal app uses and returns a `runId` at once.

```sh
squad --env-file ~/.config/squad/.env mcp                    # stdio
squad mcp --http 127.0.0.1:8790 --token-file ~/.config/squad/mcp.token   # Streamable HTTP
```

Setup recipes for each client are in [mcp-clients.md](mcp-clients.md).

## Start options

| Option | What it does |
|---|---|
| (none) | Serve MCP over stdio. Print nothing else on stdout. |
| `--http ADDR` | Serve Streamable HTTP at `http://ADDR/mcp` instead. Loopback only. |
| `--token-file FILE` | The bearer token for HTTP: one private (`chmod 600`) regular file, 32 or more characters, never a symlink. Default: `mcp-http.token` in the data folder, created on first use. |
| `--public-url URL` | The client-facing HTTPS `/mcp` URL when a TLS proxy fronts the server. Needed with `--allow-remote`. |
| `--allow-remote` | Permit a non-loopback listener. Only behind a TLS proxy, with `--public-url`. |
| `--allow-path DIR` | A folder clients may read with `repo_path` (repeatable). Default: the folder you start the server in, and nothing else. |
| `--allow-cli` | Enable saved CLI seats for local stdio only; each call also needs use_cli_seats: true and max_usd. HTTP refuses this flag. |
| `--allow-self-confirm` | Let clients start runs above `SQUAD_CONFIRM_USD` (see Money). |

Bearer tokens only. OAuth from the earlier Squad was not ported.

## Recorded quote

![MCP stdio tool list and read-only quote with --allow-cli against a mock endpoint](media/terminal-mcp.gif)

*Demo: released v1.1.0-beta.1, mock OpenRouter, no paid calls. The client starts `squad mcp --allow-cli`, lists all 11 tools, and calls `squad_quote`. No CLI seats are configured (`cliSeats: []`); the flag permits inspecting saved seats when present. The fixture raises the confirmation threshold and requests a $50 ceiling only to demonstrate an unblocked quote; it never calls a start tool. Prices are mock catalogue data. Next: inspect the quote, change the arguments, or quit.*

[Capture sources and media index](media/README.md).

## Tools

Each start tool returns `runId`. Results use camelCase; arguments are snake_case.

| Tool | Arguments |
|---|---|
| `squad_plan_idea` | `idea`, `blow_it_up` (default true), `max_usd`, `request_id`, `receipt_id`, `wait` |
| `squad_plan_feature` | `repo_path`, `feature`, `focus` (repo-relative files or folders), `include_review` (default false), `blow_it_up`, `fit`, `max_usd`, `request_id`, `receipt_id`, `wait` |
| `squad_code_review` | `repo_path`, `focus` (repo-relative files or folders), `blow_it_up`, `fit`, `max_usd`, `request_id`, `receipt_id`, `wait` |
| `squad_design_review` | `url` (http, https or localhost), `repo_path` (optional), `blow_it_up`, `fit`, `max_usd`, `request_id`, `receipt_id`, `wait` |
| `squad_debate` | `question`, `model_a`, `model_b`, `judge`, `rounds` (1 to 10), `summarize` (default true), `max_usd`, `request_id`, `receipt_id`, `wait` |
| `squad_quote` | `tool` (one of the five above), `args` (that tool's arguments). Read-only. |
| `squad_run_status` | `run_id`, `wait_seconds` (0 to 600, default 0) |
| `squad_run_result` | `run_id`, `full_text` (default false) |
| `squad_run_cancel` | `run_id` |
| `squad_runs_list` | none |
| `squad_roster` | none |

`squad_design_review` drives an installed Chrome or Chromium on the server (`SQUAD_CHROME` sets the path) to
capture the page, so the server needs a browser; without one the quote fails with the options. It has the same
money gates as `squad_code_review`; the screenshots' prices are part of the worst case. `repo_path` is confined to
`--allow-path` like the other tools. The quote visits the page (it writes nothing to the run folders), so `squad_quote` is not annotated read-only. The MCP server allows localhost and LAN pages but refuses link-local (`169.254.0.0/16`) and cloud-metadata addresses (`fd00:ec2::254`, `metadata.google.internal`).

### What a run does

- `squad_plan_idea`: every writer writes a PRD, the Squad Leader combines them, and with `blow_it_up`
  (default) every writer attacks the Ultimate PRD and the leader rules and writes v2.
- `squad_plan_feature` and `squad_code_review`: the same, but every call reads a code pack of the whole
  repository (secrets, binaries, lockfiles and symlinks are never read), saved as `code-pack.md` with its
  SHA-256. `include_review` offers the newest earlier review of that repo to the feature writers.
- `squad_design_review`: screenshots of the page (desktop, narrow, tall) are saved in `design-evidence/`; every
  vision-capable writer scores Picaso's eight criteria, the leader merges, and Blow it up adds NOT IN EVIDENCE
  findings. With `repo_path` the code pack is included and fixes cite `path:line`.
- `squad_debate`: two models argue, a third judges, and the Squad Leader summarizes. The log and summary are
  saved under `./squad-debates/<question>/`.

Files land in the same places as in the TUI (`./squad-prds/<idea>/`, `./squad-debates/<question>/`) relative
to the folder the server was started in. A run's `run.json` is written as the TUI writes it, so any MCP run
opens in `squad --open`.

### `squad_quote`

Prices a call without sending anything or writing anything. It returns:

- `worstCaseUsd`: an upper bound, not a price: the complete worst case, retries included (`stages` shows writers, combine, Blow it up). Real cost is usually far lower.
- `typicalUsd`: what a run typically costs (typical writers plus the typical combine and Blow it up, caches warm after the first read), never above `worstCaseUsd`. Display only: nothing is held or capped against it.
- `withCachingLikelyUsd`: the same number as `typicalUsd` (kept for older clients; it used to be a separate estimate). The plain-words `notes` are returned alongside.
- `pack`: files, lines, tokens, SHA-256 (code tools).
- `fit`: whether every model's window holds the pack; if not, who is too small, the proposed swap and the
  choices.
- `confirm`, `dailyCap`, `blockers`, `wouldStart`: the money gates for this call.
- `receiptId`: one use, 15 minutes, bound to these exact arguments. Left out when the run is above
  `SQUAD_CONFIRM_USD` and the server does not allow that, because no receipt can start it.
- `smallerThatStarts`: present only in that case. `args` holds the arguments to add to or replace in yours,
  `max_usd` included, with the worst case they lead to, or it is `null` when nothing smaller is enough.
  A start that asked for plan seats and left `max_usd` out was not priced on them: if the whole job starts
  once it is passed, `args` is only `max_usd`. Otherwise it changes `rounds` and `summarize` (a debate) or
  `blow_it_up` (the others), and sets `use_cli_seats: false` when the operator has switched seats off.

### The fit check

When a model cannot hold the pack, `squad_quote` reports the problem and the proposed swap
(`fit.proposedSwaps`). A start call takes `fit`:

- `"fail"` (default): stop with error code `FIT_PROBLEM` carrying the same report.
- `"swap"`: use the proposed models that fit, price again, and start.
- `"no_tests"`: leave the tests out of the pack, price again, and start.

Pass `fit` to `squad_quote` too to see the price after the choice. To read less, use `focus` (both
`squad_plan_feature` and `squad_code_review` take it): only the code of the files and folders you name is sent.
Test files elsewhere in the repo are still read to list them (at most 8 KB of paths and test names, never
their contents, under `TESTS LEFT OUT OF THIS PACK`), so the models do not report tested code as untested.

Squad reads at most 6 MB of code, and tests are read last, so in a big repo the size limit can cut every test
before it is read. `fit.testsCutBySize` counts them; `fit.choices.no_tests` then says why leaving tests out
cannot help, and the `FIT_PROBLEM` message offers only the choices that can (a swap when one fits, and `focus`).

### Progress

Each start tool takes `wait: true`: the call stays open, sends one `notifications/progress` per phase step
(writers landing, the combine, each attacker, the ruling, each debate turn, the summary) when the client
sent a progress token, and returns the result. Cancelling the request cancels the run.
Without `wait`, call `squad_run_status` (phase, per-model state, spend, the last few progress lines). Pass
`wait_seconds` to have that call stay open until the run ends instead of sleeping and polling: it answers as
soon as the run finishes, fails or is cancelled, else after that time with the normal status. Use 50 where the
client cuts calls after a minute (Codex does by default) and 240 in Claude Code. A number above 600 is cut to
600 and the answer says so. Cancelling a waiting status call leaves the run running. `next` in the answer
says what to call, and during the combine and the ruling `live` counts the words written so far.
MCP tasks (`tasks/get`) from the earlier server were not ported.

### Cancel

`squad_run_cancel` stops writers that are still running, never starts a later stage, and releases the
reservations that had not been used. A call already in flight finishes and is billed. A client closing a
`wait: true` request does the same. When the server stops, every run is cancelled first.

## Money

These are the rules the old server proved, applied to the new engine.

1. **No `max_usd` means a quote.** A paid start call without `max_usd` sends nothing. It returns the quote and
   a `receiptId` with `started: false`, except above `SQUAD_CONFIRM_USD` without `--allow-self-confirm`, where
   it fails with `NEEDS_SELF_CONFIRM`, the quote and no receipt (rule 3). (A run whose worst case is $0 starts.)
2. **A run starts only if its complete worst case is at or below `max_usd`.** The worst case covers the
   writers with their retries, the combine and Blow it up (or the debate turns, ruling and summary).
   The combine and Blow it up cannot be priced before their inputs exist, so before the run they are bounded
   at the output ceilings: every PRD is assumed to be the 64,000 tokens a writer may produce and the Ultimate
   PRD the 128,000 tokens the combine may produce, so the quote is a true upper bound. With `fit: "swap"` a
   combine or Blow it up stage whose window cannot hold that is priced with the proposed swap. At run time each stage is priced again from the real
   text, and a stage whose worst case plus what was already spent would pass `max_usd` does not start
   (the run ends `failed`, and everything written so far is saved). Without `--allow-self-confirm` the run's ceiling is also never above `SQUAD_CONFIRM_USD`. A run therefore never spends more than
   `max_usd`. A cancelled run reads the engine's last events, so what its in-flight calls cost is counted.
3. **Above `SQUAD_CONFIRM_USD` (default $2)** a run needs the server flag `--allow-self-confirm`.
   Without it the call fails with `NEEDS_SELF_CONFIRM` and the quote. Neither a `receipt_id` nor a higher
   `max_usd` changes that: a client either may start large runs or it may not.
4. **`SQUAD_DAILY_MAX_USD` always applies** (`DAILY_CAP`), counting everything already spent today.
   Daily spend lives in `spend.json` under an exclusive lock, so the TUI and every MCP server share one cap
   (a corrupt or unwritable file refuses paid work). A run holds its whole worst case at the start and
   returns the unused part as stages settle. Past midnight the day rolls over for `squad_roster` as well.
5. **MCP runs never use YOLO.** The gate is `max_usd`.
6. **`request_id`** makes a retry idempotent: the same id with the same arguments returns the same run
   (`idempotentReplay: true`) and sends nothing; the same id with other arguments is `REQUEST_ID_REUSED`.
7. **`receipt_id`** (optional) ties a start to a quote: unknown, used, expired (15 minutes), other-argument
   and price-rose receipts are `RECEIPT_INVALID`. A receipt is checked and marked used under one lock, so two
   simultaneous starts cannot both use it.
8. **Starting on local CLI seats needs three gates:** stdio `--allow-cli`, `use_cli_seats: true`, and `max_usd`. A quote needs only the first two. Each call requires its own fallback consent. See [local CLI seat consent](#local-cli-seat-consent).

Error codes: `INVALID_ARGUMENT`, `MISSING_ARGUMENT` (a required field was left out), `NOT_FOUND`, `PATH_NOT_ALLOWED`, `PRICING_FAILED`, `FIT_PROBLEM`,
`CLI_NOT_ALLOWED`, `CLI_UNHEALTHY`, `CLI_PROMPT_TOO_BIG`, `CLI_QUOTA`, `CLI_CONSENT_REQUIRED`, `PRICE_CHANGED`, `OVER_MAX_USD`, `NEEDS_SELF_CONFIRM`, `DAILY_CAP`, `RECEIPT_INVALID`, `REQUEST_ID_REUSED`,
`REQUEST_IN_PROGRESS`, `TOO_MANY_RUNS` (8 at once), `NOT_READY`. A refusal is a tool result with
`isError: true`, `code`, `message` and, where useful, the quote. Every `message` ends with `Next: ...`, the step that
fixes it. `NEEDS_SELF_CONFIRM` names the smaller version that would start when there is one; otherwise it asks for a smaller scope or `--allow-self-confirm`. In `squad_quote`, the notes label the writers' typical cost ("Writers: typical about $X") and give the whole run's ("Total typical ...", the same as `typicalUsd`). After `squad_run_cancel`, `squad_run_status` shows `cancelling` until the drain ends, then `cancelled` (for a missing or bad `repo_path`, the allowed folders; for an unknown run id, `squad_runs_list`).

The start parameters `max_usd`, `request_id`, `receipt_id`, `wait` and `fit` have the same description in the
schema of every start tool.

## Repo paths

`repo_path` is resolved (relative paths against the folder the server started in), canonicalized through
every symlink, and must sit inside an `--allow-path` folder (default: the starting folder). `..` and a
symlink that points outside are refused with `PATH_NOT_ALLOWED`. `focus` entries must be repo-relative and
never climb. The pack's own rules apply unchanged: `.env`, keys and secrets are left out, symlinks are
never followed, binaries and lockfiles are skipped.

## Locking

While a run writes, it holds an exclusive advisory lock on `<run folder>/.squad-run.lock` (removed at the
end), so no second Squad process writes the same folder. Run folders are new for every run. Each
server process keeps its own daily-spend count, so run one server per machine.

## Results

`squad_run_result` returns, for a plan, feature or review: `status`, `finalPath` and `finalText` (the
newest accepted version: for code runs `<folder>.prd.md`, else v2 when Blow it up kept it, else the Ultimate
PRD), `ultimatePath`, `v2Path`, `findingsPath`, `findings` (found, accepted, rejected, merged, other,
patched sections, kept version), `members` (path, failure and cost of each writer), `costUsd`, `warnings`.
For a debate: `winner`, `scores`, `reason`, `ruling`, `logPath`, `logText`, `summaryPath`, `summaryText`.

`atAGlance` comes first and holds the short facts: status, paths, cost, who finished, who sat out and why,
warnings, and the findings accepted and rejected. The long texts share a budget of 40,000 characters: a text
over it ends with a line naming the file that has the rest, and the answer carries `textCut: true`. Pass
`full_text: true` to get everything.
Plans, reviews and debates saved by earlier processes are listed by `squad_runs_list` as `saved:...` ids
and readable the same way.

Results are proposals written by models. They are not evidence that anything was built or tested.
Never send credentials in an idea or a question.


## Local CLI seat consent

Start a local stdio server with `squad mcp --allow-cli`. Configure and confirm
seats first in local `squad setup` / Shift+S; MCP never pins a binary or runs an
interactive recovery list. `--allow-cli --http ...` is a parse refusal, including
loopback HTTP. The operator's seats-off setting remains authoritative.

All five paid tools (and their arguments inside `squad_quote`) accept:

| Argument | Default | Effect |
| --- | --- | --- |
| `use_cli_seats` | `false` | Consent to spending configured local plan quota for this call. |
| `max_usd` | omitted | Required for CLI dispatch; bounds the complete OpenRouter remainder including repair/retries. |
| `allow_openrouter_fallback` | `false` | With CLI consent, permit the seat's picked OpenRouter model as a priced fallback. |

Without the server flag, call consent or ceiling, routed configuration uses
OpenRouter. With all three, eligible stages use the admitted local seats. Every
call resets the failure policy: `fail` by default, `openrouter` only with explicit
fallback consent. A prior request cannot grant consent to a later request.
Design Review remains OpenRouter work. Format repair runs on the Squad Leader's plan seat
when it has one, and uses `SQUAD_FORMAT_MODEL` on OpenRouter only when the leader is on
OpenRouter or you allowed the paid fallback ([Format repair](cli-seats.md#format-repair)). A ceiling above the
routed remainder can start even below the all-OpenRouter baseline.

### Running a job on plan seats at $0

A run costs $0 on OpenRouter only when every writer and the Squad Leader are on a plan seat. Any role
without one is still paid there.

Quote with `use_cli_seats: true`; no `max_usd` is needed for a quote. Start with `use_cli_seats: true` and
`max_usd` (the quote's `startWith.max_usd`, which is 0 when everything is on plans), and leave
`allow_openrouter_fallback` out. A seat may print nothing until its answer is done, so with seats on a run
is only treated as stuck after a silence longer than `SQUAD_CLI_TIMEOUT_SECS` plus two minutes (10 minutes
without seats). Plan seat calls cost $0 on OpenRouter. Anything left in `worstCaseUsd`
is OpenRouter work, such as writers without a seat. With the Squad Leader on a plan seat and
no paid fallback, format repair adds nothing to it: a possible plan call is listed in the notes.

A job that runs in the terminal app can be quoted here: a plan seat is gated on the same expected PRD size
the terminal uses before the writers, not on the writers' 64,000-token maximum. The paid cover you allow
with `allow_openrouter_fallback: true` is still priced on the maximum.

The real prompt is checked again when the PRDs exist. If it is too big for the seat, the run ends
`failed` with `CLI_PROMPT_TOO_BIG`, naming the run folder, what is saved there and what to do next, and
nothing is sent to OpenRouter. With `allow_openrouter_fallback: true` that stage alone moves to OpenRouter,
on the seat's own OpenRouter model only (no fallback models), still under `max_usd`. The next stage goes back
to the plan seat.

A price given before the PRDs exist is the highest the stage can cost: where a model's window or long-prompt
price tier makes a shorter prompt dearer than the longest one, the quote carries the dearer figure.

Gemini seats only write. Without fallback consent their Blow it up attack is left out
(the quote's `notes` and the run's `warnings` say so) and the other writers go on. The round still needs two
attackers. A Squad Leader seat that cannot lead (Gemini, Antigravity or Codex) still needs
`allow_openrouter_fallback: true`. Antigravity and Codex seats write and attack on their plans; an
Antigravity attack on a PRD too large for its seat is skipped at no cost.

For example, call `squad_quote` with:

```json
{"tool":"squad_plan_idea","args":{"idea":"A scheduling app","use_cli_seats":true,"max_usd":1.0,"allow_openrouter_fallback":false}}
```

With `--allow-cli`, inspect `cliSeats` (who, kind, model and pinned version), `worstCaseUsd` (the
OpenRouter remainder), `counterfactualUsd` (all-OpenRouter typical estimate for PRD/review runs and worst-case estimate for debates, null
when unavailable; the OpenRouter money notes are worked out from it, and do not count the paid cover bought for a failed seat as money spent), and the existing blockers. Without `--allow-cli`, quote/start and roster replies retain their original fields. Quote inspection does not start a
model call. Plan quota is separate from USD. Muse notices disclose its
Contributor-mode limitation before use. Start with the same arguments and the
returned `receiptId` as `receipt_id`. Receipts are one-use, expire after 15
minutes, and bind consent, fallback policy, seat map, models, proof and full
installation pins/integrity for the roster in use; unrelated installed pins do not affect the receipt. A changed seat map/pin or raised price returns
`RECEIPT_INVALID`; get a fresh quote before starting.

| Code | MCP recovery |
| --- | --- |
| `CLI_NOT_ALLOWED` | Call `squad_quote` with `use_cli_seats: false`. |
| `CLI_UNHEALTHY` | Call `squad_quote` with `use_cli_seats: false`; for a writer-only refusal, set `blow_it_up: false` or `allow_openrouter_fallback: true` instead. When a seat is also too small for the job, the message and fields below say by how much. |
| `CLI_PROMPT_TOO_BIG` | On a quote or start: the job is too big for a seat. The message and fields say the size (`size`), what the smallest seat takes (`room`, KB and tokens) and which seat (`seat`); for code also `largest` and a `suggestedFocus` that fits. Narrow with `focus` (or shorten the idea or question), or price with `use_cli_seats: false`. As a run error, after the writers: read what was saved with `squad_run_result`, then quote again with `allow_openrouter_fallback: true`, or narrow the job. |
| `CLI_QUOTA` | The message identifies Squad's daily call cap or vendor plan quota; call `squad_quote` with `use_cli_seats: false` to price an OpenRouter run. |
| `CLI_CONSENT_REQUIRED` | Call `squad_quote` with `allow_openrouter_fallback: true` to price paid recovery (recommended). |
| `PRICE_CHANGED` | Request a fresh quote, inspect and approve the new OpenRouter price, then start with its new receipt. |
| `OVER_MAX_USD` | Raise the ceiling to the remainder; narrow scope; or stop. |
| `RECEIPT_INVALID` | Request a new quote; start with fresh explicit arguments; or stop. |

`squad_quote` with `use_cli_seats: true` prices the configured seats with or without `max_usd`. Without it,
`wouldStart` is false, the blocker is `MAX_USD_REQUIRED`, and the receipt covers the plan shown when you
start with `max_usd`. A start without `max_usd` leaves the seats out and only quotes on OpenRouter (or runs
at $0 when nothing there costs money), with a note saying so. Design Review always
uses OpenRouter, regardless of saved seats or per-call CLI consent; an explicit CLI request includes a note explaining this. Routed debate logs retain each turn’s successful backend and results identify the actual judge backend.

Every CLI error includes one client-actionable `Next:` step. Unconfirmed/changed binaries cannot be pinned
by MCP. Quota failures without fallback consent terminate as `failed` and retain
run files and any completed documents/turns. Read `squad_run_status` and
`squad_run_result`; retry with a new request ID after choosing a recovery path.
Cancellation uses the same supervised process groups and private-home cleanup as
local runs.

The admitted Linux kinds are Claude Code 2.1.346, Muse Code 1.5.1 or 1.4.28 (default model
`muse-wonder-1.0`), Gemini CLI 0.73.0 for Code Assist Standard/Enterprise Workspace,
Antigravity 1.5.30 (default `gemini-4-neon-medium`, PRD writers and attacks) and Codex CLI 0.180.0
(default `gpt-6.3-astra`, PRD writers and attacks). Gemini writes PRDs only. Muse and Claude can use the
supported leader and debate stages. Muse passes `--contributor-mode off`, but only flag acceptance is
verified: its Contributor effect is an owner-accepted known limitation (signed off by the owner 2026-12-15). Squad cannot independently verify server-side behavior. Qwen Code
0.29.10 remains unadmitted pending live qualification; Kimi is excluded after
failed stdin transport proof; Grok is deferred. None is enabled by
MCP consent. See the [seat guide](cli-seats.md), [measured benchmark](benchmarks/cli-seats-p4/README.md)
and [hardening checks](cli-seats-hardening.md). No release tag or packaging change
is implied by this feature.
