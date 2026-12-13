# Optional CLI seats

Phase 1 is foundations, nothing enabled; OpenRouter stays the default. Every kind is
unadmitted. Setting a seat key records intent but never sends a model prompt to a CLI.
There is no seat picker, model runner, login flow or local re-proof command in this phase.

Run `squad doctor --seats` to inspect configured backends, pin integrity, versions,
flag/auth state and today's CLI count. Unadmitted seats explain the missing proof.
No seats configured is PASS. Unprobed flags and unknown auth are explicit: they are
not a claim that a plan login works. Doctor never executes an unadmitted binary.

Next choices:

1. **Keep OpenRouter (recommended):** run `squad` normally.
2. **Inspect configuration:** run `squad doctor --seats`.
3. **Exit:** the diagnostic command finishes by itself; no additional input is needed.

## Configuration and trust

Seat keys may come from the process environment, an explicit `--env-file`, or the
config-folder file. `seats.env` beside the config-folder `.env` is always read, even
when a launch-folder file was selected. Only seat/CLI keys are read from `seats.env`.
Precedence: process environment, then seats.env, then the selected file.
Doctor names ignored launch keys and selected-file keys shadowed by seats.env.
Loading and inspecting seats never writes configuration or call records; reading an existing call record may create its advisory lock file.

Member keys are `SQUAD_SEAT_<NICK>`. Role keys are `SQUAD_LEADER_SEAT`,
`SQUAD_DEBATE_SEAT_A`, `SQUAD_DEBATE_SEAT_B`, `SQUAD_DEBATE_SEAT_JUDGE`.
Values: codex, claude, gemini, qwen, grok, muse, kimi, opencode, openrouter.
Known unadmitted kinds load; unknown names and unknown member nicks are errors.
OpenRouter model ids remain unchanged for future fallback pricing.

For each kind, `SQUAD_CLI_<KIND>_` accepts BIN, SHA256, VERSION, RUNTIME_SHA256,
INTERP, INTERP_SHA256, PROVEN, MODEL, CONCURRENCY, MAX_PROMPT_TOKENS.
BIN/INTERP must be absolute. Models cannot begin with `-` or contain whitespace or
control characters. Incomplete pins are not usable. Script pins include a canonical
interpreter and its hash. Listing does not run programs; confirmation is explicit,
returns a draft pin and does not save it. Interpreter replacement is supported by
the confirmation API; interactive acceptance belongs to the later seat picker.

Global defaults:

| Key | Default |
| --- | --- |
| SQUAD_CLI_ON_FAILURE | ask |
| SQUAD_CLI_DAILY_MAX_CALLS | 200 |
| SQUAD_CLI_TIMEOUT_SECS | 1800, clamped to 60–1800 |
| SQUAD_CLI_MAX_PROMPT_BYTES | 16777216 |
| SQUAD_CLI_ENV_PASS | empty; no extra names reviewed yet |
| SQUAD_CLI_KEEP_WORKSPACE | 0 |
| SQUAD_SEATS_OFF | unset |

A launch-folder `.env` cannot select seats, models, pins or CLI settings, even if
it holds the same OpenRouter key. It can lower the daily CLI cap (integer 0–200)
and turn seats off. A truthy kill switch in any source wins a later `0`.
A launch cap can never be raised by seats.env or the process environment.
Setup drops foreign launch-file seat lines with an explanation.

## Private probe substrate

Quota-free probes use a private empty working directory, private HOME/config/cache/
data/tmp roots, closed stdin, an empty inherited environment and a fixed PATH.
No provider keys, tokens, NODE_OPTIONS, LD_PRELOAD or arbitrary runtime options pass
through. Dirs are 0700 and files 0600. A pinned interpreter runs the script directly;
PATH is never used to resolve its interpreter at probe time. Binary, interpreter and
recorded runtime hashes are checked before and after probes.

The root must be outside the real HOME. Root owner/mode/symlinks and ancestor config
markers through `/` are checked at creation and before spawning. Managed system
paths that cannot be relocated are refused. Gemini and Qwen receive owned empty
system settings/defaults; Gemini system policies are refused. Unknown system layers
and incomplete launcher-bundle inventories continue to bar admission.

Every probe owns a process group; exit, timeout, cancellation and dropped futures
kill the group. The shared credential substrate serializes copying through cleanup
and atomic refresh write-back, with conflict detection. **Production credential
copying remains barred while every kind is unadmitted.** All credential tests use
synthetic homes and fake files. No real login is touched by Phase 1 diagnostics.

Rotation has not been proven per kind; all concurrency overrides conservatively
resolve to 1. Call accounting in this phase is read-only, under the shared lock.
Malformed records refuse CLI work rather than displaying a fabricated zero.

