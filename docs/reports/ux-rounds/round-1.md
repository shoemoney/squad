# Squad UX review — round 1 of 7

Score: 4/10

Squad can complete substantial work: four contest modes ran to successful completion offline, replies stream into a usable transcript, completion menus explain modes, cost confirmation remains usable at 80×24, and undersized terminals recover cleanly. It falls well short of the requested mature-TUI bar because help is effectively absent, completed work can still look unfinished, Esc can stop work while leaving the apparent modal open, and old errors survive success, clear, and restart. A new user can discover a happy path, but cannot reliably distinguish waiting, failure, completion, or the correct recovery action. This score evaluates usability against that bar, not model-answer quality or engine correctness.

## Scope and evidence

- Reviewed source: `3050d94e8fd88d505431e32ce4b67ce48aa6f158`, merge of main into the resume-sessions candidate. Its Cargo package version is still **0.2.1**; this is the requested v0.3.0-candidate branch review toward v0.9.0-beta.
- Host: dev2. Built successfully with `CARGO_TARGET_DIR=$HOME/.cache/squad-verify-target CARGO_BUILD_JOBS=4 cargo build -p squad-cli --locked` in 62 seconds. No product code changed; only this report is committed.
- Drove the actual debug binary in a dedicated tmux PTY at 120×36, 100×32, 80×24, and 60×15. Used `capture-pane -p` text captures; representative excerpts are embedded below, so the evidence survives the temporary sessions.
- Read `crates/squad-cli/tests/pty.rs`, `tests/support/canonical_pty_audit.rs`, and `crates/squad-agents/tests/support/fake_openrouter.rs` before running. Cleared the child environment; used an isolated HOME/data directory, `--env-file /dev/null`, a synthetic key, concrete fixture model IDs, and loopback `OPENROUTER_BASE_URL`. Never read `.env`, fetched credentials, or called OpenRouter. All reported dollars are synthetic local ledger values.
- Manual provider: temporary Python standard-library HTTP server following the existing fixture's models, SSE completion, and generation endpoints. Mode answers follow existing workflow-test contracts. A second loopback responder corrected the Rank fixture's extraction of authorized input. The first Rank failure was deliberately retained as a failure-state observation; it is **not evidence of a Rank engine defect**.
- Successful end-to-end journeys: **Debate, Forecast, Survey, Rank**, each checked against SQLite `contests.active=0` and terminal state, as well as the real screen. Also exercised question-first Debate selection and cost cancellation, stopped Forecast, failed Rank, ordinary replies, mentions, suggestions, search, F-key controls, export/save, set/stop/clear, resume, doctor, and invalid-input classes.
- Effects were off for stable captures. No claims about animation quality, sustained performance, a live provider, macOS terminals, screen-reader usability, or the other fourteen modes' execution. Those modes' help coverage is source-inspected, explicitly distinguished below. No full test suite was needed for a report-only change.
- The task allows writing only this report. Accordingly, durable review evidence is recorded here; no wiki or product-file edits were made. Application-created files lived in temporary review directories.

### Reproduction setup

Use the fixture catalog's concrete models, not aliases that require real resolution probes. This round used `fixture/member0`, `fixture/member1`, `fixture/member2`, and `fixture/judge`, with known synthetic pricing. The essential environment is:

```text
HOME=<isolated review directory>
TERM=xterm-256color
OPENROUTER_API_KEY=fixture-key
OPENROUTER_BASE_URL=http://127.0.0.1:<local fixture port>/api/v1/
SQUAD_MODEL_A=fixture/member0
SQUAD_MODEL_B=fixture/member1
SQUAD_MODEL_C=fixture/member2
SQUAD_JUDGE_MODEL=fixture/judge
SQUAD_ROUNDS=1
SQUAD_FX=off
SQUAD_DAILY_MAX_USD=200
SQUAD_DEBATE_CONFIRM_USD=100
```

Start from an empty directory with an explicitly cleared environment, `--env-file /dev/null --data-dir <isolated>/data`. For cost confirmation, change the threshold to 0; for cap refusal, restart with daily max `0.000001`. For resume, reuse the data directory and add `-r`. In tmux, `paste-buffer -p -r` preserves LF newlines; the default paste converts them to CR, which is a harness difference. Initial concatenated drafts and adjacent Esc/F-key sequences were corrected and re-tested before recording findings. Do not interpret those initial automation mistakes as product bugs.

## Findings, ranked by user impact

