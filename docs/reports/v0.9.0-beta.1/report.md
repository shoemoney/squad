# v0.9.0-beta.1 integration

Integration branch: `integration/v0.9.0-rc1`, based on stable `0fb2f5cb`.
This is a prerelease. Stable installation examples remain pinned to v0.8.0.

## Current candidate

All 31 requested source lanes are integrated, including the later round-nine Writer/Forge heads, gated R10 writers and flow, the free-roster recheck and completed round-ten review. Parent repairs preserve literal content and reader code, prioritize committed pause defaults over saved cards, and prefer Ernie as the default free judge without granting catalog proof. Stable installation pins and recording captions remain v0.8.0.

[Run 13 follow-up](run-13-integration.md) repairs rejected PRD preflights that could trap post-save navigation, bounds Patch recovery, identifies active replacements, and preserves complete saved prose with source-reference disclosures. Scoped validation is recorded there; its sweeps overlap and must not be added as a full-gate total. Existing assertions, property domains, seeds and deadlines remain. Presentation snapshots were reviewed before the earlier reader updates; no Run 13 snapshot was regenerated.

The [final round-ten reconciliation](round-10-integration.md) records all twelve findings and their offline assertions. The current combined workspace gate, installer checks and Linux/macOS CI are reported against their exact source at handoff. The older checkpoint [CI47047134171](https://github.com/shoemoney/squad/actions/runs/47047134171) passed all seven jobs on9d2c9d31 and does not validate this newer union. The independent round-ten score was7.7/10 onbaab6cb4, below the owner's9/10 acceptance requirement; no review score for these later repairs is claimed. The two Nancy live retry triggers were unexercised. Known substantial handoffs and native-capture limits remain in [the handoff list](remaining-shared-handoffs.md). No new live provider calls or spend were used for the integration repairs.

## Historical source provenance

| Lane | Integrated source | Verification |
|---|---|---|
| Round-seven UX review | `73ec28f3` | Documentation only; all 209 local report links resolve. |
| Chain E | `65054487` | 93 focused tests passed, including chaos PTY (11.85 s). |
| Review Kit v2 | `b98a5389` | An explicitly incomplete tooling checkpoint; native capture and scenario limits remain documented. |
| Keyboard contract | `94be241c` | 165 TUI and 38 PTY integration checks pass; worker gate receipt inspected. |
| Help everywhere | `b255eba4` | 78 help and 28 guided contracts pass after integration repairs; four physical setup/help contract checks pass. |
| Layout and hierarchy | `f711c297` | 211 focused TUI checks pass; all snapshot differences inspected. |
| README recordings | `ff3eead9` | Exact captions, all image paths/sizes, prefix scan and round-seven provenance checks pass. |

## Integration decisions

The report renderer retains stable's source-span styles and Chain E's separation
of semantic status rows. This preserves heading colours and eliminated/live row
boundaries together. Incoming result snapshots retain current-roster retry labels.

The keyboard merge retains both appended PTY and result-menu regression sets.
A focused check exposed selection restoration overriding Chain E after an
authoritative refusal. Back now restores a cost-dialog origin only when no
blocked action exists and the row is enabled. All 44 result-menu and 14
palette-safety checks pass with both intents retained. The failed first
run is preserved separately from the repair recheck.

No real provider calls, credential-file reads, main pushes, force pushes or tags
are part of this integration. All execution fixtures use synthetic local data.

The help merge retains keyboard dispatch, the shared setup HelpState, origin-aware
painting, telemetry and every appended contract. Theme close and palette F1
handoff tests now pass. The newly introduced draft-discard dialog has its own
help topic, safe-default/draft-preservation test and retained underlying reader.
Its two setup I/O errors have specific repairs. The reviewed inventory contains
737 source sites and 687 contracts. Initial integration failures and their
focused repairs remain in separate logs; no guard is ignored or removed.
Physical setup tests now explicitly close help, keep Esc safe, return from the
picker to retained key entry, then choose Quit setup. Exact input/selection,
no scan approval and no saved configuration assertions remain. All four
help/setup/scan PTY checks pass without changing deadlines.

Layout retains its recovery-first filtering, ellipses, wrapped selected details,
narrow roster and quiet background. Chain E's enabled-default selection runs
**after** filtering. Keyboard help/command hints and active-work stop labels
remain accurate. Regenerated snapshots differ only in those hints and the
retained current-roster Retry description; their full diff was inspected.
The latest affected suites pass 211 tests, with no failed or ignored tests.

## README recording swap

Hero and chain lead the Proof beat; guided-start and first-run accompany setup.
Themes, expert, failure and MCP have their own feature placements. Captions retain
the exact v0.8.0 offline-fixture provenance. Removed unused README clip references;
old media linked elsewhere remains. Historical evidence rounds and dry runs were
removed except **16 small round-six JSON baselines** required by the unchanged
round-seven verification assertions. That verifier passed after cleanup.
All 53 local README image references exist and are below 8 MB. The requested
recursive credential-prefix scan returns no matches; scanners construct the same
needle from hexadecimal bytes instead of embedding the scanned prefix literally.
No detection or provenance assertion was removed. Media Python syntax passes.

## Verification

The first Chain E integration batch passed 89 tests: debugging view 3,
result menus 42, result workflows 14, terminal states 30; zero failures.
The recovery property target passed both tests, including its 192 generated
configurations. Mocked setup, Homebrew updater and shellcheck exited zero.
The schema-driven single-seat test passed all 292 internal cases.
The chaos PTY passed (one test, 11.85 seconds). Review Kit v2 passed
10 Python tests and its feature-enabled privacy/structural-state test.
The interim exact workspace gate at `db5326ad` passed formatting, strict
all-target Clippy and tests: **2,948 raw passes, zero failures, 16 ignored**,
396 harness summaries. Evidence: [receipt](validation/interim-gate.json) and
[complete log](validation/interim-gate.log.gz). These totals include any
supervised child summaries and precede the final three UX lanes.
The real setup-doctor check also passed: missing-key setup exits zero,
and invalid data directories fail with both absent and synthetic keys.
The final six-lane release gate and branch CI are pending.

## Eight-item code/security review

| Item | Status | Change and evidence |
|---|---|---|
| 1 | **fixed** | Secret-screen help rejects paste with a notice; every help filter blocks key-shaped pasted/typed input. All-topic buffer and both physical setup-screen tests pass. |
| 2 | **fixed** | Only fresh eligible models are considered when available. Recently failed models remain an explicitly disclosed last resort; three selection/eligibility fixtures pass. |
| 3 | **fixed** | Esc-labelled recovery controls dispatch an Escape event. Guided recovery is dismissed with one press. |
| 4 | **fixed** | Empty recovery controls get safe fallback choices; the exit-index calculation saturates at zero. Empty-control navigation regression passes. |
| 5 | **fixed** | Tune validates saved run and job object shapes with checked access and returns a readable INVALID_REFERENCE error. Six corrupt shapes pass without a panic. |
| 6 | **fixed** | Result/recovery hints say cancel work / idle quit. An in-flight read-only quote cannot queue Stop, including after its late acknowledgement; safe draft confirmation remains. |
| 7 | **fixed** | Finding deduplication examines at most 8192 bytes per title/body and 32 sentence candidates. Oversized findings remain byte-identical; a 100000-sentence single-line regression passes. |
| 8 | **fixed** | The selected Retry/Rematch explanation and confirmation preview disclose a missing past member and use of the current room. Exact admitted material remains unchanged in the strengthened regression. |

The latest focused affected targets pass **192 distinct tests, zero failures**.
This includes 80 help, 14 context recovery, 28 dead-end, 15 palette safety,
45 result-menu, four fail-over, two finding projection, three physical PTY,
and one exact scenario inventory test. The single-seat test includes its
292 internal transaction cases. Formatting and strict workspace/all-target
Clippy pass. Initial failures and repaired reruns are retained separately.
All snapshot changes were read; only the updated interrupt contract changed.

An independent read-only entry-point review found two additional filter bypasses:
`/help` assigned its query directly, and pasted text was checked before control
characters were removed. Both now use the same exact sanitized candidate and
credential guard. The full 80-test help suite passes, including command-query,
split-paste, typed-prefix and control-character regressions. No other actionable
defect was found in items 2–8. The earlier checkpoint sweep was stopped for these
repairs and is not claimed complete.

The initial candidate sweep was interrupted for this review, rather than
claimed complete. It found a stale 47-scenario assertion (now exactly 50 with
all three recording scenarios required) and an opener-help phrase mismatch.
The concrete key-help wording preserves the opener test unchanged. The dev3
restart also interrupted an earlier run and removed `/tmp` logs; that run has
no claimed completed result. Live validation now stays in the dedicated cache.

## Round-eight release gate

The round-eight review of the earlier source is provisionally **6.2/10** and
explicitly incomplete. A built-app guided-help routing defect remains assigned
to `fix/v0.9.0-r8-help`; the other pending lanes are
`fix/v0.9.0-r8-layout`, `tools/review-kit-v3` and docs `docs/ux-round-8`.
They are not merged in this checkpoint. A complete design-review score and
owner confirmation are still required before calling this beta ready.

## Remaining work

Run the post-review checkpoint workspace/shell gate and one Linux/macOS CI pass.
Then merge the round-eight lanes with focused checks, run the final gate and CI,
and await the complete design review. Save evidence, update the wiki and remove
`/data/cache/targets/rc09` only after all validation is finished.

unverified

## Checkpoint gate repair

The complete post-review sweep on `c82c3b4a` passed formatting and strict Clippy
but finished with 3,036 raw passes, one failure and 16 ignored across 397 harness
summaries. The sole failure was the command-palette snapshot: the added
`quit-confirm` topic increases the inventory from 174 to 175. The full snapshot
diff was inspected; only that visible count was updated. The affected palette
target then passed all 22 tests. No assertion or test was removed. Initial
evidence is retained in `validation/checkpoint-initial-gate.*`; a fresh exact
checkpoint gate and CI still follow. Mocked setup, tap updater and ShellCheck
checks each exited zero on the checkpoint.

Real setup-doctor also exited zero after the snapshot repair: missing-key setup
completes with explicit next steps, while obstructed data directories fail with
both absent and synthetic credentials. No network catalog check was run.

## Post-review checkpoint results

The fresh exact sweep at `6f6cf0de` contains all 397 expected harness summaries:
**3,037 raw passes, zero failures, 16 ignored**, including Enter-only chaos,
keyboard, help, dead-end, palette safety and the repaired palette snapshot.
Formatting and strict all-target Clippy passed. However, the outer command
session ended with status 143 and no final exit receipt, despite the complete
final doc-test summaries. This is not recorded as aggregate command exit zero.
A separate fmt + Clippy + workspace documentation-test command then exited zero.
See [receipt](validation/checkpoint-gate.json) and the complete compressed logs.
Standalone Linux/macOS CI will independently check the checkpoint before the
next integration wave. No source change occurred during either sweep.

## Round-eight documentation merge

Merged `docs/ux-round-8` at `e21df8e0` via `5ca95433` while checkpoint CI tests
the unchanged code at `5c72e83c`. All 624 added files are under docs; all 67
local Markdown targets in the review resolve. The review is provisional and
incomplete, with a 6.2/10 score; native capture and unexecuted matrix limits
remain explicit. It is not a beta-readiness sign-off. Twelve incoming code/data
lanes remain.

## Modes A integration

Merged `e73dfa40` via `b18db428` using the owner's quiet-report readiness
fallback: the exact report head was observed unchanged from 18:49:47 through
19:10:02 UTC. Its worker full-gate status is still pending, not claimed green.
Focused integration checks pass: 26 Decide/Negotiate export/workflow tests,
three prose-fixture tests and ten review-kit utility tests, zero failures.
The changed Rust mock-provider example compiles. Shared handoff defects remain
tracked for integration repairs; mode-owned fixes are retained. Checkpoint CI
continues independently on the prior fixed code at `5c72e83c`.

## Modes B integration

Merged `33244796` via `5ae13632`, under the same observed quiet-report window
18:49:47–19:10:02 UTC. Both CHANGELOG lists are retained. The source worker
full-gate receipt remains pending; its newer `a45ccaae` follow-up is queued.
Integration checks pass **42 distinct tests**: 26 core export/workflow, eight
TUI view, three mode-widget unit, four Python journey and one exact parser
validation-table regression. Repeated Nancy checks are not double counted.

The focused run exposed stale snapshots and a prose regression. Census keeps
already-readable status capitalization, hides estimator provenance only while
collapsed, and explicitly asserts complete provenance while expanded. Nancy
uses readable finding names; both terminal-size snapshot diffs were inspected.
Unsupported `/quit` hints are replaced with the idle Ctrl+C contract in widget,
export and parser guidance. Action, row-width and exit-hint assertions remain;
semantic hint checks normalize whitespace across wrapped rows. No test was
removed, ignored or given a longer deadline. Failed runs remain in validation.
A parser check accidentally started before the core test process finished; it
was interrupted130, then rerun serially with exit0. No failed run is called green.

## Round-eight help integration

Merged gated source `806a3e8f` via `2b8adec8`. Keep both complete help/security
test sets, every named fixture exactly once, and both secret-screen paste
guards. The two new live-help shutdown paths assert exit0. The incoming
observer reports the displayed topic; its worker evidence distinguishes that
observer defect from the topic text already visible on screen.

**132 distinct integration checks pass, zero failures after repair**: 82 help,
28 dead-end, 15 palette safety, three live-help PTY, two secret-paste PTY,
one exact fixture inventory and one structural telemetry privacy check. The
initial dead-end failure expected unsupported `/quit`; it now requires the
actual idle Ctrl+C hint and rejects `/quit`, in all three Nancy end states.
No action/exit assertion or deadline was removed. Checkpoint CI46944325374
continues on its fixed earlier head while this four-merge batch gets its own
full gate. Modes A/B newer remote follow-ups remain queued.

## First-batch gate and targeted repairs

The exact gate on `50c5508d` finished **exit101** with formatting/Clippy passing,
399 harness summaries, **3053 raw passes, four failures, 16 ignored**. The driver
recorded its aggregate exit explicitly. Failures: `golden_rank`,
`failed_rank_report_explains_insufficient_comparisons`,
`terminal_rank_keeps_report_without_comparison_phase`, and
`transcript_findings_omit_descriptions_that_only_repeat_their_title`.
See [receipt](validation/batch1-initial-gate.json).

Targeted code repairs at `31f4ea1e` adopt the corresponding Modes B work
from `82200c1d` without claiming that still-pending whole branch head is merged.
Saved Rank keeps a focused evidence appendix rather than duplicating the full
report, discloses participation and retains `/export rank` for full context.
Readable Rank explanations keep their casing and accepted-comparison wording.
Nancy uses unique human finding ordinals in dispositions, so titles occur once.
The four original failing assertions remain unchanged. Both affected Nancy
snapshot diffs were inspected; only finding labels and resulting wrap/scroll
changed. **82 distinct focused passes, zero failures** verify repairs (21 saved
artifacts, 40 terminal/layout, 18 core and three Nancy view tests).

First-batch mocked setup, tap updater and ShellCheck each exit0. A fresh full
gate, real setup-doctor and batch CI remain pending. Checkpoint CI46944325374
has macOS Rust and all setup/shell jobs green; Linux Rust is still running.

Real setup-doctor on repaired code `e063b8aa` exits0. Missing-key setup
completes with labelled next steps; both obstructed-data cases fail correctly.
No catalog network check was run. First-batch shell/install checks are all green.

## Checkpoint CI and final Modes A follow-up

[Checkpoint CI46944325374](https://github.com/shoemoney/squad/actions/runs/46944325374)
on `5c72e83c` is **success on all seven jobs**. Linux Nextest: **3035 passed,
zero failed, 16 default skipped**; macOS: **3033 passed, zero failed, 14 default
skipped**. Formatting, strict Clippy, documentation tests, both setup jobs,
both containers and ShellCheck are green. Full logs and job metadata are retained
in validation. This independent result verifies the eight-review checkpoint;
it does not cover the newer mode/help integrations.

Final Modes A source `c12b5be5` merged via `c3fc8fe5`. Its worker full gate
reported3039 passes and one shared palette count failure (already repaired
here). All **57 focused checks pass**: seven Decide export/workflow, 28 guided
menu and 22 palette tests. The parent closes S11 by explicitly requiring the
Negotiate separator on its own line; existing Ctrl+J newline controls remain.
An initial nonexistent target `guided` ran no tests; the proper `guided_menus`
rerun passes. No zero-test or failed invocation is counted as verification.

## Accessibility and scripting integration

Gated source `4dbba0b6` merged via `374b75f8`; retain all appended live-help
and accessibility PTY contracts and unconditional review-state export. Parent
repairs at `24eb7f92` fix three reviewed issues: unsupported UI JSON is
rejected before a plain-mode handoff, successful quiet handoffs emit no prose,
and completed typed results retain partial-result exit1 while forfeits alone
remain provider failures. Unwritable custom PRD destinations return storage
exit4 and identify the retained complete PRD. Real fixture tests read that PRD
and verify its requirements, error envelope and unchanged destination.

**102 distinct integration tests pass**: 12 accessibility CLI, 22 send,
23 capability/effect/theme and all 45 physical PTYs, including private paste,
live help, startup/active cancellation, ASCII, dumb-terminal refusal and terminal
restoration. Strict CLI all-target Clippy passes. The first new typed fixture
missed a required identity field; the repaired fixture passes all22 send cases.
No pre-existing assertion or deadline was weakened.

**Larger open handoff:** interactive plain-menu/controller wiring remains
unimplemented. Detection, linear renderer and headless alternatives work and
are tested; this is not claimed as a complete interactive plain interface.
[Repaired-batch CI](https://github.com/shoemoney/squad/actions/runs/46960232882)
runs separately on `c73fe3dc` and does not yet cover this accessibility union.

## Text-safety integration

Source c73d0b06 merged4524d89d, with the isolated repair cherry-picked9f4a0e38
and parent reconciliation011a8eb0. The historical wrapping oracle remains
unchanged. The independent safety oracle retains generated domains, saved
regression seeds, row counts, buffer comparisons, styles and resize sequences.
Cross-span escapes/CRLF are sanitized with style provenance; editor metadata
matches displayed ellipses; grouped/expert menus share grapheme-safe columns.
Bare-CR pasted sections remain separated through guided admission. Help refuses
credential prefixes even with invisible separators, without rewriting ordinary
Unicode search strings.

Parent validation:226 distinct passes, zero failures, four existing ignored
manual benchmarks; strict TUI all-target Clippy exits0. NO_COLOR waits for both
committed work completion and the consumed idle footer; the coloured control
also asserts successful exit and terminal restoration. Initial failures and
final logs are retained in validation/text-safety-integration.json and its
compressed logs. README references resolve, remain below8MB and the recording
prefix scan finds no matches. This is focused verification, not the final gate.

## Completed Modes B follow-up

Source d3dc39c0 merged b7fbfada after owner readiness confirmation. All94 focused checks pass:24 core,45 TUI,21 saved-artifact goldens and4 Python. Recognized Census missing-work codes use readable labels; other report text remains literal for search. Survey distinguishes roster size from accepted participation. Integration idle Ctrl+C hints and expanded provenance assertions remain. Snapshot diffs were read; no existing assertion was weakened. An initial target-name mistake ran no TUI tests and is excluded. Worker full-gate completion is not claimed.

## Second checkpoint CI

[CI46960232882](https://github.com/shoemoney/squad/actions/runs/46960232882) is
successful on all seven jobs at c73fe3dc. Linux Nextest:3055 passed,0 failed,
16 default skipped; macOS:3053 passed,0 failed,14 skipped. Setup, containers,
formatting, strict Clippy, documentation and ShellCheck are green. It precedes
accessibility, text, review-kit and newer shared repairs. Complete logs/metadata
are retained in validation/batch1-ci.*; it is not the final release-union CI.

## Review-kit v3 and shared handoffs

Merged ca6ac50c through bb60f892. Parent repairs require a nonzero post-init
fault receipt, make fixture/Run construction exception-safe, retain all required
fixture names plus uniqueness, and unify setup telemetry without losing help
metadata or problem flags. The synthetic fault remains confined to review builds.
All18 Python checks pass; a real raster panic journey exits101 and passes every
terminal-restoration assertion. The worker178 native journeys and scoped gate
remain documented receipts, not parent-reproduced native/full-workspace results.

Latest parent checks:139 TUI tests,49 tests in the PTY harness, strict CLI/TUI
all-target Clippy, three fixture-example tests, inventory and privacy checks.
Additional unchanged TUI targets previously passed66 checks. Initial failures
remain logged, including a stale cancellation hint assertion and two shared
UI regressions. No test, seed or deadline was weakened. Full help audit now
matches738 source sites to688 approved contracts.

Shared fixes use Read-first defaults and truthful trails for eleven analytical
and investigation modes. Titles omit fence syntax while retaining inline code
content and raw submitted material. Empty Enter waits during provider work;
F7 remains the advertised saved-material action while work runs. Census shows
its human plan pause and exact continuation syntax. Rank cards reuse readable
reports; the regression now includes accepted comparisons, a fitted tally and
all ordered items. Long errors have a word-boundary preview and an explicit
scrollable full-error action, preserving recovery/exit controls, help and return
selection. Tune's delimiter hint and human-review cancellation wording match
actual dispatch. Larger shared reader/evidence, human-choice controls, typed
partial Nancy/Probe exports, Crosscheck typed selection, pasted-plan Grill and
interactive plain-controller handoffs remain outstanding.

## Chain F integration

Source e5c9192c merged e3a9932d. The worker's initial gate recorded3096 passes,
15 failures and16 ignored, followed by125 passing repair checks. It repaired
source while later targets ran; no immutable final-repair-head gate is claimed.
Parent rechecks pass128 core workflow/recovery/Nancy tests, three single-seat
failover audit tests,74 CLI library tests, fixture inventory,91 affected TUI
checks, three fixture-example tests and all50 PTY-harness cases after targeted
repair. Strict CLI/TUI all-target Clippy and formatting pass.

The paid chaos check exposed two integration issues. Its expected three seats
contradicted the explicit four-member fixture. The recovery UI also cut off its
forecast. Rows now reserve price cells and show the full selected description;
the test requires four entrants, selection and a visible forecast. A later
assertion then correctly caught paid chaos skipping reply failure: preferred
plan selection and associated reply-failure rules covered only the free
scenario. Both now cover free and paid cases, and existing fixture tests run
both domains. The complete Enter-only PRD run and all actual failure/replacement,
price, accounting, disclosure and terminal-restoration assertions pass without
weaker deadlines or assertions. Initial failures and final receipts are retained.
The full merged-union gate/CI and complete design score remain outstanding.

## Catalog and installation integration

Source e959f2f9 merged a2cf1a0d. The install matrix now exits nonzero after failed cases and cleanup; proposal discovery paginates open PRs so an older catalog branch cannot be missed. All12 Python checks and ShellCheck pass against the merged tooling, with two regression failures demonstrated against the original scripts. Every external operation is mocked. The worker seven install receipts cover stable v0.8.0 Linux, not beta or macOS; stable install pins and recording captions remain unchanged.

## Proven model data integration

Source03a1c305 merged24b4401a. Historical proof is preserved for missing IDs,
while only live endpoint IDs qualify for live free candidates. The shipped
three entrants and separate judge have complete recorded contracts; only two
providers qualify, and no third is claimed. Real-model receipts remain labelled
v0.8.0. Parent checks are entirely offline.

All202 focused test instances pass after targeted fixture repairs:13 Python,
14 catalog,5 proven-picker,74 CLI library,46 onramp and50 PTY-harness tests.
Strict agents/CLI/TUI all-target Clippy passes. The capacity test now explicitly
supplies13 visible synthetic models, retaining every12-seat/refusal/untick
assertion. The help test checks Super before moving to Ultra under the new
proven order; exact return frame, input, no-rescan/no-spend/no-save and exit
checks remain. Checked judge failure preserves Chain F's saved paid roster.
No provider call was made by the integrator. Full merged gate/CI remain pending.

## Second merged-batch checkpoint

The exact immutable sweep on a92a6685 passed formatting and strict workspace
Clippy, then finished all406 harness summaries with3138 raw passes, two failures
and16 existing ignores; aggregate exit101. Both failures were obsolete fixtures
in free_judge. The repaired target passes allthree tests. Actual shipped pairs
remain exhaustive; a separate seven-member fixture preserves every one of the
old21 pair verdicts, zero spend and distinct-judge assertions. The1/2/3/12-seat
and ticked/unticked/offline judge domains remain; fixtures now first reject
unproven candidates, then explicitly seed synthetic proof. No production guard,
timeout or test domain was relaxed. Fresh strict workspace all-target Clippy
passes. Setup, setup-doctor, Homebrew updater and ShellCheck each exit0.

This checkpoint retains the failed aggregate receipt separately from the passing
repairs. A new aggregate workspace exit0 is not claimed. Independent checkpoint
CI will run the repaired head; the final all-lane gate and CI remain required.

## Modes C integration

Source b9b17b5b merged75d50f28 cleanly. Its worker gate at9b0b2ad6 passed3121 tests, zero failures and16 existing ignores across406 targets. Parent checks pass283 cases:74 core workflows/exports,182 TUI contracts/views,24 saved-artifact goldens and3 Python utilities. Formatting and help audit pass. Parent already repairs the shared Read-first trail, Enter-Wait, Tune syntax and cancellation wording handoffs; larger reader/evidence, typed Probe export, Crosscheck selection and human-choice controller gaps remain. Worker execution receipts and gate are accurately separated from shared UI acceptance.

## Round-eight layout integration

Source b15d6e3c merged aa11e3ce. Parent checks pass227 TUI cases and52 physical PTY cases, including free and paid Enter-only chaos chains; four existing manual benchmarks remain ignored. Strict CLI/TUI all-target Clippy passes. Full error wrapping retains the local scrollable details action, and folded result actions reveal restored focus after returning from details or a cost dialog. Recovery retains both dispatch reset and shorter-plan confirmation, full selected descriptions and reserved forecast prices. No assertion or deadline was relaxed. Native capture receipts remain worker evidence; final aggregate gate/CI and complete design score remain outstanding.

## Engine hardening integration

Source3369aa7a merged25bb7f3a. All479 parent focused cases pass, including304 protocol hostile-input checks, checked ledger/store cases, malformed replay and Rank/Nancy workflows,86 help contracts, three single-seat fail-over cases and the paid Enter-only chaos chain. Formatting and strict workspace all-target Clippy pass. The audit matches740 source sites and690 contracts. Paid frozen input bounds and fixed Tune/peer-voter identities remain intact; conflicting Nancy text retains the integration's material/budget explanation with typed failures. An initial empty test filter is explicitly excluded from counts. This lane is hardening, with486 audit candidates still unclassified; exhaustive no-panic certification is not claimed.

## MCP conformance integration

Source b64a4c0c merged37fb8332. Parent validation passes169 focused instances:39 MCP tests,129 help/dead-end/palette cases and a strengthened transport/error-cleanup case covering allfive direct engines. Strict workspace all-target Clippy with review-state passes. Three review P2s are fixed: public Nancy report bytes and chained inputs omit its private cache locator; recovery arguments are bounded independently of material limits; tracked armed cleanup drains before room shutdown. The new regression exposed tournament-only ContestStop dispatch; scoped stop now handles allfive direct engines and cancels only target-contest work. The HTTP session test now uses the child's actual bound address. Initial two failures and a private-helper compile error remain in separate logs; no assertions or deadlines were relaxed. All integration checks use offline fixtures. Worker SDK/Inspector receipts remain separately scoped; Inspector one-shot cancellation, live OAuth/TLS and real billing are unverified.

## Final shared-handoff review

All21 requested lane heads are integrated, including final Modes B docs918531f8. A static all-lane review found one small definite defect: Crosscheck's input hint reversed the parser's plan/goal order. The hint is corrected and a new80/120-column rendered-to-admission regression passes with exact typed plan and goal assertions. The first final sweep on47242d12 was deliberately interrupted before this source edit (exit-2), and is not a gate pass; the exact command will run again on the repaired head. The queued extra contracts/doctor command was cancelled before starting. [Substantial remaining handoffs](remaining-shared-handoffs.md) are explicitly retained for the owner, including plain interactive wiring, typed evidence/results and human-choice controllers. A complete design score remains outstanding.

## Complete all-lane checkpoint at03885b3e

The exact required workspace command completed with aggregate exit0:3507 raw passes, zero failures and16 existing ignores across409 harness summaries. Formatting and strict workspace all-target Clippy pass. Required help coverage86, dead-end28 and palette safety15 all pass; both Enter-only chaos chains,15 keyboard-contract cases and36 help-contract cases pass. An additional52 review-state PTY tests and the real setup/doctor checks pass. Mocked setup, Homebrew updater and ShellCheck also exit0. Allseven package/lockfile versions are0.9.0-beta.1; all53 README local image references exist, none exceed8MB and the recording-prefix scan has no matches.

This is a completed checkpoint, not a final-head claim: no-panics advanced after the source freeze. Its new counter/path batch has scoped worker receipts; a separate decoder audit is still active. Checkpoint CI46987264054 on a82bbdb4 has macOS3137 Nextest passes and14 skips; Linux remains running as of23:43UTC. Final all-updates gate/CI and a complete design score remain outstanding.

## Late replay/counter/path integration

Source94503b6d merged62def2fb cleanly. Parent validation passes747 focused instances with zero failed tests: all workspace libraries,305 malformed-protocol cases, store replay/visibility/readers, core corrupted-data/Crosscheck/Nancy/Rank/tournament workflows, all39 MCP cases and the paid Enter-only chain. Strict workspace all-target review-state Clippy and formatting pass; help audit matches745 sites/693 contracts. An initial command stopped on a nonexistent standalone leases target after609 passes; lease units were already covered, and the corrected remaining command passes138 cases. No source/assertion/deadline changed for that command correction. MCP privacy/recovery/cleanup and paid/fixed-role safeguards remain intact. A further decoder batch remains to integrate; these are scoped receipts.

## Decoder and frozen-count integration

Source789d371f mergedba039be2. All506 parent focused cases pass, covering agent/CLI libraries, six protocol targets and Grill/Survey/Negotiate/Tune workflows; strict workspace all-target review-state Clippy and formatting pass. All13 Tune workflows pass with eight test-runner threads; deadlines, assertions and internal workflow concurrency are unchanged, with no timeout multiplier. Static review found no actionable new regression or weakened test domains. The expanded scanner explicitly retains2913 pending classifications; this is not exhaustive no-panic certification. A fresh aggregate gate and final Linux/macOS CI remain required on the updated union.

## Provider JSON bounds integration

Sourcea2b4c41c merged1e0c561f. All111 parent focused cases pass:32 agent units,66 core units and13 doctor cases, with strict workspace all-target review-state Clippy and formatting. The non-streaming body reader enforces16MiB before append and rejects malformed/non-object JSON. Eight runner threads and unchanged deadlines were used without a timeout multiplier. The newly started894d6693 aggregate was interrupted (exit-2) after this completed batch raced its freeze check; it is separately archived and not counted as passing. Final validation must cover the bounded transport reader.

## Transport union sweep and checkpoint CI

The exact frozen gate at409a17cc passes formatting and strict workspace Clippy, then completes409 harnesses with3528 raw passes, one failure and16 existing ignores (aggregate101). The only failure is MCP HTTP cancellation/disconnect observing a late provider request after durable work cancellation. A separate worker first-poll cancellation gap is confirmed; the repair will retain the existing no-new-call assertion and deadlines while adding execution settlement observation. The complete log is preserved before any source edit.

Checkpoint CI [46987264054](https://github.com/shoemoney/squad/actions/runs/46987264054), immutable sourcea82bbdb4, completed allseven jobs green: Linux3139 Nextest passes/16 skips and macOS3137/14, with doctests, formatting, Clippy and setup/shell jobs passing. This older checkpoint does not validate the later hardening or forthcoming cancellation repair. Final updated-source CI remains required.

## Saved counts and Unicode session prefix integration

Sourceaaf50c89 merged7cfc93c4. All192 parent focused cases pass, including30 tournament workflows, pricing/guard units, malformed stored rows, protocol units, Negotiate release tallies and seven CLI error paths. Formatting and strict workspace all-target review-state Clippy pass. Eight test-runner threads and unchanged deadlines were used without a timeout multiplier. The separately confirmed MCP cancellation failure still awaits its production repair and fresh full gate.

## Timestamp and diagnostic bounds integration

Source05747cf5 (code8b9886e7) merged0d1f0da4. Both CLI amount-diagnostic tests and the catalog timestamp boundary regression pass, with strict workspace all-target review-state Clippy and formatting. Valid display rounding remains; unrepresentable saved dates and amounts fail explicitly. The broader audit now reports1465 pending source classifications and remains explicitly incomplete. The MCP cancellation repair and final updated gate/CI are still outstanding.

## Cancellation dispatch and settlement repair

A deterministic regression fails against the unchanged worker ated5555c1: a grant cancelled while its Thinking acknowledgement is paused still reaches execution. The worker now revalidates durable Running status and attempt before polling an executor and prioritizes its immediate cancellation check. Store-unavailable errors and existing abandonment/accounting settlement remain intact. The new regression and every existing worker/integration test pass.

The HTTP cancellation fixture also now observes fresh terminal worker presence after the committed terminal contest boundary before capturing provider counts. Durable cancellation alone does not establish executor settlement, and disconnect can follow completion of one stage before cancelling its queued successor. All original database predicates, the8-second deadline,20ms polling, exact1700ms observation and no-new-call assertion remain. Initial query assumptions and their corrections are retained separately. All132 focused cases pass:41 worker/integration,39 MCP and52 PTY, including both Enter-only chains. Strict workspace all-target review-state Clippy and help audit pass. The full updated aggregate gate and final CI are still required.

## Preserve authorized retries during cancellation polling

The source0ca28531 checkpoint exposed an error in the new periodic guard: executors legitimately advance durable attempt numbers during internal retries while retaining their worker lease. The known-bad sweep was interrupted before editing source (1424 passes, three failures, two existing ignores; exit-2), and is not counted as a completed gate. A virtual-time regression reproduces the mistaken cancellation before the correction. Exact attempt matching now applies only before initial execution; periodic polling again checks durable running status. Both deterministic regressions pass, preserving initial-cancellation safety and legitimate retries. All109 focused cases pass:42 worker/integration,28 complete accounting/Nancy cases and39 MCP cases, with strict workspace all-target review-state Clippy. All three prior failures pass under their unchanged deadlines/assertions. An initial nonexistent test-target selection was corrected without changing source or tests.

Round-nine baseline is7.2/10 and the owner requires9 before tagging. Round-nine reader, writers, theme/plain and flow lanes remain pending gated handoffs. Chain G is additionally required in the final commit and must merge after round-nine flow; its real-model paid-PRD loop is a beta blocker. Current passing offline paid-chain fixtures do not substitute for that pending fix.


## Retry-safe checkpoint at78f03e93

The exact required workspace gate completed with exit0:3538 raw passes, zero failures and16 existing ignores across409 harness summaries. Formatting and strict all-target workspace Clippy pass. Help coverage86, dead-end28, palette safety15 and both free/paid Enter-only chaos chains pass. Eight test-runner threads and unchanged deadlines were used without a timeout multiplier. Mocked setup, Homebrew and ShellCheck checks also pass. Real setup/doctor also exits0, including missing-key guidance and expected unwritable-path failures.

Checkpoint [CI47010168999](https://github.com/shoemoney/squad/actions/runs/47010168999) was dispatched on immutable source78f03e93 for Linux and macOS. This checkpoint precedes the four round-nine fixes and dependent Chain G; it is not final beta validation. Round-nine remains7.2/10 against the required9, and the reported real-model paid PRD loop remains a beta blocker until Chain G is integrated and validated.


## Round-nine reader integration

The final reader handoff9a7023b4 includes an explicit exit0 workspace-gate receipt and16 audited native capture cases. Merge5a6ee4ef is clean. Parent regression checks reproduce three integration defects: overwide Unicode list continuations, lost Markdown/table source styles, and concatenated HTML table cells. Repairs preserve styled cells, bound continuation indentation and retain cell/row separators. A further mixed-style regression reproduces loss within one parser text event; source-span boundaries now survive that parsing step. An initial optional-style slicing error in the repair was caught and corrected before publication.

Repair83cf9da passes258 focused cases:206 TUI and52 review-state PTYs, including both Enter-only chaos chains; formatting and strict workspace all-target review-state Clippy pass. Existing assertions, property domains, seeds and both wrapping oracles remain unchanged. Snapshot diffs were read; the parent did not regenerate them. Earlier failed probes and the final passing sweep are archived separately. This is a focused receipt; final validation still requires writers, theme/plain, flow and dependent Chain G, then the complete gate and Linux/macOS CI.


## Round-nine theme and plain integration

Source92debe6a includes an explicit final workspace-gate exit0 receipt. Mergece9317d6 preserves both changelog entries; no code conflict occurred. Parent validation passes145 focused cases with zero failures and four existing manual ignores, including palette/semantic contrast, legacy snapshots, hostile text surfaces, reader tests, onboarding and all52 review-state PTYs. Formatting and strict workspace all-target review-state Clippy pass. The decoded snapshot diff was inspected: colored Dark/Light acquire explicit pairs, while Mono and NO_COLOR values remain identical. No parent snapshot regeneration was needed.

Plain startup now states its menu limitation and offers bounded headless examples; `squad modes` works offline. Interactive plain menus remain a substantial documented handoff. Worker evidence verifies ANSI/text pairs; native Terminal profile/font rendering remains unverified because Screen Recording permission was unavailable. Checkpoint CI on78f03e93 has macOS green and Linux still running; it does not validate these later changes.


## Retry-safe checkpoint CI complete

[CI47010168999](https://github.com/shoemoney/squad/actions/runs/47010168999) completed allseven jobs green on immutable78f03e93. Linux Nextest passes3536 with16 skips; macOS passes3534 with14 skips. Documentation tests, formatting, Clippy and setup/shell/container jobs pass. The run metadata and both complete Rust-job logs are archived. This validates the checkpoint before reader/theme; writers, flow, Chain G and final updated-source gate/CI remain required.


## Round-nine flow integration

Owner-authorized Flowc48147c3 merges cleanly at58f564d3. A valid regression reproduces the advertised free context-repair roster retaining a fitting paid judge. Repair186574b makes that fallback free-only, including its judge. All402 focused cases pass with zero failures or ignores: CLI library/onramp/fixture matrix, TUI recovery/help/dead-end/palette and53 review-state PTYs, including the paid8192-token recovery chain. Formatting and strict workspace all-target review-state Clippy pass. Existing assertions and deadlines remain unchanged.

The earlier reader/theme union checkpoint was deliberately interrupted (exit-15) after formatting/Clippy and during compilation, to follow the owner's immediate final merge order; no test-pass claim is made for it. Chain G, Writers and the newer theme handoff follow, before the final complete gate and CI.


## Chain G integration and native PRD intent

Owner-gated5cf6fcbd (3575passes/0failures) merges cleanly after Flow atb96c2f8f. Two parent regressions reproduce lost inline human-review settings after pre-start refusal, and Edit replacing native material with generated follow-up prose. The repair retains typed inline settings with the source before admission, restores them during checked retry resolution, and keeps the native goal and starting point in Edit. Damaged retained values produce a recovery error. A started-setup assertion verifies human review and starting-point retention; existing human-step workflows also pass.

All273 focused cases pass with zero failures or ignores, including54 review-state PTYs and the free/paid/small-context recovery chains. Formatting and strict workspace all-target review-state Clippy pass. A bounded static review found no additional concrete defect. Existing assertions, route domains and deadlines remain. Writers and the newer theme documentation handoff follow before the final all-updates gate and CI.


## Round-nine saved writers integration

Writers4440adb0 merges cleanly atd6cf85de. Its final delta repairs typed partial Forecast export/save evidence, Nancy locator redaction ordering and fenced-code retention. Parent regressions reproduce remaining numeric/inline-identifier rewriting, escaped generic syntax/technical JSON and unbounded multiline Probe headings. The repair protects literal ranges using the same Markdown parser as the TUI, preserves decimal data and raw technical JSON, and uses bounded public Probe labels. Review also exposed mismatched delimiters, nonliteral detail HTML and inserted marker collisions; all three failures are reproduced and covered after correction. Existing short labels and snapshots remain unchanged.

All195 focused cases pass with zero failures or ignores, including39 MCP privacy/protocol tests,54 review-state PTYs and26 saved-artifact tests across the mode matrix. Formatting and strict workspace all-target review-state Clippy pass. No dependency version changes; squad-core reuses the workspace's existing pulldown-cmark0.13. Failed probes and all scoped sweeps are archived. The newer theme documentation handoff is the final requested merge before release-document updates and complete validation.


## Final theme evidence handoff

The newer theme24ed7dfd merges atd64e85d9. Its delta is documentation/capture data only; JSON records parse and all report-local targets resolve. No Rust, test or script changed, so its existing focused runtime receipt remains applicable. Final all-updates validation follows.
