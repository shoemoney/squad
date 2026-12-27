# Pasteable MCP client setup

Squad's key and models come from your `.env`-style file (`squad setup` writes `~/.config/squad/.env`).
The server reads it with `--env-file`. Reports and run folders are written under the folder the server
starts in, and `repo_path` may only name folders under `--allow-path` (default: that same folder).
Use absolute paths below.

Money safety is on by default: with no `max_usd` a paid tool only quotes, and a run above
`SQUAD_CONFIRM_USD` (default $2) needs `--allow-self-confirm`. See [mcp.md](mcp.md).

## A fixed working folder for stdio

Save as `/absolute/path/squad-mcp.sh` and `chmod 700` it. The server writes `squad-prds/` and
`squad-debates/` into `/absolute/path/project` and may read that folder:

```sh
#!/bin/sh
cd /absolute/path/project || exit 1
exec /absolute/path/squad --env-file /absolute/path/squad.env mcp --allow-path /absolute/path/project
```

Add `--allow-self-confirm` to the last line if the agent may start runs above $2. Print nothing else on stdout.

## Claude Code

```sh
claude mcp add --transport stdio squad -- /absolute/path/squad --env-file /absolute/path/squad.env mcp
claude mcp list
```

With the wrapper, and to let it read one more folder:

```sh
claude mcp add --transport stdio squad -- /absolute/path/squad-mcp.sh
claude mcp add --transport stdio squad-big -- /absolute/path/squad --env-file /absolute/path/squad.env mcp --allow-path ~/code --allow-self-confirm
```

For an already running HTTP server (see the end of this page):

```sh
claude mcp add --transport http squad-http http://127.0.0.1:8790/mcp \
  --header "Authorization: Bearer $(cat ~/.config/squad/mcp.token)"
```

Project JSON (`.mcp.json`):

```json
{
  "mcpServers": {
    "squad": {
      "type": "stdio",
      "command": "/absolute/path/squad",
      "args": ["--env-file", "/absolute/path/squad.env", "mcp"]
    }
  }
}
```

A long call can outlast Claude Code's default tool timeout. Use `wait: false` (the default), then
`squad_run_status` with `wait_seconds: 240` and `squad_run_result`; or raise `MCP_TOOL_TIMEOUT` (milliseconds) when you use `wait: true`.
[Claude Code MCP documentation](https://code.claude.com/docs/en/mcp).

## Codex CLI

```sh
codex mcp add squad -- /absolute/path/squad --env-file /absolute/path/squad.env mcp
codex mcp list
```

Equivalent `~/.codex/config.toml`:

```toml
[mcp_servers.squad]
command = "/absolute/path/squad"
args = ["--env-file", "/absolute/path/squad.env", "mcp", "--allow-path", "/absolute/path/project"]
cwd = "/absolute/path/project"
tool_timeout_sec = 600
```

For HTTP, set `SQUAD_MCP_TOKEN` in Codex's environment (`export SQUAD_MCP_TOKEN=$(cat ~/.config/squad/mcp.token)`):

```toml
[mcp_servers.squad_http]
url = "http://127.0.0.1:8790/mcp"
bearer_token_env_var = "SQUAD_MCP_TOKEN"
tool_timeout_sec = 600
```

[Codex MCP documentation](https://developers.openai.com/codex/mcp).

## Cursor

`.cursor/mcp.json` (project) or `~/.cursor/mcp.json` (global):

```json
{
  "mcpServers": {
    "squad": {
      "type": "stdio",
      "command": "/absolute/path/squad",
      "args": ["--env-file", "/absolute/path/squad.env", "mcp"]
    }
  }
}
```

HTTP:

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

## Streamable HTTP (several clients, one server)

One server shares one daily-spend count, so this is the right shape when Claude Code and Codex both use
Squad. It listens on loopback only.

```sh
umask 077
head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n' > ~/.config/squad/mcp.token
cd /absolute/path/project
squad --env-file /absolute/path/squad.env mcp --http 127.0.0.1:8790 --token-file ~/.config/squad/mcp.token
```

Behind a TLS proxy, keep the listener on loopback and give clients the public URL:
`--public-url https://squad.example/mcp` (the proxy must pass the `Host` header through). Listening on a
non-loopback address needs `--allow-remote` and an HTTPS `--public-url`.

## Check it works

Ask the agent to call `squad_roster`, then `squad_quote` with
`{"tool": "squad_plan_idea", "args": {"idea": "A habit tracker"}}`. Neither spends anything. To run it for
real, pass the quote's `worstCaseUsd` (rounded up) as `max_usd`. That figure is an upper bound (every PRD at its
64,000-token ceiling, the combine at 128,000), not a price; the real cost is usually much lower.

Or by hand over stdio (one JSON object per line):

```sh
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"hand","version":"1"}}}' \
 '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
 | squad --env-file /absolute/path/squad.env mcp
```

## Generic clients

A stdio client launches `squad` with an argument array and exchanges one JSON-RPC object per line.
Inspector: `npx @modelcontextprotocol/inspector --cli /absolute/path/squad --env-file /absolute/path/squad.env mcp --method tools/list`.