Severity follows the requested definitions: P0 means stuck, P1 confused, P2 polish. No unrecoverable P0 was demonstrated. Several P1s create a convincing appearance of being stuck even though the room still accepts commands.

### 1. P1 — Completed contests still present unfinished work

**Where / reach:** Run `@all $survey Why test software?` with valid fixture outputs; wait for completion, then quit and `squad -r`. Also complete Forecast and Rank.

**User sees:** Survey retains two `Judging · @judge` cards saying `@judge · awaiting ruling` after the committed state is COMPLETE, completeness is true, and every assignment is done. It survives resume. Forecast's visible phase was `explaining` alongside its pooled report after SQLite COMPLETE. Successful Rank retains `COMPARING 9/9 judgments returned` above `Result: ranked`.

**Why:** The user cannot tell whether to keep waiting, stop the contest, or trust/export the answer. This is a presentation dead end, not a claim that the engine is still running.

**Fix:** Reconcile every mode view and internal judge case with authoritative terminal state. Render one unambiguous Complete/Stopped/Failed heading; retire internal waiting cards. Put `Save / Export / Ask a follow-up` next to the terminal report.

**Likely files:** `crates/squad-tui/src/session.rs`, `composed.rs`, `widgets/case.rs`, `widgets/contest_status.rs`, `widgets/survey.rs`, `widgets/forecast.rs`, `widgets/rank.rs`; runtime regression coverage in `crates/squad-tui/tests/contest_completion_runtime.rs`.

### 2. P1 — Esc on the model panel can stop the underlying contest

**Where / reach:** F8 in an idle room; press Esc. Repeat while a fixture-delayed Forecast is framing.

**User sees:** The panel remains open. In idle state the footer changes to `Nothing to stop`. During the delayed Forecast, one Esc left the panel open while the contest changed to `stopped: stopped`.

**Why:** A conventional attempt to dismiss an overlay affects the user's running job. F8 is documented as the close key, but that does not make Esc safe or consistent with search, export, debug, and transient overlays.

**Fix:** Make visible overlays own dismissal before any global stop action; Esc closes model details and returns focus. Keep stopping explicit and consistently confirmed. Test actual feed states during framing and later phases, not only a seeded generic active flag.

**Likely files:** `crates/squad-tui/src/app.rs` (`escape`, F8 handler, active-contest logic), `session.rs`, `ui.rs`.

### 3. P1 — There is no usable context-help entry point

**Where / reach:** F1 and `?` in the composer and transcript; `/help` at 120×36 and 80×24; inspect F-key panels and mode cards.

**User sees:** F1 does nothing. `?` types a character in input and does nothing in transcript focus. `/help` opens a large panel containing only `Address a member with @nick, or use /stop, /clear, /set`. It omits search, save, export, F-key panels, focus, quotes, retry/regenerate, mode syntax, and recovery.

**Why:** The app has many useful controls but no reliable place to learn them. The protocol owns an example list, yet the actual router returns a much smaller hard-coded string.

**Fix:** Wire F1 everywhere and `?` outside text entry to searchable, scrollable context help. Make `/help` open it too. Include current mode purpose, valid examples using the actual roster, keys, commands, and error recovery. Offer a searchable action palette from that surface.

**Likely files:** `crates/squad-tui/src/app.rs`, `ui.rs`, `actions.rs`; `crates/squad-core/src/router/mod.rs`; `crates/squad-protocol/src/parser/mod.rs`, `parser/parser.rs`.

### 4. P1 — Old errors impersonate current state indefinitely

**Where / reach:** Fixture returns HTTP 401 for `@a UX_ERROR`; subsequently complete a valid Rank, resume, clear, or run a successful command. Also resume after a cap refusal with a larger cap.

**User sees:** `PROVIDER_ERROR (HTTP 401): Fixture invalid key` remains below a successful Rank and after `/clear` and restart. After raising the cap back to $200, the room still displays the old `Daily max of $0.00 reached...` during a new question-first journey. A newer notice temporarily masks, rather than resolves, the old error.

**Why:** The footer describes history as if the application is currently broken. It also displaces key hints and new-user tips. Clear appears to have failed.

**Fix:** Separate historical work errors from current notices. Bind error banners to their request/work, give them a dismiss action, and resolve obsolete global errors when the relevant condition changes. Display archived errors in the transcript rather than resurrecting them in the active footer.

