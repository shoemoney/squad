# 📚 Offline room fixture

The development example runs a loopback-only OpenRouter replacement. It serves
`/api/v1/models`, `/api/v1/key`, SSE `/api/v1/chat/completions`, and `/api/v1/generation`.
All answers, prices and dollar figures are **synthetic**. No paid provider is used.
The fixture lives in test support and is imported by path into the example and
integration tests; it is never linked into the release `squad` binary.

```bash
CARGO_TARGET_DIR="$HOME/squad-targets/offline-fixture" CARGO_BUILD_JOBS=4 cargo run -p squad-cli --example mock_openrouter -- --list
CARGO_TARGET_DIR="$HOME/squad-targets/offline-fixture" CARGO_BUILD_JOBS=4 cargo run -p squad-cli --example mock_openrouter -- --scenario happy --port 8765
```

Port 0 (the default) asks the OS for a free loopback port. On startup the server
prints a complete shell export block, including six concrete member models
(`member0` through `member5`) and a judge. Concrete IDs avoid alias probes.
Ctrl+C stops the server. Unknown scenarios fail before listening.

This is a developer fixture: install the pinned Rust toolchain with `./setup.sh` and put `~/.cargo/bin` on PATH first. It supports macOS system Bash 3.2. `--tmux` additionally needs tmux (`brew install tmux` on macOS, `apt-get install tmux` on Debian/Ubuntu); omit that option to use your current terminal. The installed Squad binary itself needs neither Cargo nor tmux.

For an isolated real TUI, run:

```bash
scripts/offline-room.sh --scenario happy
scripts/offline-room.sh --scenario slow --tmux 80x24
```

The launcher builds in this worktree's target directory, clears the child's
environment, supplies a fixture key, creates temporary HOME/data directories,
and passes `--env-file /dev/null`. Quit the TUI to remove its files and stop its
provider. Detached tmux uses a private named server, disables its status row for exact capture geometry, and prints an attach command; killing that session also
terminates its launcher and provider. Captures must be saved outside temporary HOME.

## 🧪 Use an external build directory

The launcher above deliberately uses this checkout's `target/`. To keep binaries
elsewhere, use two terminals from the repository root. In terminal 1:

```bash
export FIXTURE_BUILD="$HOME/squad-targets/offline-fixture"
CARGO_TARGET_DIR="$FIXTURE_BUILD" CARGO_BUILD_JOBS=4 cargo build --locked -p squad-cli --bin squad --example mock_openrouter
"$FIXTURE_BUILD/debug/examples/mock_openrouter" --scenario happy --port 0
```

Leave it running. It prints `export` lines for a synthetic key, loopback URL,
roster and limits. In terminal 2, open a shell with no inherited credentials:

```bash
fixture_home=$(mktemp -d)
env -i PATH="$PATH" HOME="$fixture_home" TERM="${TERM:-xterm-256color}" FIXTURE_BUILD="$HOME/squad-targets/offline-fixture" /bin/bash --noprofile --norc
# Paste EVERY export line printed by terminal 1, including OPENROUTER_BASE_URL.
case "${OPENROUTER_BASE_URL:-}" in http://127.0.0.1:*/api/v1/) ;; *) echo 'Missing loopback URL; stop here.'; exit 1 ;; esac
"$FIXTURE_BUILD/debug/squad" --env-file /dev/null --data-dir "$HOME/data" --no-ping --no-catalog-update
exit
rm -rf -- "$fixture_home"
```

