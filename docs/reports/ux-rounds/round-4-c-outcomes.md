# Round 4 package C — evidence-based lifecycle summaries

Implementation: `ux/r4-c-outcomes`, based on v0.5.0. Tested code head:
`69f98015f507d0966263b2464e518596189eeed6`. Integration with the other round-4
packages remains separate. All provider data and costs are synthetic.

## Changes and regression evidence

Pinned summaries now read accepted typed results, never rendered report text.
Rank requires a fitted order; equal leading scores name tied top choices. Trace
counts Supported entries in its verification ledger. Interrupted runs label
retained evidence Partial, including accepted interim
pools, verified ledgers, fitted tallies, differentials, decision matrices,
playbooks and saved-file receipts when no final report was emitted. Generic
absence wording says no **final** result, rather than denying interim evidence. Absent
result evidence is explicit, even when the lifecycle state says Complete. Debate without a verdict never names a winner.

Older result-card exports include the owning contest ID, and the terminal
cache key tracks whether a newer same-mode contest exists. A
[live cache regression](round-4-c-evidence/cache-before.log) failed before that
cache fix: it held an older card at the same width while a newer contest
arrived, exposing the stale bare export. The fix refreshes that card immediately
and still reuses unchanged cards. Real-app [before](round-4-c-evidence/cache-before-80.txt)
and [after, before any resize](round-4-c-evidence/cache-owner-80-before-resize.txt)
show the older Forecast card changing from bare `/export forecast` to its owning
ID, while the new stopped Forecast retains the bare command. This also reproduces the earlier 80-column
Forecast capture's stale command, which a resize happened to correct.

The latest contest of that mode retains `/export <mode>`. Worker B owns making bare exports executable.
Report presentation removes duplicate mode/topic headings and empty decorative
sections, rounds fitted Rank scores to two decimals (including normalizing
negative zero), avoids rendering Forecast pools and Decide matrices twice, and
uses only Debug's latest accepted differential when a final report is unavailable. Heading cleanup
uses the owning mode, preserves nested nonempty sections and literal mode names,
and never rounds quoted evidence from another mode. Export data and arithmetic
are unchanged.

[Original-code regression run](round-4-c-evidence/regressions-before.log): all
eight initial tests failed with assertion failures, exit 101. This includes
literal reproductions of `Top choice: Criterion: prioritize by user impact` and
`Supported claims: Retention`. [Additional presentation regression](round-4-c-evidence/presentation-before.log)
failed on a repeated Trace topic heading and negative-zero score before that fix.
[Final scoped checks](round-4-c-evidence/scoped.log) cover the sixteen new tests plus
existing composed, lifecycle and contest suites: 60 passed, zero failed. No
snapshots changed and no assertions were weakened.

