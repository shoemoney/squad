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
| `TERM=dumb` or redirected stdin/stdout | A dumb terminal uses interactive plain mode when both streams are terminals. Redirected streams keep the existing non-interactive behavior and never prompt or open the full-screen UI. Explicit headless commands continue normally. |
| `SQUAD_FX=off` | Disable animation; render settled state. |
| `SQUAD_REDUCED_MOTION=1` | Disable animation, overriding even `SQUAD_FX=full`. Empty or `0` has no effect. On macOS, the local `com.apple.universalaccess reduceMotion` preference is read once with `defaults`; an unavailable preference falls back to the environment setting. |
| `LC_ALL`, then `LC_CTYPE`, then `LANG` | A non-UTF-8 locale such as `LC_ALL=C` selects ASCII for every TUI cell and human headless output, including borders and future/provider glyphs. Known symbols have readable equivalents; other characters become `?`, preserving cell width. With no locale override, assume UTF-8. JSON and saved documents preserve Unicode. |
| `--plain` / `SQUAD_PLAIN=1` | Use append-only, numbered menus when stdin and stdout are terminals. With redirected streams, print the existing headless alternatives without prompting. |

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
using the tournament champion's plan. Running it authorizes each cost preview
within the configured daily budget; budget admission remains enforced. Progress
lines go to stderr. Success prints the saved path or a `plan.saved` JSON record.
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
| `run plan` | `{"schemaVersion":1,"type":"plan.saved","path":"...-prd.md","markdown":"..."}` |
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
| 6 | Daily budget refusal or unknown cost preventing admission. |
| 7 | Account-wide daily free-request quota exhausted; the session is saved for resume. |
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

## Plain mode

`squad --plain` runs a line-oriented session, including first-run setup, mode
selection, cost approvals, human pauses, saved results, follow-on choices and
sessions and ordinary addressed chat. Its bounded line reader disables canonical
buffering and terminal echo while active, then appends a text confirmation after
Enter. Backspace edits without cursor movement. Terminal attributes are restored
on completion, cancellation, Ctrl+C or Ctrl+D. Ctrl+D cancels even a partially
entered answer, exits cleanly and keeps committed work. Keys are never echoed. Hidden key entry currently uses Unix
termios; on non-Unix systems configure the key with `squad setup` first.
Plain mode never enters an alternate screen or
uses cursor movement, colour, box drawing, terminal probes or a pager.

Each menu prints numbered options and marks its Enter default as recommended. Type a number or
an option name, `back`, `quit`, or `?` followed by Enter. Task and answer decisions
first offer the numbered recommended default, custom text, Back and Quit. Choose
custom text to enter a literal answer. Blank task input uses the displayed example. `squad --plain --help`
explains the commands. Cost previews state estimated cost, reserved cost and the
remaining daily limit in dollars. For saved-session work, the limit belongs to
that session and resets on the computer's local calendar day; other saved
sessions have separate ledgers. The engine still enforces the daily limit.
Raising a limit is never the default recovery choice. Startup model checks,
preliminary Debate/Grill replies and ordinary chat, including chat from a human
pause, show a numerical bound and remaining budget before fresh approval. For
these operations the disclosed bound is the whole remaining daily cap, not a
model-price estimate. The prompt explains the bound. When a paid ceiling exceeds the configured
confirmation threshold, Back is recommended and Run requires a typed choice.
Ordinary work uses the ordinary confirmation setting and contest estimates use
the contest setting. A model price class change also needs explicit approval.
If a provider outcome is unknown, its possible charge remains recorded and
plain mode does not resend that work. Runtime free-quota holds offer a recorded
reset, wait and cancel routes, and an exact paid quote where available.


Progress is emitted in appended batches at most once per second, with member
names, stage and work status. Type `stop` during work to stop it without leaving
the session; `quit` leaves. Other input during work is discarded. Saved documents use the existing result writers. The
reader lists sections first, then offers More, Skip to section and Done without
launching a pager. Pages contain at most ten 100-character lines. Markdown tables
become labelled row sentences. Generated run details are hidden until requested. The
existing result controller supplies follow-on choices and guided-chain lineage.

Use `squad --plain -r` to resume the newest session, or
`squad --plain -r <session-id>` for a selected session. The start menu also lists
saved sessions. Ctrl+C prints the resume command and closes the room. Pending
human input and explicitly abandoned cost approvals are restored from durable
events. End of input during a native price review cancels its approval and
states that no work was approved and no new charge was made.

Pipes and scripts retain their existing command behavior and do not prompt.
The PTY tests use an offline provider and check raw bytes for escape sequences;
they do not substitute for manual testing with a screen reader or braille display.

### Text prompts and drafts

