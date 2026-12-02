# Squad UX round 5 — onboarding and power use

Reviewed candidate `a71341157e03e607f5e414b2144ac48af3bfea3a` (v0.6.0), on dev2, Linux/X11, 2026-11-30. Scope: onboarding and daily use. **Onboarding: 8/10. Power use: 8/10.** No unrecoverable wall was demonstrated in the exercised workflows.

## Scores

**Onboarding — 8/10.** The first screen, searchable help, participant prompt and result bar carried a newcomer through a [finished Debate](round-5-evidence/journey/debate-finished.txt), [finished twelve-member Tournament](round-5-evidence/journey/tournament-finished.txt) and [saved report](round-5-evidence/journey/tournament-save.txt). The install itself succeeded and explained PATH/key setup, but it [installed v0.5.0](round-5-evidence/journey/install.txt) while the candidate [README advertises v0.6.0 as released](round-5-evidence/journey/readme-install-excerpt.txt); a nine needs that entry path to deliver the advertised experience and less trial and error reaching mode-specific help.

**Power use — 8/10.** A [639-message resumed room](round-5-evidence/journey/resumed.txt), [twelve saved sessions](round-5-evidence/journey/cli-sessions.txt), [restored old-message search](round-5-evidence/journey/large-search-restored.txt), [draft restoration](round-5-evidence/journey/history-draft-restored.txt), [paste/edit](round-5-evidence/journey/multiline-edit.txt), [quote-and-type](round-5-evidence/journey/quote-composer.txt) and [scripted MCP tournament](round-5-evidence/journey/mcp-transcript.jsonl) all worked. A nine needs an in-app route for session discovery/switching and a palette whose “runs” entries either execute or clearly explain unavailability; the [session search](round-5-evidence/journey/palette-sessions.txt) instead leads to a [mouse-only no-op](round-5-evidence/journey/palette-mouse-run.txt).

## Method and journey counts

Built once with `CARGO_BUILD_JOBS=4 cargo build -p squad-cli --bin squad --example mock_openrouter` after `free -g` showed 18 GiB available on the 30 GiB host; [build log](round-5-evidence/journey/build.log). No full suite, release build or product edits. Final [cargo clean](round-5-evidence/journey/cleanup.txt) removed 6.6 GiB of worktree build output. The README's exact installer command ran with a fresh HOME and no inherited credentials; the installed release was then set aside to review the candidate binary. Missing-key startup was separately run from a fresh HOME/current directory and produced an actionable, non-overwriting [setup recipe](round-5-evidence/journey/unconfigured-startup.txt).

Interactive work used the real binary and `mock_openrouter --scenario happy --members 12`, a cleared environment, fresh HOME/data, explicit `/dev/null` env file and fixture credentials. [drive.py](round-5-evidence/journey/drive.py) records that isolation; [actions.jsonl](round-5-evidence/journey/actions.jsonl) records literal input, keys, captures and geometry. A direct fixture launcher retained data for the twelve-session/resume exercise; the prescribed script was also run with `--run --scenario happy` ([capture](round-5-evidence/journey/launcher-check.txt)), avoiding its eight-job rebuild. No real provider calls or real `.env` reads were made.

A dedicated xterm window on `DISPLAY=:1` attached to private tmux server `journey-r5`; screenshots were taken by window ID. The app was exercised at [80×24](round-5-evidence/journey/debate-finished.png) and [140×42](round-5-evidence/journey/wide.png). Most inputs were reproducible tmux key sequences delivered to that terminal session; Escape and the participant-submit Return were also delivered through X11 window-targeted key events. Initial xterm synthetic events were ignored until `allowSendEvents` was enabled; this is a harness issue, not an app finding. The tmux status line initially reduced the pane to 80×23; disabling it and attaching the terminal restored 80×24. Those preliminary probes are retained in the log and excluded from journey counts.

Counts below use one unit per literal character or named key/chord, not physical modifier presses. Captures and waiting cost zero. They describe the actual exploratory path, not a claimed minimum; [machine-readable counts](round-5-evidence/journey/journey-counts.json) identify inclusive action-log ranges.

