# Squad MCP server

Start with the [pasteable Claude Code, Codex CLI, Cursor and generic client configurations](mcp-clients.md). The [conformance matrix](reports/mcp-conformance/README.md) records the offline client versions, fixes and verification limits; [fixture examples](mcp-fixture-examples.md) show real synthetic outputs.

`squad mcp` gives a coding agent direct contest review tools, ordinary questions and a durable tournament workflow in one persistent Squad room. The server uses the room's existing roster, judge, OpenRouter credentials, and daily budget. Clients can initialize and discover tools before the room opens or makes provider requests.

For the legacy ask/start workflow, MCP clients cannot approve pending estimates by default: `confirm: true` on start or confirmation returns a fixed error. Question previews require MCP approval: the operator must authorize restarting `squad mcp` with `--allow-self-confirm`, then the caller can use `squad_contest_confirm`. The terminal app has no ordinary-question approval control. A human can approve tournament previews in the TUI after stopping MCP to release the room lock, or authorize MCP self-confirmation for them. This flag lets the calling model approve its own paid runs without human intervention; enable it only if that risk is acceptable. Paid work with an estimated cost at or below `SQUAD_DEBATE_CONFIRM_USD` (default **$2**) starts automatically, without a confirmation prompt. Larger estimates require approval; declines remain available. `SQUAD_DAILY_MAX_USD` (default **$150 per day**) always applies, including with `--allow-self-confirm` and `send --yes`. The legacy start/ask interfaces have no per-run hard cap; the five review tools below require an explicit cap for paid work. Every start result includes `estimatedUsd` and `reservedUsd`, including automatic starts. The estimate is a forecast; the reservation is a conservative allowance for admission, not a separately configurable run limit.

## Local clients over stdio