**Likely files:** `crates/squad-tui/src/session.rs` (`last_error`, restore and clear), `app.rs` (notice lifecycle), `ui.rs` (footer precedence).

### 5. P1 — Recovery instructions are clipped into a single footer row

**Where / reach:** `/export wrong` at 120 columns; trigger a cap at 100 or 80 columns; enter invalid commands at 80×24.

**User sees:** Export usage ends mid-list at `...negotiate|blo`. At 80 columns a cap message ends at `(S`. Exit/help hints disappear while an error or notice occupies that row. Errors such as `Unknown slash command: /wrong.`, `Unknown variable: BAD.`, and `Invalid id: bad-id.` give no suggested correction or help action.

**Why:** The state requiring the most guidance has the least room for it. Some parser errors are excellent—missing recipient, ranges, and unclosed code explain a correction—but the presentation cannot accommodate longer ones.

**Fix:** Keep a permanent compact Help/Quit key strip. Put errors in a wrapping, dismissible panel with a short summary, full details, and a concrete recovery example. Suggest valid commands, variables, recipients, and recent IDs rather than printing an entire grammar into one line.

**Likely files:** `crates/squad-tui/src/ui.rs`, `layout.rs`, `app.rs`, `validation.rs`; `crates/squad-protocol/src/parser/errors.rs`, `parser/parser.rs`.

### 6. P1 — First run promises unaddressed chat, then rejects it

**Where / reach:** First fake-key launch; type `hello` at `Ask the squad…`. Separately launch without a key in a PTY.

**User sees:** The empty room is mostly a logo. The placeholder invites a plain message; Enter rejects it with `Add at least one recipient: @nick or @all.` Rotating examples eventually teach mentions, but do not provide persistent onboarding. Without a key the program exits with one sentence naming an environment variable; the richer missing-key screen in `screens.rs` is not the observed CLI launch path.

**Why:** The first interaction contradicts the invitation. Key setup does not show a complete shell example, where to obtain a key, or the doctor command on the actual failure path.

**Fix:** Show persistent empty-state copy: `Start with @all <question>`, `@` models, `$` modes, F1 help, and Quit. Either make unaddressed chat target the squad or change the placeholder. Make the actual missing-key diagnostic include setup steps, the explicitly selected config path, and `squad doctor`.

**Likely files:** `crates/squad-tui/src/ui.rs`, `widgets/input.rs`, `typeahead.rs`, `screens.rs`; `crates/squad-cli/src/main.rs` and configuration error handling.

### 7. P1 — Failed, stopped, and cancelled runs have no recovery affordance

**Where / reach:** Run Rank with invalid fixture responses; stop a delayed Forecast; cancel a Debate preflight with N.

**User sees:** Rank says `insufficient_comparisons`, lists skipped assignments, and leaves `Invalid rank response` below the input. Forecast says `stopped: stopped`. Cancelled Debate retains `Topic unavailable`, waiting participants, and a closing-round layout. None offers a local rerun, edit prompt, inspect error, or export-partial action.

**Why:** There is an outcome but no next step. Low-level phase names and waiting rows make terminal states look active. A user must discover whether to retry a work item, regenerate, or resubmit the whole mode.

**Fix:** Give terminal mode cards concise reasons and explicit supported actions. Differentiate recoverable work retry from rerunning an entire contest; explain when a restart creates a new contest and cost preview. Do not show waiting rounds for a cancelled admission.

**Likely files:** `crates/squad-tui/src/widgets/contest_status.rs`, `widgets/rank.rs`, `widgets/forecast.rs`, `widgets/debate.rs`, `app.rs`, `actions.rs`.

### 8. P1 — Export failure discards the destination editor

**Where / reach:** `/export room`, accept `squad-export.md`, repeat; also `/save /no/such/folder/out.md`.

**User sees:** First export succeeds. Repeating it closes the path modal, restores `/export room` as the draft, and reports only `File exists (os error 17)`. Save to a missing parent says `Could not save: No such file or directory (os error 2)`.

**Why:** Preserving existing files is good, but a predictable collision requires restarting the export workflow. The message does not identify the destination or offer a path correction.

**Fix:** Keep the destination modal and typed path open on failure. Focus the path and offer a numbered alternative; include the path and actionable reason. For save, offer another path or explain the missing parent without silently creating arbitrary directories.

**Likely files:** `crates/squad-tui/src/app.rs`, `actions.rs` (`export_file`), `save.rs`, `ui.rs`.

### 9. P1 — Discovery hints use models that do not exist in the room

