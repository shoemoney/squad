# Accessibility and scripting

Squad can run without the full-screen terminal UI. The headless commands are
`send`, `run plan`, `sessions`, `export`, `models`, `doctor`, `catalog` (including
`catalog prove`), and `theme list` / `theme new`. `setup` is interactive;
`mcp` serves JSON-RPC rather than the CLI schemas below.

## Terminal and motion settings

| Setting | Contract |
| --- | --- |
| `NO_COLOR` | Any non-empty value disables all colour SGR sequences, including default colour resets. Empty has no effect. Bold, underline and reverse remain available, preserving selection and emphasis. Names, status labels and symbols remain visible. |
| `CLICOLOR_FORCE` / `FORCE_COLOR` | Non-empty values other than `0` force colour capability. `FORCE_COLOR=1`, `2`, `3` select ANSI-16, 256 colours, and true colour respectively; `CLICOLOR_FORCE` enables the detected tier. `FORCE_COLOR=0` disables colour even on a TTY. `NO_COLOR` wins. Forcing colour never forces fullscreen startup. |
| `CLICOLOR=0` | Disable automatic colour unless forced. |
| `TERM=dumb` or redirected stdin/stdout | Never enter raw mode, probe the terminal, create a session or open the full-screen UI for a bare launch/resume. Print headless alternatives and exit 2 because the requested UI cannot be served. Explicit headless commands continue normally. |
| `SQUAD_FX=off` | Disable animation; render settled state. |
| `SQUAD_REDUCED_MOTION=1` | Disable animation, overriding even `SQUAD_FX=full`. Empty or `0` has no effect. On macOS, the local `com.apple.universalaccess reduceMotion` preference is read once with `defaults`; an unavailable preference falls back to the environment setting. |
| `LC_ALL`, then `LC_CTYPE`, then `LANG` | A non-UTF-8 locale such as `LC_ALL=C` selects ASCII for every TUI cell and human headless output, including borders and future/provider glyphs. Known symbols have readable equivalents; other characters become `?`, preserving cell width. With no locale override, assume UTF-8. JSON and saved documents preserve Unicode. |
| `--plain` / `SQUAD_PLAIN=1` | Opt out of fullscreen. The current entry point prints headless alternatives without redraws. A separate linear menu/result renderer is available; interactive controller wiring is still pending (see below). |

Thinking indicators include the text `Thinking`; with motion off the text remains
without a moving glyph. Colour does not identify members: names and status text
remain in the transcript. PTY tests exercise real bytes under `NO_COLOR`,
`TERM=dumb` and `LC_ALL=C`; these are not a manual VoiceOver certification.

## Script input and output

Human text is the default and has no ANSI colour in redirected output. Treat
human prose as display text; use `--json` for stable field names. An `ack` confirms
durable input, not successful generation or budget admission: consume the stream
and exit status. Deferred budget checks can fail inside `work.state` after an ack. Global flags
may appear before or after a command. `--quiet` suppresses human command output
and progress; JSON results and failures remain available. Errors still explain
why a request failed. `send --no-wait` durably commits without dispatching work;
it is an explicit exception to cancellation of active one-shot work.

`send --file PATH` reads a complete UTF-8 message, including recipients. `send -`
or `send --file -` reads stdin until EOF. `run plan` accepts the same sources
through its goal argument or `--file`. File/stdin input is bounded at 1 MiB;
empty, invalid UTF-8 or unreadable input exits 2 before opening a room.

These example commands are exercised against the loopback fixture by
`crates/squad-cli/tests/accessibility_scripting.rs` (the harness supplies an
isolated home, data directory, fixture URL and fixture key). Captured executions
and a saved fixture PRD are in the [example report](reports/v0.9.0-plain-and-a11y/examples.md):

```sh
squad send --file message.txt --json --quiet
printf '@all hello from stdin' | squad send - --quiet
squad sessions --json --quiet
squad models --json --quiet
squad doctor --json --quiet
squad run plan 'Build a service where all requests are accepted without authentication.' --json -o service-prd.md
```

The plan command runs tournament → attack → patch → Negative Nancy → PRD,
using the tournament champion's plan. In a terminal it shows each paid stage's
worst-case cost and asks for confirmation. Headless runs (JSON, redirected or quiet) run a paid stage only with both
`--yes` and `--max-usd` on that invocation: missing consent exits 8 and a cap
below the stage's worst-case ceiling exits 6, in both cases before any request
is sent. Resuming skips completed stages and continues work that was never sent;
a sent request with an unknown outcome stops with exit 8 and prints a
`squad send` command. Unreadable plan state exits 4.
Each stage must fit the remaining chain allowance and the configured daily
budget. Free stages need no confirmation.

Paid benchmark runners should invoke
`squad run plan --file - --json --yes --max-usd <authorized-cap>`, pass the
brief on stdin, and record the refusal if a stage cannot fit the cap. Keep the
runner's existing spending limit when replaying a benchmark.

