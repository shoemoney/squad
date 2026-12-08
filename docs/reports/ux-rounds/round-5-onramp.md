# Squad UX review: round 5

Round 5 has two tracks. The first is the Squad terminal app: fixes for the findings from the round 5 reviews, a polish pass, and a speed pass. The second is the first-run "on-ramp" review, which ran four scored rounds between 2026-11-30 and 2026-12-01 and set the bar for v0.7.0. This summary records what the sources say. It does not add a new score.

**Headline:** the on-ramp went from a mean of medians of 6.5 in round 1 to 8.4 in round 4. Every round-5 TUI finding that was reproduced has a recorded fix with a regression test. Input latency fell sharply in the speed pass. Two speed goals were not met, and several items remain open (see below).

## Sources

| Piece | Where | What it covers |
|---|---|---|
| Round 5 fixes | [round-5-fixes.md](round-5-fixes.md) | Fifteen reproduced findings, fixed on `ux/r5-findings`; validation and gate records |
| Fix evidence | [round-5-fixes-evidence](round-5-fixes-evidence/) | Before and after terminal captures, action logs, validation text, gate attempt |
| Polish pass | [round-5-polish](round-5-polish/) | 22 before and 25 after 80x24 and 140x42 PNG captures, plus timing logs. No written report in the folder. |
| Speed pass | [round-5-speed/report.md](round-5-speed/report.md), [summary.json](round-5-speed/summary.json) | Typing, paging, search, startup, resume and idle measurements, before and after |
| On-ramp ledger | `docs/notes/cook/onramp/ledger.md` (untracked notes in the main checkout, so not linked) | Round by round scores, gaps, fix branches, measured numbers, decisions |
| On-ramp reviewer files | `docs/notes/cook/onramp/round-1-codex.json`, `round-1-kimi.json`, `round-2-kimi.json`, `round-3-kimi.json`, `round-4-kimi.json`, `round-4-sonnet.json` (untracked notes); `docs/reports/onramp-review/round-2-codex.json`, `round-3-codex.json`, `round-4-codex.json` on branches `review/onramp-r2-codex`, `review/onramp-r3-codex`, `review/onramp-r4-codex` | Per-criterion scores, overall scores, findings and methods |

Earlier rounds: [round 1](round-1.md), [round 2](round-2.md), [round 3](round-3.md), [round 4](round-4.md).

The four area reviews that feed round-5-fixes.md (find, recover, look, journey) are on the remote branches `docs/ux-round-5-find`, `docs/ux-round-5-recover`, `docs/ux-round-5-look` and `docs/ux-round-5-journey`. They were not among the sources for this summary.

## Part 1: On-ramp scored rounds

### Commits reviewed

| Round | Date | Integration head | Evidence commit | Captures | Reviewers |
|---|---|---|---|---|---|
| 1 | 2026-11-30 | `integration/v0.7.0-rc2` 280a7802 | c02d0e95 | 118 | Codex, Kimi |
| 2 | 2026-11-30 | `integration/v0.7.0-rc2` f3b62793 | 6fb9f7d2 (per reviewer file) | 130 | Codex, Kimi |
| 3 | 2026-12-01 | `integration/v0.7.0-rc3` 3e1259db | b0fc38e2 | 140 | Codex, Kimi |
| 4 | 2026-12-01 | `integration/v0.7.0-rc3` 732358bd | ea5b161b (per reviewer file) | 312 | Codex, Kimi, Sonnet |

The ledger and the reviewer files name slightly different commits for rounds 2 and 4. Both are recorded here as the sources give them.

### Scores per criterion per reviewer

Scale: integers from each reviewer. Medians of two reviewers can end in .5. Round 4 has three reviewers, so its medians are whole numbers.

**Round 1** (median of two)

| Criterion | Codex | Kimi | Median |
|---|---:|---:|---:|
| No walls | 7 | 7 | 7 |
| Plain words | 6 | 7 | 6.5 |
| Honesty | 5 | 7 | 6 |
| Layout and polish | 6 | 5 | 5.5 |
| Picker | 7 | 8 | 7.5 |

Overall as recorded in the reviewer files: Codex 6.2, Kimi 7. Floor 5.5, mean of medians 6.5.

**Round 2** (median of two)

