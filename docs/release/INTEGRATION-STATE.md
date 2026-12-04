# Squad 1.0 integration state — 2026-12-04

## Current hold — words withdrawn

Main and release-1.0.0 now both equal0dd4b95f5; CI47340246490 passed all9 jobs on the first attempt. Main CI47345822583 is running on that same head; hold any trunk push while either Linux shard runs.

Words646 candidate gate was interrupted after24 observed failures and three product regressions. It is not qualified, and neither646 nor a successor is to be re-gated until the words owner supplies its repaired product head. The test-only branch origin/wip/batch25-reservation-repair contains intent-backed adaptations and the complete matrix at `docs/reports/v1.0.0-batch25-integration/matrix.md`. Core owns the free box for authorized focused work; root has no Cargo queued. Historical frozen-candidate notes below do not override this hold.

## Trunk and qualification

- `release-1.0.0` is `0dd4b95f5`, pushed after exact gate4,884 top-level passes/0failed/17ignored, fmt/strict Clippy, all four same-head scripts and a valid fresh CLI run:54 cases PASS,388 feature PASS, two Windows N/A, zero failures or CLI gaps. [CI47340246490](https://github.com/shoemoney/squad/actions/runs/47340246490) is starting on that head. Previous9b [CI47323729185](https://github.com/shoemoney/squad/actions/runs/47323729185) completed with all nine jobs green after the coordinator’s controlled pre-test infrastructure retry. No old run was cancelled by this push. Main remains under coordinator control; the next exact candidate adds settled wordsb7e2988c4.
- Exact4b standard gate passed4,853 top-level tests, zero failures,17 ignored (4,855 summaries including child helpers); fmt, strict Clippy and all four same-head scripts passed. Its [CI47301046148](https://github.com/shoemoney/squad/actions/runs/47301046148) failed only the Mac `/var` versus `/private/var` assertion; d357 corrects that test, with18-class checks on Linux and Mac.
- Frozen4b diagnostics: CLI47 cases/385 runner PASS rows, with known D assertion gaps still open. Both quota cap-refusal journeys pass; both resume-navigation journeys reach native Complete and a saved report but retain a Preflight/Core auto-confirmed panel. [Report and frames](../reports/v1.0.0-quota-post-resume/report.md). This is assigned to the paid-confirmation owner; do not weaken the journey or relabel telemetry.
- Primary `prep/batch-next-safe` was rebuilt from d357 after third-wave fix checks. Product inputs are **only** all-request price/reset `a5abb6a21` and catalog audit baseline `74af6cf65`. Independent reports0879 and compatibility/release copy are included. Gate21 on4e finished with three alias-fixture failures; the successor adds explicit priced alias entries without changing assertions or deadlines. All three focused checks and their workspace counterparts pass on frozen `ac4aadc60`; its complete workspace gate and four scripts passed. The core owner received the reserved turn; subsequent root Cargo runs retain the five-minute fairness gap.

## Latest qualification result

- Frozen ed260f9b3 standard gate passed4,874 top-level tests/0failed/17ignored, fmt and strict Clippy. All four same-head scripts passed, including ShellCheck0.12.
- Fresh CLI artifact execution was valid but red:54 cases, one failing case;387 feature PASS, one FAIL, two Windows N/A, zero GAP and447 non-CLI delegated rows. `environment_cache` used an alias absent from the fixture catalog; production correctly refused its unpriced probe, leaving no member0. The correction explicitly prices that alias in the case’s loopback catalog and keeps the probe/reuse/expiry assertions, adding exact held-price checks. The focused artifact rerun now passes on the ed26 binary with the corrected helper, including exact held prices. This does not qualify the successor binary: its exact combined gate and complete fresh CLI suite remain required.
- Run-specific push hold: wait for CI47323729185 to complete before publishing the corrected successor, until12:31 UTC at most, then notify the coordinator if superseding it. Record its actual final conclusion.

## Next batch preparation

- Published9b contains catalog head `eb99c3a3b` and latest independent read-through reports. It is qualified separately from the older ac tree.
- The catalog follow-up stops cached and newly probed aliases that resolve to retired concrete IDs before ping/runtime. Both regressions are committed. Initial e02 gate stopped at a fixture JSON-macro compile error; eb99 fixes construction without changing assertions. The corrected9b exact gate passed4869/0/17, including retired_catalog5/0. The known interactive chooser remains with the confirmations owner.
- Required batch order is **store recovery copy → Spend/schema28 → paid-stall → quota core**. Migration0028 also fixes the same-seat Tournament unique index; the core real-quota regression is deliberately red without28. None of these is currently merged. Installer evidence9e82 remains held for recovery-choice fixes.

## Next CLI contract preparation

- Frozen batch23 `ed260f9b3` contains CLI0c474c3c1 atop published9b. Its exact gate runs in a separate immutable checkout. Primary preparation is now `prep/batch24-after-cli`, adding only the independent review reports8b5f61a49.
- Independent source review confirms the fixed five-shell contract;26 Python checker contracts pass. Incoming execution receipts pin87dc, not0c or this union. Full workspace and fresh artifact execution remain required before qualification.
- Master inventory adds only exit7, output notices and quota pause/resume (837 features); no previous ID is removed. TUI remains785 rows/11 honest gaps; reviewed changes are three CLI source hashes and one source-line reference.
- Spend f7eb65bc2 now carries schema28 plus store recovery-copy ecf6972e6 through cfe5ac7db, including settled-cost and narrowed Tournament slot DDL. The owner has three more commits and final Clippy pending; **do not inject it**. Order remains store, Spend28, paid-stall, quota core.

## Held code is not in the rebuilt batch

The earlier unpublished preparation is retained at
`hold/next-before-third-fixchecks`; its generated metadata diff is saved externally.
It must not be qualified or pushed as it stands.

| Held lane | Reason / owner action |
|---|---|
| Spend6411ce4b2 | Second checker rejects qualification: missing/unknown price class can permit free-to-paid work, estimated unknown charges drop from capped-plan totals, and the notice does not reach the TUI. Owner repairing; only checked a5 ancestor remains in this batch. |
| F6f70df13fa | Open/only-session main path is right, but partial deletion can erase conversation then falsely report nothing deleted/retry. Owner is repairing. |
| Core quota c2a5063c2 | B2/B3/B4/B6 checked closed; B1/B5 partly closed, including manual-retry ancestry. Owner continues. Its scoped greens are not whole-release qualification. |
| MCP26b22539f | Mirror scrub is closed, but the new chunk reader lacks HTTP-session ownership checks and library-generated errors bypass the size cap. Owner repairing; no MCP code is included in this batch. |
| CLI contract |92/100 product rows repaired correctly; eight completion rows weakened incorrectly. Owner correcting assertions; don't take the held checker. |

The rejected Spend/MCP preparation is retained only under a hold branch, not in
the qualifying successor. Release-verifier68a3 is also held: shipping observation,
source identity, exit status, N/A integrity and unique-row contracts remain open.
Installer follow-ups remain with their owner.

## Required final-candidate work

| Lane | Owner / requirement |
|---|---|
| `fix/v1.0.0-paid-tournament-stall` | dev3 core owner; required. Paid8db tournament requeued cut-off/cancelled work without an owner/end and retained two unknown charges. Its own task may use up to$3 live calls if offline reproduction fails; root makes none. |
| `fix/v1.0.0-quota-resume-core` | dev3; all B findings and reopened/failover/manual-retry ancestry, preserving held prices, admitted material and fixed Tune/peer identities. |
| `fix/v1.0.0-tui-blind-c-r2` | wick; recovery/help, C2 and C4–C6. Preserve visible discard and queued-work exit, read-only quote acknowledgement and terminal result navigation. |
| `fix/v1.0.0-tui-blind-c-words` | dev2; paid-confirmation functions, PF-03, safe Enter above threshold, clipped/invisible approvals, plus stale post-resume preflight evidence. |
| `fix/v1.0.0-spend-admission` | dev2; corrected prices/shares/limits/assembled Patch/class and billing behavior without new unjustified refusals. |
| `fix/v1.0.0-store-robustness` | hueb; atomic exports/deletion, retained billing evidence and **recovery copy before beta schema26→27 upgrade**. Required; old notes are not proof of an existing copy. |
| `fix/v1.0.0-mcp-surface` | reek; complete key scrubbing, tool answers and new read-result coverage. Key scrub is required. |
| `fix/v1.0.0-free-prd-finalization` | dev4; eight rejected free finalization outputs are not fixed by diagnostics alone; repeat real acceptance after repair. |
| `fix/v1.0.0-cli-contract-reconcile` | reek; quota JSON/quiet/exit7 and real assertions for the inventoried behavior. Windows-only rows are N/A. |
| `fix/v1.0.0-saved-documents` | hueb; shared TUI/headless builders, cost/attribution and original source. Body has no raw IDs; one final Reference command reopens the session. |
| Catalog follow-ups | Catalog0b prepared for next batch; dev2 owns the selectable in-app retirement choice. Bounded reset times and clearer unpriced-alias advice remain bundled with held Spend. Running ac keeps only a5 and audit74. |
| `fix/v1.0.0-help-truth` | wick; false/dead in-app help claims, text and footer files with a guard; await owner readiness. |
| Release verifier, r10b, flake | Existing owners; installer fixes, reconciled flows and actual current-source receipts; preserve hard limits and existing assertions. |

These required fixes are not silently deferred. The coordinator authorizes green
intermediate batches before they all finish; do not wait on in-flight lanes or
duplicate their product work. Merge only ready corrected heads, then gate the
exact combined tree once. Source reports live under
`docs/reports/v1.0.0-readthroughs/`, now including the sixth-wave checks8b5f61a49.

## Current holds and validation limits

- No held lane enters before its named independent check closes the remaining findings: help-truthc4 (eight sampled claims unresolved), verifierdd0 (acceptance and policy inventory gap), words467 (original stale panel fixed, but retired reviews still block Start/palette/session switching; F1 can describe the wrong plan), F66bf (Restore retry can use a retired destination), MCP156 (modern HTTP read-to-end and expiry cancellation), error-messages217 (boundary bypasses and nested errors), free-PRD66d (lost rejected bodies and missing whole-chain ceiling), store15d and Spenda66. Billing noticesc75 also loses today’s over-limit line after a correction for yesterday; it stays with its Spend base and six red TUI cases. Core paid/quota branches remain checkpoints under active repair.
- Final docs a04fb758b merge only in the final batch. New billing-notice, retired-chooser, error-message and question-first-quote lanes remain with their owners.
- The next CLI gate runs all workspace checks and then the fresh supplied-binary CLI suite against that exact built binary. It must not reuse87dc observations. The separately attested fixture may be reused; the runner never builds or substitutes the candidate.
- Two Run13 Nancy live retry triggers remained unexercised; keep that limit explicit unless new receipts cover them.

## Owner liveness and next candidates

- Saved-documents owner on hueb is active: at11:50 UTC its fa4d998a4 gate was progressing without failures. A provenance correction for accepted PRD/Nancy reviews follows; do not certify the intermediate head.
- Coordinator confirmed r10b owner on dev4 finished at4dbc33574 (report says each guided journey passed ten times). Current-head source and receipt re-audit is complete; prepared merge073f2340a preserves quota controls and editor state. Static checks pass, but a combined gate remains required. See `docs/reports/v1.0.0-r10b-integration-review.md`.
- Coordinator confirmed flake-hunt owner on mediabox alive at11:56 UTC, with2,081 passes and no failures so far. Dead scratch-mount reclamation remains queued. This lane is not the separately completed dev1 audit.
- Question-first quote ffa0be01a has focused validation, not a full workspace receipt. Independent review is pending. Its Router process/drive and pick collection/refresh changes must reconcile with the core owner’s quota and paid-stall work.
- dev4 and mediabox are not linked from this integrator. Ask the coordinator for owner liveness rather than inferring that a missing thread is dead.

## Final sequence and operating rules

- Publish each frozen successor with a normal push to `wip/batch-next` (no CI). Push qualifying product trees only after exact gate plus required scripts are green. Never change a running gate checkout.
- After every source/test edit, review regenerated inventory references, IDs, mappings and source hashes **before** freezing. Run the fast inventory/manifest checks; old PASS observations cannot survive changed helpers, mappings or binary identity. Current TUI inventory785 rows retains11 honest gaps.
- Merge newest ready `docs/v1.0.0-final-sync` last. Redesigned README/ROADMAP win layout conflicts; recheck facts, remove duplicate changelog bullets and use actual publication dates. Use the qualified version tool for1.0.0 only at the final candidate.
- Final proofs: zero GAP and zero unexplained expected failures in all three coverage tables;19 real free modes; a paid chain, stranger first run, Linux/macOS clean installs and independent code review on the final candidate; actual CI green on Linux/macOS.
- Plain interactive and Linux ARM64/musl remain outside1.0. Do not tag or push main/force; no credential inspection. Root uses offline fixtures only. The coordinator owns main and tags.
- Batch23 automatically leaves five minutes without the Cargo lock after the workspace gate, before scripts and complete CLI artifact execution. Notify the core owner at actual release; the source-matching yield receipt grants its window even if this integrator restarts. Thereafter leave five minutes between root Cargo runs whenever that owner reports waiting, honoring its60-second cooldown. One Cargo build at a time under `/data/cache/targets/squad-dev3-cargo.lock`, jobs8; detached units write exit receipts, separate target per checkout. Delete only owned build output at the end. Do not dump process argv/environment while the paid-stall worker may be using a real key.

Overall release readiness: unverified.

## Settled words candidate for main

- Merge wordsb7e2988c4 (028 plus approved reports only) atop published0dd. Independent clearance covers the behaviour through e3; subsequent changes register strict Rename/Delete help audit rows, the corresponding179-entry palette golden, generated inventory and the native quota-reset/typed-result regression. The owner settled its five branch-specific failures; two long workflow timeouts reproduce on its clean9b baseline. Both passed root gate24 with original deadlines and no multiplier.
- Static union review preserves canonical command context, complete editor restoration, quit/quota help priority and exact live-plan disclosure. Regeneration retains785 TUI rows/11 honest gaps and776 help sites/718 approved contracts. No snapshot regeneration or test weakening was used.
- The known ordinary price-review Enter/transcript-focus defect remains explicitly assigned to wick r2; that later merge keeps both the fresh-Press/Enter ownership and complete-drawn-quote authority contracts.
- Qualify this exact merge with the standard gate, scripts, fresh CLI execution and the four retained quota lifecycle/cap-refusal diagnostics at80x24 and120x36. Those review-hook diagnostics do not establish shipped-artifact acceptance.
- Spend4dea remains blocked by the third independent review: new retry/replacement work can lose recorded free choice, and reopened paid probes bypass the choice check. Store d33 also remains partial. Neither is in this candidate.

- Run-specific push hold for this main candidate: do not push while either Linux shard of CI47340246490 on0dd is still running. Inspect every failed job promptly; the previous9b run is fully green.
