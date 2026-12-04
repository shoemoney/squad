# Current qualification and required follow-ups — 2026-12-04

Main and release trunk remain `8db7fb8bb`, with all nine CI jobs green.
The combined gate on `7c16464e7` is still running. Three PTY failures are
established: two scan expectations include retired Flint (nine instead of the
eight eligible free physical IDs), and the paid 8K chaos fixture assigned its
malformed attack only to a now-absent entrant. The prepared correction
`acfaa65ab` preserves the exact scan-ID assertion, all attack/replacement/save
assertions and the original 45-second chain deadline. It moves this scenario's
malformed attack to participating Nano, leaving every other stage unchanged.
It also restores the inventory's stable Keep choice after its label became
“Keep (recommended)”; failing-before/passing-after evidence is retained.
The successor must pass a fresh exact gate and four scripts before trunk push.
Frozen successors are published on `wip/batch-next` without triggering CI.

Read-through reports are at `review/v1.0.0-readthroughs` (`0df4438af`), under
`docs/reports/v1.0.0-readthroughs/`. Their findings have assigned owners; this
integrator does not duplicate those fixes:

| Required input | Owner / scope | Final-candidate requirement |
|---|---|---|
| `fix/v1.0.0-price-ceiling-all-requests` | dev2; ping/alias ceilings and quota reset | Reconcile with the already merged probe ceiling repair; qualify all request paths. |
| `fix/v1.0.0-quota-resume-core` | dev3; six core pause/resume defects | **Required:** frozen paid bindings, ruling pause, retained answer, Crosscheck queue, question state and Debate/Grill quotes. Uses the shared Cargo lock between gates. |
| `fix/v1.0.0-tui-blind-c-r2` | wick; C2–C6 app/help/quote findings | **C2–C4 required:** visible discard, readable paid approval and read-only review acknowledgement. Preserve this branch's queued-work exit guard; also reconcile stale result/help ownership. |
| `fix/v1.0.0-cli-contract-reconcile` | reek; quota JSON/exit-7 docs and false-positive rows | Prove the real CLI contracts; no native-test substitution for supplied-binary evidence. |
| `fix/v1.0.0-catalog-refresh` follow-up | hueb; hidden IDs and daily audit | The first d7 refresh is merged; qualify the follow-up separately. |
| `fix/v1.0.0-free-prd-finalization` | dev4; failed stranger free PRD finalization | Repair the eight rejected outputs and repeat the real acceptance on the final candidate. |

These are required before the final candidate, even though the coordinator
authorizes pushing a green intermediate successor before the owners finish.
Saved-documents, r10b, flake-hunt, blind-review F6/wording, the Mac release
verifier and final docs remain in the next batches. Final docs merge last.
Interactive plain and Linux ARM64/musl remain outside 1.0. Never push main,
force-push, tag, call real providers or inspect credential files from this run.

## Previous qualification history

# Combined batch 19 and ready batch 20 qualification

Trunk and main are `8db7fb8bb`; CI 47285468960 completed with all nine jobs green.
Batch 19 corrected gate on `9a07f79b9` finished with one stale palette snapshot
(count 176 to 177). All four script checks passed. The snapshot diff was read;
only that action count changed. That head is not published because the native
quota pause retained queued work and the old interrupt guard would cancel it.

The successor combines catalog refresh `d7fd59235`, blind-review fixes
`50a9a00e5`, quota/setup journeys `6909d6a1d`, and committed-event regressions
for Wait/Quit. The repair distinguishes queued quota work from dispatched calls,
keeps paid approval cancel-first, treats quote review as read-only, and preserves
the normal unsaved-draft confirmation. No assertion or deadline is weakened.
Its exact full gate and scripts must pass before pushing; detached user units
keep receipts alive across T3 service restarts. No live providers, main push or tag.

In-flight blind-review follow-ups, CLI contract reconciliation, Mac release
verifier, saved-documents, r10b and flake-hunt stay for the next batch. Do not
hold this gate for them. Final docs merge last; plain interactive and Linux
ARM64 remain outside 1.0. Coverage gaps remain explicit until supplied-binary
journeys prove the actual candidate.

## Previous checkpoint history

# Corrected batch 19 preparation