| Criterion | Codex | Kimi | Median |
|---|---:|---:|---:|
| No walls | 8 | 8 | 8 |
| Plain words | 8 | 8 | 8 |
| Honesty | 8 | 8 | 8 |
| Layout and polish | 8 | 7 | 7.5 |
| Picker | 8 | 9 | 8.5 |

Overall as recorded: Codex 8, Kimi 8. Floor 7.5, mean of medians 8.0.

**Round 3** (median of two)

| Criterion | Codex | Kimi | Median |
|---|---:|---:|---:|
| No walls | 8 | 8 | 8 |
| Plain words | 9 | 7 | 8 |
| Honesty | 10 | 9 | 9.5 |
| Layout and polish | 9 | 8 | 8.5 |
| Picker | 9 | 9 | 9 |

Overall as recorded: Codex 9.0, Kimi 8.2. Floor 8, mean of medians 8.6.

**Round 4** (median of three)

| Criterion | Codex | Kimi | Sonnet | Median |
|---|---:|---:|---:|---:|
| No walls | 10 | 9 | 7 | 9 |
| Plain words | 8 | 8 | 6 | 8 |
| Honesty | 9 | 10 | 7 | 9 |
| Layout and polish | 9 | 8 | 7 | 8 |
| Picker | 8 | 10 | 8 | 8 |

Overall as recorded: Codex 8.8, Kimi 9, Sonnet 7. Floor 8, mean of medians 8.4. The ledger also gives the two reviewers seated since round 1 (Codex and Kimi) as 9.5, 8, 9.5, 8.5 and 9, mean 8.9. Sonnet was new in round 4 and is about 1.5 points harsher across the board. The ledger keeps that seat rather than averaging it away.

### Top findings and the fix work named for each

Fix status below is what the ledger and the later rounds record. The sources do not confirm a merge for every branch.

| Round | Top gaps (from the ledger) | Fix work named in the ledger | What the next round recorded |
|---|---|---|---|
| 1 | All-models-fail screen offers Enter or Save with nothing selectable. Paid picker with paid members ticked opens a room that says FREE. Never says where the key was saved. "Not found; replace this model" with no path. Catalog fallback wording is internal. Catalog line says "0 new, 0 gone" on a first run. 80-column header cut mid-word. Mono theme is not monochrome (Kimi). | `ux/onramp-r1-fixes` (d5f2bf1b): one design and wording pass over wizard, scan, picker and failure screens | Round 2 scored higher. Round 2 still listed 80-column clipping of the paid charge warning. |
| 2 | 80-column clipping of the paid charge warning and the too-few-ticked hint. "9 not found OpenRouter has no model". Scan rows laid out differently from result rows. Raw model IDs as descriptions. Paid models pre-ticked after a paid scan. Two-model picker gives no warning. Real-run defects: 429 retried after 1 s, judge calls kept firing so a free debate ended "No verdict produced", tournament round-two entrants answered with acknowledgements, catalog line blamed the wrong source, free rooms showed paid-budget wording. | `ux/onramp-r2-fixes` (screens), `fix/v0.7.0-rate-limit-backoff`, `fix/v0.7.0-tournament-round-task`, `fix/v0.7.0-catalog-and-free-copy`, recheck `fix/v0.7.0-recheck` 53f4121c | Round 3 scored 8 / 8 / 9.5 / 8.5 / 9. The round 3 gap list does not repeat the clipping item. |
| 3 | Later-run all-failed screen names no models and offers only Retry and Quit (Kimi rates it "blocks"). One-model picker gives no warning. Paid-only picker says "Tick models first" with no reason. Catalog fallback still terse and says "shipped". Raw slug shown as judge. Three stacked status lines in the paid picker. Status and description collide in paid rows (mono). | `ux/onramp-r3-fixes` (8 items, including a sweep for labelled options and names instead of slugs), fix E (first-output timers, footer limits) | Round 4 reviewers both closed the all-failed blocker. The ledger calls it "closed and verified by both". |
| 4 | Generic "OpenRouter returned an error for this model" covering six models, and a bare "error" on scan rows (Codex, Sonnet). No price on paid rows (Codex, Sonnet). "Smartest free one" unsupported (Codex). Raw ID unlabelled in the picker detail (Kimi). Debate-refused "/models then Enter" wording (Kimi). Credits failure contradicts "free models cost nothing" (Sonnet). Deliberate quit prints nothing and exits 130 (Sonnet). Key location stated late, path wraps mid-word (Sonnet). Room jargon "W0 L0" and "quotes 0" (Sonnet). Mono title reverse-video equals the selected row (Sonnet). | `ux/onramp-r4-fixes` (12 items) with fix G, merged before the v0.7.0 tag. Ledger decision: no fifth scoring round before the tag. | The ledger states the decision. It does not record whether the merge and the v0.7.0 tag were completed. |