| Journey | Key units | Outcome |
|---|---:|---|
| Open help, explore `$`, find Debate topic, insert its example, submit, choose participants | 43 | Judged Debate complete |
| Save that Debate | 6 | 79-line Markdown report |
| Dismiss save notice, palette → Tournament, add `Propose a service`, submit | 32 | Twelve-member Tournament complete |
| Save that Tournament | 6 | 229-line Markdown report |

The Debate path plus saved report therefore took **49** units; Tournament plus saved report took **38**. Reports themselves survive temporary HOME cleanup: [Debate](round-5-evidence/journey/artifacts/tabs-or-spaces-1.md), [Tournament](round-5-evidence/journey/artifacts/propose-a-service-1.md).

### Hesitations and wrong turns

- `$` opened [mode suggestions](round-5-evidence/journey/mode-menu.txt). Tab did not immediately insert the first mode as guessed; [Suggestions help](round-5-evidence/journey/debate-help.txt) explained that Enter accepts it.
- F1 with `$debate` in the composer still opened [generic composer help](round-5-evidence/journey/debate-insert-help.txt). Finding mode-specific guidance required Tab to the index, then `/debate` and Enter. Typing bare `debate` in the index did nothing because `/` starts filtering ([before](round-5-evidence/journey/help-index-filter.txt), [successful topic](round-5-evidence/journey/help-debate-topic.txt)); these six wasted characters are included in 43.
- The Debate example said “followed by a judge”; it did produce a verdict without manually adding `@judge`. The participant prompt explicitly said “names only” and showed eligible names, so selection needed no external help ([prompt](round-5-evidence/journey/debate-progress.txt)).
- Canceling the export dialog restored `/export tournament` as a draft; submitting again and accepting the default destination succeeded ([dialog](round-5-evidence/journey/export-tournament.txt), [saved](round-5-evidence/journey/export-saved.txt)).
- In daily-use quoting, guessed `q` quit rather than quoting. This was a wrong guess, not contradicted guidance: the [selection bar](round-5-evidence/journey/selected-message.txt) says Enter Actions. After resume, [Enter Actions → Enter Quote](round-5-evidence/journey/message-actions.txt) worked and `why` entered the composer. A mistakenly sent literal `Backspace` earlier in the driver is also a harness error, not lost product input.

## Findings, most serious first

### 1. README install path delivers a different release — confuses; no wall

**Did:** Ran the README one-line installer in an empty HOME. **Observed:** checksum verification and installation succeeded, but the downloaded binary was v0.5.0; the candidate README says v0.6.0 is out. **Expected:** the advertised version, or an explicit candidate/unpublished-release notice. [Installer output](round-5-evidence/journey/install.txt), [README excerpt](round-5-evidence/journey/readme-install-excerpt.txt). This is evidence about the public installer at review time, not proof that the candidate's binary is wrong.

### 2. Palette advertises a mouse-only action as runnable — confuses; no wall

**Did:** Searched `session` in Ctrl+P, then pressed Enter on the single result. **Observed:** it offered “Focus composer or transcript; select clicked reply … runs Left click”; its detail says “Mouse only,” but Enter left the palette unchanged without an explanation. **Expected:** an unavailable label instead of “runs,” or an executable keyboard equivalent with clear feedback. [Before](round-5-evidence/journey/palette-sessions.txt), [after Enter](round-5-evidence/journey/palette-mouse-run.txt), [exact keys](round-5-evidence/journey/actions.jsonl). Esc recovered immediately. Key-name lookup itself works: [Ctrl+J search](round-5-evidence/journey/palette-key-search.txt) and [executing newline](round-5-evidence/journey/palette-newline-runs.txt).

### 3. Session navigation requires leaving the room — confuses / repeated key cost; no wall

**Did:** Created eleven additional real empty sessions, listed all twelve, and looked for session navigation in the palette. **Observed:** the shell list is useful—short IDs, timestamps, message counts and resume syntax—but the palette search provides no session action. **Expected:** a session picker reachable from Ctrl+P, with enough prompt text to choose the old room without quitting and copying an ID. [Twelve-session list](round-5-evidence/journey/cli-sessions.txt), [palette lookup](round-5-evidence/journey/palette-sessions.txt), [successful explicit resume](round-5-evidence/journey/resumed.txt). The shell route is documented in [top-level help](round-5-evidence/journey/cli---help.txt), so this is friction, not a wall; the eleven empty sessions do not establish how well long similar titles would distinguish real sessions.