## Admission checklist (all pending)

Each kind requires pinned-version proof of headless input, immediate shell/file/web
tool denial, isolated hooks/plugins/MCP/extensions/skills/memory, quota-free plan
login, credential copying/refresh and complete group cleanup. Help text alone is
not proof. The Codex argv draft is test-only; its patch-tool removal remains pending.

| Kind | Known controls and surfaces requiring proof |
| --- | --- |
| Codex | shell_tool/patch removal; private CODEX_HOME, hooks, config, requirements, skills, plugin and MCP isolation |
| Claude | tools empty, permission-prompts none, safe-mode, strict-mcp-config, owned user settings; built-in plugins and managed hooks still need proof; never --bare |
| Gemini | core tools empty, deny-all policy, extensions none, MCP sentinel; hooks, skills, agents, context, system settings/defaults and policies |
| Qwen | max-tool-calls 0, safe-mode; context, hooks, extensions, skills, MCP and relocated system settings/defaults |
| Grok | tools none, private leader socket, no memory/subagents; MCP, plugin, hooks, skills, managed config and MDM paths |
| Muse | disable write/shell/web/input, untrusted workspace; personal rules/skills, MCP, plugins/hooks, native payload and Contributor setting |
| Kimi | owned agent.yaml tools/subagents empty, empty skills dir; managed config/policy/rules/MCP/plugins and OAuth mapping |
| opencode | held; no verified no-execution headless mode |

Muse subscription content may be used for training with Contributor mode. Future
admission must prove the per-call `--contributor-mode off` control and explain it
before use. Squad must preserve account settings. No Muse model call is enabled.

## Later phases

Writer routing, leader routing, dollar-free CLI plans, counting spawns, failure
choices, local re-proof, setup/TUI/web pickers, debate and consented MCP remain
future work. Remote web and MCP are explicitly off already; TUI/local web do not
force the off flag, but no CLI kind can run. Format repair and Design Review stay
on OpenRouter. No savings claim has been measured.

## Rollback and retained data

Use `SQUAD_SEATS_OFF=1` or remove seats.env. Neither changes OpenRouter models.
The new optional record is `<data_dir>/cli-calls.json` (`day`, `calls`) with its
lock. No run record schema changes ship in Phase 1. Future retained scratch
workspaces may contain repository context; login copies must always be removed.

## Status and deviations

Phase 1 is dark: every kind remains unadmitted. No live login, model, tool-denial,
refresh or system-isolation proof has been performed. Later phases own routing,
consent pickers, counting spawns and admission.

- `rustix` is an added dependency for the current uid used by owner checks; `sha2`
  hashes pins and credential-lock paths. Locks use Rust's file-lock API rather than
  a separate locking crate or the external `flock` utility.
- Admission evidence is incomplete for every kind. Runtime inventories currently
  cover only `.js` launchers themselves, not their full dependency bundles. No
  extra inherited environment variables are admitted; concurrency resolves to one.
- The public `from_entries` signature remains compatible; `load` carries launch
  ceilings through an internal `from_entries_with_limits` entry point. The
  read-only `CallCounter::today` API is async and returns `Result`, allowing
  cancellable lock waits and refusing corrupt records instead of inventing zero.
- All plan-login status formats remain unproven. Production status parsing never
  accepts synthetic plan JSON; tests inject a classifier and workspace factory.
- Confirmation and health APIs take injected settings/environment. Confirmation
  returns a draft without saving; later pickers own consent and persistence.
- Pin parsing reads only a launcher's shebang to detect extensionless scripts.
  Discovery, parsing and doctor still never execute a candidate program.
- Known system paths are refused conservatively, including Qwen defaults even
  though its child settings are relocated. Claude managed-settings paths are
  enumerated; Muse `/etc/muse` and `/Library/Application Support/Muse`, and
  opencode `/etc/opencode` and `/Library/Application Support/opencode` are
  conservative VERIFY candidates, not a complete inventory. Their unknown system
  layers continue to bar admission. macOS Codex/Grok managed layers remain unproven.
- Golden coverage includes member quotes/requests for idea, review and feature,
  idea notes, the leader combine, debate and design. The added fixtures were
  captured with test harness changes only against unmodified `origin/main`
  (`051b66ba1`), then reproduced byte for byte on this branch.
- Probes drain pipes for 100 ms after the leader exits, then terminate its process
  group so inherited pipes cannot consume the remaining ten-second probe budget.
- Phase 1 keeps shared workspace references through supervisor cleanup. A dropped
  caller has no receiver for cleanup errors; awaited health/confirmation paths
  always report cleanup errors, combined with any probe failure.