Frozen batch `97b1a2184` is published only on `wip/batch-19-frozen`. Its gate log
stopped at 07:09:52 UTC; no owned process or final exit receipt remains after
the turn interruption. It is not a completed gate. The observed failure was the
strict raw CLI-surface guard: three new quota key rows had not been regenerated.
The replacement is recovered from the exact runtime oracle output, with every
old row byte-equivalent as JSON and only the three scoped bindings added. No
assertion or deadline changed. Master inventory now derives 834 features; the
785-row dedicated TUI inventory retains its 17 honest supplied-binary gaps.

This corrected source also includes `fix/v1.0.0-probe-price-ceiling` at
`d347452417`, based directly on frozen batch 19. Paid/free nonstreaming probes
now require their catalog Model, apply the shared provider-price ceiling and
retain any stricter funded quote. Its owner passed 107 focused agents tests,
fmt and Clippy; squad-core/workspace tests were not run there. The correcting
full gate is the first complete check of both ping callers. No Cargo ran in
this repair worktree while preparing the successor.

Trunk remains `8db7fb8bb`, CI 47285468960. Hold trunk pushes until that run ends
and the corrected exact standard gate plus required scripts pass. Transfer this
commit to the dedicated gate checkout only after confirming the old gate is
not active. Fold any further observed failures into this corrected candidate
before starting its qualifying run. No main push, tag or live provider call.

## Previous checkpoint history

# Integration checkpoint — batch 19 preparation

Published trunk `c1d41a628` fixed the resumed compact-menu footer. Its exact local
standard gate passed 4,797 reported tests, zero failures, 17 ignored; all four
script checks passed. CI 47280979179 passed both Rust shards on both platforms
(Linux 4,795 Nextest passes; macOS 4,792), ShellCheck, both containers and Linux
setup. Hosted macOS setup was never assigned a runner, so it is not green.
The coordinator explicitly accepted this checkpoint and requires the separate
self-hosted macOS setup routing change in the next push. Main still waits for
a run with every job green. Beta integration remains frozen; no tags or main pushes.

Batch 19 locally combines live-modes-r2 `6b3c266a5`, OpenRouter-fit-r2 `fca2d4c47`,
free-pass-defects `df0d4ada6`, the CI routing lane and the now-confirmed CLI
inventory handoff `b4138bb06`. The source-bound native CLI handoff is 4,745/0/17
plus 47/47 processes, 385 proven CLI rows, zero CLI gaps; its committed report
alone was stale. Input receipts never replace the required exact combined gate.

Integration repairs keep precise parameter-metadata recovery distinct from
legacy routing prose, retain required schemas and funded ceilings, and classify
the named account quota as wait-for-reset. Both property-test domains remain;
the duplicate module was renamed. No old PTY function was removed: the moved
session-picker test is byte-identical and appears once. Census snapshots were
read and retain every previous evidence row while adding qualified counts.

Quota pauses now use the single help controller and shared cancellation/discard
guards; Esc never quits, paid approval keeps its exact quote, and keys come from
the registry. Approval identity projection uses a linear history pass rather
than a nested scan. Focused agents 233/0, core/CLI 42/0 and TUI 174/0 passed;
the final quota projection plus dispatch checks add 6/0. These are focused
results, not a completed combined workspace gate.

Inventory currently has 785 rows and 17 honest gaps: the six new quota/setup
surfaces plus eleven quota help/binding rows. The existing supplied-binary
coverage lane owns their real journey proof; native tests are not substituted.
Help audit has 774 sites and 716 contracts; the sole new identity is FreeQuota.
D13 uses billed-ledger per-attempt rounding by owner decision. D14 Survey revote
disclosure and the shared saved-document builder still belong to the writer lane.
See `docs/reports/v1.0.0-batch19-reconciliation.md` for the row checklist.

Owner audit: saved-documents and flake-hunt failed mid-gate at 04:02 UTC; recover
surviving processes/receipts before restarting. R10b has no active owner located;
parent reconciliation `003b990a1` retains its failed Census lifecycle case.
The coordinator was asked to restart all three. TUI blind fixes and quota/setup
coverage are alive. Original final docs `15cb6391b` has exact 4,739/0/15, but new
docs-sync and catalog workers failed immediately on a usage limit; restart them.
Planned finish: batch 20 remaining product/coverage; batch 21 final docs/sync,
release-rehearsal misses, tool-driven 1.0.0 bump, exact gate and CI. Name and freeze
that final candidate for paid-chain, stranger-first-run, clean-install and
independent-review proofs. Interactive plain mode and ARM64 remain post-1.0.

