# 📚 Squad MCP server

The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger.

Only five modes have their own MCP tool: Negative Nancy, Blow it up, Tournament, Grill and Forge. All 19 modes are reachable through `squad send`.

Start with the [pasteable Claude Code, Codex CLI, Cursor and generic client configurations](mcp-clients.md). The [conformance matrix](reports/mcp-conformance/README.md) records the offline client versions, fixes and verification limits; [fixture examples](mcp-fixture-examples.md) show real synthetic outputs.

`squad mcp` gives a coding agent direct contest review tools, ordinary questions and a durable tournament workflow in one persistent Squad room. The server uses the room's existing roster, judge, OpenRouter credentials, and daily budget. Clients can initialize and discover tools before the room opens or makes provider requests.

For the legacy ask/start workflow, MCP clients cannot approve pending estimates by default: `confirm: true` on start or confirmation returns a fixed error. A human must confirm pending estimates in the TUI (stop the MCP server first to release the room lock), or restart `squad mcp` with `--allow-self-confirm`. This flag lets the calling model approve its own paid runs without human intervention; enable it only if that risk is acceptable. Legacy ask compares expected cost with `SQUAD_CONFIRM_USD` (default **$2**). Legacy Tournament compares worst-case cost with `SQUAD_DEBATE_CONFIRM_USD` (also **$2**). Above the respective threshold, approval is required. Declines remain available. `SQUAD_DAILY_MAX_USD` (default **$150 per local day per session**) always applies, including with `--allow-self-confirm` and `send --yes`. The legacy start/ask interfaces have no per-run hard cap; the five review tools below require an explicit cap for paid work. Every start result includes `estimatedUsd` and `reservedUsd`, including automatic starts. The estimate is a forecast; the reservation is a conservative allowance for admission, not a separately configurable run limit.

## 📚 Local clients over stdio

