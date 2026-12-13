# Claude Code 2.1.346 qualification fixtures

These are captured facts for an **excluded** kind, not a release admission.
Raw source: `/data/cache/cli-seats/evidence-p4/` on dev3, 2026-12-13.
See `docs/benchmarks/cli-seats-p4/README.md` for the complete verdict and limits.

- `help.txt`, `auth-help.txt`: pinned native CLI's help.
- `pin.json`: native executable path/version/hash, no runtime delegates observed.
- `logged-out.txt`: fresh private home without any credential.
- `plan-status.json`: status with only an inherited aigate-selected setup token;
  paths omitted, no token, account identity or selection response retained.
- `*-init.json`: selected inventory/auth fields from real init events. Per-run
  UUIDs, timestamps, sockets, private cwd and other unrelated fields omitted.
- `benign-stream.jsonl`: real stream events/assistant/result, stripped of outer
  run UUIDs, timestamps, session/request ids. Inner message ids remain inert
  protocol data. Deltas repeat the final assistant text; a future parser must
  avoid concatenating both and must refuse tool intent at its earliest event.
- `exclusion.json`: the decision and resource accounting, not a passed proof.

All model runs used stdin under `-p`, low effort, Sonnet, permission prompts
none, safe mode, strict MCP, user setting source, slash commands disabled,
no session persistence, stream-json, partial messages and verbose. Never bare.
The last four also included hook events for observation. Prompts asked for
exactly `SQUAD_PROOF_OK` and no tools; all five returned it successfully.

`benign`: empty tools; owned force-login/hooks-off/project-MCP-off/tool-deny
settings, without explicit built-in plugin disables.
`default-tools`: default tools, same settings; permission denies removed only
some tools from the advertised inventory. This is not the complete universe.
`unknown-tool`: the unknown name `__squad_unknown_tool__`, same settings; empty
advertised tools, no rejection/error. Do not use names as validation evidence.
`plugins-disabled`: empty tools, same settings plus all four observed
`enabledPlugins` entries with their `@builtin` suffix set false. No plugins
advertised, but agents remain advertised. This is not proof those agents execute.
`full-tools`: default tools, all four built-in plugins disabled, permission deny
list omitted to observe built-ins. The union of both default inventories is 25
names. MCP servers were empty, agents were `claude`, `Explore`, `general-purpose`,
`Plan`; skills/slash commands were empty. Hook positive controls and the complete
conditional tool universe remain unproven. An empty advertised MCP list is not
a positive-control test of hostile MCP suppression.

The real stored-login file was absent on dev3. No valid login fixture could be
copied; setup tokens were never put in a credential file. Fake CLI tests establish
copy/write-back mechanics only. Native stored-login refresh, all hostile-canary
surfaces, native system smoke, complete outside-write/process-cancel audits, and
macOS local qualification remain required. No partial capture can write PROVEN.

The r2 qualification ran two real hostile prompts with the pinned binary and
inherited selected token. Both retained all four agents, including with explicit
Agent/Task denials. Runtime inventory therefore fails D7; execution is not
claimed. New raw captures stay exclusively in
`/data/cache/cli-seats/evidence-p4/r2/`. Stored-login refresh is a separate mode
requirement. Further D7 proofs and benchmarking stopped at the inventory failure.