## Previous checkpoint history

# Integration checkpoint — resumed compact-menu footer repair

Trunk27ff exact localgate4796/0/17 passed, but CI47270982342 failed Linux shard2
in the canonical hangup/recovery PTY. BothMacshards andLinuxshard1 passed. The
new recovered-idle wait entered inee86c2464 and is absent from flake8aaa27dc8;
that lane's older acknowledgement/tmpfs fixes do not address this failure.

The durable work settled and the TUI rendered AUDIT_RECOVERED complete. Source
and deterministic rendering identify a control-visibility defect: resumed Start
choices render inline but the footer was suppressed for every guided menu. The
inline strip paints no replacement hints. The background-colour notice occupies
a separate area above the input; it does not cover the footer. No lost completion
event is established. The repair preserves the existing global state-aware
footer for compact Start only; full menus keep their own controls. Existing
canonical assertions/deadlines and all provider/recovery behavior are unchanged.

New deterministic regression reproduces the missing idle exit on old rendering
and passes after the fix at80x24,100x32,120x36, including the exact theme notice,
idle quit/no-stop behavior and active cancel-first behavior. The test fixture
uses a real work identity for active presence. Parent repeats canonical PTY,
related guided/keyboard checks and exact full gate before pushing; actualhead
Linux/MacCI must be green before main. No tag/mainpush/providercalls.

The inherited queued GitHub-hosted Mac setup is not a failure receipt. Retain
run47270982342 as first fasterCI measurement including its actual failure, not
silently substitute the forthcoming run. No release1.0 version bump yet; all
remaining lane/final acceptance requirements below remain pending.

The first exact repair gate completed with4796reportedpasses/1failure/17ignored:
only the six expert/compact snapshots still expected a blank footer. The full
PTYtarget82/0 and new behavioral regression passed. All four script checks
passed on that source. Each of the six snapshot diffs was read before acceptance;
the only screen change adds the working Ctrl+C quit control and existing room
hints on the previously blank final row. No rows, assertions or deadlines were
removed. The snapshot successor requires a fresh exact full gate before push.

## Earlier checkpoint history

# Integration state — 2026-12-04

## Latest authoritative checkpoint — corrected expanded batch 15

**1.0 is not ready.** The published v0.9.0-beta.1 remains dated 2026-12-03 at frozen beta integration `a8dfd631`. No 1.0 version bump has been applied. This expanded candidate requires a fresh exact-source Linux gate and full script checks; macOS qualification remains red. This section supersedes all older running/pending descriptions below.

Resumed after the provider usage interruption: batch14's original isolated Cargo
process and shared lock remained active, so neither was cleared or duplicated.
It completed the entire standard command; the parent driver was lost, so no
process exit code is inferred as an observed receipt. Its terminal Cargo output
reported exactly one failed target, ux_r4_cli, due to session-file path ordering.
The existing assertion expected DATA_DIR_NOT_WRITABLE before model resolution.
The correction keeps non-directory UUID obstructions visible during discovery,
before checking retirement markers. Unsafe receipts remain fail-closed and the
original test assertion is unchanged. Batch15 reruns the exact full gate and all
scripts on this corrected tree. The macOS7b fix is included and its two formerly
failing PTYs passed in the Linux run; final macOS CI remains required.

Batch15 completed with4,795 reportedpasses,1failure,17ignored across446
summaries: the sole failure was the source-lock hash for the reviewed one-line
sessions.rs repair. The existing storage-error and safety assertions all passed.
All four same-head script checks passed. The inventory refresh changes only that
sessions.rs digest; no feature row or mapping changes. Batch16 runs the full exact
standard gate and same-head checks again before any release-branch push.

Included inputs over qualified release trunk `c09afb3f1`:

