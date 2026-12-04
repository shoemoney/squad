# 📚 Pasteable MCP client setup

Replace every `/absolute/path/...` placeholder before use. Configuration-file
blocks are complete entries to paste into the named file; shell blocks run in a terminal. The offline protocol matrix uses Inspector and the official Python
and TypeScript SDKs; it does not launch the Claude Code, Codex or Cursor UIs.

First configure Squad's roster and provider credentials with masked `squad setup`
(recommended), a [hidden prompt](getting-started.md#-keep-your-key-out-of-shell-history),
or a private file created by `squad setup --env-file /absolute/private/squad.conf`.
Keep that file outside your project; setup writes owner-only permissions. Pin explicit model IDs. Give each stdio subprocess
its own room; several clients can instead share one authenticated HTTP server.

## 📚 A fixed working directory for stdio

Save this as `/absolute/path/squad-mcp.sh`, replace the paths, and run
`chmod 700 /absolute/path/squad-mcp.sh`:

```sh
#!/bin/sh
cd /absolute/path/project || exit 1
exec /absolute/path/squad \
  --env-file /absolute/path/private/squad.conf \
  --data-dir /absolute/path/private/squad-room \
  mcp --allow-path /absolute/path/project
```

The wrapper fixes where reports are written and which project files can be read.
Do not print banners to stdout. Run only one registration using this room at a time.

## 📚 Claude Code

```sh
claude mcp add --transport stdio squad -- /absolute/path/squad-mcp.sh
claude mcp list
```

For an already running HTTP server:

```sh
claude mcp add --transport http squad-http http://127.0.0.1:8790/mcp \
  --header "Authorization: Bearer ${SQUAD_MCP_TOKEN}"
```

The HTTP command expands your token into the saved client configuration; keep
that configuration private. The `--` separator belongs before the stdio command.
Project JSON uses `mcpServers` in `.mcp.json`, with `type: "stdio"`, `command`,
and `args`; HTTP entries must set `type: "http"` and `url`.
[Claude Code MCP documentation](https://code.claude.com/docs/en/mcp).

## 📚 Codex CLI

```sh
codex mcp add squad -- /absolute/path/squad-mcp.sh
codex mcp list
```

Equivalent `~/.codex/config.toml` entry:

```toml
[mcp_servers.squad]
command = "/absolute/path/squad-mcp.sh"
tool_timeout_sec = 600
```

For HTTP, use this entry instead and set `SQUAD_MCP_TOKEN` in Codex's environment:

```toml
[mcp_servers.squad_http]
url = "http://127.0.0.1:8790/mcp"
bearer_token_env_var = "SQUAD_MCP_TOKEN"
tool_timeout_sec = 600
```

Codex supports `command`, `args`, `env`, `env_vars` and `cwd` for stdio, and
`url` plus `bearer_token_env_var` for HTTP.
[Codex MCP documentation](https://developers.openai.com/codex/mcp).

## 📚 Cursor

Put this in `.cursor/mcp.json` for the project, or `~/.cursor/mcp.json` globally:

```json
{
  "mcpServers": {
    "squad": {
      "type": "stdio",
      "command": "/absolute/path/squad-mcp.sh",
      "args": []
    }
  }
}
```

For HTTP, use this entry instead:

```json
{
  "mcpServers": {
    "squad": {
      "url": "http://127.0.0.1:8790/mcp",
      "headers": {"Authorization": "Bearer ${env:SQUAD_MCP_TOKEN}"}
    }
  }
}
```

The official page documents `.cursor/mcp.json` and environment
interpolation; it is now served with Grok Build branding.
[Cursor MCP configuration documentation](https://cursor.com/docs/context/mcp).

## 📚 Generic clients

A stdio client launches the executable with an argument array and exchanges one
JSON-RPC object per line on stdin/stdout. For example, Inspector 2.17.0:

```sh
npx @modelcontextprotocol/inspector@2.17.0 --cli \
  /absolute/path/squad-mcp.sh --method tools/list --strict
```

Start Streamable HTTP explicitly on loopback (there is no HTTP listener in
default stdio mode):

```sh
cd /absolute/path/project
squad --env-file /absolute/path/private/squad.conf \
  --data-dir /absolute/path/private/squad-room \
  mcp --http 127.0.0.1:8790 --allow-path /absolute/path/project
```

Squad generates a private bearer-token file inside the selected session directory
and prints its path without the token. Reuse that session with `-r <ID>` after
restart to reuse its generated token; see `squad sessions`. Set `SQUAD_MCP_TOKEN` securely in the client environment.
For automation, provision a private regular token file and add `--token-file FILE`.

```sh
npx @modelcontextprotocol/inspector@2.17.0 --cli \
  http://127.0.0.1:8790/mcp --transport http \
  --header "Authorization: Bearer ${SQUAD_MCP_TOKEN}" \
  --method tools/list --strict
```

SDK clients must initialize, send `notifications/initialized`, retain the returned
session ID, and negotiate the protocol version. Do not use legacy SSE `/sse`.
The [offline client scripts](../scripts/mcp-conformance/README.md) include complete
Python and TypeScript stdio/HTTP adapters.
[Inspector CLI documentation](https://github.com/modelcontextprotocol/inspector/blob/main/clients/cli/README.md).

## 📚 Security and lifecycle

- 🔹 The default command is stdio and binds no network port. HTTP requires an
  explicit address; loopback is enforced unless `--allow-remote` and an HTTPS
  `--public-url` are supplied. The endpoint is `/mcp`, not `/sse` or `/`.
- 🔹 Bearer authentication covers discovery and calls. Private token files reject
  symlinks and loose Unix permissions. Remote connections need a TLS reverse
  proxy; the alternate OAuth mode validates issuer, audience and allowed subject.
  Sessions using the same bearer share the room and daily budget.
- 🔹 Input paths must be regular UTF-8 files, 1–1,048,576 bytes, beneath the working
  project directory or repeated `--allow-path DIR` roots. Both the spelled and
  resolved paths are checked. Parent traversal, dot components, credential files,
  binary material and Squad's data directory are refused. `/`, HOME and the data
  directory grant no implicit file root. An allow-path grants read access only.
- 🔹 Reports are created in `squad-mcp-reports/` under the server working directory,
  with new files only. A report directory resolving outside that directory is
  refused. The core also writes its private room database and cache in data-dir.
  Only the exported report path is returned by direct tools; evidence references
  use report-local labels. Paths refer to the server's filesystem for HTTP callers.
- 🔹 Direct calls remain open, report progress with `_meta.progressToken`, and stop
  on protocol cancellation or loss of their POST/stdio connection. Cleanup drains
  before stdio shutdown. This prevents subsequent provider starts; an attempt
  already sent to a provider can still be billed and retain its reservation until
  reconciled. It cannot be made free by disconnecting.
- 🔹 Task execution requires the tasks extension in the call's
  `_meta["io.modelcontextprotocol/clientCapabilities"]`, not merely at initialize.
  Explicit tasks use `tasks/get` and `tasks/cancel` and survive a POST ending.
  Legacy ask/start runs are durable and use `squad_contest_cancel`.
- 🔹 Direct paid calls require their own `max_usd`. Suggested follow-ups omit it so
  every paid follow-up needs fresh authorization. The daily limit still applies.

## 📚 Troubleshooting from the conformance run

| Observed error | Cause and correction |
| --- | --- |
| `Tool declares an output schema but returned no structured content` | Server returned a task handle to an ordinary task-capable client. Fixed: task opt-in is per call. Upgrade the server. |
| `Structured content does not match the tool's output schema` on a budget refusal | Some TypeScript SDK versions validate structured errors too. Fixed: output schemas include the error envelope. |
| HTTP 413 | The entire JSON request exceeded 1 MiB, including protocol overhead. Shorten inline material, or pass an allowed file of at most 1 MiB. |
| HTTP 403 through a relay | Host or Origin does not match the configured public endpoint. Preserve the public Host at the reverse proxy and use the exact configured URL; bearer authentication does not bypass this check. |
| `INVALID_REFERENCE` for `../outside.md` or `/etc/passwd` | Outside or unsafe file path. Use a project file, explicit read root or literal subject. |
| `MESSAGE_TOO_LARGE` for an oversized file | File exceeds the material bound. Split or shorten it. |
| `DAILY_MAX_REACHED` | The daily allowance or authorized `max_usd` cannot admit the bounded run. Refusal starts zero provider calls; choose free members or an authorized ceiling. |
| `Question is no longer awaiting confirmation` | Confirmation was sent after cancelling or completing the question. Inspect status; confirm a pending preview. |
| `Room main is already open in another squad process` | Two stdio subprocesses tried the same room. Use separate rooms or one shared HTTP server. |
| Test harness times out reading a large error line | Rejected material was echoed into recovery suggestions. Fixed: bounded recovery payloads; harness also accepts protocol-sized lines. |

See the [conformance matrix](reports/mcp-conformance/README.md) and
[fixture examples](mcp-fixture-examples.md) for recorded coverage and limitations.

## 🧪 Match the offline conformance adapters

| Setup block | Corresponding conformance path | Coverage |
| --- | --- | --- |
| Claude Code / Codex stdio registration | `run.py` stdio command and argument array | Same Squad invocation; client UIs are not launched |
| Cursor `mcpServers` JSON | Inspector `mcpServers` config in `Rig.inspect` | Config container and command arguments |
| HTTP JSON / TOML | `run.py` HTTP URL and Authorization headers | Authenticated `/mcp`, stdio and HTTP tool/schema behavior |
| Generic SDK | `client.py` and `client.mjs` | Initialization, calls, progress, cancellation and disconnect |
| Inspector | `Rig.inspect` | Config-based list/call and disconnect checks |

For Inspector, this complete config uses the same shape as the harness. Paste it
into `/absolute/path/inspector.json`:

```json
{
  "mcpServers": {
    "squad": {
      "command": "/absolute/path/squad-mcp.sh",
      "args": [],
      "requestTimeout": 600000
    }
  }
}
```

```sh
npx @modelcontextprotocol/inspector@2.17.0 --cli \
  --config /absolute/path/inspector.json --server squad \
  --format json --method tools/list --strict
```

The timeout above is a client wait allowance in milliseconds; it does not change
Squad's cost authorization or task lifetime. A new Inspector invocation starts a
new connection. Keep one SDK connection open for blocking review calls.

```mermaid
flowchart LR
    A[Choose client] --> B{Transport}
    B -->|stdio| C[Private wrapper fixes project and room]
    B -->|HTTP| D[One authenticated shared server]
    C --> E[Initialize and discover schemas]
    D --> E
    E --> F[Call with authorized material and budget]
```