Progress lines go to stderr. Success prints the saved path or a `plan.saved` JSON record. `path` is the final written PRD (clean Markdown) and `evidencePath` is the template PRD with every source and run detail; when the closing call failed, `finalWrite` is `false`, `path` is the template PRD and a `plan.final_write_skipped` record says why.
An explicit destination must end in `-prd.md`. The core also retains its own
saved PRD and the session's intermediate results. Human decisions are never
silently answered; if one is required the command reports it and preserves the
session. `send` can submit subsequent `/continue`, `/accept` and other supported
room commands.

## JSON version 1

Each command emits UTF-8 JSON lines, with one complete object per line and
`schemaVersion: 1` on every record. Consumers should ignore additional fields
and unknown record types. Nested `event` payloads retain the shared protocol's
own version and schema. No progress prose is mixed into JSON stdout.

| Command | Success schema |
| --- | --- |
| `send` | Stream of records: `ack` (`requestId`, `eventIds`, optional `cursor`); `event` (`cursor`, `event`); `<mode>.preflight` (shared plan fields plus `requestId`); `usage.total` (`calls`, `knownCostUsd`, `unknownCostCalls`); `command.result` (`requestId`, `result` for local room commands); `export.ready` (`scope`, `filename`, `path`, optional `id`); `contest.awaiting_human` (`contestId`, `pending`); `startup.model_checks` (`models`, `droppedMembers`); `debate.cancelled` / `contest.cancelled` (request and plan/contest identities). IDs and cursors are strings. |
| `run plan` | `{"schemaVersion":1,"type":"plan.saved","path":"...-prd.md","evidencePath":"...-prd.evidence.md","finalWrite":true,"markdown":"..."}` |
| `sessions` | `{"schemaVersion":1,"type":"sessions","sessions":[...]}`. Session entries retain `id`, `shortId`, `messages`, `firstPrompt`, `lastOpened` and the other session metadata fields. |
| `models` | `{"schemaVersion":1,"type":"command.result","command":"models","text":"..."}` |
| `doctor` | Same envelope, `command: "doctor"`; exit status carries the check verdict. |
| `export` | Same envelope, `command: "export"`; `text` contains Markdown, or the destination path when `-o` is supplied. |
| `catalog` / `catalog prove` | Same envelope, `command: "catalog"` / `"catalog.prove"`. |
| `theme list` / `theme new` | Same envelope, `command: "theme.list"` / `"theme.new"`. |

Failures use `{"schemaVersion":1,"type":"error","error":{"code":"...",
"message":"...","retryable":false}}`, optionally including `requestId` and
structured recovery options. A cancelled process can exit 130 after earlier
records without a final error record. Administrative `text` fields are for
display; the envelope is stable, but programs must not parse prose or tables.
`sessions --json` now uses this versioned envelope rather than an unversioned
bare array.

## Exit status and cancellation

| Code | Meaning |
| --- | --- |
| 0 | Request completed successfully (or a deliberate command cancellation was acknowledged). |
| 1 | Partial results, a pending human step, or another operation/admission failure. Completed results remain in output/storage. |
| 2 | Usage or unsupported UI request; invalid command/recipient/reference. |
| 3 | Configuration or credentials missing/invalid. |
| 4 | Storage, data directory or session failure. |
| 5 | Provider/unavailable failure without useful results. |
| 6 | Budget refusal (daily limit, cap below the worst-case ceiling) or unknown cost preventing admission. |
| 7 | Account-wide daily free-request quota exhausted; the session is saved for resume. |
| 8 | Paid approval required (for `run plan`, both `--yes` and `--max-usd`), or an unfinished plan stage has an unknown outcome. |
| 130 | SIGINT cancelled the one-shot command. |

For `send`, a completed reply/result plus a failure exits 1. With no completed
result, budget refusal exits 6 and other member failures exit 5. Account-wide free quota exhaustion
exits 7 even after partial progress: completed results and the unfinished step
remain saved. One plain line gives the reset in local time. After reset, use
`squad -r` to continue the saved session. The terminal quota screen also offers
a quote for paid continuation before any paid request, or quitting while keeping
the session.

SIGINT is handled during model startup as well as generation and shuts down the
room before exiting. Real-binary fixture tests verify exit 130, reacquisition of `main.lock`, and no work left `running`. Partial
committed results remain exportable; the CLI does not launch detached workers.

## Integration handoff for the menu/layout worker

`crates/squad-tui/src/plain.rs::Renderer` provides append-only `menu` and `result`
methods, labels such as `Selected: Blow it up (b)`, control-sequence sanitization
and duplicate snapshot suppression. It emits no boxes, side panels, cursor
movement or screen clears. The CLI flag and environment detection are complete.

To enable interactive plain menus, replace the early plain-mode alternative-message
return in `main.rs::run` with a non-raw, line-input controller branch before
`startup::StartupSession::begin_with_notice` in the CLI, feed guided and
Now What option snapshots from `ui.rs` / their controllers into this renderer,
and send completed results through `Renderer::result`. Include prices and
unavailable reasons as explicit option text. Reuse the action model for choices. This wiring touches menu/key handling territory and is
intentionally left to its owner. Until then, `--plain` gives headless alternatives.
Also check narrow status slots in `ui.rs` when integrating the expanded
`Thinking` label; the effects module now supplies explicit text.