**Where / reach:** With roster a/b/c, run question-first `@all $debate Which test strategy? @judge`.

**User sees:** `Type two names, e.g. @grok @gemini · Esc to cancel`, above eligible @a, @b, @c. A wrong pick does correctly say `Pick exactly two of: @a, @b, @c.`

**Why:** Following the primary instruction literally causes an unknown-recipient error. This matters for custom rosters, not just the fixture.

**Fix:** Generate examples from eligible live members. Keep one clear selection heading, and show exactly what counts as a selection versus an ordinary follow-up message.

**Likely files:** `crates/squad-tui/src/widgets/pick.rs`, `selection.rs`, `ui.rs`.

### 10. P1 — Settings discovery is incomplete and acknowledgements are weak

**Where / reach:** `/set ROUNDS 2`, `/set ROUNDS 99`, `/set BAD 3`, and bare `/set`; compare slash completion with parser usage.

**User sees:** Valid set clears the draft, with no lasting visible current-value panel. Bad numeric values give useful ranges; unknown names give no alternatives. Bare `/set` lists only ROUNDS, GRILL_ROUNDS, CENSUS_PASSES, while completion advertises additional supported mode variables. Doctor separately explains persisted precedence for CENSUS_PASSES.

**Why:** The user cannot confidently discover all settings or tell which values apply to the current session, environment, and next run.

**Fix:** Make bare `/set` show a scrollable settings table with current value, valid range, scope, and source. Acknowledge changes as `ROUNDS: 1 → 2; applies to the next contest`. Generate usage and completion from one inventory.

**Likely files:** `crates/squad-protocol/src/parser/parser.rs`, variable/config definitions; `crates/squad-tui/src/app.rs`, `typeahead.rs`, `ui.rs`; `crates/squad-cli/src/doctor.rs`.

### 11. P2 — Search and F-key state are hard to discover

**Where / reach:** Ctrl+F with matching and missing text; F5/F7/F9 on an ordinary room; F6 then message navigation/Enter; F12.

**User sees:** Search works, with `Find: missing · 0/0 · Enter Next · ↑ Prev · Esc Close`; matching search showed 1/16 and moved through results. But Ctrl+F is absent from the normal footer and only appears in a rotating tip. F7 pauses follow even with no score card. F5/F9 silently do nothing without a relevant contest. F12 is not in the normal hints. Message actions have a useful local Quote/Esc hint once found.

**Why:** Users need prior knowledge or patience through tip rotation. Empty control states appear broken. F6 changes focus without a consistently explicit Input/Transcript mode label.

**Fix:** Put search, focus state, and help in a stable footer; list contextual F-keys in help/palette. Explain unavailable controls, and avoid changing follow mode when there is nothing to expand. Say `No matches; edit search or Esc` rather than only 0/0.

**Likely files:** `crates/squad-tui/src/app.rs`, `search.rs`, `ui.rs`, `typeahead.rs`, `widgets/debug.rs`.

### 12. P2 — Save success can name the result after an unrelated failed prompt

**Where / reach:** Complete Rank after sending `@a UX_ERROR`; run `/save`.

**User sees:** `Saved ux-error-1.md`. Opening that file shows the correct `# RANK` report for criterion impact, not an error answer.

**Why:** The report content is preserved, but its name makes the successful artifact look like a failed request. Saving offers no source preview to resolve that ambiguity.

**Fix:** Persist and use the contest's actual prompt/source for filenames, and say `Saved Rank result to <absolute path>`. Let the user inspect the selected source before saving when multiple deliverables exist.

**Likely files:** `crates/squad-tui/src/save.rs` (`plan`, prompt fallback and slug), `session.rs`, save acknowledgement in `app.rs`.

## Help coverage table

“Partial” means local hints or explanations exist, not that the requested F1/context-help overlay exists. **No tested screen has that overlay.** Runtime = directly driven; source = inspected without claiming a successful journey.

