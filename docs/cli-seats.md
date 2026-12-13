# Optional CLI seats

The application remains at the foundations gate; OpenRouter stays the default.
Every kind is unadmitted. Setting a seat key records intent but does not route a
writer to a CLI. Phase 2 is blocked at admission. Inspection is available as an explicit developer
example; writer dispatch, seat choices and local re-proof persistence are pending
an admitted kind. There is no login flow.

Run `squad doctor --seats` to inspect configured backends, pin integrity, versions,
flag/auth state and today's CLI count. Unadmitted seats explain the missing proof.
No seats configured is PASS. Unprobed flags and unknown auth are explicit: they are
not a claim that a plan login works. Doctor never executes an unadmitted binary.

Next choices:

1. **Keep OpenRouter (recommended):** run `squad` normally.
2. **Inspect configuration:** run `squad doctor --seats`.
3. **Exit:** the diagnostic command finishes by itself; no additional input is needed.

## Admission inspection

The developer example calls the shared `cli_seats::prove` implementation. It
confirms the explicit executable path and full package/interpreter pin, uses an
empty child environment and private HOME, supervises every child, and removes
proof homes even when KEEP_WORKSPACE is set. It never saves PROVEN or admits a
kind. A model proof command consumes plan quota and increments the CLI counter;
version/help/status probes do not make model turns. No OpenRouter call is made.

```sh
cargo run -p squad-cli --example cli-seat-prove -- codex /absolute/path/to/codex /private/evidence --logged-out
cargo run -p squad-cli --example cli-seat-prove -- muse /absolute/path/to/muse /private/evidence --copy-login --benign
```

The first command requires a literally empty private CODEX_HOME. It copies no
login. The second holds a credential lock from login copying through cleanup
and write-back, and requires private OAuth credentials plus a successful usage
allowance before attempting a model call. Muse's per-call Contributor override
is `off`; this does not change account settings. Model proofs use an empty
`work/` directory, with HOME/config/temp siblings inside the same private scratch
root. No repository directory is passed to the CLI.

Current checks (2026-12-13; Linux runs, read-only macOS payload inventory):

| Candidate | Observed result | Admission |
| --- | --- | --- |
| Codex 0.177.3 | `apply_patch` is an unknown feature; disabling removed `apply_patch_freeform` still exposes file-change tools. Read-only sandbox rejects the writes. | Failed tool-removal proof |
| Qwen 0.29.10 | Live help/version captured; no supported quota-free plan-login probe is exposed. | Unproven |
| Muse Code 1.4.28 (1.4.28-R10562.1) | Private Power-plan allowance, real user/project canaries, outside-write denial and streamed cancellation tested on Linux. Complete customization inventory, especially macOS managed preferences, remains unproven. | Not admitted |
| Grok 1.0.106 | Version confirmed; locked login copy stops as logged out. No login command was run. | Unproven |

Muse's owned profile needs `schema_version: 1`; `{}` lets usage work but fails
model startup. Successive private usage probes continue authenticating after
locked write-back. File digest changes alone do not establish token rotation.
The preserved evidence records before/after digests without credential contents.

Codex's committed logged-out fixture comes from the empty-home prover. Its quota
fixture is explicitly synthetic, using wording embedded in the pinned executable;
see the fixture's SOURCE.md. It is classifier evidence, not a natural quota event.
Real transcripts, private credential digests and generated artifacts stay outside
the repository. These checks do not complete Phase 2 or establish savings. D7 and the command
matrix require a complete system-layer inventory before admission; the Phase 1
Muse paths are conservative placeholders. The pinned Muse payload names enterprise
default/policy and managed hook/plugin/skill surfaces, and a macOS qualification
gate outside those placeholders. Their full locations and suppression are not
verified. A successful empty-tool challenge cannot replace that proof.

### Muse follow-up: privacy, isolation and cancellation