Further regressions cover [interim results without reports](round-4-c-evidence/interim-before.log),
[report title/data preservation](round-4-c-evidence/titles-before.log),
[F7's 17-decimal fitted strengths](round-4-c-evidence/strength-before.log),
[superseded partial Debug differentials](round-4-c-evidence/debug-partial-before.log),
and [optional legacy kind metadata](round-4-c-evidence/legacy-before.log).
The interim test exercises eight typed projections in failed/stopped/cancelled
states, with both compact and expanded real composition. Registered artifact
types identify legacy results when optional kind metadata is absent; report
prose never identifies their mode. A full Decide report now renders its matrix
once, and fitted Rank strengths use compact decimals/scientific notation while
full exports retain exact values.

## Per-mode audit

The shared old fallback applied to **every terminal state**, including complete,
failed, stopped, cancelled, partial reports and Debate's complete-unjudged state.
The table describes source-audited behavior; only the literal Rank/Trace failures
and the acceptance flows below are claimed as real-app observations. `first
prose` means the old first-lowercase-line heuristic, not an accepted answer.
All eighteen modes are exercised without results in complete, failed, stopped
and cancelled states; Debate is also exercised unjudged. For non-Debate modes,
cancellation uses Stopped plus a cancellation reason, matching protocol storage.

| Mode | State audited | Bar before | Bar now from accepted evidence; absent evidence |
|---|---|---|---|
| Debate | All terminal; unjudged | Winner from accepted verdict, otherwise `Winner: first prose` (could be topic) | Accepted verdict winner; `No verdict produced` |
| Tournament | All terminal | Champion line or `Champion: first prose` | Accepted champion; `No champion selected` |
| Grill | All terminal/partial | `Revised plan: first prose` | Accepted plan text; `No final result produced` |
| Census | All terminal/partial | `Findings: first prose` | Typed gap/addition counts; `No final result produced` |
| Crosscheck | All terminal/partial | Coverage line or `Coverage: first prose` | Typed ledger case count; `No final result produced` |
| Survey | All terminal/partial | Claim-map line or `Claim map: first prose` | Typed consensus/contested counts; `No final result produced` |
| Probe | All terminal/partial | `Diagnostic brief: first prose` | Typed prediction-row count; `No final result produced` |
| Forge | All terminal/partial | Winner line or `Deliverable: first prose` | Typed deliverable owner; `No final result produced` |
| Tune | All terminal/partial | `Winning prompt: first prose` | Typed report winner; `No final result produced` |
| PRD | All terminal/partial | `Final spec: first prose` | Typed final-spec availability or saved-file receipt; `No final result produced` |
| Forecast | All terminal/partial | Pooled-probability line or `Pooled probability: first prose` | Typed final/interim pool to one decimal; `No final result produced` |
| Decide | All terminal/partial | Winner line or `Winner: first prose` | Typed report winner name/no unique winner, or interim ranked-option count; `No final result produced` |
| Negotiate | All terminal/partial | Opening line or `Opening: first prose` | Typed report/interim playbook opening; `No final result produced` |
| Blow It Up | All terminal/partial | `Surviving attack: first prose` | Typed surviving-finding count; `No final result produced` |
| Readback | All terminal/partial | Complete-with-open-items line or `Final reading: first prose` | Typed unresolved ledger count, otherwise final-spec availability; `No final result produced` |
| Debug | All terminal/partial | Next-test line or `Next test: first prose` | Typed next test, otherwise latest live/candidate-cause count; `No final result produced` |
| Trace | All terminal/partial | Observed `Supported claims: Retention` | Typed Supported/total report or interim ledger count; `No verified claim ledger produced` |
| Rank | All terminal/partial | Observed failed `Top choice: Criterion: prioritize by user impact` | Fitted report top choice/tie, or interim fitted-item count; `No ranking produced` |

For every row, an accepted result on a failed/stopped/cancelled run gets a
`Partial:` prefix. A no-result statement never receives a winning-answer label.
Private/case-audience and structurally undecodable artifacts cannot supply a
summary. Empty Trace “Quotes not found” headings never affect supported counts.

## Real-app acceptance

Real `scripts/offline-room.sh --run` sessions ran in private `tmux -L r4c`, with
NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG removed. No .env or real API key was
read. The CLI/example were built once before captures; providers use loopback.
[Actions](round-4-c-evidence/actions.jsonl) record literal inputs and keys.
Each capture set records normal/F7/F1 views at 80×24 and 140×42; `.txt` files are terminal cells and `.ansi` files retain styles.
[Geometry checks](round-4-c-evidence/geometry.tsv) cover all 60 capture surfaces.

| Check (both sizes) | Outcome and F1 | F7 | Evidence (80 / 140 columns) |
|---|---|---|---|
| Malformed Rank never says Top choice | PASS — `No ranking produced` | FAIL — app guard refuses details | [80](round-4-c-evidence/rank-malformed-80-normal.txt) / [140](round-4-c-evidence/rank-malformed-140-normal.txt) |
| Happy Rank names winner | PASS — `Top choice: Refresh icons` in the final fresh room | FAIL — same guard | [80](round-4-c-evidence/rank-happy-80-normal.txt) / [140](round-4-c-evidence/rank-happy-140-normal.txt) |
| Rank tie | PASS — regression names all three tied choices, with Partial on stop | Not a real-app fixture tie | `regressions-before.log`, `scoped.log` |
| Trace actual supported count | PASS — `Supported claims: 1 of 1`; empty negative headings absent | FAIL — same guard | [80](round-4-c-evidence/trace-happy-80-normal.txt) / [140](round-4-c-evidence/trace-happy-140-normal.txt) |
| Debug human test → answer → finish | PASS — prompt, `/answer O1 …`, next test `Check again` | FAIL — same guard | [prompt](round-4-c-evidence/debug-human-80-help.txt), [80](round-4-c-evidence/debug-complete-80-normal.txt) / [140](round-4-c-evidence/debug-complete-140-normal.txt) |
| Readback human review → `/continue` | PASS — three unresolved items retained; Complete with open items | FAIL — same guard | [prompt](round-4-c-evidence/readback-human-80-help.txt), [80](round-4-c-evidence/readback-complete-80-normal.txt) / [140](round-4-c-evidence/readback-complete-140-normal.txt) |
| Stopped Forecast | PASS — stopped after the first accepted pool; retains `Partial: Pooled probability: 44.7% (interim)` | FAIL — same guard | [80](round-4-c-evidence/forecast-stopped-80-normal.txt) / [140](round-4-c-evidence/forecast-stopped-140-normal.txt) |
| Cancelled Debate | PASS — `No verdict produced`, no winner; F1 latest result Cancelled | PASS — terminal card toggles without a fabricated result | [80](round-4-c-evidence/debate-cancelled-80-normal.txt) / [140](round-4-c-evidence/debate-cancelled-140-normal.txt) |
| Unjudged Debate | PASS — `Complete · unjudged · No verdict produced` | PASS — retains accepted turns and manual `/judge` action | [80](round-4-c-evidence/debate-unjudged-80-normal.txt) / [140](round-4-c-evidence/debate-unjudged-140-normal.txt) |

The stopped-Forecast acceptance now exercises a real interim result, rather
than stopping before any output. [Before stop](round-4-c-evidence/forecast-interim-before-stop-80-final.txt)
shows the accepted first pool; the final normal/F1/F7 sets retain exactly 44.7%
after stop. An [older-code capture](round-4-c-evidence/forecast-interim-old-summary-80.txt)
showed “No accepted result produced” after the same transition. This was a
separate report-only projection defect and is fixed on `69f9801`.

The final Rank/Trace capture set uses the rebuilt binary from code head
`b5d4471`: Rank shows two-decimal scores without negative zero, and Trace shows
Retention once. Rank's frozen randomized presentation changes which fixed
fixture A/B votes win between rooms: the first room selected Improve search;
the final room selected Refresh icons. The bar follows each actual fitted order.

The cancellation room used the happy fixture with its synthetic
SQUAD_DEBATE_CONFIRM_USD argument changed from 100 to 0 by a temporary PATH `env`
wrapper, then pressed N in the real admission dialog. This changes no repository
source and reads no external credentials. The unjudged run used the same room,
confirmed Y, and omitted `@judge`.

**F7 blocker outside territory:** `crates/squad-tui/src/app.rs:1599` only permits
Detail if Debate, Grill, Tournament, Probe, Survey or Decide exists. It rejects
Rank, Trace, Debug, Readback and Forecast-only rooms before calling
`Composed::toggle_verdict`. The captures include the refusal
“F7 expands scores and reports · complete a Debate, Probe, Survey or Decide
first”. The same source predicate also excludes standalone Census, Crosscheck,
Forge, Tune, PRD, Negotiate and Blow It Up rooms; those additional exclusions are
source-audited rather than separately exercised here. This remains for package B/integration. Typed expanded-report projections
are tested directly, but these rejected real-app attempts are not passed off as
successful expansion.

Other out-of-territory duplicate-title sites: `widgets/readback.rs:6` plus its
report append at line 75, `widgets/decide.rs:61`, and `widgets/tune.rs:37`/83 keep
phase/report titles in their own standalone widget paths. Readback's human view
visibly repeats READBACK under the composed card title. They do not contain the
removed first-prose-as-answer fallback and were not edited.

## Gate and scope

Full gate: **PASS, exit 0**, on code head `69f9801` in one uninterrupted
format → Clippy → workspace-test invocation. Raw Cargo summaries report **2,131
passed, zero failed, four ignored, 339 groups**. See the [full log](round-4-c-evidence/gate.log)
and [machine-readable totals](round-4-c-evidence/gate-totals.json). These are raw
summary totals, including nested subprocess summaries. The first invocation stopped in Clippy on `collapsible_if`,
before running workspace tests (exit 101). The nested condition was collapsed
without a behavior change. A second invocation was deliberately interrupted
(exit 130, no failing group summaries) after capture review exposed the cached
export-target issue; the failing regression and cache fix above followed.
The next invocation on `e318aa2` completed with exit 101: seven unchanged
`crosscheck_room` cases timed out at their existing line-132 deadline, with work
still queued/running (see [raw log](round-4-c-evidence/gate-crosscheck-timeouts.log)).
No core test, assertion or timeout was edited. The final invocation on
`69f9801`, with `RUST_TEST_THREADS=2` to reduce cross-test contention, uses this exact
command with the four presentation environment variables unset:

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast
```

Only owned source files and the named new test were edited. Files outside the
source/test territory are:

- `CHANGELOG.md` (explicitly required Unreleased bullets).
- `docs/reports/ux-rounds/round-4-c-outcomes.md` and `round-4-c-evidence/*` (this report, synthetic terminal cells/styles, action and test logs).
- `/data/wiki/index.md`, `/data/wiki/log.md`, and `/data/wiki/wiki/projects/squad-terminal-outcomes.md` (the required durable-knowledge update).
The shared wiki was updated, linted (235 pages, zero errors/warnings), committed
and pushed through `82e250e` with the typed-evidence and presentation lessons.

Not verified: live-provider behavior, native desktop rendering, restored real
rooms for every mode/state, real-app ties, all eighteen modes in every terminal
state via PTY, and F7 paths rejected by the outside-territory guard. Unit coverage
and source audit are explicitly distinguished from PTY observations above.


Cleanup: `cargo clean` exited 0 after verification and captures, removing 79,764
files / 146.6 GiB. The private r4c tmux sessions and fixture providers are closed.
See [cleanup output](round-4-c-evidence/clean.log). No build followed cleanup.