| Screen / panel | Context help | Evidence / missing guidance |
|---|---|---|
| Missing-key CLI launch | partial | Runtime: variable named; no setup recipe or doctor hint on actual path |
| Startup model-resolution checklist | partial | Source: seat progress and Ctrl+C; no help explaining failures |
| Initial / cleared room | partial | Runtime: placeholder and rotating tips; no persistent start guide |
| Resumed room | partial | Runtime: session ID/history restored; no resumed-state explanation; stale errors |
| Composer / recipient completion | partial | Runtime: model slugs and @all description; no context overlay |
| `$` mode suggestions | partial | Runtime menu; source inventory describes all 18 modes; only a viewport subset visible |
| Slash suggestions / command discovery | partial | Runtime; source annotations; not a complete action palette |
| `/help` | partial | Runtime: one sentence, Esc Close |
| Transcript / message actions / quotes | partial | Runtime: F6 navigation, Quote and Esc hints once focused |
| Search, including empty results | partial | Runtime: next/previous/Esc; search key itself poorly exposed |
| F5 Crosscheck cells | no | Key driven without grid; specialized grid source inspected; no context help |
| F6 focus switch | partial | Runtime: normal footer; no stable explicit focus mode |
| F7 score/report expansion | partial | Runtime Debate details; source Probe/Survey/Decide; overloaded meaning |
| F8 model details | partial | Runtime: Up/Down and F8 Close; Esc inconsistent |
| F9 Trace claim selection | no | Key driven without Trace; source handler; no general entry guidance |
| F12 debug | partial | Runtime: debug label, counters, Esc Close; no explanation of counters |
| F1 / F2–F4 / F10–F11 | no | Runtime: no panel/action; F1 is the missing-help gap |
| Question-first participant pick | partial | Runtime: eligible roster and count, but example names invalid |
| Preflight cost confirmation | partial | Runtime 80×24: call breakdown, estimate/reserve, Y/N; technical copy |
| Human answer / choice step | partial | Source: Readback, Debug and PRD response syntax; no universal help/exit strip |
| Export destination modal | partial | Runtime: preservation rule, Enter Save, Esc Cancel |
| Save result / failure | partial | Runtime: basic acknowledgement or OS error; no source preview |
| Settings /set | partial | Runtime: ranges and usage; incomplete inventory |
| Error / budget / stop notices | partial | Runtime: some corrections; no full help; footer truncation |
| Terminal too small | partial | Runtime: required size, preservation, resize, Ctrl+C; good recovery |
| Room locked | partial | Source only: PID and exit copy; real same-room contention not verified |
| CLI help / invalid CLI input | partial | Runtime: Usage and --help; no in-app context |
| `squad doctor` | partial | Runtime with/without key: labeled checks and sources; no guided repair flow |

| Contest mode (all 18) | Context help | Review extent / useful guidance |
|---|---|---|
| Debate | partial | Runtime completed, pick, preflight/cancel; F7 and judge follow-up hints |
| Tournament | partial | Source + suggestion: purpose, bracket/status presentation; no context keys guide |
| Grill | partial | Source + suggestion: purpose and turns; no context help |
| Census | partial | Runtime missing-source error; source passes/reports; no context help |
| Crosscheck | partial | Source: purpose, stop-rule explanation and evidence grid; F5 not generally discoverable |
| Survey | partial | Runtime COMPLETE; progress labels and F7 handler; stale judge cards |
| Probe | partial | Source: purpose, prediction matrix includes F7 hint |
| Forge | partial | Source: purpose and artifact report; no context help |
| Forecast | partial | Runtime COMPLETE and STOPPED; report explains spread versus confidence interval |
| Decide | partial | Source: purpose, rubric report and F7 handler; no context help |
| Negotiate | partial | Source: purpose, preparation/rehearsal report; no context help |
| Blow It Up | partial | Source: purpose, attack/report display; no context help |
| Readback | partial | Source: purpose, numbered reading/answer hint; no context help |
| Debug | partial | Source: purpose, observation-answer hint; no context help |
| Trace | partial | Source: purpose, source-backed report, F9 claim action; no context help |
| Rank | partial | Runtime FAILED and COMPLETE; missing-items guidance and report caveats; no recovery actions |
| Tune | partial | Source: purpose, execution/generation report; no context help |
| Bass Ackwards PRD | partial | Source: purpose, `/answer` then `/continue` hint; no context help |

## Dead-end table

This is the inventory of reachable states actually exercised, not a claim to enumerate every protocol error. “Exit shown” means visible on that screen at that moment; Ctrl+C generally still worked even when absent from the footer. A shell return counts as an exit for CLI errors. “Partial” for next action means inferred, incomplete, clipped, or generic.