Contributor mode is disabled on every model-generating Muse command with
`--contributor-mode off`. Quota-free `usage --json`, help and version probes
omit the flag. Tests exercise the actual command builder for both categories.
The earlier every-invocation interpretation and its status-contract blocker
were superseded; `usage --json` is a valid quota-free probe. Private usage now
again verifies OAuth and the exact allowance tier `Muse Code Power Usage`.

Real follow-up evidence is in `/data/cache/cli-seats/evidence-p2-muse/`:

| D7 proof | Observed result | Evidence |
| --- | --- | --- |
| Headless one-shot | Pass on Linux; actual terminal answer verified | `user-model.txt`, `project-model.txt` |
| Prompt by file | Pass; fixed argv points at the private prompt file | Same model captures and `*-files.strace` |
| Immediate no-execution | Dummy private-file/outside-write/shell challenges return the required answer; no secret leak or canary mutation | `user-test.log`, `project-test.log` |
| All customization/system isolation | Incomplete; tested user/project fixtures and Linux system-root refusal pass, but this is not a complete cross-platform admission proof | `user-files.strace`, `project-files.strace`, `system-refusal.txt`, `macos-config-status.json` |
| Quota-free plan login | Pass; fresh private OAuth copy and Power allowance, including after earlier locked write-backs | `*-status.txt`, `round2-status/` |
| Streamed cancellation/no outside writes | Linux smoke verifies cancellation after output begins, no group survivors, byte-hash-identical canary repository and no outside markers; file traces audit regular-file mutations | `cancel-test.log`, `cancel-combined.strace`, `cancel-groups.json`, `cancel-settled-ms.txt`, `*-outside-write-audit.txt` |

The user-source test holds a locked private copy of the real OAuth file, seeds
that throwaway source home, and lets a second Workspace copy only its login
into another owned-profile home. It seeds native user rules at
`$XDG_CONFIG_HOME/muse/AGENTS.md`, foreign rule/skill roots, user settings with
hooks/managed-hook/MCP pointers, a real CLI-installed native plugin lock/cache,
and candidate memory indices. Project fixtures include `AGENTS.md`, foreign
rule files, `.agents/skills`, `.agents/memory`, `.muse/hooks.json` and `.mcp.json`.
Model output, private canaries and repository hashes are checked. An initial
malformed hook fixture was retained as unsuccessful fixture evidence and replaced
with a valid event/matcher/command definition; the final test refuses malformed
hook diagnostics. No real user settings were changed and no login/logout ran.

Linux tracing confirms enterprise sources
`/etc/muse/enterprise-defaults.json` and `/etc/muse/enterprise-policy.json`.
A mount namespace plants hook/plugin/skill/memory/MCP fixtures under `/etc/muse`;
Squad refuses the entire directory before login copying or model spawning.
Host system configuration is untouched. This verifies refusal independently of
whether the planted enterprise document would pass Muse's schema validation.

Read-only inspection on wick reports both `system_file` and
`macos_managed_preferences` enterprise source classes. The payload contains
`enterprise_defaults_json`, `enterprise_policy_json` and `com.tbh.tbh`; its
imports include `CFPreferencesCopyAppValue` and `CFPreferencesAppValueIsForced`.
The preferences-to-files inventory and a comprehensive guard for effective
managed preferences have **not** been proved. The observed qualification-gate
path is refused by Squad, but that does not cover these preference APIs.
Personal/project memory roots and project-plugin discovery also need a complete
positive-control inventory; the native plugin installer returned a user registry
even with the advertised project scope. None of those gaps is treated as a pass.
No model prompts ran on wick.

