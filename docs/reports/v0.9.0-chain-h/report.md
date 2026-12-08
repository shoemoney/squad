# Chain H — completed PRD recovery retirement and failed-author exclusion

Branch `fix/v0.9.0-chain-h` starts at integration `50f98d5e` and merges integration `a8dfd631` as `52c572fc`. The supplied run-13 report confirms chain G reached a saved paid PRD with Enter alone. H uses synthetic offline fixtures and loopback providers only; it makes no real provider calls and copies no private run material.

## Causes and final repair

The refused full-material PRD and successful summary replacement had different native contest identities. Completion did not consistently retire the earlier admission across live App state, authoritative resume snapshots and historical database execution fields. Integration already closed newly refused budget preflights, but old sessions retained executable pending request JSON and expiry while replay could restore stale prompts.

PRD state saves now remove execution intent once they leave PREFLIGHT. Startup narrowly repairs recognized historical PRD rows without rewriting events, status, billing, attempts or work. Exact cancelled, never-started input survives privately for editing. App/replay retirement matches canonical source material, committed ordering and request identities; newer and unrelated admissions survive. Late acknowledgements cannot resurrect retired errors or release a newer request.

The run-13 Patch cycle reused authors across attempts. Integration already included initial paid failover and Usage-backed physical-failure exclusion. Missing Usage and incomplete retained-request history still allowed failed physical bindings to become eligible again. Terminal Patch failures now record the scheduled physical model independently of Usage. Core and TUI exclude those failed bindings only for the same retained stage/material, including after resume and nickname rebinding.

Automatic failover keeps its existing limits, ordering and price-class rules and continues through untried eligible authors. Exhaustion selects model repair with the reason and saved evidence retained. The picker carries the failed-binding set, prefers three fresh models in the same class, then three free models with the paid-to-free/$0-reply change stated; a mixed fallback states its exact paid/free count. Rechecking failed bindings cannot save the recovery roster. Empty-selection validation preserves the actual rescan/Esc reason on repeated Enter.

Recovered PRDs used distinct native, full-export and shareable summary composers. Their count labels disagreed, and the complete-record boundary or legacy reconstruction could lose the source-coverage notice. Recovered documents now share one deterministic summary and one plain disclosure near the top. Partial input coverage does not relabel a complete generated document as partial. Code examples and raw evidence remain intact.

## Policy correction and restored tests

The initial H brief led to an unwanted one-alternate cap. The original `every_patch_member_rate_limited_returns_to_failure_menu` test correctly rejected it: four rate-limited members require three automatic replacements. The cap was removed after the corrected policy instruction. That entire workflow test file is restored byte-for-byte to its pre-compatibility version, including the original three-notice assertion; the three-distinct-briefs adaptation in `c5a2a8bc` was reverted.

Cap-specific expectations were removed from these additional regressions:

- `first_paid_patch_failover_uses_actual_frozen_input_and_never_recycles_or_changes_price_class`: requires automatic continuation through an untried third paid author, preserves frozen-input/history/class assertions, and checks paid exhaustion does not automatically switch to free.
- `run13_patch_author_retry_and_automatic_failure_survive_resume_without_recycling`: the third untried physical author remains eligible; Models is selected only after exhaustion.
- `run13_patch_author_failure_binding_survives_resume_without_usage_record`: the same rule holds without Usage and after resume, while retaining all 17 findings and picker exclusions.

The durable physical-binding history, repeat prevention, same-class picker preference, explicit price-change notice and rejection of manually reselected failed bindings remain. No synthetic failover notices were added and the original all-429 assertion was not lowered.

## Offline reproductions and checks

RED receipts cover historical executable admission intent, stale live/replayed PRD prompts and late acknowledgements, no-Usage author recycling, generic empty-picker validation overwriting its true reason, and inconsistent recovered summary/disclosure output. The initial fixture attempts with too few tournament entrants, missing paid catalog registration, or outdated scan/reader labels are recorded as fixture corrections, not product reproduction evidence.