Plain words has sat at 8 for two rounds. The ledger names it as the target of the next pass.

### Measured numbers (on-ramp)

| Round | Measurement | Recorded value |
|---|---|---|
| 1 | Happy path | 3 actions with paste (24 keystrokes typed) |
| 1 | Cold start | +0.358 s median |
| 1 | Warm run | Zero ping requests |
| 2 | Gate | 2,516 passed, 0 failed |
| 2 | Harness | 130 of 130 |
| 2 | Cold start | +0.367 s |
| 2 | Real run, free models (`test/v0.7.0-real-free-run`) | Cold catalog and scan 4.851 s; warm +0.344 s; $0.00 spent |
| 3 | Gate | Green in parallel mode |
| 3 | Harness | 140 of 140 |
| 3 | Real paid tournament (run 03) | Completed; $6.43; 13 real plans; one forfeit (first-token timeout on a slow reasoning model) |
| 4 | Gate | 2,588 passed, 0 failed, measured before the pass-3 merge |
| 4 | Setup scripts | Clean; shellcheck clean |
| 4 | Evidence | 312 captures |

No separate round 4 cold-start or real-run cost figure is recorded in the ledger.

## Part 2: Squad TUI round 5 (fixes, polish, speed)

### Commits reviewed

- Fix pass: source candidate `a71341157e03e607f5e414b2144ac48af3bfea3a` (based on `integration/v0.6.0`), fixes on branch `ux/r5-findings`. The first complete gate ran on `df58ff1`. Commit `df58ff11` is titled "close round-five help, recovery, session and fixture gaps".
- Speed pass: baseline `a7134115`, optimized production source `32ec91a9`. Search change `66694ec`, scheduler change `34d4249`, measurement repairs `54c6ce88`, `fc7d645d`, `b14b27c7`, `21f552f3`. Frozen executables: before `81ddc1dbcf...` and after `ebad16a664...`, both built with `CARGO_BUILD_JOBS=8`, rustc 1.99.1, on dev2.
- Polish pass: no written report. Its change log and README notes are in `85d46ab4`; its after screenshots are in `70caa037`.

### Fix findings

All fifteen indexed findings were reproduced on the real `squad` binary with the offline fixture. Each one has a recorded change, a regression test, and before and after captures. The Crosscheck storage failure seen in the reviews did not reproduce on the base; the fix report says a new diagnostic would now keep its cause if it recurs.