Use absolute paths for the binary, env file, and room directory so the client can launch Squad from any working directory. The env file holds `OPENROUTER_API_KEY` and any roster or budget overrides. Keep the file private. See [Squad's environment variables](../crates/squad-cli/src/env-help.md).

**Claude Code**

```sh
claude mcp add --transport stdio squad -- \
  /path/to/squad --env-file /path/to/squad.env --data-dir /path/to/squad-room mcp
```

**Codex**

```sh
codex mcp add squad -- \
  /path/to/squad --env-file /path/to/squad.env --data-dir /path/to/squad-room mcp
```

Each registration starts a Squad subprocess. Keep a stdio server running while its run is in progress. To use the same live room from several clients, connect them to one HTTP server with the same data directory. Only one Squad process can hold the room lock at a time. Squad writes protocol messages to stdout and diagnostics to stderr.

## Streamable HTTP and the OpenAI Responses API

On Unix, start a server on loopback with a regular file containing one bearer token. Use at least 32 bytes and set the file's permissions to `0600`:

```sh
umask 077; openssl rand -hex 32 > squad-mcp.token
```

```sh
squad --env-file /path/to/squad.env --data-dir /path/to/squad-room mcp \
  --http 127.0.0.1:8790 --token-file /path/to/squad-mcp.token
```

The MCP endpoint is `http://127.0.0.1:8790/mcp`. For a remote client, put a TLS reverse proxy in front of the loopback listener and set `--public-url` to its external HTTPS MCP URL, including `/mcp`. Preserve the public host and forward the authorization, MCP protocol, and session headers. Allow streamed responses to pass through without buffering. Every authorized session shares the configured room and budget.

This example uses an OpenAI Responses API model and lists existing runs. Set `OPENAI_API_KEY`, `OPENAI_MODEL`, `SQUAD_MCP_URL` (the reachable HTTPS endpoint), and `SQUAD_MCP_TOKEN` (the value stored in the server's token file) in the client environment.

```js
import OpenAI from "openai";

const client = new OpenAI();
const response = await client.responses.create({
  model: process.env.OPENAI_MODEL,
  input: "Use Squad to list my tournament runs and report their statuses.",
  tools: [{
    type: "mcp",
    server_label: "squad",
    server_url: process.env.SQUAD_MCP_URL,
    authorization: process.env.SQUAD_MCP_TOKEN,
    allowed_tools: ["squad_contests_list"],
    require_approval: "never",
  }],
});

console.log(response.output);
```

Only the read-only list tool is allowed in this example. Include the MCP tool configuration and its authorization value again on follow-up API requests. Add mutation tools when the client is authorized to start or change runs. See the [Responses API MCP guide](https://developers.openai.com/api/docs/guides/tools-connectors-mcp).

## Remote ChatGPT connection over OAuth

For the public endpoint connection in ChatGPT, deploy a Streamable HTTP endpoint through an HTTPS reverse proxy and configure an external OAuth authorization server. Start Squad with the protected resource URL, the provider's issuer, the expected access-token audience, and the subject for the single account allowed to use this room.

```sh
squad --env-file /path/to/squad.env --data-dir /path/to/squad-room mcp \
  --http 127.0.0.1:8790 \
  --public-url "$SQUAD_MCP_URL" \
  --oauth-issuer "$SQUAD_OAUTH_ISSUER" \
  --oauth-audience "$SQUAD_OAUTH_AUDIENCE" \
  --oauth-subject "$SQUAD_OAUTH_SUBJECT"
```

Configure the provider for the authorization-code flow with S256 PKCE, OAuth discovery metadata, and a ChatGPT-supported client registration method. Register the ChatGPT redirect URI if using a predefined client. Configure the provider to accept the MCP resource identifier and issue signed JWT access tokens with Squad's expected audience and owner subject. Route `/.well-known/oauth-protected-resource/mcp` and `/mcp` through the proxy and let the `WWW-Authenticate` challenge reach ChatGPT. Create the custom MCP connection using the HTTPS endpoint and OAuth authentication. Choose OAuth mode for this connection. See [ChatGPT MCP authentication](https://developers.openai.com/plugins/build/auth) and [ChatGPT connection setup](https://developers.openai.com/plugins/deploy/connect-chatgpt).

## Contest review tools (v0.8)

Prefer these fronts for coding-agent review loops. They use core preflight, reservations,
runner, context limits, reports and the daily ledger. Every run previews before dispatch.
`max_usd` authorizes this particular bounded call without `--allow-self-confirm`;
that flag governs only the older start/confirm workflow below.

| Tool | Behavior | Rounds |
| --- | --- | --- |
| `squad_negative_nancy` | Attack, full author revision, attack again | 3 per half by default; 1–5 |
| `squad_blow_it_up` | Attack, challenge, judge, ranked surviving findings | Engine-defined steps |
| `squad_tournament` | Peer-voted elimination; configured judge fallback | Computed from entrant count |
| `squad_grill` | First member leads supplied plan; others cross-examine and leader rebuilds | 3 by default; 1–10 |
| `squad_forge` | Supplied plan becomes the design brief for drafts, critiques and fusion | Engine-defined steps |

Nancy JSON input schema (exactly one material field is required in the advertised
schema and at runtime; extra fields are rejected):

```json
{
  "type":"object",
  "additionalProperties":false,
  "oneOf":[
    {"required":["subject"],"properties":{"subject":{"type":"string","minLength":1,"maxLength":1048576},"path":{"type":"null"}}},
    {"required":["path"],"properties":{"path":{"type":"string","minLength":1},"subject":{"type":"null"}}}
  ],
  "properties":{
    "subject":{"type":["string","null"],"description":"Literal material; supply subject or path"},
    "path":{"type":["string","null"],"description":"UTF-8 file under working directory or --allow-path roots; previous report_path accepted"},
    "focus":{"type":["string","null"],"description":"Review priorities"},
    "members":{"type":["array","null"],"items":{"type":"string"},"description":"Distinct configured nicknames; entrants is an input alias; omit for roster"},
    "max_usd":{"type":["number","null"],"minimum":0,"description":"Complete worst-case USD ceiling; required for paid or unknown pricing"},
    "rounds":{"type":["integer","null"],"minimum":1,"maximum":5,"description":"Nancy 1–5; Grill 1–10; default 3"}
  }
}
```

Grill advertises the same input schema with `rounds.maximum` set to 10; Nancy advertises 5. The other three modes allow only null/omitted rounds. Input byte limits are also checked at runtime. Every tool advertises an output schema; direct tools describe both the success envelope and structured errors for strict SDKs.

Omitting `max_usd` selects verified free members only. Explicit paid members, an unknown
price or a paid required/fallback judge refuse before provider dispatch. The adapter
compares the core all-attempt upper bound against the ceiling; this can conservatively
refuse a run whose expected cost is smaller. Reduce rounds or members, select free models,
or retry with a deliberately chosen larger ceiling. The daily cap always applies.
Unresolved `~` model aliases are refused before opening the room: discovering their
identity requires a generation probe with an unquoted cost. Run `squad catalog`,
set the named model variables to explicit catalog IDs and restart MCP. The refusal
includes the selector count and the exact variable names, with configuration steps
and the next `squad_roster` call. This applies even when `max_usd` is supplied,
because the unknown alias price cannot safely be bounded by the preview.
Startup model pings are disabled for MCP room opens, so roster inspection and checking
admission do not themselves make a paid reachability call. Run `squad doctor --online`
in a terminal for explicit model health checks. Legacy ask/start calls retain their
existing threshold policy.

Results include a short `summary`, `status`, ranked `findings`, `placements`, `revised_plan` or
`champion_answer` in full, `cost` (known ledger charges, calls and unresolved calls),
`worst_case_usd`, `warnings`, and an absolute `report_path`. Detailed mode-native evidence
is included in `report` where applicable. Reports save under `squad-mcp-reports` in the
server working directory; pass `report_path` as the next tool's `path`.
Terminal and refusal results contain a labelled `options` list with a selected first
option, concrete next calls and an exit action. A refusal sets `isError` with structured
`code`, `message`, `fix` and `options` (quota errors use wait/cancel actions). No provider credential is returned.

File inputs normally stay under the server's working directory. If the client starts
Squad in `/`, your home directory, or Squad's data directory, that directory grants no
implicit file access. Set `squad mcp --allow-path /path/to/project` to authorize a project
root explicitly; the flag can repeat. You can also supply literal `subject` text.

Both the supplied path and its resolved symlink target must stay inside an authorized
root. Paths containing `..`, dot-directories (including `.ssh`, `.aws`, `.gnupg`,
`.config` and `.git`), and credential files are refused. Blocked names include `id_*`,
`credentials`, `.netrc`, `.npmrc`, `.pypirc`, `.env*`, and files ending in `.pem`, `.key`,
`.p12`, `.pfx` or `.env`. Squad's own data directory stays blocked even with
`--allow-path`. Only nonempty regular UTF-8 text files up to 1 MiB are accepted;
binary content and special files such as pipes are refused. Normal room context limits
still apply. Before text enters a prompt, Squad removes the configured provider API key
and its bearer header using the same credential redaction as provider error bodies.
This does not detect every possible secret: review the material you choose to share.
`subject` is always text and cannot trigger the core's saved-file shortcut.

Suggested next calls never carry `max_usd`, including retries and successful reviews.
A paid follow-up needs a newly chosen `max_usd`; its description explains the spend.
The server checks the complete cost bound across every round and repair attempt before
starting a call. A ceiling that fits one round can still refuse a longer contest.
Failed and partial results label their findings accordingly and include the terminal
reason in the structured result and the saved report.

### Progress, cancellation and tasks

The lockfile pins **rmcp 3.11.0**. Its installed source includes server `TaskManager`,
`tasks/get`, `tasks/update` and `tasks/cancel`, so Squad advertises and supports the
`io.modelcontextprotocol/tasks` extension. A client declaring that extension in the individual call
`_meta["io.modelcontextprotocol/clientCapabilities"]` receives a task for these
five tools, polls `tasks/get`, and gets the completed tool result in the terminal
task payload. Initialization support alone does not opt ordinary calls into tasks.
Other calls block until a result is ready. Blocking calls stop on transport loss,
and shutdown waits for direct-contest cleanup before closing the room.
Task handles/results live in memory and do not survive server restart; room execution
and billing remain durable. Each HTTP session owns its tasks, even when two clients
share a bearer token. Another session cannot read, update or cancel those handles.
Each session retains at most 64 tasks, permits at most 16 running tasks, and removes
finished results only after at least 300 seconds from completion. Capacity refuses new tasks before starting work rather than evicting retained results. Retention uses monotonic time and is swept on access/admission; an idle session has the same count limit. Within the live owner/session, expired IDs return JSON-RPC -32602 with `error.data.code=TASK_EXPIRED`; unknown or foreign IDs return the same RPC code with `TASK_NOT_FOUND`. Expiry tombstones are bounded: after 4096 issued task IDs, new work is refused until a new legacy session or an operator restart after active work ends. Save answers before restarting.
The task runtime has a 30-minute lifetime limit. A timer cancels the review and its provider-work token even if the client never polls; SDK expiry or a dropped task also cancels the worker. Keep the server running until
completion or cancellation. The older durable room/run tools share the configured room
and its history; task isolation does not make those room tools private to a client.

Include `"_meta":{"progressToken":"review-1"}` in `tools/call` parameters.
Notifications describe stage start and finish, member completion, and provider
rate-limit waits with seconds from the core status notices. For example:

```json
{"method":"notifications/progress","params":{"progressToken":"review-1","progress":1,"message":"Stage started: Attack 1 of 2. Cancel with notifications/cancelled or tasks/cancel."}}
{"method":"notifications/progress","params":{"progressToken":"review-1","progress":2,"message":"Member answered: member0"}}
```

For Nancy, `rounds: 2` produces Attack 1 of 2 and Attack 2 of 2, one Revision stage, then the two attacks after revision with the same bounded numbering. Internal stage ordinals are never presented as additional rounds. The numeric MCP `progress` field counts notifications, not rounds.

Send `notifications/cancelled` with the request ID, or `tasks/cancel` with the task ID.
Cancellation stops the specific core contest and releases unstarted reservations;
already started provider calls may retain unknown-charge holds until reconciliation.
A dropped request does not abort the cleanup worker.

### HTTP defaults and transport policy

`squad --mcp-http 127.0.0.1:8790` starts the same Streamable HTTP service as
`squad mcp --http 127.0.0.1:8790`. If neither `--token-file` nor OAuth settings are
provided, Squad generates `mcp-http.token` in its session directory with mode 0600,
prints the private token-file path without the token and reuses the file thereafter. Explicit
`--token-file` continues to enforce private permissions and reject symlinks.
Non-loopback binds require `mcp --allow-remote`, an HTTPS public endpoint, and
authentication. Loopback remains the default binding policy.

stdio and Streamable HTTP are official MCP transports. WebSocket is not an official
transport and SEP-1288 is dormant; Squad will follow the spec and does not add a custom
WebSocket transport. See the [research and primary sources](plans/v0.8.0-mcp-research.md).

## Room tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `squad_roster` | `{}` | Configured roster to use when selecting entrants. |
| `squad_ask` | `prompt`, optional `participants`, `request_id`, `max_usd`, and `confirm` | Ask chosen members (at least one), or all members. No judging or elimination. Returns a durable `runId`. |
| `squad_tournament_start` | Required `prompt`; optional `participants`, `request_id`, `confirm`, `jury`, and `entry_tokens` | Starts or prepares a tournament. Returns `runId`, `contestId`, status and cost estimates. |
| `squad_contest_confirm` | `run_id`, `confirm` | Approves (`true`, requires `--allow-self-confirm`) or declines (`false`) a pending estimate. |
| `squad_contest_status` | `run_id` | Current status, phase, work, and usage. |
| `squad_contest_result` | `run_id` | Each chosen member’s reply, status and error for an ordinary question; champion, winning plan, rankings, placements, and Markdown for a tournament. |
| `squad_contest_cancel` | `run_id` | Cancels the specified run. Provider requests already started can still incur charges. |
| `squad_contests_list` | `history_seq` optional nonnegative integer | List runs, or read bounded committed-event pages after a construction-limit marker; follow `next_call` until `done`. |
| `squad_result_read` | `result_id` required string; `offset` optional integer, default 0 | Read up to 4096 UTF-8 bytes from an oversized answer snapshot; no generation. |

1. Start with a brief and optionally a list of roster nicknames. Omit `participants` to use the full roster. Supply a client-generated UUID as `request_id` and reuse it with the same arguments, including `confirm`, if the start response is lost. Conflicting retries return `IDEMPOTENCY_CONFLICT`. Repeating the same confirmation decision is safe after reconnecting or restarting the server.
2. If the response status is `pending_confirmation`, show expected `estimatedUsd`, `reservedUsd`, and separately labelled `worstCaseUsd` to the operator. With `--allow-self-confirm` enabled, send `squad_contest_confirm` with the returned `runId` as `run_id` and the operator's decision as `confirm`. Start with `confirm: true` only when the operator has already authorized the spend. Squad still applies the daily cap.
3. When status is `running`, poll `squad_contest_status` every few seconds. The room advances the run while the server stays running. Stop polling at `complete`, `cancelled`, `expired`, or `failed`. For `complete`, call `squad_contest_result` with the same `run_id`.

Status reports work and provider attempts from durable rows, including in-flight calls with unresolved charges. `usage.costUsd` is the known ledger charge; `usage.unknownCalls` counts attempts whose charge is still unresolved. For tournaments, `reservedUsd` retains the **initial** reservation; `worstCaseUsd` is the separate all-attempt upper bound. The remaining room hold is in `squad_roster.dailySpend.reservedUsd`. For ordinary questions, `reservedUsd` is the current hold for that question, initially zero: normal reply dispatch reserves the complete cost of each permitted attempt before calling a provider. An expired confirmation is released durably, so another tournament can start in the same server process.

## Ask the room

```json
{
  "name": "squad_ask",
  "arguments": {
    "prompt": "What are the tradeoffs of this database design?",
    "participants": ["claude", "openai"],
    "request_id": "019a0000-0000-7000-8000-000000000004"
  }
}
```

Omit `participants` for everyone. The prompt is literal text, including `@` and
`$` characters. This creates one ordinary reply per member and no judge calls.
Use the same `squad_contest_confirm`, `squad_contest_status`,
`squad_contest_result`, `squad_contest_cancel`, and `squad_contests_list` tools as
for tournaments. Results include `replies: [{member, status, reply, error}]`;
failed or cancelled members retain a row with a nullable reply. Known charges,
unknown calls, and work counts remain visible. Cancelling fences only this
question’s work and keeps charges for calls already started. Previews, request
receipts, replies and cancellation survive server restart. Clearing the room
removes question history while preserving billing.

For ordinary questions, `max_usd` is an optional hard ceiling for the entire
run, including retries. Squad rounds the ceiling down to whole microdollars.
The daily limit also applies. Above-threshold questions return
`status: "pending_confirmation"`, the exact `quote`, its expiry in `review`,
and the next call. The review itself sends no generation requests.
When the operator enables `--allow-self-confirm`, `confirm: true` accepts
that question's exact quote once. Otherwise the threshold still applies.
If the review expires or changes, request a fresh quote. The run reports
`approvedQuote` after explicit approval and `charge` for recorded usage.

The shared ask/start fields are shown below. `squad_tournament_start` additionally accepts `entry_tokens` (256–8192) and `jury` (`judge` or `peers`); `squad_ask` rejects those fields:

```json
{
  "type": "object",
  "required": ["prompt"],
  "additionalProperties": false,
  "properties": {
    "prompt": {"type": "string"},
    "participants": {"type": ["array", "null"], "items": {"type": "string"}},
    "request_id": {"type": ["string", "null"]},
    "confirm": {"type": "boolean", "default": false}
  }
}
```

Shared confirmation accepts `{run_id: string, confirm: boolean}`; status,
result and cancellation accept `{run_id: string}`; list and roster accept `{}`.
All object schemas reject unknown fields. Omitted optional fields are accepted.
Argument decoding errors (wrong types, missing required fields, unknown fields)
and unknown tool names on legacy tools use SDK JSON-RPC errors. Backend/runtime
errors use structured tool errors with `isError: true`, `code`, `message`, `fix`,
and usually `recovery`. Direct review argument/runtime errors include `options`.

Member-selection refusals count distinct configured members and retain `INVALID_COMMAND` with `isError: true`. Their text reports the actual distinct configured count. Their numbered choices recommend editing the selection and requesting a fresh preview, offer roster inspection, and allow stopping before work starts.

Catalog connection failures keep the machine-readable `MODEL_CATALOG_UNAVAILABLE` code and `isError: true`. The message starts “Could not reach OpenRouter to load the model list.” and offers `squad doctor --online` (recommended), `squad setup`, or disconnecting. Provider diagnostics and the internal `MODEL_RESOLUTION_FAILED` text are withheld.

After a review has run, report export/directory/open/write failures retain their existing error code (`UNAVAILABLE` for filesystem failures) and `isError: true`. The message starts “The review ran, but its report was not saved.” The error includes the retained `runId`, recorded `cost` (including unknown-call counts), and choices to recover/export that run (recommended), repair the folder and retry only the save, or finish. Export commands require the same data-directory/session settings as the server and use a fresh destination rather than overwriting a partial file. They do not start provider work; existing charges remain recorded. No retry-review call is offered for a save failure.

HTTP connection refusals preserve status 401 for Squad server sign-in, 403 for Host or Origin rejection, and 400 for query strings. Their JSON bodies add `isError: true`, a numeric `code` matching the HTTP status, a plain cause and labelled repair/help/disconnect choices. The 401 response retains `WWW-Authenticate` and `Cache-Control: no-store`. Squad server access tokens are distinct from the OpenRouter provider key; send sign-in through Authorization, never the URL. Connection help is available through `squad mcp --help` and this document.
Quota refusals instead expose the wait/cancel `options` described below. There
are no MCP resources, resource templates, or prompts; `tasks/get`, `tasks/update`,
and `tasks/cancel` are protocol methods rather than tools.

## Cost forecasts and hard reservations

The old tournament preview priced every entrant slot as the most expensive
member, counted every input byte as a token, used full output/reasoning ceilings,
and reserved every repair attempt and replay up front. Rounds already shrank
correctly: four entrants make nine answers and three judge calls; seven entrants
make 27 answers and six judge calls.

`estimatedUsd` now forecasts a normal first pass across the actual roster.
Before scores exist, each member has equal survival probability. Cold input
forecasts use four bytes per token; cold output forecasts use one quarter of the
visible and supported reasoning allowance. Up to 32 completed tournament first attempts
for the same model and work kind in this session calibrate input/output tokens,
with three cold prior observations. Observed tokens are repriced at the current
catalog; request/search fees are included. This is a forecast, not a spending
promise. The offline fixture reports deliberately tiny synthetic usage, so its
absolute forecast-to-charge ratio does not predict real provider accuracy.

The initial tournament reservation is the smaller of the all-attempt upper bound
and the larger of 150% of expected cost or the largest frozen single-attempt
share, rounded up to a micro-dollar. Before **every** provider start, the ledger
assigns a reservation covering the assembled input and the complete allowed
output/reasoning, including fixed fees. If the pool needs more funds, it grows in
the same transaction as provider start. The current daily cap applies to spent
money plus all outstanding reservations across the room. A refusal rolls back
the top-up before any provider call. Retries and replays face the same gate.
A run may therefore stop at the cap rather than being refused solely because
its hypothetical all-retry worst case would not fit. Unknown started calls keep
their holds across cancellation, restart, day rollover and room clear.

`DAILY_MAX_REACHED` previews name the expected cost, proposed reservation, daily
limit, and remedies: use fewer/cheaper members, shorten the prompt/history, wait
until tomorrow, or change `SQUAD_DAILY_MAX_USD`. Confirmation cannot bypass it.

## Fresh sessions and resumed results

With a configured key and roster, `squad --data-dir /new/path mcp` selects or
creates a session itself. No TUI visit is required. Discovery remains available
without credentials; actual operations return structured configuration errors
with a remedy. Use `squad --data-dir /same/path --resume` after stopping MCP to
release the room lock. Finished tournament answers and judge critiques are
available through **F7 details**; **PageUp/PageDown** scroll the transcript and
**End** returns to live. `/export tournament` saves the latest full evidence;
`/export tournament <contestId>` selects an exact run. These resume paths apply
to CLI/TUI and MCP tournaments alike.

## Example brief for a Supabase tournament

Use this as the `prompt` for `squad_tournament_start`. Leave `confirm` unset so the configured threshold governs approval.

> We entered a contest to build something unique and interesting that could spread widely through organic sharing, using Supabase. Propose the strongest product idea and explain its distinctive user experience, target audience, sharing loop and practical use of Supabase. Make a comprehensive build plan with an overview brief, milestones, phases and concrete line items. Include dependencies, owner roles, effort estimates, rollout and distribution experiments, and measurable success criteria. Define what done looks like for every phase and for the finished product: working demo, database migrations, authentication and row-level-security tests, relevant Supabase features, deployment, monitoring and acceptance evidence. Separate the MVP from later scope and explain how adoption and sharing will be measured.

Review the completed response's `winnerPlan` and rankings. The brief asks the entrants to draft a plan for review.

`send` and `mcp` require an existing session. On a fresh install, run `squad` once first; use `-r <session-id>` to select it explicitly.

### Tournament peer jury

`squad_tournament_start` accepts optional `jury`: `"judge"` (default) or
`"peers"`. Unknown values return `INVALID_COMMAND` with the allowed values.
For example: `{"prompt":"Design a bridge","jury":"peers"}`.
Every original entrant votes each round, including eliminated models, on blind
entries excluding its own. Mean scoring becomes median with fewer than five
actual voters. Per-entry quorum failure invokes a clearly labelled judge
fallback. Ties use median, last-place vote count, then the judge; unavailable
judges use previous score and roster order. `squad_contest_result` includes the
full ballot table and critiques in its Markdown export. Peer preflights include
jury and voting call counts and reserve all paid voting work before approval.

Structured peer round evidence lives in `rankings[].peer`: `scores` contains the
fractional scores and ballot counts, `ballots` contains voter mappings, critiques
and failures, and `rule` identifies the decision. The legacy integer
`ranking[].score` remains null for peer rankings; read the fractional value from
`peer.scores`. `juryRule` identifies the final deciding rule beside the champion.
Previews expose `jury`, planned `votingCalls`, and `modelCalls` including possible
judge calls.

### Startup checks and available members

MCP disables implicit startup pings; opening a room does not authorize paid health
checks. When readiness results are available, a failed member does
not block unrelated tools or requests that have enough available participants.
A rate-limited ping remains disclosed and does not remove that model. Explicitly
naming an unavailable member, needing an unavailable judge, or asking for a mode
with too few available entrants still fails.

Legacy room/run responses can include `modelChecks` and `droppedMembers`, with model
names and reasons. Omitted `participants` means the available roster for this
open. Legacy ask/start cost confirmation uses the calibrated forecast, not the
worst-case bound; a legacy tournament can stop at the enforced daily cap before
finishing. Direct review tools instead require their complete bound to fit
`max_usd` before dispatch. See
[cost confirmation](costs.md#what-confirmation-means-in-v070).

Private OAuth issuers may supply a PEM CA certificate bundle through `SSL_CERT_FILE`. This adds the explicit root to the discovery/JWKS client while preserving HTTPS verification and existing roots; it does not modify the machine trust store.

MCP does not run generation probes at startup, even with `SQUAD_PING=on`. It does not publish probe-derived non-null presence error codes. Missing configured models are request refusals before room seats are constructed.

### Daily free-request allowance

When retained legacy work is queued behind the daily free-request limit, replies include
`freeQuota` with `code: "FREE_QUOTA_EXHAUSTED"`, `reset_at` (UTC RFC 3339),
`paid_continuation: false`, `fix`, `options`, and `next_call` (the status call for
that run). Status becomes `blocked_by_free_quota` when no work is running;
partially running work keeps `running` and still exposes the barrier. Wait until
`reset_at` and use `next_call`, or cancel with `squad_contest_cancel`.

Direct reviews refuse admission with this structured tool error if already blocked.
If the barrier appears during a review, completed work stays saved and unstarted
work for that review is cancelled before the error returns. Retry after reset with
fresh spending authorization; it starts a new review. No MCP tool authorizes paid
quota continuation. Core requires an operator to review and approve a separate
saved-contest quote; neither `max_usd` nor `--allow-self-confirm` bypasses that rule.

### Bounded answers and chunk retrieval

Every serialized tool result is limited to **128 KiB**, including both text and
structured representations. Oversized results (including run history) return
`code: "RESPONSE_TRUNCATED"`, `message`, `truncated: true`, an opaque `result_id`,
`total_bytes`, `expires_in_seconds: 300`, `encoding: "utf-8-json"`, `recovery`, and
`next_call`. An oversized error retains `isError: true`. The immutable complete
answer is scrubbed before being retained in a private temporary file. Snapshots
are private to the legacy protocol session or modern authenticated caller that created them; another identity gets
the same `RESULT_EXPIRED` response as an unknown ID, even with the same bearer token.
A legacy reconnect that creates a new protocol session loses access to old snapshots. Modern sessionless HTTP requests retain access under the configured authenticated owner, including token refresh; an endpoint admits one configured owner subject or bearer credential.

Call `squad_result_read` with `{ "result_id": "<returned id>", "offset": 0 }`.
`result_id` is required (string); `offset` is an optional nonnegative integer,
default 0. Unknown fields are rejected. Each result returns at most 4096 UTF-8
bytes in `data`, plus `result_id`, `offset`, `total_bytes`, `next_offset`, `done`,
`encoding`, and `next_call` (null when done). Follow `next_offset`; concatenate
`data` strings without separators, then parse the complete original JSON
`CallToolResult` (including `structuredContent` and `isError`). Reading never
starts generation or incurs provider charges. Invalid offsets return
`INVALID_COMMAND`; storage failures return `UNAVAILABLE`.

Issued snapshots remain available for at least 300 seconds after creation while the server runs. Capacity never evicts an unexpired snapshot; new snapshot delivery is refused when its count/byte budget is full. The legacy unavailable-delivery code `RESULT_EXPIRED` is retained, with a machine-readable `reason`: `RESULT_EXPIRED` for a known expired snapshot in this owner/session, or `RESULT_NOT_FOUND` for unknown/foreign IDs. Issued-ID tombstones are capped at 8192 per server lifetime; further oversized delivery is refused with saved-report/durable-run recovery guidance. Snapshots do not survive restart. Save answers and all chunks promptly.
A report larger than the 1 MiB input limit cannot be chained whole: fetch it,
select or shorten the relevant material, then submit that material explicitly.

### Preserve direct review results

Full direct review results **cannot be fetched through MCP after task expiry or server restart**. Every completed direct answer includes
`result_recovery: {durable_mcp: false, task_retention_seconds: 300, report_path,
instructions}`. Save the complete answer (and every continuation chunk) in the
caller before that happens. `report_path` points to a saved Markdown report under
`squad-mcp-reports` in the server working directory. An operator with separate
filesystem access can recover that report; an MCP-only client has no report-read
tool and needs its own saved copy. The report is not the full structured answer.

History construction is bounded before projection. Above 4 MiB of encoded durable history, `squad_contests_list` and legacy result reads return `HISTORY_PAGED` with `truncated=true` and a `next_call` to `squad_contests_list(history_seq=0)`. Follow `next_call` to read bounded `events` pages (at most 64 events and 4 MiB encoded source bytes); `done=true` ends the history. Pages may themselves use the ordinary snapshot/chunk mechanism. Every page is scrubbed before its chunk representations are built. `history_seq` is an optional nonnegative integer and defaults to ordinary summaries when omitted. A single stored event exceeding the construction budget returns `UNAVAILABLE` with operator filesystem-export guidance. Reading never starts generation. These are pages of immutable committed events; new events may appear during traversal.

Snapshots are streamed to temporary files, with a 16 MiB individual and total retained byte budget and a 64-snapshot count limit. Unexpired snapshots are reserved and new delivery is refused when full; an answer exceeding the individual budget is refused with recovery guidance. HTTP frame buffers retain at most 128 KiB before returning a bounded error or suppressing an oversized notification.

`report_path` and chaining suggestions use paths relative to the server working folder. Resolve them against that folder, and pass them back unchanged for chaining. Outbound strings and object names mask common provider-key shapes, bearer tokens and JWTs even without a valid provider configuration. Home-directory prefixes are abbreviated to `~/`; this does not make arbitrary prose a guaranteed secret detector.

Task IDs and oversized-answer snapshot IDs are temporary delivery handles, not
durable review IDs. Ordinary question/tournament run IDs remain fetchable with
`squad_contest_result`. Direct tournament events also allow a legacy tournament
projection using the contest UUID from its report filename; this does not restore
the original direct envelope. Other direct modes have no such MCP projection.
Retrying a direct review generates new work and may incur new charges; it is not
a read operation and requires fresh spending authorization.

### Wire contract details

There are 14 registered tools. The five direct reviews accept exactly one of
`subject` or `path` (nullable strings), optional nullable `focus` (string),
`members` (string array; runtime alias `entrants`), `max_usd` (nonnegative number),
and `rounds` (integer). Nancy defaults to 3 rounds and accepts 1–5; Grill defaults
to 3 and accepts 1–10. Those defaults apply at runtime, not as schema defaults.
Other direct modes accept only null/omitted `rounds`. All require at least three
distinct configured members except Grill, which requires two.

For ask/start, only `prompt` (string) is required. `participants` is a nullable
string array (omitted: roster), `request_id` a nullable UUID string, and `confirm`
a boolean with advertised default false. Tournament start additionally accepts
nullable `jury` (string, runtime default `judge`, or `peers`) and `entry_tokens`
(integer). Its advertised integer minimum is 0 with no maximum; runtime accepts
256–8192. Confirmation requires both `run_id` (UUID string) and `confirm`
(boolean, no default). Status/result/cancel require only `run_id`. Roster/history
accept empty objects. Unknown fields are rejected on every tool.

Roster returns `room`, `participants`, `freeModelsNotice`, `models`, `dailySpend`,
and `trophies`. Legacy successful answers also include `droppedMembers` and
`modelChecks`. Question answers include `runId`, `kind: "question"`, `status`,
`participants`, estimates/reservations, `expiresAt`, `reservationPolicy`, `work`,
`usage`, `replies`, and `errors`. Full replies appear on start, confirm, status,
cancel, result and history. Question `usage` has `calls`, `costUsd`, `unknownCalls`;
tournament/direct usage also has `inputTokens` and `outputTokens`. `work` has
`queued`, `running`, `completed`, `failed`, and `cancelled`. Tournament summaries
also include `contestId`, `phase`, `round`, `replay`; peer summaries add `jury`,
`votingCalls`, `modelCalls`. Their `errors` are code strings. Tournament results
add nullable `champion`, `winnerPlan`, `placements`, `rankings`, full `markdown`,
and optional `juryRule`. In-progress result reads return `NOT_READY`.

Legacy statuses are `pending_confirmation`, `running`, `complete`, `failed`,
`expired`, `cancelled`, plus the quota-blocked delivery state described above.
Direct statuses are `COMPLETE`, `PARTIAL`, `FAILED`, `STOPPED`; their extensible
success envelope includes `summary`, `findings`, `placements`, `revised_plan`,
`champion_answer`, `warnings`, `terminal_reason`, `cost`, `max_usd`,
`worst_case_usd`, `options`, `report_path`, and `result_recovery`, plus each mode's
native evidence. `max_usd` is 0 when omitted. `DAILY_MAX_REACHED` can mean either
the direct call ceiling or daily admission cap; `COST_UNKNOWN` refuses unpriceable
work even with a ceiling. `CONFIG_INVALID` covers missing keys or unresolved
aliases; `INVALID_COMMAND` covers disabled self-confirmation. Large answers use
the truncation envelope instead of their usual success/error shape.

The 128 KiB outbound limit also covers complete JSON-RPC messages, including
SDK-generated argument errors, response IDs, task wrappers and progress metadata.
HTTP SSE applies the limit to each framed message, not to an indefinite stream
of separate messages. Answers may use chunk delivery earlier to reserve envelope
and framing space. Responses with oversized protocol metadata receive a bounded
`WIRE_MESSAGE_TOO_LARGE` diagnostic (JSON-RPC code -32600 for responses); an
oversized response ID is omitted rather than echoed. Oversized notifications are
suppressed. Oversized SDK argument diagnostics remain structured tool errors with
`isError: true` and `code: "WIRE_MESSAGE_TOO_LARGE"`. No provider credential is
returned, including in SDK errors or protocol metadata. Ordinary question and
tournament history remains shared within the selected room; temporary answer
snapshots and task handles belong to their creating legacy protocol session or modern authenticated owner.

Caller-supplied `entry_tokens` (256–8192) and `history_seq` (nonnegative) are validated before opening a room or requesting the model catalog. Catalog and connection refusals explicitly state that this request started no review/generation or generation charges; already accepted work may still run.

A background tool refusal has task status `failed`. Its `error.data.result` retains the structured tool error, including `isError`, code and recovery choices. Successful work has task status `completed`. Presence `errorCode` is omitted by the headless MCP seat contract; unavailable configured models are refused before seat construction.