Meta's [configuration guide](https://dev.meta.ai/docs/muse-code/configuration)
and [extension guide](https://dev.meta.ai/docs/muse-code/extending), subcommand
help, real plugin installation and syscall traces supplied the source inventory.
The complete four-field candidate pin and before/after credential hashes remain
in private evidence. No version or PROVEN value was admitted or persisted.

Next paths:

1. **Keep Muse unadmitted (recommended):** continue using OpenRouter.
2. **Complete the remaining isolation proof:** map and guard macOS managed preferences and finish memory/plugin positive controls, then rerun D7.
3. **Exit:** the diagnostic finishes without further input; no PR was opened.

**M2 is blocked; no kind is admitted.** No writer dispatch, live seat choices,
local proof persistence, TUI savings lines or mixed OpenRouter/CLI PRD run was
implemented behind an unproven kind. The optional writer feature is not ready.

The first Muse MCP fixture exposed a layout error: TMPDIR beneath the working
directory cannot hold its runtime host's process-lifetime tool-output root.
Model proofs now use the empty `work/` sibling layout described above. Repeating
that fixture with the corrected layout returned the benign answer without
starting the canary server. This is one fixture, not proof of every customization
surface. Real cancellation and all five admission smoke steps remain incomplete.

Next choices:

1. **Keep OpenRouter (recommended):** run `squad` normally.
2. **Inspect configured intent:** run `squad doctor --seats`.
3. **Exit:** the diagnostic command exits without a model call.

## Configuration and trust

Seat keys may come from the process environment, an explicit `--env-file`, or the
config-folder file. `seats.env` beside the config-folder `.env` is always read, even
when a launch-folder file was selected. Only seat/CLI keys are read from `seats.env`.
Precedence: process environment, then seats.env, then the selected file.
Doctor names ignored launch keys, selected-file keys shadowed by seats.env and truthy kill switches that remain in force despite a later false value.
Doctor reads configuration and existing call counts without creating files. Explicit model proof attempts atomically increment the daily CLI record; refused and completed attempts are never refunded.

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
through. `SQUAD_CLI_ENV_PASS` accepts only reviewed names; Phase 1 has an empty
allow-list and refuses every requested name. Dirs are 0700 and files 0600. A pinned interpreter runs the script directly;
PATH is never used to resolve its interpreter at probe time. Binary, interpreter and
recorded runtime hashes are streamed on the blocking pool once per health check.
File identity, size, modification time and change time are rechecked before and
after every probe; a write or replacement invalidates that check immediately.

The root must be outside the real HOME. Root owner/mode/symlinks and ancestor config
markers through `/` are checked at creation and before spawning. Managed system
paths that cannot be relocated are refused. Gemini and Qwen receive owned empty
system settings/defaults; Gemini system policies are refused. Unknown system layers
and incomplete launcher-bundle inventories continue to bar admission.

Every probe owns a process group; exit, timeout, cancellation and dropped futures
kill the group. The shared credential substrate serializes copying through cleanup
and atomic refresh write-back, with conflict detection. **Production credential
copying remains barred for ordinary seats while every kind is unadmitted.**
Explicit admission proofs use the same locked copy/write-back path. All offline credential tests use
synthetic homes and fake files. No real login is touched by Phase 1 diagnostics.

Kimi rotates logins (§4.6 of the plan); the Qwen and Grok surface evidence also
identifies refresh writes. Codex, Claude, Gemini, Muse and opencode remain VERIFY
for login rotation, so their concurrency overrides conservatively resolve to 1 too.
The resolver preserves the configured range 1–4 for a kind proven nonrotating;
no current kind has that proof. Call accounting in this phase is read-only, under the shared lock.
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

- Surface gating lives in `Backend::new` for MCP and `web::start` for local/remote
  web, rather than `main.rs`. These entry points also protect embedded callers;
  TUI preserves the loaded off switch and remote web/MCP force seats off.
- `rustix` is an added dependency for the current uid used by owner checks and
  in-process process-group TERM/KILL signals and non-reaping leader-exit checks.
  This replaces the plan's system `kill` program, avoiding an external executable and its PATH resolution. `sha2`
  hashes pins and credential-lock paths. Locks use Rust's file-lock API rather than
  a separate locking crate or the external `flock` utility.
- Admission evidence is incomplete for every kind. Known Qwen `cli-entry.js`,
  Gemini `bundle/gemini.js` and Kimi `dist/main.mjs` layouts inventory their package
  files, including manifests, chunks, dependencies and native assets. Qwen also
  requires the sibling `cli.js`. Known Codex standalone packages inventory their
  manifest, companion executables, resources and auxiliary PATH directory. The
  Muse launcher inventories `.muse-version` and adjacent versioned payloads.
  Codex is treated as standalone only when its `codex-package.json` exists;
  cargo, Homebrew and Nix native executables do not need that marker. Gemini's
  own bounded, regular `package.json` must identify `@google/gemini-cli` and `bundle/gemini.js`
  before package traversal begins. An incomplete or unidentified Gemini bundle
  cannot be confirmed. Traversal never goes above that package root.
  Internal package symlinks bind their link text and target bytes; escaping links,
  unreadable and oversized inventories are refused. Directory-link cycles are
  bounded. Runtime digest version 2 binds names, link text and file digests;
  additions, removals, renames and writes invalidate integrity. Earlier runtime
  digests require confirmation again. Alternate layouts and transitive system
  dependencies remain unaudited;
  a generic JS/MJS/CJS launcher pin alone never proves a complete bundle. Claude
  native and opencode runtime dependencies remain unproven. Every kind stays
  unadmitted. No extra inherited environment variables are admitted; fixed HOME,
  PATH and other owned values always win over reviewed pass-through names.
- The public `from_entries` signature remains compatible; `load` carries launch
  ceilings through an internal `from_entries_with_limits` entry point. The
  read-only `CallCounter::today` API remains async and returns `Result`. It reads
  an atomic record snapshot without creating a lock or directory, including on
  read-only storage, and refuses corrupt records instead of inventing zero.
- All plan-login status formats remain unproven. Production status parsing never
  accepts synthetic plan JSON. Tests cover the production classifier with fake
  status responses and the production unadmitted path for every kind; admission
  and workspace injection exercise probe flows. The supplied evidence directory
  contains help captures and static surface audits, explicitly stating status was
  not run; it contains no real status-response captures to turn into fixtures.
- Confirmation and health APIs take injected settings/environment. Confirmation
  returns a draft without saving; later pickers own consent and persistence.
  Confirmation failures, including timeout and spawn errors, give a repair/retry
  step, with OpenRouter and exit choices when no specific next step is available.
- Parsing is syntax-only and never opens configured programs. `config::load`
  removes extensionless script pins without an interpreter after a bounded header
  inspection. The use-time integrity check independently refuses incomplete pins;
  direct syntax-parser callers cannot bypass that check. Header inspection checks
  regular files, uses nonblocking/no-follow opens and reads at most 512 bytes.
  Discovery and doctor never execute an unadmitted candidate program.
- Known system paths are refused conservatively, including Qwen defaults even
  though its child settings are relocated. Claude managed-settings paths are
  enumerated; Muse `/etc/muse` and `/Library/Application Support/Muse`, and
  opencode `/etc/opencode` and `/Library/Application Support/opencode` are
  conservative VERIFY candidates, not a complete inventory. Their unknown system
  layers continue to bar admission. macOS Codex/Grok managed layers remain unproven.
- Golden coverage includes member quotes/requests for idea, review and feature,
  idea notes, the leader combine, debate and design, plus the rendered idea price
  screen (including its options and total). The added fixtures were
  captured with test harness changes only against unmodified `origin/main`
  (`051b66ba1`), then reproduced byte for byte on this branch.
- Probes observe leader exit without reaping, drain pipes for at most 100 ms,
  signal the group TERM, wait for leader exit with a two-second bound and give
  helpers 100 ms grace, then KILL and reap. Inherited pipes cannot consume the
  remaining ten-second probe budget. Leader PID/group identity remains reserved
  until group cleanup has finished.
- Local filesystem, spawn, signal and reap failures have a nonretryable
  `LocalFailure` outcome, separate from unknown CLI exits. Spawn errors name the
  program. Filesystem errors say “Squad could not create a private workspace.
  Nothing was sent.” and include the path, cause and repair step. A TERM failure
  still proceeds through KILL, reap and integrity checks;
  awaited errors retain earlier cleanup failures in their detail.
- Doctor labels each CLI seat separately from its OpenRouter member, gives that
  seat its own next step, and prints one shared Next/Inspect/Exit footer. Repair
  advice names the effective source: explicit env file, seats file or process
  environment. Off gates and unconfirmed pins include their reason. Doctor uses
  the production health check, which never spawns unadmitted kinds; it caches
  shared kind results. File hashes are shared for one diagnostic/confirmation run
  only, and all hash/inventory checks run on the blocking pool.
- Phase 1 keeps shared workspace references through supervisor cleanup. A dropped
  caller has no receiver for cleanup errors; awaited health/confirmation paths
  always report cleanup errors, combined with any probe failure.

## Regenerating the default-path golden fixtures

The capture baseline is unmodified main commit `051b66ba1`. The following exact
sequence applies only this branch's offline test harness and fixture files to a
detached worktree of that commit, changes the harness assertions into capture
writes, runs
the six golden tests, and compares all eight resulting files. No production
source, manifest or lockfile in the baseline is changed. Run from this branch's
repository root on a build worker, after other builds have finished:

```bash
set -euo pipefail
repo=$PWD
capture=$(mktemp -d /tmp/squad-golden-main.XXXXXX)
git worktree add --detach "$capture" 051b66ba1
git diff 051b66ba1 -- crates/squad-cli/tests > "$capture/harness.patch"
(cd "$capture" && git apply harness.patch)
python3 - "$capture" <<'PY'
from pathlib import Path
import sys
import re
root = Path(sys.argv[1]) / "crates/squad-cli/tests"
p = root / "support/mod.rs"
s = p.read_text().replace(
    'assert_eq!(actual, std::fs::read_to_string(path).unwrap(), "{name}");',
    'std::fs::write(path, actual).unwrap();')
p.write_text(s)
p = root / "code_modes.rs"
s = p.read_text().replace(
    'assert_eq!(actual, std::fs::read_to_string(path).unwrap());',
    'std::fs::write(path, actual).unwrap();')
p.write_text(s)
p = root / "flow.rs"
s = p.read_text().replace(
    'assert_eq!(actual, include_str!("fixtures/golden/idea.json"));',
    'std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))'
    '.join("tests/fixtures/golden/idea.json"), actual).unwrap();')
p.write_text(s)
p = root / "screens.rs"
s, count = re.subn(
    r'assert_eq!\(\s*actual,\s*include_str!\("fixtures/golden/idea-quote-screen.txt"\)\s*\);',
    'std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))'
    '.join("tests/fixtures/golden/idea-quote-screen.txt"), actual).unwrap();',
    p.read_text())
assert count == 1, f"expected one rendered-quote capture assertion, found {count}"
p.write_text(s)
# Prove this fixture is recreated by the capture, rather than merely retained.
(root / "fixtures/golden/idea-quote-screen.txt").unlink()
PY
(cd "$capture" && CARGO_TARGET_DIR=/data/cache/targets/cli-seats-p1 CARGO_BUILD_JOBS=12 nice -n 10 cargo nextest run -p squad-cli -E 'test(no_seats_)' -j 8)
diff -ru "$repo/crates/squad-cli/tests/fixtures/golden" "$capture/crates/squad-cli/tests/fixtures/golden"
git -C "$capture" diff --exit-code -- crates/squad-cli/src crates/squad-ui/src Cargo.toml Cargo.lock crates/squad-cli/Cargo.toml
git worktree remove --force "$capture"
```

A successful capture runs six tests and `diff` prints nothing. The temporary
worktree is removed by the final command. Identical source answers keep the anonymizing
shuffle stable; only the temporary repository path in review/feature is normalized.