The URL check must succeed before starting Squad. Choose **Build a plan** and
follow the [first saved result](getting-started.md#-make-your-first-saved-result).
After quitting, `exit` closes the isolated shell and the last line removes its
temporary settings and results. Save anything you want to keep outside that
folder first. Ctrl+C in terminal 1 stops the fixture. Port 0 avoids collisions.

## 🎨 Presentation variables

Only three caller variables cross that boundary, because they decide how the room is
drawn: `NO_COLOR`, `COLORTERM` and `SQUAD_THEME`. Each is passed through when it is set
(an empty value included) and left out when it is not; `--tmux` hands them to the tmux
session by name, since a tmux server keeps its own environment. `TERM` was already
passed. Everything else stays sanitised, so a theme comparison is one prefix:

```bash
SQUAD_THEME=light COLORTERM=truecolor scripts/offline-room.sh --scenario happy
NO_COLOR=1 scripts/offline-room.sh --scenario happy --tmux 120x36
TERM=xterm-16color scripts/offline-room.sh --scenario happy
```

| Scenario | Behavior |
| --- | --- |
| happy | Valid deterministic mode contracts and synthetic accounting |
| slow | Happy responses; only chat completions get an initial delay plus progressive SSE writes (catalog and accounting stay immediate); `--delay-ms` defaults to 1000 |
| auth-401 | Completion HTTP 401 |
| rate-429 | Completion HTTP 429 with Retry-After: 0 |
| server-500 | Completion HTTP 500 |
| malformed | Members return invalid JSON in a normally terminated SSE response |
| stream-barrier | An ordinary reply sends `FIRST_TOKEN`, then holds all remaining content, finish, usage and DONE until the loopback `/fixture/release` endpoint is called |
| partial-stream | Connection ends mid-response, without a finish or DONE event |
| catalog-down | Catalog HTTP 503 |
| accounting-timeout | Usage omits cost and the generation lookup hangs for an hour (client deadlines still apply) |
| one-member-offline | Only member0 completions return HTTP 503 |
| human-steps | Happy contracts, including normal engine pauses for human input |
| fail-once-429 | Stateful. The first four completion requests for `member0` get HTTP 429 with Retry-After: 0; every later request, and every other member, succeeds. `--delay-ms` (default 1000) holds each successful reply back, so a retry can be caught in flight |
| fail-once-500 | First two member0 completion requests get HTTP 500; later requests succeed |
| large-plans | Happy structured contracts, with exactly 5,000 words per ordinary member answer and tournament entry. Unique model/reply markers verify final-plan selection. Short filler keeps each entry within the existing tournament output ceiling while the saved report exceeds the human command-size limit. |
| soak | Happy contracts, but an ordinary reply is a substantial Markdown answer with unique `SOAK-<n>-<p>` markers (heading, bold, list, quote, code fence). Pair it with `--members 12` |
| peer-showcase | A scripted peer-voted tournament for recordings. Five members (`--members 5`, `fixture/member0` to `member4`) write distinct pitches, every voter scores every other entry with its own critique, and the scores are fixed: round 1 eliminates `member4`, round 2 `member3`, round 3 `member2`, and `member1` beats `member0` in the final with 9. Replies are delayed and staggered by `--delay-ms` (default 1000) so votes arrive one after another. Start it with `@all $tournament <brief> @peers`; `docs/demo/peer-tournament.tape` records it |

Most scenarios affect every applicable request, including retries, so a retry fails
again. The two `fail-once-*` scenarios keep a request counter per server and exhaust
the applicable automatic retry allowance: four rejected requests for 429 and two
for 500. A later explicit retry can succeed. Counters live in the fixture process;
a resumed session against the same provider keeps their progress, while a fresh
launcher resets them. `--members N` accepts 1 to 12, default 6, and publishes
`member0` through `member<N-1>` plus the Perplexity fixture seat and judge.

```bash
scripts/offline-room.sh --scenario fail-once-429 --tmux 80x24
scripts/offline-room.sh --scenario soak --members 12
```

To compare a failure with success, start a fresh isolated launcher. Failure runs need not reach COMPLETE.
The fixture is a workflow exerciser, not a language model: its fixed content is
intended for the examples below. Arbitrary prose may not satisfy quote-matching
contracts in Trace, Readback or Blow It Up.

## 📚 Mode commands

Type these in the TUI after launching `happy` or `human-steps`. For multiline
commands, insert newlines with the terminal's supported newline shortcut; when
pasting through tmux use `paste-buffer -p -r` to preserve LF. Accept cost previews
when offered. Use a fresh room or wait until the preceding contest is terminal.

````text
@member0 @member1 $debate Compare designs @judge
@all $tournament Propose a service
@all $grill Build a database service
@all $census Build a database service
@all $survey Why test software?
@all $probe Intermittent noise, fan ruled out, inspect indicator only
@all $forge Write a concise announcement -- Keep it direct
@all $forecast Will the project launch by 2027-12-31?
@all $decide Choose a database
@all $negotiate Reliable delivery -- Supplier needs cash
@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse
@all $negative_nancy --rounds 3 All requests are accepted without authentication.
@all $readback The service retains records. The operator deletes backups. The client retries requests.
@all $debug DNS resolution fails
@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts
````

Crosscheck:

```text
@all $crosscheck Maintain service.
--
Keep the service available; no extra staff.
```

Trace:

```text
@all $trace Retention
--
Records are retained for thirty days.
```

Rank:

```text
@all $rank prioritize by user impact
--
Repair data loss
Improve search
Refresh icons
```

Tune:

```text
$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly
--
provide helpful concise answers
```

For Debug, wait for the human test and enter `/answer O1 resolver returned no
address`. Repeat if the engine asks for another test. Readback can pause for
`/answer 1: Retain for thirty days` or `/continue` to preserve unresolved issues.
Census supports `/continue` after a completed pass. PRD supports `/answer <new
constraints>` and `/continue` at its intervention points. Question-first Debate
and Grill prompt for a participant pick: use `@member0 @member1` for Debate or
`@member0` for Grill. These are real engine pauses; the fixture never advances
human steps itself. `/stop` and Ctrl+C (quit) remain available.

## 📚 Capture

The tmux launcher prints its private socket and unique session name. Substitute both below:

```bash
tmux -L squad-fixture-12345 capture-pane -p -t squad-offline-12345 > /tmp/offline-screen.txt
tmux -L squad-fixture-12345 attach -t squad-offline-12345
asciinema rec /tmp/squad-offline.cast -c 'scripts/offline-room.sh --scenario happy'
```

For VHS, build once first (`scripts/offline-room.sh`, then quit), then run a tape
from the repository root. The internal `--run` skips build output during capture:

```text
Output /tmp/squad-offline.gif
Set Width 1000
Set Height 700
Set Shell "bash"
Type "scripts/offline-room.sh --run --scenario happy"
Enter
Sleep 4s
Type "@all $survey Why test software?"
Enter
Sleep 12s
Ctrl+C
```

Save as `/tmp/offline.tape`, then `vhs /tmp/offline.tape`. Slow machines may need
longer startup waits. Text captures establish state and layout, while recordings
show streaming and timing. Effects default to off for stable comparisons.

## 📚 Regression checks

`CARGO_BUILD_JOBS=8 cargo test -p squad-cli --test offline_fixture` boots the same
server in-process and drives all nineteen modes through RoomHandle. It asserts
terminal success and checks that a terminal report has not hidden failed work.
It supplies picks, human answers and Census continuation requests where needed. The suite also checks every failure scenario, streaming delay, scenario
inventory and unknown names. `cargo test -p squad-cli --example mock_openrouter`
checks `--list` argument parsing and the exact list printed by main.

`cargo test -p squad-cli --test ux_r4_recovery` proves recovery in one session through
the real room: a failed reply, one explicit retry and exactly one successful
replacement (429 and 500); the failed source and the replacement are then ineligible;
two concurrent or back-to-back retries send one request; stop during a retry and
stop-then-resume (`squad -r`) keep the right state; the successful sibling is never
restarted. It counts requests at the provider, not in the UI. `scripts/ux-soak.sh` drives the real optimized TUI against the `soak` scenario; see
[performance](performance.md).

`cargo test -p squad-cli --test offline_launcher` checks cleared environment,
fixture credentials, explicit env-file/data arguments, provider shutdown,
temporary-directory cleanup, and detached tmux geometry. The launcher tests use
disposable stand-ins for the binaries; use the capture recipe above for real TUI
screens. `shellcheck scripts/offline-room.sh` checks shell portability issues.

## 📚 Repeatable evidence

Use the [offline CLI example runner](cli-offline-examples.md) for executable mode
commands and exports, and the [MCP client harness](../scripts/mcp-conformance/README.md)
for direct tools. These use isolated fixture credentials and loopback endpoints.
Text captures establish state and layout; historical recordings are not regenerated
by these checks.

The default fixture seats seven members: `member0`–`member5` and `perplexity`. Perplexity uses the concrete `perplexity/sonar-pro-search` fixture entry, with a $0.018 search fee and prompt-only JSON support. All charges remain synthetic.

Use `scripts/offline-room.sh --confirm-usd 0` to hold contest preflights for
inspection and manual confirmation. The default remains 100 synthetic dollars.
This flag also works with `--tmux` and `--run`.

## 📚 Deterministic first-token interruption

`stream-barrier` is for ordinary addressed replies. It deliberately returns a
short synthetic reply rather than mode-specific JSON. Run:

```bash
scripts/offline-room.sh --scenario stream-barrier --tmux 80x24
```

Send `@member0 test recovery`. The launcher prints the private loopback release
URL to its terminal. `FIRST_TOKEN` is visible while the reply is still incomplete.
The sibling `/fixture/barrier` endpoint returns a `reached` count after the first
content delta was flushed. It does not claim the app has rendered or persisted
that token: wait for `FIRST_TOKEN` in the pane before sending a signal to your
owned app process. Calling `/fixture/release` releases all held and future calls
in that fixture process. Until then no finish, usage or DONE is sent. Release
within the app's 30-second idle limit for a clean completion; exceeding it tests
the real idle-timeout recovery instead.

The ordinary launcher removes its temporary data when the app exits. For crash
and reopen tests, give it an owned persistent state directory:

```bash
state=$(mktemp -d)
scripts/offline-room.sh --run --scenario stream-barrier --state-dir "$state" --tmux 80x24
# After FIRST_TOKEN is visible, kill only your owned app process.
# Rerun the same launcher command to resume that room with a fresh fixture.
# After reopening, read only the local URL and release the stream:
base=$(sed -n "s/^export OPENROUTER_BASE_URL='\(.*\)api\/v1\/'/\1/p" "$state/environment")
curl -fsS "${base}fixture/release"
```

`--state-dir` accepts an empty owned directory or a directory previously marked
by this launcher. It preserves HOME/data on exit, stops its provider, and resumes
the newest retained session on the next run. Its environment file always holds
the current fixture's loopback URL. Detached launches preserve this argument.
Remove only that owned state directory when finished. You can also run a separate
`mock_openrouter` process with owned persistent HOME/data, as the retained
round-5 driver does. No real credential file is needed.

The actual shipped help examples are tested through real rooms using all seven
default fixture seats. PRD no longer relies on the wire schema being present;
Tune accepts its arbitrary help prompt; quote-sensitive Readback and Trace use
only supplied text. Census and unstructured Perplexity member calls use the same
contracts as the other members. No fixture request reaches a provider.

`doctor --online` can now validate `/api/v1/key`: happy returns synthetic key
metadata, while `auth-401` rejects it. This tests the CLI path and its feedback,
not real credential validity or billing.

### 📚 Attack recovery chain (v0.8.0)

`attack-degraded` makes two of five attackers unusable on both attempts, rejects the
first ruling and the first patch, and wraps valid attack JSON in prose and fences.
`attack-unusable` rejects every attack; it ends with `insufficient_attacks` after
one repair per member. `attack-fallback` exhausts the original judge and succeeds
with another member; `attack-unruled` exhausts both and retains unruled findings.
`attack-single` retains the lone accepted attack for patching despite failed quorum.
These scenarios use synthetic prices and only the loopback provider.

Run `cargo test -p squad-cli --test attack_chain` for the saved-result path through
Tournament, Blow it up, Patch the holes, Negative Nancy and a byte-checked saved PRD,
plus all-unusable, judge-fallback, unruled-patch and lone-attacker terminal cases.
Use `scripts/offline-room.sh --scenario attack-degraded` for interactive inspection;
seat `fixture/member0` through `fixture/member4` and `fixture/judge` to match the test.

## 📚 Complete scenario inventory

`mock_openrouter --list` is authoritative. Some scenarios are specialized regression
fixtures rather than general-purpose rooms. The table above explains the common
ones; all accepted names are preserved here for discovery.

<details>
<summary>🧪 Exact scenario names</summary>

```text
wizard-free-rate-limit
wizard-free-account-quota
wizard-free-mixed-quota
demo-captured-a
demo-captured-a-exhausted-zero
demo-captured-a-exhausted-two
demo-captured-b
demo-captured-partial
happy
chaos-chain
chaos-chain-paid
run13-patch-cycle
patch-five-failover
run12-paid-admission
run12-paid-refusal
run12-free-recovery
chain-paid-8192
nancy-all-format
singleton-429
patch-champion-429
patch-format
patch-length
judge-429
patch-all-429
attack-degraded
attack-unusable
attack-single
attack-fallback
attack-unruled
mcp-free
ping-all-pass
ready-shaky
proof-cheap
ready-repair
ready-unusable
ping-member-failed
ping-rate-limited
ping-timeout
ping-timeout-response
wizard-free
wizard-recording-compact
wizard-paid
session-c-picker
wizard-bad-key
wizard-all-fail
ping-free
ping-mixed
slow
auth-401
rate-429
server-500
malformed
partial-stream
stream-barrier
catalog-down
accounting-timeout
one-member-offline
human-steps
fail-once-429
fail-once-500
soak
large-plans
peer-jury
peer-showcase
recording-showcase
recording-compact
```

</details>

```mermaid
flowchart LR
    A[Start loopback fixture] --> B[Read synthetic environment exports]
    B --> C[Clear inherited configuration]
    C --> D[Launch isolated room or headless client]
    D --> E[Exercise workflow and save evidence]
    E --> F[Stop fixture and remove temporary state]
```

The launcher intentionally ignores `CARGO_TARGET_DIR` and builds under this
worktree's `target/`. Its `--run` option also expects binaries there. For a build
kept entirely on an external drive, use the explicit binary paths in the
[offline command runner](cli-offline-examples.md) instead of the launcher.
