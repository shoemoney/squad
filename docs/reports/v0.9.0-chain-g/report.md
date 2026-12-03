# Chain G — PRD admission after recovery and rematch

Branch `fix/v0.9.0-chain-g` starts from integration and merges `fix/v0.9.0-r9-flow` before work. This work owns PRD-stage recovery, summary and rematch routes; early-stage setup and picker repairs remain on the flow branch. Verification uses synthetic offline material and loopback providers only.

## Run-12 root causes

The paid PRD was refused before a committed PRD user message. Its canonical native setup retained the full goal, but rebuilding Retry after a model change and reopening lost the volatile typed SavedFollowup. The fallback Rematch route became RepeatOriginal. That route restored raw endResult and ignored the chosen summary, so neither bounded material nor smaller output stages took effect. A summary quote therefore checked the same full material and truthfully refused it, under a misleading summary label.

The recursive saved-follow-up replay also replaced the roster while dropping newly selected material choices. The menu had no persisted refusal-state progression, so model repair could return to exactly the same material and selected action repeatedly. Budget choices optimized a full-material subset before considering summary and explicitly smaller stages.

## Repair and verification

All stored PRD entry forms now normalize before quote and admission: typed follow-up, native failed setup, raw committed PRD command (including changed historical member names), and nested retry wrappers. Recursive replay preserves summary, staged output and free-roster choices. First native context or budget refusal retains a canonical setup without admitting generation work. Cleared or replaced wrapper/source identities remain rejected.

Generic Retry (`r`) and explicit Write PRD (`w`) remain distinct controls, and both use the canonical typed source for quote and start. A failed manifest write can still permit a read-only quote, while changed-file checks, final persistence and model-handoff persistence continue to block work when unsafe.

The planner now checks the actual transformed source and output bounds for every option. Budget recovery compares bounded summaries, smaller stages, larger-context replacements, cheaper three-member subsets from all ready room seats, and free participants with a free judge. Disabled rows report the actual checked context or dollar refusal. Quote and start freeze the same free judge without mutating room bindings; the judge has the largest available free context rather than automatically choosing a tiny unused seat.

Context recovery preserves the requested preference: summary first, then admissible larger members in the same price class, then staging alone. Budget recovery instead chooses the cheapest actually admissible continuation. A focused retained-starting-point case proves that a larger room member is selected before staging when both fit and the simple summary does not.

A reviewed paid PRD may still require the native spending confirmation. That confirmation now preselects approval only when its request identity matches the pending typed PRD follow-up and its plan is a PRD. The response itself dispatches no work; Enter confirms the displayed plan and price. Stale, unrelated and native-direct confirmations keep their existing cancel default. Rejected PRDs clear the review allowance.

The PRD intent and refusal choices survive model scans, checkbox saves and process restarts. Authoritative refusal fingerprints exclude changing scan spend, so another paid scan cannot reset progression. A repeated refusal chooses an untried checked stage, an explicit free-roster recovery, or the actual saved-plan editor. Free recovery now forces a free scan and default selection; the previous generic picker could retain healthy paid defaults despite its “free” label.

The offline route matrix tests seven stored entry forms with full, summary, staged and combined choices. UI tests cover retry reconstruction, serialization, model rebinding, actual Edit content and persisted progression. The terminal test reproduces a synthetic 78,529-byte native paid PRD goal, budget refusal with no admitted work/user message, native free scan and Enter-save, process restart, bounded summary/staged generation and a saved nonpartial PRD. Healthy paid models remain in the fixture, so their failure cannot manufacture free defaults. No retained run prompt or generated plan is copied into this repository.

## Validation receipts

- Before the fix, `core-before.log.gz` records actual failures for raw-setup summary replay and first native refusal recovery. `ui-before.log.gz` records lost typed PRD/summary choices after reconstruction.
- `merged-core.log.gz`: six core tests pass, including 28 route/material combinations, direct native context/budget refusals, wrapper reference guards, free quote/start judge parity, a tiny spare free judge, and cheaper paid room spares.
- `ui-final.log.gz`: twelve focused UI tests pass, including native-source preview/Edit, persisted retry choices, repeated-refusal progression and one-use free-scan handoff.
- `ui-and-run12.log.gz`: the Enter-only paid recovery terminal replay passes with synthetic material matching 78,529 bytes and 7,444 words. It verifies no PRD work before refusal, healthy paid models excluded from free scan, three default free selections saved natively, clean restart, bounded material and output stages, native COMPLETE state, and all saved PRD document sections.
- `offline-frames/` contains the synthetic failed result, budget recovery, actual model picker, restarted summary/staged quote and saved PRD. The exporter chooses the document filename; completeness is checked through native state and document sections rather than an assumed filename suffix.

## Full gate history and final union

The first completed workspace command ran source `621a813b279a198062ce2687c415d314818aaac5` with flow `579b3162a42a376c9eb75b56f9bbc78c5e78e944`. Fmt and strict Clippy passed. The complete no-fail-fast test run reported nine failed tests in seven targets; all diagnostics are retained in `gate-621-before-fixes.log.gz` and its pinned receipt. PRD-owned failures were the previous summary-label prefix, duplicate/missing retry action semantics, premature persistence blocking a read-only quote, and the help inventory's new native terminal-reason site. The additional palette/search/help baseline repairs belong to the flow owner. No failing assertion was removed.

The PRD compatibility repairs pass all seven core tests, 21 context-recovery tests and 146 UI/help/terminal cases. `extra-before.log.gz` records failing preference and paid-confirmation controls before those fixes; `extra-after.log.gz` and `compat-after.log.gz` record their successful reruns. New flow `c48147c3` was merged as `5cf6fcbd`, preserving both Patch finding-ID protection and PRD canonical material, plus both recovery handoffs. The merged focused check passes all 227 instances across the previously failed UI targets, recovery/property/core tests, and both paid PRD terminal chains (`union-focused.log.gz`). A fresh fetch/merge confirmed that flow `c48147c3` was still current before the full command.

The final exact command passed on source `5cf6fcbd3c6d9c1ff12f8813249d8c9e03d9f780`, flow `c48147c36aee146c724e3d4c1dfa31bd74f58dc4`, from 2026-12-03 02:24:43 to 02:52:13 UTC. Fmt and strict workspace/all-target Clippy passed; workspace tests reported **3,575 passed, zero failed, 16 existing ignored**, across 409 result groups. All four Enter-only chain regressions passed within that command. No real provider calls were made.

`gate.json`, `gate-receipt.txt` and `gate.log.gz` retain the pinned source, exact command, shared lock, six-job limit, full output and SHA-256 digest. The raw log digest is `b2d73de8adefe1f28c0d8e5b10e06d1fe1c846e59f641430c5f4f0ea18abd15a`; no credential-prefix lines needed omission. The dedicated target held 169,452,579,368 bytes before cleanup; its removal is recorded in `cleanup.json`. Subsequent commits only add these documentation receipts; the integrator owns validation of any later merged union.

Verification is offline. The exact paid-budget/model-picker/restart path reaches a native COMPLETE PRD with all document sections. The in-place free-judge alternative has quote/start and frozen-binding tests plus a runtime code trace: logical judge work receives a distinct Case executor bound to the frozen free model, independently of the room's paid judge configuration.

verified