The paid PRD terminal chain covers budget refusal, model repair, bounded summary/staged completion, reader/Esc/finished-menu/room navigation, normal quit and historical resume without more provider requests. The paid Patch chain covers failed bindings, native model repair, retained canonical plan and 17 findings, Nancy quit/resume, native COMPLETE/nonpartial PRD and normal exit. A new Enter-only replay requires four physical Patch authors to fail in order and the fifth to succeed automatically, with no Retry or Models choice, no repeated failed binding, unchanged evidence, Nancy and PRD completion, reader navigation and normal exit.

All 35 corrected-policy focused instances pass: the paid failover regression, both run-13 author variants, all 17 original workflow tests, seven retirement tests, five picker controls and three terminal replays. The original all-429 test passes unchanged. The new free-roster four-failure/fifth-success replay passes in 7.45 seconds; the run-13 Patch/Nancy-resume replay passes in 7.66 seconds and the paid PRD reader/quit/historical-resume replay in 11.61 seconds.

The five-author fixture uses zero-cost catalog data, usage and receipts and asserts zero settled spend/reservation, matching the supplied free-roster run-11 example. The first paid version stopped at an existing paid replacement-admission boundary; its precise native amounts were not retained, so the budget explanation is an inference from the existing accounting path. No production spending or attempt limits were relaxed. A deterministic core budget probe separately verifies an actual remaining-budget stop admits no extra work and records its true reason. TUI checks prove the reason selects Models while an untried explicit retry stays enabled, and that both a new physical model and a checkbox subset of seated untried models clear stale recommendations.

The final exact gate passed on source `bbea5ec38fb3c713141710c572aff611d81b9bb2` with integration `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`, from 2026-12-03 14:08:09 UTC to 2026-12-03 14:33:26 UTC. Fmt and strict workspace/all-target Clippy passed. The full no-fail-fast workspace run reported **3,765 passed, zero failed, 16 existing ignored**, across 418 result groups. The original all-429 test and the four-failure/fifth-success Enter-only replay both pass in this command.

## Gate history and receipts

- Source `e811fd96` ran the exact command on 2026-12-03 from 13:12:35 to 13:13:06 UTC. Fmt passed; Clippy found a redundant closure in the terminal idle-room test. Workspace tests did not run. The unchanged predicate is now passed directly. Receipt: `gate-e811-before-style*`.
- Source `360dd6be` with integration `50f98d5e` ran from 13:14:05 to 13:40:17 UTC. Fmt and strict Clippy passed; the complete no-fail-fast run reported 3,753 passed, one failed and 16 existing ignored across 418 result groups. The sole failure was the original all-429 test correctly rejecting the introduced cap. Receipt: `gate-360d-before-workflow-compat*`.
- The later automatically scheduled validation was stopped immediately on the corrected instruction; integration `a8dfd631` had merged, but no completed new gate is claimed.
- Corrected source `4153420a` ran from 14:07:08 to 14:07:23 UTC. Fmt passed; Clippy found a collapsible binding-history guard exposed by cap removal. Workspace tests did not run. The guard was collapsed without changing behavior or assertions. Receipt: `gate-4153-before-lint*`.

`gate.json`, `gate-receipt.txt` and `gate.log.gz` record the exact command, pinned source, shared lock, six-job setting and full output. The raw log SHA-256 is `53843b6b5c2606960925839027444eaa97dd1d52320c76ff08d2779ef1ce9ad9`; no lines required omission. `recovery-checks.txt` indexes the relevant passing cases in that full log. The dedicated target held 332,638,920,973 bytes before deletion; `cleanup.json` records its removal at 2026-12-03T14:33:42.239908+00:00. Every Cargo operation used the shared dev3 lock and private `chain-h` target. Subsequent commits add documentation receipts only; validation of a later merged union belongs to the integrator. Wiki update `docs/squad-chain-h` (`6a2ebff`) is pushed; both the clean wiki branch (403 pages) and canonical wiki (408 pages) pass lint with zero errors or warnings. Pre-existing unrelated canonical index/log changes remain untouched.

## Reader findings assigned elsewhere

The supplied run-13 reader review identifies clipped risk/mitigation prose, unavailable-row tails, source-table width and reader layout, opaque reference labels and live-responder wording. Those observations are assigned to their drawing/reader owners; this report does not claim they still fail after later integration repairs. H owns recovery state, admission choices, recovered summaries and the source-coverage disclosure.

verified