Every text decision first offers a numbered recommended default, custom entry,
Back and Quit. The custom-entry step states what an empty line does and keeps
numeric answers and whitespace literally; a numeric answer is never a navigation
choice at that step. The labelled literal-entry options repeat after file errors,
oversized input and Help.
At a text prompt, `back` returns and `quit` leaves; prefix any answer with a
backslash to enter a command word literally, for example `\back`, `\quit`, or `\?`.
Use `\file:` to enter a literal file-prefix word. Other leading backslashes
remain part of the text. Settings-file prompts take paths, not file contents.
Every prompt discards queued input before asking for a fresh line. Pasted blank
lines or option numbers cannot approve a later quote or secret save.
Enter uses the displayed default. Task entry supports `\n` for a line break
and leading target names such as `@member0 @member1 @member2`.
Cancelling a cost preview retains the complete request and offers Edit request,
Run request, and Discard request. Editing starts with the retained request.

Setup checks the selected private-file destination before contacting a provider.
An unavailable destination offers another file, this session only, or quitting.
Model checks disclose their price bound and require a labelled approval.
A free-quota refusal offers saving the key for later, choosing paid checks, or
quitting without saving. Only the labelled save action writes credentials.

For literal multiline input, type `file:` followed by a regular UTF-8 file path.
File text is preserved literally, including backslashes. Lines are limited to
65,536 bytes and files to one mebibyte. Oversize or invalid input gets a verbal
explanation and another prompt. It never rings the terminal bell.

Before work, choose the numbered participant default or enter custom model
numbers or names; the displayed default names the retained set.
Preliminary answers are available before choosing a Debate pair or Grill lead.
Follow-up action numbers stay the same across result menus; their order is stable.
The shared result controller still decides which actions are available and which
is the default. Human-answer prompts state what Enter does, and invalid answers
repeat the same question. Back at an answer returns to its human-input choices.

Choose Just chat for ordinary room messages such as `@all hello`, or address one
member. Native slash commands such as `/models` remain local commands; they
are not rewritten into broadcast messages. Preferences selects guided choices
or expert room input using the same saved preference as the full-screen app. Setup uses the shared picker defaults,
readiness, judge selection and paid-price presets. It states per-reply prices with
their token assumptions. Saving a key for later after a quota refusal saves only
the key and preserves the existing roster.

### Plain mode scope after 1.0

This interactive frontend is for the first release after 1.0. It shares the room
engine, setup picker rules and result actions, but does not reproduce every
full-screen interaction. It adds an explicit quote before each stage and a
separate document reader; it does not provide full-screen editing, live layout,
mouse navigation, or the full preferences and model-repair overlays. Retained
request edits do work through the plain Request step. Judge-only repair remains
unavailable: its option explains the limit and supplies a shell-quoted resume
command for the same session, data directory and settings file. Returning to the
result keeps the members, judge and saved trees unchanged and starts no work.
Use a capable terminal without `--plain` or `SQUAD_PLAIN` for those controls. For automation and pipes, use
`squad send`, `squad run plan`, `squad sessions`, `squad modes`, or MCP. Piped
input never becomes an approval script for the interactive wizard.

In room input, `/save` explicitly offers a headless export of the entire room
transcript, rather than saving a focused reply. `/export` gives an exact command
for its scope; `/sessions` shows rename, delete and resume commands, and `/theme`
explains the terminal theme route. Resume instructions retain the selected data
root and settings file. Help topic search, command palette, history/copy/quoted
reply selection, focused actions and grid/trace/diagnostic overlays require the
full terminal interface; plain help names export, addressed input and doctor
alternatives. Expert roster columns and the ready-model shortcut are also
explicitly unavailable; select model numbers using the spoken readiness fields.

The offline acceptance ledger is [plain-mode r2](reports/plain-mode-r2.md).
Its PTY and pipe checks verify emitted text and engine outcomes, not actual
screen-reader or braille-device behavior. No human assistive-technology
qualification is claimed.

Roster lines accept listed model numbers only; a typo or an unavailable row
repeats the question without changing the current selection or price band.
Enter preserves the displayed cheap, mid, premium or manually selected roster.
Back from Material returns to Participants with its selected subset retained;
Back from section selection returns to the current reader page.

Back and Retry retain the selected Free/Paid choice. Paid presets retain their
price band against refreshed prices; changed model selections are disclosed.
Manual selections are restored only while all rows remain eligible. A class
command that needs another scan returns to price choice and fresh check consent.
Rejected keys have leaving setup as their Enter default. Valid previous hidden
keys are reused only with an explicit description of that default. Human answer
corrections repeat the current question and valid outcome choices. Back at a
quote cancels that quote; Back at a human pause keeps the work paused.
