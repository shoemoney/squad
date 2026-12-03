# Round 10b: human and machine headless output

The reviewed F9 failure filled plain and dumb-terminal output with internal event/usage JSON. The round-10 accessibility score was 7/10. The review's original before captures remain at `origin/docs/ux-round-10:docs/reports/ux-rounds/round-10-evidence/findings/F9/` (`plain-full-output.txt` and `dumb-full-output.txt`).

CLI presenters now keep event objects, provider metadata, identifiers, error codes and usage records behind `--json`, including verbose sends. Human results show named replies, public mode findings, outcome, saved paths and dollar cost. Acknowledgements and running progress use stderr. Pending human questions use readable instructions; preflight settings use named values rather than serialized JSON. Session listings use dates, titles and message counts; explicit JSON supplies selection identifiers. Tune prints named proposals, the winning prompt and its diff while keeping candidate identifiers and evaluation internals in JSON. Numeric and boolean prose remains visible. Catalog proof output omits the machine merge patch in human mode and reports actual known dollar cost with unknown-cost call counts.

`--json` writes versioned JSON objects as JSON lines to stdout, including argument errors, help and version requests. Parse the entire stream, not only its first line. Human exports are presented without hidden audit/detail blocks; saved Markdown files and JSON export content retain their original data.

Literal reply content is preserved: a user can request JSON, UUIDs or uppercase configuration names in a model answer. Those are content, not application-generated protocol records. Actual saved paths are also preserved exactly, including user-selected names or session directories containing UUIDs. Tests distinguish these public values from protocol identifiers/codes.

The regression matrix runs every headless subcommand, all 19 modes, and the guided plan chain against a loopback provider with a cleared environment, private home/data directory and `/dev/null` env file. It checks human streams for serialized objects, protocol UUIDs and typed error/status codes, then parses all JSON stdout records. Additional real 80×24 PTY checks cover normal, explicit plain, TERM=dumb and NO_COLOR sends with stderr separated. MCP retains its independent JSON-RPC wire contract; its help is covered by the CLI matrix and its wire behavior by the existing MCP tests.

The F9 changes do not edit saved-document writers in squad-core or drawing code in squad-tui. No real provider was called and no host service was stopped.

The before captures are copied into [plain.before.txt](round-10b-plain-evidence/plain.before.txt) and [dumb.before.txt](round-10b-plain-evidence/dumb.before.txt). Fresh after streams and the literal guidance examples follow below. Native verification ran on reek, Darwin arm64, macOS 27.2.1; PTYs were 80×24.

## Executed plain-guidance examples

These are literal stdout and stderr from the native binary against the development-only happy loopback fixture (six members), TERM=dumb, a cleared environment and private temporary home/data directories. The displayed commands match the plain guidance; the harness supplies only fixture/configuration arguments (`--env-file /dev/null --data-dir ...`). Costs are synthetic fixture values. Model wording is fixture content. All four commands exited 0. Raw streams are retained in [round-10b-plain-evidence/](round-10b-plain-evidence/).

### `squad send '@all What should I build?'`

Exit 0. stdout:

```text
member4: SOURCE_fixture/member4
member2: SOURCE_fixture/member2
member5: SOURCE_fixture/member5
perplexity: SOURCE_perplexity/sonar-pro-search

Sources
- https://example.com/fixture-source
member0: SOURCE_fixture/member0
member3: SOURCE_fixture/member3
member1: SOURCE_fixture/member1
Usage: 7 calls; known cost $0.000315; unknown-cost calls: 0
Completed.
```

Stderr:

```text
Accepted.
Collecting results. Press Ctrl+C to cancel.
```

### `squad run plan 'Build a task service' -o service-prd.md`

Exit 0. stdout:

```text
Completed.
Saved PRD: service-prd.md
Usage: 124 calls; known cost $0.005580; unknown-cost calls: 0
```

Stderr:

