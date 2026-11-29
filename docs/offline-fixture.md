# Offline room fixture

The development example runs a loopback-only OpenRouter replacement. It serves
`/api/v1/models`, SSE `/api/v1/chat/completions`, and `/api/v1/generation`.
All answers, prices and dollar figures are **synthetic**. No paid provider is used.
The fixture lives in test support and is imported by path into the example and
integration tests; it is never linked into the release `squad` binary.

```bash
CARGO_BUILD_JOBS=8 cargo run -p squad-cli --example mock_openrouter -- --list
CARGO_BUILD_JOBS=8 cargo run -p squad-cli --example mock_openrouter -- --scenario happy --port 8765
```

Port 0 (the default) asks the OS for a free loopback port. On startup the server
prints a complete shell export block, including six concrete member models
(`member0` through `member5`) and a judge. Concrete IDs avoid alias probes.
Ctrl+C stops the server. Unknown scenarios fail before listening.

For an isolated real TUI, run:

```bash
scripts/offline-room.sh --scenario happy
scripts/offline-room.sh --scenario slow --tmux 80x24
```

The launcher builds in this worktree's target directory, clears the child's
environment, supplies a fixture key, creates temporary HOME/data directories,
and passes `--env-file /dev/null`. Quit the TUI to remove its files and stop its
provider. Detached tmux prints an attach command; killing that session also
terminates its launcher and provider. Captures must be saved outside temporary HOME.

| Scenario | Behavior |
| --- | --- |
| happy | Valid deterministic mode contracts and synthetic accounting |
| slow | Happy responses, initial delay plus progressive SSE writes; `--delay-ms` defaults to 1000 |
| auth-401 | Completion HTTP 401 |
| rate-429 | Completion HTTP 429 with Retry-After: 0 |
| server-500 | Completion HTTP 500 |
| malformed | Members return invalid JSON in a normally terminated SSE response |
| partial-stream | Connection ends mid-response, without a finish or DONE event |
| catalog-down | Catalog HTTP 503 |
| accounting-timeout | Usage omits cost and the generation lookup hangs for an hour (client deadlines still apply) |
| one-member-offline | Only member0 completions return HTTP 503 |
| human-steps | Happy contracts, including normal engine pauses for human input |

Scenarios affect every applicable request, including retries. To compare a failure
with success, start a fresh isolated launcher. Failure runs need not reach COMPLETE.
The fixture is a workflow exerciser, not a language model: its fixed content is
intended for the examples below. Arbitrary prose may not satisfy quote-matching
contracts in Trace, Readback or Blow It Up.

## Mode commands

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

## Capture

The tmux launcher prints its unique session name. Substitute that name below:

```bash
tmux capture-pane -p -t squad-offline-12345 > /tmp/offline-screen.txt
tmux attach -t squad-offline-12345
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

## Regression checks

`CARGO_BUILD_JOBS=8 cargo test -p squad-cli --test offline_fixture` boots the same
server in-process and drives all eighteen modes through RoomHandle. It asserts
terminal success and checks that a terminal report has not hidden failed work.
It supplies real picks, human answers and Census continuation requests where
needed. The suite also checks every failure scenario, streaming delay, scenario
inventory and unknown names. `cargo test -p squad-cli --example mock_openrouter`
checks `--list` argument parsing and the exact list printed by main.

`cargo test -p squad-cli --test offline_launcher` checks cleared environment,
fixture credentials, explicit env-file/data arguments, provider shutdown,
temporary-directory cleanup, and detached tmux geometry. The launcher tests use
disposable stand-ins for the binaries; use the capture recipe above for real TUI
screens. `shellcheck scripts/offline-room.sh` checks shell portability issues.

Mutation checks on the implementation branch deliberately bypassed the named
faults (eight failing scenario tests), removed progressive streaming (the slow
stream test failed), replaced all valid responses with `{}` (all eighteen mode
tests failed), and prevented the human gate (its real-room test failed).
Removing environment clearing failed the launcher test; removing an entry from
`--list` failed its CLI test. Every mutation was restored before the final gate.

A real 80×24 tmux smoke on dev2 completed Survey with the isolated launcher,
using poisoned inherited provider settings to check isolation. Ctrl+C stopped
the TUI and removed its temporary HOME/data.

The Grill regression also requires zero failed work, rather than accepting a
COMPLETE report that skipped every question. Selecting an earlier history
message instead of the final instruction reproduces ten MODE_INVALID_OUTPUT
failures. Dispatch uses the final message, and responder counters persist for
the lifetime of each server instance.
