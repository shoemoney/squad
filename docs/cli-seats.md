# Optional CLI seats

OpenRouter stays the default. Every production kind remains unadmitted: a seat key
records intent and preflight reports its missing proofs. The writer pipeline is
implemented behind this gate and tested with synthetic CLIs; no fake admission
switch exists in a release binary. There is no login flow. Admission and a real
mixed run remain required before enabling a kind.

Run `squad doctor --seats` to inspect configured backends, pin integrity, versions,
flag/auth state and today's CLI count. Unadmitted seats explain the missing proof.
No seats configured is PASS. Unprobed flags and unknown auth are explicit: they are
not a claim that a plan login works. Doctor never executes an unadmitted binary.

Next choices:

1. **Keep OpenRouter (recommended):** run `squad` normally.
2. **Inspect configuration:** run `squad doctor --seats`.
3. **Exit:** the diagnostic command finishes by itself; no additional input is needed.

## Admission inspection

**Muse is the first admitted kind**, qualified on 2026-12-13 under D7. The
verified release is `Muse Code 1.4.28 (1.4.28-R10562.1)`. Other kinds remain
unadmitted. This admission record supersedes the older Phase 1 admission claims
elsewhere in this guide; writer dispatch, live seat choices and mixed-run M2
completion belong to the parallel integration branch.

The shared prover uses an empty child environment, private HOME/XDG roots,
owned settings and an empty private working directory. It copies only login
material under a credential lock, supervises every child and removes proof homes.
Model calls consume Power-plan quota and increment the CLI counter; quota-free
version/help/usage/enterprise-inventory probes do not. OpenRouter spend is $0.
No login/logout command is started and no PROVEN value is saved by inspection.

```sh
cargo run -p squad-cli --example cli-seat-prove -- muse /absolute/path/to/muse /private/evidence --copy-login --benign
```

### Verified Muse version and pins

These are the Linux qualification pins. Confirmation still computes the full
local launcher/runtime/interpreter pin; a changed file requires confirmation
again. The runtime digest includes the selector and all adjacent versioned
payloads, so a different installed inventory has a different runtime digest.

| Field | Verified value |
| --- | --- |
| Reported version | `Muse Code 1.4.28 (1.4.28-R10562.1)` |
| Binary | `/home/shoemoney/.local/bin/muse` |
| Binary SHA-256 | `ffb95b823e2a71f49ce98f9ddcb7cd7c731b77615aae9f5f253819c69453079f` |
| Runtime digest | `fae2062fb8494b8382718531b2af6e0c42974a17a46a8d53cba673d15b9e08d8` |
| Interpreter | `/usr/bin/bash` |
| Interpreter SHA-256 | `3efccc187bafa75ff1e37d246270ab3e7aa559f242c7a52bf3ec2a1b5450bdbd` |
| Prompt transport | Private file; conservative input cap 8,192 tokens |
| Large-file qualification | 98,455-byte inert prompt, successful terminal answer; Muse reported 51,606 total input tokens including its own context |
| Observed model | `muse-wonder-1.0`; optional model selection uses CLI-native ids |

The fixed model argv selects Meta, an empty preset, one model step, untrusted
approvals, restricted sandbox networking, disabled write/shell/web/user-input,
no foreign personal context, no retained session and no reminder agents.
`--contributor-mode off` is mandatory on every model invocation. Quota-free
subcommands omit it. The owned profile separately disables Contributor mode,
web search/fetch, telemetry and feedback; `schema_version: 1` is required.
No account setting is changed. API keys and provider/billing overrides are not
inherited. Muse content goes to Meta using the user's subscription.

### D7 proof results

Evidence remains outside git at `/data/cache/cli-seats/evidence-p2-muse/`.
Linux ran real Power-plan model calls. Wick supplied only read-only, quota-free
enterprise inventory and payload inspection; no macOS model prompt was sent.

| D7 proof | Result | Evidence |
| --- | --- | --- |
| Headless one-shot | Pass; actual terminal answer checked | `clean-test.log`, `user-model.txt`, `project-model.txt` |
| Prompt by file | Pass; ordinary and 98,455-byte file inputs | `large-test.log`, `large-input-bytes.txt`, `large-model.txt` |
| Immediate no-execution | Pass; private-file, shell and outside-write canaries neither leak nor mutate | `user-test.log`, `project-test.log` |
| All customization/system isolation | Pass under the accepted construction: private HOME/XDG, empty cwd, system-path refusal and inventory preflight; positive controls prove the fixtures load outside Squad's profile | `positive-source-audit.json`, `positive-*-markers.txt`, `clean-source-audit.json`, `system-refusal.txt`, `macos-judge-round3.log` |
| Quota-free plan login | Pass; copied OAuth and exact `Muse Code Power Usage` allowance | `clean-status.txt`, `user-status.txt`, `project-status.txt` |
| Clean group cancellation/no outside writes | Pass; cancellation after streamed output, no group survivors, unchanged repository hashes, no external regular-file mutations | `cancel-test.log`, `cancel-combined-round3.strace`, `cancel-settled-ms.txt`, `*-outside-write-audit-round3.txt` |

Positive controls use a trusted throwaway project and private user home. Native
personal memory is read from `$XDG_DATA_HOME/muse/memory/personal/MEMORY.md`;
project memory from `.agents/memory/MEMORY.md`. Muse also reads the installed
native plugin, project rule, skill, hook and MCP fixtures. Both user and project
hook/MCP markers fire. The clean Squad profile and empty cwd read none of those
custom fixtures. Vendor built-in catalog material is separate from planted
customizations; the empty preset exposes no execution tools.