| # | Finding | Recorded change and test | Evidence |
|---|---|---|---|
| 1 | Commands list did not show the promised export scopes | Lists every accepted scope; TUI `finding_1_commands_list_every_accepted_export_scope` | [before](round-5-fixes-evidence/before-commands-bottom.txt), [after](round-5-fixes-evidence/after-commands-scopes.txt) |
| 2 | Awaiting pick said work was progressing | Help says "Waiting for you"; teaches names and Enter; Debate and Grill test | [before](round-5-fixes-evidence/before-pick-help.txt), [after](round-5-fixes-evidence/after-pick-help.txt) |
| 3 | `/help` line mixed syntax and description | Now `/help [topic] · Open context help` | [before](round-5-fixes-evidence/before-commands.txt), [after](round-5-fixes-evidence/after-commands.txt) |
| 4 | Full disk: SQLite error with no repair advice | Plain cause, repair advice and store path; rollback and reopen tests; draft stays editable | [full](round-5-fixes-evidence/after-disk--full.txt), [help](round-5-fixes-evidence/after-disk--help.txt), [reopen](round-5-fixes-evidence/after-disk--restart.txt), [background failure](round-5-fixes-evidence/after-background-disk-full.txt) |
| 5 | F8 opened model details, not the room accounting explanation | Routes to `/help participants` budget terms | [before](round-5-fixes-evidence/before-accounting.txt), [after](round-5-fixes-evidence/after-accounting.txt) |
| 6 | Waiting on the provider showed no elapsed time or bounds | Elapsed time including queue time, first-token and idle limits, `/stop` on the first line | [before](round-5-fixes-evidence/before-network--down.txt), [after](round-5-fixes-evidence/after-network--down.txt) |
| 7 | Two Help entries; Diagnostics called "Debug" | One Help entry with F1 and ? aliases; Diagnostics named correctly | [before](round-5-fixes-evidence/before-palette.txt), [after](round-5-fixes-evidence/after-palette.txt) |
| 8 | Models, Diagnostics and Help closed differently | Esc or q leads the label; q closes Help except inside the filter | [models](round-5-fixes-evidence/after-models.txt), [diagnostics](round-5-fixes-evidence/after-diagnostics.txt) |
| 9 | Installer installed v0.5.0 while the checkout said v0.6.0 was out | README separates the development candidate from the installer's published release; test with a mocked published version | [before](round-5-fixes-evidence/before-install-80.txt), [after](round-5-fixes-evidence/after-install-80.txt) |
| 10 | Palette offered a mouse-only no-op as "runs" | Mouse gestures stay in help; unavailable entries are labelled | [before](round-5-fixes-evidence/before-mouse-action.txt), [after](round-5-fixes-evidence/after-session-palette.txt) |
| 11 | No way to list or switch sessions in a room | `/sessions`, completion and Ctrl+P open a picker; Enter switches; drafts kept per room | [before](round-5-fixes-evidence/before-sessions.txt), [picker](round-5-fixes-evidence/after-sessions-list.txt), [draft kept](round-5-fixes-evidence/after-switch-restored-draft.txt) |
| 12 | `squad help --help` exited 2 | Treated as help; exit 0 | [before](round-5-fixes-evidence/before-cli-help-80.txt), [after](round-5-fixes-evidence/after-cli-help-80.txt) |
| 13 | Fixture could not hold a stream before the finish | New `stream-barrier` scenario with explicit release; state survives SIGKILL and resume | [held token](round-5-fixes-evidence/after-first-token-barrier.txt), [resumed](round-5-fixes-evidence/after-first-token-resumed.txt) |
| 14 | PRD panicked, Tune errored, Readback example failed validation | Each shipped help example now runs in a seven-member room (18 tests) | [PRD](round-5-fixes-evidence/after-prd-help-example.txt), [Tune](round-5-fixes-evidence/after-tune-help-example.txt), [Readback](round-5-fixes-evidence/after-readback-help-example.txt) |
| 15 | `doctor --online` returned HTTP 404 for the fixture key | Fixture returns synthetic metadata (happy) or 401 (auth-401); PASS offline | [before](round-5-fixes-evidence/before-doctor-80.txt), [after](round-5-fixes-evidence/after-doctor-80.txt) |

Validation recorded in the sources:

- Full TUI preflight, before the final ordinary-presence regression: exit 0; 776 passed, 0 failed, 9 ignored.
- Initial complete gate on `df58ff1`: 2,294 passed, 35 failed, 11 ignored. Formatting and Clippy passed. Most failures were workflow deadlines. The report attributes them to heavy host load (load averages around 49 to 61 on a 32-CPU machine, with orphan processes from another checkout). It does not prove that cause. Record: [gate-attempt-1.txt](round-5-fixes-evidence/gate-attempt-1.txt).
- Final uninterrupted gate: the command and its exit code are described in the fix report, but the outcome is **not recorded** in the sources.

### Speed pass

Measurements are medians of per-run p99 values, in milliseconds, with the number of runs in brackets (n). "Quieter control" rows ran in a window with no Cargo process and load below 6. "Shared load" rows ran under host load, and the report says they cannot be attributed to the source change.