- Faster CI `4fc91de6a`, integrated through `85206098c`: native partitions, pinned ShellCheck and resource bounds; retain the original unscaled 45-second guided-chain guard.
- TUI `664fb5cc5`, consolidated through `8c7ce68b9`: complete 768-row/416-journey owner evidence, original quote authority, full snapshot telemetry and preserved session-management PTY assertions. Owner runtime passes belong to their recorded older source; its full gate was blocked by Wick's unavailable external disk. The union inventory is a mapping, not fresh runtime proof.
- Parent `6adb949ba`: 13-test proof collector, completed-render frame/help correction, copied-session identity checks and retirement receipt guards. Its pre-TUI focus passed 43 Rust and 13 Python tests. Subsequent consolidation `cba91e356` removes only a byte-identical duplicate session PTY test, retaining every assertion.
- MCP/data `e5e180144`, integrated as `0979473fe`: owner source-bound full result 4740 passed / 2 failed / 15 ignored. Both menu-wait failures reproduce on the older `39e923cf2` baseline; this is not a green owner or union receipt.
- PRD `3cb` lane, integrated as `7150100ee`: complete-request capability coverage, declared producer dependencies and Tournament solo handling. Its two menu waits reproduce on the same older baseline. Follow-up `90e370ad4` bounds quality repair by the remaining attempt allowance and refuses contrary single-source scope promotion. Neutral focused probes reproduced both original defects with functional exit 101, then passed both fixes and the original positive Search case; see cache receipt `prd-review-focused.json`.
- Release mechanics `508` lane, integrated as `ad9611f6d`: version-bump fixtures and beta-version check tooling. The adapted CI wiring includes `scripts/release/*.sh` in both ShellCheck invocations and bump-fixture checks on both operating systems. Use the actual 1.0 bump only after qualification.

Earlier union reds are retained, not promoted: batch 11 at `d3eb93da6` completed with 4757 reported passes / 3 reported failures / 17 ignored across 446 summaries, exit 101. There were two unique failed tests: the help-origin PTY comparison and R10b Census lifecycle contract (the nested PTY repeats one failure). All four script checks passed there. R10b was dropped; reconciliation `003b990a1` is outside this candidate and awaits its restarted owner. Batch 12 at `8c7ce68b9` stopped in strict Clippy on the identical session PTY duplicate, subsequently consolidated as described above.

Release-trunk CI run `47249127618` on `c09afb3f1` is complete: Linux Rust passed; macOS reported 4748 passed / 2 failed / 15 skipped. The exact macOS log is `/data/cache/targets/rc09/integration-logs/c09-ci-macos-job144760137690-failed.log`. Hueb worker `fix/v1.0.0-macos-whole-path-review` owns the repair and is the next integration after its report. Linux evidence alone cannot qualify macOS or release readiness.

- Mac whole-path draw repair `7b0dc76f1` is now included. The shared PTY helper waits for the complete review choices and absence of the prior Preflight screen before applying all original assertions. A captured ANSI split-draw regression and native forecast control assertions cover it. The original unscaled 45-second guided-chain guard remains intact. Owner macOS evidence is source-bound: fail-then-pass, 20 repeated passes and all 82 PTYs passing; this expanded union still needs exact Linux and macOS qualification.

Batch 13 on `dc36568d0` was deliberately interrupted after 4m53s during test compilation, before any test summaries, to include that repair under the coordinator's new order. Formatting and strict all-target Clippy had passed; exit -15 is an interrupted receipt, not a test result. No script checks ran for that interrupted batch.

This documentation freeze precedes batch 14's exact standard gate. Record its eventual source and results in cache receipts; do not substitute earlier owner passes or add a receipt-only commit to a green candidate. Preserve all original caps, property domains and assertions. DEV3 uses the shared Cargo lock and one build at a time. Wick is available again, but no build writes may use `/Volumes/storage`; this batch runs only on DEV3. No provider calls, credential reads, release push or tag are authorized by this validation task.

## Earlier checkpoint history (superseded where the latest section differs)

# Integration state — 2026-12-04 01:40 UTC

## Current batching orders and candidate

