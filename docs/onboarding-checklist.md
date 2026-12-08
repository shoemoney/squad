# Onboarding checklist: install to resume

One pass from a fresh machine to a saved, exported, resumable result, and what to do when a step
goes wrong. Walked against **v0.5.0** on **2026-11-29** (Linux x64, debug build, offline
fixture; see "How this was walked" at the end). Terminal facts live in
[terminal-support.md](terminal-support.md).

**Updated for v0.7.0 in three places only:** the expected version, the `squad doctor` result lines, and the first-run guided setup (a plain `squad` with no key; see
[the first-run captures](reports/onramp-evidence/index.md), taken on 2026-11-30 against the offline fixture). Every other step was
walked on v0.5.0 and has not been walked again.

You need: a terminal at least **80 columns by 24 rows**, an [OpenRouter key](https://openrouter.ai/keys)
with some credit, and Linux x64 or macOS Apple silicon. Squad spends real money on that key; a
cost preview appears before any contest that is estimated above `$2` (`SQUAD_DEBATE_CONFIRM_USD`),
and the daily cap is `$150` by default.

No key yet and just want to look around? Skip to [Try it with no key](#try-it-with-no-key).

## 1. Install

Run the one-line installer from the [install guide](install.md#-installer--macos-arm64-and-linux-x64).

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

The binary installer works with the stock macOS system PATH and Bash 3.2; no Homebrew, Python, Rust or separate xz is needed. On Linux install curl (or wget), CA certificates, tar, xz and standard coreutils; releases require glibc 2.35+.

No `curl`? `wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash` does the same.

Then open a **new terminal window** and check:

```bash
squad --version
```

Expected: `squad 1.0.0 (commit …; built …; target …)` (or newer). `command not found` means the install directory is not on your
`PATH` in this shell; open a new window or add it to the file your shell reads (`~/.bashrc`,
`~/.zshrc`).

Source installs (`./setup.sh`) also complete successfully without a key (exit 0), printing
`Install complete: set your key, then run squad doctor.` and instructions for adding it.
Other doctor failures still fail setup. Standalone `squad doctor` continues to exit 1 until the key is configured.

## 2. Configure a key

Squad reads one env file: `--env-file <path>`, else `.env` in the current directory, else the config
directory file below. A variable already set in your shell wins over the file.

| Platform | Config file |
|---|---|
| Linux | `$XDG_CONFIG_HOME/squad/.env` (default `~/.config/squad/.env`) |
| macOS | `~/Library/Application Support/squad/.env` |

On macOS, themes live under `~/.config/squad/themes/` rather than under the macOS
config directory. `$HOME` is read from the real home, not from a `HOME` override.

The file needs one line, `OPENROUTER_API_KEY=your-key-here`, and mode `0600`. If you ran the installer
with your key, this is already done. If not, run `squad doctor`: with no key it prints the exact
paths and a copy-paste block for your platform (it never overwrites an existing file).

Without a key, running plain `squad` in a terminal opens the guided setup instead: paste the key ("1 of 3"), watch the model check ("2 of 3"), then choose models ("3 of 3") and press Enter.

## 3. Check the setup

```bash
squad doctor
```

Expected last lines: `Overall: PASS` and `Offline checks passed; online checks were not run. Run `squad doctor --online` to test your key before starting `squad`.` Add `--online` to also
test OpenRouter reachability and your key (free; it never generates text). `Overall: FAIL` ends with
`Most important next step: …`; do that, then run `squad doctor` again.

On the first run, `doctor` may also print a model-resolution note about an
unknown cost because no catalog snapshot is cached yet. When `Overall: PASS`
remains, that note is informational and is cleared after the first `--online`
run or successful room start.

## 4. First question

```bash
squad
```

The room opens with a **Start here** card (ask everyone with `@all`, one member with `@name`, `$` for
contests, `Ctrl+P` commands, `F1` help, `Ctrl+C` quit). Type a question and press Enter:

```text
@all In one sentence: what is the most underrated Unix command?
```

Expected: every member's reply streams in, each labelled with its nick, the spend bar at the top
moves, and each reply ends `complete`.

## 5. First contest

Name exactly two members and ask for a judged debate:

```text
@grok @gemini $debate Which pick would save a new developer more time? @judge
```

Use two nicks from your own roster (`/who` lists them). A real debate is above the `$2` threshold,
so a **cost preview** appears: press `y` to run it, `n` to cancel. Expected at the end: a verdict
card, and a pinned bar reading `debate · Complete · Winner: @nick` with `/save` and `/export`
actions. `Esc Esc` (twice within two seconds) stops a running contest.

## 6. Save the result

```text
/save
```

Expected: `Saved Debate result (79 lines) → /full/path/name-1.md`. The file lands in the folder you
launched `squad` from, is mode `0600`, leads with the answer, and is never overwritten (a second
save gets `-2`).

## 7. Export the whole transcript

```text
/export room
```

Squad shows a path field pre-filled with `squad-export.md`; press Enter. Expected: `Exported to
squad-export.md`. If the file exists the field says so and `Tab` offers a new name.

> **Known issue in v0.5.0:** the pinned bar and a few hints say `/export debate`. That needs the contest
> ID and fails with `contest export requires an ID` after you accept the path. Use `/export room`, or
> from a shell run `squad export debate <contest-id>`.

## 8. Quit

Press `Ctrl+C` (or `q` when focus is not in the input). Squad restores your terminal and prints:

```text
Resume this session: squad -r 01a2489d · start a new session: squad.
```

## 9. Resume

```bash
squad sessions
squad -r
```

`squad sessions` lists every session, newest first, with the short ID. `squad -r` reopens the newest;
`squad -r <short-id>` a specific one. Expected: the title bar says `Resumed session … · N messages`, the
transcript is back, and the pinned result bar is restored. A bare `squad` always starts a **new**
session.

## When something goes wrong

| You see | What it means | Do this |
|---|---|---|
| `Configuration: FAIL - OPENROUTER_API_KEY is required` (doctor exits 1) or `OPENROUTER_API_KEY is required…` on start | No key found in your shell, `--env-file`, `./.env` or the config file | Put the key in the config-file path from step 2, run `squad doctor` again. Remember a shell variable beats the file, even when empty |
| A reply card: `Error: PROVIDER_ERROR (HTTP 401)` … `The key is wrong or revoked` | OpenRouter rejected the key | Run `squad doctor --online`; fix `OPENROUTER_API_KEY` (check which file you are really loading, `squad doctor` names it); restart `squad`. To retry that reply: `F6`, then `↑`/`↓` to it, then `t` |
| A reply card: `HTTP 429` … `Rate limited. Wait for the provider retry-after time` | Provider throttling | Wait the stated seconds, then `F6`, `↑`/`↓` to the reply, `t`. Other members' replies are not restarted |
| `HTTP 500` card | Temporary provider fault | Retry as above, or `@` another member |
| Startup exits: `Could not load the model list from OpenRouter (HTTP 503), so Squad did not start.` | The model catalog is down. Squad uses a saved list under a day old when it has one; here none existed | Run `squad` again in a minute. `squad doctor --online` shows reachability and key status |
| `Terminal too small: 60×18. Required: 80×24.` | Window below the minimum | Enlarge the window. Your draft and room activity are kept; the room returns when it is big enough. `Ctrl+C` still exits |
| `Daily max of $X reached…` | Today's spend plus the reservation would pass the cap | Raise `SQUAD_DAILY_MAX_USD` and restart, or wait for tomorrow (local day) |
| `Room main is already open in another squad process (pid N).` | A second `squad` on the same session | Close the other one. `squad export` still works while a room is open |
| You pressed Shift+Enter and the message sent | Your terminal has no kitty keyboard protocol, so Shift+Enter is plain Enter | Use `Ctrl+J` or `Alt+Enter` for a newline |
| `Ctrl+Z` does nothing | Suspend is deliberately off | `Ctrl+C` to quit, `squad -r` to come back |
| Text typed after `/set NAME value` goes nowhere | **Known issue (v0.5.0):** the settings notice stays open and swallows keys | Press `Esc` once, then type |
| `/export …` fails with `contest export requires an ID` | Known issue above | `/export room`, or `squad export <mode> <contest-id>` |

`squad doctor` first, always: it names the file it read, the colour level, the terminal size, the
data directory and today's spend. Logs are in `<data directory>/logs/squad.jsonl`
(`SQUAD_LOG_LEVEL=debug` for more).

## Try it with no key

From a checkout (needs a Rust toolchain; `./setup.sh` installs it):

```bash
cargo build -p squad-cli --bin squad --example mock_openrouter
scripts/offline-room.sh --scenario happy
```

This runs the real room against a loopback fake provider: synthetic answers, no network, no key, no
spend, and its files vanish when you quit. Every step above except quit-and-resume works in it; for
that, source `docs/demo/fixture-shell.sh` in a bash shell (it keeps the session until the shell
exits). Failure rehearsals: `--scenario auth-401`, `rate-429`, `server-500`, `catalog-down`, and more
in [offline-fixture.md](offline-fixture.md). The recordings in the README were made this way.

## How this was walked

- **Fixture walk, 2026-11-29, v0.5.0, Linux x64, 120×36 tmux:** steps 3 to 9 passed in order,
  with the outputs quoted above. Step 1 (installer) and the real-key part of step 2 and 3
  (`doctor --online` against OpenRouter) were **not** walked here: no network installer or real key
  was used. `doctor --online` against the fixture reaches the catalog but the fixture has no key
  endpoint, so it reports `key validity: FAIL - HTTP 404`; that is the fixture, not Squad.
- **Failure rows** were each reproduced with the matching fixture scenario (`auth-401`, `rate-429`,
  `catalog-down`), the 60×18 resize in tmux, and a run with no key in a clean `HOME`. Real
  OpenRouter 401/429 wording may differ from the synthetic one.
- Not walked: macOS, Windows, a human following this cold. See [terminal-support.md](terminal-support.md).

## Installer status contract

`squad doctor --setup-status` appends exactly one stable line to its usual offline report:
`SQUAD_DOCTOR_STATUS=ready`, `SQUAD_DOCTOR_STATUS=missing_api_key`, or
`SQUAD_DOCTOR_STATUS=failed`. The middle value means the only failure is the typed missing-key
configuration error; storage, session, logging and other configuration failures produce `failed`.
Doctor's exit codes remain 0 for ready and 1 for either failure status. This flag cannot be combined
with `--online`. `setup.sh` defers only exit 1 with `missing_api_key`; it never parses diagnostic prose.
`crates/squad-cli/tests/doctor.rs` checks the real binary's codes, and
`scripts/test-setup-doctor.sh` checks the complete setup path in CI on both host platforms and both containers.