Use absolute paths for the binary, env file, and room directory so the client can launch Squad from any working directory. The env file holds `OPENROUTER_API_KEY` and any roster or budget overrides. Keep the file private. See [Squad's environment variables](../crates/squad-cli/src/env-help.md).

🔐 **Choose how to supply the key:**

1. **Recommended — masked setup:** `squad setup` keeps typed key text off the command line.
2. **Hidden prompt — one launch:** use the [no-echo Bash recipe](getting-started.md#-keep-your-key-out-of-shell-history) for an environment-only key.
3. **Private settings file — client subprocesses:** run `squad setup --env-file /absolute/private/squad.conf`, then pass that path with `--env-file`; setup saves it with owner-only permissions. Never put the key in the client registration command or print the file.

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

## 📚 Streamable HTTP and the OpenAI Responses API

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

## 📚 Remote ChatGPT connection over OAuth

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

## 📚 Contest review tools

Prefer these fronts for coding-agent review loops. They use core preflight, reservations,
runner, context limits, reports and the daily ledger. Every run previews before dispatch.
`max_usd` authorizes this particular bounded call without `--allow-self-confirm`;
that flag governs only the older start/confirm workflow below. `max_usd` limits the quoted reservation and admitted work; it is not a guarantee about a provider’s final invoice.

| Tool | Behavior | Rounds |
| --- | --- | --- |
| `squad_negative_nancy` | Attack, full author revision, attack again | 3 per half by default; 1–5 |
| `squad_blow_it_up` | Attack, challenge, judge, ranked surviving findings | Engine-defined steps |
| `squad_tournament` | Peer-voted elimination; configured judge fallback | Computed from entrant count |
| `squad_grill` | First member leads supplied plan; others cross-examine and leader rebuilds | 3 by default; 1–10 |
| `squad_forge` | Supplied plan becomes the design brief for drafts, critiques and fusion | Engine-defined steps |

Historical Negative Nancy JSON input capture (exactly one material field is required in the advertised
schema and at runtime; extra fields are rejected; the runtime also accepts `entrants` as a legacy alias
for `members`, though clients should use the advertised `members` field):

<details>
<summary>📐 Historical Negative Nancy input schema</summary>

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Negative Nancy attack rounds per half or Grill rounds: default 3, 1 to 5. Omit for other modes; tournament rounds follow entrant count.",
      "maximum": 5,
      "minimum": 1,
      "type": [
        "integer",
        "null"
      ]
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

</details>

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
for credential and endpoint checks; it never generates model pings. Use `/ping` in
a room for model reachability checks. Legacy ask/start calls retain their
existing threshold policy.

Results include a short `summary`, `status`, ranked `findings`, `placements`, `revised_plan` or
`champion_answer` in full, `cost` (known ledger charges, calls and unresolved calls),
`worst_case_usd`, `warnings`, and an absolute `report_path`. Detailed mode-native evidence
is included in `report` where applicable. Reports save under `squad-mcp-reports` in the
server working directory; pass `report_path` as the next tool's `path`.
Terminal and refusal results contain a labelled `options` list with a selected first
option, concrete next calls and an exit action. A refusal sets `isError` with structured
`code`, `message`, `fix` and `options`. No provider credential is returned.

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

### 📚 Progress, cancellation and tasks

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
finished results after five minutes or sooner when space is needed. Retention is swept
when tasks are created or accessed; an idle session still has the same count limit.
The task runtime has a 30-minute lifetime limit. Keep the server running until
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

### 📚 HTTP defaults and transport policy

`squad --mcp-http 127.0.0.1:8790` starts the same Streamable HTTP service as
`squad mcp --http 127.0.0.1:8790`. If neither `--token-file` nor OAuth settings are
provided and valid room configuration is available, Squad generates `mcp-http.token` in its session directory with mode 0600,
prints the private token-file path without the token and reuses the file thereafter. Without valid configuration, supply a token file or configure OAuth. Explicit
`--token-file` continues to enforce private permissions and reject symlinks.
Non-loopback binds require `mcp --allow-remote`, an HTTPS public endpoint, and
authentication. Loopback remains the default binding policy.

Squad implements stdio and Streamable HTTP, with no WebSocket server transport. The [dated transport research](plans/v0.8.0-mcp-research.md) records the earlier external-spec status; consult the current MCP specification for transport developments outside Squad.

## 📚 Room tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `squad_roster` | `{}` | Configured roster to use when selecting entrants. |
| `squad_ask` | `prompt`, optional `participants`, `request_id`, and `confirm` | Ask chosen members (at least one), or all members. No judging or elimination. Returns a durable `runId`. |
| `squad_tournament_start` | `prompt`, optional `participants`, `request_id`, `confirm`, `jury`, and `entry_tokens` | Starts or prepares a tournament. Returns `runId`, `contestId`, status and cost estimates. |
| `squad_contest_confirm` | `run_id`, `confirm` | Approves (`true`, requires `--allow-self-confirm`) or declines (`false`) a pending estimate. |
| `squad_contest_status` | `run_id` | Current status, phase, work, and usage. |
| `squad_contest_result` | `run_id` | Each chosen member’s reply, status and error for an ordinary question; champion, winning plan, rankings, placements, and Markdown for a tournament. |
| `squad_contest_cancel` | `run_id` | Cancels the specified run. Provider requests already started can still incur charges. |
| `squad_contests_list` | `{}` | Run summaries in this room. |

1. 🔹 Start with a brief and optionally a list of roster nicknames. In the Tournament release candidate, omit `participants` to select the first four available members, pass `["@all"]` for everyone, or provide at least two distinct member nicknames. Supply a client-generated UUID as `request_id` and reuse it with the same arguments, including `confirm`, if the start response is lost. Conflicting retries return `IDEMPOTENCY_CONFLICT`. Repeating the same confirmation decision is safe after reconnecting or restarting the server.
2. 🔹 If the response status is `pending_confirmation`, show expected `estimatedUsd`, `reservedUsd`, and separately labelled `worstCaseUsd` to the operator. With `--allow-self-confirm` enabled, send `squad_contest_confirm` with the returned `runId` as `run_id` and the operator's decision as `confirm`. Start with `confirm: true` only when the operator has already authorized the spend. Squad still applies the daily cap.
3. 🔹 When status is `running`, poll `squad_contest_status` every few seconds. The room advances the run while the server stays running. Stop polling at `complete`, `cancelled`, `expired`, or `failed`. For `complete`, call `squad_contest_result` with the same `run_id`.

Status reports work and provider attempts from durable rows, including in-flight calls with unresolved charges. `usage.costUsd` is the known ledger charge; `usage.unknownCalls` counts attempts whose charge is still unresolved. For tournaments, `reservedUsd` retains the **initial** reservation; `worstCaseUsd` is the separate all-attempt upper bound. The remaining room hold is in `squad_roster.dailySpend.reservedUsd`. For ordinary questions, `reservedUsd` is the current hold for that question, initially zero: normal reply dispatch reserves the complete cost of each permitted attempt before calling a provider. An expired confirmation is released durably, so another tournament can start in the same server process.

## 📚 Ask the room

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

The normal confirmation threshold applies. MCP approval requires
`--allow-self-confirm`; enable it only when the operator authorizes the client
to approve paid work. Question previews are approved through MCP, while their
started replies appear in the ordinary room transcript. The review tools below add direct contest calls; modes with distinct human-input contracts retain their terminal interfaces.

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
All input object schemas reject unknown fields. Omitted optional fields are accepted.
Malformed UUIDs, unknown members, conflicts, unavailable pricing, and budget
refusals use the existing structured `{code, message, fix}` error shape.

## 📚 Cost forecasts and hard reservations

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

## 📚 Fresh sessions and resumed results

With a configured key and roster, `squad --data-dir /new/path mcp` selects or
creates a session itself. No TUI visit is required. Discovery remains available
without credentials; actual operations return structured configuration errors
with a remedy. Use `squad --data-dir /same/path --resume` after stopping MCP to
release the room lock. Finished tournament answers and judge critiques are
available through **F7 details**; **PageUp/PageDown** scroll the transcript and
**End** returns to live. `/export tournament` saves the latest full evidence;
`/export tournament <contestId>` selects an exact run. These resume paths apply
to CLI/TUI and MCP tournaments alike.

## 📚 Example brief for a Supabase tournament

Use this as the `prompt` for `squad_tournament_start`. Leave `confirm` unset so the configured threshold governs approval.

> We entered a contest to build something unique and interesting that could spread widely through organic sharing, using Supabase. Propose the strongest product idea and explain its distinctive user experience, target audience, sharing loop and practical use of Supabase. Make a comprehensive build plan with an overview brief, milestones, phases and concrete line items. Include dependencies, owner roles, effort estimates, rollout and distribution experiments, and measurable success criteria. Define what done looks like for every phase and for the finished product: working demo, database migrations, authentication and row-level-security tests, relevant Supabase features, deployment, monitoring and acceptance evidence. Separate the MVP from later scope and explain how adoption and sharing will be measured.

Review the completed response's `winnerPlan` and rankings. The brief asks the entrants to draft a plan for review.

`send` and `mcp` require an existing session. On a fresh install, run `squad` once first; use `-r <session-id>` to select it explicitly.

### 📚 Tournament peer jury

On the Tournament release candidate, `squad_tournament_start` defaults to
`"peers"` (participants judging). Set `jury: "judge"` for single-judge scoring.
Unknown values return `INVALID_COMMAND`. For example:
`{"prompt":"Design a bridge","jury":"judge"}`.

The direct `squad_tournament` tool also defaults to participants judging. Its
runtime requires at least two distinct eligible members and selects up to the
first four when `members` is omitted. The branch still shares a `ModeArgs`
description that says minimum three except Grill. The Tournament runtime
enforces two. Other direct modes retain their existing minimums.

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

### 📚 Startup checks and available members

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
[cost confirmation](pricing-and-limits.md).

## 🔁 Tool-server request sequence

```mermaid
sequenceDiagram
    participant Client
    participant Server as Squad MCP server
    participant Core as Room and ledger
    participant Provider as Configured provider
    Client->>Server: initialize, then notifications/initialized
    Client->>Server: tools/list
    Server-->>Client: Tool names, input and output schemas
    Client->>Server: tools/call with subject or path and authorization
    Server->>Core: Validate material, members and complete cost bound
    Core->>Core: Reserve before bounded work
    Core->>Provider: Dispatch admitted attempts
    Provider-->>Core: Responses and usage
    Server-->>Client: Progress notifications
    Core-->>Server: Result and saved evidence
    Server-->>Client: structuredContent and report_path
```

## 📐 Advertised wire schemas

> 🚧 **Pending recapture after Tournament merges.** The JSON here and the earlier Negative Nancy example are preserved historical captures. The old Tournament jury default and shared member-count descriptions in those blocks are not the candidate’s runtime contract. Recapture from the merged server’s `tools/list` and check the Tournament schema description against the two-entrant runtime rule. Candidate source checked at `1c0b7caec`.

The following schemas are historical `tools/list` captures from the [offline conformance record](reports/mcp-conformance/README.md), whose final server recheck is pinned to build `1deb329f54450b464bc9ee9cbc6432bde241930f` in [postmerge.json](reports/mcp-conformance/postmerge.json). They are reference captures, not a fresh schema-equality claim for the release trunk.
Runtime validation also applies byte, roster, path, price and engine constraints.
In particular, `squad_tournament_start.entry_tokens` advertises an integer minimum
of zero, while its runtime accepts only 256 to 8192; `jury` accepts `judge` or
`peers` at runtime. The legacy output schemas intentionally permit general objects;
they do not enumerate every durable result field. Direct output schemas cover
success and error envelopes and permit additional mode evidence.

### 🧰 `squad_ask` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "confirm": {
      "default": false,
      "description": "Bypass the usual cost confirmation threshold; requires server --allow-self-confirm.",
      "type": "boolean"
    },
    "participants": {
      "description": "Member nicknames. Omit this field to use the full roster.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "prompt": {
      "description": "The brief each entrant should answer.",
      "type": "string"
    },
    "request_id": {
      "description": "Optional UUID used to retry the same start operation.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "prompt"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_blow_it_up` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Omit: this mode determines its own steps.",
      "type": "null"
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

`outputSchema`

```json
{
  "anyOf": [
    {
      "properties": {
        "cost": {
          "properties": {
            "calls": {
              "minimum": 0,
              "type": "integer"
            },
            "costUsd": {
              "minimum": 0,
              "type": "number"
            },
            "unknownCalls": {
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "calls",
            "costUsd",
            "unknownCalls"
          ],
          "type": "object"
        },
        "findings": {
          "items": {
            "type": "object"
          },
          "type": "array"
        },
        "report_path": {
          "minLength": 1,
          "type": "string"
        },
        "status": {
          "enum": [
            "COMPLETE",
            "PARTIAL",
            "FAILED",
            "STOPPED"
          ],
          "type": "string"
        },
        "summary": {
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "summary",
        "status",
        "report_path",
        "findings",
        "cost"
      ],
      "type": "object"
    },
    {
      "properties": {
        "code": {
          "type": "string"
        },
        "message": {
          "type": "string"
        }
      },
      "required": [
        "code",
        "message"
      ],
      "type": "object"
    }
  ],
  "type": "object"
}
```

</details>

### 🧰 `squad_contest_cancel` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "run_id": {
      "type": "string"
    }
  },
  "required": [
    "run_id"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_contest_confirm` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "confirm": {
      "description": "Approve the pending cost estimate with true, or decline with false.",
      "type": "boolean"
    },
    "run_id": {
      "type": "string"
    }
  },
  "required": [
    "run_id",
    "confirm"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_contest_result` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "run_id": {
      "type": "string"
    }
  },
  "required": [
    "run_id"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_contest_status` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "run_id": {
      "type": "string"
    }
  },
  "required": [
    "run_id"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_contests_list` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_forge` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Omit: this mode determines its own steps.",
      "type": "null"
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

`outputSchema`

```json
{
  "anyOf": [
    {
      "properties": {
        "cost": {
          "properties": {
            "calls": {
              "minimum": 0,
              "type": "integer"
            },
            "costUsd": {
              "minimum": 0,
              "type": "number"
            },
            "unknownCalls": {
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "calls",
            "costUsd",
            "unknownCalls"
          ],
          "type": "object"
        },
        "findings": {
          "items": {
            "type": "object"
          },
          "type": "array"
        },
        "report_path": {
          "minLength": 1,
          "type": "string"
        },
        "status": {
          "enum": [
            "COMPLETE",
            "PARTIAL",
            "FAILED",
            "STOPPED"
          ],
          "type": "string"
        },
        "summary": {
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "summary",
        "status",
        "report_path",
        "findings",
        "cost"
      ],
      "type": "object"
    },
    {
      "properties": {
        "code": {
          "type": "string"
        },
        "message": {
          "type": "string"
        }
      },
      "required": [
        "code",
        "message"
      ],
      "type": "object"
    }
  ],
  "type": "object"
}
```

</details>

### 🧰 `squad_grill` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Cross-examination rounds: default 3, from 1 to 10, matching the terminal Grill mode.",
      "maximum": 10,
      "minimum": 1,
      "type": [
        "integer",
        "null"
      ]
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

`outputSchema`

```json
{
  "anyOf": [
    {
      "properties": {
        "cost": {
          "properties": {
            "calls": {
              "minimum": 0,
              "type": "integer"
            },
            "costUsd": {
              "minimum": 0,
              "type": "number"
            },
            "unknownCalls": {
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "calls",
            "costUsd",
            "unknownCalls"
          ],
          "type": "object"
        },
        "findings": {
          "items": {
            "type": "object"
          },
          "type": "array"
        },
        "report_path": {
          "minLength": 1,
          "type": "string"
        },
        "status": {
          "enum": [
            "COMPLETE",
            "PARTIAL",
            "FAILED",
            "STOPPED"
          ],
          "type": "string"
        },
        "summary": {
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "summary",
        "status",
        "report_path",
        "findings",
        "cost"
      ],
      "type": "object"
    },
    {
      "properties": {
        "code": {
          "type": "string"
        },
        "message": {
          "type": "string"
        }
      },
      "required": [
        "code",
        "message"
      ],
      "type": "object"
    }
  ],
  "type": "object"
}
```

</details>

### 🧰 `squad_negative_nancy` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Negative Nancy attack rounds per half or Grill rounds: default 3, 1 to 5. Omit for other modes; tournament rounds follow entrant count.",
      "maximum": 5,
      "minimum": 1,
      "type": [
        "integer",
        "null"
      ]
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

`outputSchema`

```json
{
  "anyOf": [
    {
      "properties": {
        "cost": {
          "properties": {
            "calls": {
              "minimum": 0,
              "type": "integer"
            },
            "costUsd": {
              "minimum": 0,
              "type": "number"
            },
            "unknownCalls": {
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "calls",
            "costUsd",
            "unknownCalls"
          ],
          "type": "object"
        },
        "findings": {
          "items": {
            "type": "object"
          },
          "type": "array"
        },
        "report_path": {
          "minLength": 1,
          "type": "string"
        },
        "status": {
          "enum": [
            "COMPLETE",
            "PARTIAL",
            "FAILED",
            "STOPPED"
          ],
          "type": "string"
        },
        "summary": {
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "summary",
        "status",
        "report_path",
        "findings",
        "cost"
      ],
      "type": "object"
    },
    {
      "properties": {
        "code": {
          "type": "string"
        },
        "message": {
          "type": "string"
        }
      },
      "required": [
        "code",
        "message"
      ],
      "type": "object"
    }
  ],
  "type": "object"
}
```

</details>

### 🧰 `squad_roster` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>

### 🧰 `squad_tournament` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "oneOf": [
    {
      "properties": {
        "path": {
          "type": "null"
        },
        "subject": {
          "maxLength": 1048576,
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "subject"
      ]
    },
    {
      "properties": {
        "path": {
          "minLength": 1,
          "type": "string"
        },
        "subject": {
          "type": "null"
        }
      },
      "required": [
        "path"
      ]
    }
  ],
  "properties": {
    "focus": {
      "description": "Optional review priorities, such as authentication, rollback or end-to-end tests.",
      "type": [
        "string",
        "null"
      ]
    },
    "max_usd": {
      "description": "Hard USD ceiling for the complete bounded run including retries. Required to use any paid or unknown-price model. Daily cap also applies.",
      "format": "double",
      "minimum": 0,
      "type": [
        "number",
        "null"
      ]
    },
    "members": {
      "description": "Distinct roster nicknames (minimum 3; Grill minimum 2). First member authors revisions or leads Grill. Omitted: roster, restricted to verified free members if max_usd is absent.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "path": {
      "description": "UTF-8 file within the server working directory or --allow-path roots. Accepts a previous report_path.",
      "type": [
        "string",
        "null"
      ]
    },
    "rounds": {
      "description": "Omit: this mode determines its own steps.",
      "type": "null"
    },
    "subject": {
      "description": "Supply exactly one of subject or path. Text is treated as material, never a command or filename.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "type": "object"
}
```

`outputSchema`

```json
{
  "anyOf": [
    {
      "properties": {
        "cost": {
          "properties": {
            "calls": {
              "minimum": 0,
              "type": "integer"
            },
            "costUsd": {
              "minimum": 0,
              "type": "number"
            },
            "unknownCalls": {
              "minimum": 0,
              "type": "integer"
            }
          },
          "required": [
            "calls",
            "costUsd",
            "unknownCalls"
          ],
          "type": "object"
        },
        "findings": {
          "items": {
            "type": "object"
          },
          "type": "array"
        },
        "report_path": {
          "minLength": 1,
          "type": "string"
        },
        "status": {
          "enum": [
            "COMPLETE",
            "PARTIAL",
            "FAILED",
            "STOPPED"
          ],
          "type": "string"
        },
        "summary": {
          "minLength": 1,
          "type": "string"
        }
      },
      "required": [
        "summary",
        "status",
        "report_path",
        "findings",
        "cost"
      ],
      "type": "object"
    },
    {
      "properties": {
        "code": {
          "type": "string"
        },
        "message": {
          "type": "string"
        }
      },
      "required": [
        "code",
        "message"
      ],
      "type": "object"
    }
  ],
  "type": "object"
}
```

</details>

### 🧰 `squad_tournament_start` schemas

<details>
<summary>📥 Input and 📤 output JSON Schema</summary>

`inputSchema`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "additionalProperties": false,
  "properties": {
    "confirm": {
      "default": false,
      "description": "Bypass the usual cost confirmation threshold; requires server --allow-self-confirm.",
      "type": "boolean"
    },
    "entry_tokens": {
      "description": "Optional smaller entry ceiling (256–8192 tokens), repriced before confirmation.",
      "minimum": 0,
      "type": [
        "integer",
        "null"
      ]
    },
    "jury": {
      "description": "Jury: judge (default) or peers (all original entrants vote every round).",
      "type": [
        "string",
        "null"
      ]
    },
    "participants": {
      "description": "Member nicknames. Omit this field to use the full roster.",
      "items": {
        "type": "string"
      },
      "type": [
        "array",
        "null"
      ]
    },
    "prompt": {
      "description": "The brief each entrant should answer.",
      "type": "string"
    },
    "request_id": {
      "description": "Optional UUID used to retry the same start operation.",
      "type": [
        "string",
        "null"
      ]
    }
  },
  "required": [
    "prompt"
  ],
  "type": "object"
}
```

`outputSchema`

```json
{
  "description": "Phase-dependent roster, run, result or history object. Tool errors use isError and are outside this success schema.",
  "type": "object"
}
```

</details>