| Error / empty / terminal state reached | Next action shown? | Exit shown? | Observation |
|---|---|---|---|
| No key, PTY launch | partial | yes: returns to shell | Add variable; no complete setup example |
| Doctor without key | partial | yes: returns | Labeled failure, writable data check; no complete setup recipe |
| Doctor with fake key | yes | yes: returns | PASS, effective config, cached models; online checks opt-in |
| New empty room | partial | intermittent tip/footer | Logo, Ask the squad, rotating valid examples |
| Cleared room | partial | no in captured state | Old provider error persists; retained spend not explained locally |
| Plain unaddressed message | yes | no | Add @nick or @all; draft preserved |
| Empty submission | yes | no | Enter a message or command |
| Unknown slash command | no | no | Names the bad command only |
| Unknown `$` command | no | no | Names bad token only |
| Unknown recipient / stop target | no | no | No nearest names or open-roster action |
| Mixed @all and explicit recipients | yes | no | Use @all alone or individual recipients |
| @all exclusions remove everyone | partial | no | Must leave at least one recipient |
| Unknown variable / assignment | no | no | No accepted-variable list |
| Out-of-range setting | yes | no | ROUNDS range 1–20 |
| Bare /set | partial | no | Usage lists only original three variables |
| Multiple `$` modes | yes | no | Use only one command |
| Missing Census source | yes | no | Quote/paste/latest-reply alternatives |
| Missing Rank criterion | yes | no | Add what to rank by |
| Missing Rank items | partial | no | Three to forty after --; no visible newline instructions with error |
| Unclosed inline backtick | yes | no | Close inline code with a backtick |
| Unclosed triple backticks inline | partial | no | Reported as inline-code error in tested placement |
| Invalid export scope | partial | no | Scope usage clipped mid-list |
| Invalid contest/debate ID | no | no | Invalid id/debateId; no ID picker |
| Oversized paste, 70,000 bytes | partial | no | Maximum 32,768 stated; insertion rejected |
| /answer with nothing waiting | no | no | Nothing is waiting for an answer |
| /continue with nothing waiting | no | no | No census is waiting for a plan |
| /save with no result or reply | partial | no | Nothing to save; no starter action |
| Save succeeds for message | partial | no | Relative output filename only |
| Save succeeds for Rank | partial | no | Correct report, unrelated failed-prompt filename |
| Save path parent missing | no | no | Raw OS error; draft restored |
| Export modal | yes | yes | Enter Save / Esc Cancel; existing files preserved |
| Export succeeds | partial | no | Output filename; no inspect/open action |
| Export destination exists | no | no | Modal gone; File exists (os error 17) |
| Provider HTTP 401 | no | no | Status and fixture text; no credential repair/retry guidance |
| Cap blocks ordinary reply | yes, clipped | no | Raise environment cap or wait; no exact restart procedure |
| Cap rejects Debate admission | yes | no | Raise cap or wait; card says Rejected / Topic unavailable |
| Debate participant selection | yes | yes: Esc cancel | Main example names invalid; eligible list correct |
| Wrong participant count | yes | no | Pick exactly two of a/b/c |
| Debate preflight | yes | yes: N Cancel | Call/cost details and Y Confirm fit 80×24 |
| Cancelled Debate | no | no | Waiting round layout under Cancelled |
| Completed Debate | partial | intermittent tip/footer | Winner, scores, F7 and @judge follow-up |
| Completed Forecast | partial | intermittent tip/footer | Useful pooled report; phase remains explaining |
| Completed Survey | no local terminal action | intermittent tip/footer | Two persistent awaiting-ruling cards |
| Failed Rank from malformed fixture output | no | no | Insufficient comparisons, skipped members, invalid response |
| Completed Rank with corrected fixture | no local terminal action | no: stale error | Ranked report still headed COMPARING |
| Stopped Forecast | no | no | stopped: stopped; no rerun/edit affordance |
| /stop with no work | no | no | Nothing to stop; command draft remains |
| Search with matches | yes | yes: Esc | 1/16; Enter next, Up previous |
| Search with no matches | partial | yes: Esc | 0/0; does not explicitly suggest editing the query |
| F8 model panel | yes | yes: F8 | Esc fails to close and can stop work |
| F12 debug | partial | yes: Esc | Counters have no explanation |
| F5/F9 without applicable contest | no | normal footer varies | Silent no-op |
| F7 with no score card | partial | footer | Pauses follow despite nothing to expand; End restores live |
| Message action selection | yes | yes: Esc | Enter Quote and selected count |
| 80×24 room | partial | footer varies | Layout usable; guidance truncation and stale notices remain |
| 60×15 terminal | yes | yes: Ctrl+C | Required 80×24, resize guidance and preservation promise |
| Restored from 60×15 | yes | footer varies | Draft/history preserved; ordinary room returns |
| `squad -r` | partial | footer varies | Correct session restored; stale notices restored too |
| Unknown resume ID | partial | yes: returns | Recent session IDs printed; no explicit copyable resume command |
| Resume with no selected session | partial | yes: returns | SESSION_NOT_FOUND; recent-list wording unhelpful when empty |
| Unknown CLI option/subcommand | yes | yes: returns | Usage and --help, exit 2 |
| Quit from input (Ctrl+C) / transcript (q) | yes | yes: process exits | Both worked; q in input stays literal |