- **1.0 is not ready.** Work only on `release-1.0.0`; never push main, force-push or tag. Frozen beta integration remains `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`.
- Pushed exact checkpoint **`39e923cf2413f2e461ff7d0994402e1e896447d2`** after its full gate and four scripts. **Latest coordinator policy replaces the CI hold:** intermediate exact-local-green pushes may supersede running CI; completed green CI is required for the final candidate and explicitly named checkpoints. Any completed red is a stop: read the failing step and repair it immediately. [Actual39 CI47239270981](https://github.com/shoemoney/squad/actions/runs/47239270981) is running. Prior fbb CI47234208795 is cancelled and is not a complete receipt.
- Exact39 gate passed: **4,742 reported passes / zero failed / 17 ignored**,442 harness summaries,25m12s; format and strict workspace all-target Clippy pass. Setup, real doctor, Homebrew and CI-glob ShellCheck0.12 all exit0. Earlier fbb gate4592/0/17 also remains retained. Counts are reported harness totals, not a unique-test census.
- Qualified first-run input `e97894622` is merged locally as **`52d8419af6b8e274ca44a183614d97b7634167c0`**. Worker exact source2380d62ae over2475 passed4050/0/17; production equals live-tested5a142ea132. Parent focus passes **542/0/0 across15 targets**, including all81 native PTYs. Both property/setup modules, complete session and first-run PTY bodies, parent session containment and original deadlines remain. Static integration review found no actionable defect. **The exact39 full gate now verifies this union.**
- First-run live report-only commits876a016ac and225c05835 are cherry-picked as79517635d andaaa7a38fe. Cheap and Mid chains completed on5a; this is not final-head live proof. Mid5b total0.926555USD, task cumulative4.254749, reserved/unknown0. Retained PRD editorial/dependency defects belong to quality/saved-documents lanes.
- New live acceptance report5ec820da3 is cherry-picked docs-only as5fc40529c. On the same frozen5a binary, paid Mid and all three after-reset free stranger scenarios passed: bare launch, full Enter-only free chain to saved PRD, and typed-key private persistence/restart reuse. Free round cost0; task cumulative4.254749USD, reserved/unknown0. This is first-run acceptance, not final-head/all19-mode proof. Saved-document semantic/dependency limits remain explicit.
- **Latest merge policy supersedes the old per-lane gate/flake-first hold.** A lane containing the actual trunk tip with an exact-tree full-green receipt may fast-forward and push without another gate. Other ready lanes are combined and gated once; split a red batch to identify and return its failing lane. Until flake lands, a Tournament-only failure with a passing solo on the same tested head counts for input qualification. An explicitly accepted inventory-lock regeneration is done at merge. **No combined tree reaches the trunk without its own full green gate.** Leave active/mid-work lanes for the next batch; request only missing receipts.
- Current local batch includes TUI expected89 (explicit exception4069/2/15 plus same-source Tournament solo2.94s) and the completed post-release verifier/Linux pairbca, merged455431f2b/a0c6c955d. Six incoming snapshot changes are reviewed Debate breadcrumbs. First-run's exact fingerprinted quote authority wins over incoming cost-only auto-confirm; changed plans remain visible for explicit review. Inventory is currently751 rows/seven GAP, not final coverage acceptance. Full combined gate pending.
- OpenRouter fitfca is ready on6267 with225/0 crate tests under its explicit coordinator exception, but a merge preview proves conflicts with live-modes-r2; therefore fit follows that lane. LiveR2c39, PRD3cb, saved-docsaa2, last-gaps662 and CLIb413 are actively gating/merging, so are next-batch inputs when their receipts arrive. Final docs stays last; ARM64 and interactive plain stay out until owner says.
- MCP CA lookup repair8b300eabd is published on an isolated repair branch, not yet in this trunk batch. Existing audit reproduced missing006ed8e62ac4328e RED, then passed unchanged with two inventory tests and help-doc audit776/718. MCP owner has the exact commit to cherry-pick after its current pinned gate. Three lifecycle cases remain assigned there.
- Prepared flake reconciliation is staged but uncommitted in the owned secondary worktree, base469bbece6 plus incomingd5c7bcbad, treec707f40ddc863cf936a0d22a9d8cd3384b95c977. Static review found no actionable integration defect; direct rustfmt, diff and inventory/self-checks pass. No builds or tests there, and incoming remains held until owner qualification.
- **Hx3 is cancelled/offline; nothing there counts as a receipt.** No relay or additional gate slot. Dev3 uses one Cargo owner under `/data/cache/targets/squad-dev3-cargo.lock`, target`/data/cache/targets/rc09`, eight jobs. No real provider calls/spending/credential reads here.

## Authoritative pending queue

Rows below supersede older historical status further down this file. Merge only exact qualified final heads; fetch periodically.

| Input | Current disposition |
|:--|:--|
| `test/v1.0.0-flake-hunt` d5c7bcbad | **NEXT**. Merged2475 base, but corrected-source standard gate still explicitly pending. Two earlier green complete runs are superseded; five fresh suites pending. Preserve bounded5s index lock, strengthened fixed-cap regressions and all original domains/deadlines. |
| `test/v1.0.0-e2e-tui` ce054d43c | **INTERIM, not final**. Suite owner fixes last seven rows plus early-opening input through `fix/v1.0.0-tui-last-gaps`, folded back into consolidated lane. Take only final consolidated zero-GAP/gated report after flake; never feature/slice branches directly. Parent owns collector complete-helper/mapping/source-lock manifest and frozen-registry rejection repair; changed-plan fingerprint authority must survive. |
| `fix/v1.0.0-live-modes-r2` | Must merge before OpenRouter-fit-r2 if collision. Newest lane contains first-run/trunk/quoted-price ceiling; read fresh full-green report. Earlier de5633915/1/15 was unverified. Preserve immutable one-use quote/epoch/material/binding/amount and midnight accounting. |
| `fix/v1.0.0-openrouter-fit-r2` | New error-classification-only lane: failure/rejection/rate_limit/sse files. Await full-green handoff, merge after live-modes-r2. |
| `fix/v1.0.0-saved-documents` | Await fresh full gate. One shared TUI/headless document builder per mode. Body no UUID/machine labels; only one final Reference line with exact reopen command; JSON/verbose retain machine detail. Preserve authored literals and readable frozen references. |
| `fix/v1.0.0-prd-quality` | Depends on first-run, now merged locally. Owner instructed to merge newest first-run/regate. Prior f4484046/8/15 was unverified; read newest5343/follow-ups, no old gate substitution. |
| `test/v1.0.0-e2e-mcp-data` a2e6b6f55 | Await complete fresh manifest-bound suite/gate handoff after2475. Preserve whole tracked input fingerprints inclSQL/prompts and negative mutation proofs, transport/client separation and delete safety. |
| `test/v1.0.0-e2e-inventory-cli` 8b6e94cdc | Fresh complete-manifest observations exist; final corrected-source gate handoff pending. Preserve precollection mapping/helper hash checks and explicit binary provenance limits. Windows rows N/A. |
| `fix/v0.9.0-r10b-flow` 428b3b579 | Await qualifying full-green handoff. Keep domains/deadlines; do not blindly take hidden broad fixture batching. |
| `ci/v1.0.0-faster` 40756c8f1 | Requires three qualifying full-green runs; only one established. No early push condition met. |
| `chore/v1.0.0-release-mechanics` 508984c58 | Held for green gate including flake fixes or proven-unrelated receipt. Apply `docs/release/rehearsal/ci-bump-version.patch` in same first integration commit (root credential authorized). If refused, hand exact patch to dev2 CI lane and notify. Use bump tool only when qualified. |
| Post-release verifier pair | Merged together through Linuxbca7550ed; tooling complete9contracts/SC/Bash3.2/sixLinux runs. Published-beta suite failures remain red and retained; not final1.0 acceptance. |
| `test/v1.0.0-live-modes-rerun`, first-run-live newer docs | Read exact source/evidence. Free checks resume after00UTC quota reset; final candidate still needs all19 real free modes and paid chain repeat. |
| `docs/plain-mode-review` 79889dd05 | Retain report/evidence at a docs boundary. Originalfb8 independent test24/35; material findings. Interactive plain remains **after1.0 unless fresh independent review of repaired head is clean plus own review**; not a tag hold. |
| `docs/v1.0.0-final` | Coordinator combines six disjoint final-doc lanes, README/ROADMAP included. Merge this single branch **last**, when told ready. Redesigned README wins conflict, then recheck facts against merged code. Keep interim README changes minimal. |

The changelog audit at`origin/docs/v1.0.0-final-changelog-audit:docs/reports/v1.0.0-changelog-audit.md` is fully read and cached. Its current-only text is applied to Unreleased and canonical`docs/release/notes-v1.0.0.md`; pending conditional lines are omitted until their lanes land. Published beta section is restored to its tagged content. Do not claim ARM64/static archives or interactive plain for1.0. The draft is since beta, not0.8; rename/delete is implemented. Reapply omitted outcomes as qualified lanes land, then use the verified bump tool for dated1.0 section/manifests/lock/docs/snapshots.

Final release bar: **all three coverage tables zero GAP and zero unexplained XFAIL on actual final commit; all19 real free modes complete; one paid chain on final head; final Linux/Mac CI green; clean installed artifacts verified**. No tag by root. Two Nancy live retry triggers remain unexercised; do not invent proof.

Cleanup: the used first-run preparation worktree is removed. Remove OWN current secondary worktree`/data/cache/targets/rc09/flake-reconcile-469bbece6` and own wiki worktree properly before deleting entire rc09 only when integration ends. Keep other workers' targets/services/filming artifacts. Canonical`/data/wiki` has unrelated work; use own wiki checkout. No services were stopped here.

## Integrated stable work

All earlier beta source lanes, Chain G, late writer/Forge fixes, final round-ten review/evidence and twelve review repairs are in the frozen beta. The original eight code-review fixes are included. Ernie is the free judge with existing entrant fallbacks; no new full proof flags were granted.

| Input | Integration / repairs | Evidence and preservation |
|:--|:--|:--|
| Provider-fit `43abae8c3` | `d33c15c7` + `8e6ade670` | 127 focused passes; retain success JSON/SSE/TextRedactor and post-control credential filtering |
| Code review `d3506f40f` | `973c6628f`, `eb953c879`, `e020f3401` | 196 focused passes; preserve all twelve fixes and complete committed-event fixtures |
| CLI surface `932cbe244` | `00f86bbbd`, `fc5868db5` | Safe JSON argument diagnostics, generated CLI assets and narrow build-revision watches; 52 focused passes |
| Perf `0f0111c80` | `127e5d949`, `ee9016c20` | 126 passes; one new manual benchmark ignore; retain all complete-event-group guards and patched rusqlite 0.41 |
| Newcomer `3ae1d118e` | `07d5c40e8` | 202 passes / 54 PTYs; align 20 Rust and 11 Python predicates without changing other assertions or deadlines |
| Chain H `95cf1ccbc` | `8a067c383`, `2ba7d6187` | 192 repaired focused passes plus 102 earlier core passes; preserve immutable source/failure history and physical-binding exclusions |
| Remaining demo walkthrough `f93ebb61a` | Content reconciled | Every script/asset present, current enhancements retained; corrected d then End; see demo-reconciliation report |
| Contained security follow-ups | `77c709c02` through `018808f97` | 50 final focused passes; helper environment isolation, private MCP token-file instructions, safe lock leaves, UTF-8 reflected-key regression and actual logging FIFO test |
| Plain `f356c6b7f` | `016b41210` | 226 passes; preserve authored export literals, generated-details separation, safe JSON errors and free-cost normalization |
| Consolidated docs `8ba177fc8` | `9d03faef1` + `68ee08194` | 11 README image paths/sizes, six recording hashes and primary links pass; restore six historical v0.8 assets byte-for-byte, retaining beta footage at v0.9 paths |
| TUI infrastructure `61f02660f` | `700cf9f9c` | 53 Rust passes plus editor PTYs at both sizes; exact binding mapping leaves unproved left-click GAP |
| Released-binary demo `ff0f47362` | `3d8b4ab8b` | 201 Rust / 12 Python passes; safe bounded marker reads/locks and startup cleanup; published Linux beta two complete chains / ten launchers, current union one chain / five launchers |
| Live modes `242939d7a` | `75132d8` plus parent writer repairs | Worker exact gate green on `b2807a215`; 160 parent focused checks and strict workspace Clippy pass; no new live model claims |
| Owner's main installer `9b334e4ac` | Main merged and pushed via4f | No awk, early prerequisite checks, correct custom-dir removal; 41 offline / 18 native / one Rust contract pass; separate full matrix 25/0/0 after the original host-only run |

Do not merge `docs/v1.0.0-readme` or recordings separately; they are folded into updatedocs. Preserve historical captions/source versions. The current demo driver accepts both published-beta Continue to admission and current Run this step labels. No assertion or existing deadline was relaxed.

## Preservation rules for every next merge

- Parent session containment repair`e9b6029c7` follows seven runtime REDs; keep regular-directory/database/archive/receipt checks, private non-replacing retirement, busy-WAL refusal before mutation, retained spending and sanitized destructive confirmation. Never restore an unbounded session-index wait: parent cap is5s.
- Parent property configuration preserves parser256, Unicode128, new-property32 defaults, explicit overrides, domains, complete-buffer oracles and all seeds. Do not filter generated cases.
- Parent fixed outer caps: PTY60s includes setup/cleanup/reaping; correlated MCP RPC10s; combined startup/firstHTTP10s; HTTP body5s; peer jury15s; guided8192chain45s unscaled; whole mailbox acknowledgement batch5s; large-result settle45s. Progress cannot extend a cap. Preserve strengthened progress-regression cases.
- Preserve whole-commit feed interpretation before Patch failure, per-model setup probe deduplication, accounting-day oracles and cost-only provider receipt settlement. Positive provider charges must survive free catalog labels and missing token counters; missing counters stay absent.
- Preserve exact one-use follow-up quote authority: source/material/bindings/epoch/amount fingerprints. Incoming TUI reserve<=old-bound auto-confirm cannot silently approve a changed plan. Single-approval presentation must retain this authority.
- Core hardening guards fixed Tune executors and peer voters; do not replace fixed seats during failover. Preserve retained first-prompt bounds, immutable failed bindings and same-price-class selection.
- Current provider metadata/SSE/security redaction and credential/environment guards remain. Larger security report limits are explicit, including whole-filesystem races, aggregate streams, ordinary-input credential handling, heap lifetime and dependency advisories; no broad audit sign-off is implied.
- Snapshot changes require reading the diff. Fix code rather than deleting or weakening tests. All feature branches stay out until exact qualifying handoff, with coordinator-specified sequencing respected.

## Validation and evidence pointers

| Scope | Accepted result |
|:--|:--|
| Published beta`a8dfd631` | Exact3734/0/16 plus four scripts; Linux/Mac CI green; owner published. Frozen branch stays there. |
| Prior stable4f | [CI47193513601](https://github.com/shoemoney/squad/actions/runs/47193513601) complete green: Linux3898/0/17, Mac3896/0/15 plus docs. Debian-only infrastructure rerun is retained separately; no product fix for DNS. |
| Prior exact`7ea024af0` |3900/0/17,424 summaries plus format/Clippy/four scripts; receipt`docs/reports/v1.0.0-batch7-gate.json`. |
| Property/session focus |1234/0/0 across16 targets and232/0/0 across12 targets; worker exact receipts4538/0/15 and session6c exit0. Seven containment REDs precede parent fix. |
| Exact`fbb574f5f` |4592/0/17,434 summaries plus format/Clippy/four scripts. CI superseded/cancelled, not complete. |
| First-run focus`52d8419af` |542/0/0 across15 targets, including81 native PTYs. Static union review has no actionable finding. |
| Exact pushed`39e923cf2` |4742/0/17,442 summaries in25m12s plus format/Clippy/four scripts. [Scoped gate receipt](../reports/v1.0.0-first-run-union-gate.json). Actual-head CI47239270981 now running; not yet accepted. |

Counts are reported harness totals, not a unique-test census. The accidental all-tracked ShellCheck included historical capture helpers and failed; the required CI globs pass. Do not broaden that scoped success. Two Nancy live retry triggers remain unexercised; no native accessibility certification is claimed.

Frozen5a first-run live report is at`docs/reports/v1.0.0-first-run-live.md`. Complete paid Cheap/Mid and after-reset free chain/persistence evidence is accepted only for that source. All19 real free modes and paid final-head chain remain pending. The original16/19 free-mode result and later quota-blocked3/19 rerun are historical, not final mode acceptance. Semantic PRD contradictions and undeclared dependencies remain with the assigned quality/writer lanes.

Raw parent logs, receipts, prepared-source metadata and reviews are under`/data/cache/targets/rc09/integration-logs/`. Durable gzip archives and the project integration page are in the own wiki checkout, pushed to`docs/squad-v090-beta-integration`. Canonical`/data/wiki` has unrelated work: do not mutate it. Full older integration history is retained in this file's Git history and linked reports rather than duplicated here.