| Measure | 140x42 before, after | 80x24 before, after |
|---|---:|---:|
| Typing p99, quieter control | 20.787, 4.643 (n=5 each) | 20.713, 4.423 (n=5 each) |
| Typing p99, shared load | 21.175, 7.500 (n=5 each) | 34.319, 15.606 (n=5 each) |
| 12-stream synthetic key p99 (fixed 60 Hz driver) | 104.697, 18.465 | 137.801, 54.305 |
| 12-stream worst inclusive frame, worst run | 211.503, 120.549 | 343.806, 173.693 |
| 12-stream inclusive frame max, median of runs | 157.098, 43.698 | 193.246, 110.141 |
| Cold complete startup frame, quieter control | 34.674, 32.325 | 38.154, 33.435 |
| Cold complete startup frame, shared load | 128.617, 223.157 | 156.583, 43.184 |
| Resume 500 messages, quieter control | 111.438, 109.607 | 103.702, 103.772 |
| Resume 500 messages, history visible, happy provider | 369.788, 133.752 | 141.558, 133.467 |
| Real PgUp p99, 500 messages | 18.831, 4.394 | 18.561, 4.417 |
| Real PgDn p99, 500 messages | 18.753, 4.426 | 18.611, 4.357 |
| Real End p99, 500 messages | 19.024, 4.483 | 18.919, 4.412 |
| Real search p99, 500 messages | 18.686, 7.153 | 18.441, 7.489 |
| Component PgUp / PgDn / End p99 | 0.129 / 0.120 / 0.126 to 0.122 / 0.122 / 0.100 | 0.078 / 0.089 / 0.061 to 0.068 / 0.070 / 0.057 |
| Warm component search p99 (matching / absent) | 9.513 / 9.259 to 1.158 / 0.165 | 9.513 / 9.259 to 1.158 / 0.165 |

Idle, 30 seconds, full effects on:

| Viewport | CPU, % of one core (before, after) | Terminal bytes (before, after) |
|---|---|---|
| 140x42 | 0.23, 0.23 | 320, 480 |
| 80x24 | 0.17, 0.23 | 320, 480 |

What changed: pending terminal input now bypasses the previous-draw cap in `event_loop.rs`, and already-due deadlines return at once. Search reuses prepared source text instead of cloning documents on every edit. The report says the typing, paging and search gains come from these changes. The synthetic benchmark has its own clock and cannot show the scheduling gain.

Profiles recorded: real search spent 68.27% of self CPU in grapheme iteration before the change. A 500-message resize drag spent about 25.5% in two grapheme iterators. Teardown leaves an input reader spinning after TTY hangup (about 41% of samples in kernel return in `perf-leftover.txt`). That path is outside this pass. Reminder: profile percentages locate work; they are not wall-clock savings.

### Polish pass

No written summary exists in the source folder. [round-5-polish](round-5-polish/) holds 22 "before" and 25 "after" PNG captures at 80x24 and 140x42 (help, palette, room, preflight, failures, tournament, Survey and a 40x10 and 60x15 too-small screen), plus timing logs. The polish outcome is therefore **not recorded** as a finding list or score.

### Scores for the TUI

The eight-category UX rubric from round 4 was not re-scored in round 5. The fix report states: "No new independent 9/10 score is asserted."

## What is still open

**On-ramp**

- The round 4 gaps listed above (generic OpenRouter error, no price on paid rows, "smartest free one", debate-refused wording, credits contradiction, silent quit exit 130, late key location, room jargon, mono title) were the basis for `ux/onramp-r4-fixes`. The sources do not record that each one was closed. They were not re-scored.
- v0.7.0 tag and CI: the ledger sets the gate, CI and a clean recorded tournament run as conditions. Their outcome is not in the sources.
- Plain words, at 8 for two rounds.

**Squad TUI**

- Dark fallback contrast on a white terminal (journey review). Left to its own branch.
- Not qualified by this round: native special-key injection, macOS and Windows, physical keyboard parity, a blind-user study, real provider quality and accounting, and sustained release performance.
- Speed goals not met: no-repaint idle. `App::expire` (`app.rs:1075`) rotates tips every 8 seconds, and `fx/manager.rs:505` allows ambience wake-ups for 20 seconds after a cue. Synchronous full-history resize still exceeds 33 ms (`widgets/transcript.rs:292`, `CachedMessage::prepare` at line 104). A coordinated height-index design is needed.
- Teardown input reader spin after TTY hangup (`room_adapter.rs:256` to `273`, Crossterm 0.29 `mio.rs:96`). Documented; not changed.
- Crosscheck twelve-member "Storage operation failed" did not reproduce on the base.
- The final gate outcome and the final head of the fix branch are recorded only in the handback, which is not in the sources.

## Final score

Final score: no walls 9, plain words 8, honesty 9, layout and polish 8, picker 8 (round 4 medians). Lowest criterion: plain words, layout and polish, and picker, tied at 8.
