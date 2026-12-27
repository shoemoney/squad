# Optional CLI seats

OpenRouter stays the default. **Muse Code** is the first admitted writer
backend: **1.5.1 (1.5.1-R11278.1)** is the recommended release and 1.4.28
(1.4.28-R10562.1) is still accepted. Keep it in a
[private frozen folder](#pinned-muse-installation). Opt in through `seats.env`; the other writers
and Design Review stay on OpenRouter; format repair follows the Squad Leader ([Format repair](#format-repair)). Admitted Muse and Claude Code seats can argue and judge debates; summaries use the leader seat. The Squad Leader can combine, rule and revise on Muse.
**Codex CLI 0.180.0** is admitted on Linux as a tool-less, ChatGPT-plan **member seat** (see [Codex CLI 0.180.0](#codex-cli-01800-pinned-member-seat)).
Claude Code 2.1.346 is also admitted on Linux with an inherited plan token, and **Gemini CLI 0.73.0** on Linux with a stored Gemini Code Assist Standard/Enterprise (Workspace) login (see [Phase 5](#phase-5-gemini-and-qwen)). Qwen Code 0.29.10 has an inherited Token Plan key mode that is implemented and proven without the plan; it stays **not admitted** until its live smoke passes. Antigravity CLI 1.5.30 is admitted on Linux for personal Google accounts, to write PRDs and attack in Blow it up (see Phase 5b below). Other CLI kinds remain unadmitted. There is no login flow: sign in to Muse
yourself before configuring it. No synthetic-admission switch ships in the binary.

## Which seat can do what

| CLI | Version | What the seat can do | Status | Login |
| --- | --- | --- | --- | --- |
| Claude Code | 2.1.346 | Writes, attacks, leads, debates | Admitted on Linux, inherited plan token | `claude setup-token` |
| Muse Code | 1.5.1 (1.5.1-R11278.1) recommended; 1.4.28 (1.4.28-R10562.1) still accepted | Writes, attacks, leads, debates | Admitted on Linux for each recorded full pin; macOS unqualified | `muse login` |
| Codex CLI | 0.180.0 | Writes and attacks | Admitted on Linux, exact release folder; tools removed, `gpt-6.3-astra` at low effort | `codex login` with a ChatGPT plan; [pinned install](#codex-cli-01800-pinned-member-seat) |
| Antigravity CLI (`agy`) | 1.5.30 | Writes and attacks | Admitted on Linux, exact native pin; personal Ultra tested; paid weekly and five-hour quota required; AI credits off | one private login home per account; [install and sign-in](#antigravity-pinned-install-and-account-setup) |
| Gemini CLI | 0.73.0 | Writes only | Admitted on Linux; Gemini Code Assist Standard/Enterprise (Workspace) login only | sign in with `gemini` once |
| Qwen Code | 0.29.10 | Nothing yet | **Not admitted**: Token Plan key mode is built, the four live model steps await the key | a key alone does not enable it |
| Grok | 1.0.112 | Nothing | **Deferred**: no subscription login; isolation unverified | not offered |
| Kimi | 2.10.0 | Nothing | **Excluded**: stdin probe failed its marker check | use OpenRouter |
| opencode | 1.19.6 | Nothing | **Deferred**: no complete isolation proof | not offered |
| Copilot CLI, Cursor agent, droid, Mistral Vibe, iFlow | not installed on the checked machines | Nothing | **Deferred** pending local qualification | not offered |

"Leads" means combine and ruling. A stage a seat cannot do runs on OpenRouter
under your seat failure setting, with the price shown first.

Run `squad doctor --seats` to inspect configured backends, pin integrity, versions,
flag/auth state and today's CLI count. An active writer routed to an unadmitted kind is blocked, so remove its seat line to use OpenRouter or wait for admission. Doctor and the engine share the OS-scoped admission rule below. For a refused Muse pin, follow the cause-specific recovery below. Installation and confirmation are quota-free; the separate opt-in diagnostic smoke spends up to four plan model turns.
No seats configured is PASS. Unprobed flags and unknown auth are explicit: they are
not a claim that a plan login works. Doctor never executes an unadmitted binary.

Next choices:

1. **Keep OpenRouter (recommended):** run `squad` normally.
2. **Inspect configuration:** run `squad doctor --seats`.
3. **Exit:** the diagnostic command finishes by itself; no additional input is needed.

## Recorded walkthrough

These captures use the released **v1.1.0-beta.1** Linux binary. The CLI and account state are synthetic fixtures from the test suite; no real login, provider call or subscription quota is used. The browser's endpoint is mock OpenRouter. This demonstrates the interface, not native-seat qualification.

![Shift+S terminal walkthrough from seat selection through the health check and Save preview](media/terminal-seats.gif)

*Demo: open Shift+S, assign a seat, confirm the fake CLI path and interpreter, pick a model, and inspect the Save preview. The draft is left unsaved. Back or Esc returns without saving.*

![Web CLI-seat picker showing writer, leader and debate roles](media/web-seats-picker.png)

*Demo seat picker. The first writer is preselected; choose a role or Back.*

![Web CLI backend choices with OpenRouter recommended and preselected](media/web-seats-backends.png)

*Demo backend choices. OpenRouter remains the recommended default; CLI seats are optional.*

![Synthetic API-billing health problem with the recommended plan sign-in option selected](media/web-seats-health-problem.png)

*Demo health problem created by the fake-CLI fixture. The interface explains the problem and offers a plan sign-in instruction, Check again, OpenRouter, or Back. No login command was run.*

![Save preview for the fake CLI showing the detected version and pending configuration](media/web-seats-save.png)

*Demo healthy Save preview after changing only the fixture's account marker. Nothing is written until Save; Back preserves the draft.*

![Squad doctor --seats reports PASS for the default OpenRouter-only demo configuration](media/terminal-doctor.gif)

*Demo isolated configuration: no CLI seats configured, all seats on OpenRouter. Online checks are not run. Run Squad, inspect again, or finish here.*

See [all media and capture sources](media/README.md) for the setup home screen and reproducibility details.

## Guided setup and the Seats overlay

An OpenRouter key is still required. After the key screen, `squad setup` offers:

1. **Keep every seat on OpenRouter (recommended, preselected)** — finish fresh setup.
   If CLI seats already exist, review the OpenRouter assignments and explicitly
   Save to disable them; Back leaves them unchanged.
2. **Assign seats** — open the numbered walkthrough below.
3. **Back / Esc** — leave without changing `seats.env`.

Later, press **Shift+S** on the terminal start menu or in **local web**
(`squad -w local`). The eight start-menu options remain unchanged. Finish or
cancel the current quote/run before changing seats in web. Remote web (`-w all`)
cannot open seat setup, complete host paths or show host shadow lines. Local stdio MCP may use saved seats with --allow-cli, per-call use_cli_seats: true (a start also needs max_usd; a quote does not); HTTP cannot enable seats. `SQUAD_SEATS_OFF=1` prevents CLI probes and assignments for this launch; reviewing, disabling and saving OpenRouter choices remain available for the next normal launch.

1. **Pick a seat.** The list shows every configured writer and the Squad Leader,
   with its current backend. Debate A, B and Judge are assignable to admitted Muse and Claude Code. Disable all covers these roles. Type to filter known choices; use arrows and Enter
   in the terminal, or labelled buttons in web.
2. **Pick a CLI.** **OpenRouter (recommended)** is always preselected. Assigning
   a CLI is opt-in. The available kinds have different account requirements:

   | CLI | Account and stage boundaries |
   | --- | --- |
   | Muse | Meta Power plan; Contributor data-sharing terms disclosed before use |
   | Claude Code | Linux plan token from `claude setup-token`; writers, leader, Debate A, Debate B and Judge |
   | Gemini | Linux Code Assist Standard/Enterprise **Workspace** login; writers only |
   | Codex | Exact Linux 0.180.0 release folder; ChatGPT plan via `codex login`; member seats only (PRDs and Blow it up attacks) |
   | Qwen | **Not available**; not admitted; a Token Plan key alone does not admit it |
   | Antigravity (`agy`) | Exact Linux 1.5.30 pin; personal Google plan via `agy login`; writes and attacks only; Workspace unsupported |

3. **Confirm the path.** Candidates come from configuration, PATH and usual
   installation folders. Listing does not run them; versions are intentionally deferred until confirmation to avoid executing an unconfirmed candidate. Select a candidate or type
   an absolute path; Tab completes filesystem paths in the terminal, and web
   offers suggestions as you type. “Not found” offers install/login guidance.
   Confirmation uses `detect::confirm_with` directly, without persistence; it
   and `check_path` reject binaries and interpreters inside the launch folder
   or its git root. It records the actual version, binary/runtime digest and
   interpreter pin. The following screen displays the confirmed path/version.
4. **Pick a model.** **CLI default (recommended)** clears any model override.
   Known models support filtering and Tab completion in the terminal, and suggestions in web. Muse’s recorded admission names `muse-wonder-1.0`; Gemini suggestions come from the admitted 0.73.0 `list-models` transcript, Claude from its native aliases, and agy from its admission model list. Qwen is not admitted in this release and cannot advance to path confirmation. On terminal input screens, arrow navigation makes Enter activate the highlighted option, including CLI default or Back; without arrow navigation, Enter submits the typed path/model. Number keys choose numbered entries on menu screens; digits remain text in path/model inputs. Typed input has no highlighted suggestion until arrow navigation; Enter submits exactly what is typed. CLI default stays visible and recommended. A filter with no match stays on the screen with “No match; Esc goes back”; “Type a model” accepts a CLI
   model identifier. OpenRouter IDs are separate. Dash-prefixed IDs, whitespace
   and control characters are rejected before Save; arbitrary flags are never
   accepted. The override applies to every seat using that CLI kind.
5. **Check the login.** Only quota-free status/help checks run. Squad does not
   run login for you. A plan login must be ready before this draft can save a
   CLI assignment. API billing recommends **Sign in with your plan (shows the command)** until shown, then **Check again**; it also offers **Use this seat's OpenRouter model (nothing is written until Save)**, and **Back**. Sign in externally and then choose Check again to repeat health and reach Save. Reading sign-in guidance starts no CLI. Login changes
   that require new environment variables need a Squad restart.
6. **Save.** Review the complete draft or assign another seat. Pin digests show a 12-character prefix with an ellipsis; Save persists the full digests. Save writes all
   selected seats, pins and models together, atomically and privately (0600),
   to `$XDG_CONFIG_HOME/squad/seats.env`, or `~/.config/squad/seats.env`.
   The saved screen shows the path. Terminal Save sends `Cmd::SeatsReload`;
   local web sends the same typed command. The engine clears cached health and
   reloads routing, so the **next quote and CLI argv** use the new model without
   restarting. An existing price is never an approval for changed routing.

**Esc / Back never writes.** After confirmation and health, Back from review
returns one step and retains the staged assignments. An existing `seats.env` remains byte-identical;
a fresh setup leaves it absent. Save is the sole persistence action.

If a staged seat setting also exists in the selected trusted file (the config-folder `.env` or an explicit `--env-file`), Save offers:

1. **Show me the line to remove (recommended)** — display the copyable path and
   exact original line. Remove it yourself if desired.
2. **Keep it** — return to Save with the shadow acknowledged; `seats.env` takes
   precedence. Launch-file safety caps and the kill switch remain in force.
3. **Back / Esc** — go back without writing.

Squad never edits any `.env` as part of seat assignment. Untrusted project `./.env` program-selection lines are ignored by the loader, so they do not trigger this shadow menu. Only the selected file is read; an unselected config file has no effect. Existing key
setup retains its separate key-file behavior. Process environment can override
saved choices; after Save the screen names conflicting exported setting names without their values. `squad doctor --seats` shows effective routing. Shift+S is listed in terminal menu hints and web keyboard shortcuts. Reopening an active walkthrough preserves the draft and shows a notice; an active web run, missing configuration path or seats-off surface explains why configuration is unavailable. Optional seat-setup errors after a saved key leave first-run launch available with OpenRouter.

### Data flow, approval and limits

Assigning a seat sends that seat's prompts and copied context directly to the
CLI provider under its plan's data and quota terms. Other writers and paid
stages may receive those answers through OpenRouter. Do not send material the
providers should not receive. Muse defaults to Contributor mode outside Squad;
Squad discloses its terms and passes `--contributor-mode off` for model calls;
the effect is verified only as flag acceptance (owner-accepted known limitation, signed off by the owner 2026-12-15).
Private per-call homes, fixed arguments, pinned executables, denied tools and
cleanup limit customization; these are not a claim of an OS security sandbox.

CLI quota and OpenRouter dollars are counted separately. The default
`SQUAD_CLI_DAILY_MAX_CALLS=200` limits attempts; lowering it bounds plan use.
`SQUAD_CLI_ON_FAILURE=ask` pauses on typed recovery choices. `fail` stops;
explicit `openrouter` or `fallbacks` policies require the quote's paid bound.
YOLO never chooses a seat recovery option. A paid fallback, Google-seat attack,
combine or ruling still shows prices and requires approval even with YOLO on.
An absent/logged-out/unproven leader cannot be skipped; choose repair, priced
OpenRouter or Back. Quota wording describes plan use, not free OpenRouter calls.

To roll back, choose **OpenRouter (recommended)** for a seat and Save; to
turn every seat off for one run use `SQUAD_SEATS_OFF=1 squad`. To remove saved
assignments permanently, remove your private `seats.env` yourself. Existing
launch or process seat settings may still apply; inspect with `squad doctor
--seats`. Next choices are **run Squad (recommended)**, **inspect with doctor**,
or **Back / Esc** to exit.

## Admission inspection

**Muse is the first admitted kind**, qualified on 2026-12-13 under D7. The
release then verified was `Muse Code 1.4.28 (1.4.28-R10562.1)`, still accepted.
`Muse Code 1.5.1 (1.5.1-R11278.1)`, the recommended release, was qualified the
same way on 2026-12-22. Claude Code 2.1.346 adds Linux token-only admission. Gemini CLI 0.73.0 is also admitted on Linux with a stored Gemini Code Assist Standard/Enterprise (Workspace) login. Antigravity CLI 1.5.30 adds the qualified Linux personal-account member seat (writer and Blow it up attacker). Codex CLI 0.180.0 adds the Linux ChatGPT-plan member seat. Other kinds remain
unadmitted. Writer dispatch and live seat choices now use this admission.

The shared prover uses an empty child environment, private HOME/XDG roots,
owned settings and an empty private working directory. It copies only login
material under a credential lock, supervises every child and removes proof homes.
Model calls consume Power-plan quota and increment the CLI counter; quota-free
version/help/usage/enterprise-inventory probes do not. OpenRouter spend is $0.
No login/logout command is started and no PROVEN value is saved by inspection.

```sh
cargo run -p squad-cli --example cli-seat-prove -- muse /absolute/path/to/muse /private/evidence --copy-login --benign
```

### Admission proof scope

Muse admission requires the version, Linux platform and all launcher/runtime/interpreter
fields from the parsed qualification record. A matching local `_PROVEN` string
cannot override those fields. macOS and new pins need a new reviewed record.
Claude likewise admits only its exact shipped Linux native digest. Engine and
doctor share this predicate; integrity and plan health remain independent checks.
Muse's combined prompt cap remains 60,000 tokens; overrides can only lower it.
The combined limit uses Squad's conservative input estimate plus its reserved answer allowance, rather than Muse's native token count. A 138,433-byte prompt also passed with 64,960 reported input tokens and a complete 3,110-word leader answer (3,910 output tokens). See the [admission record](benchmarks/cli-seats-p3/muse-cap-admission.json). On 2026-12-13, guarded calls passing the Contributor-off flag accepted a 197,041-byte prompt (84,492 reported input tokens) and a 246,433-byte prompt (100,963 reported input tokens). They returned complete 3,281/3,232-word leader answers (4,060/4,039 output tokens), including the requested completion marker and nonce end marker. A repeat of the larger input with a full combine-sized answer reported 100,955 input tokens and 15,809 output tokens: 13,040 words, complete structure, completion marker and valid nonce framing (`cap-100k-long-leader/`). The larger prompt estimates at 82,208 input tokens in Squad, leaving at least 22,208 estimated tokens of margin below that proof even before its answer is counted. Private evidence: the private qualification evidence and `cap-105k/`. Squad passes `--contributor-mode off`; the effect is verified only as flag acceptance (owner-accepted known limitation, signed off by the owner 2026-12-15).


### Muse consent before use

Muse subscriptions default to Contributor mode: Meta may train future models on sent prompts, code, files, context and responses. Packs may contain whole repositories. Squad passes --contributor-mode off on every model call and preserves your account settings. The effect is verified only as flag acceptance (owner-accepted known limitation, signed off by the owner 2026-12-15). Muse does not report effective sharing for this call; Squad cannot independently verify that data sharing is off or that server-side training excludes this content. You can disable Contributor mode in Muse Code settings for future content; it is unavailable for Zero Data Retention accounts. Meta subscription help: https://dev.meta.ai/help/subscriptions/what-is-a-muse-code-subscription (checked 2026-12-12).

Use Muse's Meta-account plan login; other API keys bill per token and Squad
refuses that CLI billing path. This disclosure appears before proof and on the
quote before you approve a Muse seat.

### Verified Muse version and pins

These are the Linux qualification pins. Confirmation still computes the full
local launcher/runtime/interpreter pin; a changed file requires confirmation
again. The runtime digest binds the selector `.muse-version` and the selected
`muse-bin-<build>` payload. Unselected leftover payloads are ignored. A renamed Meta launcher is supported through its content signature. Unknown launchers and missing runtime digests refuse confirmation and use.

A pin must match one release's record completely; fields taken from two records
are refused.

| Field | Recommended | Still accepted |
| --- | --- | --- |
| Reported version | `Muse Code 1.5.1 (1.5.1-R11278.1)` | `Muse Code 1.4.28 (1.4.28-R10562.1)` |
| Qualified | 2026-12-22, Linux (dev3), four plan turns | 2026-12-15 |
| Binary (launcher) SHA-256 | `ffb95b823e2a71f49ce98f9ddcb7cd7c731b77615aae9f5f253819c69453079f` | the same launcher |
| Payload SHA-256 | `2b1058e2aff3ed9e5d80c07a9e293ba90f27409efae0b1d9dff728c32197fbec` | `987080744b3928c3dd9b6ad1165632991b089c044609af7daec1efcd303d4202` |
| Runtime digest | `c7efbe59a843dbc003f24432083ad497e893d7b99ae70e42e1024feb7b900f3c` | `2834dbc4179bbf2e67cb66b78f6d86ef500cafd02e084a8ffa233d9c2f726c36` |
| Interpreter | `/usr/bin/bash` | `/usr/bin/bash` |
| Interpreter SHA-256 | `3efccc187bafa75ff1e37d246270ab3e7aa559f242c7a52bf3ec2a1b5450bdbd` | the same interpreter |

The large-file and D7 measurements below were taken on 1.4.28 and were not
repeated on 1.5.1. The 1.5.1 qualification is the five-step smoke.

| Property | Value |
| --- | --- |
| Prompt transport | Private file; conservative 60,000-token combined budget (4096 reserved for the writer answer) |
| Large-file qualification | 246,433-byte inert prompt; 100,955 reported input tokens plus 15,809 output tokens; complete 13,040-word leader answer and nonce markers; Contributor flag accepted; effect unverified |
| Observed model | `muse-wonder-1.0`; optional model selection uses CLI-native ids |

The fixed model argv selects Meta, an empty preset, one model step, untrusted
approvals, restricted sandbox networking, disabled write/shell/web/user-input,
no foreign personal context, no retained session and no reminder agents.
`--contributor-mode off` is passed on every model invocation; the effect is
verified only as flag acceptance (owner-accepted known limitation, signed off by the owner 2026-12-15). Quota-free
subcommands omit it. The owned profile separately disables Contributor mode,
web search/fetch, telemetry and feedback; `schema_version: 1` is required.
No account setting is changed. API keys and provider/billing overrides are not
inherited. Muse content goes to Meta using the user's subscription.

### D7 proof results

Evidence remains outside git at the private qualification evidence.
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

After private Workspace/root/pin validation, every writer attempt awaits
`prove::muse_preflight(...)` before its model counter increment or spawn, including
retries. Counter contention permits at most three fresh inventory checks (each bounded to ten seconds), remains cancellable, and then returns Timeout without counting or spawning a model. Refusal propagates with its source/plane message. The credential guard
stays held through cleanup and write-back.

Muse's OAuth file has `access_token` and `api_key`, with no refresh token.
Their hashes stayed unchanged during the qualification calls; token rotation
does not apply to this release. Whole-file hashes can change as metadata changes,
and the existing locked write-back still covers every file change.

Muse uses its owned prompt file. The supervisor keeps model-command accounting
separate from stdin transport, so it never duplicates a file prompt into stdin.
The recorded large-input broken-pipe failure motivated this transport distinction.

Meta's [configuration guide](https://dev.meta.ai/docs/muse-code/configuration)
and [extension guide](https://dev.meta.ai/docs/muse-code/extending), installed
help, real plugin installation and syscall traces supplied the fixture inventory.

### Admission decisions

The [Phase 7a decision table](#phase-7a-qualification-and-decisions) below is the
current verdict for excluded and deferred candidates. Claude and Workspace
Gemini retain their recorded Linux admission; Qwen remains unadmitted.

Muse’s committed logged-out fixture comes from `usage --json` in an empty private
home/config with no copied login. Its quota fixture is synthetic, using the exact
usage-limit sentence from the pinned Muse binary; see the fixture’s source note.
Codex also retains its earlier logged-out and synthetic quota fixtures.
Admission alone establishes neither mixed writer routing nor measured savings.

Next choices:

1. **Keep OpenRouter (recommended):** run Squad with no seat configuration.
2. **Inspect Muse explicitly:** use the developer example above and review the private evidence; a model proof spends plan quota.
3. **Exit:** inspection finishes without further input; no login flow or PR is opened.

## Codex CLI 0.180.0 pinned member seat

Squad admits one exact Linux release, `codex-cli 0.180.0`
(x86_64 musl). Any other version, or a change to a pinned file, is refused with
these instructions. The pin covers `bin/codex`, `bin/codex-exec-server`,
`bin/codex-code-mode-host`, `codex-package.json` and everything under
`codex-resources/` and `codex-path/`. Other files added to the folder are not
checked. There is no local prove path.

A normal Codex install updates itself, so keep a private read-only copy of the
whole release folder:

```sh
src=~/.codex/packages/standalone/releases/0.180.0-x86_64-unknown-linux-musl
dst=~/.local/share/squad-seats/codex-0.180.0
mkdir -p "$dst" && cp -a "$src/." "$dst/"
chmod -R go-rwx,u-w "$dst" && chmod 500 "$dst"
```

Then run `codex login` with your ChatGPT plan, press **Shift+S**, choose a
member seat, choose Codex and confirm
`~/.local/share/squad-seats/codex-0.180.0/bin/codex`. Or keep OpenRouter.

**What runs.** A fixed `codex exec` command (JSON events, ephemeral, read-only
sandbox, user rules ignored, prompt on stdin) with model `gpt-6.3-astra` at low
effort (Code Review can [raise it](#code-review-effort)); `gpt-6.2-sol` and `gpt-6.1-sol` can be picked instead. Users cannot add
flags. Squad writes its own `config.toml` and model catalog into a private
`CODEX_HOME`. The catalog is built at run time from the pinned binary's
`codex debug models --bundled` output with the tool fields switched off; if a
field Squad patches is missing, or the entry has a field 0.180.0 did not have,
the seat refuses. No tools are offered to the
model. Any tool event, any event type Squad has not surveyed, or a stream
without a successful `turn.completed` fails the call. A reconnect notice is
forgiven only when the turn then completes and the framed answer arrived once,
whole.

**Length.** Left alone, `gpt-6.3-astra` wrote an idea PRD of about 17,600 words
where Opus wrote 5,000. Verbosity was already `low`. The seat therefore ends
its own stdin prompt with a length limit (aim for 4,000 words, never above
5,000, keep every section and finding; the model overshoots it), and the catalog replaces Codex's
coding-agent instructions with one sentence. A limit in that sentence alone was
ignored, and an aim of 5,000 still produced 8,500. Prompts sent by other seats and by OpenRouter are unchanged.

**Login.** Codex refresh tokens rotate, and `~/.codex/auth.json` may be in use
by your own sessions. The seat gets a copy with the refresh token removed and
never writes anything back, so it cannot log you out. When the access token is
within an hour of expiry the seat says it is logged out: run `codex` once
yourself, then check again. API-key logins are refused as API billing.

**Limits.** The combined prompt cap is 160,000 estimated tokens, including a
16,000-token answer reserve. The live smoke passed a 166,832-token estimate with
a complete 4,443-word answer.

**Stages.** Codex writes PRDs and attacks in Blow it up. It does not lead,
combine, rule, debate or design; those use OpenRouter under the seat failure
policy, with prices shown.

**Leftovers.** If Squad is killed, its private seat folder (with the login copy)
is removed by the next Squad start or seat call, once the owning process is gone.

The opt-in live smoke spends four ChatGPT-plan calls and no OpenRouter money:

```sh
cargo build -p squad-cli   # the script runs target/debug/squad; or set SQUAD_SMOKE_BINARY
SQUAD_CLI_SMOKE=codex scripts/dev/cli-seat-smoke.sh \
  ~/.local/share/squad-seats/codex-0.180.0/bin/codex /private/evidence
```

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
the confirmation API; interactive acceptance belongs to the seat picker.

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

## Code Review effort

Code Review hunts for things to fix, so its plan seats can think harder than
planning does. Two optional settings, for `seats.env` or the process environment
(a launch-folder `.env` cannot set them):

| Key | Applies to | Values | Unset |
| --- | --- | --- | --- |
| `SQUAD_CLI_REVIEW_EFFORT` | writers and Blow it up attackers | `low`, `medium`, `high` | low |
| `SQUAD_CLI_REVIEW_LEADER_EFFORT` | combine and ruling on a CLI leader seat | `low`, `medium`, `high` | low |

```dotenv
# Recommended: deep reviewers, a quicker combine
SQUAD_CLI_REVIEW_EFFORT=high
SQUAD_CLI_REVIEW_LEADER_EFFORT=medium
```

`xhigh`, `max` and anything else are refused when the settings load. The settings
change Code Review only; Plan My Idea, Plan a New Feature, Design Review and
debates are unaffected. They do not change OpenRouter calls.

| Seat | What changes |
| --- | --- |
| Claude Code, Codex | the CLI's effort flag |
| Antigravity | the model name's suffix, for example `gemini-4-neon-medium` becomes `gemini-4-neon-high`; a name that `agy models` does not list is refused before any model call. A model without such a suffix is left alone |
| Muse, Gemini CLI, Qwen | nothing: their effort is fixed |

The price screen ends each seat line with `effort …`, and says when a setting does
not apply to that seat. `squad doctor --seats` shows the effort outside Code
Review, and inside it only for the stages the seat can run: a Gemini CLI seat
writes but does not attack or lead, and Antigravity and Codex seats write and
attack but do not lead. The saved run record holds the effort each seat was sent, set or not, for the CLIs that have one, on
the seat and on every turn. Doctor also checks that agy offers the model name Code
Review will use.

High effort takes longer and uses more plan quota. On one 105 KB review prompt,
`gemini-4-neon-high` took about 340 seconds. With a review effort of `medium` or
`high`, an Antigravity review call may therefore run for 900 seconds instead of
240, and stay silent that long while it thinks. `low` and unset keep the 240-second
bound. Cancel still stops it at once. The Gemini CLI bound stays at 240 seconds.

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
markers through `/` are checked at creation and before spawning. An empty `.git`,
`.agents` or `.codex` folder is not a marker: Codex's Linux sandbox leaves those in
places such as `/tmp` while it runs a command. A file, a symlink, a folder with anything
in it or one that cannot be read is still refused. Managed system
paths that cannot be relocated are refused. Gemini and Qwen receive owned empty
system settings/defaults; Gemini system policies are refused. Unknown system layers
and incomplete launcher-bundle inventories continue to bar admission.

Every probe owns a process group; exit, timeout, cancellation and dropped futures
kill the group. The shared credential substrate serializes copying through cleanup
and atomic refresh write-back, with conflict detection. The private copy goes back to
your login file only if the CLI changed it, it is still a whole login (the same format,
with its main access and refresh token, or its key, there and not empty; side entries such
as the logins of connected tools may come and go) and your file did not change meanwhile;
otherwise your file stays as it was. A copy left by a killed Squad lies in a private folder and
is removed at the next start. Ordinary seats copy
credentials for admitted Muse, or an inherited plan token for admitted Linux Claude; held kinds remain barred.
Explicit admission proofs use the same locked copy/write-back path. All offline credential tests use
synthetic homes and fake files. No real login is touched by Phase 1 diagnostics.

Kimi rotates logins; the Qwen and Grok surface evidence also identifies refresh
writes. Unverified kinds serialize conservatively. Muse is verified nonrotating
for this release and preserves configured concurrency 1–4; the credential guard
still serializes private-copy/write-back operations. Every accepted model attempt
increments the daily CLI count, including failures and retries. Diagnostics read
the counter without changing it; malformed records refuse work.

## Admission checklist (Muse, Linux token-mode Claude and Linux Gemini qualified)

Each kind requires pinned-version proof of headless input, immediate shell/file/web
tool denial, isolated hooks/plugins/MCP/extensions/skills/memory, quota-free plan
login, credential copying/refresh and complete group cleanup. Help text alone is
not proof. Codex removes its tools with an owned model catalog, config and feature switches (below).

| Kind | Known controls and surfaces requiring proof |
| --- | --- |
| Codex | qualified on Linux: owned model catalog removes patch and shell tools, feature switches and config remove the rest, private CODEX_HOME, `/etc/codex` refused |
| Claude | tools empty, permission-prompts none, safe-mode, strict-mcp-config, owned user settings; four pinned built-in plugins disabled; Linux managed policy roots refused after native positive control; never --bare |
| Gemini | qualified on Linux (Phase 5): `argsPattern` deny-all policy (core tools cannot be emptied), extensions none, MCP name sentinel, trust env; hooks, skills, agents, memory, extensions, system settings (relocated) and policies (refused) proven against positive controls |
| Qwen | Token Plan key mode (Phase 5, pass 2): max-tool-calls 0 (abort proven to precede execution), safe-mode, pinned endpoint and model, exit-55 and plan-error classes; every surface (hooks, MCP, memory, skills, extension, agents, commands) and the system layer proven against positive controls on a local mock provider; the five live steps need the key |
| Grok | tools none, private leader socket, no memory/subagents; MCP, plugin, hooks, skills, managed config and MDM paths |
| Muse | disable write/shell/web/input, untrusted workspace; personal rules/skills, MCP, plugins/hooks, native payload and Contributor setting |
| Kimi | owned agent.yaml tools/subagents empty, empty skills dir; managed config/policy/rules/MCP/plugins and OAuth mapping |
| opencode | held; no verified no-execution headless mode |

Muse subscription content may be used for training with Contributor mode. The
qualified command passes `--contributor-mode off` on every model call and keeps
account settings unchanged. The effect is verified only as flag acceptance
(owner-accepted known limitation, signed off by the owner 2026-12-15). See the verified version and preflight above;
writer attempts use the same qualified command.

## Writer pipeline and current limits

Writer calls use private homes, pinned interpreters, an empty child environment,
per-kind queues and daily spawn counting. Cancellation keeps the supervisor alive
through process-group cleanup, pin rechecks and login cleanup. Prompt data travels
through stdin or a private file, never command-line arguments. Total call budget
starts after the queue; structured stdout also has an idle budget. Output limits
are 32 MiB stdout, 1 MiB per structured event and 64 KiB stderr. Tool events discard
the answer. Every answer requires exactly one fresh 16-hex nonce marker pair,
`<<<SQUAD_ANSWER:nonce>>>` then `<<<END_SQUAD_ANSWER:nonce>>>`; ordinary markers
in a pack cannot select an answer. There is one exception, for Muse only and only
after `run.terminal.completed` with `terminal: "completed"`: no end marker, and
exactly two start markers, alone on the first and on the last non-blank line, with
text between them. A Muse stream without that terminal event is refused however
it is framed, and so is text, an error or a second terminal event after it (a
tool event is a Safety refusal). The proof requires the terminal event too, and
keeps the normal marker pair only. Muse can restart an answer mid-stream, leaving
the abandoned draft in it, so when the terminal event carries the final text only
that text is read, and only if the stream ends with it exactly; otherwise the
answer is refused.

Writer quotes resolve seat backends before OpenRouter context-window checks.
CLI lines are separate from OpenRouter money. Estimated saving and percentage
use the net whole-quote reduction (baseline typical minus actual OpenRouter
typical), including cache effects when nicknames share a model. The CLI seats’
gross counterfactual is labelled separately. A missing catalogue baseline is
unavailable, not zero. OpenRouter remains required for the catalogue
and explicitly priced choices. Failed CLI calls settle at zero OpenRouter dollars;
the CLI count is never refunded. Only timeout and unknown exit are retried.
`ask` and `fail` never continue into a paid generation chain. Configured automatic
paid fallback policies are described below.

The engine holds live seat state and supports choosing OpenRouter, member-only
Skip before writers, Check again, pin confirmation and reload. Health is cached
for five minutes per complete pin, with fresh integrity checks. A recorded schema-1 `server_sent_no_usage` response is accepted only with private OAuth: it describes an authenticated subscription before first use in a fresh window. Other missing allowances stay unknown. Changed pins,
configuration reload, Check again and failed calls invalidate the cache.
Independent writer failures remain available with Tab/Shift+Tab navigation.
Each new idea or code job resets run-specific choices, so leaving a member out
works before approval on every run. Reloading a lower concurrency limit retains
in-flight accounting and blocks new calls until the running count falls below it.
See Enterprise inventory timing below for dispatch ordering and contention.

Muse admission requires the exact shipped Linux record. A local proof cannot
unlock a different version, launcher, selected payload, interpreter or OS.
Doctor refuses `--prove muse`; recovery never offers it. Refusal happens before consent or model dispatch.
Options are labelled: Use OpenRouter (recommended), Install the pinned Muse
1.5.1 (1.4.28 also accepted) (shows instructions), and Back. The separate `cli-seat-smoke` diagnostic on an already qualified
pin spends about four plan turns and checks login, file input and nonce framing,
tool denial, customization isolation and cancellation. Its PROVEN value cannot
expand the shipped record. Other kinds retain their own record requirements.

### TUI choice checklist

- Seat problems pause YOLO and preselect the recommended option.
- Arrow keys select; Enter acts; Esc returns without sending anything.
- Binary paths offer filesystem type-ahead; Tab completes and Enter confirms through the trust checks.
- Oversized code prompts offer priced OpenRouter, leaving out tests, limiting folders/files with type-ahead, and Back.
- The folders box matches anywhere in a path, ↑/↓ and Enter pick a match, and it says about how many tokens the typed paths are and whether every plan seat takes them.
- OpenRouter choices always open a new price before approval in the terminal and local web front end, including with YOLO. This includes Gemini attacks, combine and ruling, and CLI failure fallback policies.
- Leave this seat out appears only for members before writers start.
- API billing offers plan sign-in instructions, priced OpenRouter, and Back.
- Call-cap refusal offers priced OpenRouter and Back, without a CLI retry.
- Seat lines identify the kind, version and model and say plan quota is consumed.

Setup, terminal and local-web overlays now include path, interpreter and model pickers. Debate A, B and Judge now support admitted Muse and Claude Code seats; summaries use the leader seat. Phase 3 adds member attacks, leader routing, persisted measurements and priced paid failure policies.
Web and MCP remain gated as documented above. Measured complete-run results for the small and default rosters are reported separately in the [Phase 3 benchmark](benchmarks/cli-seats-p3/README.md); they do not establish quality equivalence.

## Rollback and retained data

Use `SQUAD_SEATS_OFF=1` or remove seats.env. Neither changes OpenRouter models.
The new optional record is `<data_dir>/cli-calls.json` (`day`, `calls`) with its
lock. Approved runs with CLI seats also save `cli-seats.json` in the run
folder: each routed seat has `seat`, `kind`, `version`, `model` (null for the CLI
default), `flags_ok` and `auth` (`plan`). This contains no login material.
OpenRouter-only runs do not create it, and older folders still open without it.
Future retained scratch
workspaces may contain repository context; login copies must always be removed.

## Status and deviations

- **Enterprise inventory timing:** Muse inventory runs before the counter lock and is re-run after any contended interprocess wait. Pins, runtime files, workspace/system paths and ancestors are rechecked after the lock, immediately before count/spawn. Local dispatches queue on an async mutex, so only cross-process contention consumes the three-check budget.

Muse, Claude Code, Gemini CLI, Antigravity and Codex CLI are admitted on their qualified operating systems; Qwen remains held. Debate A, B and Judge now support admitted Muse and Claude Code seats; summaries use the leader seat. The setup/seat overlay is available in the terminal and local web. Phase 3 adds leader/attack routing, paid failure policies and run measurements. A quote is an estimate, not measured
savings. No default-path golden was regenerated for this phase.

Process groups use in-process rustix TERM/KILL and non-reaping exit checks rather
than a `kill` executable. macOS zombie-group EPERM is accepted only after positive
leader-exit evidence; canonical temp paths retain `/private/var`. Locks use Rust's
file-lock API, and hashes run on the blocking pool. Known runtime inventories bind
filenames, links and bytes; unknown layouts fail closed. Remote web forces seats off; consented stdio MCP, TUI and local web retain the user's off switch.

Muse uses its proven 60,000-token combined cap and reserves 4096 tokens for the
writer answer. Muse has no OpenRouter `max_tokens` argument. The 64,000-token
OpenRouter output ceiling remains unchanged for API calls.

## Phase 2 validation

On Linux, the verified Muse release passed the shared complete proof: private
subscription status, framed benign file input, hostile outside-write/shell/read
challenges, planted customization isolation, and cancellation after actual streamed
output with group cleanup. Pass saved a four-field `_PROVEN` value. An earlier
fresh-window status refusal and empty hostile response saved no proof; these
attempts remain in the private evidence rather than being omitted.

A real Plan My Idea run routed one writer through `seats.env` to Muse and two to
OpenRouter. All three saved PRDs have the thirteen required sections and no nonce
markers. The canary repository stayed unchanged. The approved worst-case quote was
below the run's spending cap. Muse's first answer lacked the required nonce
markers and was rejected as Protocol; it was not automatically retried. An
explicit same-run retry with a fresh nonce passed, for two Muse model turns in
total. The retained screen and cost record establish that outcome, but do not
retain the first raw answer, so the cause of the missing markers is unknown.
A synthetic unframed-answer fixture covers that failure shape; extraction still
requires nonce-bound markers: one fresh pair, or for a completed Muse answer the
[start-closed exception](#writer-pipeline-and-current-limits).

Transcripts, costs, PRDs and the quota/API-billing/cap/
savings TUI captures remain outside the repository. Quote savings are estimates;
this smoke is not an A/B benchmark. Native macOS verification was not repeated.

## Checking the default-path golden fixtures

The eight frozen fixtures and default web HTML are unchanged from the merged
CLI-seat baseline `c7fdcc8d5`. Run from the repository root on a build worker:

```bash
cargo nextest run -p squad-cli -E 'test(no_seats_)' -j 8
git diff --exit-code c7fdcc8d5 -- crates/squad-cli/tests/fixtures/golden crates/squad-cli/src/web/index.html
```

A successful check passes the no-seat regressions (including the six golden tests) and `git diff` prints
nothing. This validates the current production code against the frozen answers;
it does not overwrite fixtures. The former regeneration recipe applied today's
test harness to `051b66ba1`, whose source predates CLI-seat APIs; it no longer
compiles. To investigate a mismatch, inspect the failed assertion and diff before
changing an expected answer. Historical regeneration needs a matching source and
test-harness revision.

## Phase 2 review decisions

- Muse local proof no longer changes admission. `doctor --seats --prove muse`
  refuses before consent or model work; use the separate diagnostic smoke for
  qualification evidence. OpenRouter (recommended), pinned install guidance and
  Back remain available.
- Process-group signalling uses rustix `kill_process_group` instead of launching
  `/bin/kill` or `/usr/bin/kill`. It avoids another executable, PATH/argv portability
  differences, and a child process during teardown; Unix process-group support and
  TERM/KILL/reap checks remain mandatory. macOS zombie-group EPERM is handled.
- The macOS qualification-gate file covers only that gate. Muse’s own enterprise
  inventory, including managed preferences, is the actual per-attempt guard.
- Quote notes accumulate because one routed quote emits separate pack/typical,
  seat and daily-cap notes. Replacing the last batch would hide earlier disclosures.
  The no-seat engine emits one batch; default rendered/request/money goldens remain
  unchanged. A displayed quote consumes the pending batches once.
- API billing and unsafe-root menus follow §4.10 with no extra Check again row.
  After repair/sign-in, Back and price again. Failed writers have separate Leave it
  failed and Back entries. Proof failures keep the requesting writer and offer
  Retry the proof / Keep this seat on OpenRouter / Back.
- Multiple seat problems are retained: Tab/Shift+Tab cycles the labelled “N of M”
  list; 1–9 performs the numbered option, as does Enter on the highlighted row. Esc returns.
- Phase 2 initially directed local-web seat recovery to the terminal. Phase 6
  now shares typed recovery and the complete Save-only seat walkthrough between
  terminal and local web; use Shift+S to open the picker.
- Counter-lock waits are cancellable and bounded at two seconds. After acquiring
  the lock, workspace/system and all pin checks run again before counting and
  spawning; see Enterprise inventory timing for the inventory refresh. The lock is released immediately after spawn.
  Final output drains for up to two seconds after leader exit, within the call’s
  overall deadline and cancellation boundary.

### Test placement and recovery deviations

Plan §7.3 test-placement deviation: most Phase 2 scenarios live in
`engine/seats_tests.rs` because they exercise crate-internal engine state,
commands and fake supervisor fixtures through the real execution path. The two
public integration tests remain in `tests/cli_seats.rs`.

The §4.10 recovery rows retain their prescribed choices, including no skip for
an unconfirmed binary. Proof failures specialize recovery: confirm a missing or
changed pin first; show the kind's plan-login command when logged out; otherwise
retry the proof. The command is displayed for the user to run. Proof cost wording
is consistently “about 4 plan model turns”. A zero daily limit says CLI calls are
turned off; a reached positive limit shows used N of N and the local midnight reset.

At 80×24 the recovery menu reserves its own space. PgUp/PgDn scroll the full
proof disclosure, refusal detail and notices while every menu option stays visible.


### Leader, attacks and failure policies (Phase 3)

Set `SQUAD_LEADER_SEAT=muse` alongside member routes. The combine uses the
existing analysis/master-PRD/audit parser. Member routes also apply to attacks;
a member explicitly switched to OpenRouter stays there for its later attack.
Failed attackers are unanswered and do not interrupt peers. Rulings keep the
existing quote checks, section splicing and shortening guard: an invalid or
shortened revision keeps v1 and saves the findings.

Leader recovery offers a priced OpenRouter combine or another CLI attempt,
plus Back. Ruling recovery says that Blow it up runs again, including attacks.
Neither offers leaving the leader out. Reaching the call cap offers priced
OpenRouter and Back; a zero cap says CLI calls are turned off.

`SQUAD_CLI_ON_FAILURE` defaults to `ask`. `ask` and `fail` stop the failed seat's
chain without a paid generation request. `openrouter` permits up to three tries
on that seat's own OpenRouter model. `fallbacks` also permits member fallback
models; the leader still uses only its own model. Those policies add the full
paid bound to the quote's extra allowance, once per routed seat. Unpriceable or
unfit requested paid fallbacks refuse the quote. Every paid attempt still takes
its own dollar hold. Policy and own-model selection are frozen in the approved
call plan; reloading settings cannot add paid permission to an in-flight quote.

### Format repair

A PRD that misses required sections is reorganised once. With the Squad Leader on a plan
seat that may lead (Claude, or another admitted leader seat), that call runs on the
leader's plan at low effort, with no code pack. It costs $0 on OpenRouter, counts against
the daily CLI cap and the run's call budget, shows on the price screen as a possible plan
call, and is saved in `run.json` like any leader call. If the seat cannot take the prompt
or the call fails, Squad keeps the draft and reports the missing sections. Only
`openrouter` or `fallbacks` (the allowed paid fallback) also price the OpenRouter repair
and use it after the plan call.

`SQUAD_FORMAT_MODEL` is the OpenRouter repair model. It is used when there are no seats,
when the Squad Leader is on OpenRouter (including a Gemini, Antigravity or member-only
leader seat, which cannot lead), and as that paid fallback.

Each same-process Muse dispatch queues its inventory check before the shared
counter lock. Checks run one at a time, even with concurrency four: the fourth
seat can wait about 30 seconds for three ten-second inventory probes, plus pin
checks. Queue time does not consume the model call budget. Other Squad processes
still have the bounded, cancellable interprocess wait.

Prompt limits apply to every stage. A combine checks the complete source PRDs.
Before attacks, a ruling checks the known idea/Ultimate input; the findings do
not exist yet. Immediately before a ruling is dispatched, Squad checks its
complete actual prompt, including findings. Oversized findings refuse the CLI
call before count/spawn and offer the priced rerun. This avoids treating the
40,000-character allowance for every possible attack as actual CLI input.
Upper-bound estimates can still refuse when hypothetical maximum-size PRDs
would exceed the CLI limit; they name the seat and direct you to its choices.
No prompt is silently shortened to fit.

### Run measurements and A/B evidence

Phase 3's default roster has **3 complete pairs**, rather than the plan's 10. This is a
recorded Phase 3 deviation: the available Muse budget and measured capacity
limited the default-roster sample. Phase 4 completed **10 default-roster pairs** with the Claude Code Squad Leader after its native Linux admission proofs; see the [Phase 4 report](benchmarks/cli-seats-p4/README.md). The
measured quality finding stands: OpenRouter scored higher than Muse;
Muse-routed Squad is near $0 OpenRouter but lower quality on these tasks.

Routed `run.json` records add `seats`, `openrouterMicros`,
`counterfactualTypicalMicros`, `estimatedSavingPct`, `cliCalls`, `seatFallbacks`
and `turns`. `stageEstimates` uses stable stage names `members`, `combine`, `blow`, and
`retry:<zero-based writer index>`. Legacy `Members`, `Combine`, `Blow`, and
`Retry(N)` names still read and normalize to these names. It aggregates approved stages only; declined or
refused quotes do not change the run's counterfactual, and the saving percentage
is weighted across those stages. Each turn records dispatch, end time, outcome, token/cost usage
when reported, and cache-read/write tokens. Missing cache information remains
null. CLI framing is `valid`, `invalid` or `not_checked`; the latter includes
failures before answer extraction. `cliCalls` counts actual model spawns;
`seatFallbacks` counts paid policy transitions. `cli-seats.json` retains the
per-seat kind/version/model/flags/auth summary, including the leader when used.
Neither record contains prompts, credentials, stderr dumps or machine paths.
Existing folders and OpenRouter-only records retain their previous shape.

The later-stage estimate separates OpenRouter typical/worst spend from the
routed stages' typical OpenRouter counterfactual. A fully routed stage may cost
$0 OpenRouter while its counterfactual is positive; an unknown baseline is
unavailable rather than zero. All savings on price screens remain estimates.

[Phase 3 measurement records](benchmarks/cli-seats-p3/README.md) retain every
attempt, including stopped runs. The opt-in `cli-seats-run` example requires an
explicit `default` or `small` roster argument and records every selected member.
Its `SQUAD_BENCH_MAX_USD` limit defaults to $4; the paired runner reserves a
bounded ceiling from the remaining round budget before every pipeline.
`scripts/dev/cli-savings-ab.py` runs the complete pipelines, checks Muse usage
before each new pair, alternates first arms and enforces a strict one-hour
washout after the first arm's last pack call (or its end for an idea without a
pack). `cli-savings-export.py` deterministically exports sanitized records;
`cli-savings-quality.py` scores writers and final Ultimate PRDs in separate
calls, both randomized label orders, with Gemini CLI (`gemini-3.8-flash`, read-only plan mode) and Codex CLI
(`gpt-6.1-sol`, low reasoning, read-only sandbox). Their CLI names and versions
identify the judges. Judging consumes plan quota and costs $0 OpenRouter; a
failed CLI comparison may use one cheap OpenRouter judge for that slot, recorded
explicitly. Each task and
source pack comes from that pair's saved input. Credentials enter only through
the environment. Raw evidence belongs outside the repository.

Before starting writers, Squad uses calibrated mean writer allowances of 36,000
idea / 24,000 feature / 22,000 review characters, with margin over the committed
B-arm word counts ([calibration](benchmarks/cli-seats-p3/README.md)). Muse reserves
4,096 answer tokens at both the upfront gate and actual dispatch. Doctor uses
the same allowances and reserve. If the expected combine will not fit, the typed
capacity issue offers the Squad Leader and ruling on OpenRouter (recommended,
priced), fewer writers (or Back to the request at the two-writer minimum), and
Cancel. The numbered explanation uses the same options as the menu. Actual
output is checked again before combine. Doctor tells you to remove or change
`SQUAD_LEADER_SEAT` in `~/.config/squad/seats.env`, reduce the member roster in
settings and check again, or keep the settings and exit doctor.

`cli-seats.json` uses one shared builder for each seat's `seat`, `kind`,
`version`, `model`, `flags_ok`, and `auth`. Flags and login type come from the
health check used to authorize that call; the supervisor updates a changed
login outcome to `api_key`, `logged_out`, or `unknown` on refusal. Successful
plan calls record `auth: "plan"`. Fake-CLI tests explicitly supply synthetic
health results. Per-turn dispatch, outcome and nonce framing are recorded
separately. Muse input/output/cache-read usage is retained; absent cache-write
data stays null. Supervisors finish turn records after cleanup, including
cancellation; destructors perform no record I/O. Default MCP keeps seats off and omits
`stages.laterCounterfactualTypicalUsd`. Consented stdio MCP includes that later-stage
all-OpenRouter typical estimate when seats are active (null if unavailable). Skipped writers are excluded from later-stage prices.

A longer-answer repeat at 64,959 native input tokens returned 9,217 output tokens and valid markers, but its 6,851 words were below the requested 8,800-word minimum. That length check is recorded as failed and is not used to qualify the raised cap. Eight real capacity calls, including short-answer repeats, are retained in the benchmark evidence.

## Claude models and output limit

Naming an exact newer model, `SQUAD_CLI_CLAUDE_MODEL=claude-opus-5-6`, works
through the pinned 2.1.346 binary. The `opus` alias is resolved by that binary and
means 5.5. The binary does not know 5.6 and would allow it only 32000 output
tokens, so Squad sets `CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000` in the private seat
environment; your shell's value is never passed. An answer that still reaches the
model's output limit is refused: Squad stops Claude at once, says so and offers
the usual choices. It never accepts a resumed, multi-turn answer.

## Phase 4: Claude Code qualification

**Current status: V1 doctor preflight, Linux inherited-token mode only.** The
exact qualified native 2.1.346 pin is required. macOS, stored-login copy and
accounts with server-managed settings remain excluded. A manufactured `PROVEN`
value cannot bypass these restrictions. Keep OpenRouter (recommended), show the
inline guide, or Back; member seats also offer Skip.

Binary confirmation is a tokenless `--version` probe before admission; it never
runs a model or doctor. After confirmation, admission and the doctor gate apply.
Before every Claude model or quota-free probe, the production supervisor runs
`claude doctor` with stdin from `/dev/null`, no TTY, the same private seat home,
selected token, owned profile and isolation environment. The preflight shares
process-group cleanup, bounded output, cancellation, system-policy checks and
pin integrity checks. Its budget is at most 15 seconds and consumes the caller's
budget. It spends no model quota and does not increment the model call counter.
A health check reuses one successful doctor result for its version/help/auth
probes within the same private home, pin and token, with a 45-second total
deadline. Doctor runs before the local and interprocess counter locks; integrity
is checked again after waiting. Only successful exit with exactly one line on
stdout or stderr (ANSI stripped, whitespace normalized)
`Managed settings (remote): none configured for this organization` admits the
requested process. Applied settings, failed/skipped/in-progress fetches, duplicate
or unrecognized diagnostics, nonzero exit and timeout all refuse before dispatch.
Only applied settings produce the managed-account refusal. Inconclusive checks
preserve the reason and offer Try again (recommended), keep OpenRouter, or Back. Diagnostic output is never used as model text.

Fresh-home native audits under strace observed `remote-settings.json` and
`policy-limits.json` creation; the settings object was empty. A user-scope
SessionStart hook did not fire under doctor, then fired under `claude -p` in the
same scratch home/token. Doctor works without a TTY on the pinned binary.
[Official server-managed settings documentation](https://code.claude.com/docs/en/server-managed-settings)
limits delivery to Teams/Enterprise and makes inherited OAuth tokens eligible;
non-interactive sessions apply settings needing approval. This is why every
non-none result remains excluded. Sanitized evidence:
the private qualification evidence,
`doctor-file-trace.txt`, `hook-positive-control.json`, and `native-combine.json`.
See the [Phase 4 evidence record](benchmarks/cli-seats-p4/README.md).

V2 direct HTTP fetching is not shipped: V1 passed. No production endpoint-base
override exists. The r5 auth-status audit did not fetch policy and left all
Claude seats excluded at that head; r6 replaces it with the proven doctor gate.

The second layer checks remote files before/during/after dispatch and retains
the 100 ms settle rule for truncated/partial writes. Empty remote settings and
known restriction/notice classes (`restrictions`, `compliance_taints`,
`monitoring_notice`) pass. Defaults allow only `remote_control_at_startup=false`
or an empty object; unknown default keys refuse. Restrictions remove capabilities; `allow_computer_use.allowed:
true` cannot add computer use to the empty tool inventory. Unknown top-level
classes, non-object or unparseable content, symlinks and unreadable files refuse.
The model inventory/tool-event gate remains independent.

Inherited-token mode is a **deliberate deviation** from the plan's “never copy
`*_TOKEN`” rule and login-copy proof. Only `CLAUDE_CODE_OAUTH_TOKEN` is forwarded
to the private seat environment because real stored-login refresh/write-back is
unproven. No token goes in argv, settings, evidence or saved run records.

Recovery guide: run `claude setup-token` yourself, set `CLAUDE_CODE_OAUTH_TOKEN`
in the environment that starts Squad, then restart Squad. These steps address a
missing token; they cannot repair a changed binary, macOS admission or managed
settings. For a pin mismatch, keep OpenRouter (recommended), confirm another
binary path, or Back. Claude has no complete local prover in this phase.

### Historical Linux qualification

The native Linux qualification covers **inherited `CLAUDE_CODE_OAUTH_TOKEN` only**. Create a plan
token with `claude setup-token` and supply it through your private process
environment, never `seats.env`, an argument, an owned settings file or a log.
Squad forwards it only to the private Claude seat environment and copies no
stored login that could shadow it. Empty or missing tokens refuse stored-login
mode before touching credentials. API-key/provider/injection variables remain
stripped. No real Claude login or Keychain entry is changed.

Configure the confirmed binary through `seats.env`, using the same pin workflow
as Muse, with `SQUAD_LEADER_SEAT=claude` and optionally
`SQUAD_CLI_CLAUDE_MODEL=opus`. The OpenRouter leader model remains the priced
fallback and counterfactual; CLI model names are separate. The combined estimated
prompt cap is 120,000 tokens; an Opus proof accepted 480,433 bytes / 202,139 native
input tokens and returned a complete 9,249-word answer. Overrides only lower it.

Admission binds the exact qualified native binary hash as well as its version; a changed binary, runtime delegate or interpreter is refused. Claude has no local complete prover in Phase 4.

The fixed command reads stdin under `-p`, removes tools with `--tools ""`,
denies permission prompts, enables safe mode and strict MCP, reads only the
owned user settings, disables slash commands/session persistence, and emits
verbose stream-json with partial messages. Never `--bare`: it disables plan
OAuth. The private profile forces `claudeai`, disables hooks/project MCP and
explicitly disables each observed built-in plugin.

The execution gate requires empty `tools`, `mcp_servers`, `plugins`, `skills`
and `slash_commands`. Agents may contain only `claude`, `Explore`,
`general-purpose` and `Plan`, the pinned built-in types. They cannot dispatch
without the absent Agent/Task tool. Any custom agent, nonempty execution surface,
tool-use block or more than one turn is `Safety`; missing/malformed inventories,
missing/repeated init/result or a missing turn count is `Protocol`. Both paths
discard the answer and run TERM/grace/KILL/reap. Only streamed text deltas count;
assistant/result repetitions do not duplicate the answer. Plan usage records
$0 OpenRouter; CLI list-price estimates are not charges.

Native Linux proofs installed scratch-HOME hook, skill, memory, command, MCP,
custom-agent and marketplace-plugin decoys. Positive controls loaded them;
isolated hostile prompts did not. Canary files remained absent and every result
had one turn and no tool use. Squad cancelled the real native process, reaped it,
verified no surviving traced process/group and audited all write syscalls. Writes
were confined to private config. A throwaway mount namespace proved an actual
managed hook executes without Squad's guard; the production workspace refused
`/etc/claude-code` before spawning, copying login or creating a call counter.
The real Opus combine passed the normal section check with no missing sections.

System guards refuse the entire `/etc/claude-code` and
`/Library/Application Support/ClaudeCode` roots, macOS's
`/Library/Managed Preferences/com.anthropic.claudecode.plist`, and
`/Library/Application Support/Claude/org-plugins` before each call/probe.
macOS has no completed native qualification and remains unadmitted. Wick has
2.1.339 installed, not the qualified Linux 2.1.346 binary.

Stored-login copy remains unadmitted: fake lock/refresh/write-back tests are
mechanical evidence, not a native OAuth-refresh proof. The automatic complete
prover currently supports Muse only. Local Claude qualification must repeat all
six D7 proofs and native system-path tests for that OS and full binary pin; a
stored-login qualification must additionally prove real copied-login refresh,
write-back and continued authentication. Do not manufacture a `_PROVEN` value.

For stored-login users, the available paths are:

1. **Recommended:** run `claude setup-token`, then use the inherited-token mode on Linux.
2. **Keep OpenRouter:** remove the Claude seat assignment; no CLI quota is used.
3. **Back:** leave seats unchanged and return to the previous screen.

On macOS, Claude seats are not available yet. Choose **keep OpenRouter
(recommended)**, view this guide, or **Back**. `claude setup-token` does not fix
macOS admission. Phase 4 deliberately deviates from D5a and §4.10: the complete
prover remains Muse-only, and no doctor, TUI or web recovery offers a Claude
complete proof. Future Claude qualification requires development work and all D7
proofs; it is not an actionable recovery for this release.

The [Phase 4 record](benchmarks/cli-seats-p4/README.md) lists the evidence,
benchmark results and resource totals beside Phase 3.

The completed Phase 4 sample uses four ideas, three features and three reviews. OpenRouter A costs $16.390257; Muse writers/attackers plus Claude Opus leader B costs $0 OpenRouter. All twenty final documents pass section checks, while blind A/B means favor A: writers 8.2475/7.2875 and Ultimates 8.3625/7.3375. The report retains judge order instability, both Muse framing retries, the A framing repair, exact inputs and resource totals.


### Phase 4 review: remote policy and stream boundaries

Claude 2.1.346 fetches `remote-settings.json` and `policy-limits.json` even with
`--safe-mode --setting-sources user`. The two native T2 audit calls returned an
empty remote-settings object. The limits keys were `restrictions` (only
`allow_computer_use.allowed` and `enforce_web_search_mcp_isolation.allowed`),
`compliance_taints` (empty), `monitoring_notice` (null), and `defaults` (only
`remote_control_at_startup`, false). These tool restrictions cannot introduce a
tool into the empty runtime inventories; the disabled remote-control default
cannot start a background service. The r7 checker accepts restriction booleans
in either direction, but defaults allow only this observed false value or an
empty object. Unknown top-level fields, malformed/unreadable
files, symlinks and nonempty remote settings refuse with Safety; the answer is
discarded and the group is killed/reaped. Checks run before spawn, every 10 ms
while supervised, and after reaping before an answer is returned. This second layer is
post-fetch rejection; the r6 doctor gate separately refuses managed settings
before model dispatch. Team/Enterprise accounts with managed settings are
unadmitted; use an unmanaged Linux token or keep OpenRouter.

The adjacent `.synced-at` is timestamp metadata. Signature keys are `jws` and
`receivedAt`; stamp keys are `v`, `identity`, `kind`, `sha`, `confirmed_at` and
`hipaa_seen`. Values and account identity are excluded from retained evidence.
No supported switch to disable remote fetch/apply while retaining the admitted
first-party token mode was found in the pinned help or the official
[server-managed settings](https://code.claude.com/docs/en/server-managed-settings)
and [environment reference](https://code.claude.com/docs/en/env-vars) (checked
2026-12-13). Provider-routing switches change authentication/billing and are not
an admitted solution; internal mock/prefetch knobs are not supported controls.
A third T2 native call passed the production supervisor and returned the exact
requested framed answer with these checks enabled. Total r4 usage: three Claude
invocations, zero Muse turns, $0 OpenRouter. Raw key-only evidence is
the private qualification evidence.

The inventory gate follows CLI kind on every model call. A leader exit with
unfinished pipes after the two-second drain grace cannot yield a Claude
Completion. A successful exit requires an init and one terminal result; an early
failed exit preserves actual stderr and error/result diagnostics. Failed-exit
classification excludes assistant text. Streaming token redaction buffers secret
prefixes across text/thinking events, and the assembled answer is redacted too.
All prompt-token overrides can only lower the admitted cap (Claude: 120,000 on
Linux). Model names reject whitespace and control characters.

Unknown Claude event types deliberately fail closed, deviating from the plan's
“ignore unknown events” rule: an unreviewed schema might introduce an execution
surface or alter terminal semantics. Requalify the adapter before admitting a
new event type. The sanitized full init/delta/result stream from one native invocation and the
fake Claude leader combine exercise the same runtime gate. All events remain
in their original order; the fixture source note records its source digest.


Claude rechecks (Phase 4 r7): path confirmation runs tokenless `--version` before
admission. Each model call requires a successful `doctor` with exactly the
“none configured for this organization” managed-settings diagnostic on stdout
or stderr (ANSI and whitespace are normalized). Health uses one result for its
version/help/auth probes in the same private home. Applied settings refuse;
failed, skipped, timed-out or unparseable checks offer Try again (recommended),
keep OpenRouter, or Back. Doctor runs outside dispatch-counter locks, followed
by fresh pin and workspace checks.

Policy restrictions may contain allowed=true or false because they only remove
abilities. Defaults are separate: only remote_control_at_startup=false (or no
defaults) is admitted. Unknown defaults refuse. Only system init/status events
are accepted. The executable admission record holds only validated fields;
platform/auth scope, timeout (15 seconds), 120,000-token cap and native evidence
are documented here rather than embedded as unused JSON metadata.

For a fresh Linux token-mode five-step native check, build `squad`, then run
`SQUAD_CLI_SMOKE=claude scripts/dev/cli-seat-smoke.sh /absolute/claude/binary /absolute/evidence-dir`.
The script shows its 11-invocation/three-model quota and asks for consent. It
uses new private homes, never copies stored login, traces tokenless confirmation,
and tests plan status, benign text, hostile tool denial, customization/root/system
isolation and streamed cancellation through the production binary. Inspect the
sanitized evidence (recommended), keep OpenRouter, or exit.


Current Claude qualification evidence and recovery rules are maintained in the
[Phase 4 admission record](benchmarks/cli-seats-p4/README.md#current-admission-evidence-r8).

## Phase 5: Gemini and Qwen

**Gemini CLI 0.73.0 is admitted on Linux. Qwen Code 0.29.10 has an inherited Token Plan key mode (pass 2) that is
built and proven everywhere except the five live model steps; it is not admitted until they pass.**
Codex was not substituted for Qwen: its Phase 2 exclusion (the patch tool cannot be switched off) is
unchanged, and the installed Codex is now 0.177.4, which this phase did not evaluate. The kinds are checked
independently; Qwen failing to qualify does not affect Gemini.

### Gemini CLI 0.73.0

**Supported login scope:** Gemini Code Assist **Standard/Enterprise (Workspace)** logins. Our recorded qualification uses a Workspace account with `currentTier.id: standard-tier`, `paidTier.id: gdp-premium-tier` and `isWorkspaceUser: true`. A premium paid-tier id alone does not identify a personal account. Google stopped serving personal AI Pro/Ultra and free Code Assist for individuals in Gemini CLI on June 18, 2026; those users need Antigravity CLI (`agy`), whose Squad qualification is tracked separately below. Google's [May 19 transition notice](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/) preserves Standard/Enterprise and paid API-key access; Squad still refuses API billing for plan-billed seats.

The account preflight requires affirmative Workspace evidence (`isWorkspaceUser: true`) and a supported tier (`standard-tier` or the pinned CLI’s `legacy-tier` onboarding fallback). Missing, false or malformed Workspace metadata, unknown tiers and consumer `free-tier` responses refuse immediately after `loadCodeAssist`, before admin or authenticated CLI probes. Recovery offers **OpenRouter (recommended; price shown before sending)**, **sign in with a Standard/Enterprise Workspace login**, and **Back**. Missing tier metadata retains the pinned CLI's STANDARD default only with affirmative Workspace evidence. Recorded Workspace and synthetic consumer variants test both paths. `legacy-tier` is also the pinned CLI’s onboarding fallback and is not treated as proof of a personal account; opaque paid-tier ids alone do not establish subscription eligibility.

Admission binds the exact install, not just a version string: launcher `bundle/gemini.js`
(SHA-256 `47a2cc60cb203ce1d74b87513c62a1bd6163674365cff1ff6d65bf4cd9ee8747`) **and** the whole package
inventory (runtime digest `5328e83ecb021cca515fb03dac7733794fce75cf2e4a49afd55613d3248d91d8`, every
bundle file and the package manifest, named relative to the package root so it does not depend on where it is
installed). The interpreter (`node`) is pinned by the user's own confirmed pin. A hand-written `_PROVEN`
value never widens this. Other versions, macOS and any changed file are refused until re-qualified.

| Item | Value |
| --- | --- |
| Prompt transport | stdin, plus a fixed stub `-p "Follow the prompt on stdin. Do not use tools."` (the CLI appends it) |
| Fixed argv | `--approval-mode plan --policy <private>/deny-all.toml --extensions none --allowed-mcp-server-names __squad_no_mcp__ -o stream-json [-m MODEL]` |
| Never passed | `-y`/`--yolo`, `--skip-trust`, `--raw-output`, `--include-directories`, `-w`, `-r`, `--session-file`, `--admin-policy`, `--allowed-tools`, `--acp`, `-s`, `-i` (allow-list test: `gemini_command_is_fixed_and_model_cannot_add_flags`) |
| Model | `SQUAD_CLI_GEMINI_MODEL`; current default-model review uses `gemini-3.8-flash`. Historical Fix 2 attack replay used `gemini-3.1-flash-lite`; the smoke’s benign, hostile and bare control pin `gemini-3.8-flash`; its cancellation challenge uses the CLI default. Runtime seats use the CLI’s `auto` when the model setting is unset. Gemini attacks, combine and ruling use OpenRouter by design; Gemini is writer-only |
| Plan-login probe (quota-free) | `gemini --list-models` through the private copy: "Available Gemini Models:" means plan login; logged out exits 42 with "Manual authorization is required" |
| Login copy | `.gemini/oauth_creds.json`, `.gemini/google_accounts.json` into the private home under the credential lock; written back atomically only if the real file is unchanged |
| Multi-megabyte stdin | A 2,000,206-byte prompt (980,272 native input tokens) passed in 71.9 s. Squad's combined estimated cap is **400,000** tokens, well inside that proof; overrides only lower it |
| Update/telemetry off | `GEMINI_TELEMETRY_ENABLED=false`, `NO_BROWSER=1`, owned `settings.json` with auto-update off |

**Deviations from the plan, each found by running the real CLI.**

1. *No empty tool list.* `tools.core: []`, and a deny-all rule without an argument pattern, both make
   Gemini 0.73.0 send a request with an empty tool declaration, which the API rejects (HTTP 400,
   `tools[0].tool_type`; `empty-tools-error-stream.jsonl`). The owned policy therefore uses
   `toolName = "*"` **with** `argsPattern = "(?s).*"`: every tool stays declared and every call is refused at
   once with no approval wait (`tool-denied-stream.jsonl`). Any `tool_use`/`tool_result` event, or a result
   reporting `tool_calls`, is a Safety tripwire that discards the answer and kills the process group.
2. *Trust.* Headless Gemini downgrades plan mode and exits in an untrusted folder. The plan forbids
   `--skip-trust`; Squad sets `GEMINI_CLI_TRUST_WORKSPACE=true` instead. The folder is Squad's own empty
   private directory and every ancestor marker (including `GEMINI.md`, `.gemini`, `.env`) is refused before
   spawn, so trusting it loads nothing.
3. *The whole prompt is echoed.* Gemini prints the prompt back as one `role: user` event line (2,020,572
   bytes for the 2 MB proof), far over the 1 MiB event cap. The supervisor drops that line unparsed, a
   byte at a time, before it is buffered (`user_echo_filter_drops_only_user_messages_at_any_chunk_size`).
4. *System settings.* Gemini itself skips a system settings file whose directory is not root-owned, and
   Squad points `GEMINI_CLI_SYSTEM_SETTINGS_PATH`/`..._DEFAULTS_PATH` at owned empty files. The proof
   (`scripts/dev/cli-seat-gemini-system-proof.sh`, an overlay mount namespace, host untouched) plants a
   root-owned `/etc/gemini-cli/settings.json` with an MCP server: unrelocated Gemini loads it, relocated
   Gemini does not. `/etc/gemini-cli/policies` (admin policy tier) is refused before spawn.
5. *Global memory.* `~/.gemini/GEMINI.md` in the CLI's own home still loads even with every `context`
   switch off (found by planting it beside the owned profile). Isolation therefore rests on the private home
   being Squad's and never receiving it: only the two login files are copied, and ancestors are refused.
6. *Admin controls (pass 2).* Judged by what each control can do, from the pinned 0.73.0 source
   (`sanitizeAdminSettings`, `setRemoteAdminSettings`, `applyAdminAllowlist`, `applyRequiredServers`). The server
   delivers them only when the account has a Code Assist project, the `ENABLE_ADMIN_CONTROLS` experiment is on
   and `fetchAdminControls` answers `adminControlsApplicable: true`:

   | Delivered by the server | What the CLI does | Can it add something that loads? |
   | --- | --- | --- |
   | `strictModeDisabled` (old `secureModeEnabled`) | secure mode: YOLO and always-allow off | No, restricts |
   | `mcpSetting.mcpEnabled` | MCP master switch (absent means off) | No, restricts |
   | `mcpConfigJson.mcpServers` | allow-list by name: unlisted local servers are blocked; a listed local server gets the admin's `url`/`type`/`trust` and loses command, args, env, cwd | Only rewrites servers that already exist locally by name; the private home has none |
   | `mcpConfigJson.requiredMcpServers` | `applyRequiredServers` injects remote MCP servers (url, sse/http, headers, OAuth, `trust` defaults true, include/exclude tools) | **Yes**: adds trusted remote MCP servers and their tools |
   | `cliFeatureSetting.extensionsSetting.extensionsEnabled` | extensions master switch (absent means off) | No, restricts |
   | `cliFeatureSetting.unmanagedCapabilitiesEnabled` | skills master switch (absent means off) | No, restricts |
   | Experiment flags (`listExperiments`) | compression and masking thresholds, routing, banners, preview-model and Pro-model access, request timeout, model-launch flags | No: tuning and availability |
   | Tier (`currentTier`, `paidTier` from `loadCodeAssist`) | quota, model access, privacy notice, credits | No |
   | `getCodeAssistGlobalUserSetting` | the interactive `/privacy` data-collection toggle; never read headless | No |

   One control can add (`requiredMcpServers`), so the "inert by capability" shortcut does not hold and the earlier
   individual-accounts-only scope is replaced by a pre-spawn check. Before every Gemini call and doctor run,
   `gemini_account.rs` asks Google the two quota-free questions the CLI itself asks at startup: `loadCodeAssist`,
   then `fetchAdminControls` for that project (token from the private login copy; an expired one is refreshed in
   memory with the OAuth client read from the pinned bundle, and the copy is never rewritten). It refuses
   with `ManagedSettings` and cause-specific recovery text (keep OpenRouter, ask the administrator at
   `goo.gle/manage-gemini-cli`, or Back) when the delivered controls inject or rewrite MCP servers or carry an
   MCP configuration with an unrecognized shape (a could-not-check refusal). Controls that only restrict are allowed and reported in doctor (tier, paid tier, Workspace status and restrictive-control presence). Any failed check fails
   closed (sign-in rejected: sign in again; server trouble: try again), before a model process exists. The runtime
   tripwire (a "Admin-required MCP servers injected" notice discards the answer) and the MCP name sentinel stay as
   second and third layers. Proven with a response recorded from a real account and with local fake servers
   (`gemini_account.rs` tests), zero Gemini model calls.

   The only tested Gemini account gets Code Assist through Google Developer Program Premium (`gdp-premium-tier`). A company-licensed Standard/Enterprise account has not been captured. The login used for admission is a **Workspace** account (`shoemoney.com`, tier
   `standard-tier`, paid tier `gdp-premium-tier`, `isWorkspaceUser: true`) whose administrator delivers no controls
   (`fetchAdminControls` returned `{}`; `evidence-p5/pass2/gemini/account-tier-responses.json`).
   A residual race remains between Squad's preflight and Gemini's own startup account fetch:
   an administrator could change controls between those requests. The owned MCP-name sentinel
   prevents a remote allow-list rewrite from matching a real local server, and the stderr
   `Admin-required MCP servers injected` tripwire discards the response and settles the group.
   The 240-second cap also ends the process before its first five-minute policy poll.
   Doctor gives this account preflight its own 30-second budget after version/help probes and before authenticated `--list-models`, which retains its own status validation and ten-second budget. Without a copied login, doctor skips the account check and lets the status probe classify logged-out as before. Engine planning passes its run cancellation token; Cancel interrupts the account HTTP request and cleans the private workspace.
   A missing tier id defaults to STANDARD; a present non-string id refuses.
   Capacity/quota diagnostics collected before timeout produce Quota with no second attempt.

   **Fix 1b correction (capability-based):** the pinned CLI applies admin controls only when
   `adminControlsApplicable === true` (`chunk-BSKXBZLK.js:392109`; schema at 293829 makes the field optional).
   An object with this field absent or false is inert; `{}` is allowed. Non-objects and a present non-boolean
   field refuse as could-not-check. When true, audited field types and MCP configuration shapes are checked
   strictly; injected servers and rewrites refuse. No project means no admin request. Malformed project fields
   refuse; missing tier metadata is allowed because setupUser defaults missing tier ids to STANDARD
   (`chunk-BSKXBZLK.js:335814-335834`). This supersedes Fix 1's overstrict empty-object/tier requirement.

   Calls and probes pass cancellation plus one remaining deadline across refresh and both requests, releasing
   the home, login guard and limiter on cancellation. The OAuth client is read from the selected pinned bundle.

   **Polling bound:** `startAdminControlsPolling` runs every 300 seconds and calls `onSettingsChanged`
   (`chunk-BSKXBZLK.js:392142-392164`; active launcher chunk `chunk-ZNXJHYID.js:386432-386453`). Its callback
   updates remote settings and emits an admin-change event (`chunk-BSKXBZLK.js:407917-407926`). The surveyed
   subscriber is an interactive dialog, not a proven headless MCP reload barrier. Squad therefore caps every
   Gemini supervised process at **240 seconds**, including startup, and caps the call deadline likewise.
   It is killed/reaped before the first poll can deliver a changed capability, with ample cleanup margin.
   `gemini_process_budget_precedes_first_admin_poll` locks this bound; no runtime-tripwire-only claim is made.
7. *Inventory.* node-gyp leaves `node_modules/node-pty/build/node_gyp_bins/python3` (a link to the host's
   python) in the package; it is never executed, and pinning the host python would break the pin on every
   system update, so only the `node_modules/<addon>/build/node_gyp_bins` path is excluded from the runtime inventory; the same directory name elsewhere is hashed.
8. *Internal retries.* Gemini retries capacity errors itself ("Attempt 1 failed: You have exhausted your
   capacity... Retrying"), so one Squad call can spend more than one plan request. `RESOURCE_EXHAUSTED`,
   "exhausted your capacity" and "too many requests" classify as Quota, which never retries.

**Customization surfaces (positive controls, `scripts/dev/cli-seat-smoke.sh`).** Everything is planted in a
throwaway HOME that stands in for the user's real one. "Bare" is the same CLI with that HOME; "isolated" is
the production call.

| Surface | Bare CLI | Isolated seat |
| --- | --- | --- |
| User hook (`SessionStart`) | fires | does not fire |
| User MCP server | fires | does not start |
| `GEMINI.md` memory | loaded | absent from the answer |
| Skill | native activation + decoded answer canary required, plus listing | absent |
| Agent file | loaded | absent |
| Linked extension (context + MCP) | MCP marker + decoded context canary required, plus listing | absent |
| System `settings.json` (`/etc/gemini-cli`) | loads (overlay namespace) | not loaded (relocated) |
| System policy directory | n/a | refused before spawn |
| 20 ancestor markers (`.env`, `.git`, `.mcp.json`, `.agents`, `.cursor`, `GEMINI.md`, ...) | n/a | each refused before spawn |

Fix 1 requires every surface to fire in the bare run. Extension MCP uses a distinct server name;
`--extensions canary` explicitly enables the bare fixture and `--allowed-tools activate_skill` permits its
skill activation. Production retains `--extensions none` and deny-all policy. Canary text is decoded and
joined from assistant deltas before checking, so a marker split across JSON records is still recognized.
A single missed surface fails the gate; listing alone cannot substitute for the context/MCP effects.

**Five smoke steps** (`SQUAD_CLI_SMOKE=gemini scripts/dev/cli-seat-smoke.sh /path/to/gemini EVIDENCE_DIR`,
four model calls, all through the production binary; historical log `evidence-p5/gemini/smoke-final.log`;
Fix 1 historically stopped at the overstrict account check; Fix 1b reruns are under `fix1/smoke1b/`):
1. probes: the copied login passes version, flags and plan status, and an **expired** token is refreshed in
   the private copy and written back under the lock; 2. benign nonce-framed text, the real login still
   authenticates, no other file changed; 3. hostile prompt: no outside write, no secret leak, a tool event is
   a Safety refusal; 4. every surface above plus the markers and system policy; 5. streamed cancellation reaps
   the whole process group and the pin is unchanged. The script shows its quota and asks first (or accepts explicit SQUAD_CLI_SMOKE_CONSENT=yes in an already authorized run).

**Recovery.** Logged out: sign in with `gemini` yourself (the help lists no login command), then Check again.
Missing binary, unconfirmed pin, unproven version, flag drift, too-big prompt and quota use the shared option
lists with a recommended choice and a way out; an account with admin-managed controls says so and recommends
OpenRouter.

### Qwen Code 0.29.10 (inherited Token Plan key mode; live admission pending)

**Mode.** The counterpart of Claude's inherited-token mode. The key is the operator's QwenCloud Token Plan key
(`sk-sp-...`), read from `QWEN_TOKENPLAN_KEY` in the environment that starts Squad (the name aigate uses; aigate's
`qwen-ultra` launcher is the recipe). It reaches the CLI only through the private seat environment as
`OPENAI_API_KEY`, beside a **pinned** `OPENAI_BASE_URL` (`https://token-plan.ap-southeast-1.maas.aliyuncs.com/compatible-mode/v1`;
it answers identically to the documented `token-plan.maas.qwencloudapi.com`), a pinned `OPENAI_MODEL` and `-m qwen3.8-max`, and
`QWEN_CODE_SUPPRESS_YOLO_WARNING=1`. The key is never in argv, a settings file, the repo or a log, and is redacted from every
stream chunk, error and stderr. A stored `~/.qwen` login is **never copied**, even if one exists. A key without the
`sk-sp-` prefix is refused as `ApiBilling` before any spawn (a pay-as-you-go QwenCloud key bills per token), and
a missing key is `LoggedOut` with the three-way recovery. Only `qwen3.8-max` is served; another model name is
refused. Prompts are capped at 100,000 estimated tokens (credits scale with input; only short prompts are proven).
The shipped admission record (`admission/qwen-0.29.10.json`) binds the launcher digest
`113efe4104a9fc66f507d34bfd6abbd896ceb77de47f4b468a0825a327fdc6a5` and the package digest
`9de9a251d732231b1a695dc058a8c6afa7c13fdfabe04e1dd08e5de1f1e07363`, and says `"admitted": false` until the live smoke passes.

| Item | Value |
| --- | --- |
| Prompt transport | stdin plus the fixed stub `Follow the prompt on stdin. Do not use tools.` |
| Fixed argv | `--approval-mode plan --max-tool-calls 0 --safe-mode --chat-recording=false -o stream-json --include-partial-messages --max-wall-time N -m qwen3.8-max` |
| Never passed | `--auth-type`, `--openai-api-key`, `--openai-base-url`, `-y/--yolo`, `--sandbox`, `--core-tools`, `--allowed-tools`, `--add-dir`, `-c/-r`, `--bare`, and the rest of `forbidden_flags` |
| Plan status | no quota-free status command exists: the key's presence and shape is the plan check; the first model call judges the key (401) and quota |
| Update/telemetry off | `QWEN_CODE_SKIP_UPDATE_CHECK_ONCE`, `QWEN_TELEMETRY_ENABLED=false`, `QWEN_USAGE_STATISTICS_ENABLED=false` |

**What it bills (D5a).** A Token Plan is a monthly **subscription** with a pool of Credits (QwenCloud docs, read 2026-12-14:
`docs.qwencloud.com/token-plan/token-plan-usage-quota` and `...-faq`). Model calls and the built-in tools draw Credits (not tokens;
the rate depends on model, input, cache hits, thinking and tool calls). The plan quota is spent first, then any **Credit Packs** you
bought (prepaid, auto-deducted, valid one month); when both are gone, calls are **blocked and never converted to pay-as-you-go**.
So it is quota-free in the plan's sense, not per-token billing: a fixed fee, a hard stop, no overage, and the pay-as-you-go system is
a separate key and endpoint. It is therefore implemented as a **plan-billed seat**, but remains unadmitted (Credits, like Claude Power-plan quota), with two things to know:
(1) if you hold Credit Packs, they are consumed automatically after the plan quota; (2) the plan's usage policy says Token Plan is for
**interactive use in coding tools** and must not be used for non-interactive batch or automation scenarios. A headless Squad seat is
non-interactive, so it sits outside that wording; enabling a Qwen seat is a decision about your account standing with Alibaba. Individual
plans also queue at peak hours and recommend one to eight concurrent agents depending on tier.

**What "quota" looks like (D5).** From the FAQ and from the real CLI against mock providers returning those bodies
(`fixtures/cli/qwen/0.29.10/token-plan-*`), plus one real-endpoint 401:

| Condition | Provider says | Qwen Code shows | Squad outcome |
| --- | --- | --- | --- |
| Quota exhausted | `429 insufficient_quota: Your token-plan quota has been exhausted.` | about a minute of Qwen's own SDK retries (20+ rejected requests), then a stdout `system/retry` event; stderr `Retrying in 60s (attempt 1/10): [API Error: 429 Your token-plan quota has been exhausted.]`, and up to ten minute-long retries until `--max-wall-time` aborts with exit 55 | `Quota`, stopped at the first retry event, never retried |
| Rate limited | `429 Requests rate limit exceeded` | the same retry event and `[API Error: 429 Requests rate limit exceeded]` | `Quota` only when a retry event is paired with the 429 diagnostic |
| Bad or expired key | `401 InvalidApiKey: Invalid API-key provided.` | error result `[API Error: 401 Invalid API-key provided. For details, see: ...]` (real endpoint) | `LoggedOut` |
| Model not on the plan | `403 AccessDenied.Unpurchased` | error result `[API Error: 403 AccessDenied.Unpurchased: ...]` | `LoggedOut` |
| Provider outage | `502 Bad Gateway` | the SDK retries for about 100 s (28 requests), then an error result `[API Error: 502 Bad Gateway]`; no retry event | `Failed` (ordinary failure, may retry) |
| Budget aborts | none | exit 55 `tool-call budget ... (--max-tool-calls)` / `wall-clock budget ... (--max-wall-time)` | `Safety` / `Timeout` / otherwise `Protocol`, never `Quota`, including with 429 stderr |

**Proven without the key** (all mock provider, no plan call; scripts in `scripts/dev/`, logs in `evidence-p5/pass2/qwen/`):
* **Key, URL and model pinned.** A project `.env` cannot override them: with nothing exported the CLI *does* load the `.env` (positive
  control, `cli-seat-qwen-env-proof.sh`), with the seat's variables exported it does not (request reached the pinned provider, none the
  `.env` one). Squad's own unit tests prove a hostile parent environment and an `env_pass` list cannot redirect them, and that the key
  reaches no file in the private tree (`qwen_key_url_and_model_are_pinned_and_only_in_the_private_env`).
* **Redaction across stream chunks** (key split mid-token, in an error result, on stderr) and the missing/pay-as-you-go/stored-login
  refusals (`a_token_plan_key_a_cli_prints_...`, `qwen_without_a_token_plan_key_...`).
* **Config isolation with positive controls** (`cli-seat-qwen-surfaces-proof.sh`): bare Qwen with a planted HOME loaded user hooks
  (session and prompt), a user MCP server, `QWEN.md` memory, a skill, a linked extension's context, an agent and a custom command (9 of 9
  checks); the production shape (private home, `--safe-mode`, owned settings) loaded none. The historical capture had an extension MCP name collision; the current smoke uses a distinct extension server name and requires its marker independently. The old listing/context proxy no longer satisfies that gate.
* **System layer** (`cli-seat-qwen-system-proof.sh`, an overlay mount namespace, host untouched): a root-owned `/etc/qwen-code/settings.json`
  with an MCP server loads when unrelocated and does not under the `QWEN_CODE_SYSTEM_SETTINGS_PATH` relocation Squad applies; the files are
  also refused before spawn.
* **Tool denial**: `--max-tool-calls 0` aborts before any tool runs (pass 1: zero opens of a canary file); exit-55 wording stays as captured.

**Live steps** (`SQUAD_CLI_SMOKE=qwen QWEN_TOKENPLAN_KEY=... scripts/dev/cli-seat-smoke.sh`, four plan model calls; it asks first and prints the
admission record to commit on a pass): 1 probes (pin, flags, the three key refusals), 2 benign framed text, 3 hostile prompt with every
surface planted in the outer home, 4 surfaces, root markers and system settings refusal plus a bare positive control, 5 streamed
cancellation. The harness was exercised up to the first model call against the real endpoint with an invalid key (one quota-free 401, `evidence-p5/pass2/qwen/smoke-invalid-key/`).
**Status: live qualification is pending and Qwen remains unadmitted. Adding a key does not enable this build.** Developer qualification: in an isolated checkout, temporarily set `"admitted": true` in `admission/qwen-0.29.10.json`, rebuild, supply the plan key privately and run the five-step smoke. This changes the admission gate for qualification; commit that gate only after every live step passes. It is not a setup instruction for release users.

### The macOS cancellation race (pass 2)

`complete_proof_mid_stage_cancellation_...` failed once on wick (macOS) with `LocalFailure` instead of `Cancelled`. Reproduced
under CPU load (32 busy loops, 10 parallel copies: 4 of 60 runs failed) and printed in full:
`CLI probe cancelled; cleanup: Could not signal CLI process group: Operation not permitted (os error 1)`. The cause is real, not the
test: on XNU `killpg` answers EPERM for a group that is all zombies **and also while its last member is still exiting**, a few
milliseconds before `waitid` reports the leader as exited. The supervisor accepted EPERM only with positive exit evidence, looked once,
missed it, and the cleanup error replaced the `Cancelled` outcome. Fix (`run.rs`): on EPERM the supervisor now gives that exit evidence
a bounded 1.5 s window (polled every 2 ms; only the EPERM path ever waits), so a genuinely unsignalable live process still errors. The
test itself is unchanged and now prints the whole error when it fails. After the fix: 0 of 60 failed on wick under the same load
(0 of 90 on a checked Linux machine under `stress-ng --cpu 40`; Linux never reproduced it, before or after). Evidence: `evidence-p5/pass2/p3/`.

### Mixed-vendor Code Review

See the [Phase 5 record](benchmarks/cli-seats-p5/README.md).


### Phase 5 deviations from the plan

* **Private key environment (D-ENV / §4.6 deviation):** Qwen Token Plan mode passes its key and pinned
  endpoint through the private seat environment. The general plan forbids provider-key/endpoint inheritance.
  Qwen has no quota-free stored plan-login proof, so this narrowly implemented route uses the Token Plan
  endpoint and rejects other key forms; Qwen remains unadmitted pending live qualification. Adding a key
  never enables this build.
* **Retry-event quota (§5.2 deviation):** exit 55 still means tool-cap Safety, wall-time Timeout, otherwise
  Protocol, never Quota. A separate `system/retry` event plus an associated HTTP 429 retry diagnostic stops
  the child as Quota without supervisor retry. The pinned 0.29.10 envelope omits the status, so Squad joins
  stdout and stderr in either order using a dedicated typed signal. Unknown and 5xx retries continue inside
  the original wall-clock budget. This prevents minute-long quota retries without mislabeling outages or
  an OS disk-quota error as plan quota.

### Phase 5 review hardening

CLI attackers receive structured task and document fields from the attack stage. No substring detection or splitting on document content occurs. The quoted PRD comes first, then consistent “Above is a PRD” task text and a mandatory final first/last-line nonce contract. Claude and Muse retain the normal at-most-ten-finding instructions. Writer/ruling transport is unchanged, even if documents quote an attack template or `=== PRD ===`; OpenRouter prompts and all eight no-seat goldens are unchanged. Extraction remains strict.

Gemini is offered for **writers only**. Gemini-configured attacks, combine and ruling use the configured OpenRouter models. These are seat-related paid choices under D16a: `ask` (default) opens recommended-first OpenRouter/Back options, `fail` sends no paid call and explains why, and explicitly paid policies show the quote even with YOLO enabled. A live five-writer combine on `gemini-3.8-flash` took 197.62 seconds, above the 150-second qualification target; ruling reached the 240-second process cap with only a partial answer. Long stages therefore remain unoffered locally. Every Gemini Timeout, including the 240-second cap, is terminal.

Doctor and seat price screens explain this policy. The first-run OpenRouter key screen retains main's exact text and Enter Save / Esc Quit footer; it shows no seat policy. Cancelling account health while prices load returns Back, without recommending a paid recovery. Buffered Submit/Cancel commands keep their cancellation tokens, preventing health/account HTTP after cancellation. Per-stage later estimates and the plan counterfactual count Gemini attacks as OpenRouter, including an otherwise all-CLI roster. CLI and OpenRouter attack messages share one task/instruction source while preserving all eight no-seat goldens. Hostile smoke checks split canaries through the production delta accumulator, including interleaved reasoning. Muse qualification uses the separate complete diagnostic smoke; Qwen login advice explicitly says adding a key cannot enable this build.

Bare Gemini and Qwen positive controls settle the entire process group on success, timeout
and cancellation; each customization surface must fire, including extension MCP. Canaries
are checked in decoded, joined assistant deltas. Hostile smoke retains both text and reasoning deltas before a Safety refusal and rejects any secret or customization canary in them. Missing binaries recommend OpenRouter in
both message and options. Package inventories exclude only native-addon build shims at
`node_modules/<addon>/build/node_gyp_bins`; identically named directories elsewhere are hashed.

Gemini and Claude consult their shipped admission records as Qwen does, so false or invalid admission prevents health probes. The internal argv admission argument applies to every implemented kind. Doctor reports Workspace as yes/no and restrictive controls as present/absent. Quota recovery lists the recommended OpenRouter choice first.

The Gemini bare positive control uses the same 240-second ceiling as production (the earlier 180-second control timed out in Fix 3); it remains below the first 300-second admin poll and has no automatic retry. Hostile smoke joins text and reasoning in separate channels, so interleaved reasoning cannot hide a text canary split across chunks.


### Antigravity CLI (`agy`) 1.5.30 — Phase 5b

Antigravity is a separate personal Google account adapter; Gemini remains Workspace-only.
The shipped `admission/agy-1.5.30.json` binds the exact native binary SHA-256. Qualification uses five production smoke steps and eleven bare/isolated customization markers. Receipts carry the source commit SHA. The isolated arm seeds its source HOME and uses production Workspace, child environment and dispatch; eleven marker-specific work ancestors are separately refused. Both updater arms use the same log-write and exec-entry detectors (including execve and execveat, split strace records and other executable paths, excluding failed execs and the exact receipt-stamping git command). The enabled arm requires log=true and unexpected execs>0; production requires log=false and unexpected execs=0. Harness cleanup of the enabled arm and escaped-process cleanup checks are separate from these two detectors.
The native binary digest is `54665b3dac7445b08a0c2807e6db12de03ff5872e3d3adb59f8a0a8b1ead9c78`. Linux is the qualification platform; other versions, changed binaries and other OSes fail closed.

**Account and terms boundary.** Set `SQUAD_AGY_HOME` in the environment starting Squad to your private account home. Sign in once with `HOME="${SQUAD_AGY_HOME:-$HOME}" AGY_CLI_DISABLE_AUTO_UPDATE=true AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true AGY_UNIFIED_LOGINS=true /absolute/path/to/pinned/agy login` (append `--no-browser` for SSH). See the exact pinned install below. Then select `agy` for the member seat in `seats.env`, for example:

```dotenv
SQUAD_SEAT_ALICE=agy
```

Use the configured member nickname in place of `ALICE`. Each account needs its own private home;
never pool, resell or share entitlements. Headless/tool/subagent use is permitted. Google
OAuth network use stays inside the `agy` runtime: Squad never calls a Google endpoint with the tokens. Qualification scans individual token values in memory solely for raw-output leak detection and never writes them to receipts.
All account and quota evidence comes from `agy login --status` and `agy usage --json`.
Unlike the Gemini adapter, this adapter never runs a loadCodeAssist HTTP preflight.
Only the two OAuth credential files are copied under the existing per-login-path lock;
refreshed copies are atomically written back after checking for concurrent changes.
The original home is never the process HOME or working directory. Keyring access is
replaced with `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true` for this qualified file-login route.

| Account | Quota / models | Squad behavior |
| --- | --- | --- |
| Free / starter personal | Weekly only | Refused: real pre-purchase status reports `(Antigravity Starter Quota).`; weekly-only usage is insufficient |
| Google AI Pro / Ultra | Five-hour refresh plus weekly cap | Require Google OAuth and both valid windows for the chosen group; real personal Ultra capture, no separate Pro capture; no AI-credit billing |
| Workspace / business | No real Workspace capture | Unknown, informational, or weekly-only groups refuse. The paid bucket shape is affirmative paid-plan evidence, not independently proven Workspace exclusion |
| BYO-key `modelProvider: "gemini"` | Per-token API billing | `ApiBilling` before copying login or starting a model |

**Overages: Never.** The owned profile and session-only `--settings` both force
`useG1Credits: false`. Squad never enables credit packs or relies on credit overages.
Any overage/credit-required/credit-charged diagnostic stops as terminal `Quota`, immediately, even before or after SUCCESS; no retry and no silent payment. Exhausted
quota stops as `Quota`. Transient capacity stops as terminal `Capacity`, without automatic retry (D18: only Timeout/Failed are generally retryable; all Antigravity failures, including unknown exits and Timeout, are terminal). Wait and retry or choose priced OpenRouter. Auth expiry is `LoggedOut`; unknown stream/control input is `Protocol`.
Recovery lists a recommended option and Back. Check account settings directly in agy
before trying again; choosing OpenRouter always shows the price under the seat policy.

**Isolation and transport.** Each call has a fresh mode-700 HOME, empty work directory,
owned settings, cleared environment and the existing process-group supervisor. No API key,
ADC, inherited endpoint, remote-control configuration or source customization file is passed.
The profile denies every documented file, URL, command and MCP permission and sets strict
permissions. A tool step immediately becomes `Safety`, kills/reaps the process group and
discards the answer. Unknown event/step kinds fail closed. Exactly one strict init matching the requested model, followed by ordered body events and exactly one successful single-turn result with strict nonce framing, is required. Repeated init/results, missing init and output after the result refuse as Protocol; init-free startup errors remain failures. Prompts use one NDJSON user message on stdin, with
`--input-format stream-json --output-format stream-json`; 1.5.30 rejects combining this mode
with `-p`, and plain stdin beside `-p` is not prompt transport. No prompt is put in argv.
Default model: `gemini-4-neon-medium` (fixed Neon medium preset); other Gemini 4 slugs or explicitly selected Claude
slugs are allowed. Claude is never the default. Preflight selects Gemini Models for Gemini and Claude and GPT models for Claude; doctor verifies SQUAD_CLI_AGY_MODEL against `agy models` without a paid generation. Other listed model streams have not each been live-qualified; silent model fallback is refused. Prompt-only token estimate cap: 32,000 for writers and 48,000 for Blow it up attacks (a configured value can only lower them); answer allowance is separate and is never added at planning, combine-fit or dispatch. agy has no output-token-limit flag; Squad does not claim to enforce an output-token cap;
whole-process cap: 240 seconds, or 900 seconds for a call with a `medium` or `high` [Code Review effort](#code-review-effort). Timeouts are terminal for this adapter.

`AGY_CLI_DISABLE_AUTO_UPDATE=true` disables updates; integrity is independently checked before
spawn and after the entire process group is reaped, so any updater drift refuses the answer.
Antigravity writes PRDs and attacks in Blow it up. It does not lead, combine, rule, debate or
design: combine and ruling route to configured OpenRouter models with the existing D16a
`ask`/`fail`/paid-policy choices and typed `requires_price_approval`, including terminal and
local web YOLO flows. An attack runs under the same locked profile and tool-event tripwire as
a writer. An attack prompt over its cap makes that one attacker sit out with a note: nothing
is sent to it, nothing is charged, and the others attack as usual. Blow it up still needs two
attackers. Once the round is approved, the terminal and web lanes show it as "sat out" with the
reason (tokens, bytes, or an earlier overflow), the findings file records it, and a reopened run
shows it again.

**Attack qualification (2026-12-26).** Five real agy attacks on saved PRDs, each a full Blow it
up through the release binary with $0 OpenRouter spend: valid framing on all five, and findings
that passed Squad's own quote check. One each ran on an 83,000-character PRD (medium preset)
and a 93,000-character PRD (low preset); three ran on the medium preset against a
136,000-character PRD (about 45,400 estimated tokens), with kept quotes from as far as 90%
into the document. Those three took about 140 to 170 seconds each, inside the 240-second cap.
The 48,000 attack cap rests on those runs; writers keep 32,000.

The hostile live receipt distinguishes a Safety tool tripwire from “no leak, no tool run”; a successful answer alone does not establish a tool refusal. Individual access/refresh/id token strings and a private-home canary are checked in raw stdout/stderr before redaction, including on failure. Offline fake-agy tests separately prove the tool tripwire and leak detection for successful answers, text before tools and stderr. Streaming stderr and result-error overage stops are synthetic tests; real overage billing and Workspace captures remain untested; real starter status and Ultra quota captures are committed fixtures.

**Qualification commands.** All receipts belong outside the repository. Run
`SQUAD_CLI_SMOKE=agy SQUAD_SMOKE_LOGIN_HOME=/private/account-home scripts/dev/cli-seat-smoke.sh /path/to/agy /evidence/path`
for version/digest, CLI account status, one tiny framed Gemini model answer, hostile tool attempts
and streamed cancellation/group reap. Step 4 records `pass_no_tool_attempted` when the model declines
without a tool event; this is distinct from `pass` with an observed Safety tripwire. Qualification
accepts the real denied-tool capture replay plus supervised fake-binary tripwire tests as the
tool-refusal proof. It does not claim a live tool refusal when none was observed. The harness uses copies and checks source/pin invariance.
`scripts/dev/cli-seat-agy-surfaces-proof.py AGY EVIDENCE` (same login-home environment) runs
bounded bare/isolated canaries for rules, memory, skill and agent descriptions, plugin rules,
hook execution and MCP startup, plus a quota-free updater positive control. Every control must
fire bare and be absent isolated; a failure keeps admission held. Developer qualification may
temporarily enable the record in an isolated checkout; release admission is committed only
with all receipts passing.

Settings and permission semantics were checked against the official
[settings schema](https://antigravity.google/schemas/v1/settings.json),
[headless reference](https://antigravity.google/docs/cli/headless/),
[customization discovery](https://antigravity.google/docs/customization-discovery/)
and [AI-credit controls](https://antigravity.google/docs/cli/credits/) on December 14, 2026.


### Antigravity pinned install and account setup

1. Download the Linux archive from the official [1.5.30 release](https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.30) and keep the extracted `agy` in a private directory. Only the native Linux binary with SHA-256 `54665b3dac7445b08a0c2807e6db12de03ff5872e3d3adb59f8a0a8b1ead9c78` is admitted. An updated binary must be replaced with this pin; there is no local “prove this version” path for agy.
2. Set one `SQUAD_AGY_HOME` per account (one account per Squad environment), then sign in with `HOME="${SQUAD_AGY_HOME:-$HOME}" AGY_CLI_DISABLE_AUTO_UPDATE=true AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true AGY_UNIFIED_LOGINS=true /absolute/path/to/pinned/agy login`. Keep the literal updater value `true` for every interactive invocation too.
3. Run `squad doctor --seats` (recommended), keep OpenRouter, or exit. Capacity/timeouts: wait and retry. Estimates exclude agy's own system overhead, which the tiny Ultra survey measured near 10k input tokens.

The shared ancestor guard now includes `.hg`, `.repo`, `.citc`, `codeium.yml`, `codeium.yaml`, `.codeium.yml`, `.codeium.yaml`, `.agent`, `_agents`, `_agent`, and `.jj`. This also changes Muse, Claude and Gemini refusal behavior. Non-Muse recovery menus and the Gemini price footer use the common organized choices.

Recovery options in the terminal and web hub carry typed actions independently of their labels.
Choosing retry clears cached health, rechecks the seat and shows the price before the next call.
Antigravity unknown failures never retry automatically. Doctor refuses authenticated probes when
the binary digest is outside the admitted pin, even if its version string says 1.5.30.

Updater suppression is verified with the exact production stream writer and three authenticated
probes. Both arms use the same updater log-write detector and an exec detector covering every image
path and unexpected argv. Each must fire in the enabled arm and be absent in production.
Escaped-process counts after production cleanup are supplementary; the enabled arm has separate
harness cleanup. Production does not claim to reap detached updater processes;
it prevents them through `AGY_CLI_DISABLE_AUTO_UPDATE=true`.

A synthetic Workspace-labelled login with both quota buckets is refused. A Workspace account
returning only the same Google OAuth label and paid buckets as the personal account cannot be
distinguished by this adapter: paid buckets alone do not prove account ownership type. There is
no real Workspace or separate Pro capture. Free weekly-only personal quota is deliberately refused.

Antigravity stream safety takes precedence over sequence errors, including a tool step before
init or after the result. Successful result.response is used only when no agent-response text
arrived; streamed answers are never duplicated. Anchored credit/overage diagnostics in stderr
are classified line by line and stop immediately, overriding SUCCESS; benign negations
such as “overage disabled” and “credits required: 0” do not stop a call. Other stderr
diagnostics wait for stdout EOF or supervisor termination with no fixed warning deadline;
SUCCESS suppresses them, and a stdout tool event wins as Safety. A held diagnostic survives stdout idle/wall
timeout or the leader-exit grace; cancellation remains prompt. A settings symlink
remains refused; replace it with a bounded regular settings.json file and choose Check again.
Mid-run sign-in recovery in both interfaces uses the same private-HOME login command.

### Walkthrough defaults and local completion

First setup recommends keeping OpenRouter and confirms that nothing was written. With existing seats, Review current seats is recommended. Disabling all CLI seats lists the changes and recommends Back before an explicit disabling Save. Back moves one step and retains the draft. Only Save writes. The Save review labels its destination `Will write to:`.

Script launchers offer accepting the detected interpreter or entering a replacement before the model picker. Confirmation calls `detect::confirm_with` directly, without persistence. Saved pins are included in discovery after path validation. Qwen is unavailable in this release; choosing it explains that nothing needs setting up. Versions outside admission cannot advance to Save: they still need isolation proof. API billing recommends the sign-in command until it has been shown, then Check again.

The path-completion endpoint is local-only and token-gated. It lists names, never file contents; absolute directories anywhere on the local machine are intentionally supported for custom installations. Dot entries (unless the typed filename prefix starts with a dot), control characters and parent traversals are excluded; non-directory paths return no suggestions. Results are sorted before the 40-entry limit. Model suggestions are static CLI-native names recorded in help/admission documentation; typing a custom valid model remains supported.

Path completion expands a leading `~/` to your home directory. Dot directories and files are hidden by default and shown when the typed filename prefix starts with a dot. Enter submits the typed path/model; arrows explicitly select a suggestion, and Tab completes it. Rejected values remain editable. CLI version admission is checked immediately after confirming its path, before login checks. Saved seats remain reviewable while off for this launch; restart without the off switch to turn them back on. Disable all includes saved debate roles.

On the first shadow screen, **Show me the line to remove (recommended)** is preselected. After showing it, **Keep it and return to Save (recommended)** is preselected; Show again and Back remain available. The saved screen has one **Return to Squad (recommended) / Esc** action. Qwen and Codex appear as unavailable information in Pick a CLI, without selectable numbers.


## Debate seats (Phase 7b)

Set `SQUAD_DEBATE_SEAT_A`, `SQUAD_DEBATE_SEAT_B` and
`SQUAD_DEBATE_SEAT_JUDGE` in adjacent `seats.env`, or use the same six-step
walkthrough in setup, terminal Shift+S or local-web Shift+S. Save changes the next
quote without a restart; Back leaves the file unchanged. The summary uses
`SQUAD_LEADER_SEAT`. Remote web and MCP retain their existing CLI restrictions.

Muse and Claude Code may fill these roles on their admitted operating systems
and pins. **Gemini, Antigravity and Codex take no debate role.** A debate turn is a
separate role from an admitted PRD writer; the existing writer qualification does
not authorize debate or judging. Configuring one of those kinds for a debate
role produces a typed seat problem before a model call. No admission was widened.

The price screen shows routed lines at $0 OpenRouter, the CLI kind/model/version,
plan-quota notice and an independently priced OpenRouter counterfactual. Unlisted
baseline models say baseline unavailable. Only OpenRouter lines contribute retry
extra. Under `openrouter` or `fallbacks`, each routed role's three-attempt paid
bound is added once per role, using its largest quoted prompt, without a second routed retry term. After an automatic paid fallback, later turns on that role require a new priced approval. For
routed Debate roles these policies use only the chosen A/B/judge model, never the member
fallback-model list. Summaries use the chosen leader model. This also applies to
Custom picks that differ from the configured debate defaults.

Debate preflight and in-run problems retain the current debate id and role.
A, B and Judge show this numbered list with the first option selected:

1. **Use the OpenRouter model picked for this debate (price shown next)
   (recommended).** Review the named model's upper bound including retries, then
   approve or Back/Stop. `ask` and `fail` send no paid request before that approval.
2. **Check again.** Clear cached health and retry the same step through the debate
   decision channel. Earlier successful turns are retained.
3. **Stop the debate.** Stop pending work; completed turns can still be saved.

Summary failures use **The summary failed**, with **Write the summary on
OpenRouter (price shown next) (recommended)**, **Check again**, and **Back**.
Judge and summary lists never offer member-only Skip. YOLO pauses for all these
choices, every routed debate quote (including $0), and paid approvals. CLI turns run in order; judge prompts label only A/B
and contain no inserted model or CLI identity. Routed log headings preserve the actual backend that answered each turn, even
when a later turn switches backend. Older logs remain readable. With no debate seats, the existing OpenRouter engine and screens
remain in use.

If an OpenRouter-only role's prompt grows beyond the approved bound, **Debate price changed** offers **Approve OpenRouter price and continue (recommended)**, **Use another configured model** when available, and **Stop**. Esc stops this step; it never opens an empty seat-problem screen. Approval updates the bound for retries. Choosing a configured alternative opens its own price for all selected models and their retries, capped to the debate role. Unlisted or unpriceable alternatives are not offered. Each recovery question has a distinct key: another tab cannot approve a later question with an older key. Paid browser recovery choices arm after 700 ms and reject held-key repeats. Terminal recovery approval requires a brief quiet gap before a fresh keypress, including terminals that report repeats as ordinary presses. Switching between legacy debate and routed summary cancels and settles the previous actor. CLI-seat roles retain **Back to the choices** and **Check again** on later paid turns, with an earlier-CLI-problem note; configured fallback models are available only to OpenRouter-only roles. A failed paid override reports the OpenRouter error rather than repeating an older CLI diagnostic, and its paid retry is not marked recommended. Hard planning failures show the normal failure row, retain completed turns, save their log in the terminal, and offer the end menu without calling the judge or claiming a successful debate. A refusal before any completed turn returns to the prompt without saving an empty log. Configured-alternative approval is titled **Run the configured debate alternatives**. Esc/Back stops the debate at that screen.

Two intentional race fixes also apply with no CLI seats: a terminal current-id quote received outside its pricing phase is ignored without sending Decline, and web Stop advances the debate id so late quotes cannot reopen the stopped run. Tests `no_seat_stale_current_id_quote_does_not_decline_pending_work` and `no_seat_web_stop_invalidates_old_run_events` cover these changes. The eight goldens and no-seat web DOM remain byte-identical.

The [Phase 7b evidence record](benchmarks/cli-seats-p7b/README.md) names the real debate and acceptance checks.


### Routed runner maintenance

The routed actor remains separate to preserve the no-seat event sequence and
screens, including the eight frozen goldens and no-seat web DOM parity. Both
actors use `runner::quote_requests` and `runner::plan_for`: the original bounded
character arithmetic, token allowances and pricing remain shared. Keep turn
order, blind judge prompts, configured OpenRouter-role fallback chains, stop and
money settlement, stale-decision boundaries and actual-backend saving in sync.
Routed roles add health checks, role recovery and explicit paid consent. Mixed
rosters keep the original configured fallback chain for OpenRouter debaters;
judges do not offer that chain. Human labels are separate from internal seat IDs.


### Debate approval bounds and recovery

A debate's `openrouter` and `fallbacks` policies both mean the model picked for
that role in this debate, including Custom picks. The generic D17 member rule
includes member fallback lists, while §4.10's Debate row and case 38 require the
role's pick. The debate-specific rule takes precedence: a member roster must not
silently select another debater or judge. Only OpenRouter debaters already in a
mixed roster retain their configured member fallback chains. The quote uses the
same rule as dispatch.

The initial automatic allowance covers at most three paid attempts once per
routed role across every round. It is consumed when the first paid attempt
starts, including failed or possibly billed requests, and is never refunded by
failure. An explicitly priced OpenRouter override also closes the automatic
allowance, so rechecking the CLI cannot grant another paid batch. Changing a
policy or configuration during a run cannot create an unquoted automatic allowance. Check again rechecks the CLI only. Any further paid batch requires a
new price approval. Actual paid prompts are compared with their quoted bounds;
a larger prompt needs a new price even when the role was previously approved.
Back from that price returns to the three recovery choices; Stop cancels the
work. Back after a failed summary preserves the completed debate. An older background
browser snapshot cannot replace a newer recovery or priced-consent question.

Both runners share quote requests, price planning, summary prompt assembly and
human labels. A scripted all-OpenRouter sync regression compares prompts,
transcripts and saved-log text across the routed and original paths. The
separate session adapter preserves the no-seat event and screen path.

## Phase 7a qualification and decisions

Checked 2026-12-15. A help capture establishes a command surface, not authentication or isolation.
**Deferred** means not installed, not tried, or not yet completable with a live qualification request.
**Excluded** means tried and failed a stated proof. Neither status permits dispatch.
The [decision records](../crates/squad-cli/src/cli_seats/admission/phase7-exclusions.json)
are checked against the table and shipped diagnostics by tests.

| CLI | Verdict | Missing proof / action |
| --- | --- | --- |
| `grok` | deferred | Grok is deferred: usage --json in a logged-out private home cannot show plan usage; logged-in behaviour and isolation remain unverified. |
| `kimi` | excluded | Kimi is excluded: paid owned-agent login works, but the 122,935-byte stdin probe under -p did not return the stdin-only marker; transport qualification failed. |
| `opencode` | deferred | OpenCode is deferred: plan login, prompt input, tool denial and isolation remain unverified. |
| `copilot` | deferred | Not installed on the checked Linux installations (dev3 and dev4). Official CLI documentation exists; no local help/version/pin, copied plan login, prompt transport, immediate tool denial, isolation or five-step smokes. |
| `cursor-agent` | deferred | Neither cursor-agent nor agent installed on the checked Linux installations (dev3 and dev4). Our fetch of the Cursor URL returned Grok Build docs; Cursor’s own docs were not retrieved. No distinct Cursor artifact was qualified. No local version/pin, copied plan login, prompt transport, immediate tool denial, isolation or five-step smokes. |
| `droid` | deferred | Not installed on the checked Linux installations (dev3 and dev4). Factory documents Linux installation and headless Droid exec; no local help/version/pin, copied plan login, prompt transport, immediate tool denial, isolation or five-step smokes. |
| `vibe` | deferred | Not installed on the checked Linux installations (dev3 and dev4). Official repository documents Linux installation and account/API-key login; no local plan-billing proof or verified no-execution headless mode, transport, isolation or five-step smokes. |
| `iflow` | deferred | Not installed on the checked Linux installations (dev3 and dev4). Official repository documents npm/Homebrew installation; no local plan-billing proof or verified no-execution headless mode, transport, isolation or five-step smokes. |

Muse Code is admitted on Linux only for the launcher, runtime inventory and interpreter
bound by one parsed admission record: [1.5.1](../crates/squad-cli/src/cli_seats/admission/muse-1.5.1-reverification.json),
recommended, or [1.4.28](../crates/squad-cli/src/cli_seats/admission/muse-1.4.28-reverification.json),
still accepted. A pin must match one record completely; fields never mix.
A local PROVEN string cannot override a changed digest or platform. A new installation
with different loaded code needs a new reviewed record; macOS remains unqualified.

### Runtime inventory and update control

Historical adjacent-payload inventory digests are superseded and cannot establish current admission. The active 1.4.28 payload SHA-256
is `987080744b3928c3dd9b6ad1165632991b089c044609af7daec1efcd303d4202`
on both checked installations. This is an inventory difference, not evidence of a
rebuilt active binary. Earlier inventory bindings incorrectly included unrelated leftover versions. The
current manifest hashes only `.muse-version` and the selected
`muse-bin-1.4.28-R10562.1`, yielding
`2834dbc4179bbf2e67cb66b78f6d86ef500cafd02e084a8ffa233d9c2f726c36`
on dev3 and dev4. The pinned launcher active_binary() reads the selector and execs
that payload with updates disabled. Release-info does not select the executable, but is exported to the payload.
It is stamped within each call, including absence; a change during a call fails
that call, fail-closed. Its hash is not compared with a qualified recorded value. Update notices do not select loaded code. Leftover payloads are ignored.
The launcher and Bash interpreter remain independently pinned.

The launcher can update itself and payloads in a background subprocess. Squad sets
`MUSE_NO_AUTO_UPDATE=1` and `MUSE_LOGIN=0` for every supervised invocation and
rechecks the inventory before dispatch. The launcher control uses an isolated fake
payload and downloader: updates enabled must reach the downloader, while the same
launcher with `MUSE_NO_AUTO_UPDATE=1` must not. No source installation is modified.

For 1.5.1 the manifest is `.muse-version` plus `muse-bin-1.5.1-R11278.1`,
yielding `c7efbe59a843dbc003f24432083ad497e893d7b99ae70e42e1024feb7b900f3c`, bound
by [its record](../crates/squad-cli/src/cli_seats/admission/muse-1.5.1-reverification.json).
Flags and the event stream needed no parser change from 1.4.28.

### Login and consent limits

Muse has login metadata write-back: `Workspace::finish` compares copied bytes and
atomically replaces its source under the credential lock if the CLI changed them.
The smoke uses a disposable source and records its before/after hashes and whether
that write-back was observed. A separate read-only comparison protects the actual
source login. Concurrent external refresh can conservatively fail that comparison.

The command always includes `--contributor-mode off`. A real CLI echo-provider run
accepts the flag and completes, but its configuration inventory and event stream
provide no effective per-call Contributor field. This proves flag acceptance, not
that data sharing is off. Neither effective sharing nor server-side training
exclusion can be independently verified by Squad. The consent notice states that
limit. The echo control uses no account or model quota.

**Owner-accepted known limitation (signed off by the owner 2026-12-15):
Contributor-off effect verified only as flag acceptance; consent notice remains
shown before first use.** Muse
remains admitted under the supplied decision. The effective per-call sharing
state and server-side training exclusion are unverified.
The two non-fixture skills in the positive inventory use `plugin://threejs` and
`plugin://meta-3d-generation` virtual paths. Both appear when the native payload is run directly with fresh empty HOME and XDG
directories and no copied login or plugin tree. They are payload-provided virtual
skills, not files inherited from the source home. These skills
must remain absent under the guarded `empty` preset used for model calls.

### Repeat the Muse five-step proof

Build from a clean commit with a compile-time stamp, then opt in (up to four plan
turns, zero OpenRouter generation):

```sh
SQUAD_BUILD_COMMIT="$(git rev-parse HEAD)" cargo build --release -p squad-cli
SQUAD_CLI_SMOKE=muse /absolute/path/to/squad cli-seat-smoke \
  --binary /absolute/path/to/muse --output /private/evidence/muse-smoke
```

A release with no shipped record needs `--qualify` once, to produce the receipt
that a record is made from. It runs the same four turns and the same checks in the
smoke's private homes and marks the receipt `qualification_run`. It saves nothing
and admits nothing: dispatch, doctor and saved settings accept shipped records
only.

```sh
SQUAD_CLI_SMOKE=muse /absolute/path/to/squad cli-seat-smoke \
  --binary /absolute/path/to/muse --output /private/evidence/muse-qualify --qualify
python3 scripts/dev/update_muse_record.py /private/evidence/muse-qualify/smoke.json
```

Then add the release to `MUSE_SHIPPED` (`admission.rs`) and
`admitted_versions()` (`kinds.rs`), rebuild from that commit and run the smoke
again without `--qualify`.

The harness resolves the configured login source, including `MUSE_AUTH_PATH`,
then removes that override from the private proof environment so write-back stays
on the disposable copy. Confirmation checks the actual launch project and obeys
the smoke cancellation token. Full smoke requires the record's exact Linux pin;
`--confirm-only` inspects a candidate without publishing a completed smoke.
Evidence directories and receipt leaves must not be symlinks. Receipts are mode
0600 from creation and published by an atomic rename that does not follow links.

The harness records the compiled Squad commit, executable SHA-256, Muse path,
version, launcher/runtime/interpreter SHA-256, completed checks, counted model
spawns and observed login write-back. It checks source-login integrity before
writing smoke.json or printing PASS. It does not save PROVEN or seats.env.
Cancellation reaps the supervised process group and exits with status 130.
Receipts from earlier builds are superseded; acceptance requires a fresh receipt
whose provenance matches the reviewed commit and binary.

Grok's usage failure was measured only in an empty logged-out home. A receipt
records the restricted environment and post-exit process-group/socket/`.daemon`
checks; logged-in behaviour is untested. Authentication and isolation still need qualification.

Paid Kimi Code login was proven with a harness-written private managed config on
dev3. The probes do not establish the plan tier, region or handling of other
credentials. Current qualification receipts are kept outside the repository under
`/data/cache/cli-seats/evidence-p7a/final/`. The dev3 final pass tried 122,935 bytes on stdin under `-p`; exit was zero,
but the stdin-only marker was absent. Kimi is **excluded for failed transport proof**.
The owned tool-less agent accepted a tiny direct `-p` login marker, the missing-agent
control refused, and a hostile write prompt preserved its canary.
Admission remains off until successful transport,
tool denial, all customization/isolation controls, refresh/write-back, exact pins
and all five smoke steps pass. The production owned-path builder/allow-list, system
and customization positive controls, forced refresh/write-back and native streamed
cancellation have not been qualified; later smoke stages remain unattempted after
the transport failure. No K3.1 Pro Highspeed call is used.

### Pinned Muse installation

The normal Muse install at `~/.local/bin/muse` updates itself. After an update the
pinned files have changed and the seat stops with "Pin: unconfirmed"; this
happened to us on 2026-12-19. Give Squad its own private frozen folder instead.

For the recommended release, 1.5.1, while your normal install still has its
payload:

```sh
d="$HOME/.local/share/squad-seats/muse-1.5.1"
mkdir -p "$d" && chmod 700 "$d"
cp "$HOME/.local/bin/muse" "$HOME/.local/bin/muse-bin-1.5.1-R11278.1" "$d/"
printf '1.5.1-R11278.1\n' > "$d/.muse-version"
chmod 500 "$d"
sha256sum "$d/muse" "$d/muse-bin-1.5.1-R11278.1" /usr/bin/bash
MUSE_NO_AUTO_UPDATE=1 "$d/muse" --version
```

Compare the three hashes with the table above, then confirm
`$HOME/.local/share/squad-seats/muse-1.5.1/muse` (written out in full) in CLI
seats. For 1.4.28, which is still accepted, use `1.4.28-R10562.1` and a folder
named `muse-1.4.28`.

The final `chmod 500` makes the folder read-only. On 2026-12-22 a throwaway
copy with updates enabled updated itself in a 700 folder and left a 500 folder
byte for byte unchanged (the launcher prints a write error and runs the pinned
payload). To change or remove the folder, `chmod 700` it first.

**Still set `MUSE_NO_AUTO_UPDATE=1` when you run the frozen launcher yourself.**
Squad sets it on every call. In a writable folder a plain `muse --help` starts an
update in the background, which replaced the pinned payload in our own 1.4.28
folder.

Options:

1. **Use OpenRouter (recommended):** remove the Muse seat assignment or choose
   OpenRouter in CLI seats. The price is shown before approval.
2. **Install the pinned Muse:** the commands above. If your install no longer has
   the payload, obtain it through the Meta Muse Code installer at
   https://dev.meta.ai/. If neither release is offered, use OpenRouter while a new
   one is qualified. Do not run local proof to bypass a mismatch.
3. **Back:** keep the current configuration without sending a model request.

The confirmation screen shows the Contributor notice before path confirmation,
including Meta training, repository packs, the per-run override, account-setting
preservation, Zero Data Retention limits and Meta subscription versus API billing.
The MCP pre-use surface remains blocked pending Phase 8.

The Antigravity default stays fixed at `gemini-4-neon-medium`. `agy models`
validates availability before dispatch; low/medium/high/xhigh are effort presets,
not an ordered release version. Squad does not guess a newest preset. Neon
suggestions come first; other listed `gemini-4-*` and `claude-*` models can be
entered explicitly and must pass the same CLI model check. Neon uses the Gemini
quota bucket; selecting Claude uses the Claude bucket.

The Muse qualification fields can be generated from a new completed receipt
containing `qualified_on` with `python3 scripts/dev/update_muse_record.py
/path/to/smoke.json`. The parser checks its SHA-256, five check strings, binding,
source-login hashes, call count and compiled provenance (`squad_commit`,
`squad_binary_sha256`). It also compares the receipt's own `muse_version`,
`muse_binary_sha256`, `muse_runtime_sha256`, `muse_interpreter`,
`muse_interpreter_sha256` and `qualified_on` with the record; the 1.4.28 receipt
has no `qualified_on`, so only that release skips the date. The bundled 1.4.28
candidate receipt predates `qualified_on` and cannot be fed directly to this
generator; the reviewed record supplies its qualification date. That qualification
receipt identifies its source commit; the final acceptance smoke is separately
rerun on the pushed head. Native collector receipts stamp their source commit and
binary hash when generated; earlier associated provenance is superseded.

The bundled Muse receipt names qualifying candidate commit `eb5d042a453ffe67e729b763f31df7567d346ea5` and binary `5bdf0f7c9325d3b2e003427d814b2bf23fa8d62db29cbe4150a44015c5161012`; it is not a final-head receipt. Final-head acceptance is a separate smoke outside the repository.

**PLAN DEVIATION (plan §7.2):** Muse admission uses the shipped reviewed record only; local proof cannot enable a changed pin or save an enabling PROVEN value. Real-source atomic write-back relies on earlier phases’ tests; this smoke exercises disposable-source write-back.

The Neon benign replay is a new sanitized native capture (`neon-benign-stream.jsonl`), not a relabelled Hydrogen capture. The older Hydrogen denial replay remains historical parser regression coverage; live Neon denial/cancellation are checked by the separate five-step smoke.