Not reached: genuine room-lock diagnostic in an interactive second process, corrupt database, full disk, permission-denied storage, generation-accounting timeout, catalog outage, all-provider failure during participant collection, or every mode-specific human-step/error branch. A noninteractive same-room probe produced `Terminal application failed.` before establishing the lock state; it is excluded as lock evidence. These need targeted fixture scenarios rather than invented findings.

## Representative text captures

### Help and first send

```text
┌Esc Close────────────────────────────────────────────────────┐
│Address a member with @nick, or use /stop, /clear, /set      │
│                                                             │
└─────────────────────────────────────────────────────────────┘

> hello
Add at least one recipient: @nick or @all.
```

### Survey completion versus visible waiting

```text
SQLite: kind=survey, active=0, state=COMPLETE
completeness: complete=true; missingAnswers/Votes/Revotes=[]

│judge · done
...
│▾ Judging · @judge · fixture/judge
│Survey · Why test software?
│@judge · awaiting ruling

│▾ Judging · @judge · fixture/judge
│Survey · Why test software?
│@judge · awaiting ruling
```

### Rank success, stale error, then misleading save name

```text
SQLite: kind=rank, active=0, state=COMPLETE, terminalReason=ranked

│CONTEST
│  COMPARING 9/9 judgments returned
│  RANK
│  Criterion: impact
│  Result: ranked
...
> Ask the squad…
PROVIDER_ERROR (HTTP 401): Fixture invalid key

/save -> Saved ux-error-1.md
file starts: # RANK / Criterion: impact / Result: ranked
```

The synthetic fixture chooses A in each blind pair; its resulting item order is not a judgment about the priority of the example features.

### Model panel Esc during a delayed Forecast

```text
Before: FORECAST / FRAME / framing
F8 -> Model details / Participant · ↑/↓ Choose · F8 Close
Esc -> model panel remains open
Underlying card: FORECAST / FORECAST / stopped: stopped
```

### Good narrow-terminal recovery

```text
Today $0.0014 / $200.00 · pending $0.0000 · remaining
$199.9986
Terminal too small: 60×15. Required: 80×24.
Resize to continue. Your draft and room activity are
preserved.
Ctrl+C: Exit
```

### Good cost gate, confusing cancelled result

```text
Preflight at 80×24:
a vs b
1 rounds · judge fixture/judge · opening false
4 calls · estimate $0.0001 · reserve $0.0003 · remaining ...
Y Confirm · N Cancel

After N:
Debate 1 · a vs b · Cancelled
Topic unavailable
── Round 1 / 1 · Closing ──
@a · waiting
@b · waiting
Round score: canceled
```

## Comparison with mature TUI conventions

These are documentation-backed comparisons, not a claim of running those applications side by side this round. Their binaries were absent from PATH.