```text
Participants: member0, member1, member2, member3, member4, member5, perplexity
Planning: tournament
Planning: attack
Planning: patch
Planning: negative Nancy
Planning: PRD
```

### `squad modes`

Exit 0. stdout:

```text
forge
tune
bass_ackwards_prd
forecast
decide
negotiate
blow_it_up
negative_nancy
readback
debug
trace
rank
debate
tournament
grill
census
crosscheck
survey
probe
```

Stderr:

```text
(empty)
```

### `squad --help`

Exit 0. stdout:

```text
Start a new session and run the TUI

Usage: squad [OPTIONS] [COMMAND]

Commands:
  modes     List available modes without configuration or provider calls
  run       Run a planning chain without opening the terminal UI
  theme     List themes or create a custom TOML theme
  setup     Set up an OpenRouter key and choose a roster interactively
  mcp       Serve Squad tools over MCP (stdio by default, authenticated HTTP optionally)
  send      Open the room headless and submit one message through RoomHandle
  export    Export saved conversation or contest results without starting model calls
  catalog   List free tool-capable models; public OpenRouter/repo GETs send no user data
  models    Print the resolved roster in roster order
  sessions  List your sessions, newest first, with the id to resume each one
  doctor    Run independent checks and print one labeled result per check
  help      Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (squad theme list shows available names)
      --expert                 Use compact decision menus (preference persists when toggled in the room)
      --guided                 Show guided decision menus
      --no-ping                Skip startup reachability requests
      --ping                   Check every model even if it passed recently
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Select the environment file explicitly
      --data-dir <path>        Override the effective data directory
      --bus-log <file>         Write request, commit, and mailbox wake-up diagnostics as JSON lines
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
      --mcp-http <ADDR>        Serve MCP over authenticated Streamable HTTP (shortcut for mcp --http ADDR)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad                     Start a new interactive session
  squad -r                  Resume the newest session
  squad -r <session-id>     Resume a selected session
  squad sessions            List sessions and their ids
  squad send '@all hello'   Send to the newest session
  squad doctor              Check setup without opening a room

Exit codes: 0 success; 1 operation failed; 2 usage; 3 configuration/credentials; 4 storage/session; 5 unavailable/provider; 6 budget refusal; 130 interrupted
```

Stderr:

```text
(empty)
```

## Final verification

Verified on reek, Darwin arm64, macOS 27.2.1. The final source commit is `97366c44d155ee6ff4afa1b309695f1683516780`, after merging `origin/integration/v0.9.0-rc1` at `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`. Immediately before the gate, fetch and merge reported up to date. `origin/feat/v1.0.0-cli-surface` was not an ancestor of integration (`git merge-base --is-ancestor` exited 1); its future help surface is not part of this tested integration base.

The required gate exited 0:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

- Formatting: passed.
- Clippy for the workspace and all targets with warnings denied: passed.
- Workspace tests: 3,775 passed, zero failed. The 14 pre-existing ignored manual measurements and subprocess entry points retain their existing configuration; this change ignores no tests.
- Focused CLI verification: 93 library tests, 56 scripting/accessibility cases and nine output tests passed. The scripting cases exercise every headless command and all 19 modes, including actual Tune prompt content, successful catalog proof receipts, populated exports/sessions/models, and eight native 80×24 PTY send variants (four presentation policies, human and JSON).
- Release coverage preserves exact saved-file content through JSON exports for every contest scope, alongside identifier-free human presentation. Session identifiers remain resolvable through JSON; dates, titles and message counts remain visible to humans.
- Only the human shared-output snapshot changed. Its diff was read before regeneration; JSON assertions and snapshots retain the complete protocol data and semantic scores/tallies.

Builds used one Cargo build at a time, eight build jobs and four test threads in the dedicated `~/squad-targets/r10b-plain` directory. The gate log is retained locally at `/tmp/r10b-gate-97366.log`. The dedicated build target was removed after verification.