## Daily-use checks and CLI help

The workload consisted of addressed messages through the TUI, not database injection. Read-only [inventory](round-5-evidence/journey/inventory.txt) corroborates 589 completed ordinary model messages by the end; the UI itself reported 639 messages before the MCP run and 640 afterward. History projections are duplicated per recipient, so their row count was not used as the room size.

- **Search/paging:** Ctrl+F `JOURNEY-000` located the earliest marker; Enter jumped there, PgUp reached the preceding tournament, and End returned to live ([search jump](round-5-evidence/journey/search-jump.txt), [paging](round-5-evidence/journey/page-up.txt), [restored search](round-5-evidence/journey/large-search-restored.txt)). The immediate first search capture briefly said no matches; it resolved on the following capture, so it is not reported as a persistent search failure. No sustained interactive stall was observed; this was not a timed latency benchmark.
- **History/edit/paste/quote:** Up recalls the previous submitted input and Esc restores the draft ([history](round-5-evidence/journey/history-previous.txt), [restore](round-5-evidence/journey/history-draft-restored.txt)); bracketed paste preserved LF without submitting ([paste](round-5-evidence/journey/multiline-paste.txt)), Ctrl+J added a fourth line, and quoting retained composer focus ([quote](round-5-evidence/journey/quote-composer.txt)).
- **Themes:** explicit light and mono restarts preserved the room ([light](round-5-evidence/journey/theme-light-settled.png), [mono](round-5-evidence/journey/theme-mono.png)). The first-run notice supplies both override names ([first screen](round-5-evidence/journey/first-screen-real.txt)); no live theme picker was found ([palette search](round-5-evidence/journey/palette-theme.txt)).
- **Export:** both TUI mode export and selected-session CLI room export wrote Markdown ([TUI](round-5-evidence/journey/export-saved.txt), [CLI](round-5-evidence/journey/cli-room-export.txt), [full room artifact](round-5-evidence/journey/artifacts/full-room.md)). A selected-session JSON send also succeeded ([output](round-5-evidence/journey/cli-send-json.txt)).
- **MCP:** stopped the TUI to release the room lock; [standalone script](round-5-evidence/journey/mcp-review.py) initialized stdio, discovered tools, read roster, started a four-member tournament, polled completion, retrieved champion/plan/rankings and listed runs. [Protocol transcript](round-5-evidence/journey/mcp-transcript.jsonl) records complete status, twelve completed work items and zero failed work. No external MCP client or paid service was needed.
- **CLI/help:** ran top-level help, doctor, and help for mcp/send/export/models/sessions/doctor plus all nineteen export targets ([file inventory](round-5-evidence/journey/cli-help-index.txt)). `help --help` is rejected; `help` and `help help` provide the built-in help route ([output](round-5-evidence/journey/unconfigured-help-help.txt)). Offline [doctor](round-5-evidence/journey/cli-doctor.txt) supplies actionable checks; `doctor --online` reaches the fixture but its key-validity endpoint returns 404 ([output](round-5-evidence/journey/cli-doctor---online.txt)), so real key validation cannot be scored from this fixture.

## Outside my part

The default dark fallback on this white xterm makes yellow result text and one pale roster name hard to read ([screenshot](round-5-evidence/journey/debate-finished.png)); explicit light improves it ([screenshot](round-5-evidence/journey/theme-light-settled.png)); detailed contrast/terminal compatibility belongs to the presentation review.

## Could not assess / tools missing

This is an informed simulated newcomer, already exposed to the brief's mode examples, not an independent novice study. Real key entry, provider quality/latency, paid accounting, macOS/Windows terminals, remote HTTP/OAuth MCP, native clipboard delivery, accessibility and large pasted documents were not assessed. The permitted single debug build and short fixture replies do not establish optimized long-session performance; the screenshots and action log establish interaction/state, not frame-time percentiles.

No essential Linux review tool was missing: xterm, tmux, xdotool and ImageMagick supplied the required terminal evidence. Better coverage needs an independent first-time tester, a macOS Apple-silicon terminal, and fixture support for the doctor key-validity endpoint; a separately authorized optimized build would be needed for comparative latency profiling. No extra install was necessary for the newline-delimited stdio MCP client.