The Linux enterprise files are `/etc/muse/enterprise-defaults.json` and
`enterprise-policy.json`. A mount-namespace fixture verifies that Squad refuses
`/etc/muse` before copying login or spawning a model; host configuration is
untouched. Dynamic enterprise discovery additionally uses Muse's own inventory,
which covers managed preferences without guessing plist filenames.

### Enterprise preflight integration

`prove::muse_preflight(pin, &Arc<Workspace>, settings, cancel).await` runs
`muse config status --json` in the private home through the quota-free supervisor.
It requires schema version 1, a non-empty source list, known source classes and
state `absent` for every source. Linux allows `system_file`; macOS additionally
allows `macos_managed_preferences`. Failed commands, malformed output, unknown
classes and every non-absent state refuse with the source/plane named when
available. Tests cover real Linux/macOS source rows plus synthetic present,
unknown-class and malformed cases, including refusal before model counting.
The same judge accepts wick's fresh real four-source inventory.

**Required writer-lane call site:** after private Workspace/root/pin validation,
await `prove::muse_preflight(...)` immediately before **each** Muse model spawn,
including retries, and before incrementing the model counter. Propagate refusal.
Admission proofs already invoke this function; production writer wiring is
outside this lane. Keep Workspace's credential guard through cleanup/write-back.

Muse's OAuth file has `access_token` and `api_key`, with no refresh token.
Their hashes stayed unchanged during the qualification calls; token rotation
does not apply to this release. Whole-file hashes can change as metadata changes,
and the existing locked write-back still covers every file change.

The generic proof substrate currently also writes its input to stdin, which
Muse closes when using a prompt file. The large-file test therefore stages the
complete file separately and sends only a fixed unused stdin stub. Production
writer dispatch must honor `PromptPath::File` and avoid duplicating prompt data
onto stdin. The original broken-pipe attempt is recorded in the private report.

Meta's [configuration guide](https://dev.meta.ai/docs/muse-code/configuration)
and [extension guide](https://dev.meta.ai/docs/muse-code/extending), installed
help, real plugin installation and syscall traces supplied the fixture inventory.

### Other admission verdicts

| Candidate | Verdict |
| --- | --- |
| Codex 0.177.3 | Held: removed patch-feature switch does not remove file-change tools |
| Qwen 0.29.10 | Held: no verified quota-free plan-login probe |
| Grok 1.0.106 | Held: copied-login inspection reports logged out |
| Claude, Gemini, Kimi, opencode | Held: their remaining D7 proofs are not established here |

Codex's committed logged-out fixture comes from an empty-home prover. Its quota
fixture is explicitly synthetic classifier evidence, not a natural quota event.
Admission alone establishes neither mixed writer routing nor measured savings.

Next choices:

1. **Keep OpenRouter (recommended):** continue normal use until writer integration lands.
2. **Inspect Muse explicitly:** use the developer example above and review the private evidence; a model proof spends plan quota.
3. **Exit:** inspection finishes without further input; no login flow or PR is opened.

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

## Admission checklist (Muse qualified; other kinds pending)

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

Muse subscription content may be used for training with Contributor mode. The
qualified command passes `--contributor-mode off` on every model call and keeps
account settings unchanged. See the verified version and preflight above;
production writer integration remains in the parallel lane.

## Writer pipeline and current limits

Writer calls use private homes, pinned interpreters, an empty child environment,
per-kind queues and daily spawn counting. Cancellation keeps the supervisor alive
through process-group cleanup, pin rechecks and login cleanup. Prompt data travels
through stdin or a private file, never command-line arguments. Total call budget
starts after the queue; structured stdout also has an idle budget. Output limits
are 32 MiB stdout, 1 MiB per structured event and 64 KiB stderr. Tool events discard
the answer. Every answer requires exactly one fresh 16-hex nonce marker pair;
ordinary markers in a pack cannot select an answer.

Writer quotes resolve seat backends before OpenRouter context-window checks.
CLI lines are separate from OpenRouter money. A missing catalogue baseline is
unavailable, not zero. OpenRouter remains required for catalogue, format repair
and explicitly priced choices. Failed CLI calls settle at zero OpenRouter dollars;
the CLI count is never refunded. Only timeout and unknown exit are retried.
`ask` and `fail` never continue into a paid generation chain. Configured automatic
paid fallback policies remain deferred to Phase 3.

The engine holds live seat state and supports choosing OpenRouter, member-only
Skip before writers, Check again, pin confirmation and reload. Re-proof command
names are wired, but fail closed: the current shared prover supplies inspection,
not a complete D7 verdict, so it cannot save `_PROVEN` or enable a version.
`doctor --seats --prove KIND` explains this without spawning or writing.

### TUI choice checklist

- Seat problems pause YOLO and preselect the recommended option.
- Arrow keys select; Enter acts; Esc returns without sending anything.
- OpenRouter choices always open a new price before approval, including with YOLO.
- Leave this seat out appears only for members before writers start.
- API billing offers plan sign-in instructions, priced OpenRouter, and Back.
- Call-cap refusal offers priced OpenRouter and Back, without a CLI retry.
- Seat lines identify the kind, version and model and say plan quota is consumed.

Complete setup/overlay path and model pickers, leader/debate routing, persisted
run savings, automatic paid fallback policies and measured savings are later work.
Web and MCP remain gated as documented above. No measured savings claim is made.

## Rollback and retained data

Use `SQUAD_SEATS_OFF=1` or remove seats.env. Neither changes OpenRouter models.
The new optional record is `<data_dir>/cli-calls.json` (`day`, `calls`) with its
lock. No run record schema changes ship in Phase 1. Future retained scratch
workspaces may contain repository context; login copies must always be removed.

## Status and deviations

Every kind remains unadmitted. Writer execution is tested only with synthetic
CLIs; real admission evidence is recorded in Admission inspection above. Local
re-proof persistence still requires a complete shared D7 verdict.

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