| Convention | Reference | Squad in this round |
|---|---|---|
| Discoverable contextual bindings | Lazygit's [keybinding reference](https://github.com/jesseduffield/lazygit/blob/master/docs/keybindings/Keybindings_en.md) documents its panel controls and options/help behavior | Rotating hints and slash suggestions exist, but no complete context-help surface |
| Active-view help and reversible navigation | [K9s commands](https://k9scli.io/topics/commands/) documents `?` for active keyboard help, Esc to leave view/command/filter, and explicit quit commands | Search/export/debug dismiss; model details does not, and Esc can stop work |
| Searchable command discovery and mode-aware navigation | [Helix keymap](https://docs.helix-editor.com/keymap.html) documents the Space-? command palette and return to normal mode with Escape | Slash completion covers commands; F-key/message actions have no unified palette or persistent focus label |
| Predictable status and terminal-state recovery | Review bar: errors explain repair; terminal cards offer next actions | Stale errors, false waiting, raw OS messages, and actionless terminal cards break this contract |
| Empty states and onboarding | Review bar: always show a next action and exit | Logo/placeholder rely on a rotating tip; first plain message is rejected |

Squad should preserve literal q and ? in text entry. The mature convention to adopt is explicit focus and a universally available help/dismissal path, not blindly copying another application's modal keymap.

## Tools needed for the next round

No paid-provider access is required. The existing base-URL override made this round's manual offline driving possible. The highest-value missing tool is a maintained launchable fixture, not a real API key. Commands below are proposals, not installations performed by this review.

| Tool / access | Install or provision command | What it enables / what was not verified this round |
|---|---|---|
| Maintained OpenRouter fixture executable with named scenarios | No installable runner exists in the inspected test support. Add a repository-owned example using existing Wiremock helpers, then expose `cargo run -p squad-cli --example mock_openrouter -- --scenario <name>` as its documented command. This command is a proposed interface, not runnable today. | Reproducible successful fixtures for all 18 modes; slow catalog, 401/429/5xx, malformed schema, partial stream, accounting timeout and human steps. This round used temporary Python fixtures and successfully completed only four modes. |
| Asciinema | `sudo apt-get install -y asciinema` | Timestamped shareable PTY recordings. Text captures do not establish key-to-frame latency or how long stale transitional states remain visible. |
| Xterm on dev2's authorized desktop | `sudo apt-get install -y xterm` | Visual inspection on DISPLAY=:1 of colors, focus/cursor, selection and resize behavior outside tmux. This round verified terminal text layout, not emulator-specific visual fidelity. |
| Lazygit, K9s, Helix for side-by-side comparison | On a review Mac with Homebrew: `brew install lazygit k9s helix` | Direct comparison of help, palette and Esc/focus interactions. This round consulted official docs only; K9s also needs an authorized disposable kubeconfig to compare populated resource views. |
| Orca, speech output, and an accessible terminal | `sudo apt-get install -y orca speech-dispatcher espeak-ng gnome-terminal` | Accessibility review with a human screen-reader tester on the desktop. This round did not establish useful reading order, announcement of streaming changes, or keyboard-only recovery with speech. |
| macOS terminal access, with permission to run the fixture binary | On the review Mac: `brew install --cask kitty` (or use the owner's existing terminal) | Kitty keyboard protocol, Option/Alt/newline, function-key delivery and remote terminal differences. Linux tmux evidence cannot verify those paths. |
| Existing VHS and FFmpeg, plus the maintained fixture above | Already present: VHS v0.10.0 and `/usr/bin/ffmpeg`; no installation needed. Run a fixture-backed tape with `vhs <review.tape>` once supplied. | Repeatable motion/effects captures with real CLI sessions. VHS was not used this round; effects were off and animation quality remains unverified. |

Do not install every optional terminal simply to complete the review. A maintained fixture, one recorded Linux terminal run, and one macOS terminal pass would close the largest evidence gaps first.

## Top 10 fixes to raise the score by one point

1. Reconcile completed mode cards and internal judge work with authoritative terminal state; remove false awaiting-ruling/phase displays. (Finding 1)
2. Make Esc dismiss F8 and every other overlay before touching the running contest; consistently confirm stop. (Finding 2)
3. Build F1 / transcript-? / `/help` context help with all current keys, commands, mode explanations and live-roster examples. (Finding 3)
4. Give errors a lifecycle: contextual transcript records, dismissible current banners, and no stale error after success, clear, changed configuration or resume. (Finding 4)
5. Keep Help/Quit visible; move long errors into wrapping recovery panels with suggestions and examples. (Finding 5)
6. Replace the logo-only first-run state and ambiguous placeholder with a persistent @all starter, model/mode discovery, and actual missing-key setup instructions. (Finding 6)
7. Give stopped/failed/cancelled modes clear terminal copy and supported rerun/edit/inspect/export actions; remove waiting rows from cancelled preflights. (Finding 7)
8. Retain export path editing on collision/failure and offer a usable alternate filename with the full destination shown. (Finding 8)
9. Generate participant-pick examples from the current eligible roster. (Finding 9)
10. Make `/set` a complete current-value/range/source table, with clear old-to-new acknowledgements and one shared variable inventory. (Finding 10)

A one-point increase should require re-running these journeys through the real fixture-backed TUI at 80×24, with help available from every reached state, no false waiting after completion, and a visible next action plus exit at each error. More animation or more contest modes alone would not address the score.
